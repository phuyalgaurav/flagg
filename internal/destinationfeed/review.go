package destinationfeed

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"time"

	"flagg.app/routing/internal/dataplane"
)

type reviewedObservation struct {
	Revision   string             `json:"revision"`
	Profile    string             `json:"profile"`
	CapturedAt time.Time          `json:"capturedAt"`
	VerifiedAt time.Time          `json:"verifiedAt"`
	ValidUntil time.Time          `json:"validUntil"`
	Evidence   string             `json:"evidence"`
	Targets    []dataplane.Target `json:"targets"`
}

func (c *Collector) reviewedTargets(profile string, now time.Time) (Entry, error) {
	if !name.MatchString(profile) {
		return Entry{}, errors.New("invalid reviewed capture profile")
	}
	directory, err := os.Lstat(c.reviews)
	if err != nil {
		return Entry{}, err
	}
	if !directory.IsDir() || directory.Mode().Perm()&0022 != 0 {
		return Entry{}, errors.New("review directory must be protected against writes by other users")
	}
	path := filepath.Join(c.reviews, profile+".json")
	info, err := os.Lstat(path)
	if err != nil {
		return Entry{}, err
	}
	if !info.Mode().IsRegular() || info.Mode().Perm()&0022 != 0 {
		return Entry{}, errors.New("reviewed observations must be protected regular files")
	}
	raw, err := ReadFile(path, 16*1024)
	if err != nil {
		return Entry{}, err
	}
	var review reviewedObservation
	if err := Decode(raw, &review); err != nil {
		return Entry{}, err
	}
	if review.Profile != profile || !name.MatchString(review.Revision) || strings.TrimSpace(review.Evidence) == "" ||
		len(review.Evidence) > 200 || review.CapturedAt.IsZero() || review.VerifiedAt.Before(review.CapturedAt) ||
		review.VerifiedAt.After(now) || !review.ValidUntil.After(now) ||
		review.ValidUntil.After(review.VerifiedAt.Add(7*24*time.Hour)) {
		return Entry{}, errors.New("reviewed observations are expired or lack valid evidence")
	}
	until := now.Add(MaxDNSFreshness)
	if review.ValidUntil.Before(until) {
		until = review.ValidUntil
	}
	return Entry{Revision: review.Revision, ObservedAt: now, FreshUntil: until, Targets: review.Targets}, nil
}
