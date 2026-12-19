package comparison

import (
	"errors"
	"net/netip"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/leases"
)

var ErrFollowupWindow = errors.New("insufficient time for a second comparison round")

type Path struct {
	ID         string           `json:"id"`
	RelayID    string           `json:"relayId,omitempty"`
	Generation int64            `json:"generation,omitempty"`
	Egress     netip.Addr       `json:"egress,omitzero"`
	Binding    leases.Binding   `json:"binding,omitzero"`
	Tunnel     dataplane.Permit `json:"tunnel,omitzero"`
}

type Plan struct {
	leases.Device
	Round           int            `json:"round"`
	AllowAlternate  bool           `json:"allowAlternateLocation,omitempty"`
	AttemptID       string         `json:"attemptId"`
	GameID          string         `json:"gameId"`
	GameRegion      string         `json:"gameRegion"`
	Location        string         `json:"location"`
	ApprovalEdition int64          `json:"approvalEdition"`
	Target          netip.AddrPort `json:"target"`
	Comparable      string         `json:"comparableTarget"`
	CreatedAt       time.Time      `json:"createdAt"`
	ReadyAt         time.Time      `json:"readyAt"`
	ValidUntil      time.Time      `json:"validUntil"`
	DirectReason    string         `json:"directReason,omitempty"`
	Paths           []Path         `json:"paths,omitempty"`
}

// Probe is the signed, short-lived client authorization. Scope is an exact
// responder and, on a relayed path, one kernel-enforced tunnel permit.
type Probe struct {
	Round      int                   `json:"round"`
	Purpose    string                `json:"purpose"`
	AttemptID  string                `json:"attemptId"`
	ProbeID    string                `json:"probeId"`
	PeerKey    string                `json:"peerKey"`
	Target     netip.AddrPort        `json:"target"`
	ValidUntil time.Time             `json:"validUntil"`
	ReadyAt    time.Time             `json:"readyAt"`
	Transport  leases.TunnelMaterial `json:"transport,omitzero"`
	Address    netip.Prefix          `json:"address,omitzero"`
	Tickets    []string              `json:"tickets"`
	Warmups    []string              `json:"warmups,omitempty"`
}

type Sample struct {
	RTTMS   uint16 `json:"rttMs"`
	Receipt string `json:"receipt,omitempty"`
}

type Evidence struct {
	PathID  string   `json:"probeId"`
	Samples []Sample `json:"samples"`
}

type Measurements struct {
	Round    int        `json:"round"`
	Paths    []Evidence `json:"paths"`
	UsePrior bool       `json:"usePrior,omitempty"`
	Source   netip.Addr `json:"-"`
}

type Outcome struct {
	Mode          string `json:"mode"`
	Reason        string `json:"reason"`
	RelayLocation string `json:"relayLocationId,omitempty"`
	RelayLabel    string `json:"relayLabel,omitempty"`
	SelectedProbe string `json:"selectedProbeId,omitempty"`
	Incomplete    bool   `json:"evidenceIncomplete,omitempty"`
}

// Followup records the first round's accepted evidence and the authorizations
// that replaced it. Recovery after a lost HTTP response reuses those same probes.
type Followup struct {
	Plan       Plan              `json:"plan"`
	First      games.Measurement `json:"first"`
	FirstProof [32]byte          `json:"firstProof"`
}

type Attempt struct {
	Initial    Plan
	Followup   *Followup
	Resolution *Resolution
}

type Resolution struct {
	Outcome
	Proof      [32]byte  `json:"proof"`
	ValidUntil time.Time `json:"validUntil"`
}
