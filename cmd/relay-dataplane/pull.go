//go:build linux

package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"net/url"
	"os"
	"os/signal"
	"path/filepath"
	"syscall"
	"time"

	"flagg.app/routing/internal/control"
	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/leases"
)

type controller struct {
	origin *url.URL
	token  string
	client *http.Client
	policy string
}

func (c controller) request(ctx context.Context, method, route string, body []byte) (*http.Response, error) {
	endpoint := c.origin.JoinPath(route).String()
	req, err := http.NewRequestWithContext(ctx, method, endpoint, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	req.Header.Set("Authorization", "Bearer "+c.token)
	req.Header.Set("X-Flagg-Relay-Policy", c.policy)
	if body != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	return c.client.Do(req)
}

func (c controller) fetch(ctx context.Context, node string) ([]leases.Delivery, error) {
	res, err := c.request(ctx, http.MethodGet, "internal/v1/nodes/"+node+"/lease-commands", nil)
	if err != nil {
		return nil, err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("lease queue returned %d", res.StatusCode)
	}
	const maxQueue = 216 * 1024
	raw, err := io.ReadAll(io.LimitReader(res.Body, maxQueue+1))
	if err != nil || len(raw) > maxQueue {
		return nil, errors.New("invalid size for relay lease queue")
	}
	var payload struct {
		Commands []leases.Delivery `json:"commands"`
	}
	if err := json.Unmarshal(raw, &payload); err != nil || len(payload.Commands) > 16 {
		return nil, errors.New("invalid relay lease queue")
	}
	return payload.Commands, nil
}

func (c controller) acknowledge(ctx context.Context, permit dataplane.Permit) error {
	body, err := json.Marshal(leases.Receipt{SessionID: permit.SessionID,
		Sequence: permit.Sequence, PolicySHA256: permit.PolicySHA256, Action: permit.Action})
	if err != nil {
		return err
	}
	res, err := c.request(ctx, http.MethodPost, "internal/v1/nodes/"+permit.Node+"/lease-receipts", body)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusNoContent {
		return fmt.Errorf("lease receipt returned %d", res.StatusCode)
	}
	return nil
}

func pull(config dataplane.Config, statePath string) error {
	token := os.Getenv("RELAY_TOKEN")
	if !control.ValidToken(token) {
		return errors.New("configure the relay credential and private routing management origin")
	}
	transport := http.DefaultTransport.(*http.Transport).Clone()
	transport.Proxy = nil
	defer transport.CloseIdleConnections()
	origin, err := managementOrigin(transport)
	if err != nil {
		return err
	}
	c := controller{origin: origin, token: token, policy: config.Digest, client: &http.Client{
		Timeout: 3 * time.Second, Transport: transport,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
	ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer cancel()
	log.Printf("polling lease commands for %s", config.Node)
	ticker := time.NewTicker(time.Second)
	defer ticker.Stop()
	for {
		if err := applyDeliveries(ctx, c, config, statePath); err != nil && ctx.Err() == nil {
			log.Printf("relay command delivery: %v", err)
		}
		select {
		case <-ctx.Done():
			return nil
		case <-ticker.C:
		}
	}
}

func managementOrigin(transport *http.Transport) (*url.URL, error) {
	origin := os.Getenv("ROUTING_MANAGEMENT_ORIGIN")
	if socket := os.Getenv("ROUTING_MANAGEMENT_SOCKET"); socket != "" {
		if !filepath.IsAbs(socket) {
			return nil, errors.New("use an absolute Unix socket path")
		}
		dialer := net.Dialer{Timeout: 2 * time.Second}
		transport.DialContext = func(ctx context.Context, _, _ string) (net.Conn, error) {
			return dialer.DialContext(ctx, "unix", socket)
		}
		if origin == "" {
			return &url.URL{Scheme: "http", Host: "localhost"}, nil
		}
		return control.ValidateURL(origin, false)
	}
	value, err := control.ValidateURL(origin, os.Getenv("FLAGG_DEV") == "1")
	if err != nil {
		return nil, errors.New("configure the private routing management origin")
	}
	return value, nil
}

func applyDeliveries(ctx context.Context, c controller, config dataplane.Config, statePath string) error {
	if config.ManagedPeers {
		if err := dataplane.PolicyReady(config); err != nil {
			return err
		}
	}
	batch, err := c.fetch(ctx, config.Node)
	if err != nil {
		return err
	}
	for _, command := range batch {
		if ctx.Err() != nil {
			return ctx.Err()
		}
		if command.Action != "grant" && command.Action != "revoke" {
			log.Printf("rejected unsupported relay command")
			continue
		}
		permit, err := dataplane.ApplyManaged(config, statePath, command.Token, command.Action == "revoke")
		if err != nil {
			log.Printf("relay command application failed: %v", err)
			continue
		}
		if err := c.acknowledge(ctx, permit); err != nil {
			log.Printf("relay command %d acknowledgment failed: %v", permit.Sequence, err)
		}
	}
	return nil
}
