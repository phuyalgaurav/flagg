package control

import (
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/json"
	"errors"
	"io"
	"log"
	"net/http"
	"net/netip"
	"strings"
	"time"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
	"flagg.app/routing/internal/leases"
)

type leaseStore interface {
	IssueLease(context.Context, leases.Request, leases.Binding, time.Time, time.Time) (leases.Result, error)
	LeaseStatus(context.Context, leases.Identity) (leases.Status, error)
	RecordLeaseReceipt(context.Context, string, leases.Receipt) error
	PendingLeaseCommands(context.Context, string) ([]leases.QueuedCommand, error)
}

type policyPresence interface {
	RecordPolicy(context.Context, string, string) error
	PolicyReady(context.Context, string, string) (bool, error)
}

type leaseEndpoint struct {
	expected [sha256.Size]byte
	signer   *leases.Authority
	access   *leases.AccessClient
	store    leaseStore
}

func (a *API) ConfigureLeases(token, key, policies, commerceOrigin, commerceToken string, dev bool, store leaseStore) error {
	if !ValidToken(token) || key == "" || policies == "" {
		return errors.New("lease broker token, signing key, and relay policy directory are required together")
	}
	for _, node := range a.nodes {
		if token == node.token || token == node.probeToken {
			return errors.New("lease broker must use a dedicated credential")
		}
	}
	signer, err := leases.LoadAuthority(key, policies)
	if err != nil {
		return err
	}
	var access *leases.AccessClient
	if !dev || commerceOrigin != "" || commerceToken != "" {
		if !ValidToken(commerceToken) || commerceToken == token {
			return errors.New("Django routing access must use a dedicated credential")
		}
		for _, node := range a.nodes {
			if commerceToken == node.token || commerceToken == node.probeToken {
				return errors.New("Django routing access must use a dedicated credential")
			}
		}
		access, err = leases.NewAccessClient(commerceOrigin, commerceToken)
		if err != nil {
			return err
		}
	}
	a.leases = &leaseEndpoint{expected: sha256.Sum256([]byte(token)), signer: signer, access: access, store: store}
	return nil
}

