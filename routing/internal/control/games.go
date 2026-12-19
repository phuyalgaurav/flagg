package control

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"slices"
	"strings"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
	"flagg.app/routing/internal/leases"
)

type gameEntry struct {
	games.Game
	RoutingStatus string `json:"routingStatus"`
}

type gameRegion struct {
	Platform   games.Platform `json:"platform"`
	GameRegion string         `json:"gameRegion"`
}

func (a *API) listGames(w http.ResponseWriter, r *http.Request) {
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	platform := games.Platform(r.URL.Query().Get("platform"))
	if platform != "" && platform.Scope() == "" {
		gameError(w, http.StatusBadRequest, "INVALID_PLATFORM")
		return
	}
	now := time.Now()
	list := make([]gameEntry, 0, len(catalog.List()))
	for _, game := range catalog.List() {
		if platform == "" || game.Supports(platform) {
			status := "planned"
			if len(catalog.PublicApprovals(now, game.ID, platform, "")) > 0 {
				status = "profile_approved"
			}
			list = append(list, gameEntry{Game: game, RoutingStatus: status})
		}
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{"revision": catalog.Revision(), "games": list})
}

func (a *API) gameDetails(w http.ResponseWriter, r *http.Request) {
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	game, ok := lookupGame(w, r, catalog)
	if !ok {
		return
	}
	scopes := make(map[games.Platform]string, len(game.Platforms))
	for _, platform := range game.Platforms {
		scopes[platform] = platform.Scope()
	}
	regions := make([]gameRegion, 0)
	for _, approval := range catalog.PublicApprovals(time.Now(), game.ID, "", "") {
		match := gameRegion{approval.Platform, approval.GameRegion}
		if !slices.Contains(regions, match) {
			regions = append(regions, match)
		}
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{
		"revision": catalog.Revision(), "game": game, "routingScopes": scopes, "approvedGameRegions": regions,
	})
}

type routeRequest struct {
	Platform        games.Platform `json:"platform"`
	GameRegion      string         `json:"gameRegion"`
	RelayPreference string         `json:"relayPreference"`
	canary          bool
	renewal         bool
}

func (a *API) gameRoutes(w http.ResponseWriter, r *http.Request) {
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	game, ok := lookupGame(w, r, catalog)
	if !ok {
		return
	}
	query := r.URL.Query()
	request := routeRequest{
		Platform: games.Platform(query.Get("platform")), GameRegion: query.Get("gameRegion"),
		RelayPreference: query.Get("relayPreference"),
	}
	candidates, reason, ok := a.routes(w, r, catalog, game, request)
	if !ok {
		return
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{
		"revision": catalog.Revision(), "gameId": game.ID, "platform": request.Platform,
		"gameRegion": request.GameRegion, "routingScope": request.Platform.Scope(), "candidates": candidates,
		"directAvailable": true, "reason": reason,
	})
}

func (a *API) gameRoutePlan(w http.ResponseWriter, r *http.Request) {
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	game, ok := lookupGame(w, r, catalog)
	if !ok {
		return
	}
	var body struct {
		routeRequest
		Revision    string            `json:"revision"`
		Measurement games.Measurement `json:"measurement"`
	}
	defer r.Body.Close()
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, 16*1024))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(&body); err != nil || decoder.Decode(new(any)) != io.EOF {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_PLAN")
		return
	}
	if body.Revision != catalog.Revision() {
		httpserver.JSON(w, http.StatusConflict, map[string]string{
			"error": "CATALOG_REVISION_CHANGED", "revision": catalog.Revision(),
		})
		return
	}
	candidates, reason, ok := a.routes(w, r, catalog, game, body.routeRequest)
	if !ok {
		return
	}
	if len(candidates) == 0 {
		httpserver.JSON(w, http.StatusOK, games.Decision{Mode: "direct", Reason: reason})
		return
	}
	decision, err := games.Select(time.Now(), candidates, body.Measurement)
	if err != nil {
		httpserver.JSON(w, http.StatusBadRequest, map[string]string{"error": "INVALID_ROUTE_MEASUREMENT", "message": err.Error()})
		return
	}
	httpserver.JSON(w, http.StatusOK, decision)
}

