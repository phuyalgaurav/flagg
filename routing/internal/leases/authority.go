package leases

import (
	"bytes"
	"crypto/ed25519"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/netip"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
)

const FreeSeconds = 3600
const MaxDevices = 3

var uuid = regexp.MustCompile(`^[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}$`)
var nodeID = regexp.MustCompile(`^[a-z][a-z0-9-]{0,31}$`)

type Request struct {
	Action        string         `json:"-"`
	RequestID     string         `json:"requestId"`
	AccountID     string         `json:"accountId"`
	DeviceID      string         `json:"deviceId"`
	SessionID     string         `json:"sessionId,omitempty"`
	GameID        string         `json:"gameId,omitempty"`
	Platform      games.Platform `json:"platform,omitempty"`
	GameRegion    string         `json:"gameRegion,omitempty"`
	RelayID       string         `json:"relayId,omitempty"`
	PeerKey       string         `json:"peerKey,omitempty"`
	PaidUntil     *time.Time     `json:"paidUntil,omitempty"`
	Canary        bool           `json:"canary,omitempty"`
	DecisionToken string         `json:"-"`
	// AccessUntil comes from the entitlement service and is not part of a retry's fingerprint.
	AccessUntil *time.Time `json:"-"`
}

func (r Request) Valid() bool {
	if !uuid.MatchString(r.AccountID) || !uuid.MatchString(r.DeviceID) || !uuid.MatchString(r.RequestID) {
		return false
	}
	if r.DecisionToken != "" {
		if _, valid := DecisionDigest(r.DecisionToken); !valid || r.Action != "start" || r.Canary {
			return false
		}
	}
	switch r.Action {
	case "start":
		return r.SessionID == "" && r.hasRoute()
	case "renew":
		return uuid.MatchString(r.SessionID) && r.hasRoute()
	case "stop":
		return uuid.MatchString(r.SessionID) && r.PaidUntil == nil && r.GameID == "" &&
			r.Platform == "" && r.GameRegion == "" && r.RelayID == "" && r.PeerKey == "" && !r.Canary
	default:
		return false
	}
}

func (r Request) hasRoute() bool {
	return r.GameID != "" && r.Platform.Scope() != "" && games.ValidRegion(r.GameRegion) &&
		nodeID.MatchString(r.RelayID) && r.PeerKey != ""
}

func (r Request) Fingerprint() string {
	body, _ := json.Marshal(r)
	joined := append([]byte(r.Action+":"), body...)
	if r.DecisionToken != "" {
		digest, _ := DecisionDigest(r.DecisionToken)
		joined = append(joined, digest[:]...)
	}
	sum := sha256.Sum256(joined)
	return hex.EncodeToString(sum[:])
}

func (r Request) EffectivePaidUntil() *time.Time {
	if r.AccessUntil != nil {
		return r.AccessUntil
	}
	return r.PaidUntil
}

type Binding struct {
	ApprovalEdition    int64          `json:"-"`
	RegistryManaged    bool           `json:"-"`
	Generation         int64          `json:"generation,omitempty"`
	ClientTunnel       TunnelMaterial `json:"clientTunnel,omitzero"`
	Node               string         `json:"node"`
	PolicyRevision     string         `json:"policyRevision"`
	PolicySHA256       string         `json:"policySha256"`
	PeerKey            string         `json:"peerKey"`
	Address            netip.Addr     `json:"address"`
	Profile            string         `json:"profile"`
	GameID             string         `json:"gameId"`
	Platform           games.Platform `json:"platform"`
	GameRegion         string         `json:"gameRegion"`
	Canary             bool           `json:"canary,omitempty"`
	Pool               netip.Prefix   `json:"pool,omitempty,omitzero"`
	PinnedDestinations string         `json:"pinnedDestinations,omitempty"`
	PinnedUntil        time.Time      `json:"pinnedUntil,omitzero"`
}

func (b Binding) SameRoute(other Binding) bool {
	b.RegistryManaged, other.RegistryManaged = false, false
	b.ApprovalEdition, other.ApprovalEdition = 0, 0
	// An existing session predates any subsequently enabled registry.
	if b.Generation == 0 || other.Generation == 0 {
		b.Generation, other.Generation = 0, 0
	}
	if !b.ClientTunnel.Endpoint.IsValid() || !other.ClientTunnel.Endpoint.IsValid() {
		b.ClientTunnel, other.ClientTunnel = TunnelMaterial{}, TunnelMaterial{}
	}
	b.PinnedDestinations, other.PinnedDestinations = "", ""
	b.PinnedUntil, other.PinnedUntil = time.Time{}, time.Time{}
	return b == other
}

