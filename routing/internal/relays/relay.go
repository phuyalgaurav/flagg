package relays

import (
	"crypto/sha256"
	"crypto/subtle"
	"net/netip"
	"time"
)

type State string

const (
	Registered  State = "registered"
	Serving     State = "serving"
	Draining    State = "draining"
	Quarantined State = "quarantined"
	Retired     State = "retired"
)

type Node struct {
	ID               string            `json:"id"`
	StableID         string            `json:"stableId"`
	Generation       int64             `json:"generation"`
	FailureDomain    string            `json:"failureDomain,omitempty"`
	MaxSessions      int               `json:"maxSessions,omitempty"`
	ActiveSessions   int               `json:"-"`
	LocationLabel    string            `json:"locationLabel,omitempty"`
	Region           string            `json:"region"`
	Label            string            `json:"label"`
	ProbeURL         string            `json:"probeUrl,omitempty"`
	GamePolicySHA256 string            `json:"gamePolicySha256,omitempty"`
	TunnelEndpoint   string            `json:"tunnelEndpoint,omitempty"`
	TunnelPublicKey  string            `json:"tunnelPublicKey,omitempty"`
	ProbeEgress      netip.Addr        `json:"probeEgress,omitzero"`
	AgentDigest      [sha256.Size]byte `json:"-"`
	ProbeDigest      [sha256.Size]byte `json:"-"`
	State            State             `json:"state"`
	Revision         int64             `json:"revision"`
	DrainUntil       *time.Time        `json:"drainUntil,omitempty"`
}

func (n Node) HasCredential(digest [sha256.Size]byte) bool {
	return matches(n.AgentDigest, digest) || matches(n.ProbeDigest, digest)
}

func (n Node) Authenticates(digest [sha256.Size]byte, probe bool) bool {
	expected := n.AgentDigest
	if probe {
		expected = n.ProbeDigest
	}
	return n.State != Retired && matches(expected, digest)
}

func matches(expected, digest [sha256.Size]byte) bool {
	return expected != [sha256.Size]byte{} && subtle.ConstantTimeCompare(expected[:], digest[:]) == 1
}

func (n Node) ForwardingReady(fresh, forwarding map[string]bool) bool {
	return n.ProbeDigest != [sha256.Size]byte{} && fresh[n.ID] && forwarding[n.ID]
}

func (n Node) AllowsGrant(existing bool, now time.Time) bool {
	return n.State == Serving || n.State == Draining && existing && n.DrainUntil != nil && now.Before(*n.DrainUntil)
}

func (n Node) DisplayLocation() string {
	if n.LocationLabel != "" {
		return n.LocationLabel
	}
	return n.Label
}
