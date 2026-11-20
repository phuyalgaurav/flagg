#!/usr/bin/env python3
"""Check Riot's publisher and region tags for an observed IPv4 destination."""

import argparse
import ipaddress
import json
from urllib.parse import urlencode
from urllib.request import urlopen

API = "https://stat.ripe.net/data/looking-glass/data.json"
RIOT_AS = "6507"
PURPOSE = {"valorant": "6507:8002", "league-of-legends": "6507:8001", "wild-rift": "6507:8003"}
REGION = {"asia": "6507:7300", "india": "6507:7500"}
MAX_BYTES = 4 * 1024 * 1024


def inspect(data, address, game, region):
    required = {PURPOSE[game], REGION[region]}
    by_prefix = {}
    for collector in data["rrcs"]:
        for peer in collector["peers"]:
            if str(peer.get("asn_origin")) != RIOT_AS or not required.issubset(peer.get("community", "").split()):
                continue
            prefix = ipaddress.ip_network(peer["prefix"])
            if address in prefix:
                by_prefix.setdefault(prefix, set()).add(collector["rrc"])
    return [
        {"prefix": str(prefix), "originAS": int(RIOT_AS), "communities": sorted(required),
         "collectors": sorted(collectors)}
        for prefix, collectors in sorted(by_prefix.items(), key=lambda item: item[0].prefixlen, reverse=True)
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("game", choices=PURPOSE)
    parser.add_argument("regionTag", choices=REGION, help="Riot's regional BGP label")
    parser.add_argument("address", type=ipaddress.IPv4Address)
    args = parser.parse_args()
    if not args.address.is_global or args.address.is_multicast:
        parser.error("enter a public unicast IPv4 address")
    query = urlencode({"resource": str(args.address)})
    try:
        with urlopen(f"{API}?{query}", timeout=10) as response:
            raw = response.read(MAX_BYTES + 1)
            if len(raw) > MAX_BYTES:
                raise ValueError("RIPE RIS response exceeds the input limit")
        data = json.loads(raw)["data"]
        result = inspect(data, args.address, args.game, args.regionTag)
    except (ValueError, OSError, KeyError, TypeError) as error:
        parser.exit(1, f"RIPE RIS lookup failed: {error}\n")
    print(json.dumps({
        "gameId": args.game, "riotRegionTag": args.regionTag, "address": str(args.address),
        "observedAt": data["latest_time"], "networkEvidence": result,
    }, indent=2))


if __name__ == "__main__":
    main()
