// relay-pilot runs an authenticated deployment check through a managed WireGuard
// peer. Its userspace network only carries the pilot's own probe datagrams.
package main

import (
	"context"
	"crypto/ecdh"
	"crypto/ed25519"
	"crypto/rand"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"log"
	"net/http"
	"net/netip"
	"net/url"
	"os"
	"os/signal"
	"regexp"
	"slices"
	"strings"
	"syscall"
	"time"

	"flagg.app/routing/internal/clienttunnel"
	"flagg.app/routing/internal/comparison"
	"flagg.app/routing/internal/control"
	"flagg.app/routing/internal/leases"
	"flagg.app/routing/internal/pathprobe"
)

var credentialFormat = regexp.MustCompile(`^frt1_[A-Za-z0-9_-]{43}$`)
var uuidFormat = regexp.MustCompile(`^[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}$`)

type broker struct {
	decision string
	startID  string
	origin   *url.URL
	token    string
	client   *http.Client
}

type reply struct {
	Error           string    `json:"error"`
	SessionID       string    `json:"sessionId"`
	State           string    `json:"state"`
	ForwardingUntil time.Time `json:"forwardingUntil"`
	ClientGrant     string    `json:"clientGrant"`
	FreeRemaining   int       `json:"freeRemaining"`
}

func (b broker) request(ctx context.Context, route string, payload map[string]string) (reply, error) {
	var result reply
	method := http.MethodGet
	var body io.Reader
	if payload != nil {
		method = http.MethodPost
		encoded, err := json.Marshal(payload)
		if err != nil {
			return result, err
		}
		body = strings.NewReader(string(encoded))
	}
	base := "routing/v1/sessions"
	if b.decision != "" {
		base = "routing/v2/sessions"
	}
	req, err := http.NewRequestWithContext(ctx, method, b.origin.JoinPath(base, route).String(), body)
	if err != nil {
		return result, err
	}
	req.Header.Set("Authorization", "Bearer "+b.token)
	req.Header.Set("Content-Type", "application/json")
	resp, err := b.client.Do(req)
	if err != nil {
		return result, err
	}
	defer resp.Body.Close()
	raw, err := io.ReadAll(io.LimitReader(resp.Body, 32*1024+1))
	if err != nil || len(raw) > 32*1024 || json.Unmarshal(raw, &result) != nil {
		return reply{}, errors.New("invalid session broker response")
	}
	if resp.StatusCode != http.StatusOK {
		return result, fmt.Errorf("session broker returned HTTP %d", resp.StatusCode)
	}
	return result, nil
}

func requestID() string {
	raw := make([]byte, 16)
	rand.Read(raw)
	raw[6], raw[8] = raw[6]&0x0f|0x40, raw[8]&0x3f|0x80
	digits := hex.EncodeToString(raw)
	return digits[:8] + "-" + digits[8:12] + "-" + digits[12:16] + "-" + digits[16:20] + "-" + digits[20:]
}

func readKey(path string) ([]byte, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	raw, err := io.ReadAll(io.LimitReader(f, 128))
	if err != nil {
		return nil, err
	}
	key, err := base64.StdEncoding.Strict().DecodeString(strings.TrimSpace(string(raw)))
	if err != nil || len(key) != 32 {
		return nil, errors.New("expected a base64-encoded 32 byte key")
	}
	return key, nil
}

func createKey(path string) error {
	key, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		return err
	}
	f, err := os.OpenFile(path, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0600)
	if err != nil {
		return err
	}
	defer f.Close()
	if _, err := fmt.Fprintln(f, base64.StdEncoding.EncodeToString(key.Bytes())); err != nil {
		return err
	}
	if err := f.Close(); err != nil {
		return err
	}
	fmt.Println(base64.StdEncoding.EncodeToString(key.PublicKey().Bytes()))
	return nil
}

type route struct {
	game, region, relay string
}

func (r route) provision(ctx context.Context, b broker, id string) (reply, error) {
	body := map[string]string{
		"requestId": requestID(), "gameId": r.game, "gameRegion": r.region, "relayId": r.relay,
	}
	action := "start"
	if b.decision != "" {
		if id == "" {
			id := b.startID
			if id == "" {
				id = requestID()
			}
			return b.request(ctx, action, map[string]string{"requestId": id, "decisionToken": b.decision})
		}
		return b.request(ctx, "renew", map[string]string{"requestId": requestID(), "sessionId": id})
	}
	if id != "" {
		action = "renew"
		body["sessionId"] = id
	}
	return b.request(ctx, action, body)
}

