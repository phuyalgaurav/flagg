package main

import (
	"context"
	"crypto/ed25519"
	"errors"
	"flag"
	"log"
	"os"
	"os/signal"
	"syscall"
	"time"

	"flagg.app/routing/internal/control"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/httpserver"
)

func run() error {
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	if len(os.Args) > 1 && os.Args[1] == "relays" {
		return runRelayCommand(ctx, os.Args[2:])
	}

	migrate := flag.Bool("migrate", false, "initialize the routing schema and exit")
	public := flag.String("listen", "127.0.0.1:8081", "public API bind address")
	management := flag.String("management", "127.0.0.1:8082", "relay management bind address")
	inventory := flag.String("inventory", "nodes.local.json", "legacy relay inventory JSON")
	liveInventory := flag.Bool("relay-registry", false, "read relay inventory from PostgreSQL")
	approvalPath := flag.String("game-approvals", os.Getenv("FLAGG_GAME_APPROVAL_BUNDLE"), "signed game approval release")
	approvalKey := flag.String("game-approval-key", os.Getenv("FLAGG_GAME_APPROVAL_KEY_FILE"), "base64 Ed25519 verification key for game approvals")
	checkCatalog := flag.Bool("check-game-catalog", false, "validate the game catalog and approvals, then exit")
	flag.Parse()

	var verificationKey ed25519.PublicKey
	var err error
	path, keyPath := *approvalPath, *approvalKey
	if *liveInventory && !*checkCatalog {
		if path != "" {
			return errors.New("publish the signed bundle with 'relays publish-approvals' when using -relay-registry")
		}
		if keyPath != "" {
			verificationKey, err = games.ReadApprovalKey(keyPath)
			if err != nil {
				return err
			}
		}
		path, keyPath = "", ""
	}
	catalog, err := games.Load(path, keyPath)
	if err != nil {
		return err
	}
	if *checkCatalog {
		log.Printf("game catalog %s contains %d games", catalog.Revision(), len(catalog.List()))
		return nil
	}

	store, err := openRegistry(ctx)
	if err != nil {
		return err
	}
	defer store.Close()
	if *migrate {
		migrationContext, cancel := context.WithTimeout(ctx, 15*time.Second)
		defer cancel()
		return store.Migrate(migrationContext)
	}

	dev := os.Getenv("FLAGG_DEV") == "1"
	var nodes []control.Node
	if !*liveInventory {
		nodes, err = control.LoadInventory(*inventory, dev)
		if err != nil {
			return err
		}
	}
	api := control.New(nodes, store, catalog)
	if *liveInventory {
		api.UseRelayRegistry(store)
		if verificationKey != nil {
			api.UseApprovalRegistry(liveApprovals(store, catalog, verificationKey))
		}
	}
	startup, cancel := context.WithTimeout(ctx, 5*time.Second)
	defer cancel()
	leaseToken := os.Getenv("FLAGG_LEASE_BROKER_TOKEN")
	leaseKey := os.Getenv("FLAGG_LEASE_KEY_FILE")
	leasePolicies := os.Getenv("FLAGG_RELAY_POLICY_DIR")
	if leaseToken != "" || leaseKey != "" || leasePolicies != "" {
		if err := api.ConfigureLeases(startup, leaseToken, leaseKey, leasePolicies,
			os.Getenv("FLAGG_COMMERCE_ORIGIN"), os.Getenv("FLAGG_ROUTING_ACCESS_TOKEN"), dev, store); err != nil {
			return err
		}
		api.ConfigureAnalytics(store)
	}
	if comparisonKey := os.Getenv("FLAGG_COMPARISON_PROBE_KEY"); comparisonKey != "" {
		if err := api.ConfigureComparison(comparisonKey, store); err != nil {
			return err
		}
	}
	feedConfig := os.Getenv("FLAGG_DESTINATION_FEED_CONFIG")
	feedKey := os.Getenv("FLAGG_DESTINATION_FEED_KEY")
	if feedConfig != "" || feedKey != "" {
		if err := api.ConfigureDestinationFeed(startup, feedConfig, feedKey, store); err != nil {
			return err
		}
	}
	cancel()
	publicListener, err := httpserver.Bind(*public, api.Public())
	if err != nil {
		return err
	}
	defer publicListener.Close()
	publicListener.Start(stop)
	managementListener, err := httpserver.Bind(*management, api.Management())
	if err != nil {
		return err
	}
	defer managementListener.Close()
	managementListener.Start(stop)
	log.Printf("routing API listening on %s, management on %s", *public, *management)
	<-ctx.Done()
	return nil
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
