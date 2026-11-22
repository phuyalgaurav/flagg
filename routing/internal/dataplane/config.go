package dataplane

import (
	"bytes"
	"cmp"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/netip"
	"os"
	"regexp"
	"slices"
)

var policyName = regexp.MustCompile(`^[a-z][a-z0-9-]{0,31}$`)

var interfaceName = regexp.MustCompile(`^[a-zA-Z][a-zA-Z0-9_.-]{0,14}$`)

type Target struct {
	Address  netip.Addr `json:"address"`
	Protocol string     `json:"protocol"`
	Port     uint16     `json:"port"`
	PortEnd  uint16     `json:"portEnd,omitempty"`
}

func (t Target) lastPort() uint16 {
	return max(t.Port, t.PortEnd)
}

func (t Target) ports() string {
	if t.PortEnd > t.Port {
		return fmt.Sprintf("%d-%d", t.Port, t.PortEnd)
	}
	return fmt.Sprint(t.Port)
}

type Peer struct {
	PublicKey string     `json:"publicKey"`
	Address   netip.Addr `json:"address"`
	Profile   string     `json:"profile"`
}

type Config struct {
	Digest         string              `json:"-"`
	Node           string              `json:"node"`
	WireGuard      string              `json:"wireGuardInterface"`
	Egress         string              `json:"egressInterface"`
	Pool           netip.Prefix        `json:"pool"`
	AuthorityKey   string              `json:"authorityKey"`
	PolicyRevision string              `json:"policyRevision"`
	Profiles       map[string][]Target `json:"profiles"`
	Peers          []Peer              `json:"peers"`
	ManagedPeers   bool                `json:"managedPeers,omitempty"`
}

var privatePrefixes = prefixes("10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16")

var deniedTargets = prefixes(
	"0.0.0.0/8", "100.64.0.0/10", "127.0.0.0/8", "169.254.0.0/16",
	"192.0.0.0/24", "192.0.2.0/24", "192.88.99.0/24", "198.18.0.0/15",
	"198.51.100.0/24", "203.0.113.0/24", "224.0.0.0/3",
	"168.63.129.16/32", // Azure platform virtual address.
)

func prefixes(values ...string) []netip.Prefix {
	result := make([]netip.Prefix, 0, len(values))
	for _, value := range values {
		result = append(result, netip.MustParsePrefix(value))
	}
	return result
}

func contains(address netip.Addr, ranges []netip.Prefix) bool {
	for _, prefix := range ranges {
		if prefix.Contains(address) {
			return true
		}
	}
	return false
}

func ValidPublicIPv4(address netip.Addr) bool {
	return address.Is4() && address.IsGlobalUnicast() &&
		!contains(address, privatePrefixes) && !contains(address, deniedTargets)
}

func ValidateTargets(targets []Target) error {
	seen := make(map[Target]bool, len(targets))
	for _, target := range targets {
		if !ValidPublicIPv4(target.Address) || (target.Protocol != "udp" && target.Protocol != "tcp") ||
			target.Port == 0 || (target.PortEnd != 0 && (target.PortEnd <= target.Port || target.PortEnd-target.Port > 255)) ||
			(target.Port <= 53 && target.lastPort() >= 53) || (target.Port <= 853 && target.lastPort() >= 853) || seen[target] {
			return errors.New("invalid or duplicate destination")
		}
		seen[target] = true
	}
	return nil
}

func decodeKey(value string) ([]byte, error) {
	key, err := base64.StdEncoding.Strict().DecodeString(value)
	if err != nil || len(key) != 32 || base64.StdEncoding.EncodeToString(key) != value ||
		bytes.Equal(key, make([]byte, 32)) {
		return nil, errors.New("expected a canonical nonzero 32-byte base64 public key")
	}
	return key, nil
}

func strictJSON(r io.Reader, value any) error {
	decoder := json.NewDecoder(r)
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(value); err != nil {
		return err
	}
	if decoder.Decode(new(any)) != io.EOF {
		return errors.New("expected a single JSON value")
	}
	return nil
}

