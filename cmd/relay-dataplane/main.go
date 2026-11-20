//go:build linux

package main

import (
	"errors"
	"flag"
	"log"
	"os"

	"flagg.app/routing/internal/dataplane"
)

func run() error {
	configPath := flag.String("policy", "/etc/flagg/relay-policy.json", "local relay policy file")
	statePath := flag.String("state", "/var/lib/flagg/relay", "private persistent sequence directory")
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
		return dataplane.HostEgress(config, flag.Arg(1), flag.Arg(2), flag.Arg(3))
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
