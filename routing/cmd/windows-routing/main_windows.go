//go:build windows && amd64

// windows-routing is the privileged service behind the Flagg Desktop pipe.
package main

import (
	"bytes"
	"context"
	"crypto/ecdh"
	"crypto/ed25519"
	"crypto/rand"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"log"
	"net"
	"net/netip"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"time"

	"flagg.app/routing/internal/clienttunnel"
	"flagg.app/routing/internal/comparison"
	"flagg.app/routing/internal/leases"
	"flagg.app/routing/internal/wingame"
	"github.com/Microsoft/go-winio"
	"golang.org/x/sys/windows"
	"golang.org/x/sys/windows/svc"
)

const (
	serviceName    = "FlaggRoutingService"
	pipePath       = `\\.\pipe\FlaggRoutingService`
	frameLimit     = 64 << 10
	serviceVersion = "0.1.0"
)

var requestID = regexp.MustCompile(`^[A-Za-z0-9_-]{1,128}$`)

type settings struct {
	OwnerSID     string            `json:"ownerSid"`
	AuthorityKey string            `json:"authorityKey"`
	Games        map[string]string `json:"games"`
}

type service struct {
	settings               settings
	authority              ed25519.PublicKey
	key                    *ecdh.PrivateKey
	peer                   string
	driver                 *wingame.Driver
	mu                     sync.Mutex
	session                *wingame.Bridge
	grant                  leases.ClientGrant
	epoch, sequence, fence uint64
	stateDir               string
	comparisonAttempt      string
	comparisonCanceled     string
	lastCompared           string
	lastComparisonSource   netip.Addr
	comparisonCancel       context.CancelFunc
}

type request struct {
	Protocol uint32          `json:"protocol"`
	ID       string          `json:"request_id"`
	Command  string          `json:"command"`
	Payload  json.RawMessage `json:"payload"`
}

type response struct {
	Protocol   uint32                   `json:"protocol"`
	ID         string                   `json:"request_id"`
	OK         bool                     `json:"ok"`
	Epoch      uint64                   `json:"service_epoch"`
	Sequence   uint64                   `json:"sequence"`
	Error      string                   `json:"error_code,omitempty"`
	Message    string                   `json:"message,omitempty"`
	State      state                    `json:"state"`
	Comparison *comparison.Measurements `json:"comparison_measurement,omitempty"`
}

type state struct {
	Installed       bool                    `json:"installed"`
	Running         bool                    `json:"running"`
	Healthy         bool                    `json:"driver_healthy"`
	Peer            string                  `json:"device_public_key"`
	Games           []string                `json:"relay_game_ids"`
	ProbeCapability string                  `json:"probe_capability"`
	Phase           string                  `json:"phase"`
	Session         string                  `json:"active_session_id,omitempty"`
	Game            string                  `json:"active_game_id,omitempty"`
	Relay           string                  `json:"active_relay_id,omitempty"`
	Acknowledged    bool                    `json:"relay_forwarding_acked"`
	Validated       bool                    `json:"data_plane_probe_ok"`
	Forwarded       uint64                  `json:"forwarded_packets"`
	Received        uint64                  `json:"received_packets"`
	Traffic         *wingame.TrafficDetails `json:"traffic_details,omitempty"`
	Version         string                  `json:"service_version"`
	Release         uint64                  `json:"release_sequence"`
	Floor           uint64                  `json:"rollback_floor_sequence"`
}

type sessionRequest struct {
	ID    string `json:"session_id"`
	Epoch uint64 `json:"expected_service_epoch"`
}

type startRequest struct {
	sessionRequest
	Game            string `json:"game_id"`
	Region          string `json:"game_region"`
	Relay           string `json:"relay_id"`
	Profile         string `json:"profile_id"`
	ProfileRevision uint64 `json:"game_profile_revision"`
	Lease           string `json:"lease"`
	Ack             bool   `json:"relay_forwarding_acked"`
	Probe           bool   `json:"data_plane_probe_ok"`
}

type renewRequest struct {
	sessionRequest
	Lease string `json:"client_grant"`
}

func decode(raw []byte, dst any) error {
	reader := json.NewDecoder(bytes.NewReader(raw))
	reader.DisallowUnknownFields()
	if err := reader.Decode(dst); err != nil {
		return err
	}
	if reader.Decode(new(any)) != io.EOF {
		return errors.New("expected one JSON object")
	}
	return nil
}

