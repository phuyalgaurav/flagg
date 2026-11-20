package destinationfeed

import (
	"cmp"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/netip"
	"net/url"
	"slices"
	"strconv"
	"time"

	"flagg.app/routing/internal/dataplane"
)

const ValveFreshness = 3 * time.Hour
const MaxDNSFreshness = time.Hour

type Entry struct {
	Revision   string             `json:"revision"`
	ObservedAt time.Time          `json:"observedAt"`
	FreshUntil time.Time          `json:"freshUntil"`
	Targets    []dataplane.Target `json:"targets"`
}

type valveResponse struct {
	Success  bool  `json:"success"`
	Revision int64 `json:"revision"`
	POPs     map[string]struct {
		Relays []struct {
			Address netip.Addr `json:"ipv4"`
			Ports   []uint16   `json:"port_range"`
		} `json:"relays"`
	} `json:"pops"`
}

type dnsResponse struct {
	Status int `json:"Status"`
	Answer []struct {
		Name string `json:"name"`
		Type uint16 `json:"type"`
		TTL  int64  `json:"TTL"`
		Data string `json:"data"`
	} `json:"Answer"`
}

type Collector struct {
	Client    *http.Client
	ReviewAPI *ReviewAPI
	valve     map[uint32]valveResult
	valveURL  string
	dnsURL    string
	reviews   string
}

type valveResult struct {
	value valveResponse
	err   error
}

func NewCollector(client *http.Client) *Collector {
	return &Collector{Client: client, valve: make(map[uint32]valveResult),
		valveURL: "https://api.steampowered.com/ISteamApps/GetSDRConfig/v1",
		dnsURL:   "https://dns.google/resolve", reviews: "/etc/flagg-destinations/observations"}
}

func (c *Collector) read(ctx context.Context, rawURL string, out any) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, rawURL, nil)
	if err != nil {
		return err
	}
	req.Header.Set("Accept", "application/json")
	resp, err := c.Client.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK || resp.Request.URL.String() != rawURL {
		return fmt.Errorf("publisher returned HTTP %d or redirected", resp.StatusCode)
	}
	const limit = 512 * 1024
	body, err := io.ReadAll(io.LimitReader(resp.Body, limit+1))
	if err != nil || len(body) > limit {
		return errors.New("publisher response exceeds its read limit or is unreadable")
	}
	return json.Unmarshal(body, out)
}

func (c *Collector) Fetch(ctx context.Context, rule Rule, now time.Time) (Entry, error) {
	var entry Entry
	var err error
	switch {
	case rule.AppID != 0:
		entry, err = c.steam(ctx, rule, now)
	case rule.ReviewedCapture != "":
		entry, err = c.reviewedTargets(ctx, rule.ReviewedCapture, now)
	default:
		entry, err = c.dns(ctx, rule, now)
	}
	if err != nil {
		return Entry{}, err
	}
	slices.SortFunc(entry.Targets, func(a, b dataplane.Target) int {
		return cmp.Or(a.Address.Compare(b.Address), cmp.Compare(a.Port, b.Port), cmp.Compare(a.PortEnd, b.PortEnd))
	})
	entry.Targets = slices.Compact(entry.Targets)
	return entry, rule.ValidateTargets(entry.Targets)
}

func (c *Collector) steam(ctx context.Context, rule Rule, now time.Time) (Entry, error) {
	app, cached := c.valve[rule.AppID]
	if !cached {
		app.err = c.read(ctx, c.valveURL+"?appid="+strconv.FormatUint(uint64(rule.AppID), 10), &app.value)
		c.valve[rule.AppID] = app
	}
	if app.err != nil {
		return Entry{}, app.err
	}
	if !app.value.Success || app.value.Revision <= 0 {
		return Entry{}, errors.New("Valve did not publish a valid app revision")
	}
	result := Entry{Revision: strconv.FormatInt(app.value.Revision, 10), ObservedAt: now, FreshUntil: now.Add(ValveFreshness)}
	for _, pop := range rule.POPs {
		relays := app.value.POPs[pop].Relays
		if len(relays) == 0 || len(relays) > 32 {
			return Entry{}, fmt.Errorf("missing or invalid Valve relay list for %s", pop)
		}
		for _, relay := range relays {
			if len(relay.Ports) != 2 || relay.Ports[0] > relay.Ports[1] {
				return Entry{}, fmt.Errorf("invalid Valve port interval for %s", pop)
			}
			item := dataplane.Target{Address: relay.Address, Protocol: rule.Protocol, Port: relay.Ports[0]}
			if relay.Ports[1] > item.Port {
				item.PortEnd = relay.Ports[1]
			}
			result.Targets = append(result.Targets, item)
		}
	}
	return result, nil
}

func (c *Collector) dns(ctx context.Context, rule Rule, now time.Time) (Entry, error) {
	var doc dnsResponse
	query := url.Values{"name": {rule.Hostname}, "type": {"A"}}
	if err := c.read(ctx, c.dnsURL+"?"+query.Encode(), &doc); err != nil {
		return Entry{}, err
	}
	if doc.Status != 0 || len(doc.Answer) == 0 || len(doc.Answer) > 40 {
		return Entry{}, errors.New("approved hostname has no usable DNS answer")
	}
	entry := Entry{Revision: rule.Hostname, ObservedAt: now, FreshUntil: now.Add(MaxDNSFreshness)}
	host := rule.Hostname
	for hops := 0; hops <= 8; hops++ {
		next := ""
		for _, record := range doc.Answer {
			if CanonicalHost(record.Name) != host || (record.Type != 1 && record.Type != 5) {
				continue
			}
			if record.TTL <= 0 || record.TTL > 2147483647 {
				return Entry{}, errors.New("DNS answer has no usable TTL")
			}
			if deadline := now.Add(time.Duration(record.TTL) * time.Second); deadline.Before(entry.FreshUntil) {
				entry.FreshUntil = deadline
			}
			if record.Type == 5 {
				alias := CanonicalHost(record.Data)
				if !hostname.MatchString(alias) || (next != "" && next != alias) {
					return Entry{}, errors.New("ambiguous gameplay DNS alias")
				}
				next = alias
				continue
			}
			ip, err := netip.ParseAddr(record.Data)
			if err != nil {
				return Entry{}, errors.New("invalid gameplay DNS address")
			}
			entry.Targets = append(entry.Targets, dataplane.Target{Address: ip, Protocol: rule.Protocol, Port: rule.MinPort})
		}
		if next == "" {
			return entry, nil
		}
		if len(entry.Targets) != 0 {
			return Entry{}, errors.New("DNS alias also has an address record")
		}
		host = next
	}
	return Entry{}, errors.New("DNS alias chain is too long")
}
