package main

import (
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"os"
	"os/user"
	"time"

	"flagg.app/routing/internal/control"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/registry"
	"flagg.app/routing/internal/relays"
)

func runRelayCommand(ctx context.Context, args []string) error {
	if len(args) == 0 {
		return errors.New("usage: route-control relays <list|register|stage|activate|drain|quarantine|retire|publish-approvals>")
	}
	command := args[0]
	flags := flag.NewFlagSet("relays "+command, flag.ContinueOnError)
	var inventory, id, deadline, approvalKey string
	var revision int64
	switch command {
	case "list":
	case "register", "stage":
		flags.StringVar(&inventory, "inventory", "", "inventory JSON with relay metadata and credential environment names")
		if command == "stage" {
			flags.StringVar(&deadline, "until", "", "bootstrap expiry in RFC 3339 format (up to 15 minutes)")
		}
	case "publish-approvals":
		flags.StringVar(&inventory, "bundle", "", "signed routing approval bundle")
		flags.StringVar(&approvalKey, "key", os.Getenv("FLAGG_GAME_APPROVAL_KEY_FILE"), "provisioned approval verification key")
		flags.Int64Var(&revision, "edition", -1, "expected approval edition (0 for first publication)")
	case "activate", "drain", "quarantine", "retire":
		flags.StringVar(&id, "id", "", "relay ID")
		flags.Int64Var(&revision, "revision", 0, "expected current relay revision")
		if command == "drain" {
			flags.StringVar(&deadline, "until", "", "drain deadline in RFC 3339 format")
		}
	default:
		return fmt.Errorf("unknown relay command %q", command)
	}
	if err := flags.Parse(args[1:]); err != nil {
		return err
	}
	if flags.NArg() != 0 {
		return errors.New("unexpected relay command arguments")
	}

	ctx, cancel := context.WithTimeout(ctx, 10*time.Second)
	defer cancel()
	store, err := openRegistry(ctx)
	if err != nil {
		return err
	}
	defer store.Close()
	if command == "list" {
		nodes, err := store.Relays(ctx)
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(nodes)
	}

	operator, err := user.Current()
	if err != nil {
		return fmt.Errorf("identify relay operator: %w", err)
	}
	if command == "publish-approvals" {
		if revision < 0 || inventory == "" || approvalKey == "" {
			return errors.New("publish-approvals requires -edition, -bundle and the provisioned verification key")
		}
		base, err := games.Load("", "")
		if err != nil {
			return err
		}
		key, err := games.ReadApprovalKey(approvalKey)
		if err != nil {
			return err
		}
		envelope, err := games.ReadApprovalEnvelope(inventory)
		if err != nil {
			return err
		}
		if _, err := base.WithApprovals(envelope, key, revision+1); err != nil {
			return err
		}
		return store.PublishApprovalRelease(ctx, revision, envelope, operator.Username)
	}
	if command == "register" || command == "stage" {
		if inventory == "" {
			return fmt.Errorf("%s requires -inventory", command)
		}
		nodes, err := control.LoadInventory(inventory, os.Getenv("FLAGG_DEV") == "1")
		if err != nil {
			return err
		}
		for _, key := range []string{"FLAGG_LEASE_BROKER_TOKEN", "FLAGG_ROUTING_ACCESS_TOKEN"} {
			if value := os.Getenv(key); value != "" {
				digest := sha256.Sum256([]byte(value))
				for _, node := range nodes {
					if node.HasCredential(digest) {
						return fmt.Errorf("relay credentials must be distinct from %s", key)
					}
				}
			}
		}
		if command == "stage" {
			until, err := time.Parse(time.RFC3339, deadline)
			if err != nil {
				return errors.New("stage requires -until in RFC 3339 format")
			}
			return store.StageRelays(ctx, nodes, until, operator.Username)
		}
		return store.RegisterRelays(ctx, nodes, operator.Username)
	}

	if !control.ApprovedID(id) || revision < 1 {
		return errors.New("relay state updates require -id and -revision")
	}
	var until *time.Time
	if command == "drain" {
		parsed, err := time.Parse(time.RFC3339, deadline)
		if err != nil {
			return errors.New("drain requires -until in RFC 3339 format")
		}
		until = &parsed
	}
	state := map[string]relays.State{
		"activate": relays.Serving, "drain": relays.Draining,
		"quarantine": relays.Quarantined, "retire": relays.Retired,
	}[command]
	return store.SetRelayState(ctx, id, revision, state, until, operator.Username)
}

func openRegistry(ctx context.Context) (*registry.Registry, error) {
	dsn := os.Getenv("ROUTING_DATABASE_URL")
	if dsn == "" {
		return nil, errors.New("set ROUTING_DATABASE_URL")
	}
	store, err := registry.Open(ctx, dsn)
	if err != nil {
		return nil, errors.New("invalid routing database configuration")
	}
	return store, nil
}
