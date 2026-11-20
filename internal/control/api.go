package control

import (
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"net/http"
	"strings"
	"time"

	"flagg.app/routing/internal/httpserver"
)

type Presence interface {
	Ping(context.Context) error
	Record(context.Context, string) error
	Fresh(context.Context) (map[string]bool, error)
}

type publicNode struct {
	ID             string `json:"id"`
	Region         string `json:"region"`
	Label          string `json:"label"`
	ProbeURL       string `json:"probeUrl"`
	AgentReporting bool   `json:"agentReporting"`
}

type API struct {
	nodes []Node
	store Presence
}

func New(nodes []Node, store Presence) *API {
	return &API{nodes: nodes, store: store}
}

func (a *API) Public() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", httpserver.Health)
	mux.HandleFunc("GET /readyz", a.ready)
	mux.HandleFunc("GET /v1/regions", a.regions)
	return mux
}

func (a *API) Management() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("POST /internal/v1/nodes/{id}/heartbeat", a.heartbeat)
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
	nodes := make([]publicNode, 0, len(a.nodes))
	for _, node := range a.nodes {
		nodes = append(nodes, publicNode{
			ID: node.ID, Region: node.Region, Label: node.Label,
			ProbeURL: node.ProbeURL, AgentReporting: fresh[node.ID],
		})
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{"nodes": nodes})
}

func (a *API) heartbeat(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	header, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
	if !ok || !ValidToken(header) {
		w.WriteHeader(http.StatusUnauthorized)
		return
	}
	for _, node := range a.nodes {
		if node.ID != id {
			continue
		}
		expected, actual := sha256.Sum256([]byte(node.token)), sha256.Sum256([]byte(header))
		if subtle.ConstantTimeCompare(expected[:], actual[:]) != 1 {
			break
		}

		ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
		defer cancel()
		if err := a.store.Record(ctx, id); err != nil {
			w.WriteHeader(http.StatusServiceUnavailable)
			return
		}
		w.WriteHeader(http.StatusNoContent)
		return
	}
	w.WriteHeader(http.StatusUnauthorized)
}
