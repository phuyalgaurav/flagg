package games

import (
	"slices"
	"testing"
	"time"
)

func replies(ms uint16) Samples {
	return Samples{RTTMS: slices.Repeat([]uint16{ms}, 20)}
}

func TestChoosePathFromComparableSamples(t *testing.T) {
	now := time.Now()
	sg := Candidate{RelayID: "sg-01", ComparableTarget: "test-match"}
	india := Candidate{RelayID: "in-01", ComparableTarget: "test-match"}
	candidates := []Candidate{india, sg}
	measure := Measurement{
		ComparableTarget: "test-match", MeasuredAt: now, WindowMS: 5000,
		DeadlineMS: 225, PayloadBytes: 48,
		Direct: replies(74), Relays: map[string]Samples{"in-01": replies(31), "sg-01": replies(46)},
	}
	expect := func(wantMode, wantRelay string) {
		t.Helper()
		got, err := Select(now, candidates, measure)
		if err != nil || got.Mode != wantMode || (got.Candidate != nil && got.Candidate.RelayID != wantRelay) ||
			(wantRelay != "" && got.Candidate == nil) {
			t.Fatalf("decision = %+v, error = %v", got, err)
		}
	}
	expect("relay", "in-01")
	measure.Relays["in-01"].RTTMS[0] = 0
	expect("relay", "sg-01")

	fast := replies(31)
	fast.RTTMS[0], fast.RTTMS[1] = 160, 160
	measure.Relays["in-01"] = fast
	expect("relay", "sg-01")

	measure.Relays["in-01"] = replies(0)
	expect("relay", "sg-01")
	measure.Direct = replies(15)
	expect("direct", "")

	measure.Direct = replies(74)
	measure.ComparableTarget = "different-target"
	expect("direct", "")

	measure.ComparableTarget = "test-match"
	measure.MeasuredAt = now.Add(-time.Minute - time.Second)
	if _, err := Select(now, candidates, measure); err == nil {
		t.Fatal("stale measurement accepted")
	}
}

func TestRouteDecisionNeedsAbsoluteAndRelativeImprovement(t *testing.T) {
	now := time.Now()
	candidate := Candidate{RelayID: "sg-01", ComparableTarget: "test-match"}
	measure := Measurement{ComparableTarget: "test-match", MeasuredAt: now, WindowMS: 5000,
		DeadlineMS: 225, PayloadBytes: 48, Relays: map[string]Samples{}}
	for _, sample := range []struct {
		direct uint16
		relay  uint16
		want   string
	}{{20, 13, "direct"}, {100, 91, "direct"}, {100, 90, "relay"}} {
		measure.Direct = replies(sample.direct)
		measure.Relays["sg-01"] = replies(sample.relay)
		decision, err := Select(now, []Candidate{candidate}, measure)
		if err != nil || decision.Mode != sample.want {
			t.Errorf("%d -> %d: %+v %v", sample.direct, sample.relay, decision, err)
		}
	}
}
