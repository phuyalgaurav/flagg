package control

import (
	"context"
	"crypto/sha256"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"flagg.app/routing/internal/analytics"
	"flagg.app/routing/internal/games"
)

type analyticsRecorder struct {
	account, session string
}

func (r *analyticsRecorder) ForwardingIntervals(_ context.Context, account, session string, _, _ time.Time) ([]analytics.Interval, error) {
	r.account, r.session = account, session
	return nil, nil
}

func TestAnalyticsManagementAuthenticationAndOwnership(t *testing.T) {
	token := strings.Repeat("s", 40)
	catalog, err := games.Load("", "")
	if err != nil {
		t.Fatal(err)
	}
	store := new(analyticsRecorder)
	api := New(nil, &memoryPresence{}, catalog)
	api.leases = &leaseEndpoint{expected: sha256.Sum256([]byte(token))}
	api.ConfigureAnalytics(store)
	account := "efa9df6b-03d1-4b08-a74d-bc988d37d21d"
	session := "dc8f97c6-e890-4af1-9e7e-9f37d03d2c0b"
	path := "/internal/v1/analytics/"
	get := func(handler http.Handler, route, bearer string, want int) {
		t.Helper()
		req := httptest.NewRequest(http.MethodGet, path+route, nil)
		req.Header.Set("Authorization", "Bearer "+bearer)
		response := httptest.NewRecorder()
		handler.ServeHTTP(response, req)
		if response.Code != want {
			t.Fatalf("status %d, want %d", response.Code, want)
		}
		if want == 200 && response.Header().Get("Cache-Control") != "no-store" {
			t.Fatal("report must be uncacheable")
		}
	}
	management := api.Management()
	get(api.Public(), "home?accountId="+account, token, 404)
	get(management, "home?accountId="+account, "", 401)
	get(management, "home?accountId="+account+"&days=90", token, 400)
	get(management, "home?accountId="+account, token, 200)
	get(management, "sessions/"+session+"?accountId="+account, token, 404)
	if store.account != account || store.session != session {
		t.Fatal("lookup was not scoped to the requested account and session")
	}
}
