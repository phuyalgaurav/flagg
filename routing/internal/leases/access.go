package leases

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/url"
	"strings"
	"time"
)

var ErrUnknownAccount = errors.New("account is inactive or unavailable")

type AccessClient struct {
	origin *url.URL
	token  string
	client *http.Client
}

// NewAccessClient connects the authority to the local Django commerce service.
func NewAccessClient(raw, token string) (*AccessClient, error) {
	origin, err := url.Parse(raw)
	if err != nil || origin.Scheme != "http" || origin.Hostname() != "127.0.0.1" || origin.Port() == "" ||
		(origin.Path != "" && origin.Path != "/") || origin.User != nil || origin.RawQuery != "" ||
		origin.Fragment != "" || strings.TrimSpace(token) != token || token == "" {
		return nil, errors.New("configure the Django loopback origin and dedicated routing access credential")
	}
	transport := http.DefaultTransport.(*http.Transport).Clone()
	transport.Proxy = nil
	return &AccessClient{origin: origin, token: token, client: &http.Client{
		Timeout: 2 * time.Second, Transport: transport,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}, nil
}

func (a *AccessClient) PaidUntil(ctx context.Context, accountID string) (*time.Time, error) {
	if !uuid.MatchString(accountID) {
		return nil, ErrUnknownAccount
	}
	endpoint := a.origin.JoinPath("internal", "routing", "v1", "access", accountID).String() + "/"
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, endpoint, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("Authorization", "Bearer "+a.token)
	res, err := a.client.Do(req)
	if err != nil {
		return nil, err
	}
	defer res.Body.Close()
	if res.StatusCode == http.StatusNotFound {
		return nil, ErrUnknownAccount
	}
	if res.StatusCode != http.StatusOK {
		return nil, errors.New("Django routing access request failed")
	}

	var body struct {
		PaidUntil json.RawMessage `json:"paidUntil"`
	}
	d := json.NewDecoder(io.LimitReader(res.Body, 1024))
	d.DisallowUnknownFields()
	if err := d.Decode(&body); err != nil || d.Decode(new(any)) != io.EOF || len(body.PaidUntil) == 0 {
		return nil, errors.New("invalid Django routing access response")
	}
	var expiry *time.Time
	if err := json.Unmarshal(body.PaidUntil, &expiry); err != nil {
		return nil, errors.New("invalid paid access expiry")
	}
	return expiry, nil
}