func readFrame(r io.Reader) ([]byte, error) {
	var header [4]byte
	if _, err := io.ReadFull(r, header[:]); err != nil {
		return nil, err
	}
	size := binary.LittleEndian.Uint32(header[:])
	if size == 0 || size > frameLimit {
		return nil, errors.New("invalid frame length")
	}
	payload := make([]byte, size)
	_, err := io.ReadFull(r, payload)
	return payload, err
}

func (s *service) stop() {
	if s.session != nil {
		s.session.Close()
		s.session = nil
		s.grant = leases.ClientGrant{}
	}
}

func (s *service) snapshot() state {
	current := state{ProbeCapability: comparison.Policy, Installed: true, Running: true, Healthy: true, Peer: s.peer,
		Phase: "Idle", Version: serviceVersion, Release: 1, Floor: 1}
	for game := range s.settings.Games {
		current.Games = append(current.Games, game)
	}
	if s.session != nil {
		current.Phase = "Starting"
		current.Session, current.Game, current.Relay = s.grant.SessionID, s.grant.GameID, s.grant.RelayID
		current.Forwarded, current.Received = s.session.Counts()
		details := s.session.TrafficDetails()
		current.Traffic = &details
		if s.session.Forwarding() {
			current.Validated, current.Acknowledged, current.Phase = true, true, "Connected"
		} else if current.Received > 0 {
			current.Phase = "Degraded"
		}
	}
	return current
}

func (s *service) recordSequence(sequence uint64) error {
	if sequence <= s.fence {
		return errors.New("grant sequence has already been used")
	}
	// Preserve the greatest accepted sequence before enabling any packet capture.
	pending := filepath.Join(s.stateDir, "lease-sequence.next")
	if err := os.WriteFile(pending, []byte(strconv.FormatUint(sequence, 10)), 0600); err != nil {
		return err
	}
	from, err := windows.UTF16PtrFromString(pending)
	if err != nil {
		return err
	}
	to, err := windows.UTF16PtrFromString(filepath.Join(s.stateDir, "lease-sequence"))
	if err != nil {
		return err
	}
	if err := windows.MoveFileEx(from, to, windows.MOVEFILE_REPLACE_EXISTING|windows.MOVEFILE_WRITE_THROUGH); err != nil {
		return err
	}
	s.fence = sequence
	return nil
}

func (s *service) apply(input request) (err error) {
	switch input.Command {
	case "get_state":
		var payload struct{}
		return decode(input.Payload, &payload)
	case "cancel_comparison":
		var payload struct {
			Attempt string `json:"attempt_id"`
		}
		if decode(input.Payload, &payload) != nil || !leases.ValidRequestID(payload.Attempt) {
			return errors.New("invalid comparison cancellation")
		}
		s.comparisonCanceled = payload.Attempt
		if s.comparisonAttempt == payload.Attempt {
			s.comparisonCancel()
		}
	case "start_session":
		var payload startRequest
		if decode(input.Payload, &payload) != nil || payload.Epoch != s.epoch || payload.Ack || payload.Probe {
			return errors.New("invalid start request or service epoch")
		}
		if s.session != nil || s.comparisonAttempt != "" {
			return errors.New("a Windows game tunnel or comparison is already active")
		}
		grant, err := leases.VerifyClientGrant(payload.Lease, s.authority, time.Now())
		if err != nil || grant.PeerKey != s.peer || grant.GameID != payload.Game || grant.GameRegion != payload.Region ||
			grant.RelayID != payload.Relay || grant.SessionID != payload.ID || grant.Profile != payload.Profile {
			return errors.New("the signed grant does not match this Windows device and route")
		}
		executable := s.settings.Games[grant.GameID]
		if executable == "" || wingame.VerifyScope(grant) != nil {
			return errors.New("the approved game executable is not configured")
		}
		if err := s.recordSequence(grant.Sequence); err != nil {
			return err
		}
		bridge, err := wingame.Start(s.driver, s.key, grant, executable, s.settings.OwnerSID)
		if err != nil {
			return err
		}
		s.grant, s.session = grant, bridge
	case "renew_session":
		var payload renewRequest
		if decode(input.Payload, &payload) != nil || payload.Epoch != s.epoch || s.session == nil || payload.ID != s.grant.SessionID {
			return errors.New("no matching Windows tunnel to renew")
		}
		grant, err := leases.VerifyClientGrant(payload.Lease, s.authority, time.Now())
		if err != nil || !wingame.Renews(s.grant, grant) {
			return errors.New("the signed renewal changed the active route")
		}
		if err := s.recordSequence(grant.Sequence); err != nil {
			return err
		}
		if err := s.session.Renew(grant); err != nil {
			return err
		}
		s.grant = grant
	case "stop_session", "recheck":
		var payload sessionRequest
		if decode(input.Payload, &payload) != nil || payload.Epoch != s.epoch ||
			(s.session != nil && payload.ID != s.grant.SessionID) {
			return errors.New("the request does not identify the active Windows tunnel")
		}
		if input.Command == "stop_session" {
			s.stop()
		}
	default:
		return errors.New("this service does not implement that command")
	}
	return nil
}

