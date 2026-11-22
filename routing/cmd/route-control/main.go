package main

import (
	"context"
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
	"flagg.app/routing/internal/registry"
)

func run() error {
	migrate := flag.Bool("migrate", false, "initialize the routing schema and exit")
	public := flag.String("listen", "127.0.0.1:8081", "public API bind address")
	management := flag.String("management", "127.0.0.1:8082", "relay management bind address")
	inventory := flag.String("inventory", "nodes.local.json", "relay inventory JSON")
	approvalPath := flag.String("game-approvals", os.Getenv("FLAGG_GAME_APPROVAL_BUNDLE"), "signed game approval release")
	approvalKey := flag.String("game-approval-key", os.Getenv("FLAGG_GAME_APPROVAL_KEY_FILE"), "base64 Ed25519 verification key for game approvals")
	checkCatalog := flag.Bool("check-game-catalog", false, "validate the game catalog and approvals, then exit")
	flag.Parse()

	catalog, err := games.Load(*approvalPath, *approvalKey)
	if err != nil {
		return err
	}
	if *checkCatalog {
		log.Printf("game catalog %s contains %d games", catalog.Revision(), len(catalog.List()))
		return nil
	}

	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	dsn := os.Getenv("ROUTING_DATABASE_URL")
	if dsn == "" {
		return errors.New("set ROUTING_DATABASE_URL")
	}
	store, err := registry.Open(ctx, dsn)
	if err != nil {
		return errors.New("invalid routing database configuration")
	}
	defer store.Close()
	if *migrate {
		migrationContext, cancel := context.WithTimeout(ctx, 15*time.Second)
		defer cancel()
		return store.Migrate(migrationContext)
	}

	dev := os.Getenv("FLAGG_DEV") == "1"
	nodes, err := control.LoadInventory(*inventory, dev)
	if err != nil {
		return err
	}
	api := control.New(nodes, store, catalog)
	leaseToken := os.Getenv("FLAGG_LEASE_BROKER_TOKEN")
	leaseKey := os.Getenv("FLAGG_LEASE_KEY_FILE")
	leasePolicies := os.Getenv("FLAGG_RELAY_POLICY_DIR")
	if leaseToken != "" || leaseKey != "" || leasePolicies != "" {
		if err := api.ConfigureLeases(leaseToken, leaseKey, leasePolicies,
			os.Getenv("FLAGG_COMMERCE_ORIGIN"), os.Getenv("FLAGG_ROUTING_ACCESS_TOKEN"), dev, store); err != nil {
			return err
		}
		api.ConfigureAnalytics(store)
	}
	feedConfig := os.Getenv("FLAGG_DESTINATION_FEED_CONFIG")
	feedKey := os.Getenv("FLAGG_DESTINATION_FEED_KEY")
	if feedConfig != "" || feedKey != "" {
		if err := api.ConfigureDestinationFeed(feedConfig, feedKey, store); err != nil {
			return err
		}
	}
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