func (a *API) issueLease(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}

	defer r.Body.Close()
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, 4096))
	decoder.DisallowUnknownFields()
	var request leases.Request
	if err := decoder.Decode(&request); err != nil || decoder.Decode(new(any)) != io.EOF {
		gameError(w, http.StatusBadRequest, "INVALID_LEASE_REQUEST")
		return
	}
	request.Action = r.PathValue("action")
	if !request.Valid() {
		gameError(w, http.StatusBadRequest, "INVALID_LEASE_REQUEST")
		return
	}

	var binding leases.Binding
	var trafficScope string
	var notBefore, profileExpiry time.Time
	if request.Action != "stop" {
		game, exists := a.catalog.Game(request.GameID)
		if !exists {
			gameError(w, http.StatusNotFound, "UNKNOWN_GAME")
			return
		}
		candidates, reason, ok := a.routes(w, r, game, routeRequest{
			Platform: request.Platform, GameRegion: request.GameRegion, canary: request.Canary, renewal: request.Action == "renew",
		})
		if !ok {
			return
		}
		approved, found := a.leaseApproval(request, candidates)
		if !found {
			if len(candidates) != 0 {
				reason = "RELAY_UNAVAILABLE"
			}
			gameError(w, http.StatusConflict, reason)
			return
		}
		var err error
		binding, err = a.leases.signer.Bind(request, approved)
		if err != nil {
			gameError(w, http.StatusForbidden, "PEER_OR_POLICY_UNAVAILABLE")
			return
		}
		notBefore, profileExpiry = approved.NotBefore, approved.ExpiresAt
		trafficScope = approved.TrafficScope
		if a.leases.access != nil {
			if request.PaidUntil != nil {
				gameError(w, http.StatusBadRequest, "PAID_ACCESS_IS_SERVER_MANAGED")
				return
			}
			request.AccessUntil, err = a.leases.access.PaidUntil(r.Context(), request.AccountID)
			if errors.Is(err, leases.ErrUnknownAccount) {
				gameError(w, http.StatusForbidden, "ACCOUNT_ACCESS_UNAVAILABLE")
				return
			}
			if err != nil {
				gameError(w, http.StatusServiceUnavailable, "ENTITLEMENTS_UNAVAILABLE")
				return
			}
		}
	}

	ctx, cancel := context.WithTimeout(r.Context(), 3*time.Second)
	defer cancel()
	if request.Action == "start" && binding.Pool.IsValid() {
		if err := a.feed.pin(ctx, &binding, time.Now().UTC()); err != nil {
			leaseError(w, err)
			return
		}
	}
	result, err := a.leases.store.IssueLease(ctx, request, binding, notBefore, profileExpiry)
	if err != nil {
		leaseError(w, err)
		return
	}
	token, err := a.leases.signer.Sign(result.Command)
	if err != nil {
		log.Printf("signing a committed routing command failed: %v", err)
		gameError(w, http.StatusServiceUnavailable, "SIGNING_UNAVAILABLE")
		return
	}
	payload := map[string]any{
		"state":     map[string]string{"start": "prepared", "renew": "renewal_prepared", "stop": "stop_prepared"}[request.Action],
		"sessionId": result.Command.SessionID, "relayId": result.Command.Node,
		"action": result.Command.Action, "sequence": result.Command.Sequence,
		"validUntil": result.Command.Expires, "signedCommand": token,
		"freeRemaining": result.FreeRemaining, "billingBasis": result.BillingBasis,
	}
	if request.Action != "stop" {
		for _, node := range a.nodes {
			if node.ID == result.Command.Node && node.TunnelEndpoint != "" {
				destinations := result.Command.Destinations
				if len(destinations) == 0 {
					destinations = a.leases.signer.Destinations(node.ID, result.Command.Profile, result.Command.PolicySHA256)
				}
				tunnel := map[string]any{
					"address":  netip.PrefixFrom(result.Command.Address, 32).String(),
					"endpoint": node.TunnelEndpoint, "relayPublicKey": node.TunnelPublicKey,
					"destinations": destinations,
				}
				if trafficScope != "" {
					tunnel["trafficScope"] = trafficScope
				}
				payload["tunnel"] = tunnel
				endpoint, parseErr := netip.ParseAddrPort(node.TunnelEndpoint)
				if parseErr != nil {
					gameError(w, http.StatusServiceUnavailable, "CLIENT_TUNNEL_UNAVAILABLE")
					return
				}
				clientGrant, grantErr := a.leases.signer.SignClientGrant(request, result.Command, endpoint,
					node.TunnelPublicKey, trafficScope, destinations)
				if grantErr != nil {
					log.Print("could not sign client tunnel parameters")
					gameError(w, http.StatusServiceUnavailable, "CLIENT_TUNNEL_UNAVAILABLE")
					return
				}
				payload["clientGrant"] = clientGrant
				break
			}
		}
	}
	httpserver.JSON(w, http.StatusOK, payload)
}

func (a *API) leaseApproval(request leases.Request, candidates []games.Candidate) (games.Approval, bool) {
	for _, candidate := range candidates {
		if candidate.RelayID != request.RelayID {
			continue
		}
		for _, approval := range a.catalog.Approvals(time.Now(), request.GameID, request.Platform, request.GameRegion, request.Canary) {
			if approval.RelayID == candidate.RelayID && approval.PolicySHA256 == candidate.PolicySHA256 &&
				approval.ProfileID == candidate.ProfileID {
				return approval, true
			}
		}
	}
	return games.Approval{}, false
}

func leaseError(w http.ResponseWriter, err error) {
	switch {
	case errors.Is(err, leases.ErrConflict):
		gameError(w, http.StatusConflict, "SESSION_CONFLICT")
	case errors.Is(err, leases.ErrExpired):
		gameError(w, http.StatusConflict, "SESSION_EXPIRED")
	case errors.Is(err, leases.ErrNotDue):
		gameError(w, http.StatusConflict, "RENEWAL_NOT_DUE")
	case errors.Is(err, leases.ErrProfile):
		gameError(w, http.StatusConflict, "PROFILE_UNAVAILABLE")
	case errors.Is(err, leases.ErrRelayFull):
		gameError(w, http.StatusConflict, "RELAY_FULL")
	case errors.Is(err, leases.ErrDestinationFeed):
		gameError(w, http.StatusServiceUnavailable, "DESTINATION_FEED_UNAVAILABLE")
	case errors.Is(err, leases.ErrDeviceLimit):
		gameError(w, http.StatusForbidden, "DEVICE_LIMIT")
	case errors.Is(err, leases.ErrExhausted):
		gameError(w, http.StatusForbidden, "ACCESS_EXHAUSTED")
	default:
		var source string
		if errors.Is(err, context.DeadlineExceeded) {
			source = "timeout"
		} else {
			source = "transaction failure"
		}
		log.Printf("routing lease registry unavailable: %s", source)
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
	}
}

