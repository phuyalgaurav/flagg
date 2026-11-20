package destinationfeed

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/netip"
	"os"
	"regexp"
	"slices"
	"strings"

	"flagg.app/routing/internal/dataplane"
)

var name = regexp.MustCompile(`^[a-z][a-z0-9-]{0,31}$`)
var hostname = regexp.MustCompile(`^([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z][a-z0-9-]{1,62}$`)

const MaxDocumentSize = 128 * 1024

type Config struct {
	Node  string          `json:"node"`
	Rules map[string]Rule `json:"profiles"`
}

type Rule struct {
	AppID           uint32         `json:"steamAppId,omitempty"`
	POPs            []string       `json:"pops,omitempty"`
	Hostname        string         `json:"hostname,omitempty"`
	ReviewedCapture string         `json:"reviewedCapture,omitempty"`
	Prefixes        []netip.Prefix `json:"prefixes"`
	Protocol        string         `json:"protocol"`
	MinPort         uint16         `json:"minPort"`
	MaxPort         uint16         `json:"maxPort"`
}

func Decode(raw []byte, value any) error {
	decoder := json.NewDecoder(bytes.NewReader(raw))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(value); err != nil {
		return err
	}
	if decoder.Decode(new(any)) != io.EOF {
		return errors.New("expected one JSON document")
	}
	return nil
}

func ReadFile(path string, limit int64) ([]byte, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	raw, err := io.ReadAll(io.LimitReader(f, limit+1))
	if err != nil {
		return nil, err
	}
	if int64(len(raw)) > limit {
		return nil, errors.New("file exceeds its configured size limit")
	}
	return raw, nil
}

func Load(path string) (Config, error) {
	raw, err := ReadFile(path, MaxDocumentSize)
	if err != nil {
		return Config{}, err
	}
	var config Config
	if err := Decode(raw, &config); err != nil {
		return Config{}, err
	}
	if !name.MatchString(config.Node) || len(config.Rules) == 0 || len(config.Rules) > 32 {
		return Config{}, errors.New("expected one relay and 1–32 configured destination profiles")
	}
	for profile, rule := range config.Rules {
		valve := rule.AppID != 0 && rule.Hostname == "" && rule.ReviewedCapture == "" &&
			len(rule.POPs) > 0 && len(rule.POPs) <= 8 && rule.Protocol == "udp"
		dns := rule.AppID == 0 && hostname.MatchString(rule.Hostname) && rule.ReviewedCapture == "" &&
			len(rule.POPs) == 0 && rule.MinPort == rule.MaxPort
		capture := rule.AppID == 0 && rule.Hostname == "" && rule.ReviewedCapture == profile && len(rule.POPs) == 0
		maxSpan := uint16(255)
		if capture {
			maxSpan = 1024
		}
		if !name.MatchString(profile) || (!valve && !dns && !capture) || len(rule.Prefixes) == 0 || len(rule.Prefixes) > 8 ||
			(rule.Protocol != "tcp" && rule.Protocol != "udp") || rule.MinPort < 1024 ||
			rule.MaxPort < rule.MinPort || rule.MaxPort-rule.MinPort > maxSpan {
			return Config{}, fmt.Errorf("invalid destination feed profile %q", profile)
		}
		for _, pop := range rule.POPs {
			if !name.MatchString(pop) {
				return Config{}, fmt.Errorf("invalid point of presence for %q", profile)
			}
		}
		for _, scope := range rule.Prefixes {
			if !scope.Addr().Is4() || scope != scope.Masked() || scope.Bits() < 24 ||
				!dataplane.ValidPublicIPv4(scope.Addr()) {
				return Config{}, fmt.Errorf("invalid public IPv4 scope for %q", profile)
			}
		}
	}
	return config, nil
}

func (rule Rule) ValidateTargets(targets []dataplane.Target) error {
	if len(targets) == 0 || len(targets) > 32 {
		return errors.New("expected 1–32 destinations")
	}
	if err := dataplane.ValidateTargets(targets); err != nil {
		return err
	}
	for _, target := range targets {
		if target.Protocol != rule.Protocol || target.Port < rule.MinPort ||
			max(target.Port, target.PortEnd) > rule.MaxPort || !slices.ContainsFunc(rule.Prefixes, func(p netip.Prefix) bool {
			return p.Contains(target.Address)
		}) {
			return errors.New("received destination is outside the configured publisher scope")
		}
		if rule.ReviewedCapture != "" && target.PortEnd != 0 {
			return errors.New("reviewed observations require exact observed ports")
		}
	}
	for index, target := range targets {
		for _, other := range targets[index+1:] {
			if target.Address == other.Address && target.Port <= max(other.Port, other.PortEnd) &&
				other.Port <= max(target.Port, target.PortEnd) {
				return errors.New("publisher returned overlapping port intervals")
			}
		}
	}
	return nil
}

func CanonicalHost(value string) string {
	return strings.TrimSuffix(strings.ToLower(value), ".")
}
