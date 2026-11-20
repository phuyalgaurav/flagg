#!/usr/bin/env python3
"""Collect publisher-listed Steam Datagram Relay endpoints for review."""

import ipaddress
import json
from datetime import datetime, timezone
from urllib.request import Request, urlopen


TITLES = {"counter-strike-2": 730, "dota-2": 570, "destiny-2": 1085660, "apex-legends": 1172470}
POINTS_OF_PRESENCE = {"bom2": "in", "maa2": "in", "sgp": "sg"}
MAX_BYTES = 512 * 1024


def fetch(app_id):
    url = f"https://api.steampowered.com/ISteamApps/GetSDRConfig/v1?appid={app_id}"
    with urlopen(Request(url, headers={"Accept": "application/json"}), timeout=12) as response:
        payload = response.read(MAX_BYTES + 1)
        if len(payload) > MAX_BYTES or response.geturl() != url:
            raise ValueError(f"unexpected SDR response for app {app_id}")
    result = json.loads(payload)
    if result.get("success") is not True or type(result.get("revision")) is not int:
        raise ValueError(f"Valve did not return a current SDR config for app {app_id}")
    return url, result


def candidate_records(config):
    candidates = []
    for location, region in POINTS_OF_PRESENCE.items():
        pop = config["pops"].get(location)
        if pop is None or not 0 < len(pop.get("relays", [])) <= 64:
            raise ValueError(f"missing or unexpected relay list in {location}")
        for relay in pop["relays"]:
            address = ipaddress.IPv4Address(relay["ipv4"])
            start, end = relay["port_range"]
            if not address.is_global or type(start) is not int or type(end) is not int or not (
                1024 <= start <= end <= 65535 and end - start <= 255
            ):
                raise ValueError(f"unexpected UDP destination in {location}")
            candidates.append({"pop": location, "relayIngressRegion": region, "address": str(address),
                               "protocol": "udp", "portStart": start, "portEnd": end})
    return sorted(candidates, key=lambda item: (item["pop"], ipaddress.IPv4Address(item["address"]), item["portStart"]))


def main():
    entries = []
    for game_id, app_id in TITLES.items():
        source, config = fetch(app_id)
        entries.append({"gameId": game_id, "steamAppId": app_id, "source": source,
                        "sourceRevision": config["revision"], "destinations": candidate_records(config)})
    print(json.dumps({"capturedAt": datetime.now(timezone.utc).isoformat(timespec="seconds"),
                      "transport": "steam-sdr", "titles": entries}, indent=2))


if __name__ == "__main__":
    main()
