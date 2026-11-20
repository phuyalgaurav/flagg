package pathprobe

import (
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"net"
	"time"
)

const Interval = 250 * time.Millisecond
const Timeout = 225 * time.Millisecond
const WindowSamples = 20
const RequiredSamples = 2 * WindowSamples
const maxGap = 3 * Interval
const nonceSize = 16
const packetSize = nonceSize + sha256.Size

type Gate struct {
	successes int
	last      time.Time
}

type Readiness struct {
	ForwardingReady bool `json:"forwardingReady"`
	CleanProbes     int  `json:"cleanProbes"`
}

func (g *Gate) Observe(at time.Time, success bool) Readiness {
	if !success || !at.After(g.last) || at.Sub(g.last) > maxGap {
		g.successes = 0
	}
	g.last = at
	if success && g.successes < RequiredSamples {
		g.successes++
	}
	return g.State(at)
}

func (g *Gate) State(now time.Time) Readiness {
	if now.Before(g.last) || now.Sub(g.last) > maxGap {
		return Readiness{}
	}
	return Readiness{ForwardingReady: g.successes == RequiredSamples, CleanProbes: g.successes}
}

type Key [32]byte

func ParseKey(value string) (Key, error) {
	var key Key
	if len(value) != hex.EncodedLen(len(key)) {
		return key, errors.New("probe key must be 64 hexadecimal characters")
	}
	if _, err := hex.Decode(key[:], []byte(value)); err != nil {
		return key, errors.New("invalid probe key encoding")
	}
	if key == (Key{}) {
		return key, errors.New("probe key must be nonzero")
	}
	return key, nil
}

func authenticate(key Key, direction byte, nonce []byte) []byte {
	mac := hmac.New(sha256.New, key[:])
	_, _ = mac.Write([]byte{direction})
	_, _ = mac.Write(nonce)
	return mac.Sum(nil)
}

// Serve responds only to authenticated probes and never sends a larger
// datagram than it received. Use a private socket inside the test topology.
func Serve(socket *net.UDPConn, key Key) error {
	var packet [packetSize + 1]byte
	for {
		size, client, err := socket.ReadFromUDPAddrPort(packet[:])
		if err != nil {
			return err
		}
		if size != packetSize || !hmac.Equal(packet[nonceSize:size], authenticate(key, 0, packet[:nonceSize])) {
			continue
		}
		copy(packet[nonceSize:], authenticate(key, 1, packet[:nonceSize]))
		// A delivery failure for a probe must not take down the responder.
		_, _ = socket.WriteToUDPAddrPort(packet[:packetSize], client)
	}
}

func RoundTrip(socket *net.UDPConn, key Key) (time.Duration, error) {
	var packet [packetSize + 1]byte
	nonce := make([]byte, nonceSize)
	rand.Read(nonce)
	copy(packet[:nonceSize], nonce)
	copy(packet[nonceSize:], authenticate(key, 0, nonce))

	start := time.Now()
	if err := socket.SetDeadline(start.Add(Timeout)); err != nil {
		return 0, err
	}
	if _, err := socket.Write(packet[:packetSize]); err != nil {
		return 0, err
	}
	expected := authenticate(key, 1, nonce)
	for {
		size, err := socket.Read(packet[:])
		if err != nil {
			return 0, err
		}
		if size == packetSize && hmac.Equal(packet[:nonceSize], nonce) && hmac.Equal(packet[nonceSize:size], expected) {
			return time.Since(start), nil
		}
	}
}
