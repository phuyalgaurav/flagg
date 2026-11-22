package games

import (
	"crypto/ed25519"
	"encoding/base64"
	"encoding/json"
	"strings"
	"testing"
	"time"
)

func TestGameApprovalScopeAndExpiry(t *testing.T) {
	catalog, err := Load("", "")
	if err != nil {
		t.Fatal(err)
	}
	pub, signer, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	now := time.Now().UTC()
	approval := Approval{
		GameID: "valorant", Platform: Windows, GameRegion: "sg", RelayID: "in-01",
		ProfileID: "valorant-sg", PolicySHA256: strings.Repeat("b", 64), ComparableTarget: "test-sg",
		AuthorizationRef: "test-authorization", QualificationRef: "test-report", Visibility: "public",
		NotBefore: now.Add(-time.Hour), ExpiresAt: now.Add(time.Hour),
	}
	sign := func(approvals ...Approval) []byte {
		t.Helper()
		payload, err := json.Marshal(release{Version: 1, Revision: "fixture-v1", Approvals: approvals})
		if err != nil {
			t.Fatal(err)
		}
		encode := base64.RawURLEncoding.EncodeToString
		return []byte(encode(payload) + "." + encode(ed25519.Sign(signer, payload)))
	}
	if err := catalog.verify(sign(approval), pub); err != nil {
		t.Fatal(err)
	}
	if got := catalog.PublicApprovals(now, "valorant", Windows, "sg"); len(got) != 1 ||
		len(catalog.PublicApprovals(now, "valorant", Android, "sg")) != 0 ||
		len(catalog.PublicApprovals(now, "valorant", Windows, "in")) != 0 ||
		len(catalog.PublicApprovals(approval.ExpiresAt, "valorant", Windows, "sg")) != 0 {
		t.Fatal("approval escaped its scope or validity window")
	}
	if err := catalog.verify(sign(approval, approval), pub); err == nil {
		t.Fatal("duplicate approval accepted")
	}
	if err := catalog.verify(append([]byte("a"), sign(approval)...), pub); err == nil {
		t.Fatal("tampered approval accepted")
	}
	bad := approval
	bad.Platform = Android
	if err := catalog.verify(sign(bad), pub); err == nil {
		t.Fatal("approval for an unsupported platform accepted")
	}
	approval.Visibility = "canary"
	if err := catalog.verify(sign(approval), pub); err != nil {
		t.Fatal(err)
	}
	if len(catalog.PublicApprovals(now, "valorant", Windows, "sg")) != 0 {
		t.Fatal("canary appeared in the public catalog")
	}
	if got := catalog.Approvals(now, "valorant", Windows, "sg", true); len(got) != 1 || got[0].Visibility != "canary" {
		t.Fatal("an authorized private canary must be selectable")
	}
}
