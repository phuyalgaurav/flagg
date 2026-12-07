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

func TestChoosePathRanksJitterAndAvailableCapacity(t *testing.T) {
	now := time.Now().UTC()
	stable, bouncy := replies(60), replies(60)
	for i := 0; i < len(bouncy.RTTMS); i += 2 {
		bouncy.RTTMS[i], bouncy.RTTMS[i+1] = 55, 65
	}
	stable.RTTMS[18], stable.RTTMS[19] = 65, 65
	candidates := []Candidate{
		{RelayID: "in-01", ComparableTarget: "match-target", Headroom: 10},
		{RelayID: "in-02", ComparableTarget: "match-target", Headroom: 3},
		{RelayID: "sg-01", ComparableTarget: "match-target", Headroom: 8},
	}
	measurement := Measurement{
		ComparableTarget: "match-target", MeasuredAt: now, WindowMS: 5000, DeadlineMS: 225, PayloadBytes: 48,
		Direct: replies(85), Relays: map[string]Samples{"in-01": bouncy, "in-02": stable, "sg-01": stable},
	}
	assertSelected := func(want string) {
		t.Helper()
		got, err := Select(now, candidates, measurement)
		if err != nil || got.Candidate == nil || got.Candidate.RelayID != want {
			t.Fatalf("decision = %+v, error = %v, want %s", got, err, want)
		}
	}
	assertSelected("sg-01")
	measurement.Relays["in-02"] = bouncy
	measurement.Relays["in-01"] = replies(40)
	assertSelected("in-01")
}

func TestSelectAcrossRoundsKeepsThePairedBaseline(t *testing.T) {
	now := time.Now().UTC()
	candidates := []Candidate{
		{RelayID: "in-01", ComparableTarget: "same-game"},
		{RelayID: "sg-01", ComparableTarget: "same-game"},
	}
	round := func(relay string, direct, via uint16) Measurement {
		return Measurement{
			ComparableTarget: "same-game", MeasuredAt: now, WindowMS: 5000, DeadlineMS: 225, PayloadBytes: 48,
			Direct: replies(direct), Relays: map[string]Samples{relay: replies(via)},
		}
	}
	initial := round("in-01", 90, 58)
	for _, tc := range []struct {
		direct, relay uint16
		want          string
		index         int
	}{
		{42, 38, "in-01", 0},
		{90, 38, "sg-01", 1},
		{42, 0, "in-01", 0},
	} {
		decision, err := Select(now, candidates, initial, round("sg-01", tc.direct, tc.relay))
		if err != nil || decision.Candidate == nil || decision.Candidate.RelayID != tc.want || decision.MeasurementIndex != tc.index {
			t.Fatalf("second round %d/%d chose %+v (err %v), want %s, round %d",
				tc.direct, tc.relay, decision, err, tc.want, tc.index+1)
		}
	}
}
