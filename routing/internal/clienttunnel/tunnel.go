// Package clienttunnel opens a WireGuard peer in a private userspace network stack.
package clienttunnel

import (
	"crypto/ecdh"
	"encoding/base64"
	"errors"
	"fmt"
	"net/netip"
	"strings"

	"flagg.app/routing/internal/leases"
	"golang.zx2c4.com/wireguard/conn"
	"golang.zx2c4.com/wireguard/device"
	"golang.zx2c4.com/wireguard/tun/netstack"
)

func Open(private *ecdh.PrivateKey, grant leases.ClientGrant) (*device.Device, *netstack.Net, error) {
	tun, network, err := netstack.CreateNetTUN([]netip.Addr{grant.Address.Addr()}, nil, 1280)
	if err != nil {
		return nil, nil, err
	}
	wg := device.NewDevice(tun, conn.NewDefaultBind(), device.NewLogger(device.LogLevelSilent, ""))
	relayKey, err := base64.StdEncoding.DecodeString(grant.RelayKey)
	if err != nil || len(relayKey) != 32 || private == nil {
		wg.Close()
		return nil, nil, errors.New("invalid WireGuard key")
	}
	var config strings.Builder
	fmt.Fprintf(&config, "private_key=%x\npublic_key=%x\nendpoint=%s\n", private.Bytes(), relayKey, grant.Endpoint)
	addresses := map[netip.Addr]bool{}
	for _, target := range grant.Destinations {
		if !addresses[target.Address] {
			fmt.Fprintf(&config, "allowed_ip=%s/32\n", target.Address)
			addresses[target.Address] = true
		}
	}
	if err := wg.IpcSet(config.String()); err != nil {
		wg.Close()
		return nil, nil, errors.New("configure userspace tunnel failed")
	}
	if err := wg.Up(); err != nil {
		wg.Close()
		return nil, nil, errors.New("start userspace tunnel failed")
	}
	return wg, network, nil
}
