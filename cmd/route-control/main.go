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
	"flagg.app/routing/internal/httpserver"
	"flagg.app/routing/internal/registry"
)

func run() error {
	migrate := flag.Bool("migrate", false, "initialize the routing schema and exit")
	public := flag.String("listen", "127.0.0.1:8081", "public API bind address")
	management := flag.String("management", "127.0.0.1:8082", "relay management bind address")
	inventory := flag.String("inventory", "nodes.local.json", "relay inventory JSON")
	flag.Parse()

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

	nodes, err := control.LoadInventory(*inventory, os.Getenv("FLAGG_DEV") == "1")
	if err != nil {
		return err
	}
	api := control.New(nodes, store)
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
