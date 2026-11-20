package leases

import (
	"errors"
	"testing"
	"time"
)

func TestLeaseWindowsReserveOnlyAdditionalFreeTime(t *testing.T) {
	now := time.Unix(1795160000, 0)
	profileEnd := now.Add(3 * time.Hour)
	first, debit, basis, err := Window(now, time.Time{}, profileEnd, nil, FreeSeconds)
	if err != nil || first != now.Add(15*time.Second) || debit != 15 || basis != "free" {
		t.Fatalf("initial window: %v %d %s %v", first, debit, basis, err)
	}
	next, debit, basis, err := Window(now.Add(10*time.Second), first, profileEnd, nil, FreeSeconds-15)
	if err != nil || next != now.Add(25*time.Second) || debit != 10 || basis != "free" {
		t.Fatalf("renewed window: %v %d %s %v", next, debit, basis, err)
	}
	last, debit, _, err := Window(now.Add(10*time.Second), first, profileEnd, nil, 5)
	if err != nil || last != now.Add(20*time.Second) || debit != 5 {
		t.Fatalf("final window: %v %d %v", last, debit, err)
	}
	if _, _, _, err := Window(now, time.Time{}, profileEnd, nil, 0); !errors.Is(err, ErrExhausted) {
		t.Fatalf("exhausted free balance: %v", err)
	}
}

func TestPaidLeaseRespectsBothExpiryBoundaries(t *testing.T) {
	now := time.Unix(1795160000, 0)
	paid := now.Add(8 * time.Second)
	expiry := now.Add(20 * time.Second)
	end, debit, basis, err := Window(now, time.Time{}, expiry, &paid, 0)
	if err != nil || !end.Equal(paid) || debit != 0 || basis != "paid" {
		t.Fatalf("paid expiry: %v %d %s %v", end, debit, basis, err)
	}
	paid = now.Add(2 * time.Hour)
	end, debit, basis, err = Window(now, time.Time{}, expiry, &paid, 0)
	if err != nil || !end.Equal(expiry) || debit != 0 || basis != "paid" {
		t.Fatalf("profile expiry: %v %d %s %v", end, debit, basis, err)
	}
}

func TestRefreshedEntitlementPreservesRequestFingerprint(t *testing.T) {
	request := Request{Action: "renew", RequestID: "id"}
	fingerprint := request.Fingerprint()
	paidUntil := time.Now().Add(time.Hour)
	request.AccessUntil = &paidUntil
	if request.Fingerprint() != fingerprint || request.EffectivePaidUntil() != &paidUntil {
		t.Fatal("trusted access must affect the lease window without changing retry identity")
	}
}
