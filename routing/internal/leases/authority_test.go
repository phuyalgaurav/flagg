package leases

import (
	"errors"
	"testing"
	"time"
)

func TestLeaseWindow(t *testing.T) {
	now := time.Unix(1795160000, 0)
	expiry := now.Add(20 * time.Second)
	first, err := Window(now, time.Time{}, expiry)
	if err != nil || first != now.Add(15*time.Second) {
		t.Fatal(first, err)
	}
	if _, err := Window(now, first, expiry); !errors.Is(err, ErrNotDue) {
		t.Fatal(err)
	}
	if end, err := Window(now.Add(10*time.Second), first, expiry); err != nil || end != expiry {
		t.Fatal(end, err)
	}
	if _, err := Window(expiry, first, expiry); !errors.Is(err, ErrProfile) {
		t.Fatal(err)
	}
}
