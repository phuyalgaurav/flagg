package control

import (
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
)

var slug = regexp.MustCompile(`^[a-z][a-z0-9-]{0,31}$`)
var envKey = regexp.MustCompile(`^[A-Z][A-Z0-9_]*$`)
var tokenFormat = regexp.MustCompile(`^[A-Za-z0-9_-]{32,128}$`)

type Node struct {
	ID               string `json:"id"`
	Region           string `json:"region"`
	Label            string `json:"label"`
	ProbeURL         string `json:"probeUrl,omitempty"`
	TokenEnv         string `json:"tokenEnv"`
	GamePolicySHA256 string `json:"gamePolicySha256,omitempty"`
	ProbeTokenEnv    string `json:"probeTokenEnv,omitempty"`
	TunnelEndpoint   string `json:"tunnelEndpoint,omitempty"`
	TunnelPublicKey  string `json:"tunnelPublicKey,omitempty"`
	token            string
	probeToken       string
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
	var nodes []Node
	if err := json.Unmarshal(raw, &nodes); err != nil {
		return nil, err
	}
	if len(nodes) == 0 {
		return nil, errors.New("inventory is empty")
	}
	seenIDs := make(map[string]bool)
	seenTokens := make(map[string]bool)
	for i := range nodes {
		node := &nodes[i]
		if !ApprovedID(node.ID) || !ApprovedID(node.Region) || seenIDs[node.ID] ||
			strings.TrimSpace(node.Label) == "" || !envKey.MatchString(node.TokenEnv) {
			return nil, fmt.Errorf("invalid inventory entry %d", i)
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
		if node.ProbeURL != "" {
			if _, err := ValidateURL(node.ProbeURL, dev); err != nil {
				return nil, fmt.Errorf("invalid probe URL for %s: %w", node.ID, err)
			}
		}
		node.token = os.Getenv(node.TokenEnv)
		if !ValidToken(node.token) || seenTokens[node.token] {
			return nil, fmt.Errorf("set a distinct 32–128 character URL-safe token in %s", node.TokenEnv)
		}
		seenIDs[node.ID], seenTokens[node.token] = true, true
		if node.ProbeTokenEnv != "" {
			node.probeToken = os.Getenv(node.ProbeTokenEnv)
			if !envKey.MatchString(node.ProbeTokenEnv) || !ValidToken(node.probeToken) || seenTokens[node.probeToken] {
				return nil, fmt.Errorf("set a distinct 32–128 character URL-safe probe token in %s", node.ProbeTokenEnv)
			}
			seenTokens[node.probeToken] = true
		}
	}
	slices.SortFunc(nodes, func(a, b Node) int { return strings.Compare(a.ID, b.ID) })
	return nodes, nil
}
