package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"flagg.app/routing/internal/control"
	"flagg.app/routing/internal/httpserver"
)

func heartbeat(ctx context.Context, client *http.Client, endpoint, token string) error {
	request, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, nil)
	if err != nil {
		return err
	}
	request.Header.Set("Authorization", "Bearer "+token)
	response, err := client.Do(request)
	if err != nil {
		return err
	}
	defer response.Body.Close()
	if response.StatusCode != http.StatusNoContent {
		return fmt.Errorf("management API returned %d", response.StatusCode)
	}
	return nil
}

func run() error {
	listen := flag.String("listen", "127.0.0.1:8083", "probe bind address")
	flag.Parse()
	id, token := os.Getenv("RELAY_NODE_ID"), os.Getenv("RELAY_TOKEN")
	if !control.ApprovedID(id) || !control.ValidToken(token) {
		return errors.New("set RELAY_NODE_ID and a 32–128 character URL-safe RELAY_TOKEN")
	}
	origin, err := control.ValidateURL(os.Getenv("ROUTING_MANAGEMENT_ORIGIN"), os.Getenv("FLAGG_DEV") == "1")
	if err != nil {
		return err
	}
	if origin.Path != "" && origin.Path != "/" {
		return errors.New("routing management requires an origin")
	}
	endpoint := origin.JoinPath("internal", "v1", "nodes", id, "heartbeat").String()

	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	probe := http.NewServeMux()
	probe.HandleFunc("GET /healthz", httpserver.Health)
	probe.HandleFunc("GET /v1/probe", func(w http.ResponseWriter, r *http.Request) {
		httpserver.JSON(w, http.StatusOK, map[string]string{"nodeId": id})
	})
	listener, err := httpserver.Bind(*listen, probe)
	if err != nil {
		return err
	}
	defer listener.Close()
	listener.Start(stop)
	log.Printf("relay %s probe listening on %s", id, *listen)

	client := &http.Client{
		Timeout: 3 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error {
			return http.ErrUseLastResponse
		},
	}
	ticker := time.NewTicker(5 * time.Second)
	defer ticker.Stop()
	for {
		if err := heartbeat(ctx, client, endpoint, token); err != nil && ctx.Err() == nil {
			log.Printf("heartbeat failed: %v", err)
		}
		select {
		case <-ctx.Done():
			return nil
		case <-ticker.C:
		}
	}
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
