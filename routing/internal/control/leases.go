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

	"flagg.app/routing/internal/dataplane"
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
	expected       [sha256.Size]byte
	commerceDigest [sha256.Size]byte
	signer         *leases.Authority
	access         *leases.AccessClient
	store          leaseStore
}

func (a *API) ConfigureLeases(ctx context.Context, token, key, policies, commerceOrigin, commerceToken string, dev bool, store leaseStore) error {
	if !ValidToken(token) || key == "" || policies == "" {
		return errors.New("lease broker token, signing key, and relay policy directory are required together")
	}
	nodes, err := a.relayNodes(ctx)
	if err != nil {
		return err
	}
	brokerDigest := sha256.Sum256([]byte(token))
	for _, node := range nodes {
		if node.HasCredential(brokerDigest) {
			return errors.New("lease broker must use a dedicated credential")
		}
	}
	signer, err := leases.LoadAuthority(key, policies)
	if err != nil {
		return err
	}
	var access *leases.AccessClient
	var commerceDigest [sha256.Size]byte
	if !dev || commerceOrigin != "" || commerceToken != "" {
		if !ValidToken(commerceToken) || commerceToken == token {
			return errors.New("Django routing access must use a dedicated credential")
		}
		commerceDigest = sha256.Sum256([]byte(commerceToken))
		for _, node := range nodes {
			if node.HasCredential(commerceDigest) {
				return errors.New("Django routing access must use a dedicated credential")
			}
		}
		access, err = leases.NewAccessClient(commerceOrigin, commerceToken)
		if err != nil {
			return err
		}
	}
	a.leases = &leaseEndpoint{expected: brokerDigest, commerceDigest: commerceDigest, signer: signer, access: access, store: store}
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

	a.applyLease(w, r, request)
}