func (s *service) measure(input request) (*comparison.Measurements, error) {
	var body struct {
		Attempt string   `json:"attempt_id"`
		Round   int      `json:"round"`
		Probes  []string `json:"authorizations"`
	}
	if decode(input.Payload, &body) != nil || !leases.ValidRequestID(body.Attempt) ||
		body.Round < 1 || body.Round > comparison.MaxRounds {
		return nil, errors.New("invalid comparison request")
	}
	ctx, cancel := context.WithTimeout(context.Background(), comparison.AttemptTTL)
	defer cancel()
	s.mu.Lock()
	if s.comparisonCanceled == body.Attempt {
		s.mu.Unlock()
		return nil, context.Canceled
	}
	if s.session != nil || s.comparisonAttempt != "" {
		s.mu.Unlock()
		return nil, errors.New("the service already has an active route or comparison")
	}
	var priorSource netip.Addr
	if body.Round == 2 {
		if s.lastCompared != body.Attempt || !s.lastComparisonSource.IsValid() {
			s.mu.Unlock()
			return nil, errors.New("the initial comparison is unavailable")
		}
		priorSource = s.lastComparisonSource
	}
	s.comparisonAttempt, s.comparisonCancel = body.Attempt, cancel
	s.mu.Unlock()
	defer func() {
		s.mu.Lock()
		s.comparisonAttempt, s.comparisonCancel = "", nil
		s.mu.Unlock()
	}()
	measurement, err := clienttunnel.Measure(ctx, body.Attempt, body.Probes, s.key, s.authority, body.Round, priorSource)
	if err != nil {
		return nil, err
	}
	if measurement.Round == 1 {
		s.mu.Lock()
		s.lastCompared, s.lastComparisonSource = body.Attempt, measurement.Source
		s.mu.Unlock()
	}
	return &measurement, nil
}

func (s *service) handle(conn net.Conn) {
	defer conn.Close()
	_ = conn.SetDeadline(time.Now().Add(4 * time.Second))
	raw, err := readFrame(conn)
	var input request
	if err != nil || decode(raw, &input) != nil || input.Protocol != 1 || !requestID.MatchString(input.ID) {
		return
	}
	var measurements *comparison.Measurements
	if input.Command == "compare_routes" {
		_ = conn.SetDeadline(time.Now().Add(comparison.AttemptTTL + time.Second))
		measurements, err = s.measure(input)
	}
	s.mu.Lock()
	if s.session != nil && !s.session.Live() {
		s.stop()
	}
	if input.Command != "compare_routes" {
		err = s.apply(input)
	}
	s.sequence++
	reply := response{Protocol: 1, ID: input.ID, OK: err == nil, Epoch: s.epoch,
		Sequence: s.sequence, State: s.snapshot(), Comparison: measurements}
	s.mu.Unlock()
	if err != nil {
		reply.Error, reply.Message = "SERVICE_UNAVAILABLE", err.Error()
	}
	raw, err = json.Marshal(reply)
	if err == nil {
		_, _ = conn.Write(binary.LittleEndian.AppendUint32(nil, uint32(len(raw))))
		_, _ = conn.Write(raw)
	}
}

func (s *service) serve(ctx context.Context, listeners chan<- error) error {
	descriptor := "D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;" + s.settings.OwnerSID + ")"
	server, err := winio.ListenPipe(pipePath, &winio.PipeConfig{SecurityDescriptor: descriptor, InputBufferSize: frameLimit, OutputBufferSize: frameLimit})
	listeners <- err
	if err != nil {
		return err
	}
	defer server.Close()
	defer func() {
		s.mu.Lock()
		defer s.mu.Unlock()
		s.stop()
	}()
	go func() {
		ticker := time.NewTicker(100 * time.Millisecond)
		defer ticker.Stop()
		for {
			select {
			case <-ctx.Done():
				_ = server.Close()
				return
			case <-ticker.C:
				s.mu.Lock()
				if s.session != nil && !s.session.Live() {
					s.stop()
				}
				s.mu.Unlock()
			}
		}
	}()
	var handlers sync.WaitGroup
	defer handlers.Wait()
	inFlight := make(chan struct{}, 8)
	for {
		client, err := server.Accept()
		if err != nil {
			if ctx.Err() != nil {
				return nil
			}
			return err
		}
		select {
		case inFlight <- struct{}{}:
			handlers.Go(func() {
				defer func() { <-inFlight }()
				s.handle(client)
			})
		default:
			_ = client.Close()
		}
	}
}