func (r route) verify(result reply, authority ed25519.PublicKey, peer string, target netip.AddrPort) (leases.ClientGrant, error) {
	grant, err := leases.VerifyClientGrant(result.ClientGrant, authority, time.Now())
	if err != nil {
		return grant, err
	}
	if grant.PeerKey != peer || grant.SessionID != result.SessionID || grant.GameID != r.game ||
		grant.GameRegion != r.region || grant.RelayID != r.relay {
		return grant, errors.New("signed client grant does not match the enrolled peer and route")
	}
	for _, allowed := range grant.Destinations {
		if allowed.Address == target.Addr() && allowed.Protocol == "udp" &&
			target.Port() >= allowed.Port && target.Port() <= max(allowed.Port, allowed.PortEnd) {
			return grant, nil
		}
	}
	return grant, errors.New("probe target is outside the signed tunnel grant")
}

func waitForForwarding(ctx context.Context, b broker, grant leases.ClientGrant) error {
	deadline := grant.ValidUntil.Add(-time.Second)
	for time.Now().Before(deadline) && ctx.Err() == nil {
		status, err := b.request(ctx, grant.SessionID, nil)
		if err == nil && status.SessionID == grant.SessionID && status.State == "ready" &&
			!status.ForwardingUntil.Before(grant.ValidUntil) {
			return nil
		}
		select {
		case <-ctx.Done():
			return ctx.Err()
		case <-time.After(200 * time.Millisecond):
		}
	}
	return errors.New("relay did not acknowledge the forwarding interval")
}

func stop(b broker, session string) error {
	ctx, cancel := context.WithTimeout(context.Background(), 14*time.Second)
	defer cancel()
	_, _ = b.request(ctx, "stop", map[string]string{"requestId": requestID(), "sessionId": session})
	for ctx.Err() == nil {
		status, err := b.request(ctx, session, nil)
		if err == nil && (status.State == "stopped" || status.State == "expired") {
			return nil
		}
		select {
		case <-ctx.Done():
		case <-time.After(250 * time.Millisecond):
		}
	}
	return errors.New("relay release could not be confirmed")
}

func exercise(ctx context.Context, b broker, r route, authority ed25519.PublicKey, private *ecdh.PrivateKey, target netip.AddrPort, key pathprobe.Key) (resultErr error) {
	peer := base64.StdEncoding.EncodeToString(private.PublicKey().Bytes())
	first, err := r.provision(ctx, b, "")
	if err != nil {
		return err
	}
	if !uuidFormat.MatchString(first.SessionID) {
		return errors.New("broker returned an invalid session ID")
	}
	stopped := false
	defer func() {
		if stopped {
			return
		}
		if err := stop(b, first.SessionID); err != nil {
			resultErr = errors.Join(resultErr, err)
		} else {
			fmt.Println("Session release confirmed")
		}
	}()

	grant, err := r.verify(first, authority, peer, target)
	if err != nil {
		return err
	}
	if err := waitForForwarding(ctx, b, grant); err != nil {
		return err
	}
	tunnel, network, err := clienttunnel.Open(private, grant)
	if err != nil {
		return err
	}
	defer tunnel.Close()
	socket, err := network.DialUDPAddrPort(netip.AddrPort{}, target)
	if err != nil {
		return err
	}
	defer socket.Close()

	probe := func(limit time.Time) (time.Duration, error) {
		for time.Now().Before(limit) && ctx.Err() == nil {
			if rtt, err := pathprobe.RoundTrip(socket, key); err == nil {
				return rtt, nil
			}
		}
		return 0, errors.New("no authenticated probe reply through the tunnel")
	}
	firstDeadline := grant.ValidUntil.Add(-5 * time.Second)
	if elapsedBound := time.Now().Add(4 * time.Second); elapsedBound.Before(firstDeadline) {
		firstDeadline = elapsedBound
	}
	firstRTT, err := probe(firstDeadline)
	if err != nil {
		return err
	}
	fmt.Printf("Forwarding confirmed · probe RTT %s\n", firstRTT.Round(time.Microsecond))
	// Leave enough time for command delivery before the previous grant closes.
	select {
	case <-ctx.Done():
		return ctx.Err()
	case <-time.After(time.Until(grant.ValidUntil.Add(-6 * time.Second))):
	}
	renewed, err := r.provision(ctx, b, grant.SessionID)
	if err != nil {
		return err
	}
	next, err := r.verify(renewed, authority, peer, target)
	if err != nil {
		return err
	}
	if next.SessionID != grant.SessionID || next.Sequence <= grant.Sequence ||
		next.Address != grant.Address || next.Endpoint != grant.Endpoint || next.RelayKey != grant.RelayKey ||
		next.Profile != grant.Profile || next.PolicySHA256 != grant.PolicySHA256 ||
		!next.ValidUntil.After(grant.ValidUntil) || !slices.Equal(next.Destinations, grant.Destinations) {
		return errors.New("renewal did not preserve and extend the verified route")
	}
	if err := waitForForwarding(ctx, b, next); err != nil {
		return err
	}
	// Prove continuity after the original forwarding window has actually closed.
	timer := time.NewTimer(time.Until(grant.ValidUntil.Add(100 * time.Millisecond)))
	defer timer.Stop()
	select {
	case <-ctx.Done():
		return ctx.Err()
	case <-timer.C:
	}
	rtt, err := probe(next.ValidUntil)
	if err != nil {
		return err
	}
	fmt.Printf("Renewal confirmed past original deadline · probe RTT %s\n", rtt.Round(time.Microsecond))
	if err := stop(b, grant.SessionID); err != nil {
		return err
	}
	stopped = true
	for range 3 {
		if _, err := pathprobe.RoundTrip(socket, key); err == nil {
			return errors.New("probe still forwarded after the relay confirmed revocation")
		}
	}
	fmt.Println("Session release confirmed · forwarding blocked after revocation")
	return nil
}

