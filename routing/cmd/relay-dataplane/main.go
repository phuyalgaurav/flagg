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
		return errors.New("expected check-policy, init, pull, grant, revoke-signed, or revoke <peer address>")
	}
	config, err := dataplane.LoadConfig(*configPath)
	if err != nil {
		return err
	}
	switch {
	case flag.Arg(0) == "check-policy" && flag.NArg() == 1:
		if *feedPath != "" {
			feed, err := loadDestinationFeed(*feedPath, config)
			if err != nil {
				return err
			}
			for profile, rule := range feed.Rules {
				targets := config.Profiles[profile]
				if rule.ReviewedCapture != "" {
					if err := rule.ValidateTargets(targets); err != nil {
						return err
					}
				}
			}
		}
		log.Printf("valid relay policy %s (%s)", config.Node, config.Digest)
		return nil
	case flag.Arg(0) == "host-egress" && flag.NArg() == 4:
		var scopes []dataplane.EgressScope
		if *feedPath != "" {
			feed, err := loadDestinationFeed(*feedPath, config)
			if err != nil {
				return err
			}
			for _, rule := range feed.Rules {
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

func loadDestinationFeed(path string, policy dataplane.Config) (destinationfeed.Config, error) {
	feed, err := destinationfeed.Load(path)
	if err != nil {
		return feed, err
	}
	if feed.Node != policy.Node || !policy.ManagedPeers {
		return feed, errors.New("destination network boundaries require the matching managed relay")
	}
	for profile := range feed.Rules {
		if len(policy.Profiles[profile]) == 0 {
			return feed, errors.New("destination network boundary needs a configured relay profile")
		}
	}
	return feed, nil
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}
