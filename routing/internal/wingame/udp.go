// Package wingame contains the packet and lease rules for the Windows game adapter.
package wingame

import (
	"encoding/binary"
	"errors"
	"fmt"
	"net/netip"
	"slices"
	"strings"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/leases"
)

const MaxDatagram = 65507

var GameExecutables = map[string]string{
	"counter-strike-2": "cs2.exe",
	"dota-2":           "dota2.exe",
	"apex-legends":     "r5apex.exe",
	"destiny-2":        "destiny2.exe",
}

type Datagram struct {
	Local, Remote netip.AddrPort
	Payload       []byte
}

func ParseOutbound(packet []byte) (Datagram, bool) {
	if len(packet) < 28 || packet[0]>>4 != 4 || packet[9] != 17 || binary.BigEndian.Uint16(packet[6:8])&0x3fff != 0 {
		return Datagram{}, false
	}
	header := int(packet[0]&15) * 4
	total := int(binary.BigEndian.Uint16(packet[2:4]))
	if header < 20 || total != len(packet) || total < header+8 {
		return Datagram{}, false
	}
	udp := packet[header:]
	src, dst := binary.BigEndian.Uint16(udp), binary.BigEndian.Uint16(udp[2:])
	if src == 0 || dst == 0 || int(binary.BigEndian.Uint16(udp[4:])) != len(udp) {
		return Datagram{}, false
	}
	return Datagram{
		Local:   netip.AddrPortFrom(netip.AddrFrom4([4]byte(packet[12:16])), src),
		Remote:  netip.AddrPortFrom(netip.AddrFrom4([4]byte(packet[16:20])), dst),
		Payload: udp[8:],
	}, true
}

// MakeReply rebuilds an IPv4 UDP datagram for injection at the original local
// interface. The adapter computes the IPv4 and UDP checksums before injection.
func MakeReply(local, remote netip.AddrPort, payload []byte) []byte {
	if !local.Addr().Is4() || !remote.Addr().Is4() || len(payload) > MaxDatagram {
		return nil
	}
	packet := make([]byte, 28+len(payload))
	packet[0], packet[8], packet[9] = 0x45, 64, 17
	binary.BigEndian.PutUint16(packet[2:], uint16(len(packet)))
	src, dst := remote.Addr().As4(), local.Addr().As4()
	copy(packet[12:], src[:])
	copy(packet[16:], dst[:])
	binary.BigEndian.PutUint16(packet[20:], remote.Port())
	binary.BigEndian.PutUint16(packet[22:], local.Port())
	binary.BigEndian.PutUint16(packet[24:], uint16(8+len(payload)))
	copy(packet[28:], payload)
	return packet
}

func Allows(targets []dataplane.Target, destination netip.AddrPort) bool {
	return slices.ContainsFunc(targets, func(target dataplane.Target) bool {
		return target.Protocol == "udp" && target.Address == destination.Addr() &&
			target.Port <= destination.Port() && destination.Port() <= max(target.Port, target.PortEnd)
	})
}

func VerifyScope(grant leases.ClientGrant) error {
	if grant.Platform != games.Windows || GameExecutables[grant.GameID] == "" ||
		grant.TrafficScope != "steam-sdr" || len(grant.Destinations) == 0 || len(grant.Destinations) > 32 {
		return errors.New("this Windows adapter supports approved Steam SDR profiles")
	}
	for _, target := range grant.Destinations {
		if target.Protocol != "udp" || target.Port < 1024 ||
			Allows([]dataplane.Target{target}, grant.Endpoint) {
			return errors.New("unsupported UDP scope or recursive WireGuard destination")
		}
	}
	return nil
}

func Filter(grant leases.ClientGrant) (string, error) {
	if err := VerifyScope(grant); err != nil {
		return "", err
	}
	pieces := make([]string, 0, len(grant.Destinations))
	for _, target := range grant.Destinations {
		port := fmt.Sprintf("udp.DstPort == %d", target.Port)
		if target.PortEnd != 0 {
			port = fmt.Sprintf("udp.DstPort >= %d and udp.DstPort <= %d", target.Port, target.PortEnd)
		}
		pieces = append(pieces, fmt.Sprintf("(ip.DstAddr == %s and %s)", target.Address, port))
	}
	return "outbound and ip and udp and not loopback and not impostor and (" + strings.Join(pieces, " or ") + ")", nil
}

// A renewal may extend time only. An existing flow may never switch to a
// different policy, peer address or relay.
func Renews(current, next leases.ClientGrant) bool {
	return next.SessionID == current.SessionID && next.GameID == current.GameID &&
		next.Platform == current.Platform && next.GameRegion == current.GameRegion &&
		next.RelayID == current.RelayID && next.Profile == current.Profile &&
		next.TrafficScope == current.TrafficScope && next.PolicySHA256 == current.PolicySHA256 &&
		next.Address == current.Address && next.PeerKey == current.PeerKey &&
		next.Endpoint == current.Endpoint && next.RelayKey == current.RelayKey &&
		next.Sequence > current.Sequence && next.ValidUntil.After(current.ValidUntil) &&
		slices.Equal(next.Destinations, current.Destinations)
}

type SocketOwner struct {
	Address netip.Addr
	Port    uint16
	PID     uint32
}

// Identify returns zero on ambiguous or absent ownership. A wildcard-bound
// socket can receive traffic addressed to any interface on this machine.
func Identify(owners []SocketOwner, endpoint netip.AddrPort) uint32 {
	var owner uint32
	for _, candidate := range owners {
		if candidate.Port != endpoint.Port() || (!candidate.Address.IsUnspecified() && candidate.Address != endpoint.Addr()) {
			continue
		}
		if candidate.PID == 0 || owner != 0 && candidate.PID != owner {
			return 0
		}
		owner = candidate.PID
	}
	return owner
}
