package registry

import (
	"context"
	"os"
	"testing"
	"time"
)

func TestForwardingIntervalsPostgres(t *testing.T) {
	dsn := os.Getenv("FLAGG_TEST_DATABASE_URL")
	if dsn == "" {
		t.Skip("requires a disposable PostgreSQL database")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 12*time.Second)
	defer cancel()
	store, err := Open(ctx, dsn)
	if err != nil {
		t.Fatal(err)
	}
	defer store.Close()
	if err := store.Migrate(ctx); err != nil {
		t.Fatal(err)
	}
	owner, other, device := newSessionID(), newSessionID(), newSessionID()
	start := time.Date(2026, 11, 20, 0, 0, 0, 0, time.UTC)
	at := func(second int) time.Time { return start.Add(time.Duration(second) * time.Second) }
	execute := func(sql string, args ...any) {
		t.Helper()
		if _, err := store.db.Exec(ctx, sql, args...); err != nil {
			t.Fatal(err)
		}
	}
	for _, account := range []string{owner, other} {
		execute("INSERT INTO lease_accounts (account_id) VALUES ($1)", account)
		execute("INSERT INTO lease_devices (account_id, device_id, peer_key) VALUES ($1, $2, $3)", account, device, newSessionID())
	}
	addSession := func(account string, canary bool, stoppedAt *time.Time) string {
		id := newSessionID()
		execute(`
			INSERT INTO route_sessions
				(session_id, account_id, device_id, relay_id, peer_address, binding, until_at, stopped_at)
			VALUES ($1,$2,$3,'in-fixture','192.0.2.4',
				jsonb_build_object('gameId','valorant','platform','windows','gameRegion','in','canary',$4::boolean),
				$5,$6)
		`, id, account, device, canary, at(400), stoppedAt)
		return id
	}
	grant := func(account, session string, receipt *time.Time, expiry int) {
		execute(`
			INSERT INTO lease_attempts
				(account_id,request_id,session_id,request_hash,command_sequence,command_action,command_expires,applied_at,result)
			VALUES ($1,$2,$3,'test',nextval('relay_permit_sequence'),'grant',$4,$5,'{}')
		`, account, newSessionID(), session, at(expiry), receipt)
	}
	stop := at(140)
	session := addSession(owner, false, &stop)
	first, renewal, resumed := at(-20), at(25), at(100)
	grant(owner, session, &first, 33)
	grant(owner, session, &renewal, 63)
	grant(owner, session, &resumed, 300)
	grant(owner, session, nil, 399)
	grant(owner, addSession(owner, true, nil), &resumed, 160)
	grant(other, addSession(other, false, nil), &resumed, 160)

	got, err := store.ForwardingIntervals(ctx, owner, "", start, at(350))
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != 2 || !got[0].Start.Equal(start) || !got[0].End.Equal(at(60)) ||
		!got[1].Start.Equal(at(100)) || !got[1].End.Equal(stop) || got[0].ID != session {
		t.Fatalf("expected merged grants, a gap, and stop clipping, got %+v", got)
	}
	if foreign, err := store.ForwardingIntervals(ctx, other, session, start, at(350)); err != nil || len(foreign) != 0 {
		t.Fatalf("foreign session lookup returned %+v, %v", foreign, err)
	}
}
