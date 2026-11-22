package destinationfeed

import (
	"bytes"
	"crypto/ed25519"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"
)

const LeasePinTime = 8 * time.Hour

type Snapshot struct {
	Node       string           `json:"node"`
	ObservedAt time.Time        `json:"observedAt"`
	Profiles   map[string]Entry `json:"profiles"`
}

func ReadKey(path string) ([]byte, error) {
	raw, err := ReadFile(path, 256)
	if err != nil {
		return nil, err
	}
	key, err := base64.StdEncoding.Strict().DecodeString(strings.TrimSpace(string(raw)))
	if err != nil || len(key) != ed25519.SeedSize || bytes.Equal(key, make([]byte, ed25519.SeedSize)) {
		return nil, errors.New("expected a nonzero base64 Ed25519 key")
	}
	return key, nil
}

func ReadSigner(path string) (ed25519.PrivateKey, error) {
	info, err := os.Stat(path)
	if err != nil {
		return nil, err
	}
	if !info.Mode().IsRegular() || (info.Mode().Perm()&0077 != 0 && !systemdCredential(path, info)) {
		return nil, errors.New("collector seed must be private")
	}
	seed, err := ReadKey(path)
	if err != nil {
		return nil, err
	}
	return ed25519.NewKeyFromSeed(seed), nil
}

func systemdCredential(path string, file os.FileInfo) bool {
	directory := os.Getenv("CREDENTIALS_DIRECTORY")
	if !filepath.IsAbs(directory) || filepath.Dir(filepath.Clean(path)) != filepath.Clean(directory) ||
		file.Mode().Perm()&0027 != 0 {
		return false
	}
	info, err := os.Stat(directory)
	return err == nil && info.IsDir() && info.Mode().Perm()&0027 == 0
}

func Sign(snapshot Snapshot, key ed25519.PrivateKey) ([]byte, error) {
	raw, err := json.Marshal(snapshot)
	if err != nil {
		return nil, err
	}
	encoding := base64.RawURLEncoding
	return []byte(encoding.EncodeToString(raw) + "." + encoding.EncodeToString(ed25519.Sign(key, raw))), nil
}

func Verify(envelope []byte, key ed25519.PublicKey, config Config, now time.Time) (Snapshot, error) {
	if len(envelope) > MaxDocumentSize || len(key) != ed25519.PublicKeySize {
		return Snapshot{}, errors.New("invalid destination snapshot envelope")
	}
	payload, sigText, ok := bytes.Cut(bytes.TrimSpace(envelope), []byte("."))
	if !ok {
		return Snapshot{}, errors.New("missing snapshot signature")
	}
	encoding := base64.RawURLEncoding.Strict()
	raw, err := encoding.DecodeString(string(payload))
	if err != nil {
		return Snapshot{}, errors.New("invalid destination snapshot payload")
	}
	sig, err := encoding.DecodeString(string(sigText))
	if err != nil || !ed25519.Verify(key, raw, sig) {
		return Snapshot{}, errors.New("invalid destination snapshot signature")
	}
	var snapshot Snapshot
	if err := Decode(raw, &snapshot); err != nil {
		return Snapshot{}, err
	}
	if snapshot.Node != config.Node || snapshot.ObservedAt.IsZero() ||
		snapshot.ObservedAt.After(now.Add(20*time.Second)) || len(snapshot.Profiles) > len(config.Rules) {
		return Snapshot{}, errors.New("snapshot does not match relay or timestamp")
	}
	for profile, entry := range snapshot.Profiles {
		rule, ok := config.Rules[profile]
		if !ok || entry.ObservedAt.IsZero() || entry.ObservedAt.After(snapshot.ObservedAt) ||
			!entry.FreshUntil.After(entry.ObservedAt) || len(entry.Revision) == 0 || len(entry.Revision) > 255 {
			return Snapshot{}, fmt.Errorf("invalid source metadata for %s", profile)
		}
		freshness := MaxDNSFreshness
		if rule.AppID != 0 {
			freshness = ValveFreshness
		}
		if entry.FreshUntil.After(entry.ObservedAt.Add(freshness)) {
			return Snapshot{}, fmt.Errorf("freshness exceeds source limit for %s", profile)
		}
		if err := rule.ValidateTargets(entry.Targets); err != nil {
			return Snapshot{}, fmt.Errorf("profile %s: %w", profile, err)
		}
	}
	return snapshot, nil
}
