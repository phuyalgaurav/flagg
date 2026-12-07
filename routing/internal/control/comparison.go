package control

import (
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/netip"
	"slices"
	"strconv"
	"strings"
	"time"

	"flagg.app/routing/internal/comparison"
	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
	"flagg.app/routing/internal/leases"
)

type comparisonStore interface {
	SaveComparison(context.Context, string, [sha256.Size]byte, comparison.Plan) (comparison.Plan, error)
	ReadComparison(context.Context, leases.Device, string) (comparison.Attempt, error)
	SaveComparisonFollowup(context.Context, comparison.Followup) (comparison.Plan, error)
	ResolveComparison(context.Context, comparison.Plan, comparison.Resolution, *leases.RouteDecision, [sha256.Size]byte) error
	ResolveDecision(context.Context, leases.Device, string, string) (leases.RouteDecision, error)
	CachedDecisionLease(context.Context, leases.Request) (leases.Result, bool, error)
	RenewalRequest(context.Context, leases.Device, string, string) (leases.Request, error)
	ComparisonReceipt(context.Context, string, leases.Receipt) error
	PendingComparisonCommands(context.Context, string, int) ([]leases.QueuedCommand, error)
}

type comparisonAPI struct {
	key   comparison.Key
	store comparisonStore
}

func (a *API) ConfigureComparison(rawKey string, store comparisonStore) error {
	if a.inventory == nil || a.leases == nil {
		return errors.New("paired comparison requires the live relay registry and lease authority")
	}
	key, err := comparison.ParseKey(rawKey)
	if err != nil {
		return err
	}
	a.comparison = &comparisonAPI{key: key, store: store}
	return nil
}

type newComparison struct {
	leases.Device
	RequestID      string `json:"requestId"`
	GameID         string `json:"gameId"`
	GameRegion     string `json:"gameRegion"`
	RelayLocation  string `json:"relayLocationId"`
	Capability     string `json:"capability"`
	AllowAlternate bool   `json:"allowAlternateLocation"`
}

func readV2Body(w http.ResponseWriter, r *http.Request, limit int64, body any) bool {
	defer r.Body.Close()
	w.Header().Set("Cache-Control", "no-store")
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, limit))
	decoder.DisallowUnknownFields()
	if decoder.Decode(body) != nil || decoder.Decode(new(any)) != io.EOF {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
		return false
	}
	return true
}

func (a *API) newRouteAttempt(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}
	var req newComparison
	if !readV2Body(w, r, 2048, &req) {
		return
	}
	if !req.Device.Valid() || !leases.ValidRequestID(req.RequestID) || !games.ValidRegion(req.GameRegion) ||
		(req.RelayLocation != "" && !ApprovedID(req.RelayLocation)) ||
		(req.Capability != "" && req.Capability != comparison.Policy) {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
		return
	}
	if req.RelayLocation == "" {
		req.RelayLocation = "auto"
	}
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	game, found := catalog.Game(req.GameID)
	if !found || !game.Supports(req.Platform) {
		gameError(w, http.StatusUnprocessableEntity, "PLATFORM_UNSUPPORTED")
		return
	}
	plan := comparison.Plan{
		Device: req.Device, GameID: req.GameID, GameRegion: req.GameRegion, Location: req.RelayLocation,
		ApprovalEdition: catalog.ApprovalEdition(), DirectReason: "INSUFFICIENT_EVIDENCE", AllowAlternate: req.AllowAlternate,
	}
	now := time.Now()
	approvals := catalog.PublicApprovals(now, req.GameID, req.Platform, req.GameRegion)
	if len(approvals) == 0 {
		plan.DirectReason = "GAME_REGION_UNAVAILABLE"
	} else if req.Capability == comparison.Policy {
		candidates, ok := a.comparisonCandidates(w, r, catalog, game, plan)
		if !ok {
			return
		}
		if len(candidates) == 0 {
			plan.DirectReason = "RELAY_LOCATION_UNAVAILABLE"
		}
		ctx, cancel := context.WithTimeout(r.Context(), 3*time.Second)
		err := a.shortlistComparison(ctx, &plan, candidates, approvals, req.RequestID, nil, false)
		if err == nil && len(plan.Paths) == 0 && plan.AllowAlternate && plan.Location != "auto" {
			err = a.shortlistComparison(ctx, &plan, candidates, approvals, req.RequestID, nil, true)
		}
		cancel()
		if err != nil {
			leaseError(w, err)
			return
		}
	}

	encoded, _ := json.Marshal(req)
	ctx, cancel := context.WithTimeout(r.Context(), 4*time.Second)
	defer cancel()
	saved, err := a.comparison.store.SaveComparison(ctx, req.RequestID, sha256.Sum256(encoded), plan)
	if err != nil {
		switch {
		case errors.Is(err, leases.ErrComparisonBusy):
			httpserver.JSON(w, http.StatusOK, comparison.Outcome{Mode: "direct", Reason: "ATTEMPT_BUSY"})
		case errors.Is(err, leases.ErrProfile), errors.Is(err, leases.ErrRelayFull), errors.Is(err, leases.ErrRelayUnavailable):
			leaseError(w, leases.ErrReplan)
		default:
			leaseError(w, err)
		}
		return
	}
	a.writeComparisonPlan(w, saved)
}

