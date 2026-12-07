package control

import (
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"net/netip"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strings"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/relays"
)

var slug = regexp.MustCompile(`^[a-z][a-z0-9-]{0,31}$`)
var envKey = regexp.MustCompile(`^[A-Z][A-Z0-9_]*$`)
var tokenFormat = regexp.MustCompile(`^[A-Za-z0-9_-]{32,128}$`)

type Node = relays.Node

type inventoryEntry struct {
	Node
	TokenEnv      string `json:"tokenEnv"`
	ProbeTokenEnv string `json:"probeTokenEnv,omitempty"`
}

func ApprovedID(id string) bool    { return slug.MatchString(id) }
func ValidToken(token string) bool { return tokenFormat.MatchString(token) }

func ValidateURL(raw string, dev bool) (*url.URL, error) {
	value, err := url.Parse(raw)
	if err != nil || value.Hostname() == "" || value.User != nil || value.Fragment != "" ||
		value.RawQuery != "" || (value.Scheme != "https" && !(dev && value.Scheme == "http")) {
		return nil, errors.New("expected an HTTPS URL (HTTP requires FLAGG_DEV=1)")
	}
	return value, nil
}

func LoadInventory(path string, dev bool) ([]Node, error) {
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var entries []inventoryEntry
	if err := json.Unmarshal(raw, &entries); err != nil {
		return nil, err
	}
	if len(entries) == 0 {
		return nil, errors.New("inventory is empty")
	}
	seenIDs := make(map[string]bool)
	seenTokens := make(map[string]bool)
	nodes := make([]Node, 0, len(entries))
	for i, entry := range entries {
		node := entry.Node
		node.State, node.Revision, node.DrainUntil = relays.Serving, 0, nil
		if !ApprovedID(node.ID) || !ApprovedID(node.Region) || node.Region == "auto" || seenIDs[node.ID] ||
			strings.TrimSpace(node.Label) == "" || !envKey.MatchString(entry.TokenEnv) {
			return nil, fmt.Errorf("invalid inventory entry %d", i)
		}
		if node.StableID == "" {
			node.StableID = node.ID
		}
		if node.Generation == 0 {
			node.Generation = 1
		}
		if !ApprovedID(node.StableID) || node.Generation < 1 ||
			(node.Generation > 1 && node.StableID == node.ID) ||
			(node.FailureDomain != "" && !ApprovedID(node.FailureDomain)) ||
			node.MaxSessions < 0 || node.MaxSessions > 100_000 ||
			len(node.Label) > 96 || len(node.LocationLabel) > 96 ||
			(node.LocationLabel != "" && strings.TrimSpace(node.LocationLabel) == "") {
			return nil, fmt.Errorf("invalid relay metadata for %s", node.ID)
		}
		if node.GamePolicySHA256 != "" && !games.ValidPolicySHA256(node.GamePolicySHA256) {
			return nil, fmt.Errorf("invalid game policy digest for %s", node.ID)
		}
		if node.TunnelEndpoint != "" || node.TunnelPublicKey != "" {
			endpoint, err := netip.ParseAddrPort(node.TunnelEndpoint)
			if err != nil || !endpoint.Addr().Is4() || !endpoint.Addr().IsGlobalUnicast() ||
				endpoint.Port() == 0 || !dataplane.ValidPeerKey(node.TunnelPublicKey) || node.GamePolicySHA256 == "" {
				return nil, fmt.Errorf("invalid WireGuard endpoint or relay key for %s", node.ID)
			}
		}
		if node.ProbeEgress.IsValid() && !dataplane.ValidPublicIPv4(node.ProbeEgress) {
			return nil, fmt.Errorf("invalid IPv4 comparison egress for %s", node.ID)
		}
		if node.ProbeURL != "" {
			if _, err := ValidateURL(node.ProbeURL, dev); err != nil {
				return nil, fmt.Errorf("invalid probe URL for %s: %w", node.ID, err)
			}
		}
		token := os.Getenv(entry.TokenEnv)
		if !ValidToken(token) || seenTokens[token] {
			return nil, fmt.Errorf("set a distinct 32–128 character URL-safe token in %s", entry.TokenEnv)
		}
		node.AgentDigest = sha256.Sum256([]byte(token))
		seenIDs[node.ID], seenTokens[token] = true, true
		if entry.ProbeTokenEnv != "" {
			probeToken := os.Getenv(entry.ProbeTokenEnv)
			if !envKey.MatchString(entry.ProbeTokenEnv) || !ValidToken(probeToken) || seenTokens[probeToken] {
				return nil, fmt.Errorf("set a distinct 32–128 character URL-safe probe token in %s", entry.ProbeTokenEnv)
			}
			node.ProbeDigest = sha256.Sum256([]byte(probeToken))
			seenTokens[probeToken] = true
		}
		nodes = append(nodes, node)
	}
	slices.SortFunc(nodes, func(a, b Node) int { return strings.Compare(a.ID, b.ID) })
	return nodes, nil
}
