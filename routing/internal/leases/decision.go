package leases

import (
	"crypto/sha256"
	"encoding/base64"
	"errors"
	"net/netip"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
)

var (
	ErrReplan         = errors.New("routing decision is expired, consumed, or no longer eligible")
	ErrComparisonBusy = errors.New("the account already has a routing attempt or active session")
)

type Device struct {
	AccountID string         `json:"accountId"`
	DeviceID  string         `json:"deviceId"`
	Platform  games.Platform `json:"platform"`
	PeerKey   string         `json:"peerKey"`
}

func (d Device) Valid() bool {
	return uuid.MatchString(d.AccountID) && uuid.MatchString(d.DeviceID) &&
		d.Platform.Scope() != "" && dataplane.ValidPeerKey(d.PeerKey)
}

func (d Device) Request(action, requestID string) Request {
	return Request{
		Action: action, RequestID: requestID, AccountID: d.AccountID,
		DeviceID: d.DeviceID, Platform: d.Platform, PeerKey: d.PeerKey,
	}
}

func ValidRequestID(id string) bool { return uuid.MatchString(id) }

type RouteDecision struct {
	Device
	AttemptID       string    `json:"attemptId"`
	GameID          string    `json:"gameId"`
	GameRegion      string    `json:"gameRegion"`
	RelayLocation   string    `json:"relayLocation"`
	RelayID         string    `json:"relayId"`
	RelayGeneration int64     `json:"relayGeneration"`
	PolicySHA256    string    `json:"policySha256"`
	Profile         string    `json:"profile"`
	ApprovalEdition int64     `json:"approvalEdition"`
	EvidenceSHA256  string    `json:"evidenceSha256"`
	PolicyRevision  string    `json:"policyRevision"`
	ValidUntil      time.Time `json:"validUntil"`
}

func (d RouteDecision) Start(requestID, token string) Request {
	request := d.Device.Request("start", requestID)
	request.DecisionToken = token
	request.GameID, request.GameRegion, request.RelayID = d.GameID, d.GameRegion, d.RelayID
	return request
}

func (d RouteDecision) Matches(request Request, binding Binding) bool {
	return d.AccountID == request.AccountID && d.DeviceID == request.DeviceID &&
		d.PeerKey == request.PeerKey && d.Platform == request.Platform &&
		d.GameID == request.GameID && d.GameRegion == request.GameRegion &&
		d.RelayID == request.RelayID && binding.Node == d.RelayID &&
		binding.Generation == d.RelayGeneration && binding.PolicySHA256 == d.PolicySHA256 &&
		binding.Profile == d.Profile && binding.ApprovalEdition == d.ApprovalEdition
}

func DecisionDigest(token string) ([sha256.Size]byte, bool) {
	if len(token) != base64.RawURLEncoding.EncodedLen(32) {
		return [sha256.Size]byte{}, false
	}
	random, err := base64.RawURLEncoding.Strict().DecodeString(token)
	if err != nil || len(random) != 32 {
		return [sha256.Size]byte{}, false
	}
	return sha256.Sum256(random), true
}

type TunnelMaterial struct {
	Endpoint     netip.AddrPort `json:"endpoint"`
	RelayKey     string         `json:"relayPublicKey"`
	TrafficScope string         `json:"trafficScope,omitempty"`
}