type Result struct {
	ClientTunnel  TunnelMaterial   `json:"clientTunnel,omitzero"`
	Command       dataplane.Permit `json:"command"`
	FreeRemaining int              `json:"freeRemaining"`
	BillingBasis  string           `json:"billingBasis"`
}

type Authority struct {
	key       ed25519.PrivateKey
	directory string
}

func LoadAuthority(keyPath, directory string) (*Authority, error) {
	file, err := os.Open(keyPath)
	if err != nil {
		return nil, fmt.Errorf("open lease signing key: %w", err)
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil || !info.Mode().IsRegular() || info.Mode().Perm()&0077 != 0 {
		return nil, errors.New("lease signing key must be a private regular file")
	}
	raw, err := io.ReadAll(io.LimitReader(file, 129))
	if err != nil || len(raw) > 128 {
		return nil, errors.New("invalid lease signing key file size")
	}
	seed, err := base64.StdEncoding.Strict().DecodeString(strings.TrimSpace(string(raw)))
	if err != nil || len(seed) != ed25519.SeedSize || bytes.Equal(seed, make([]byte, ed25519.SeedSize)) {
		return nil, errors.New("lease key must be a base64 Ed25519 seed")
	}
	info, err = os.Stat(directory)
	if err != nil || !info.IsDir() {
		return nil, errors.New("relay policy directory is unavailable")
	}
	return &Authority{key: ed25519.NewKeyFromSeed(seed), directory: directory}, nil
}

func (a *Authority) Bind(request Request, approval games.Approval) (Binding, error) {
	if !request.Valid() || request.Action == "stop" || request.RelayID != approval.RelayID ||
		request.GameID != approval.GameID || request.Platform != approval.Platform || request.GameRegion != approval.GameRegion ||
		request.Canary != (approval.Visibility == "canary") {
		return Binding{}, errors.New("invalid relay binding request")
	}
	config, err := dataplane.LoadConfig(filepath.Join(a.directory, request.RelayID+".json"))
	if err != nil {
		return Binding{}, err
	}
	expected := base64.StdEncoding.EncodeToString(a.key.Public().(ed25519.PublicKey))
	if config.Node != request.RelayID || config.Digest != approval.PolicySHA256 || config.AuthorityKey != expected {
		return Binding{}, errors.New("relay policy or signer differs from the approved release")
	}
	if config.ManagedPeers && dataplane.ValidPeerKey(request.PeerKey) && len(config.Profiles[approval.ProfileID]) != 0 {
		return Binding{Node: config.Node, PolicyRevision: config.PolicyRevision, PolicySHA256: config.Digest,
			PeerKey: request.PeerKey, Profile: approval.ProfileID, GameID: request.GameID, Platform: request.Platform,
			GameRegion: request.GameRegion, Canary: request.Canary, Pool: config.Pool}, nil
	}
	for _, peer := range config.Peers {
		if peer.Profile == approval.ProfileID && peer.PublicKey == request.PeerKey {
			return Binding{Node: config.Node, PolicyRevision: config.PolicyRevision, PolicySHA256: config.Digest,
				PeerKey: peer.PublicKey, Address: peer.Address, Profile: peer.Profile,
				GameID: request.GameID, Platform: request.Platform, GameRegion: request.GameRegion, Canary: request.Canary}, nil
		}
	}
	return Binding{}, errors.New("relay policy has no matching provisioned device peer")
}

// BindComparison narrows the existing relay authority to a separately approved
// profile whose complete contents are the single controlled comparison target.
func (a *Authority) BindComparison(request Request, approval games.Approval) (Binding, error) {
	target := dataplane.Target{Address: approval.ComparisonTarget.Addr(), Protocol: "udp", Port: approval.ComparisonTarget.Port()}
	if approval.ComparisonProfile == "" || approval.ComparisonProfile == approval.ProfileID ||
		dataplane.ValidateTargets([]dataplane.Target{target}) != nil {
		return Binding{}, ErrProfile
	}
	approval.ProfileID = approval.ComparisonProfile
	binding, err := a.Bind(request, approval)
	if err != nil {
		return Binding{}, err
	}
	targets := a.Destinations(binding.Node, binding.Profile, binding.PolicySHA256)
	if !binding.Pool.IsValid() || len(targets) != 1 || targets[0] != target {
		return Binding{}, ErrProfile
	}
	return binding, nil
}

func (a *Authority) SignProbe(payload []byte) string {
	encode := base64.RawURLEncoding.EncodeToString
	return encode(payload) + "." + encode(ed25519.Sign(a.key, payload))
}

func (a *Authority) Sign(permit dataplane.Permit) (string, error) {
	payload, err := json.Marshal(permit)
	if err != nil {
		return "", err
	}
	encode := base64.RawURLEncoding.EncodeToString
	return encode(payload) + "." + encode(ed25519.Sign(a.key, payload)), nil
}

func (a *Authority) Destinations(node, profile, digest string) []dataplane.Target {
	config, err := dataplane.LoadConfig(filepath.Join(a.directory, node+".json"))
	if err != nil || config.Digest != digest {
		return nil
	}
	return config.Profiles[profile]
}

var (
	ErrConflict         = errors.New("session, peer, or request conflicts with existing state")
	ErrExpired          = errors.New("session or permit window expired")
	ErrExhausted        = errors.New("routing access exhausted")
	ErrDeviceLimit      = errors.New("registered device limit reached")
	ErrNotDue           = errors.New("nothing to extend in this renewal")
	ErrProfile          = errors.New("game profile unavailable")
	ErrRelayUnavailable = errors.New("relay is unavailable for admission")
	ErrRelayFull        = errors.New("relay has no available peer addresses")
	ErrDestinationFeed  = errors.New("verified destinations are unavailable")
)

// Window charges only the extension beyond the interval already reserved.
func Window(now, previous, profileExpiry time.Time, paidUntil *time.Time, remaining int) (time.Time, int, string, error) {
	start := now.Truncate(time.Second)
	through := start.Add(15 * time.Second)
	chargeFrom := start
	if previous.After(start) {
		chargeFrom = previous
	}
	basis := "free"
	if paidUntil != nil && paidUntil.After(now) {
		basis = "paid"
		through = start.Add(time.Minute)
		if end := paidUntil.Truncate(time.Second); through.After(end) {
			through = end
		}
	} else if allowance := chargeFrom.Add(time.Duration(remaining) * time.Second); through.After(allowance) {
		through = allowance
	}
	if end := profileExpiry.Truncate(time.Second); end.Before(through) {
		through = end
	}
	if !through.After(chargeFrom) {
		if basis == "free" && remaining <= 0 {
			return time.Time{}, 0, "", ErrExhausted
		}
		return time.Time{}, 0, "", ErrNotDue
	}
	if through.Sub(now) <= dataplane.DeadlineGuard {
		return time.Time{}, 0, "", ErrExhausted
	}
	if basis == "paid" {
		return through, 0, basis, nil
	}
	return through, int(through.Sub(chargeFrom) / time.Second), basis, nil
}

type Identity struct {
	AccountID string
	DeviceID  string
	SessionID string
}

func (id Identity) Valid() bool {
	return uuid.MatchString(id.AccountID) && uuid.MatchString(id.DeviceID) && uuid.MatchString(id.SessionID)
}

type Receipt struct {
	SessionID    string `json:"sessionId"`
	Sequence     uint64 `json:"sequence"`
	PolicySHA256 string `json:"policySha256"`
	Action       string `json:"action"`
}

func (r Receipt) Valid() bool {
	return uuid.MatchString(r.SessionID) && r.Sequence > 0 && r.Sequence <= (1<<63)-1 &&
		games.ValidPolicySHA256(r.PolicySHA256) && (r.Action == "grant" || r.Action == "revoke")
}

type Status struct {
	SessionID       string     `json:"sessionId"`
	State           string     `json:"state"`
	ReservedUntil   time.Time  `json:"reservedUntil"`
	ForwardingUntil *time.Time `json:"forwardingUntil,omitempty"`
}

type QueuedCommand struct {
	Binding Binding
	Command dataplane.Permit
}

type Delivery struct {
	Action string `json:"action"`
	Token  string `json:"signedCommand"`
}