func LoadConfig(path string) (Config, error) {
	file, err := os.Open(path)
	if err != nil {
		return Config{}, err
	}
	defer file.Close()
	raw, err := io.ReadAll(io.LimitReader(file, 128*1024+1))
	if err != nil || len(raw) > 128*1024 {
		return Config{}, errors.New("could not read relay policy within its size limit")
	}
	var config Config
	if err := strictJSON(bytes.NewReader(raw), &config); err != nil {
		return Config{}, err
	}
	digest := sha256.Sum256(raw)
	config.Digest = hex.EncodeToString(digest[:])
	return config, config.validate()
}

func (c Config) validate() error {
	if !policyName.MatchString(c.Node) || !policyName.MatchString(c.PolicyRevision) ||
		!interfaceName.MatchString(c.WireGuard) || !interfaceName.MatchString(c.Egress) ||
		c.WireGuard == c.Egress || c.Egress == "lo" {
		return errors.New("invalid node, policy revision or interface names")
	}
	if _, err := decodeKey(c.AuthorityKey); err != nil {
		return fmt.Errorf("authority key: %w", err)
	}
	address := c.Pool.Addr()
	// Requiring at least /16 limits the pool and makes containment in the
	// RFC 1918 blocks unambiguous.
	if !address.Is4() || c.Pool != c.Pool.Masked() || c.Pool.Bits() < 16 ||
		c.Pool.Bits() > 30 || !contains(address, privatePrefixes) {
		return errors.New("pool must be a canonical RFC 1918 IPv4 prefix between /16 and /30")
	}
	if len(c.Profiles) == 0 || len(c.Profiles) > 64 || len(c.Peers) > 256 ||
		(c.ManagedPeers && len(c.Peers) != 0) || (!c.ManagedPeers && len(c.Peers) == 0) {
		return errors.New("policy requires 1–64 profiles and either managed peers or 1–256 static peers")
	}
	poolStart := address.As4()
	unique := make(map[Target]bool)
	for id, targets := range c.Profiles {
		if !policyName.MatchString(id) || len(targets) == 0 || len(targets) > 64 {
			return fmt.Errorf("invalid profile %q or target count", id)
		}
		if err := ValidateTargets(targets); err != nil {
			return fmt.Errorf("invalid targets in profile %q: %w", id, err)
		}
		for _, target := range targets {
			unique[target] = true
		}
	}
	ordered := make([]Target, 0, len(unique))
	for target := range unique {
		ordered = append(ordered, target)
	}
	slices.SortFunc(ordered, func(a, b Target) int {
		return cmp.Or(a.Address.Compare(b.Address), cmp.Compare(a.Protocol, b.Protocol), cmp.Compare(a.Port, b.Port))
	})
	for i, target := range ordered {
		if i > 0 {
			prior := ordered[i-1]
			if prior.Address == target.Address && prior.Protocol == target.Protocol && target.Port <= prior.lastPort() {
				return errors.New("destinations must use disjoint or identical port ranges")
			}
		}
	}
	keys := make(map[string]bool, len(c.Peers))
	addresses := make(map[netip.Addr]bool, len(c.Peers))
	for _, peer := range c.Peers {
		if _, err := decodeKey(peer.PublicKey); err != nil {
			return fmt.Errorf("peer public key: %w", err)
		}
		if !c.Pool.Contains(peer.Address) || keys[peer.PublicKey] || addresses[peer.Address] ||
			len(c.Profiles[peer.Profile]) == 0 {
			return errors.New("invalid peer address, duplicate peer or unknown profile")
		}
		ip := peer.Address.As4()
		offset := (uint16(ip[2])<<8 | uint16(ip[3])) - (uint16(poolStart[2])<<8 | uint16(poolStart[3]))
		if offset == 0 || uint32(offset) == (1<<(32-c.Pool.Bits()))-1 {
			return errors.New("peer cannot use the network or broadcast address")
		}
		keys[peer.PublicKey], addresses[peer.Address] = true, true
	}
	return nil
}

func ValidPeerKey(value string) bool {
	_, err := decodeKey(value)
	return err == nil
}

func (c Config) ManagedAddress(address netip.Addr) bool {
	if !address.Is4() || !c.Pool.Contains(address) {
		return false
	}
	first := c.Pool.Addr().As4()
	value := address.As4()
	offset := (uint16(value[2])<<8 | uint16(value[3])) - (uint16(first[2])<<8 | uint16(first[3]))
	return offset >= 2 && uint32(offset) < (1<<(32-c.Pool.Bits()))-1
}
