package games

import (
	"bytes"
	"crypto/ed25519"
	_ "embed"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/netip"
	"os"
	"regexp"
	"slices"
	"strings"
	"time"
)

//go:embed catalog.json
var listedGames []byte

const CatalogRevision = "2026-11-20.2"

var slug = regexp.MustCompile(`^[a-z][a-z0-9-]{0,47}$`)
var regionID = regexp.MustCompile(`^[a-z0-9][a-z0-9-]{1,31}$`)
var digest = regexp.MustCompile(`^[0-9a-f]{64}$`)

type Platform string

const (
	Windows Platform = "windows"
	Android Platform = "android"
	IOS     Platform = "ios"
)

func (p Platform) Scope() string {
	switch p {
	case Windows:
		return "process-scoped"
	case Android:
		return "selected-package"
	case IOS:
		return "approved-destinations"
	default:
		return ""
	}
}

type Game struct {
	ID        string     `json:"id"`
	Name      string     `json:"name"`
	Genre     string     `json:"genre"`
	Platforms []Platform `json:"platforms"`
}

func (g Game) Supports(platform Platform) bool {
	return slices.Contains(g.Platforms, platform)
}

type Approval struct {
	GameID             string         `json:"gameId"`
	Platform           Platform       `json:"platform"`
	GameRegion         string         `json:"gameRegion"`
	RelayID            string         `json:"relayId"`
	ProfileID          string         `json:"profileId"`
	PolicySHA256       string         `json:"policySha256"`
	ComparableTarget   string         `json:"comparableTarget"`
	ComparisonTarget   netip.AddrPort `json:"comparisonTarget,omitzero"`
	ComparisonProfile  string         `json:"comparisonProfile,omitempty"`
	TrafficScope       string         `json:"trafficScope,omitempty"`
	SharedDestinations bool           `json:"sharedDestinations,omitempty"`
	AuthorizationRef   string         `json:"authorizationRef"`
	QualificationRef   string         `json:"qualificationRef"`
	Visibility         string         `json:"visibility"`
	NotBefore          time.Time      `json:"notBefore"`
	ExpiresAt          time.Time      `json:"expiresAt"`
}

type release struct {
	Version   int        `json:"version"`
	Revision  string     `json:"revision"`
	Approvals []Approval `json:"approvals"`
}

type Catalog struct {
	games           []Game
	byID            map[string]Game
	approvalRelease release
	approvalEdition int64
}

func decode(raw []byte, into any) error {
	d := json.NewDecoder(bytes.NewReader(raw))
	d.DisallowUnknownFields()
	if err := d.Decode(into); err != nil {
		return err
	}
	if d.Decode(new(any)) != io.EOF {
		return errors.New("expected a single JSON value")
	}
	return nil
}

func readFile(path string, max int64) ([]byte, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	raw, err := io.ReadAll(io.LimitReader(f, max+1))
	if err != nil {
		return nil, err
	}
	if int64(len(raw)) > max {
		return nil, errors.New("file exceeds size limit")
	}
	return raw, nil
}

func Load(approvalPath, keyPath string) (*Catalog, error) {
	c := &Catalog{byID: make(map[string]Game)}
	if err := decode(listedGames, &c.games); err != nil {
		return nil, fmt.Errorf("game catalog: %w", err)
	}
	for _, game := range c.games {
		if !slug.MatchString(game.ID) || strings.TrimSpace(game.Name) == "" || strings.TrimSpace(game.Genre) == "" ||
			len(game.Platforms) == 0 || c.byID[game.ID].ID != "" {
			return nil, fmt.Errorf("invalid or duplicate game %q", game.ID)
		}
		seen := make(map[Platform]bool)
		for _, platform := range game.Platforms {
			if platform.Scope() == "" || seen[platform] {
				return nil, fmt.Errorf("invalid or duplicate platform for %s", game.ID)
			}
			seen[platform] = true
		}
		c.byID[game.ID] = game
	}
	if approvalPath == "" && keyPath == "" {
		return c, nil
	}
	if approvalPath == "" || keyPath == "" {
		return nil, errors.New("configure both the game approval bundle and its verification key")
	}
	key, err := ReadApprovalKey(keyPath)
	if err != nil {
		return nil, err
	}
	envelope, err := ReadApprovalEnvelope(approvalPath)
	if err != nil {
		return nil, err
	}
	return c.WithApprovals(envelope, key, 0)
}

func ReadApprovalKey(path string) (ed25519.PublicKey, error) {
	encodedKey, err := readFile(path, 256)
	if err != nil {
		return nil, fmt.Errorf("game approval key: %w", err)
	}
	key, err := base64.StdEncoding.Strict().DecodeString(strings.TrimSpace(string(encodedKey)))
	if err != nil || len(key) != ed25519.PublicKeySize || bytes.Equal(key, make([]byte, ed25519.PublicKeySize)) {
		return nil, errors.New("game approval key must be a nonzero standard base64 Ed25519 public key")
	}
	return key, nil
}

const MaxApprovalEnvelope = 1024 * 1024

