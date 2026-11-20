package pathprobe

import (
	"net"
	"testing"
	"time"
)

func TestRecoveryRequiresFreshCleanWindows(t *testing.T) {
	var gate Gate
	now := time.Now()
	observe := func(success bool) Readiness {
		now = now.Add(Interval)
		return gate.Observe(now, success)
	}

	for range RequiredSamples - 1 {
		if observe(true).ForwardingReady {
			t.Fatal("incomplete windows admitted forwarding")
		}
	}
	if !observe(true).ForwardingReady {
		t.Fatal("two clean windows did not admit forwarding")
	}
	if observe(false).ForwardingReady {
		t.Fatal("a failed probe did not take the relay out of selection")
	}
	for range RequiredSamples - 1 {
		if observe(true).ForwardingReady {
			t.Fatal("recovered relay reentered selection too early")
		}
	}
	if !observe(true).ForwardingReady {
		t.Fatal("relay never recovered")
	}
	now = now.Add(maxGap + time.Millisecond)
	if gate.State(now).ForwardingReady || observe(true).CleanProbes != 1 {
		t.Fatal("a pause did not invalidate stale readiness")
	}
}

func TestAuthenticatedUDP(t *testing.T) {
	server, err := net.ListenUDP("udp4", &net.UDPAddr{IP: net.IPv4(127, 0, 0, 1)})
	if err != nil {
		t.Fatal(err)
	}
	defer server.Close()
	key := Key{5, 9}
	go func() { _ = Serve(server, key) }()
	client, err := net.DialUDP("udp4", nil, server.LocalAddr().(*net.UDPAddr))
	if err != nil {
		t.Fatal(err)
	}
	defer client.Close()
	if _, err := RoundTrip(client, Key{4, 9}); err == nil {
		t.Fatal("incorrect probe key accepted")
	}
	if _, err := RoundTrip(client, key); err != nil {
		t.Fatal(err)
	}
}
