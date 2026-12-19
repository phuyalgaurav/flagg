package control

import (
	"context"
	"crypto/sha256"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/relays"
)

type memoryPresence struct {
	agent bool
	ready bool
}

func (p *memoryPresence) Ping(context.Context) error { return nil }
func (p *memoryPresence) Record(context.Context, string) error {
	p.agent = true
	return nil
}
func (p *memoryPresence) RecordForwarding(_ context.Context, _ string, ready bool) error {
	p.ready = ready
	return nil
}
func (p *memoryPresence) Fresh(context.Context) (map[string]bool, error) {
	return map[string]bool{"in-blr-01": p.agent}, nil
}
func (p *memoryPresence) FreshForwarding(context.Context) (map[string]bool, error) {
	return map[string]bool{"in-blr-01": p.ready}, nil
}

func TestDirectoryNeedsIndependentForwardingReport(t *testing.T) {
	heartbeat := strings.Repeat("h", 32)
	probe := strings.Repeat("p", 32)
	store := &memoryPresence{}
	catalog, err := games.Load("", "")
	if err != nil {
		t.Fatal(err)
	}
	api := New([]Node{{ID: "in-blr-01", State: relays.Serving, AgentDigest: sha256.Sum256([]byte(heartbeat)), ProbeDigest: sha256.Sum256([]byte(probe))}}, store, catalog)
	management := api.Management()
	submit := func(path, token, body string, status int) {
		t.Helper()
		request := httptest.NewRequest(http.MethodPost, "/internal/v1/nodes/in-blr-01/"+path, strings.NewReader(body))
		request.Header.Set("Authorization", "Bearer "+token)
		response := httptest.NewRecorder()
		management.ServeHTTP(response, request)
		if response.Code != status {
			t.Fatalf("%s returned %d, want %d", path, response.Code, status)
		}
	}
	assertReady := func(want bool) {
		t.Helper()
		response := httptest.NewRecorder()
		api.Public().ServeHTTP(response, httptest.NewRequest(http.MethodGet, "/v1/regions", nil))
		var payload struct{ Nodes []publicNode }
		if err := json.Unmarshal(response.Body.Bytes(), &payload); err != nil ||
			len(payload.Nodes) != 1 || payload.Nodes[0].ForwardingReady != want {
			t.Fatalf("unexpected directory response %s", response.Body.String())
		}
	}
	valid := `{"forwardingReady":true,"cleanProbes":40}`
	submit("heartbeat", heartbeat, "", 204)
	assertReady(false)
	submit("forwarding", heartbeat, valid, 401)
	submit("forwarding", probe, `{"forwardingReady":true,"cleanProbes":39}`, 400)
	assertReady(false)
	submit("forwarding", probe, valid, 204)
	assertReady(true)
	submit("forwarding", probe, `{"forwardingReady":false,"cleanProbes":0}`, 204)
	assertReady(false)
	submit("forwarding", probe, valid, 204)
	store.agent = false
	assertReady(false)
}
