package games

import (
	"errors"
	"slices"
	"time"
)

const minProbes = 20
const minReplies = 15
const maxProbes = 160
const maxRelays = 16
const minWindowMS = 5000
const maxWindowMS = 30000

type Samples struct {
	// Zero denotes a response that missed the shared deadline.
	RTTMS []uint16 `json:"rttMs"`
}

type Measurement struct {
	ComparableTarget string             `json:"comparableTarget"`
	MeasuredAt       time.Time          `json:"measuredAt"`
	WindowMS         int                `json:"windowMs"`
	DeadlineMS       uint16             `json:"deadlineMs"`
	PayloadBytes     int                `json:"payloadBytes"`
	Direct           Samples            `json:"direct"`
	Relays           map[string]Samples `json:"relays"`
}

type summary struct {
	sent   int
	lost   int
	median float64
	p95    uint16
}

func summarize(samples Samples, deadline uint16) (summary, error) {
	sent := len(samples.RTTMS)
	if sent < minProbes || sent > maxProbes {
		return summary{}, errors.New("each path needs 20–160 probes")
	}
	replies := make([]uint16, 0, sent)
	for _, rtt := range samples.RTTMS {
		if rtt > deadline {
			return summary{}, errors.New("sample RTT exceeded the shared response deadline")
		}
		if rtt > 0 {
			replies = append(replies, rtt)
		}
	}
	slices.Sort(replies)
	n := len(replies)
	result := summary{sent: sent, lost: sent - n}
	if n != 0 {
		result.median = (float64(replies[(n-1)/2]) + float64(replies[n/2])) / 2
		result.p95 = replies[(95*n+99)/100-1]
	}
	return result, nil
}

func (m Measurement) valid(now time.Time) bool {
	age := now.Sub(m.MeasuredAt)
	return slug.MatchString(m.ComparableTarget) && age >= -2*time.Second && age <= time.Minute &&
		m.WindowMS >= minWindowMS && m.WindowMS <= maxWindowMS &&
		m.DeadlineMS > 0 && m.DeadlineMS <= 2000 && m.PayloadBytes > 0 && m.PayloadBytes <= 1400 &&
		len(m.Relays) <= maxRelays
}

type Candidate struct {
	RelayID          string `json:"relayId"`
	RelayRegion      string `json:"relayRegion"`
	ProfileID        string `json:"profileId"`
	PolicySHA256     string `json:"policySha256"`
	ComparableTarget string `json:"comparableTarget"`
	TrafficScope     string `json:"trafficScope,omitempty"`
}

type Decision struct {
	Mode      string     `json:"mode"`
	Reason    string     `json:"reason"`
	Candidate *Candidate `json:"candidate,omitempty"`
}

// Select compares advisory measurements only. The caller supplies candidates
// already allowed by the signed approval, requested game region and fresh relay readiness.
func Select(now time.Time, candidates []Candidate, measurement Measurement) (Decision, error) {
	if !measurement.valid(now) {
		return Decision{}, errors.New("provide a fresh measurement window with a shared target, deadline and payload size")
	}
	direct, err := summarize(measurement.Direct, measurement.DeadlineMS)
	if err != nil {
		return Decision{}, err
	}
	relays := make(map[string]summary, len(measurement.Relays))
	for id, samples := range measurement.Relays {
		if !slug.MatchString(id) {
			return Decision{}, errors.New("invalid measured relay")
		}
		s, err := summarize(samples, measurement.DeadlineMS)
		if err != nil {
			return Decision{}, err
		}
		if s.sent != direct.sent {
			return Decision{}, errors.New("measure the same number of probes for each path")
		}
		relays[id] = s
	}
	if direct.sent-direct.lost < minReplies {
		return Decision{Mode: "direct", Reason: "INSUFFICIENT_DIRECT_EVIDENCE"}, nil
	}

	result := Decision{Mode: "direct", Reason: "NO_COMPARABLE_RELAY"}
	var best summary
	for _, candidate := range candidates {
		s, ok := relays[candidate.RelayID]
		if !ok || candidate.ComparableTarget != measurement.ComparableTarget || s.sent-s.lost < minReplies {
			continue
		}
		if result.Candidate == nil {
			result.Reason = "NO_MEASURED_IMPROVEMENT"
		}
		if s.lost > direct.lost || s.p95 > direct.p95 || direct.median-s.median < max(8, direct.median*.10) {
			continue
		}
		if result.Candidate == nil || better(s, best) ||
			(s == best && candidate.RelayID < result.Candidate.RelayID) {
			result = Decision{Mode: "relay", Reason: "MEASURED_IMPROVEMENT", Candidate: &candidate}
			best = s
		}
	}
	return result, nil
}

func better(left, right summary) bool {
	if left.lost != right.lost {
		return left.lost < right.lost
	}
	if left.p95 != right.p95 {
		return left.p95 < right.p95
	}
	return left.median < right.median
}
