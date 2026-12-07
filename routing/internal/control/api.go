package control

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"io"
	"net/http"
	"strings"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
	"flagg.app/routing/internal/pathprobe"
	"flagg.app/routing/internal/relays"
)

type Presence interface {
	Ping(context.Context) error
	Record(context.Context, string) error
	Fresh(context.Context) (map[string]bool, error)
	RecordForwarding(context.Context, string, bool) error
	FreshForwarding(context.Context) (map[string]bool, error)
}

type RelayInventory interface {
	Relays(context.Context) ([]relays.Node, error)
	Relay(context.Context, string) (relays.Node, bool, error)
	EnrollRelay(context.Context, string, [sha256.Size]byte, [sha256.Size]byte) (bool, error)
}

type publicNode struct {
	ID              string `json:"id"`
	Region          string `json:"region"`
	Label           string `json:"label"`
	LocationLabel   string `json:"locationLabel,omitempty"`
	ProbeURL        string `json:"probeUrl,omitempty"`
	AgentReporting  bool   `json:"agentReporting"`
	ForwardingReady bool   `json:"forwardingReady"`
}

type API struct {
	nodes      []Node
	inventory  RelayInventory
	store      Presence
	catalog    *games.Catalog
	approvals  func(context.Context) (*games.Catalog, error)
	leases     *leaseEndpoint
	comparison *comparisonAPI
	analytics  *analyticsEndpoint
	feed       *destinationEndpoint
}

func New(nodes []Node, store Presence, catalog *games.Catalog) *API {
	return &API{nodes: nodes, store: store, catalog: catalog}
}

func (a *API) UseRelayRegistry(inventory RelayInventory) {
	a.inventory = inventory
}

func (a *API) UseApprovalRegistry(load func(context.Context) (*games.Catalog, error)) {
	a.approvals = load
}

func (a *API) requestCatalog(w http.ResponseWriter, r *http.Request) (*games.Catalog, bool) {
	if a.approvals == nil {
		return a.catalog, true
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	catalog, err := a.approvals(ctx)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "CATALOG_UNAVAILABLE")
		return nil, false
	}
	return catalog, true
}

func (a *API) relayNodes(ctx context.Context) ([]Node, error) {
	if a.inventory != nil {
		return a.inventory.Relays(ctx)
	}
	return a.nodes, nil
}

func (a *API) relayNode(ctx context.Context, id string) (Node, bool, error) {
	if a.inventory != nil {
		return a.inventory.Relay(ctx, id)
	}
	for _, node := range a.nodes {
		if node.ID == id {
			return node, true, nil
		}
	}
	return Node{}, false, nil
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
	if a.inventory != nil {
		mux.HandleFunc("POST /internal/v2/relays/{id}/enroll", a.enrollRelay)
	}
	if a.leases != nil {
		mux.HandleFunc("GET /internal/v2/games/{id}/routing-options", a.routingOptions)
		if a.comparison != nil {
			mux.HandleFunc("POST /internal/v2/route-attempts", a.newRouteAttempt)
			mux.HandleFunc("POST /internal/v2/route-attempts/{attempt}/measurements", a.routeMeasurements)
			mux.HandleFunc("POST /internal/v2/sessions/{action}", a.sessionV2)
			mux.HandleFunc("GET /internal/v2/sessions/{session}", a.leaseStatus)
		}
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
	if a.inventory != nil {
		if _, err := a.relayNodes(ctx); err != nil {
			httpserver.JSON(w, http.StatusServiceUnavailable, map[string]string{"status": "unavailable"})
			return
		}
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
	inventory, err := a.relayNodes(ctx)
	if err != nil {
		httpserver.JSON(w, http.StatusServiceUnavailable, map[string]string{"error": "registry_unavailable"})
		return
	}
	nodes := make([]publicNode, 0, len(inventory))
	for _, node := range inventory {
		if node.State != relays.Serving {
			continue
		}
		nodes = append(nodes, publicNode{
			ID: node.ID, Region: node.Region, Label: node.Label, LocationLabel: node.LocationLabel,
			ProbeURL: node.ProbeURL, AgentReporting: fresh[node.ID],
			ForwardingReady: node.ForwardingReady(fresh, forwarding),
		})
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{"nodes": nodes})
}

func (a *API) authenticateNode(w http.ResponseWriter, r *http.Request, forwarding bool) (Node, bool) {
	header, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
	id := r.PathValue("id")
	if !ok || !ValidToken(header) || !ApprovedID(id) {
		gameError(w, http.StatusUnauthorized, "NODE_AUTH_REQUIRED")
		return Node{}, false
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	node, found, err := a.relayNode(ctx, id)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
		return Node{}, false
	}
	if !found || !node.Authenticates(sha256.Sum256([]byte(header)), forwarding) {
		gameError(w, http.StatusUnauthorized, "NODE_AUTH_REQUIRED")
		return Node{}, false
	}
	return node, true
}

func (a *API) heartbeat(w http.ResponseWriter, r *http.Request) {
	if _, ok := a.authenticateNode(w, r, false); !ok {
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
	if _, ok := a.authenticateNode(w, r, true); !ok {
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

func (a *API) enrollRelay(w http.ResponseWriter, r *http.Request) {
	bootstrap, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
	if !ok || !ValidToken(bootstrap) || !ApprovedID(r.PathValue("id")) {
		gameError(w, http.StatusUnauthorized, "ENROLLMENT_AUTH_REQUIRED")
		return
	}
	defer r.Body.Close()
	var payload struct {
		WorkloadDigest string `json:"workloadDigest"`
	}
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, 512))
	decoder.DisallowUnknownFields()
	if decoder.Decode(&payload) != nil || decoder.Decode(new(any)) != io.EOF {
		gameError(w, http.StatusBadRequest, "INVALID_ENROLLMENT")
		return
	}
	var digest [sha256.Size]byte
	raw, err := hex.DecodeString(payload.WorkloadDigest)
	if err != nil || len(raw) != len(digest) {
		gameError(w, http.StatusBadRequest, "INVALID_ENROLLMENT")
		return
	}
	copy(digest[:], raw)
	var zero [sha256.Size]byte
	if digest == zero || a.leases != nil && (digest == a.leases.expected || digest == a.leases.commerceDigest) {
		gameError(w, http.StatusBadRequest, "INVALID_ENROLLMENT")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	enrolled, err := a.inventory.EnrollRelay(ctx, r.PathValue("id"), sha256.Sum256([]byte(bootstrap)), digest)
	if err != nil {
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
		return
	}
	if !enrolled {
		gameError(w, http.StatusUnauthorized, "ENROLLMENT_AUTH_REQUIRED")
		return
	}
	w.WriteHeader(http.StatusNoContent)
}
