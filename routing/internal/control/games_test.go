package control

import (
	"crypto/ed25519"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/relays"
)

func TestDiscoveryAndRoutePlan(t *testing.T) {
	now := time.Now().UTC()
	policyHash := strings.Repeat("1", 64)
	catalog := signedCatalog(t, games.Approval{
		GameID: "valorant", Platform: games.Windows, GameRegion: "sg",
		RelayID: "in-blr-01", ProfileID: "valorant-test", PolicySHA256: policyHash,
		ComparableTarget: "valorant-sg-test", AuthorizationRef: "owned-fixture",
		QualificationRef: "lab-fixture", Visibility: "public",
		NotBefore: now.Add(-time.Hour), ExpiresAt: now.Add(time.Hour),
	})
	store := &memoryPresence{agent: true, ready: true}
	api := New([]Node{{ID: "in-blr-01", Region: "in", GamePolicySHA256: policyHash,
		State: relays.Serving, ProbeDigest: sha256.Sum256([]byte(strings.Repeat("p", 32)))}}, store, catalog)
	handler := api.Public()
	send := func(method, path, body string, want int) string {
		t.Helper()
		w := httptest.NewRecorder()
		handler.ServeHTTP(w, httptest.NewRequest(method, path, strings.NewReader(body)))
		if w.Code != want {
			t.Fatalf("%s %s returned %d: %s", method, path, w.Code, w.Body.String())
		}
		return w.Body.String()
	}

	var list struct {
		Games []games.Game
	}
	result := send(http.MethodGet, "/v1/games?platform=android", "", 200)
	if err := json.Unmarshal([]byte(result), &list); err != nil ||
		!slices.ContainsFunc(list.Games, func(game games.Game) bool { return game.ID == "pubg-mobile" }) ||
		slices.ContainsFunc(list.Games, func(game games.Game) bool { return game.ID == "valorant" }) {
		t.Fatalf("unexpected Android catalog: %s", result)
	}
	scopes := send(http.MethodGet, "/v1/games/mobile-legends", "", 200)
	if !strings.Contains(scopes, "approved-destinations") || !strings.Contains(scopes, "selected-package") {
		t.Fatalf("missing platform-specific scopes: %s", scopes)
	}
	send(http.MethodGet, "/v1/games/no-such-game", "", 404)
	send(http.MethodGet, "/v1/games/valorant/routes?platform=ios&gameRegion=sg", "", 422)

	valorant := "/v1/games/valorant"
	query := "/routes?platform=windows&gameRegion=sg"
	for _, scenario := range []struct {
		path, reason string
	}{
		{valorant + query, "READY_FOR_MEASUREMENT"},
		{valorant + query + "&relayPreference=sg", "RELAY_UNAVAILABLE"},
		{strings.ReplaceAll(valorant+query, "gameRegion=sg", "gameRegion=in"), "PROFILE_UNAVAILABLE"},
		{"/v1/games/counter-strike-2" + query, "PROFILE_UNAVAILABLE"},
	} {
		result := send(http.MethodGet, scenario.path, "", 200)
		if !strings.Contains(result, scenario.reason) || strings.Contains(result, "owned-fixture") {
			t.Fatalf("incorrect candidate visibility: %s", result)
		}
	}
	api.nodes[0].GamePolicySHA256 = strings.Repeat("0", 64)
	if got := send(http.MethodGet, valorant+query, "", 200); !strings.Contains(got, "RELAY_UNAVAILABLE") {
		t.Fatalf("mismatched policy was eligible: %s", got)
	}
	api.nodes[0].GamePolicySHA256 = policyHash

	body, err := json.Marshal(map[string]any{
		"revision": catalog.Revision(), "platform": "windows", "gameRegion": "sg",
		"measurement": games.Measurement{ComparableTarget: "valorant-sg-test", MeasuredAt: now,
			WindowMS: 5300, PayloadBytes: 48, DeadlineMS: 225,
			Direct: games.Samples{RTTMS: slices.Repeat([]uint16{76}, 24)},
			Relays: map[string]games.Samples{"in-blr-01": {RTTMS: slices.Repeat([]uint16{45}, 24)}},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	plan := valorant + "/route-plan"
	if got := send(http.MethodPost, plan, string(body), 200); !strings.Contains(got, "MEASURED_IMPROVEMENT") {
		t.Fatalf("wrong route plan: %s", got)
	}
	send(http.MethodPost, plan, strings.Replace(string(body), catalog.Revision(), "stale", 1), 409)
	store.ready = false
	if got := send(http.MethodPost, plan, string(body), 200); !strings.Contains(got, "RELAY_UNAVAILABLE") {
		t.Fatalf("unready relay was recommended: %s", got)
	}
}

func signedCatalog(t *testing.T, approval games.Approval) *games.Catalog {
	t.Helper()
	key, signer, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	files := t.TempDir()
	keyPath, releasePath := filepath.Join(files, "verify.pub"), filepath.Join(files, "release.token")
	raw, err := json.Marshal(map[string]any{"version": 1, "revision": "test-v1", "approvals": []games.Approval{approval}})
	if err != nil {
		t.Fatal(err)
	}
	encode := base64.RawURLEncoding.EncodeToString
	if err := os.WriteFile(keyPath, []byte(base64.StdEncoding.EncodeToString(key)), 0600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(releasePath, []byte(encode(raw)+"."+encode(ed25519.Sign(signer, raw))), 0600); err != nil {
		t.Fatal(err)
	}
	catalog, err := games.Load(releasePath, keyPath)
	if err != nil {
		t.Fatal(err)
	}
	return catalog
}
