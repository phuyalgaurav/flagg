package control

import (
	"net/http"
	"slices"
	"strings"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
)

type routingLocation struct {
	ID    string `json:"id"`
	Label string `json:"label"`
}

func (a *API) routingOptions(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	game, ok := lookupGame(w, r, catalog)
	if !ok {
		return
	}
	query := r.URL.Query()
	platform, region := games.Platform(query.Get("platform")), query.Get("gameRegion")
	if !game.Supports(platform) {
		gameError(w, http.StatusUnprocessableEntity, "PLATFORM_UNSUPPORTED")
		return
	}
	if !games.ValidRegion(region) {
		gameError(w, http.StatusBadRequest, "INVALID_REGION")
		return
	}
	regions := make([]string, 0)
	for _, approval := range catalog.PublicApprovals(time.Now(), game.ID, platform, "") {
		if !slices.Contains(regions, approval.GameRegion) {
			regions = append(regions, approval.GameRegion)
		}
	}
	slices.Sort(regions)

	locations := []routingLocation{{ID: "auto", Label: "Automatic"}}
	reason := "GAME_REGION_UNAVAILABLE"
	if slices.Contains(regions, region) {
		candidates, _, ok := a.routes(w, r, catalog, game, routeRequest{Platform: platform, GameRegion: region})
		if !ok {
			return
		}
		labels := map[string]string{}
		for _, candidate := range candidates {
			if _, known := labels[candidate.RelayRegion]; !known && candidate.RelayRegion != "auto" {
				labels[candidate.RelayRegion] = candidate.LocationLabel
			}
		}
		for id, label := range labels {
			locations = append(locations, routingLocation{ID: id, Label: label})
		}
		slices.SortFunc(locations[1:], func(left, right routingLocation) int { return strings.Compare(left.ID, right.ID) })
		reason = "RELAY_LOCATION_UNAVAILABLE"
		if len(labels) > 0 {
			reason = "READY_FOR_MEASUREMENT"
		}
	}
	w.Header().Set("Cache-Control", "no-store")
	httpserver.JSON(w, http.StatusOK, map[string]any{
		"revision": catalog.Revision(), "validUntil": time.Now().UTC().Add(5 * time.Second),
		"gameId": game.ID, "gameRegion": region, "gameRegions": regions, "relayLocations": locations,
		"directAvailable": true, "reason": reason,
	})
}