func (a *API) writeComparisonPlan(w http.ResponseWriter, saved comparison.Plan) {
	reply := map[string]any{
		"attemptId": saved.AttemptID, "validUntil": saved.ValidUntil,
		"policyRevision": comparison.Policy, "comparableTarget": saved.Comparable,
	}
	if len(saved.Paths) == 0 {
		reply["mode"], reply["reason"] = "direct", saved.DirectReason
	} else {
		probes := make([]map[string]any, 0, len(saved.Paths))
		for _, path := range saved.Paths {
			probe := a.comparison.probe(saved, path)
			raw, err := json.Marshal(probe)
			if err != nil {
				gameError(w, http.StatusServiceUnavailable, "SIGNING_UNAVAILABLE")
				return
			}
			probes = append(probes, map[string]any{"probeId": path.ID, "authorization": a.leases.signer.SignProbe(raw), "direct": path.RelayID == ""})
		}
		reply["mode"], reply["round"], reply["probes"] = "measure", saved.Round, probes
	}
	httpserver.JSON(w, http.StatusOK, reply)
}

func (a *API) comparisonCandidates(w http.ResponseWriter, r *http.Request, catalog *games.Catalog, game games.Game,
	plan comparison.Plan) ([]games.Candidate, bool) {
	preference := plan.Location
	if plan.AllowAlternate {
		preference = "auto"
	}
	candidates, _, ok := a.routes(w, r, catalog, game, routeRequest{
		Platform: plan.Platform, GameRegion: plan.GameRegion, RelayPreference: preference,
	})
	return candidates, ok
}

