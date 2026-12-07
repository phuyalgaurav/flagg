package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"log"
	"net"
	"net/http"
	"net/netip"
	"net/url"
	"os"
	"os/signal"
	"path/filepath"
	"slices"
	"syscall"
	"time"

	"flagg.app/routing/internal/comparison"
	"flagg.app/routing/internal/control"
	"flagg.app/routing/internal/pathprobe"
)

func endpoint(value string) (netip.AddrPort, error) {
	address, err := netip.ParseAddrPort(value)
	if err != nil || !address.Addr().Is4() || address.Addr().IsUnspecified() || address.Port() == 0 {
		return netip.AddrPort{}, errors.New("use an explicit IPv4 address and port")
	}
	return address, nil
}

func report(ctx context.Context, client *http.Client, address *url.URL, token string, state pathprobe.Readiness) error {
	payload, err := json.Marshal(state)
	if err != nil {
		return err
	}
	request, err := http.NewRequestWithContext(ctx, http.MethodPost, address.String(), bytes.NewReader(payload))
	if err != nil {
		return err
	}
	request.Header.Set("Authorization", "Bearer "+token)
	request.Header.Set("Content-Type", "application/json")
	response, err := client.Do(request)
	if err != nil {
		return err
	}
	response.Body.Close()
	if response.StatusCode != http.StatusNoContent {
		return fmt.Errorf("management API returned %d", response.StatusCode)
	}
	return nil
}

func runCheck(ctx context.Context, target netip.AddrPort, source netip.Addr, key pathprobe.Key, address *url.URL, token, managementSocket string, count int, includeSamples bool) error {
	socket, err := net.DialUDP("udp4", net.UDPAddrFromAddrPort(netip.AddrPortFrom(source, 0)), net.UDPAddrFromAddrPort(target))
	if err != nil {
		return err
	}
	defer socket.Close()

	ticker := time.NewTicker(pathprobe.Interval)
	defer ticker.Stop()
	var gate pathprobe.Gate
	encoder := json.NewEncoder(os.Stdout)
	transport := http.DefaultTransport.(*http.Transport).Clone()
	transport.Proxy = nil
	defer transport.CloseIdleConnections()
	if managementSocket != "" {
		dialer := net.Dialer{Timeout: time.Second}
		transport.DialContext = func(ctx context.Context, _, _ string) (net.Conn, error) {
			return dialer.DialContext(ctx, "unix", managementSocket)
		}
	}
	client := &http.Client{
		Transport: transport,
		Timeout:   2 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error {
			return http.ErrUseLastResponse
		},
	}
	updates := make(chan pathprobe.Readiness, 1)
	if address != nil {
		reportContext, cancel := context.WithCancel(ctx)
		defer cancel()
		go func() {
			for {
				select {
				case <-reportContext.Done():
					return
				case state := <-updates:
					if err := report(reportContext, client, address, token, state); err != nil && reportContext.Err() == nil {
						log.Printf("probe status report failed: %v", err)
					}
				}
			}
		}()
	}
	var samples []time.Duration
	var ordered []uint16
	started := time.Now()
	var lastReport time.Time
	var before pathprobe.Readiness
	for sent := 1; ; sent++ {
		rtt, probeErr := pathprobe.RoundTrip(socket, key)
		now := time.Now()
		state := gate.Observe(now, probeErr == nil)
		if count > 0 && probeErr == nil {
			samples = append(samples, rtt)
		}
		if includeSamples {
			ms := uint16(0)
			if probeErr == nil && rtt <= pathprobe.Timeout {
				ms = uint16(max(1, rtt.Round(time.Millisecond)/time.Millisecond))
			}
			ordered = append(ordered, ms)
		}
		changed := before.ForwardingReady != state.ForwardingReady
		// Signal the initial unready state and state changes immediately.
		// Periodic updates keep the directory entry fresh.
		if sent == 1 || changed {
			if err := encoder.Encode(struct {
				Probe int `json:"probe"`
				pathprobe.Readiness
			}{sent, state}); err != nil {
				return err
			}
		}
		if address != nil && (changed || now.Sub(lastReport) >= 5*time.Second) {
			// Keep only the latest unsent state if reporting falls behind.
			select {
			case <-updates:
			default:
			}
			updates <- state
			lastReport = now
		}
		before = state
		if sent == count {
			slices.Sort(samples)
			result := struct {
				Sent         int        `json:"sent"`
				Lost         int        `json:"lost"`
				P50MS        float64    `json:"p50Ms,omitempty"`
				P95MS        float64    `json:"p95Ms,omitempty"`
				RTTMS        []uint16   `json:"rttMs,omitempty"`
				WindowMS     int64      `json:"windowMs,omitempty"`
				DeadlineMS   int64      `json:"deadlineMs,omitempty"`
				PayloadBytes int        `json:"payloadBytes,omitempty"`
				MeasuredAt   *time.Time `json:"measuredAt,omitempty"`
				pathprobe.Readiness
			}{Sent: sent, Lost: sent - len(samples), Readiness: gate.State(time.Now())}
			if includeSamples {
				result.RTTMS = ordered
				result.WindowMS = now.Sub(started).Milliseconds()
				result.DeadlineMS = pathprobe.Timeout.Milliseconds()
				result.PayloadBytes = pathprobe.WireBytes
				end := now.UTC()
				result.MeasuredAt = &end
			}
			if len(samples) != 0 {
				result.P50MS = float64(samples[(len(samples)-1)/2]) / float64(time.Millisecond)
				result.P95MS = float64(samples[(95*len(samples)+99)/100-1]) / float64(time.Millisecond)
			}
			if err := encoder.Encode(result); err != nil {
				return err
			}
			if !result.ForwardingReady {
				return errors.New("path is not forwarding-ready")
			}
			return nil
		}
		select {
		case <-ctx.Done():
			return nil
		case <-ticker.C:
		}
	}
}

