package clienttunnel

import (
	"context"
	"crypto/ecdh"
	"crypto/ed25519"
	"encoding/base64"
	"errors"
	"net"
	"net/netip"
	"sync"
	"time"

	"flagg.app/routing/internal/comparison"
	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/leases"
)

// Measure verifies all authorizations before sending any traffic, then runs
// the direct and WireGuard paths over the same target and paced window.
func Measure(ctx context.Context, attempt string, tokens []string, private *ecdh.PrivateKey,
	authority ed25519.PublicKey, requestedRound int, priorSource netip.Addr) (comparison.Measurements, error) {
	result := comparison.Measurements{Round: 1}
	if private == nil || len(tokens) < 2 || len(tokens) > comparison.MaxRelays+1 {
		return result, errors.New("unexpected comparison path count")
	}
	peer := base64.StdEncoding.EncodeToString(private.PublicKey().Bytes())
	probes := make([]comparison.Probe, len(tokens))
	now := time.Now()
	start := now.Add(100 * time.Millisecond)
	var target netip.AddrPort
	var validUntil, readyAt time.Time
	seen := make(map[string]bool)
	var direct int
	for i, token := range tokens {
		probe, err := comparison.VerifyProbe(token, authority, attempt, peer, now)
		if err != nil || seen[probe.ProbeID] {
			return result, errors.New("invalid or repeated comparison authorization")
		}
		seen[probe.ProbeID] = true
		if i == 0 {
			target, validUntil, readyAt = probe.Target, probe.ValidUntil, probe.ReadyAt
			result.Round = probe.Round
		}
		if probe.Round != result.Round || probe.Target != target || !probe.ValidUntil.Equal(validUntil) || !probe.ReadyAt.Equal(readyAt) {
			return result, errors.New("comparison paths do not share their target and observation window")
		}
		if !probe.Transport.Endpoint.IsValid() {
			direct++
		}
		probes[i] = probe
	}
	if direct != 1 || (requestedRound != 0 && requestedRound != result.Round) {
		return result, errors.New("comparison requires one direct path and the authorized round")
	}
	if readyAt.After(start) {
		start = readyAt
	}
	ctx, cancel := context.WithDeadline(ctx, validUntil)
	defer cancel()
	local, err := comparisonSource(ctx, target)
	if err != nil {
		return result, err
	}
	if priorSource.IsValid() && priorSource != local {
		return result, errors.New("the source network changed between comparison rounds")
	}
	result.Source = local
	if !start.Add(comparison.Window).Before(validUntil) {
		if result.Round == 2 && priorSource.IsValid() {
			result.UsePrior = true
			result.Paths = []comparison.Evidence{}
			return result, nil
		}
		return result, errors.New("comparison authorization has insufficient time remaining")
	}
	go func() {
		ticker := time.NewTicker(comparison.Interval)
		defer ticker.Stop()
		for {
			select {
			case <-ctx.Done():
				return
			case <-ticker.C:
				current, err := comparisonSource(ctx, target)
				if err != nil || current != local {
					cancel()
					return
				}
			}
		}
	}()
	result.Paths = make([]comparison.Evidence, len(probes))
	var group sync.WaitGroup
	for i, probe := range probes {
		group.Go(func() {
			result.Paths[i] = measurePath(ctx, private, probe, start)
		})
	}
	group.Wait()
	if err := ctx.Err(); err != nil {
		return comparison.Measurements{}, err
	}
	if current, err := comparisonSource(ctx, target); err != nil || current != local {
		return comparison.Measurements{}, errors.New("the source network changed during comparison")
	}
	return result, nil
}

func comparisonSource(ctx context.Context, target netip.AddrPort) (netip.Addr, error) {
	// A UDP connect selects the OS route without sending a comparison packet.
	// Use the same source IP, allowing the OS to choose a fresh local port.
	socket, err := (&net.Dialer{}).DialContext(ctx, "udp4", target.String())
	if err != nil {
		return netip.Addr{}, err
	}
	defer socket.Close()
	local, err := netip.ParseAddrPort(socket.LocalAddr().String())
	return local.Addr(), err
}

func measurePath(ctx context.Context, key *ecdh.PrivateKey, probe comparison.Probe, start time.Time) comparison.Evidence {
	evidence := comparison.Evidence{PathID: probe.ProbeID, Samples: make([]comparison.Sample, comparison.Count)}
	var socket net.Conn
	var err error
	if probe.Transport.Endpoint.IsValid() {
		tunnel, network, openErr := Open(key, leases.ClientGrant{
			Address: probe.Address, Endpoint: probe.Transport.Endpoint, RelayKey: probe.Transport.RelayKey,
			Destinations: []dataplane.Target{{Address: probe.Target.Addr(), Protocol: "udp", Port: probe.Target.Port()}},
		})
		if openErr != nil {
			return evidence
		}
		defer tunnel.Close()
		socket, err = network.DialUDPAddrPort(netip.AddrPort{}, probe.Target)
	} else {
		socket, err = (&net.Dialer{}).DialContext(ctx, "udp4", probe.Target.String())
	}
	if err != nil {
		return evidence
	}
	defer socket.Close()
	defer context.AfterFunc(ctx, func() { _ = socket.Close() })()
	var response [comparison.WireBytes + 1]byte
	// Give WireGuard time to establish the peer before taking measurements.
	// Warmups use separate tickets that cannot count as measured replies.
	for i, encoded := range probe.Warmups {
		warmAt := probe.ReadyAt.Add(comparison.WarmupOffset(i))
		if !waitForProbe(ctx, warmAt) || !time.Now().Before(probe.ReadyAt) {
			break
		}
		raw, _ := base64.RawURLEncoding.Strict().DecodeString(encoded)
		_ = socket.SetWriteDeadline(probe.ReadyAt)
		_, _ = socket.Write(raw)
	}
	for i, encoded := range probe.Tickets {
		raw, err := base64.RawURLEncoding.Strict().DecodeString(encoded)
		if err != nil || len(raw) != comparison.WireBytes {
			return evidence
		}
		at := start.Add(time.Duration(i) * comparison.Interval)
		if !waitForProbe(ctx, at) {
			return evidence
		}
		if time.Since(at) >= comparison.Deadline {
			continue
		}
		begin := time.Now()
		if socket.SetDeadline(at.Add(comparison.Deadline)) != nil {
			continue
		}
		if _, err := socket.Write(raw); err != nil {
			continue
		}
		for {
			n, err := socket.Read(response[:])
			if err != nil {
				break
			}
			if comparison.MatchTicketHeader(comparison.Packet(raw), response[:n]) {
				elapsed := max(1, time.Since(begin).Milliseconds())
				if elapsed <= comparison.Deadline.Milliseconds() {
					evidence.Samples[i] = comparison.Sample{
						RTTMS: uint16(elapsed), Receipt: base64.RawURLEncoding.EncodeToString(response[:n]),
					}
				}
				break
			}
		}
	}
	return evidence
}

func waitForProbe(ctx context.Context, at time.Time) bool {
	timer := time.NewTimer(time.Until(at))
	defer timer.Stop()
	select {
	case <-ctx.Done():
		return false
	case <-timer.C:
		return true
	}
}