func (a *API) shortlistComparison(ctx context.Context, plan *comparison.Plan, candidates []games.Candidate,
	approvals []games.Approval, requestID string, excluded []comparison.Path, allowAlternate bool) error {
	// All viable instances are considered. Headroom and stable IDs make the
	// bounded shortlist deterministic without requiring client-side inventory.
	candidates = slices.Clone(candidates)
	slices.SortFunc(candidates, func(left, right games.Candidate) int {
		if left.Headroom != right.Headroom {
			return right.Headroom - left.Headroom
		}
		return strings.Compare(left.RelayID, right.RelayID)
	})
	egress := make(map[netip.Addr]bool)
	for _, path := range excluded {
		egress[path.Egress] = true
	}
	for _, candidate := range candidates {
		if plan.Location != "auto" && candidate.RelayRegion != plan.Location && !allowAlternate {
			continue
		}
		if slices.ContainsFunc(excluded, func(path comparison.Path) bool { return path.RelayID == candidate.RelayID }) {
			continue
		}
		for _, approval := range approvals {
			if approval.RelayID != candidate.RelayID || approval.ProfileID != candidate.ProfileID ||
				!dataplane.ValidPublicIPv4(approval.ComparisonTarget.Addr()) ||
				time.Until(approval.ExpiresAt) <= comparison.AttemptTTL+dataplane.DeadlineGuard ||
				(plan.Target.IsValid() && (plan.Target != approval.ComparisonTarget || plan.Comparable != approval.ComparableTarget)) {
				continue
			}
			node, found, err := a.relayNode(ctx, approval.RelayID)
			if err != nil {
				return err
			}
			endpoint, parseErr := netip.ParseAddrPort(node.TunnelEndpoint)
			if !found || parseErr != nil || !dataplane.ValidPublicIPv4(node.ProbeEgress) || egress[node.ProbeEgress] {
				continue
			}
			request := plan.Device.Request("start", requestID)
			request.GameID, request.GameRegion, request.RelayID = plan.GameID, plan.GameRegion, node.ID
			binding, err := a.leases.signer.BindComparison(request, approval)
			if err != nil {
				continue
			}
			binding.RegistryManaged, binding.Generation = true, node.Generation
			binding.ClientTunnel = leases.TunnelMaterial{Endpoint: endpoint, RelayKey: node.TunnelPublicKey}
			egress[node.ProbeEgress] = true
			plan.Target, plan.Comparable = approval.ComparisonTarget, approval.ComparableTarget
			plan.Paths = append(plan.Paths, comparison.Path{
				RelayID: node.ID, Generation: node.Generation, Egress: node.ProbeEgress, Binding: binding,
			})
			break
		}
		if len(plan.Paths) == comparison.MaxRelays {
			break
		}
	}
	if len(plan.Paths) != 0 {
		plan.Paths = append(plan.Paths, comparison.Path{})
	}
	return nil
}

func (c *comparisonAPI) ticket(plan comparison.Plan, path comparison.Path, sample int) comparison.Packet {
	challenge := []byte(plan.AttemptID + ":" + path.ID + ":" + strconv.Itoa(sample))
	earliest := plan.ReadyAt.Add(time.Duration(sample)*comparison.Interval - comparison.ClockSlack)
	return comparison.Ticket(c.key, plan.Target, path.Egress, earliest, plan.ValidUntil, challenge)
}

func (c *comparisonAPI) probe(plan comparison.Plan, path comparison.Path) comparison.Probe {
	probe := comparison.Probe{
		Round: plan.Round, Purpose: comparison.Policy, AttemptID: plan.AttemptID, ProbeID: path.ID, PeerKey: plan.PeerKey,
		Target: plan.Target, ValidUntil: plan.ValidUntil, ReadyAt: plan.ReadyAt, Transport: path.Binding.ClientTunnel,
		Tickets: make([]string, 0, comparison.Count),
	}
	if path.Tunnel.Address.IsValid() {
		probe.Address = netip.PrefixFrom(path.Tunnel.Address, 32)
		for i := range comparison.WarmupCount {
			challenge := []byte(plan.AttemptID + ":" + path.ID + ":warmup:" + strconv.Itoa(i))
			earliest := plan.ReadyAt.Add(comparison.WarmupOffset(i) - comparison.ClockSlack)
			warmup := comparison.Ticket(c.key, plan.Target, path.Egress, earliest, plan.ReadyAt, challenge)
			probe.Warmups = append(probe.Warmups, base64.RawURLEncoding.EncodeToString(warmup[:]))
		}
	}
	for i := range comparison.Count {
		ticket := c.ticket(plan, path, i)
		probe.Tickets = append(probe.Tickets, base64.RawURLEncoding.EncodeToString(ticket[:]))
	}
	return probe
}

