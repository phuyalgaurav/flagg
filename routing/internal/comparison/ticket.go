// Package comparison implements ticketed UDP probes for a controlled target.
package comparison

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"errors"
	"net"
	"net/netip"
	"time"
)

const (
	Count         = 20
	MinReplies    = 15
	Interval      = 250 * time.Millisecond
	Window        = Count * Interval
	Deadline      = 225 * time.Millisecond
	AttemptTTL    = 15 * time.Second
	DecisionTTL   = 8 * time.Second
	WireBytes     = 48
	MaxRelays     = 3
	MaxRounds     = 2
	InitialSetup  = 2 * time.Second
	FollowupSetup = 1750 * time.Millisecond
	WarmupCount   = 3
	WarmupSpacing = 200 * time.Millisecond
	ClockSlack    = 25 * time.Millisecond
	Policy        = "paired-udp-v2"
)

type Key [sha256.Size]byte

func ParseKey(raw string) (Key, error) {
	var key Key
	decoded, err := hex.DecodeString(raw)
	if err != nil || len(decoded) != len(key) {
		return key, errors.New("expected a 32-byte hexadecimal comparison probe key")
	}
	copy(key[:], decoded)
	if key == (Key{}) {
		return key, errors.New("comparison probe key must be nonzero")
	}
	return key, nil
}

type Packet [WireBytes]byte

const macOffset = 32

func mac(key Key, target netip.AddrPort, direction byte, header []byte) []byte {
	signer := hmac.New(sha256.New, key[:])
	signer.Write([]byte("Flagg UDP comparison v2"))
	signer.Write([]byte{direction})
	signer.Write(target.Addr().AsSlice())
	var port [2]byte
	binary.BigEndian.PutUint16(port[:], target.Port())
	signer.Write(port[:])
	signer.Write(header)
	return signer.Sum(nil)[:WireBytes-macOffset]
}

// Ticket authorizes one equal-size exchange at exactly one responder. An
// expected egress address binds a relayed sample to that forwarding path.
func Ticket(key Key, target netip.AddrPort, source netip.Addr, earliest, expires time.Time, challenge []byte) Packet {
	var wire Packet
	nonce := hmac.New(sha256.New, key[:])
	nonce.Write([]byte("Flagg comparison nonce v2"))
	nonce.Write(challenge)
	copy(wire[:16], nonce.Sum(nil))
	binary.BigEndian.PutUint64(wire[16:24], uint64(expires.UnixMilli()))
	if source.Is4() {
		copy(wire[24:28], source.AsSlice())
	}
	binary.BigEndian.PutUint32(wire[28:32], uint32(expires.UnixMilli()-earliest.UnixMilli()))
	copy(wire[macOffset:], mac(key, target, 0, wire[:macOffset]))
	return wire
}

func WarmupOffset(sample int) time.Duration {
	return time.Duration(sample-WarmupCount) * WarmupSpacing
}

func Receipt(key Key, target netip.AddrPort, ticket, received Packet) bool {
	return hmac.Equal(received[:macOffset], ticket[:macOffset]) &&
		hmac.Equal(received[macOffset:], mac(key, target, 1, ticket[:macOffset]))
}

func Serve(socket *net.UDPConn, target netip.AddrPort, key Key) error {
	const maxTickets = 8192
	used := make(map[[16]byte]int64)
	var nextSweep time.Time
	var wire [WireBytes + 1]byte
	for {
		size, origin, err := socket.ReadFromUDPAddrPort(wire[:])
		if err != nil {
			return err
		}
		now := time.Now()
		if !now.Before(nextSweep) {
			for id, deadline := range used {
				if deadline <= now.UnixMilli() {
					delete(used, id)
				}
			}
			nextSweep = now.Add(time.Second)
		}
		if size != WireBytes || len(used) >= maxTickets {
			continue
		}
		expires := int64(binary.BigEndian.Uint64(wire[16:24]))
		earliest := expires - int64(binary.BigEndian.Uint32(wire[28:32]))
		if earliest > now.UnixMilli() || expires <= now.UnixMilli() || expires > now.Add(AttemptTTL+time.Second).UnixMilli() ||
			!hmac.Equal(wire[macOffset:WireBytes], mac(key, target, 0, wire[:macOffset])) {
			continue
		}
		source := [4]byte(wire[24:28])
		if source != [4]byte{} && origin.Addr().Unmap() != netip.AddrFrom4(source) {
			continue
		}
		nonce := [16]byte(wire[:16])
		if _, seen := used[nonce]; seen {
			continue
		}
		used[nonce] = expires
		copy(wire[macOffset:], mac(key, target, 1, wire[:macOffset]))
		// A failed send must not take down the responder.
		_, _ = socket.WriteToUDPAddrPort(wire[:WireBytes], origin)
	}
}
