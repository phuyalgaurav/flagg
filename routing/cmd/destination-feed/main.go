package main

import (
	"bytes"
	"context"
	"crypto/ed25519"
	"errors"
	"flag"
	"fmt"
	"log"
	"net"
	"net/http"
	"net/url"
	"os"
	"os/signal"
	"path/filepath"
	"slices"
	"syscall"
	"time"

	"flagg.app/routing/internal/destinationfeed"
)

const valveInterval = time.Hour

func run() error {
	configPath := flag.String("config", "/etc/flagg-destinations/feed.json", "read-only destination source configuration")
	state := flag.String("state", "/var/lib/flagg-destinations", "private persistent snapshot directory")
	seed := flag.String("seed", "", "private Ed25519 key for destination updates")
	control := flag.String("controller", "", "HTTPS management origin")
	controlSocket := flag.String("controller-socket", "", "local controller Unix socket")
	reviewOrigin := flag.String("review-origin", os.Getenv("FLAGG_DESTINATION_REVIEW_ORIGIN"), "Django review HTTPS origin")
	reviewToken := flag.String("review-token-file", "", "private Django review reader credential")
	once := flag.Bool("once", false, "refresh once and exit")
	flag.Parse()
	if *reviewToken == "" && *reviewOrigin != "" && os.Getenv("CREDENTIALS_DIRECTORY") != "" {
		*reviewToken = filepath.Join(os.Getenv("CREDENTIALS_DIRECTORY"), "review-reader")
	}
	reviewAPI, err := destinationfeed.LoadReviewAPI(*reviewOrigin, *reviewToken)
	if err != nil {
		return err
	}
	config, err := destinationfeed.Load(*configPath)
	if err != nil {
		return err
	}
	key, err := destinationfeed.ReadSigner(*seed)
	if err != nil {
		return err
	}
	endpoint, uploader, err := controllerTransport(*control, *controlSocket, config.Node)
	if err != nil {
		return err
	}
	path := filepath.Join(*state, "snapshot.token")
	last := destinationfeed.Snapshot{Node: config.Node, Profiles: make(map[string]destinationfeed.Entry)}
	if raw, err := destinationfeed.ReadFile(path, destinationfeed.MaxDocumentSize); err == nil {
		saved, err := destinationfeed.Verify(raw, key.Public().(ed25519.PublicKey), config, time.Now())
		if err == nil {
			last = saved
		} else {
			log.Printf("stored destination snapshot ignored: %v", err)
		}
	} else if !errors.Is(err, os.ErrNotExist) {
		return err
	}
	client := &http.Client{Timeout: 10 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGTERM, os.Interrupt)
	defer stop()
	reload := make(chan os.Signal, 1)
	signal.Notify(reload, syscall.SIGHUP)
	defer signal.Stop(reload)

	force := *once
	for {
		next, signed, failures, err := refresh(ctx, client, reviewAPI, config, last, key, path, force)
		if err != nil {
			return err
		}
		last = next
		delay := nextDelay(config, last, time.Now(), failures)
		if endpoint != nil {
			if err := upload(ctx, uploader, endpoint, signed); err != nil {
				log.Printf("destination update unavailable: %v", err)
				if *once {
					return err
				}
				delay = min(delay, time.Minute)
			}
		}
		if *once {
			if failures {
				return errors.New("one or more destination sources failed")
			}
			return nil
		}
		select {
		case <-ctx.Done():
			return nil
		case <-reload:
			force = true
		case <-time.After(delay):
			force = false
		}
	}
}

