package analytics

import (
	"testing"
	"time"
)

func TestReportSplitsRelayTimeByLocalDays(t *testing.T) {
	zone, err := time.LoadLocation("America/New_York")
	if err != nil {
		t.Fatal(err)
	}
	first := time.Date(2026, 3, 7, 0, 0, 0, 0, zone)
	midnight := first.AddDate(0, 0, 1)
	secondMidnight := first.AddDate(0, 0, 2)
	if elapsed := secondMidnight.Sub(midnight); elapsed != 23*time.Hour {
		t.Fatalf("expected DST change, got %s", elapsed)
	}
	session := Session{ID: "session", GameID: "valorant", GameName: "VALORANT"}
	report := Summarize([]Interval{
		{Session: session, Start: midnight.Add(-10 * time.Second), End: midnight.Add(15 * time.Second)},
		{Session: session, Start: secondMidnight.Add(-20 * time.Second), End: secondMidnight.Add(5 * time.Second)},
	}, first, secondMidnight.Add(time.Hour), 3)
	wantSeconds := []int64{10, 35, 5}
	for i, want := range wantSeconds {
		if report.Days[i].ForwardingSeconds != want {
			t.Fatalf("day %d: got %d, want %d seconds", i, report.Days[i].ForwardingSeconds, want)
		}
	}
	if report.Sessions != 1 || report.ForwardingSeconds != 50 || len(report.Games) != 1 ||
		report.Games[0].ForwardingSeconds != 50 || report.RecentSessions[0].Intervals != 2 ||
		report.Window.EndDateExclusive != "2026-03-10" {
		t.Fatalf("unexpected aggregation: %+v", report)
	}
}
