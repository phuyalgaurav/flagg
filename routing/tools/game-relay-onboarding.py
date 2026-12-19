#!/usr/bin/env python3
"""Queue game relay qualification and assemble isolated QA match captures."""

import argparse
import importlib.util
import ipaddress
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from hashlib import file_digest, sha256
from pathlib import Path, PureWindowsPath
from xml.etree import ElementTree

# The existing analyzer is also a standalone CLI. Use its validation and keep
# the generated reports compatible with Django's match destination register.
ANALYZER_PATH = Path(__file__).with_name("match-destinations.py")
spec = importlib.util.spec_from_file_location("flagg_match_analyzer", ANALYZER_PATH)
analyzer = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = analyzer
spec.loader.exec_module(analyzer)

FEED_CONFIG = ANALYZER_PATH.parents[1] / "deploy/destinations/in-blr-01.json"
REGIONS = ("in", "sg")
MATCH_ID = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,63}")
PLATFORMS = ("windows", "android", "ios")
MAX_MANIFEST_BYTES = 64 * 1024
MAX_PCAP_BYTES = 1024 * 1024 * 1024
PACKET_FIELDS = ("frame.time_relative", "ip.src", "ip.dst",
                 "udp.srcport", "udp.dstport", "tcp.srcport", "tcp.dstport")


def catalog():
    return {game["id"]: game for game in json.loads(analyzer.CATALOG.read_bytes())}


def profile_id(game, platform, region):
    value = f"{game}-{platform}-{region}"
    if len(value) <= 32:
        return value
    return f"{value[:23].rstrip('-')}-{sha256(value.encode()).hexdigest()[:8]}"


def qualification_queue(region):
    profiles = json.loads(FEED_CONFIG.read_bytes())["profiles"]
    work = []
    for game in catalog().values():
        for platform in game["platforms"]:
            existing = f"{game['id']}-{region}"
            publisher_feed = platform == "windows" and "steamAppId" in profiles.get(existing, {})
            work.append({
                "gameId": game["id"], "name": game["name"], "platform": platform,
                "gameRegion": region, "profile": existing if publisher_feed else profile_id(game["id"], platform, region),
                "source": "configured-valve-feed" if publisher_feed else "match-capture",
                "collect": ["publisher-config", "in-match-qualification"] if publisher_feed else [
                    "lobby-and-gameplay-windows", "two-distinct-matches",
                    "windows-connection-audit" if platform == "windows" else "isolated-device-capture",
                    "reviewed-relay-qualification",
                ],
            })
    return work


def manifest_data(game_id, platform, region, process):
    game = catalog().get(game_id)
    if game is None or platform not in game["platforms"] or region not in REGIONS:
        raise ValueError("choose a catalog game, its supported platform, and region in or sg")
    plan = {"gameId": game_id, "platform": platform, "gameRegion": region, "matches": []}
    if platform == "windows":
        if (not process or PureWindowsPath(process).name != process or not process.lower().endswith(".exe")
                or any(ord(character) < 32 for character in process)):
            raise ValueError("Windows requires the verified game executable's filename via --process")
        plan["windowsProcess"] = process
    elif process:
        raise ValueError("--process is only used for Windows")
    return plan


def write_json(stream, value):
    json.dump(value, stream, indent=2)
    stream.write("\n")


def read_plan(path):
    with path.open("rb") as source:
        raw = source.read(MAX_MANIFEST_BYTES + 1)
    if len(raw) > MAX_MANIFEST_BYTES:
        raise ValueError("match manifest exceeds 64 KiB")
    plan = json.loads(raw)
    identity = manifest_data(plan["gameId"], plan["platform"], plan["gameRegion"], plan.get("windowsProcess"))
    if not isinstance(plan["matches"], list):
        raise ValueError("expected a match list")
    identity["matches"] = plan["matches"]
    return identity


def copy_bounded(source, destination, limit):
    source = source.resolve(strict=True)
    if not source.is_file() or source.stat().st_size > limit:
        raise ValueError(f"expected a regular file no larger than {limit} bytes")
    with source.open("rb") as reader, destination.open("xb") as writer:
        remaining = limit
        for data in iter(lambda: reader.read(min(remaining + 1, 65536)), b""):
            if len(data) > remaining:
                raise ValueError("capture source exceeded the export limit")
            writer.write(data)
            remaining -= len(data)


def export_packets(source, destination, device):
    executable = shutil.which("tshark")
    if not executable:
        raise ValueError("install TShark or supply a seven-field TSV export")
    source = source.resolve(strict=True)
    if not source.is_file() or source.stat().st_size > MAX_PCAP_BYTES:
        raise ValueError("expected a local packet capture no larger than 1 GiB")
    fields = [arg for field in PACKET_FIELDS for arg in ("-e", field)]
    command = [executable, "-n", "-r", str(source), "-Y", f"ip.addr == {device} && (tcp || udp)",
               "-T", "fields", "-E", "occurrence=f", *fields]
    with destination.open("xb") as output, tempfile.TemporaryFile() as error_output:
        run = subprocess.run(command, stdout=output, stderr=error_output, timeout=120, check=False)
        if run.returncode:
            raise ValueError("TShark could not decode the capture")
    if destination.stat().st_size > analyzer.MAX_CAPTURE_BYTES:
        raise ValueError("metadata export exceeds 64 MiB")


