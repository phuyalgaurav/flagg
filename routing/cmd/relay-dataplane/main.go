//go:build linux

package main

import (
	"errors"
	"flag"
	"log"
	"os"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/destinationfeed"
)

func run() error {
	configPath := flag.String("policy", "/etc/flagg/relay-policy.json", "local relay policy file")
	statePath := flag.String("state", "/var/lib/flagg/relay", "private persistent sequence directory")
	feedPath := flag.String("feed-config", "", "optional permitted boundaries for managed game destinations")
	flag.Parse()
	if flag.NArg() == 0 {
		return errors.New("expected init, pull, grant, revoke-signed (signed commands on stdin), or revoke <peer address>")
	}
	config, err := dataplane.LoadConfig(*configPath)
	if err != nil {
		return err
	}
	switch {
	case flag.Arg(0) == "host-egress" && flag.NArg() == 4:
		var scopes []dataplane.EgressScope
		if *feedPath != "" {
			feed, err := destinationfeed.Load(*feedPath)
			if err != nil {
				return err
			}
			if feed.Node != config.Node || !config.ManagedPeers {
				return errors.New("destination network boundaries require the matching managed relay")
			}
			for profile, rule := range feed.Rules {
				if len(config.Profiles[profile]) == 0 {
					return errors.New("destination network boundary needs a configured relay profile")
				}
				for _, prefix := range rule.Prefixes {
					scopes = append(scopes, dataplane.EgressScope{Prefix: prefix, Protocol: rule.Protocol,
						MinPort: rule.MinPort, MaxPort: rule.MaxPort})
				}
			}
		}
		return dataplane.HostEgress(config, flag.Arg(1), flag.Arg(2), flag.Arg(3), scopes...)
	case flag.Arg(0) == "pull" && flag.NArg() == 1:
		return pull(config, *statePath)
	case flag.Arg(0) == "init" && flag.NArg() == 1:
		return dataplane.Init(config, *statePath)
	case flag.Arg(0) == "grant" && flag.NArg() == 1:
		return dataplane.Grant(config, *statePath, os.Stdin)
	case flag.Arg(0) == "revoke-signed" && flag.NArg() == 1:
		return dataplane.ApplySignedRevoke(config, *statePath, os.Stdin)
	case flag.Arg(0) == "revoke" && flag.NArg() == 2:
		return dataplane.Revoke(config, *statePath, flag.Arg(1))
	default:
		return errors.New("invalid relay dataplane command or arguments")
	}
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
