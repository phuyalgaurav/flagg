package registry

import (
	"context"
	"errors"
	"net/netip"
	"os"
	"strings"
	"sync"
	"testing"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/leases"
)

func TestManagedPoolAllocation(t *testing.T) {
	dsn := os.Getenv("FLAGG_TEST_DATABASE_URL")
	if dsn == "" {
		t.Skip("requires a disposable PostgreSQL database")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	store, err := Open(ctx, dsn)
	if err != nil {
		t.Fatal(err)
	}
	defer store.Close()
	if err := store.Migrate(ctx); err != nil {
		t.Fatal(err)
	}
	tx, err := store.db.Begin(ctx)
	if err != nil {
		t.Fatal(err)
	}
	defer tx.Rollback(ctx)
	binding := leases.Binding{Node: newSessionID(), PeerKey: newSessionID(), Pool: netip.MustParsePrefix("10.78.0.0/30")}
	want := netip.MustParseAddr("10.78.0.2")
	for range 2 {
		address, err := allocatePeer(ctx, tx, binding)
		if err != nil || address != want {
			t.Fatalf("address = %s, err = %v", address, err)
		}
	}
	binding.PeerKey = newSessionID()
	if _, err := allocatePeer(ctx, tx, binding); !errors.Is(err, leases.ErrRelayFull) {
		t.Fatalf("depleted addresses returned %v", err)
	}
}

func TestLeaseAuthorityPostgres(t *testing.T) {
	dsn := os.Getenv("FLAGG_TEST_DATABASE_URL")
	if dsn == "" {
		t.Skip("requires a disposable PostgreSQL database")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	r, err := Open(ctx, dsn)
	if err != nil {
		t.Fatal(err)
	}
	defer r.Close()
	if err := r.Migrate(ctx); err != nil {
		t.Fatal(err)
	}
	account, device := newSessionID(), newSessionID()
	scope := leases.Binding{
		Node: "in-fixture-01", PolicyRevision: "fixture", PolicySHA256: strings.Repeat("9", 64),
		PeerKey: newSessionID(), Address: netip.MustParseAddr("10.231.77.2"), Profile: "minecraft-java-test",
		GameID: "minecraft-java", Platform: games.Windows, GameRegion: "in",
		PinnedDestinations: `[{"address":"11.28.0.10","protocol":"udp","port":27015}]`,
		PinnedUntil:        time.Now().Add(time.Hour).UTC(),
	}
	request := leases.Request{Action: "start", AccountID: account, DeviceID: device, GameID: scope.GameID,
		PeerKey: scope.PeerKey, Platform: scope.Platform, GameRegion: scope.GameRegion, RelayID: scope.Node,
	}
	notBefore := time.Now().Add(-time.Minute)
	profileEnd := time.Now().Add(time.Hour)
	call := func(request leases.Request) (leases.Result, error) {
		return r.IssueLease(ctx, request, scope, notBefore, profileEnd)
	}
	type attempt struct {
		req leases.Request
		res leases.Result
		err error
	}
	var group sync.WaitGroup
	attempts := make(chan attempt, 6)
	for range 6 {
		group.Go(func() {
			candidate := request
			candidate.RequestID = newSessionID()
			res, err := call(candidate)
			attempts <- attempt{candidate, res, err}
		})
	}
	group.Wait()
	close(attempts)
	var accepted []attempt
	for a := range attempts {
		if a.err == nil {
			accepted = append(accepted, a)
		} else if !errors.Is(a.err, leases.ErrConflict) {
			t.Fatalf("competing session returned %v", a.err)
		}
	}
	if len(accepted) != 1 {
		t.Fatalf("accepted %d concurrent starts", len(accepted))
	}
	first := accepted[0]
	permit := first.res.Command
	if first.res.FreeRemaining != 3585 || first.res.BillingBasis != "free" {
		t.Fatalf("incorrect or duplicated debit: %+v", first.res)
	}
	repeated, err := call(first.req)
	if err != nil || repeated.Command.SessionID != permit.SessionID || repeated.Command.Sequence != permit.Sequence ||
		repeated.FreeRemaining != first.res.FreeRemaining {
		t.Fatalf("request retry changed outcome: %+v %v", repeated, err)
	}
	changed := first.req
	changed.PaidUntil = &profileEnd
	if _, err := call(changed); !errors.Is(err, leases.ErrConflict) {
		t.Fatalf("reused request with changed input returned %v", err)
	}

	id := leases.Identity{AccountID: account, DeviceID: device, SessionID: permit.SessionID}
	expectState := func(want string) {
		t.Helper()
		got, err := r.LeaseStatus(ctx, id)
		if err != nil || got.State != want {
			t.Fatalf("state = %+v, error = %v, want %s", got, err, want)
		}
	}
	expectState("prepared")
	queue := func(sequence uint64, action string) {
		t.Helper()
		commands, err := r.PendingLeaseCommands(ctx, scope.Node)
		if err != nil {
			t.Fatal(err)
		}
		if sequence == 0 && len(commands) == 0 {
			return
		}
		if len(commands) != 1 || commands[0].Command.Sequence != sequence || commands[0].Command.Action != action {
			t.Fatalf("incorrect queue contents: %+v", commands)
		}
	}
	queue(permit.Sequence, "grant")
	receipt := leases.Receipt{SessionID: permit.SessionID, Sequence: permit.Sequence,
		PolicySHA256: permit.PolicySHA256, Action: "grant"}
	if err := r.RecordLeaseReceipt(ctx, "wrong-node", receipt); !errors.Is(err, leases.ErrConflict) {
		t.Fatalf("wrong relay receipt returned %v", err)
	}
	if err := r.RecordLeaseReceipt(ctx, scope.Node, receipt); err != nil {
		t.Fatal(err)
	}
	expectState("ready")
	queue(0, "")

	renew := first.req
	scope.PinnedDestinations = `[{"address":"11.28.0.11","protocol":"udp","port":27015}]`
	renew.Action, renew.SessionID, renew.RequestID = "renew", id.SessionID, newSessionID()
	renew.PaidUntil = &profileEnd
	renewed, err := call(renew)
	if err != nil || renewed.FreeRemaining != 3585 || renewed.BillingBasis != "paid" ||
		renewed.Command.Sequence <= permit.Sequence {
		t.Fatalf("paid renewal: %+v %v", renewed, err)
	}
	if len(renewed.Command.Destinations) != 1 || renewed.Command.Destinations[0].Address.String() != "11.28.0.10" {
		t.Fatal("renewal switched an active session to the new feed version")
	}

	stop := leases.Request{Action: "stop", AccountID: account, DeviceID: device,
		SessionID: permit.SessionID, RequestID: newSessionID()}
	closed, err := call(stop)
	if err != nil || closed.Command.Action != "revoke" || closed.Command.Sequence <= renewed.Command.Sequence {
		t.Fatalf("stop: %+v %v", closed, err)
	}
	expectState("stop_prepared")
	queue(closed.Command.Sequence, "revoke")
	if err := r.RecordLeaseReceipt(ctx, scope.Node, receipt); !errors.Is(err, leases.ErrConflict) {
		t.Fatalf("grant acknowledgment after stop returned %v", err)
	}
	next := first.req
	next.RequestID = newSessionID()
	if _, err := call(next); !errors.Is(err, leases.ErrConflict) {
		t.Fatalf("started while the previous permit could still forward: %v", err)
	}
	revokeReceipt := leases.Receipt{SessionID: permit.SessionID, Sequence: closed.Command.Sequence,
		PolicySHA256: permit.PolicySHA256, Action: "revoke"}
	if err := r.RecordLeaseReceipt(ctx, scope.Node, revokeReceipt); err != nil {
		t.Fatal(err)
	}
	if err := r.RecordLeaseReceipt(ctx, scope.Node, revokeReceipt); err != nil {
		t.Fatalf("repeat receipt: %v", err)
	}
	expectState("stopped")
	queue(0, "")
	if _, err := call(first.req); !errors.Is(err, leases.ErrExpired) {
		t.Fatalf("old command reissued after stop: %v", err)
	}
	second, err := call(next)
	if err != nil || second.FreeRemaining != 3570 || second.Command.Sequence <= closed.Command.Sequence {
		t.Fatalf("new session after fencing: %+v %v", second, err)
	}
	if len(second.Command.Destinations) != 1 || second.Command.Destinations[0].Address.String() != "11.28.0.11" {
		t.Fatal("new session did not pick up the latest destination snapshot")
	}
}

func TestRekeyRequiresReleaseAndRetainsHistoricalPeerOwnership(t *testing.T) {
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

	now := time.Now()
	request := leases.Request{Action: "start", RequestID: newSessionID(), AccountID: newSessionID(),
		DeviceID: newSessionID(), GameID: "counter-strike-2", Platform: games.Windows, GameRegion: "in",
		RelayID: "in-rekey-fixture", PeerKey: newSessionID()}
	binding := leases.Binding{Node: request.RelayID, PolicyRevision: "fixture", PolicySHA256: strings.Repeat("a", 64),
		PeerKey: request.PeerKey, Address: netip.MustParseAddr("10.232.17.2"), Profile: "steam-fixture",
		GameID: request.GameID, Platform: request.Platform, GameRegion: request.GameRegion}
	issue := func(req leases.Request, scope leases.Binding) (leases.Result, error) {
		return store.IssueLease(ctx, req, scope, now.Add(-time.Minute), now.Add(time.Hour))
	}
	initial, err := issue(request, binding)
	if err != nil {
		t.Fatal(err)
	}
	rekeyed, newBinding := request, binding
	rekeyed.RequestID, rekeyed.PeerKey = newSessionID(), newSessionID()
	newBinding.PeerKey, newBinding.Address = rekeyed.PeerKey, netip.MustParseAddr("10.232.17.3")
	if _, err := issue(rekeyed, newBinding); !errors.Is(err, leases.ErrConflict) {
		t.Fatalf("active lease did not fence a key replacement: %v", err)
	}
	stopped, err := issue(leases.Request{Action: "stop", RequestID: newSessionID(),
		AccountID: request.AccountID, DeviceID: request.DeviceID, SessionID: initial.Command.SessionID}, leases.Binding{})
	if err != nil {
		t.Fatal(err)
	}
	if err := store.RecordLeaseReceipt(ctx, binding.Node, leases.Receipt{SessionID: stopped.Command.SessionID,
		Sequence: stopped.Command.Sequence, PolicySHA256: binding.PolicySHA256, Action: "revoke"}); err != nil {
		t.Fatal(err)
	}
	if _, err := issue(rekeyed, newBinding); err != nil {
		t.Fatalf("key replacement after release failed: %v", err)
	}
	intruder := request
	intruder.RequestID, intruder.AccountID, intruder.DeviceID = newSessionID(), newSessionID(), newSessionID()
	if _, err := issue(intruder, binding); !errors.Is(err, leases.ErrConflict) {
		t.Fatalf("retired key was not reserved for its original device: %v", err)
	}
}
