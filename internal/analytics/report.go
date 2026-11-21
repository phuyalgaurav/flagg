package analytics

import (
	"cmp"
	"slices"
	"time"
)

const RecentLimit = 12

type Window struct {
	Days             int    `json:"days"`
	Zone             string `json:"zone"`
	StartDate        string `json:"startDate"`
	EndDateExclusive string `json:"endDateExclusive"`
}

type Day struct {
	Date              string `json:"date"`
	ForwardingSeconds int64  `json:"forwardingSeconds"`
}

type Session struct {
	ID                string    `json:"id"`
	GameID            string    `json:"gameId"`
	GameName          string    `json:"gameName"`
	Platform          string    `json:"platform"`
	GameRegion        string    `json:"gameRegion"`
	RelayID           string    `json:"relayId"`
	RelayLabel        string    `json:"relayLabel"`
	FirstConfirmedAt  time.Time `json:"firstConfirmedAt"`
	LastConfirmedAt   time.Time `json:"lastConfirmedAt"`
	ForwardingSeconds int64     `json:"forwardingSeconds"`
	Intervals         int       `json:"intervals"`
}

type Game struct {
	ID                string `json:"id"`
	Name              string `json:"name"`
	Sessions          int    `json:"sessions"`
	ForwardingSeconds int64  `json:"forwardingSeconds"`
}

type Interval struct {
	Session
	Start time.Time
	End   time.Time
}

type Report struct {
	SchemaVersion     int       `json:"schemaVersion"`
	Source            string    `json:"source"`
	GeneratedAt       time.Time `json:"generatedAt"`
	Window            Window    `json:"window"`
	ForwardingSeconds int64     `json:"forwardingSeconds"`
	Sessions          int       `json:"sessions"`
	Days              []Day     `json:"days"`
	Games             []Game    `json:"games"`
	RecentSessions    []Session `json:"recentSessions"`
}

func StartOfDay(at time.Time, zone *time.Location) time.Time {
	y, m, d := at.In(zone).Date()
	return time.Date(y, m, d, 0, 0, 0, 0, zone)
}

// Summarize expects nonoverlapping intervals per session, already bounded by the
// request window and by each relay receipt's permit deadline.
func Summarize(intervals []Interval, start, now time.Time, days int) Report {
	end := start.AddDate(0, 0, days)
	report := Report{
		SchemaVersion: 1, Source: "relay_acknowledged_permit", GeneratedAt: now.UTC(),
		Window: Window{days, start.Location().String(), start.Format(time.DateOnly), end.Format(time.DateOnly)},
		Days:   make([]Day, days), Games: []Game{}, RecentSessions: []Session{},
	}
	dayBounds := make([]time.Time, days+1)
	for i := range dayBounds {
		dayBounds[i] = start.AddDate(0, 0, i)
		if i < days {
			report.Days[i].Date = dayBounds[i].Format(time.DateOnly)
		}
	}

	type sessionSummary struct {
		Session
		covered time.Duration
	}
	sessions := make(map[string]*sessionSummary)
	daily := make([]time.Duration, days)
	for _, interval := range intervals {
		session := sessions[interval.ID]
		if session == nil {
			session = &sessionSummary{Session: interval.Session}
			session.FirstConfirmedAt, session.LastConfirmedAt = interval.Start, interval.End
			sessions[interval.ID] = session
		}
		if interval.Start.Before(session.FirstConfirmedAt) {
			session.FirstConfirmedAt = interval.Start
		}
		if interval.End.After(session.LastConfirmedAt) {
			session.LastConfirmedAt = interval.End
		}
		session.covered += interval.End.Sub(interval.Start)
		session.Intervals++
		day := StartOfDay(interval.Start, start.Location())
		i, _ := slices.BinarySearchFunc(dayBounds, day, time.Time.Compare)
		from := interval.Start
		for i < days && from.Before(interval.End) {
			until := interval.End
			if dayBounds[i+1].Before(until) {
				until = dayBounds[i+1]
			}
			daily[i] += until.Sub(from)
			from = until
			i++
		}
	}

	gameTotals := make(map[string]*Game)
	for _, entry := range sessions {
		entry.ForwardingSeconds = int64(entry.covered / time.Second)
		report.ForwardingSeconds += entry.ForwardingSeconds
		report.RecentSessions = append(report.RecentSessions, entry.Session)
		game := gameTotals[entry.GameID]
		if game == nil {
			game = &Game{ID: entry.GameID, Name: entry.GameName}
			gameTotals[entry.GameID] = game
		}
		game.Sessions++
		game.ForwardingSeconds += entry.ForwardingSeconds
	}
	for i, duration := range daily {
		report.Days[i].ForwardingSeconds = int64(duration / time.Second)
	}
	for _, game := range gameTotals {
		report.Games = append(report.Games, *game)
	}
	slices.SortFunc(report.Games, func(a, b Game) int {
		return cmp.Or(cmp.Compare(b.ForwardingSeconds, a.ForwardingSeconds), cmp.Compare(a.ID, b.ID))
	})
	slices.SortFunc(report.RecentSessions, func(a, b Session) int {
		return cmp.Or(b.LastConfirmedAt.Compare(a.LastConfirmedAt), cmp.Compare(a.ID, b.ID))
	})
	report.Sessions = len(report.RecentSessions)
	if report.Sessions > RecentLimit {
		report.RecentSessions = report.RecentSessions[:RecentLimit]
	}
	return report
}