func (c *comparisonAPI) verifySamples(plan comparison.Plan, submitted comparison.Measurements, now time.Time) (games.Measurement, bool) {
	measurement := games.Measurement{
		ComparableTarget: plan.Comparable, MeasuredAt: now, WindowMS: int(comparison.Window.Milliseconds()),
		DeadlineMS: uint16(comparison.Deadline.Milliseconds()), PayloadBytes: comparison.WireBytes,
		Relays: make(map[string]games.Samples),
	}
	if submitted.Round != plan.Round || len(plan.Paths) < 2 || len(submitted.Paths) != len(plan.Paths) || now.Before(plan.ReadyAt.Add(comparison.Window-comparison.Interval)) {
		return measurement, false
	}
	seen := make(map[string]bool)
	for _, evidence := range submitted.Paths {
		i := slices.IndexFunc(plan.Paths, func(path comparison.Path) bool { return path.ID == evidence.PathID })
		if i < 0 || seen[evidence.PathID] || len(evidence.Samples) != comparison.Count {
			return measurement, false
		}
		seen[evidence.PathID] = true
		path := plan.Paths[i]
		samples := games.Samples{RTTMS: make([]uint16, comparison.Count)}
		for j, sample := range evidence.Samples {
			if sample.RTTMS == 0 && sample.Receipt == "" {
				continue
			}
			raw, err := base64.RawURLEncoding.Strict().DecodeString(sample.Receipt)
			if err != nil || len(raw) != comparison.WireBytes || sample.RTTMS == 0 ||
				sample.RTTMS > measurement.DeadlineMS ||
				!comparison.Receipt(c.key, plan.Target, c.ticket(plan, path, j), comparison.Packet(raw)) {
				return measurement, false
			}
			samples.RTTMS[j] = sample.RTTMS
		}
		if path.RelayID == "" {
			measurement.Direct = samples
		} else {
			measurement.Relays[path.RelayID] = samples
		}
	}
	return measurement, true
}