func ReadApprovalEnvelope(path string) ([]byte, error) {
	envelope, err := readFile(path, MaxApprovalEnvelope)
	if err != nil {
		return nil, fmt.Errorf("game approval bundle: %w", err)
	}
	return bytes.TrimSpace(envelope), nil
}

// WithApprovals shares the immutable game definitions with a verified release.
func (c *Catalog) WithApprovals(envelope []byte, key ed25519.PublicKey, edition int64) (*Catalog, error) {
	if len(envelope) > MaxApprovalEnvelope {
		return nil, errors.New("game approval bundle exceeds size limit")
	}
	next := *c
	next.approvalEdition = edition
	if err := next.verify(envelope, key); err != nil {
		return nil, err
	}
	return &next, nil
}

func (c *Catalog) ApprovalEdition() int64 { return c.approvalEdition }

func (c *Catalog) verify(envelope []byte, key ed25519.PublicKey) error {
	encoded, signature, ok := strings.Cut(strings.TrimSpace(string(envelope)), ".")
	if !ok {
		return errors.New("invalid game approval envelope")
	}
	raw, err := base64.RawURLEncoding.Strict().DecodeString(encoded)
	if err != nil {
		return errors.New("invalid game approval payload encoding")
	}
	sig, err := base64.RawURLEncoding.Strict().DecodeString(signature)
	if err != nil || !ed25519.Verify(key, raw, sig) {
		return errors.New("invalid game approval signature")
	}
	var bundle release
	if err := decode(raw, &bundle); err != nil {
		return fmt.Errorf("game approval bundle: %w", err)
	}
	if bundle.Version != 1 || !regionID.MatchString(bundle.Revision) {
		return errors.New("unsupported game approval bundle version or revision")
	}
	type routeKey struct {
		game       string
		platform   Platform
		region     string
		relay      string
		visibility string
	}
	seen := make(map[routeKey]bool)
	for _, approval := range bundle.Approvals {
		game := c.byID[approval.GameID]
		k := routeKey{approval.GameID, approval.Platform, approval.GameRegion, approval.RelayID, approval.Visibility}
		if game.ID == "" || !game.Supports(approval.Platform) || !regionID.MatchString(approval.GameRegion) ||
			!slug.MatchString(approval.RelayID) || !slug.MatchString(approval.ProfileID) ||
			!digest.MatchString(approval.PolicySHA256) || !slug.MatchString(approval.ComparableTarget) ||
			strings.TrimSpace(approval.AuthorizationRef) == "" || strings.TrimSpace(approval.QualificationRef) == "" ||
			(approval.Visibility != "public" && approval.Visibility != "canary") ||
			(approval.SharedDestinations && approval.Visibility != "public") ||
			(approval.ComparisonTarget.IsValid() != (approval.ComparisonProfile != "")) ||
			(approval.ComparisonProfile != "" && (!slug.MatchString(approval.ComparisonProfile) ||
				approval.ComparisonProfile == approval.ProfileID || !approval.ComparisonTarget.Addr().Is4() ||
				approval.ComparisonTarget.Port() < 1024 || approval.Visibility != "public")) ||
			(approval.TrafficScope != "" && (approval.TrafficScope != "steam-sdr" || approval.Platform != Windows)) ||
			approval.NotBefore.IsZero() || !approval.ExpiresAt.After(approval.NotBefore) || seen[k] {
			return fmt.Errorf("invalid or duplicate approval for %s, %s, %s on %s", k.game, k.platform, k.region, k.relay)
		}
		seen[k] = true
	}
	c.approvalRelease = bundle
	return nil
}

func (c *Catalog) List() []Game {
	return c.games
}

func (c *Catalog) Game(id string) (Game, bool) {
	game, ok := c.byID[id]
	return game, ok
}

func (c *Catalog) Revision() string {
	if c.approvalEdition > 0 {
		return fmt.Sprintf("%s+%s.%d", CatalogRevision, c.approvalRelease.Revision, c.approvalEdition)
	}
	if c.approvalRelease.Revision != "" {
		return CatalogRevision + "+" + c.approvalRelease.Revision
	}
	return CatalogRevision
}

func ValidRegion(value string) bool {
	return regionID.MatchString(value)
}

func ValidPolicySHA256(value string) bool {
	return digest.MatchString(value)
}

func (c *Catalog) PublicApprovals(now time.Time, gameID string, platform Platform, gameRegion string) []Approval {
	return c.Approvals(now, gameID, platform, gameRegion, false)
}

func (c *Catalog) Approvals(now time.Time, gameID string, platform Platform, gameRegion string, canary bool) []Approval {
	visibility := "public"
	if canary {
		visibility = "canary"
	}
	var matches []Approval
	for _, approval := range c.approvalRelease.Approvals {
		if approval.Visibility == visibility && approval.GameID == gameID &&
			(platform == "" || approval.Platform == platform) && (gameRegion == "" || approval.GameRegion == gameRegion) &&
			!now.Before(approval.NotBefore) && now.Before(approval.ExpiresAt) {
			matches = append(matches, approval)
		}
	}
	return matches
}
