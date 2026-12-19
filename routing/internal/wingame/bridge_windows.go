//go:build windows && amd64

package wingame

import (
	"crypto/ecdh"
	"errors"
	"net"
	"net/netip"
	"sync"
	"sync/atomic"
	"time"

	"flagg.app/routing/internal/clienttunnel"
	"flagg.app/routing/internal/leases"
	"golang.zx2c4.com/wireguard/device"
	"golang.zx2c4.com/wireguard/tun/netstack"
)

const (
	maxPaths = 512
	pathIdle = time.Minute
)

type pathKey struct {
	local, remote netip.AddrPort
}

type path struct {
	socket     net.Conn
	owner      uint32
	lastActive time.Time
}

type Bridge struct {
	driver        *Driver
	handle        uintptr
	device        *device.Device
	network       *netstack.Net
	owners        *Ownership
	grant         leases.ClientGrant
	deadline      time.Time
	window        sync.RWMutex
	closeOnce     sync.Once
	done          chan struct{}
	stopping      chan struct{}
	readers       sync.WaitGroup
	replies       atomic.Uint64
	sent          atomic.Uint64
	lastReply     atomic.Int64
	lastSent      atomic.Int64
	sentBytes     atomic.Uint64
	receivedBytes atomic.Uint64
}

func Start(driver *Driver, key *ecdh.PrivateKey, grant leases.ClientGrant, executable, ownerSID string) (*Bridge, error) {
	filter, err := Filter(grant)
	if err != nil {
		return nil, err
	}
	now := time.Now()
	if !now.Before(grant.ValidUntil) {
		return nil, errors.New("expired Windows tunnel grant")
	}
	wg, network, err := clienttunnel.Open(key, grant)
	if err != nil {
		return nil, err
	}
	handle, err := driver.openCapture(filter)
	if err != nil {
		wg.Close()
		return nil, err
	}
	bridge := &Bridge{
		driver: driver, handle: handle, device: wg, network: network,
		owners: NewOwnership(executable, ownerSID), grant: grant,
		deadline: now.Add(grant.ValidUntil.Sub(now)), done: make(chan struct{}), stopping: make(chan struct{}),
	}
	go bridge.capture()
	return bridge, nil
}

func (b *Bridge) Renew(grant leases.ClientGrant) error {
	b.window.Lock()
	defer b.window.Unlock()
	now := time.Now()
	select {
	case <-b.stopping:
		return errors.New("the Windows bridge has stopped")
	default:
	}
	if now.After(b.deadline) || !now.Before(grant.ValidUntil) || !Renews(b.grant, grant) {
		return errors.New("renewal does not extend the installed tunnel")
	}
	b.grant, b.deadline = grant, now.Add(grant.ValidUntil.Sub(now))
	return nil
}

func (b *Bridge) Live() bool {
	select {
	case <-b.stopping:
		return false
	default:
	}
	b.window.RLock()
	defer b.window.RUnlock()
	return time.Now().Before(b.deadline)
}

func (b *Bridge) Counts() (sent, received uint64) {
	return b.sent.Load(), b.replies.Load()
}

// TrafficDetails reports game UDP payload totals and the age of the last
// reply delivered back to Windows. No addresses or packet contents are exposed.
type TrafficDetails struct {
	SentBytes      uint64  `json:"sent_bytes"`
	ReceivedBytes  uint64  `json:"received_bytes"`
	LastReplyAgeMS *uint64 `json:"last_reply_age_ms,omitempty"`
}

func (b *Bridge) TrafficDetails() TrafficDetails {
	detail := TrafficDetails{SentBytes: b.sentBytes.Load(), ReceivedBytes: b.receivedBytes.Load()}
	if last := b.lastReply.Load(); last != 0 {
		age := uint64(max(0, time.Since(time.Unix(0, last)).Milliseconds()))
		detail.LastReplyAgeMS = &age
	}
	return detail
}

func (b *Bridge) Forwarding() bool {
	nanos := b.lastReply.Load()
	return nanos != 0 && b.Live() &&
		(time.Since(time.Unix(0, nanos)) < 20*time.Second ||
			time.Since(time.Unix(0, b.lastSent.Load())) > 20*time.Second)
}

func (b *Bridge) stop() {
	b.closeOnce.Do(func() {
		close(b.stopping)
		_, _, _ = b.driver.close.Call(b.handle)
	})
}

func (b *Bridge) Close() {
	b.stop()
	<-b.done
}

func (b *Bridge) capture() {
	paths := make(map[pathKey]*path)
	defer func() {
		b.stop()
		for _, p := range paths {
			if p.socket != nil {
				_ = p.socket.Close()
			}
		}
		b.readers.Wait()
		b.device.Close()
		close(b.done)
	}()
	packet := make([]byte, 65535)
	nextPrune := time.Now()
	for {
		n, address, err := b.driver.receive(b.handle, packet)
		if err != nil || n == 0 {
			return
		}
		if now := time.Now(); !now.Before(nextPrune) {
			for key, route := range paths {
				if now.Sub(route.lastActive) >= pathIdle {
					if route.socket != nil {
						_ = route.socket.Close()
					}
					delete(paths, key)
				}
			}
			nextPrune = now.Add(time.Second)
		}
		data, ok := ParseOutbound(packet[:n])
		b.window.RLock()
		allowed := ok && Allows(b.grant.Destinations, data.Remote)
		b.window.RUnlock()
		if !allowed {
			b.driver.sendPacket(b.handle, packet[:n], address)
			continue
		}
		key := pathKey{data.Local, data.Remote}
		route := paths[key]
		pid := b.owners.PID(data.Local, route == nil)
		if route == nil {
			// Unattributed flows stay on their original route for this socket tuple.
			if len(paths) >= maxPaths {
				b.driver.sendPacket(b.handle, packet[:n], address)
				continue
			}
			route = &path{owner: pid}
			paths[key] = route
			if b.Live() && b.owners.Matches(pid) {
				if socket, err := b.network.DialUDPAddrPort(netip.AddrPort{}, data.Remote); err == nil {
					route.socket = socket
					b.readers.Go(func() { b.receiveReplies(socket, key, pid, address) })
				}
			}
		}
		route.lastActive = time.Now()
		switch {
		case route.socket == nil:
			b.driver.sendPacket(b.handle, packet[:n], address)
		case pid != 0 && pid != route.owner:
			// The old game socket has closed and another process owns this tuple.
			_ = route.socket.Close()
			route.socket = nil
			b.driver.sendPacket(b.handle, packet[:n], address)
		case pid == route.owner && b.Live():
			_ = route.socket.SetWriteDeadline(time.Now().Add(100 * time.Millisecond))
			if _, err := route.socket.Write(data.Payload); err == nil {
				b.sentBytes.Add(uint64(len(data.Payload)))
				b.sent.Add(1)
				b.lastSent.Store(time.Now().UnixNano())
			}
		}
	}
}

func (b *Bridge) receiveReplies(socket net.Conn, key pathKey, pid uint32, address packetAddress) {
	reply := make([]byte, MaxDatagram)
	for {
		n, err := socket.Read(reply)
		if err != nil {
			return
		}
		if b.Live() && b.owners.PID(key.local, false) == pid && b.owners.Matches(pid) &&
			b.driver.injectReply(b.handle, MakeReply(key.local, key.remote, reply[:n]), address) {
			b.receivedBytes.Add(uint64(n))
			b.replies.Add(1)
			b.lastReply.Store(time.Now().UnixNano())
		}
	}
}