func controllerTransport(origin, socket, node string) (*url.URL, *http.Client, error) {
	client := &http.Client{
		Timeout:       10 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}
	var endpoint *url.URL
	switch {
	case socket != "":
		if origin != "" || !filepath.IsAbs(socket) {
			return nil, nil, errors.New("configure either HTTPS or an absolute controller socket path")
		}
		dialer := net.Dialer{Timeout: 2 * time.Second}
		client.Transport = &http.Transport{
			DialContext: func(ctx context.Context, _, _ string) (net.Conn, error) {
				return dialer.DialContext(ctx, "unix", socket)
			},
		}
		endpoint = &url.URL{Scheme: "http", Host: "localhost"}
	case origin != "":
		var err error
		endpoint, err = url.Parse(origin)
		if err != nil || endpoint.Scheme != "https" || endpoint.Hostname() == "" ||
			endpoint.User != nil || endpoint.RawQuery != "" || endpoint.Fragment != "" {
			return nil, nil, errors.New("expected a trusted HTTPS controller origin")
		}
	default:
		return nil, client, nil
	}
	return endpoint.JoinPath("internal", "v1", "nodes", node, "lease-commands"), client, nil
}

func due(rule destinationfeed.Rule, entry destinationfeed.Entry) time.Time {
	if rule.AppID != 0 {
		return entry.ObservedAt.Add(valveInterval)
	}
	if rule.ReviewedCapture != "" {
		return entry.ObservedAt.Add(min(time.Minute, entry.FreshUntil.Sub(entry.ObservedAt)/2))
	}
	return entry.ObservedAt.Add(entry.FreshUntil.Sub(entry.ObservedAt) / 2)
}

func nextDelay(config destinationfeed.Config, snapshot destinationfeed.Snapshot, now time.Time, failures bool) time.Duration {
	delay := valveInterval
	for id, rule := range config.Rules {
		delay = min(delay, due(rule, snapshot.Profiles[id]).Sub(now))
	}
	if failures && delay < time.Minute {
		return time.Minute
	}
	return max(5*time.Second, delay)
}

func refresh(ctx context.Context, client *http.Client, reviewAPI *destinationfeed.ReviewAPI, config destinationfeed.Config, last destinationfeed.Snapshot, key ed25519.PrivateKey, path string, force bool) (destinationfeed.Snapshot, []byte, bool, error) {
	now := time.Now().UTC()
	next := destinationfeed.Snapshot{Node: config.Node, ObservedAt: now, Profiles: make(map[string]destinationfeed.Entry)}
	collector := destinationfeed.NewCollector(client)
	collector.ReviewAPI = reviewAPI
	failures := false
	changed := false
	refreshed := 0
	for id, rule := range config.Rules {
		previous := last.Profiles[id]
		if !force && due(rule, previous).After(now) && previous.FreshUntil.After(now) {
			next.Profiles[id] = previous
			continue
		}
		entry, err := collector.Fetch(ctx, rule, time.Now().UTC())
		if err != nil {
			log.Printf("destination source %s: %v", id, err)
			failures = true
			if previous.FreshUntil.After(now) {
				next.Profiles[id] = previous
			}
			continue
		}
		changed = changed || !slices.Equal(previous.Targets, entry.Targets)
		refreshed++
		next.Profiles[id] = entry
	}
	next.ObservedAt = time.Now().UTC()
	token, err := destinationfeed.Sign(next, key)
	if err == nil {
		err = writeSnapshot(path, token)
	}
	if err == nil && (refreshed > 0 || len(last.Profiles) != len(next.Profiles)) {
		log.Printf("destination snapshot profiles=%d refreshed=%d changed=%t", len(next.Profiles), refreshed, changed)
	}
	return next, token, failures, err
}

func writeSnapshot(path string, token []byte) error {
	file, err := os.CreateTemp(filepath.Dir(path), ".destination-snapshot-*")
	if err != nil {
		return err
	}
	defer os.Remove(file.Name())
	defer file.Close()
	if _, err := file.Write(token); err != nil {
		return err
	}
	if err := file.Sync(); err != nil {
		return err
	}
	if err := file.Close(); err != nil {
		return err
	}
	return os.Rename(file.Name(), path)
}

func upload(ctx context.Context, client *http.Client, endpoint *url.URL, body []byte) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint.String(), bytes.NewReader(body))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/vnd.flagg.destinations")
	resp, err := client.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusNoContent {
		return fmt.Errorf("controller returned HTTP %d", resp.StatusCode)
	}
	return nil
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