func run() error {
	listen := flag.String("listen", "", "explicit private IPv4:port for the probe responder")
	target := flag.String("target", "", "explicit IPv4:port for the approved forwarding probe")
	source := flag.String("source", "", "explicit local IPv4 source bound to the candidate path")
	node := flag.String("node", "", "relay ID for optional management reporting")
	origin := flag.String("management", "", "private routing management origin for status reports")
	managementSocket := flag.String("management-socket", "", "protected Unix socket for status reports")
	count := flag.Int("count", 0, "stop checking after this many probes (zero runs continuously)")
	includeSamples := flag.Bool("samples", false, "include chronological RTTs and measurement metadata in a finite check")
	flag.Parse()
	if flag.NArg() != 1 || *count < 0 || *count > 10000 || (*includeSamples && *count == 0) {
		return errors.New("expected serve or check with valid options")
	}
	if flag.Arg(0) == "serve-comparison" {
		key, err := comparison.ParseKey(os.Getenv("FLAGG_COMPARISON_PROBE_KEY"))
		if err != nil {
			return err
		}
		target, err := endpoint(*listen)
		if err != nil || target.Addr().IsUnspecified() {
			return errors.New("bind the exact authorized comparison address")
		}
		socket, err := net.ListenUDP("udp4", net.UDPAddrFromAddrPort(target))
		if err != nil {
			return err
		}
		defer socket.Close()
		return comparison.Serve(socket, target, key)
	}
	key, err := pathprobe.ParseKey(os.Getenv("FLAGG_PATH_PROBE_KEY"))
	if err != nil {
		return err
	}
	switch flag.Arg(0) {
	case "serve":
		addr, err := endpoint(*listen)
		if err != nil {
			return err
		}
		socket, err := net.ListenUDP("udp4", net.UDPAddrFromAddrPort(addr))
		if err != nil {
			return err
		}
		defer socket.Close()
		return pathprobe.Serve(socket, key)
	case "check":
		addr, err := endpoint(*target)
		if err != nil {
			return err
		}
		local, err := netip.ParseAddr(*source)
		if err != nil || !local.Is4() || local.IsUnspecified() {
			return errors.New("set -source to the IPv4 address on the candidate path")
		}
		var address *url.URL
		token := os.Getenv("FLAGG_PATH_REPORT_TOKEN")
		if *origin != "" || *managementSocket != "" {
			if !control.ApprovedID(*node) || !control.ValidToken(token) {
				return errors.New("set a private management origin, node ID and valid reporting token")
			}
			management := &url.URL{Scheme: "http", Host: "localhost"}
			if *managementSocket != "" {
				if *origin != "" || !filepath.IsAbs(*managementSocket) {
					return errors.New("set one management transport and use an absolute Unix socket path")
				}
			} else {
				management, err = control.ValidateURL(*origin, os.Getenv("FLAGG_DEV") == "1")
				if err != nil || (management.Path != "" && management.Path != "/") {
					return errors.New("set a private management origin with no path")
				}
			}
			address = management.JoinPath("internal", "v1", "nodes", *node, "forwarding")
		}
		ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
		defer cancel()
		return runCheck(ctx, addr, local, key, address, token, *managementSocket, *count, *includeSamples)
	default:
		return errors.New("expected serve or check")
	}
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
