package comparison

import (
	"bytes"
	"crypto/ed25519"
	"encoding/base64"
	"encoding/json"
	"errors"
	"io"
	"strings"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/leases"
)

func VerifyProbe(raw string, key ed25519.PublicKey, attempt, peer string, now time.Time) (Probe, error) {
	var probe Probe
	body, sig, ok := strings.Cut(raw, ".")
	if !ok || len(raw) > 6000 || len(key) != ed25519.PublicKeySize {
		return probe, errors.New("invalid comparison authorization envelope")
	}
	payload, err := base64.RawURLEncoding.Strict().DecodeString(body)
	signature, sigErr := base64.RawURLEncoding.Strict().DecodeString(sig)
	if err != nil || sigErr != nil || !ed25519.Verify(key, payload, signature) {
		return probe, errors.New("invalid comparison authorization signature")
	}
	decoder := json.NewDecoder(bytes.NewReader(payload))
	decoder.DisallowUnknownFields()
	if decoder.Decode(&probe) != nil || decoder.Decode(new(any)) != io.EOF {
		return Probe{}, errors.New("invalid comparison authorization")
	}
	if probe.Round < 1 || probe.Round > MaxRounds || probe.Purpose != Policy || !leases.ValidRequestID(probe.AttemptID) || probe.AttemptID != attempt ||
		!leases.ValidRequestID(probe.ProbeID) || probe.PeerKey != peer || !dataplane.ValidPeerKey(peer) ||
		!dataplane.ValidPublicIPv4(probe.Target.Addr()) || probe.Target.Port() < 1024 ||
		len(probe.Tickets) != Count || !now.Before(probe.ValidUntil) || probe.ValidUntil.Sub(now) > AttemptTTL ||
		probe.ReadyAt.IsZero() || !probe.ReadyAt.Add(Window).Before(probe.ValidUntil) ||
		probe.Address.IsValid() != probe.Transport.Endpoint.IsValid() {
		return Probe{}, errors.New("comparison authorization scope or window is invalid")
	}
	if probe.Transport.Endpoint.IsValid() {
		if len(probe.Warmups) != WarmupCount {
			return Probe{}, errors.New("invalid comparison warmup count")
		}
		for _, encoded := range probe.Warmups {
			warmup, err := base64.RawURLEncoding.Strict().DecodeString(encoded)
			if err != nil || len(warmup) != WireBytes {
				return Probe{}, errors.New("invalid comparison warmup ticket")
			}
		}
		if !dataplane.ValidPublicIPv4(probe.Transport.Endpoint.Addr()) || probe.Transport.Endpoint.Port() == 0 ||
			!dataplane.ValidPeerKey(probe.Transport.RelayKey) || !probe.Address.Addr().IsPrivate() ||
			!probe.Address.Addr().Is4() || probe.Address.Bits() != 32 || probe.Transport.TrafficScope != "" {
			return Probe{}, errors.New("invalid comparison tunnel scope")
		}
	}
	if !probe.Transport.Endpoint.IsValid() && (len(probe.Warmups) != 0 || probe.Transport != (leases.TunnelMaterial{})) {
		return Probe{}, errors.New("invalid direct comparison path")
	}
	return probe, nil
}

func MatchTicketHeader(ticket Packet, response []byte) bool {
	return len(response) == WireBytes && bytes.Equal(ticket[:macOffset], response[:macOffset])
}
