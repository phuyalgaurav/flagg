package destinationfeed

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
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

const maxReviewSize = 16 * 1024

var reviewBearer = regexp.MustCompile(`^[A-Za-z0-9_-]{32,128}$`)

type ReviewAPI struct {
	origin *url.URL
	token  string
}

func LoadReviewAPI(origin, tokenFile string) (*ReviewAPI, error) {
	if origin == "" && tokenFile == "" {
		return nil, nil
	}
	endpoint, err := url.Parse(origin)
	if err != nil || endpoint.Scheme != "https" || endpoint.Hostname() == "" || endpoint.User != nil ||
		endpoint.RawQuery != "" || endpoint.ForceQuery || endpoint.Fragment != "" ||
		(endpoint.Path != "" && endpoint.Path != "/") {
		return nil, errors.New("expected a trusted HTTPS review API origin")
	}
	raw, err := ReadFile(tokenFile, 256)
	if err != nil {
		return nil, fmt.Errorf("read destination review credential: %w", err)
	}
	token := strings.TrimSpace(string(raw))
	if !reviewBearer.MatchString(token) {
		return nil, errors.New("invalid destination review credential")
	}
	return &ReviewAPI{origin: endpoint, token: token}, nil
}

func (c *Collector) reviewedTargets(ctx context.Context, profile string, now time.Time) (Entry, error) {
	if !name.MatchString(profile) {
		return Entry{}, errors.New("invalid reviewed capture profile")
	}
	var raw []byte
	var err error
	if c.ReviewAPI != nil {
		raw, err = c.fetchReviewedTargets(ctx, profile)
	} else {
		raw, err = c.readReviewedFile(profile)
	}
	if err != nil {
		return Entry{}, err
	}
	return decodeReview(raw, profile, now)
}

func (c *Collector) fetchReviewedTargets(ctx context.Context, profile string) ([]byte, error) {
	endpoint := c.ReviewAPI.origin.JoinPath("routing", "v1", "destinations", profile).String() + "/"
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, endpoint, nil)
	if err != nil {
		return nil, err
	}
	request.Header.Set("Authorization", "Bearer "+c.ReviewAPI.token)
	request.Header.Set("Accept", "application/json")
	client := *c.Client
	client.CheckRedirect = func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }
	response, err := client.Do(request)
	if err != nil {
		return nil, err
	}
	defer response.Body.Close()
	if response.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("destination review API returned HTTP %d", response.StatusCode)
	}
	raw, err := io.ReadAll(io.LimitReader(response.Body, maxReviewSize+1))
	if err != nil || len(raw) > maxReviewSize {
		return nil, errors.New("destination review API response exceeded its read limit or was unreadable")
	}
	return raw, nil
}

func (c *Collector) readReviewedFile(profile string) ([]byte, error) {
	directory, err := os.Lstat(c.reviews)
	if err != nil {
		return nil, err
	}
	if !directory.IsDir() || directory.Mode().Perm()&0022 != 0 {
		return nil, errors.New("review directory must be protected against writes by other users")
	}
	path := filepath.Join(c.reviews, profile+".json")
	info, err := os.Lstat(path)
	if err != nil {
		return nil, err
	}
	if !info.Mode().IsRegular() || info.Mode().Perm()&0022 != 0 {
		return nil, errors.New("reviewed observations must be protected regular files")
	}
	return ReadFile(path, maxReviewSize)
}

func decodeReview(raw []byte, profile string, now time.Time) (Entry, error) {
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
