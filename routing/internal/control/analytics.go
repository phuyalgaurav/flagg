package control

import (
	"context"
	"net/http"
	"regexp"
	"time"
	_ "time/tzdata"

	"flagg.app/routing/internal/analytics"
	"flagg.app/routing/internal/httpserver"
)

var analyticsUUID = regexp.MustCompile(`^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$`)

type analyticsStore interface {
	ForwardingIntervals(context.Context, string, string, time.Time, time.Time) ([]analytics.Interval, error)
}

type analyticsEndpoint struct {
	store    analyticsStore
	inFlight chan struct{}
}

func (a *API) ConfigureAnalytics(store analyticsStore) {
	a.analytics = &analyticsEndpoint{store: store, inFlight: make(chan struct{}, 2)}
}

func (a *API) playerAnalytics(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}
	params := r.URL.Query()
	accountID, sessionID := params.Get("accountId"), r.PathValue("session")
	if !analyticsUUID.MatchString(accountID) || (sessionID != "" && !analyticsUUID.MatchString(sessionID)) {
		gameError(w, http.StatusBadRequest, "INVALID_ANALYTICS_IDENTITY")
		return
	}
	days := 7
	switch params.Get("days") {
	case "", "7":
	case "30":
		days = 30
	default:
		gameError(w, http.StatusBadRequest, "INVALID_ANALYTICS_WINDOW")
		return
	}
	zone := params.Get("zone")
	if zone == "" {
		zone = "Asia/Kathmandu"
	}
	loc, err := time.LoadLocation(zone)
	if err != nil || zone == "Local" {
		gameError(w, http.StatusBadRequest, "INVALID_ANALYTICS_ZONE")
		return
	}
	select {
	case a.analytics.inFlight <- struct{}{}:
		defer func() { <-a.analytics.inFlight }()
	default:
		gameError(w, http.StatusServiceUnavailable, "ANALYTICS_BUSY")
		return
	}

	now := time.Now().UTC()
	start := analytics.StartOfDay(now, loc).AddDate(0, 0, 1-days)
	ctx, cancel := context.WithTimeout(r.Context(), 800*time.Millisecond)
	defer cancel()
	intervals, err := a.analytics.store.ForwardingIntervals(ctx, accountID, sessionID, start, now)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "ANALYTICS_UNAVAILABLE")
		return
	}
	nodes, err := a.relayNodes(ctx)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "ANALYTICS_UNAVAILABLE")
		return
	}
	nodeLabels := make(map[string]string, len(nodes))
	for _, node := range nodes {
		nodeLabels[node.ID] = node.Label
	}
	for i := range intervals {
		interval := &intervals[i]
		if game, ok := a.catalog.Game(interval.GameID); ok {
			interval.GameName = game.Name
		} else {
			interval.GameName = interval.GameID
		}
		interval.RelayLabel = nodeLabels[interval.RelayID]
	}
	report := analytics.Summarize(intervals, start, now, days)
	if sessionID == "" {
		httpserver.JSON(w, http.StatusOK, report)
		return
	}
	if len(report.RecentSessions) == 0 {
		gameError(w, http.StatusNotFound, "SESSION_NOT_FOUND")
		return
	}
	httpserver.JSON(w, http.StatusOK, struct {
		SchemaVersion int               `json:"schemaVersion"`
		Source        string            `json:"source"`
		Window        analytics.Window  `json:"window"`
		Session       analytics.Session `json:"session"`
	}{report.SchemaVersion, report.Source, report.Window, report.RecentSessions[0]})
}
