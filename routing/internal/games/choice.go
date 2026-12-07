package games

import (
	"errors"
	"math"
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
	jitter float64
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
	jitter := make([]uint16, 0, sent-1)
	for i := 1; i < sent; i++ {
		left, right := samples.RTTMS[i-1], samples.RTTMS[i]
		if left != 0 && right != 0 {
			jitter = append(jitter, max(left, right)-min(left, right))
		}
	}
	slices.Sort(replies)
	slices.Sort(jitter)
	n := len(replies)
	result := summary{sent: sent, lost: sent - n, jitter: math.Inf(1)}
	if n != 0 {
		result.median = median(replies)
		result.p95 = replies[(95*n+99)/100-1]
	}
	if len(jitter) > 0 {
		result.jitter = median(jitter)
	}
	return result, nil
}

func median(sorted []uint16) float64 {
	n := len(sorted)
	return (float64(sorted[(n-1)/2]) + float64(sorted[n/2])) / 2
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
	RelayLabel       string `json:"relayLabel,omitempty"`
	LocationLabel    string `json:"-"`
	Headroom         int    `json:"-"`
	ProfileID        string `json:"profileId"`
	PolicySHA256     string `json:"policySha256"`
	ComparableTarget string `json:"comparableTarget"`
	TrafficScope     string `json:"trafficScope,omitempty"`
}

type Decision struct {
	Mode             string     `json:"mode"`
	Reason           string     `json:"reason"`
	Candidate        *Candidate `json:"candidate,omitempty"`
	MeasurementIndex int        `json:"-"`
}

// Select compares advisory measurements only. The caller supplies candidates
// already allowed by the signed approval, requested game region and fresh relay readiness.
func Select(now time.Time, candidates []Candidate, measurements ...Measurement) (Decision, error) {
	result := Decision{Mode: "direct", Reason: "INSUFFICIENT_DIRECT_EVIDENCE"}
	var best summary
	for index, measurement := range measurements {
		direct, relays, err := summarizeMeasurement(now, measurement)
		if err != nil {
			return Decision{}, err
		}
		if direct.sent-direct.lost < minReplies {
			continue
		}
		if result.Reason == "INSUFFICIENT_DIRECT_EVIDENCE" {
			result.Reason = "NO_COMPARABLE_RELAY"
		}
		for _, candidate := range candidates {
			s, ok := relays[candidate.RelayID]
			if !ok || candidate.ComparableTarget != measurement.ComparableTarget || s.sent-s.lost < minReplies {
				continue
			}
			if result.Candidate == nil {
				result.Reason = "NO_MEASURED_IMPROVEMENT"
			}
			// Compare each candidate against the direct path from its own round.
			if s.lost > direct.lost || s.p95 > direct.p95 || direct.median-s.median < max(8, direct.median*.10) {
				continue
			}
			if result.Candidate == nil || better(s, best) ||
				(s == best && (candidate.Headroom > result.Candidate.Headroom ||
					candidate.Headroom == result.Candidate.Headroom && candidate.RelayID < result.Candidate.RelayID)) {
				result = Decision{Mode: "relay", Reason: "MEASURED_IMPROVEMENT", Candidate: &candidate, MeasurementIndex: index}
				best = s
			}
		}
	}
	return result, nil
}

func summarizeMeasurement(now time.Time, measurement Measurement) (summary, map[string]summary, error) {
	if !measurement.valid(now) {
		return summary{}, nil, errors.New("provide a fresh measurement window with a shared target, deadline and payload size")
	}
	direct, err := summarize(measurement.Direct, measurement.DeadlineMS)
	if err != nil {
		return summary{}, nil, err
	}
	relays := make(map[string]summary, len(measurement.Relays))
	for id, samples := range measurement.Relays {
		if !slug.MatchString(id) {
			return summary{}, nil, errors.New("invalid measured relay")
		}
		s, err := summarize(samples, measurement.DeadlineMS)
		if err != nil {
			return summary{}, nil, err
		}
		if s.sent != direct.sent {
			return summary{}, nil, errors.New("measure the same number of probes for each path")
		}
		relays[id] = s
	}
	return direct, relays, nil
}

func better(left, right summary) bool {
	if left.lost != right.lost {
		return left.lost < right.lost
	}
	if left.p95 != right.p95 {
		return left.p95 < right.p95
	}
	if left.jitter != right.jitter {
		return left.jitter < right.jitter
	}
	return left.median < right.median
}