func (a *API) routeMeasurements(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}
	var req struct {
		leases.Device
		comparison.Measurements
	}
	if !readV2Body(w, r, 12*1024, &req) {
		return
	}
	attempt := r.PathValue("attempt")
	if !req.Device.Valid() || !leases.ValidRequestID(attempt) || req.Round < 1 || req.Round > comparison.MaxRounds {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 4*time.Second)
	defer cancel()
	state, err := a.comparison.store.ReadComparison(ctx, req.Device, attempt)
	if err != nil {
		leaseError(w, err)
		return
	}
	encoded, _ := json.Marshal(req.Measurements)
	proof := sha256.Sum256(encoded)
	plan := state.Initial
	if req.Round == 1 && state.Followup != nil {
		if state.Followup.FirstProof != proof {
			leaseError(w, leases.ErrReplan)
			return
		}
		a.writeComparisonPlan(w, state.Followup.Plan)
		return
	}
	if req.Round == 2 {
		if state.Followup == nil {
			leaseError(w, leases.ErrReplan)
			return
		}
		plan = state.Followup.Plan
		proof = sha256.Sum256(append(state.Followup.FirstProof[:], proof[:]...))
	}
	if state.Resolution != nil {
		if state.Resolution.Proof != proof {
			leaseError(w, leases.ErrReplan)
			return
		}
		a.comparison.writeResolution(w, attempt, *state.Resolution)
		return
	}
	now := time.Now().UTC()
	var measurement games.Measurement
	if req.UsePrior {
		if req.Round != 2 || len(req.Paths) != 0 || now.Add(comparison.Window+100*time.Millisecond).Before(plan.ValidUntil) {
			gameError(w, http.StatusBadRequest, "INVALID_ROUTE_MEASUREMENTS")
			return
		}
	} else {
		var valid bool
		measurement, valid = a.comparison.verifySamples(plan, req.Measurements, now)
		if !valid {
			gameError(w, http.StatusBadRequest, "INVALID_ROUTE_MEASUREMENTS")
			return
		}
	}
	catalog, ok := a.requestCatalog(w, r)
	if !ok {
		return
	}
	if catalog.ApprovalEdition() != plan.ApprovalEdition {
		leaseError(w, leases.ErrReplan)
		return
	}
	game, _ := catalog.Game(plan.GameID)
	candidates, ok := a.comparisonCandidates(w, r, catalog, game, plan)
	if !ok {
		return
	}
	var preferred []games.Candidate
	for _, candidate := range candidates {
		if candidate.RelayRegion == plan.Location {
			preferred = append(preferred, candidate)
		}
	}
	measurements, rounds := []games.Measurement{measurement}, []comparison.Plan{plan}
	if req.Round == 2 {
		measurements, rounds = []games.Measurement{state.Followup.First}, []comparison.Plan{state.Initial}
		if !req.UsePrior {
			measurements = append(measurements, measurement)
			rounds = append(rounds, plan)
		}
	}
	chosen, err := games.Select(now, preferred, measurements...)
	if err == nil && chosen.Candidate == nil {
		chosen, err = games.Select(now, candidates, measurements...)
	}
	if err != nil {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_MEASUREMENTS")
		return
	}
	incomplete := false
	if req.Round == 1 {
		next := plan
		next.Paths = nil
		approvals := catalog.PublicApprovals(now, plan.GameID, plan.Platform, plan.GameRegion)
		err = a.shortlistComparison(ctx, &next, candidates, approvals, attempt, plan.Paths, false)
		if err == nil && len(next.Paths) == 0 && chosen.Candidate == nil && plan.AllowAlternate && plan.Location != "auto" {
			err = a.shortlistComparison(ctx, &next, candidates, approvals, attempt, plan.Paths, true)
		}
		if err != nil {
			leaseError(w, err)
			return
		}
		if len(next.Paths) == 0 && chosen.Candidate == nil && comparisonIncomplete(measurements) {
			err = a.shortlistComparison(ctx, &next, candidates, approvals, attempt, nil, false)
			if err != nil {
				leaseError(w, err)
				return
			}
		}
		if len(next.Paths) > 0 {
			saved, err := a.comparison.store.SaveComparisonFollowup(ctx, comparison.Followup{
				Plan: next, First: measurement, FirstProof: proof,
			})
			switch {
			case err == nil:
				a.writeComparisonPlan(w, saved)
				return
			case errors.Is(err, comparison.ErrFollowupWindow), errors.Is(err, leases.ErrRelayUnavailable),
				errors.Is(err, leases.ErrRelayFull):
				incomplete = true
			default:
				leaseError(w, err)
				return
			}
		}
	}
	expected := candidates
	if chosen.Candidate != nil && chosen.Candidate.RelayRegion == plan.Location {
		expected = preferred
	}
	for _, candidate := range expected {
		if !slices.ContainsFunc(measurements, func(round games.Measurement) bool {
			_, examined := round.Relays[candidate.RelayID]
			return examined
		}) {
			incomplete = true
			break
		}
	}
	outcome := comparison.Outcome{
		Mode: chosen.Mode, Reason: chosen.Reason, Incomplete: incomplete || req.UsePrior || comparisonIncomplete(measurements),
	}
	var digest [sha256.Size]byte
	var decision *leases.RouteDecision
	decisionUntil := plan.ReadyAt.Add(comparison.Window - comparison.Interval + comparison.DecisionTTL)
	if chosen.Candidate != nil {
		candidate := chosen.Candidate
		selectedRound := rounds[chosen.MeasurementIndex]
		i := slices.IndexFunc(selectedRound.Paths, func(path comparison.Path) bool { return path.RelayID == candidate.RelayID })
		path := selectedRound.Paths[i]
		token := a.comparison.decisionToken(plan.AttemptID, proof)
		digest, _ = leases.DecisionDigest(token)
		for _, approval := range catalog.PublicApprovals(now, plan.GameID, plan.Platform, plan.GameRegion) {
			if approval.RelayID == candidate.RelayID && approval.ProfileID == candidate.ProfileID &&
				!approval.ExpiresAt.After(decisionUntil) {
				decisionUntil = approval.ExpiresAt
				break
			}
		}
		decision = &leases.RouteDecision{
			Device: plan.Device, AttemptID: plan.AttemptID, GameID: plan.GameID, GameRegion: plan.GameRegion,
			RelayID: path.RelayID, RelayLocation: plan.Location, RelayGeneration: path.Generation,
			PolicySHA256: candidate.PolicySHA256, Profile: candidate.ProfileID, ApprovalEdition: plan.ApprovalEdition,
			EvidenceSHA256: hex.EncodeToString(proof[:]), PolicyRevision: comparison.Policy,
			ValidUntil: decisionUntil,
		}
		outcome.RelayLocation, outcome.RelayLabel, outcome.SelectedProbe = candidate.RelayRegion, candidate.RelayLabel, path.ID
	}
	resolution := comparison.Resolution{Outcome: outcome, Proof: proof, ValidUntil: decisionUntil}
	if err := a.comparison.store.ResolveComparison(ctx, plan, resolution, decision, digest); err != nil {
		leaseError(w, err)
		return
	}
	a.comparison.writeResolution(w, attempt, resolution)
}

