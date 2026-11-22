package dataplane

import (
	"bytes"
	"crypto/ed25519"
	"encoding/base64"
	"errors"
	"fmt"
	"net/netip"
	"strings"
	"time"
)

const maxLease = 60 * time.Second
const DeadlineGuard = 3 * time.Second
const MaxPermitSize = 12 * 1024

type Permit struct {
	Action         string     `json:"action,omitempty"`
	SessionID      string     `json:"sessionId,omitempty"`
	PolicySHA256   string     `json:"policySha256"`
	Version        int        `json:"version"`
	Node           string     `json:"node"`
	PolicyRevision string     `json:"policyRevision"`
	PeerKey        string     `json:"peerKey"`
	Address        netip.Addr `json:"address"`
	Profile        string     `json:"profile"`
	Sequence       uint64     `json:"sequence"`
	NotBefore      time.Time  `json:"notBefore"`
	Expires        time.Time  `json:"expires"`
	Destinations   []Target   `json:"destinations,omitempty"`
}

// VerifyPermit authenticates the serialized payload before parsing it. The
// dedicated authority key is never shared with WireGuard or website auth.
func VerifyPermit(config Config, token string, now time.Time) (Permit, error) {
	return verifyCommand(config, token, now, false)
}

func verifyCommand(config Config, token string, now time.Time, revoke bool) (Permit, error) {
	raw, signature, ok := strings.Cut(strings.TrimSpace(token), ".")
	if !ok || len(token) > MaxPermitSize {
		return Permit{}, errors.New("invalid permit envelope")
	}
	payload, err := base64.RawURLEncoding.Strict().DecodeString(raw)
	if err != nil {
		return Permit{}, errors.New("invalid permit encoding")
	}
	sig, err := base64.RawURLEncoding.Strict().DecodeString(signature)
	key, keyErr := decodeKey(config.AuthorityKey)
	if err != nil || keyErr != nil || !ed25519.Verify(key, payload, sig) {
		return Permit{}, errors.New("invalid permit signature")
	}
	var permit Permit
	if err := strictJSON(bytes.NewReader(payload), &permit); err != nil {
		return Permit{}, fmt.Errorf("permit: %w", err)
	}
	if permit.Version != 1 || permit.Node != config.Node || permit.PolicyRevision != config.PolicyRevision ||
		permit.PolicySHA256 != config.Digest || permit.Sequence == 0 {
		return Permit{}, errors.New("permit does not match the node, policy revision or protocol")
	}
	if (revoke && permit.Action != "revoke") || (!revoke && permit.Action != "" && permit.Action != "grant") {
		return Permit{}, errors.New("signed command is for a different action")
	}
	guard := DeadlineGuard
	if revoke {
		guard = 0
	}
	if permit.NotBefore.IsZero() || now.Before(permit.NotBefore) ||
		permit.Expires.Sub(permit.NotBefore) > maxLease || permit.Expires.Sub(now) <= guard {
		return Permit{}, errors.New("permit is outside its allowable forwarding window")
	}
	if permit.Destinations != nil && (!config.ManagedPeers || revoke || len(permit.Destinations) == 0 ||
		len(permit.Destinations) > 32 || ValidateTargets(permit.Destinations) != nil) {
		return Permit{}, errors.New("invalid signed session destinations")
	}
	if config.ManagedPeers && permit.SessionID != "" && config.ManagedAddress(permit.Address) &&
		ValidPeerKey(permit.PeerKey) && len(config.Profiles[permit.Profile]) != 0 {
		return permit, nil
	}
	for _, peer := range config.Peers {
		if peer.PublicKey == permit.PeerKey && peer.Address == permit.Address && peer.Profile == permit.Profile {
			return permit, nil
		}
	}
	return Permit{}, errors.New("permit does not match a configured peer")
}