func run() error {
	keyFile := flag.String("device-key", "", "private WireGuard key file in the current user's protected directory")
	makeKey := flag.Bool("keygen", false, "create the device key and print its public key")
	authorityFile := flag.String("authority-key", "", "trusted relay authority public key file")
	originFlag := flag.String("origin", "https://backend.flagg.dankey.tech", "Django API origin")
	game := flag.String("game", "", "authorized game ID")
	region := flag.String("region", "", "game server region")
	relay := flag.String("relay", "", "relay ID")
	targetFlag := flag.String("target", "", "authorized controlled UDP responder IPv4:port")
	measurePlan := flag.String("measure-plan", "", "run the signed comparison authorizations in this JSON plan")
	flag.Parse()
	if *keyFile == "" {
		return errors.New("set -device-key")
	}
	if *makeKey {
		return createKey(*keyFile)
	}
	rawKey, err := readKey(*keyFile)
	if err != nil {
		return err
	}
	private, err := ecdh.X25519().NewPrivateKey(rawKey)
	clear(rawKey)
	if err != nil {
		return err
	}
	authority, err := readKey(*authorityFile)
	if err != nil {
		return err
	}
	if *measurePlan != "" {
		return runComparison(*measurePlan, private, authority)
	}
	origin, err := control.ValidateURL(*originFlag, true)
	if err != nil || (origin.Scheme == "http" && origin.Hostname() != "127.0.0.1") {
		return errors.New("use HTTPS or an isolated IPv4 loopback development API")
	}
	target, err := netip.ParseAddrPort(*targetFlag)
	if err != nil || !target.Addr().Is4() || target.Port() == 0 ||
		!control.ApprovedID(*game) || !control.ApprovedID(*region) || !control.ApprovedID(*relay) {
		return errors.New("set the approved game, game region, relay and numeric probe target")
	}
	key, err := pathprobe.ParseKey(os.Getenv("FLAGG_PATH_PROBE_KEY"))
	if err != nil {
		return err
	}
	token := os.Getenv("FLAGG_DEVICE_TOKEN")
	if !credentialFormat.MatchString(token) {
		return errors.New("set the enrolled device bearer credential in FLAGG_DEVICE_TOKEN")
	}
	transport := http.DefaultTransport.(*http.Transport).Clone()
	transport.Proxy = nil
	b := broker{origin: origin, token: token, decision: os.Getenv("FLAGG_ROUTE_DECISION"), startID: os.Getenv("FLAGG_ROUTE_REQUEST_ID"), client: &http.Client{
		Transport: transport, Timeout: 3 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
	defer transport.CloseIdleConnections()
	ctx, release := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer release()
	ctx, cancel := context.WithTimeout(ctx, 75*time.Second)
	defer cancel()
	return exercise(ctx, b, route{*game, *region, *relay}, authority, private, target, key)
}

func runComparison(path string, private *ecdh.PrivateKey, authority ed25519.PublicKey) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	var plan struct {
		AttemptID string `json:"attemptId"`
		Probes    []struct {
			Authorization string `json:"authorization"`
		} `json:"probes"`
	}
	if err := json.NewDecoder(io.LimitReader(file, 32*1024)).Decode(&plan); err != nil {
		return err
	}
	tokens := make([]string, 0, len(plan.Probes))
	for _, probe := range plan.Probes {
		tokens = append(tokens, probe.Authorization)
	}
	ctx, release := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer release()
	ctx, cancel := context.WithTimeout(ctx, comparison.AttemptTTL)
	defer cancel()
	measurements, err := clienttunnel.Measure(ctx, plan.AttemptID, tokens, private, authority, 0, netip.Addr{})
	if err != nil {
		return err
	}
	return json.NewEncoder(os.Stdout).Encode(measurements)
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