func comparisonIncomplete(rounds []games.Measurement) bool {
	complete := make(map[string]bool)
	var direct bool
	enough := func(samples games.Samples) bool {
		count := 0
		for _, sample := range samples.RTTMS {
			if sample != 0 {
				count++
			}
		}
		return count >= comparison.MinReplies
	}
	for _, round := range rounds {
		direct = direct || enough(round.Direct)
		for id, samples := range round.Relays {
			complete[id] = complete[id] || (enough(round.Direct) && enough(samples))
		}
	}
	for _, ok := range complete {
		if !ok {
			return true
		}
	}
	return !direct
}

func (c *comparisonAPI) decisionToken(attempt string, proof [sha256.Size]byte) string {
	mac := hmac.New(sha256.New, c.key[:])
	mac.Write([]byte("Flagg route decision v2:" + attempt))
	mac.Write(proof[:])
	return base64.RawURLEncoding.EncodeToString(mac.Sum(nil))
}

func (c *comparisonAPI) writeResolution(w http.ResponseWriter, attempt string, resolution comparison.Resolution) {
	var token string
	if resolution.Mode == "relay" {
		token = c.decisionToken(attempt, resolution.Proof)
	}
	httpserver.JSON(w, http.StatusOK, struct {
		comparison.Outcome
		DecisionToken string    `json:"decisionToken,omitempty"`
		ValidUntil    time.Time `json:"validUntil"`
	}{resolution.Outcome, token, resolution.ValidUntil})
}

func (a *API) sessionV2(w http.ResponseWriter, r *http.Request) {
	if !a.authenticateBroker(r) {
		gameError(w, http.StatusUnauthorized, "BROKER_AUTH_REQUIRED")
		return
	}
	var body struct {
		leases.Device
		RequestID     string `json:"requestId"`
		SessionID     string `json:"sessionId,omitempty"`
		DecisionToken string `json:"decisionToken,omitempty"`
	}
	if !readV2Body(w, r, 2048, &body) {
		return
	}
	if !body.Device.Valid() || !leases.ValidRequestID(body.RequestID) {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
		return
	}
	action := r.PathValue("action")
	ctx, cancel := context.WithTimeout(r.Context(), 3*time.Second)
	defer cancel()
	var request leases.Request
	switch action {
	case "start":
		if body.SessionID != "" || body.DecisionToken == "" {
			gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
			return
		}
		decision, err := a.comparison.store.ResolveDecision(ctx, body.Device, body.RequestID, body.DecisionToken)
		if err != nil {
			leaseError(w, err)
			return
		}
		request = decision.Start(body.RequestID, body.DecisionToken)
		if result, cached, err := a.comparison.store.CachedDecisionLease(ctx, request); err != nil || cached {
			if err != nil {
				leaseError(w, err)
			} else {
				a.writeLease(w, request, result)
			}
			return
		}
	case "renew":
		if body.DecisionToken != "" {
			gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
			return
		}
		var err error
		request, err = a.comparison.store.RenewalRequest(ctx, body.Device, body.RequestID, body.SessionID)
		if err != nil {
			leaseError(w, err)
			return
		}
	case "stop":
		if body.DecisionToken != "" {
			gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
			return
		}
		request = leases.Request{Action: action, AccountID: body.AccountID, DeviceID: body.DeviceID,
			RequestID: body.RequestID, SessionID: body.SessionID}
	default:
		http.NotFound(w, r)
		return
	}
	if !request.Valid() {
		gameError(w, http.StatusBadRequest, "INVALID_ROUTE_REQUEST")
		return
	}
	a.applyLease(w, r, request)
}