func openService(directory string) (*service, error) {
	raw, err := os.ReadFile(filepath.Join(directory, "routing.json"))
	if err != nil {
		return nil, err
	}
	var config settings
	if len(raw) > 8*1024 || decode(raw, &config) != nil || len(config.Games) == 0 || len(config.Games) > len(wingame.GameExecutables) {
		return nil, errors.New("invalid Windows service installation configuration")
	}
	sid, err := windows.StringToSid(config.OwnerSID)
	if err != nil || !strings.HasPrefix(sid.String(), "S-1-5-21-") {
		return nil, errors.New("configure a single Windows account SID")
	}
	config.OwnerSID = sid.String()
	for game, path := range config.Games {
		expected := wingame.GameExecutables[game]
		if expected == "" || !filepath.IsAbs(path) || strings.HasPrefix(path, `\\`) || !strings.EqualFold(filepath.Base(path), expected) {
			return nil, fmt.Errorf("invalid configured game executable for %s", game)
		}
		canonical, err := filepath.EvalSymlinks(path)
		file, statErr := os.Stat(canonical)
		if err != nil || statErr != nil || !file.Mode().IsRegular() || !strings.EqualFold(filepath.Base(canonical), expected) {
			return nil, fmt.Errorf("could not verify the installed executable for %s", game)
		}
		config.Games[game] = canonical
	}
	authority, err := base64.StdEncoding.Strict().DecodeString(config.AuthorityKey)
	if err != nil || len(authority) != ed25519.PublicKeySize || bytes.Equal(authority, make([]byte, ed25519.PublicKeySize)) {
		return nil, errors.New("the trusted relay authority public key is invalid")
	}
	stateDir := filepath.Join(directory, "state")
	key, err := deviceKey(stateDir)
	if err != nil {
		return nil, err
	}
	var fence uint64
	if value, err := os.ReadFile(filepath.Join(stateDir, "lease-sequence")); err == nil {
		fence, err = strconv.ParseUint(string(value), 10, 64)
		if err != nil {
			return nil, errors.New("stored Windows lease sequence is invalid")
		}
	} else if !os.IsNotExist(err) {
		return nil, err
	}
	driver, err := wingame.OpenDriver(directory)
	if err != nil {
		return nil, err
	}
	var generation [6]byte
	rand.Read(generation[:])
	return &service{settings: config, authority: ed25519.PublicKey(authority), key: key,
		peer: base64.StdEncoding.EncodeToString(key.PublicKey().Bytes()), driver: driver,
		stateDir: stateDir, fence: fence, epoch: binary.LittleEndian.Uint64(append(generation[:], 0, 0)) + 1}, nil
}

type serviceHandler struct{ directory string }

func (handler serviceHandler) Execute(_ []string, changes <-chan svc.ChangeRequest, status chan<- svc.Status) (bool, uint32) {
	status <- svc.Status{State: svc.StartPending}
	s, err := openService(handler.directory)
	if err != nil {
		log.Print(err)
		return true, 1
	}
	defer s.driver.Close()
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	ready, done := make(chan error, 1), make(chan error, 1)
	go func() { done <- s.serve(ctx, ready) }()
	if err := <-ready; err != nil {
		log.Print(err)
		return true, 2
	}
	running := svc.Status{State: svc.Running, Accepts: svc.AcceptStop | svc.AcceptShutdown}
	status <- running
	for {
		select {
		case err := <-done:
			if err != nil {
				log.Print(err)
				return true, 3
			}
			return false, 0
		case change := <-changes:
			switch change.Cmd {
			case svc.Interrogate:
				status <- running
			case svc.Stop, svc.Shutdown:
				status <- svc.Status{State: svc.StopPending}
				cancel()
				<-done
				return false, 0
			}
		}
	}
}

func main() {
	checkDriver := flag.Bool("check-driver", false, "verify and load the signed WinDivert driver beside this executable")
	flag.Parse()
	executable, err := os.Executable()
	if err != nil {
		log.Fatal(err)
	}
	directory := filepath.Dir(executable)
	if *checkDriver {
		driver, err := wingame.OpenDriver(directory)
		if err != nil {
			log.Fatal(err)
		}
		driver.Close()
		fmt.Println("Signed WinDivert driver loaded.")
		return
	}
	if err := svc.Run(serviceName, serviceHandler{directory: directory}); err != nil {
		log.Fatal(err)
	}
}
