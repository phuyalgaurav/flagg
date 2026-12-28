package registry

import (
	"context"
	"crypto/sha256"
	"errors"
	"net/netip"
	"os"
	"strings"
	"testing"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/leases"
	"flagg.app/routing/internal/relays"
)

func TestRelayLifecycleFencesLeaseAdmission(t *testing.T) {
	dsn := os.Getenv("FLAGG_TEST_DATABASE_URL")
	if dsn == "" {
		t.Skip("requires a disposable PostgreSQL database")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	store, err := Open(ctx, dsn)
	if err != nil {
		t.Fatal(err)
	}
	defer store.Close()
	if err := store.Migrate(ctx); err != nil {
		t.Fatal(err)
	}
	node := relays.Node{
		ID: "fixture-" + newSessionID()[:8], Region: "in", Label: "Test relay",
		GamePolicySHA256: strings.Repeat("a", 64), MaxSessions: 1,
		AgentDigest: sha256.Sum256([]byte(newSessionID())),
		ProbeDigest: sha256.Sum256([]byte(newSessionID())),
	}
	start := func(revision int64, state relays.State, deadline *time.Time, want error) {
		t.Helper()
		if err := store.SetRelayState(ctx, node.ID, revision, state, deadline, "operator"); !errors.Is(err, want) {
			t.Fatalf("%s at revision %d: got %v, want %v", state, revision, err, want)
		}
	}
	register := func(n relays.Node, want error) {
		t.Helper()
		if err := store.RegisterRelays(ctx, []relays.Node{n}, "operator"); !errors.Is(err, want) {
			t.Fatalf("register %s: got %v, want %v", n.ID, err, want)
		}
	}
	// A legacy observation for the same ID cannot qualify a new registration.
	if err := store.Record(ctx, node.ID); err != nil {
		t.Fatal(err)
	}
	if err := store.RecordForwarding(ctx, node.ID, true); err != nil {
		t.Fatal(err)
	}
	register(node, nil)
	start(1, relays.Serving, nil, ErrRelayState)
	other := node
	other.ID = "fixture-" + newSessionID()[:8]
	register(other, ErrRelayConflict)
	if _, exists, err := store.Relay(ctx, other.ID); exists || err != nil {
		t.Fatalf("conflicting registration was partially written: %t %v", exists, err)
	}
	if err := store.Record(ctx, node.ID); err != nil {
		t.Fatal(err)
	}
	if err := store.RecordForwarding(ctx, node.ID, true); err != nil {
		t.Fatal(err)
	}
	start(1, relays.Serving, nil, nil)
	start(1, relays.Quarantined, nil, ErrRelayConflict)

	// A request can reach the database after the controller has already
	// selected this relay. Only the transaction may authorize a reservation.
	now := time.Now().UTC()
	notBefore, expires := now.Add(-time.Minute), now.Add(time.Hour)
	binding := leases.Binding{
		Node: node.ID, PolicyRevision: "test", PolicySHA256: node.GamePolicySHA256,
		Address: netip.MustParseAddr("10.77.0.2"), PeerKey: newSessionID(),
		Profile: "fixture", GameID: "valorant", Platform: games.Windows, GameRegion: "sg",
		RegistryManaged: true,
	}
	req := leases.Request{Action: "start", RequestID: newSessionID(), AccountID: newSessionID(),
		DeviceID: newSessionID(), GameID: binding.GameID, Platform: binding.Platform,
		GameRegion: binding.GameRegion, RelayID: node.ID, PeerKey: binding.PeerKey}
	issue := func(request leases.Request) (leases.Result, error) {
		t.Helper()
		return store.IssueLease(ctx, request, binding, notBefore, expires)
	}
	initial, err := issue(req)
	if err != nil {
		t.Fatal(err)
	}
	secondBinding := binding
	secondBinding.Address = netip.MustParseAddr("10.77.0.3")
	second := req
	second.RequestID, second.AccountID, second.DeviceID, second.PeerKey =
		newSessionID(), newSessionID(), newSessionID(), newSessionID()
	secondBinding.PeerKey = second.PeerKey
	if _, err := store.IssueLease(ctx, second, secondBinding, notBefore, expires); !errors.Is(err, leases.ErrRelayFull) {
		t.Fatalf("relay at its configured limit accepted a second account: %v", err)
	}
	early := now.Add(5 * time.Second)
	start(2, relays.Draining, &early, ErrRelayState)
	deadline := initial.Command.Expires.Add(time.Second)
	time.Sleep(1100 * time.Millisecond)
	start(2, relays.Draining, &deadline, nil)
	start(3, relays.Retired, nil, ErrRelayState)
	racer := req
	racer.RequestID, racer.AccountID, racer.DeviceID = newSessionID(), newSessionID(), newSessionID()
	if _, err := issue(racer); !errors.Is(err, leases.ErrRelayUnavailable) {
		t.Fatalf("start after drain = %v", err)
	}
	var persisted bool
	if err := store.db.QueryRow(ctx, `SELECT EXISTS (SELECT 1 FROM lease_accounts WHERE account_id=$1)`,
		racer.AccountID).Scan(&persisted); err != nil || persisted {
		t.Fatalf("rejected attempt persisted account state: %t %v", persisted, err)
	}
	renew := req
	renew.Action, renew.SessionID, renew.RequestID =
		"renew", initial.Command.SessionID, newSessionID()
	extended, err := issue(renew)
	if err != nil || !extended.Command.Expires.Equal(deadline) {
		t.Fatalf("renewal deadline = %s, err = %v, want %s", extended.Command.Expires, err, deadline)
	}
	start(3, relays.Quarantined, nil, nil)
	renew.RequestID = newSessionID()
	if _, err := issue(renew); !errors.Is(err, leases.ErrExpired) && !errors.Is(err, leases.ErrRelayUnavailable) {
		t.Fatalf("renew after quarantine = %v", err)
	}
	start(4, relays.Serving, nil, ErrRelayState)
	commands, err := store.PendingLeaseCommands(ctx, node.ID)
	if err != nil || len(commands) != 1 || commands[0].Command.Action != "revoke" ||
		commands[0].Command.Sequence <= extended.Command.Sequence {
		t.Fatalf("quarantine did not queue a fenced revoke: %v %v", commands, err)
	}
	revoke := commands[0].Command
	if err := store.RecordLeaseReceipt(ctx, node.ID, leases.Receipt{
		SessionID: revoke.SessionID, Sequence: revoke.Sequence, PolicySHA256: revoke.PolicySHA256, Action: revoke.Action,
	}); err != nil {
		t.Fatal(err)
	}
	start(4, relays.Retired, nil, nil)
	register(node, nil)
	got, exists, err := store.Relay(ctx, node.ID)
	if err != nil || !exists || got.State != relays.Retired || got.Revision != 5 ||
		got.Authenticates(node.AgentDigest, false) {
		t.Fatalf("retired node was reactivated: %t %v %v", exists, got.State, err)
	}
	replacement := node
	replacement.ID, replacement.StableID, replacement.Generation = "fixture-"+newSessionID()[:8], node.ID, 3
	replacement.AgentDigest, replacement.ProbeDigest = sha256.Sum256([]byte(newSessionID())), sha256.Sum256([]byte(newSessionID()))
	register(replacement, ErrRelayState)
	replacement.Generation = 2
	register(replacement, nil)
	if next, exists, err := store.Relay(ctx, replacement.ID); err != nil || !exists ||
		next.StableID != node.ID || next.Generation != 2 || next.State != relays.Registered {
		t.Fatalf("replacement generation: %v %t %v", next.State, exists, err)
	}
	var events int
	if err := store.db.QueryRow(ctx, `SELECT count(*) FROM relay_lifecycle_events WHERE node_id=$1 AND actor='operator'`,
		node.ID).Scan(&events); err != nil || events != 5 {
		t.Fatalf("audit records = %d, err = %v", events, err)
	}
}