func lookupGame(w http.ResponseWriter, r *http.Request, catalog *games.Catalog) (games.Game, bool) {
	game, ok := catalog.Game(r.PathValue("id"))
	if !ok {
		gameError(w, http.StatusNotFound, "UNKNOWN_GAME")
	}
	return game, ok
}

func (a *API) routes(w http.ResponseWriter, r *http.Request, catalog *games.Catalog, game games.Game, request routeRequest) ([]games.Candidate, string, bool) {
	preference := request.RelayPreference
	if (preference != "" && preference != "auto" && !ApprovedID(preference)) || !games.ValidRegion(request.GameRegion) {
		gameError(w, http.StatusBadRequest, "INVALID_REGION")
		return nil, "", false
	}
	if !game.Supports(request.Platform) {
		gameError(w, http.StatusUnprocessableEntity, "PLATFORM_UNSUPPORTED")
		return nil, "", false
	}
	candidates := make([]games.Candidate, 0)
	approvals := catalog.Approvals(time.Now(), game.ID, request.Platform, request.GameRegion, request.canary)
	if len(approvals) == 0 {
		return candidates, "PROFILE_UNAVAILABLE", true
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	fresh, err := a.store.Fresh(ctx)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
		return nil, "", false
	}
	forwarding, err := a.store.FreshForwarding(ctx)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
		return nil, "", false
	}
	inventory, err := a.relayNodes(ctx)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
		return nil, "", false
	}
	now := time.Now()
	feedUnavailable := false
	for _, approval := range approvals {
		for _, node := range inventory {
			if node.ID == approval.RelayID && node.GamePolicySHA256 == approval.PolicySHA256 &&
				node.AllowsGrant(request.renewal, now) && node.ForwardingReady(fresh, forwarding) &&
				(request.renewal || node.MaxSessions == 0 || node.ActiveSessions < node.MaxSessions) && (preference == "" || preference == "auto" || preference == node.Region) {
				if node.TunnelEndpoint != "" {
					store, exists := a.store.(policyPresence)
					if !exists {
						continue
					}
					ready, err := store.PolicyReady(ctx, node.ID, approval.PolicySHA256)
					if err != nil {
						gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
						return nil, "", false
					}
					if !ready {
						continue
					}
				}
				if approval.SharedDestinations && node.TunnelEndpoint == "" {
					continue
				}
				if !request.canary && !request.renewal && (approval.SharedDestinations || a.feed.manages(node.ID, approval.ProfileID)) {
					_, err := a.feed.available(ctx, approval.ProfileID, time.Now().UTC())
					if errors.Is(err, leases.ErrDestinationFeed) {
						feedUnavailable = true
						continue
					}
					if err != nil {
						gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
						return nil, "", false
					}
				}
				candidates = append(candidates, games.Candidate{
					RelayID: node.ID, RelayRegion: node.Region, RelayLabel: node.Label, LocationLabel: node.DisplayLocation(), ProfileID: approval.ProfileID,
					PolicySHA256: approval.PolicySHA256, ComparableTarget: approval.ComparableTarget,
					TrafficScope: approval.TrafficScope, Headroom: max(0, node.MaxSessions-node.ActiveSessions),
				})
				break
			}
		}
	}
	slices.SortFunc(candidates, func(a, b games.Candidate) int { return strings.Compare(a.RelayID, b.RelayID) })
	reason := "READY_FOR_MEASUREMENT"
	if len(candidates) == 0 {
		reason = "RELAY_UNAVAILABLE"
		if feedUnavailable {
			reason = "DESTINATION_FEED_UNAVAILABLE"
		}
	}
	return candidates, reason, true
}

func gameError(w http.ResponseWriter, status int, code string) {
	httpserver.JSON(w, status, map[string]string{"error": code})
}
