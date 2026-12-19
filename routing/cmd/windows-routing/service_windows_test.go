//go:build windows && amd64

package main

import (
	"context"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"os"
	"slices"
	"testing"
	"time"

	"flagg.app/routing/internal/comparison"
	"github.com/Microsoft/go-winio"
)

func TestInstalledServicePipeRejectsUnsignedGrant(t *testing.T) {
	if os.Getenv("FLAGG_TEST_INSTALLED_WINDOWS_SERVICE") == "" {
		t.Skip("run after installing the qualification service")
	}
	call := func(command string, payload any) response {
		t.Helper()
		ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
		defer cancel()
		pipe, err := winio.DialPipeContext(ctx, pipePath)
		if err != nil {
			t.Fatal(err)
		}
		defer pipe.Close()
		_ = pipe.SetDeadline(time.Now().Add(5 * time.Second))
		input, err := json.Marshal(map[string]any{
			"protocol": 1, "request_id": "qualification", "command": command, "payload": payload,
		})
		if err != nil {
			t.Fatal(err)
		}
		if _, err := pipe.Write(append(binary.LittleEndian.AppendUint32(nil, uint32(len(input))), input...)); err != nil {
			t.Fatal(err)
		}
		output, err := readFrame(pipe)
		if err != nil {
			t.Fatal(err)
		}
		var reply response
		if err := decode(output, &reply); err != nil {
			t.Fatal(err)
		}
		if reply.ID != "qualification" || reply.Protocol != 1 || reply.Epoch == 0 {
			t.Fatal("unexpected Windows routing envelope")
		}
		return reply
	}
	idle := call("get_state", struct{}{})
	key, err := base64.StdEncoding.DecodeString(idle.State.Peer)
	if err != nil || len(key) != 32 || !idle.OK || !idle.State.Installed || !idle.State.Running ||
		!idle.State.Healthy || idle.State.Phase != "Idle" || idle.State.ProbeCapability != comparison.Policy || !slices.Contains(idle.State.Games, "counter-strike-2") {
		t.Fatal("installed Windows routing service did not report a ready device")
	}
	rejected := call("start_session", startRequest{
		sessionRequest: sessionRequest{ID: "cc0922f9-82f8-4cb5-8a44-80cb07dbc421", Epoch: idle.Epoch},
		Game:           "counter-strike-2", Region: "in", Relay: "test-relay", Profile: "steam-sdr", Lease: "unsigned",
	})
	if rejected.OK || rejected.State.Session != "" || rejected.State.Acknowledged ||
		rejected.State.Validated || rejected.Epoch != idle.Epoch || rejected.Sequence <= idle.Sequence {
		t.Fatal("an unsigned grant armed the Windows game bridge")
	}
	for _, round := range []int{1, 2} {
		probe := call("compare_routes", map[string]any{
			"attempt_id": "cc0922f9-82f8-4cb5-8a44-80cb07dbc421",
			"round":      round, "authorizations": []string{"unsigned", "unsigned"},
		})
		if probe.OK || probe.Comparison != nil || probe.State.Session != "" ||
			probe.Epoch != idle.Epoch || probe.Sequence <= rejected.Sequence {
			t.Fatalf("comparison round %d accepted unsigned measurement authorizations", round)
		}
	}
}
