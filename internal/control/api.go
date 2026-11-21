package control

import (
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/json"
	"io"
	"net/http"
	"strings"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
	"flagg.app/routing/internal/pathprobe"
)

type Presence interface {
	Ping(context.Context) error
	Record(context.Context, string) error
	Fresh(context.Context) (map[string]bool, error)
	RecordForwarding(context.Context, string, bool) error
	FreshForwarding(context.Context) (map[string]bool, error)
}

type publicNode struct {
	ID              string `json:"id"`
	Region          string `json:"region"`
	Label           string `json:"label"`
	ProbeURL        string `json:"probeUrl,omitempty"`
	AgentReporting  bool   `json:"agentReporting"`
	ForwardingReady bool   `json:"forwardingReady"`
}

type API struct {
	nodes     []Node
	store     Presence
	catalog   *games.Catalog
	leases    *leaseEndpoint
	analytics *analyticsEndpoint
	feed      *destinationEndpoint
}

func New(nodes []Node, store Presence, catalog *games.Catalog) *API {
	return &API{nodes: nodes, store: store, catalog: catalog}
}

func (a *API) Public() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", httpserver.Health)
	mux.HandleFunc("GET /readyz", a.ready)
	mux.HandleFunc("GET /v1/regions", a.regions)
	mux.HandleFunc("GET /v1/games", a.listGames)
	mux.HandleFunc("GET /v1/games/{id}", a.gameDetails)
	mux.HandleFunc("GET /v1/games/{id}/routes", a.gameRoutes)
	mux.HandleFunc("POST /v1/games/{id}/route-plan", a.gameRoutePlan)
	return mux
}

func (a *API) Management() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("POST /internal/v1/nodes/{id}/heartbeat", a.heartbeat)
	mux.HandleFunc("POST /internal/v1/nodes/{id}/forwarding", a.forwarding)
	if a.leases != nil {
		if a.analytics != nil {
			mux.HandleFunc("GET /internal/v1/analytics/home", a.playerAnalytics)
			mux.HandleFunc("GET /internal/v1/analytics/sessions/{session}", a.playerAnalytics)
		}
		mux.HandleFunc("POST /internal/v1/leases/{action}", a.issueLease)
		mux.HandleFunc("GET /internal/v1/leases/{session}", a.leaseStatus)
		mux.HandleFunc("POST /internal/v1/nodes/{id}/lease-receipts", a.leaseReceipt)
		mux.HandleFunc("GET /internal/v1/nodes/{id}/lease-commands", a.leaseCommands)
		if a.feed != nil {
			mux.HandleFunc("POST /internal/v1/nodes/{id}/lease-commands", a.publishDestinations)
		}
	}
	return mux
}

func (a *API) ready(w http.ResponseWriter, r *http.Request) {
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if err := a.store.Ping(ctx); err != nil {
		httpserver.JSON(w, http.StatusServiceUnavailable, map[string]string{"status": "unavailable"})
		return
	}
	httpserver.JSON(w, http.StatusOK, map[string]string{"status": "ready"})
}

func (a *API) regions(w http.ResponseWriter, r *http.Request) {
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	fresh, err := a.store.Fresh(ctx)
	if err != nil {
		httpserver.JSON(w, http.StatusServiceUnavailable, map[string]string{"error": "registry_unavailable"})
		return
	}
	forwarding, err := a.store.FreshForwarding(ctx)
	if err != nil {
		httpserver.JSON(w, http.StatusServiceUnavailable, map[string]string{"error": "registry_unavailable"})
		return
	}
	nodes := make([]publicNode, 0, len(a.nodes))
	for _, node := range a.nodes {
		nodes = append(nodes, publicNode{
			ID: node.ID, Region: node.Region, Label: node.Label,
			ProbeURL: node.ProbeURL, AgentReporting: fresh[node.ID],
			ForwardingReady: node.forwardingReady(fresh, forwarding),
		})
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{"nodes": nodes})
}

func (a *API) authenticateNode(r *http.Request, forwarding bool) bool {
	header, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
	if !ok || !ValidToken(header) {
		return false
	}
	for _, node := range a.nodes {
		if node.ID == r.PathValue("id") {
			token := node.token
			if forwarding {
				token = node.probeToken
			}
			expected, actual := sha256.Sum256([]byte(token)), sha256.Sum256([]byte(header))
			return token != "" && subtle.ConstantTimeCompare(expected[:], actual[:]) == 1
		}
	}
	return false
}

func (a *API) heartbeat(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateNode(r, false) {
		w.WriteHeader(http.StatusUnauthorized)
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if err := a.store.Record(ctx, r.PathValue("id")); err != nil {
		w.WriteHeader(http.StatusServiceUnavailable)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (a *API) forwarding(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateNode(r, true) {
		w.WriteHeader(http.StatusUnauthorized)
		return
	}
	defer r.Body.Close()
	payload := struct {
		ForwardingReady *bool `json:"forwardingReady"`
		CleanProbes     int   `json:"cleanProbes"`
	}{}
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1024))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(&payload); err != nil || decoder.Decode(new(any)) != io.EOF ||
		payload.ForwardingReady == nil || payload.CleanProbes < 0 || payload.CleanProbes > pathprobe.RequiredSamples ||
		*payload.ForwardingReady != (payload.CleanProbes == pathprobe.RequiredSamples) {
		w.WriteHeader(http.StatusBadRequest)
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if err := a.store.RecordForwarding(ctx, r.PathValue("id"), *payload.ForwardingReady); err != nil {
		w.WriteHeader(http.StatusServiceUnavailable)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}