def add_match(args):
    path = args.manifest.resolve(strict=True)
    if not MATCH_ID.fullmatch(args.id):
        raise ValueError("match ID must start with a letter or number and contain at most 64 safe characters")
    device = str(ipaddress.IPv4Address(args.device_ip))
    captured = datetime.fromisoformat(args.captured_at)
    if captured.utcoffset() is None or captured > datetime.now(timezone.utc):
        raise ValueError("--captured-at must be a past timestamp with a timezone")
    lock = path.with_name(path.name + ".lock")
    with lock.open("x"):
        pass
    try:
        plan = read_plan(path)
        if len(plan["matches"]) >= 12 or any(row["id"] == args.id for row in plan["matches"]):
            raise ValueError("use a distinct match ID and at most twelve captures per job")
        if (plan["platform"] == "windows") != bool(args.audit):
            raise ValueError("Windows needs a match-specific audit XML via --audit")
        destination = path.parent / f"{path.stem}-{args.id}"
        if destination.exists():
            raise ValueError("match output directory already exists")
        with tempfile.TemporaryDirectory(prefix=".match-", dir=path.parent) as directory:
            staging = Path(directory)
            packets = staging / "packets.tsv"
            if args.capture.suffix.lower() == ".tsv":
                copy_bounded(args.capture, packets, analyzer.MAX_CAPTURE_BYTES)
            else:
                export_packets(args.capture, packets, device)
            row = {"id": args.id, "deviceIp": device, "capturedAt": captured.isoformat(),
                   "capture": packets.name, "lobby": args.lobby, "gameplay": args.gameplay}
            if args.audit:
                audit = staging / "audit.xml"
                copy_bounded(args.audit, audit, analyzer.MAX_EVENT_BYTES)
                row["windowsEvents"] = audit.name
            digest, flows = analyzer.summarize_match(staging, row, plan.get("windowsProcess"))
            for prior in plan["matches"]:
                prior_path = analyzer.capture_path(path.parent, prior["capture"], analyzer.MAX_CAPTURE_BYTES)
                with prior_path.open("rb") as source:
                    if file_digest(source, "sha256").hexdigest() == digest:
                        raise ValueError("the same packet metadata was already imported")
            staging_assets = staging / "assets"
            staging_assets.mkdir(mode=0o700)
            packets.rename(staging_assets / packets.name)
            row["capture"] = f"{destination.name}/{packets.name}"
            if args.audit:
                audit.rename(staging_assets / audit.name)
                row["windowsEvents"] = f"{destination.name}/{audit.name}"
            plan["matches"].append(row)
            manifest_update = staging / "manifest.json"
            with manifest_update.open("x", encoding="utf-8") as stream:
                write_json(stream, plan)
            staging_assets.rename(destination)
            try:
                os.replace(manifest_update, path)
            except OSError:
                shutil.rmtree(destination)
                raise
        return {"match": args.id, "importedMatches": len(plan["matches"]), "candidateDestinations": len(flows)}
    finally:
        lock.unlink()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="operation", required=True)
    queue = commands.add_parser("queue", help="Show which evidence to collect for every game and platform.")
    queue.add_argument("--region", required=True, choices=REGIONS)
    init = commands.add_parser("init", help="Start a local QA job.")
    init.add_argument("manifest", type=Path)
    init.add_argument("--game", required=True)
    init.add_argument("--platform", required=True, choices=PLATFORMS)
    init.add_argument("--region", required=True, choices=REGIONS)
    init.add_argument("--process")
    add = commands.add_parser("add-match", help="Import a PCAP/PCAPNG or seven-field TSV from a QA match.")
    add.add_argument("manifest", type=Path)
    add.add_argument("capture", type=Path)
    add.add_argument("--id", required=True)
    add.add_argument("--device-ip", required=True)
    add.add_argument("--captured-at", required=True)
    add.add_argument("--lobby", required=True, type=float, nargs=2, metavar=("START", "END"))
    add.add_argument("--gameplay", required=True, type=float, nargs=2, metavar=("START", "END"))
    add.add_argument("--audit", type=Path)
    report = commands.add_parser("report", help="Write sanitized candidate JSON for Django import.")
    report.add_argument("manifest", type=Path)
    args = parser.parse_args()
    try:
        if args.operation == "queue":
            result = qualification_queue(args.region)
        elif args.operation == "init":
            plan = manifest_data(args.game, args.platform, args.region, args.process)
            with args.manifest.open("x", encoding="utf-8") as stream:
                write_json(stream, plan)
            result = {"manifest": str(args.manifest), "profile": profile_id(args.game, args.platform, args.region)}
        elif args.operation == "add-match":
            result = add_match(args)
        else:
            read_plan(args.manifest)
            result = analyzer.analyze(args.manifest)
        write_json(sys.stdout, result)
    except (KeyError, OSError, TypeError, ValueError, ElementTree.ParseError, subprocess.TimeoutExpired) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