func (a *API) authenticateBroker(r *http.Request) bool {
	header, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
	actual := sha256.Sum256([]byte(header))
	return ok && ValidToken(header) && subtle.ConstantTimeCompare(a.leases.expected[:], actual[:]) == 1
}

func (a *API) leaseStatus(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}
	id := leases.Identity{AccountID: r.URL.Query().Get("accountId"), DeviceID: r.URL.Query().Get("deviceId"),
		SessionID: r.PathValue("session")}
	if !id.Valid() {
		gameError(w, http.StatusBadRequest, "INVALID_SESSION_IDENTITY")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	status, err := a.leases.store.LeaseStatus(ctx, id)
	if err != nil {
		leaseError(w, err)
		return
	}
	httpserver.JSON(w, http.StatusOK, status)
}

func (a *API) leaseReceipt(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateNode(r, false) {
		gameError(w, http.StatusUnauthorized, "NODE_AUTH_REQUIRED")
		return
	}
	defer r.Body.Close()
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1024))
	decoder.DisallowUnknownFields()
	var receipt leases.Receipt
	if err := decoder.Decode(&receipt); err != nil || decoder.Decode(new(any)) != io.EOF || !receipt.Valid() {
		gameError(w, http.StatusBadRequest, "INVALID_LEASE_RECEIPT")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if err := a.leases.store.RecordLeaseReceipt(ctx, r.PathValue("id"), receipt); err != nil {
		leaseError(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (a *API) leaseCommands(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateNode(r, false) {
		gameError(w, http.StatusUnauthorized, "NODE_AUTH_REQUIRED")
		return
	}
	nodeID := r.PathValue("id")
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	var active Node
	for _, node := range a.nodes {
		if node.ID == nodeID {
			active = node
			break
		}
	}
	if active.TunnelEndpoint != "" {
		digest := r.Header.Get("X-Flagg-Relay-Policy")
		if digest != active.GamePolicySHA256 {
			gameError(w, http.StatusConflict, "POLICY_MISMATCH")
			return
		}
		store, ok := a.leases.store.(policyPresence)
		if !ok {
			gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
			return
		}
		if err := store.RecordPolicy(ctx, nodeID, digest); err != nil {
			leaseError(w, err)
			return
		}
	}
	commands, err := a.leases.store.PendingLeaseCommands(ctx, nodeID)
	if err != nil {
		leaseError(w, err)
		return
	}
	var ready bool
	if len(commands) != 0 {
		fresh, presenceErr := a.store.Fresh(ctx)
		forwarding, forwardingErr := a.store.FreshForwarding(ctx)
		ready = presenceErr == nil && forwardingErr == nil && active.forwardingReady(fresh, forwarding)
	}
	deliveries := make([]leases.Delivery, 0, len(commands))
	for _, command := range commands {
		if command.Command.Action == "grant" && (!ready || !a.approvedDelivery(active, command)) {
			continue
		}
		token, err := a.leases.signer.Sign(command.Command)
		if err != nil {
			gameError(w, http.StatusServiceUnavailable, "SIGNING_UNAVAILABLE")
			return
		}
		deliveries = append(deliveries, leases.Delivery{Action: command.Command.Action, Token: token})
	}
	httpserver.JSON(w, http.StatusOK, map[string]any{"commands": deliveries})
}

func (a *API) approvedDelivery(node Node, item leases.QueuedCommand) bool {
	binding := item.Binding
	if binding.PolicySHA256 != node.GamePolicySHA256 {
		return false
	}
	for _, approval := range a.catalog.Approvals(time.Now(), binding.GameID, binding.Platform, binding.GameRegion, binding.Canary) {
		if approval.RelayID == node.ID && approval.PolicySHA256 == binding.PolicySHA256 &&
			approval.ProfileID == binding.Profile && !item.Command.Expires.After(approval.ExpiresAt) {
			return true
		}
	}
	return false
}
