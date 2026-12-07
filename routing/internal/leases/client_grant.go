package leases

import (
	"bytes"
	"crypto/ed25519"
	"encoding/base64"
	"encoding/json"
	"errors"
	"io"
	"net/netip"
	"strings"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
)

// ClientGrant authorizes a device's local tunnel configuration. The relay
// command uses a different signed format and remains on the relay control API.
type ClientGrant struct {
	Purpose      string             `json:"purpose"`
	Version      int                `json:"version"`
	SessionID    string             `json:"sessionId"`
	GameID       string             `json:"gameId"`
	Platform     games.Platform     `json:"platform"`
	GameRegion   string             `json:"gameRegion"`
	RelayID      string             `json:"relayId"`
	PolicySHA256 string             `json:"policySha256"`
	Profile      string             `json:"profile"`
	Sequence     uint64             `json:"sequence"`
	PeerKey      string             `json:"peerKey"`
	Address      netip.Prefix       `json:"address"`
	Endpoint     netip.AddrPort     `json:"endpoint"`
	RelayKey     string             `json:"relayPublicKey"`
	Destinations []dataplane.Target `json:"destinations"`
	TrafficScope string             `json:"trafficScope,omitempty"`
	NotBefore    time.Time          `json:"notBefore"`
	ValidUntil   time.Time          `json:"validUntil"`
}

const maxClientGrantSize = 12 * 1024
const clientGrantPurpose = "flagg-client-tunnel"

func (a *Authority) SignClientGrant(request Request, permit dataplane.Permit, endpoint netip.AddrPort, relayKey, trafficScope string, targets []dataplane.Target) (string, error) {
	if permit.Action != "grant" {
		return "", errors.New("a client tunnel grant requires a relay grant")
	}
	grant := ClientGrant{
		Purpose: clientGrantPurpose, Version: 1, SessionID: permit.SessionID,
		GameID: request.GameID, Platform: request.Platform, GameRegion: request.GameRegion,
		RelayID: permit.Node, PolicySHA256: permit.PolicySHA256, Profile: permit.Profile,
		Sequence: permit.Sequence, PeerKey: permit.PeerKey, Address: netip.PrefixFrom(permit.Address, 32),
		Endpoint: endpoint, RelayKey: relayKey, Destinations: targets, TrafficScope: trafficScope,
		NotBefore: permit.NotBefore, ValidUntil: permit.Expires.Add(-dataplane.DeadlineGuard),
	}
	if err := grant.validate(); err != nil {
		return "", err
	}
	payload, err := json.Marshal(grant)
	if err != nil || len(payload) > maxClientGrantSize {
		return "", errors.New("client tunnel grant exceeds its size limit")
	}
	encode := base64.RawURLEncoding.EncodeToString
	return encode(payload) + "." + encode(ed25519.Sign(a.key, payload)), nil
}

// VerifyClientGrant accepts only the expected protocol and a currently usable
// grant. Callers must also bind it to their own device, session and route.
func VerifyClientGrant(token string, authority ed25519.PublicKey, now time.Time) (ClientGrant, error) {
	var grant ClientGrant
	if len(token) > base64.RawURLEncoding.EncodedLen(maxClientGrantSize)+87 || len(authority) != ed25519.PublicKeySize {
		return grant, errors.New("invalid client tunnel grant envelope")
	}
	message, signature, found := strings.Cut(token, ".")
	if !found {
		return grant, errors.New("invalid client tunnel grant envelope")
	}
	decode := base64.RawURLEncoding.Strict().DecodeString
	payload, payloadErr := decode(message)
	sig, signatureErr := decode(signature)
	if payloadErr != nil || signatureErr != nil || !ed25519.Verify(authority, payload, sig) {
		return grant, errors.New("invalid client tunnel grant signature")
	}
	decoder := json.NewDecoder(bytes.NewReader(payload))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(&grant); err != nil || decoder.Decode(new(any)) != io.EOF {
		return ClientGrant{}, errors.New("invalid client tunnel grant payload")
	}
	if err := grant.validate(); err != nil {
		return ClientGrant{}, err
	}
	if now.Before(grant.NotBefore) || !now.Before(grant.ValidUntil) {
		return ClientGrant{}, errors.New("client tunnel grant is outside its validity window")
	}
	return grant, nil
}

func (g ClientGrant) validate() error {
	if g.Purpose != clientGrantPurpose || g.Version != 1 || !uuid.MatchString(g.SessionID) ||
		!nodeID.MatchString(g.RelayID) || g.GameID == "" || g.Profile == "" ||
		!games.ValidRegion(g.GameRegion) || g.Platform.Scope() == "" ||
		!games.ValidPolicySHA256(g.PolicySHA256) || g.Sequence == 0 ||
		!g.Address.Addr().Is4() || !g.Address.Addr().IsPrivate() || g.Address.Bits() != 32 ||
		!dataplane.ValidPublicIPv4(g.Endpoint.Addr()) || g.Endpoint.Port() == 0 ||
		!dataplane.ValidPeerKey(g.PeerKey) || !dataplane.ValidPeerKey(g.RelayKey) ||
		len(g.Destinations) == 0 || dataplane.ValidateTargets(g.Destinations) != nil ||
		g.NotBefore.IsZero() || !g.ValidUntil.After(g.NotBefore) ||
		g.ValidUntil.Sub(g.NotBefore) > time.Minute {
		return errors.New("invalid signed client tunnel parameters")
	}
	return nil
}
