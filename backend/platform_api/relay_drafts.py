"""Prepare unsigned relay configuration from a reviewed match capture."""

import hashlib
import ipaddress
import json
import tempfile
from pathlib import Path

from django.utils import timezone

from .match_destinations import PROFILE, current_review

MAX_POLICY_BYTES = 128 * 1024


def destination_rule(profile, targets, approved_networks):
    addresses = {ipaddress.IPv4Address(item["address"]) for item in targets}
    networks = {ipaddress.IPv4Network(value) for value in approved_networks}
    if len(networks) != len(approved_networks):
        raise ValueError("Approved networks must be distinct.")
    if not networks:
        networks = {ipaddress.IPv4Network(f"{address}/32") for address in addresses}
    if not 1 <= len(networks) <= 8:
        raise ValueError("Use up to eight approved IPv4 networks. Supply --network for verified wider publisher scopes.")
    if any(network.prefixlen < 24 or not network.network_address.is_global or network.network_address.is_multicast
           or network.network_address.is_reserved or not any(address in network for address in addresses)
           for network in networks):
        raise ValueError("Use narrow public IPv4 networks containing reviewed destinations.")
    if any(not any(address in network for network in networks) for address in addresses):
        raise ValueError("A reviewed destination is outside the supplied networks.")

    ports = {item["port"] for item in targets}
    if max(ports) - min(ports) > 1024:
        raise ValueError("The reviewed port span exceeds the collector's 1024-port limit.")
    return {
        "reviewedCapture": profile, "prefixes": [str(network) for network in sorted(networks)],
        "protocol": targets[0]["protocol"], "minPort": min(ports), "maxPort": max(ports),
    }


def write_draft(profile, policy_path, destination, comparable_target, authorization, policy_revision, networks,
                feed_path=None):
    authorization = authorization.strip()
    if (not PROFILE.fullmatch(policy_revision) or not PROFILE.fullmatch(comparable_target)
            or not authorization or len(authorization.encode()) > 200):
        raise ValueError("Supply a valid policy revision, an authorized comparable target ID, and an authorization reference.")
    review = current_review(profile)
    targets = review.targets
    with policy_path.open("rb") as source:
        original = source.read(MAX_POLICY_BYTES + 1)
    if len(original) > MAX_POLICY_BYTES:
        raise ValueError("Base policy exceeds 128 KiB.")
    policy = json.loads(original)
    expected = {"node", "wireGuardInterface", "egressInterface", "pool", "authorityKey",
                "policyRevision", "profiles", "peers", "managedPeers"}
    if (not isinstance(policy, dict) or policy.keys() != expected or policy["managedPeers"] is not True
            or policy["peers"] != [] or not isinstance(policy["profiles"], dict)
            or not isinstance(policy["node"], str) or not PROFILE.fullmatch(policy["node"])):
        raise ValueError("Use an existing managed relay policy with its provisioned public authority key.")
    if not 1 <= len(policy["profiles"]) < 64 or profile in policy["profiles"]:
        raise ValueError("The base policy must have room for a new profile ID.")
    if policy["policyRevision"] == policy_revision:
        raise ValueError("Use a new revision for the draft policy.")

    feed = {"node": policy["node"], "profiles": {}}
    if feed_path is not None:
        with feed_path.open("rb") as source:
            raw_feed = source.read(MAX_POLICY_BYTES + 1)
        if len(raw_feed) > MAX_POLICY_BYTES:
            raise ValueError("Base feed configuration exceeds 128 KiB.")
        feed = json.loads(raw_feed)
        if (not isinstance(feed, dict) or feed.keys() != {"node", "profiles"} or feed["node"] != policy["node"]
                or not isinstance(feed["profiles"], dict) or not feed["profiles"].keys() <= policy["profiles"].keys()
                or len(feed["profiles"]) >= 32 or profile in feed["profiles"]):
            raise ValueError("Use a matching base feed configuration with room for the new profile.")
    feed["profiles"][profile] = destination_rule(profile, targets, networks)
    policy["profiles"][profile] = targets
    policy["policyRevision"] = policy_revision
    encoded_policy = (json.dumps(policy, indent=2, sort_keys=True) + "\n").encode()
    if len(encoded_policy) > MAX_POLICY_BYTES:
        raise ValueError("Draft policy exceeds 128 KiB.")
    capture = review.capture
    if timezone.now() >= review.valid_until:
        raise ValueError("The review expired while preparing the draft.")
    approval = {
        "gameId": capture.game_id, "platform": capture.platform, "gameRegion": capture.game_region,
        "relayId": policy["node"], "profileId": profile,
        "policySha256": hashlib.sha256(encoded_policy).hexdigest(),
        "comparableTarget": comparable_target, "authorizationRef": authorization,
        "qualificationRef": review.evidence, "visibility": "canary",
        "notBefore": timezone.now().isoformat(), "expiresAt": review.valid_until.isoformat(),
    }
    receipt = {
        "profile": profile, "review": review.revision, "captureId": capture.pk,
        "captureSha256": capture.digest, "basePolicySha256": hashlib.sha256(original).hexdigest(),
        "policySha256": approval["policySha256"], "validUntil": approval["expiresAt"],
        "selectedTargets": len(targets),
    }
    destination = Path(destination).resolve()
    if destination.exists():
        raise ValueError("Choose a new output directory.")
    with tempfile.TemporaryDirectory(prefix=".relay-draft-", dir=destination.parent) as directory:
        bundle = Path(directory) / "draft"
        bundle.mkdir(mode=0o700)
        (bundle / "policy.json").write_bytes(encoded_policy)
        for name, value in (("feed.json", feed), ("approval.json", approval), ("evidence.json", receipt)):
            (bundle / name).write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        if destination.exists():
            raise ValueError("Choose a new output directory.")
        bundle.rename(destination)
    return receipt
