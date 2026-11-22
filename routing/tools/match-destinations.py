#!/usr/bin/env python3
"""Summarize gameplay destination candidates from isolated QA captures."""

import argparse
import csv
import hashlib
import ipaddress
import json
import math
from collections import defaultdict
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path, PureWindowsPath
from xml.etree import ElementTree


MAX_CAPTURE_BYTES = 64 * 1024 * 1024
MAX_EVENT_BYTES = 16 * 1024 * 1024
MIN_PACKETS = 12
MIN_SECONDS = 8
COMMON_PORTS = {53, 80, 123, 443, 853, 3478, 5349}
CATALOG = Path(__file__).resolve().parents[1] / "internal/games/catalog.json"


@dataclass
class Flow:
    sent: int = 0
    received: int = 0
    first: float = math.inf
    last: float = -math.inf

    def observe(self, timestamp, outbound):
        self.sent += int(outbound)
        self.received += int(not outbound)
        self.first = min(self.first, timestamp)
        self.last = max(self.last, timestamp)

    def sustained(self):
        return min(self.sent, self.received) >= MIN_PACKETS and self.last - self.first >= MIN_SECONDS


def capture_path(directory, name, limit):
    path = (directory / name).resolve()
    if not path.is_relative_to(directory) or not path.is_file() or path.stat().st_size > limit:
        raise ValueError(f"expected a bounded capture file inside the manifest directory: {name}")
    return path


def process_connections(path, process_name, device):
    result = set()
    for event in ElementTree.parse(path).getroot().iter():
        if event.tag.rsplit("}", 1)[-1] != "Event":
            continue
        event_ids = event.findall("./{*}System/{*}EventID")
        if not event_ids or event_ids[0].text != "5156":
            continue
        fields = {item.get("Name"): item.text for item in event.findall("./{*}EventData/{*}Data")}
        executable = PureWindowsPath(fields.get("Application") or "").name.casefold()
        if (executable == process_name.casefold() and fields.get("SourceAddress") == device
                and fields.get("Protocol") in {"6", "17"}):
            result.add((fields["DestAddress"], "udp" if fields["Protocol"] == "17" else "tcp",
                        int(fields["DestPort"]), int(fields["SourcePort"])))
    if not result:
        raise ValueError(f"no outbound connection audit for {process_name}")
    return result


def classify_row(row, device):
    timestamp, src, dst, udp_src, udp_dst, tcp_src, tcp_dst = row
    if src == device:
        remote, outbound = dst, True
    elif dst == device:
        remote, outbound = src, False
    else:
        return None
    protocol = "udp" if udp_src and udp_dst else "tcp"
    ports = (udp_src, udp_dst) if protocol == "udp" else (tcp_src, tcp_dst)
    if not all(ports):
        return None
    source_port, destination_port = map(int, ports)
    remote_port, local_port = (destination_port, source_port) if outbound else (source_port, destination_port)
    address = ipaddress.IPv4Address(remote)
    value = float(timestamp)
    if not math.isfinite(value) or not address.is_global or address.is_multicast or not 0 < remote_port < 65536:
        return None
    return (str(address), protocol, remote_port), local_port, value, outbound


def window(raw):
    if len(raw) != 2 or not all(isinstance(x, (int, float)) and math.isfinite(x) for x in raw):
        raise ValueError("each match needs two finite time bounds")
    start, end = raw
    if start < 0 or end - start < MIN_SECONDS:
        raise ValueError("capture windows need at least eight seconds")
    return start, end


def summarize_match(directory, match, process):
    device = str(ipaddress.IPv4Address(match["deviceIp"]))
    start_lobby, end_lobby = window(match["lobby"])
    start_game, end_game = window(match["gameplay"])
    if end_lobby > start_game:
        raise ValueError("lobby and gameplay windows must be disjoint")
    capture = capture_path(directory, match["capture"], MAX_CAPTURE_BYTES)
    attribution = None
    if process:
        audit = capture_path(directory, match["windowsEvents"], MAX_EVENT_BYTES)
        attribution = process_connections(audit, process, device)
    lobby, gameplay = defaultdict(Flow), defaultdict(Flow)
    with capture.open(newline="") as source:
        for number, row in enumerate(csv.reader(source, delimiter="\t"), start=1):
            try:
                packet = classify_row(row, device)
            except ValueError as error:
                raise ValueError(f"invalid capture row {number} in {capture.name}: {error}") from error
            if packet is None:
                continue
            endpoint, local, timestamp, outbound = packet
            if attribution is not None and (*endpoint, local) not in attribution:
                continue
            if start_lobby <= timestamp < end_lobby:
                lobby[endpoint].observe(timestamp, outbound)
            elif start_game <= timestamp < end_game:
                gameplay[endpoint].observe(timestamp, outbound)
    digest = hashlib.sha256()
    with capture.open("rb") as source:
        for chunk in iter(lambda: source.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest(), {
        endpoint: flow for endpoint, flow in gameplay.items()
        if flow.sustained() and not lobby[endpoint].sustained()
    }


def analyze(path):
    path = path.resolve()
    plan = json.loads(path.read_bytes())
    game = next((g for g in json.loads(CATALOG.read_bytes()) if g["id"] == plan["gameId"]), None)
    platform = plan["platform"]
    if game is None or platform not in game["platforms"] or plan["gameRegion"] not in {"in", "sg"}:
        raise ValueError("expected a catalog game, supported platform and an India or Singapore game region")
    process = plan.get("windowsProcess")
    if platform == "windows" and (not process or PureWindowsPath(process).name != process):
        raise ValueError("Windows captures require the executable name and its connection audit")
    if platform != "windows" and process:
        raise ValueError("Windows process attribution applies to Windows captures")
    if not 2 <= len(plan["matches"]) <= 12:
        raise ValueError("use two to twelve isolated match captures")
    by_endpoint = defaultdict(list)
    seen = set()
    identities = set()
    last_activity = None
    now = datetime.now(timezone.utc)
    for match in plan["matches"]:
        captured = datetime.fromisoformat(match["capturedAt"])
        if captured.tzinfo is None or captured > now:
            raise ValueError("capture times require a timezone and must be in the past")
        if not match["id"] or match["id"] in identities:
            raise ValueError("each match needs a distinct ID")
        identities.add(match["id"])
        last_activity = max(last_activity or captured, captured)
        digest, flows = summarize_match(path.parent, match, process)
        if digest in seen:
            raise ValueError("the same capture appeared twice")
        seen.add(digest)
        for endpoint, flow in flows.items():
            by_endpoint[endpoint].append({"match": match["id"], "sent": flow.sent, "received": flow.received})
    return {
        "gameId": game["id"], "platform": platform, "gameRegion": plan["gameRegion"],
        "capturedAt": last_activity.isoformat(),
        "attribution": "windows-process-audit" if process else "isolated-test-device",
        "candidates": [
            {"address": address, "protocol": protocol, "port": port,
             "sharedServicePort": port in COMMON_PORTS, "matches": matches}
            for (address, protocol, port), matches in sorted(
                by_endpoint.items(), key=lambda item: (-len(item[1]), ipaddress.IPv4Address(item[0][0]), *item[0][1:])
            )
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(analyze(args.manifest), indent=2))
    except (KeyError, OSError, TypeError, ValueError, ElementTree.ParseError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