func (a *API) applyLease(w http.ResponseWriter, r *http.Request, request leases.Request) {
	var binding leases.Binding
	var sharedDestinations bool
	var notBefore, profileExpiry time.Time
	if request.Action != "stop" {
		catalog, ok := a.requestCatalog(w, r)
		if !ok {
			return
		}
		game, exists := catalog.Game(request.GameID)
		if !exists {
			gameError(w, http.StatusNotFound, "UNKNOWN_GAME")
			return
		}
		candidates, reason, ok := a.routes(w, r, catalog, game, routeRequest{
			Platform: request.Platform, GameRegion: request.GameRegion, canary: request.Canary, renewal: request.Action == "renew",
		})
		if !ok {
			return
		}
		approved, found := leaseApproval(catalog, request, candidates)
		if !found {
			if len(candidates) != 0 {
				reason = "RELAY_UNAVAILABLE"
			}
			if request.DecisionToken != "" {
				leaseError(w, leases.ErrReplan)
			} else {
				gameError(w, http.StatusConflict, reason)
			}
			return
		}
		lookupCtx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
		node, found, err := a.relayNode(lookupCtx, approved.RelayID)
		cancel()
		if err != nil {
			leaseError(w, err)
			return
		}
		if !found || !node.AllowsGrant(request.Action == "renew", time.Now()) {
			leaseError(w, admissionError(request, leases.ErrRelayUnavailable))
			return
		}
		binding, err = a.leases.signer.Bind(request, approved)
		if err != nil {
			gameError(w, http.StatusForbidden, "PEER_OR_POLICY_UNAVAILABLE")
			return
		}
		binding.RegistryManaged = a.inventory != nil
		binding.Generation = node.Generation
		if node.TunnelEndpoint != "" {
			endpoint, parseErr := netip.ParseAddrPort(node.TunnelEndpoint)
			if parseErr != nil {
				leaseError(w, admissionError(request, leases.ErrProfile))
				return
			}
			binding.ClientTunnel = leases.TunnelMaterial{
				Endpoint: endpoint, RelayKey: node.TunnelPublicKey, TrafficScope: approved.TrafficScope,
			}
		}
		binding.ApprovalEdition = catalog.ApprovalEdition()
		notBefore, profileExpiry = approved.NotBefore, approved.ExpiresAt
		sharedDestinations = approved.SharedDestinations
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
	if request.Action == "start" && sharedDestinations && !binding.Pool.IsValid() {
		leaseError(w, leases.ErrDestinationFeed)
		return
	}
	if request.Action == "start" && binding.Pool.IsValid() {
		if err := a.feed.pin(ctx, &binding, sharedDestinations, time.Now().UTC()); err != nil {
			leaseError(w, err)
			return
		}
	}
	if request.DecisionToken != "" && binding.PinnedDestinations == "" {
		targets := a.leases.signer.Destinations(binding.Node, binding.Profile, binding.PolicySHA256)
		if len(targets) == 0 || len(targets) > 32 || !binding.ClientTunnel.Endpoint.IsValid() || !binding.Pool.IsValid() {
			leaseError(w, leases.ErrReplan)
			return
		}
		pinned, err := json.Marshal(targets)
		if err != nil {
			leaseError(w, err)
			return
		}
		binding.PinnedDestinations = string(pinned)
		binding.PinnedUntil = profileExpiry
	}
	result, err := a.leases.store.IssueLease(ctx, request, binding, notBefore, profileExpiry)
	if err != nil {
		leaseError(w, admissionError(request, err))
		return
	}
	a.writeLease(w, request, result)
}

func admissionError(request leases.Request, err error) error {
	if request.DecisionToken != "" && (errors.Is(err, leases.ErrRelayUnavailable) ||
		errors.Is(err, leases.ErrRelayFull) || errors.Is(err, leases.ErrProfile) ||
		errors.Is(err, leases.ErrDestinationFeed)) {
		return leases.ErrReplan
	}
	return err
}

func (a *API) writeLease(w http.ResponseWriter, request leases.Request, result leases.Result) {
	token, err := a.leases.signer.Sign(result.Command)
	if err != nil {
		log.Printf("signing a committed routing command failed: %v", err)
		gameError(w, http.StatusServiceUnavailable, "SIGNING_UNAVAILABLE")
		return
	}
	payload := map[string]any{
		"state":     map[string]string{"start": "prepared", "renew": "renewal_prepared", "stop": "stop_prepared"}[request.Action],
		"sessionId": result.Command.SessionID, "relayId": result.Command.Node, "profileId": result.Command.Profile,
		"action": result.Command.Action, "sequence": result.Command.Sequence,
		"validUntil": result.Command.Expires, "signedCommand": token,
		"freeRemaining": result.FreeRemaining, "billingBasis": result.BillingBasis,
	}
	material := result.ClientTunnel
	if request.Action != "stop" && material.Endpoint.IsValid() {
		destinations := result.Command.Destinations
		if len(destinations) == 0 {
			destinations = a.leases.signer.Destinations(result.Command.Node, result.Command.Profile, result.Command.PolicySHA256)
		}
		tunnel := map[string]any{
			"address":  netip.PrefixFrom(result.Command.Address, 32).String(),
			"endpoint": material.Endpoint.String(), "relayPublicKey": material.RelayKey,
			"destinations": destinations,
		}
		if material.TrafficScope != "" {
			tunnel["trafficScope"] = material.TrafficScope
		}
		payload["tunnel"] = tunnel
		if grant, err := a.leases.signer.SignClientGrant(request, result.Command, material.Endpoint,
			material.RelayKey, material.TrafficScope, destinations); err != nil {
			log.Print("could not sign client tunnel parameters")
		} else {
			payload["clientGrant"] = grant
		}
	}
	httpserver.JSON(w, http.StatusOK, payload)
}

func leaseApproval(catalog *games.Catalog, request leases.Request, candidates []games.Candidate) (games.Approval, bool) {
	for _, candidate := range candidates {
		if candidate.RelayID != request.RelayID {
			continue
		}
		for _, approval := range catalog.Approvals(time.Now(), request.GameID, request.Platform, request.GameRegion, request.Canary) {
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
	case errors.Is(err, leases.ErrReplan):
		gameError(w, http.StatusConflict, "REPLAN_REQUIRED")
	case errors.Is(err, leases.ErrConflict):
		gameError(w, http.StatusConflict, "SESSION_CONFLICT")
	case errors.Is(err, leases.ErrExpired):
		gameError(w, http.StatusConflict, "SESSION_EXPIRED")
	case errors.Is(err, leases.ErrNotDue):
		gameError(w, http.StatusConflict, "RENEWAL_NOT_DUE")
	case errors.Is(err, leases.ErrProfile):
		gameError(w, http.StatusConflict, "PROFILE_UNAVAILABLE")
	case errors.Is(err, leases.ErrRelayUnavailable):
		gameError(w, http.StatusConflict, "RELAY_UNAVAILABLE")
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
	if _, ok := a.authenticateNode(w, r, false); !ok {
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
	err := a.leases.store.RecordLeaseReceipt(ctx, r.PathValue("id"), receipt)
	if errors.Is(err, leases.ErrConflict) && a.comparison != nil && receipt.Action == "grant" {
		err = a.comparison.store.ComparisonReceipt(ctx, r.PathValue("id"), receipt)
	}
	if err != nil {
		leaseError(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (a *API) leaseCommands(w http.ResponseWriter, r *http.Request) {
	active, authorized := a.authenticateNode(w, r, false)
	if !authorized {
		return
	}
	nodeID := r.PathValue("id")
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if active.TunnelEndpoint != "" {
		digest := r.Header.Get("X-Flagg-Relay-Policy")
		if !games.ValidPolicySHA256(digest) {
			digest = ""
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
		if digest != active.GamePolicySHA256 {
			gameError(w, http.StatusConflict, "POLICY_MISMATCH")
			return
		}
	}
	commands, err := a.leases.store.PendingLeaseCommands(ctx, nodeID)
	if err != nil {
		leaseError(w, err)
		return
	}
	var probes []leases.QueuedCommand
	if a.comparison != nil && len(commands) < 16 && active.AllowsGrant(false, time.Now()) {
		probes, err = a.comparison.store.PendingComparisonCommands(ctx, nodeID, 16-len(commands))
		if err != nil {
			leaseError(w, err)
			return
		}
	}
	var ready bool
	if len(commands)+len(probes) != 0 {
		fresh, presenceErr := a.store.Fresh(ctx)
		forwarding, forwardingErr := a.store.FreshForwarding(ctx)
		ready = presenceErr == nil && forwardingErr == nil && active.AllowsGrant(true, time.Now()) && active.ForwardingReady(fresh, forwarding)
	}
	var catalog *games.Catalog
	if ready {
		if a.approvals == nil {
			catalog = a.catalog
		} else {
			catalog, err = a.approvals(ctx)
			if err != nil {
				// Approval outages block grants. Revocations remain deliverable.
				ready = false
			}
		}
	}
	deliveries := make([]leases.Delivery, 0, len(commands)+len(probes))
	for i, command := range append(commands, probes...) {
		if command.Command.Action == "grant" && (!ready ||
			!approvedDelivery(catalog, active, command, i >= len(commands))) {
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

func approvedDelivery(catalog *games.Catalog, node Node, item leases.QueuedCommand, probe bool) bool {
	binding := item.Binding
	if binding.PolicySHA256 != node.GamePolicySHA256 ||
		(binding.Generation != 0 && binding.Generation != node.Generation) ||
		(probe && (catalog.ApprovalEdition() != binding.ApprovalEdition || !node.AllowsGrant(false, time.Now()))) {
		return false
	}
	for _, approval := range catalog.Approvals(time.Now(), binding.GameID, binding.Platform, binding.GameRegion, binding.Canary) {
		if approval.RelayID != node.ID || approval.PolicySHA256 != binding.PolicySHA256 || item.Command.Expires.After(approval.ExpiresAt) {
			continue
		}
		if !probe && approval.ProfileID == binding.Profile {
			return true
		}
		if probe && approval.ComparisonProfile == binding.Profile && len(item.Command.Destinations) == 1 &&
			item.Command.Destinations[0] == (dataplane.Target{
				Address: approval.ComparisonTarget.Addr(), Protocol: "udp", Port: approval.ComparisonTarget.Port(),
			}) {
			return true
		}
	}
	return false
}
