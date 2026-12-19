import hashlib
import ipaddress
import json
import re
import uuid
from datetime import UTC, datetime, timedelta
from hmac import compare_digest

from django.conf import settings
from django.db import transaction
from django.http import JsonResponse
from django.utils import timezone
from django.views.decorators.cache import never_cache
from django.views.decorators.http import require_GET

from .models import MatchDestination, MatchDestinationCapture, MatchDestinationReview, RoutingDevice

MAX_REPORT_BYTES = 256 * 1024
MAX_REVIEW_AGE = timedelta(days=7)
GAME_ID = re.compile(r"[a-z][a-z0-9-]{0,47}")
REGION = re.compile(r"[a-z0-9][a-z0-9-]{1,31}")
PROFILE = re.compile(r"[a-z][a-z0-9-]{0,31}")
MATCH_ID = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,63}")
READ_BEARER = re.compile(r"Bearer ([A-Za-z0-9_-]{32,128})")
TOKEN_DIGEST = re.compile(r"[a-f0-9]{64}")
ATTRIBUTION = {
    RoutingDevice.Platform.WINDOWS: "windows-process-audit",
    RoutingDevice.Platform.ANDROID: "isolated-test-device",
    RoutingDevice.Platform.IOS: "isolated-test-device",
}


def parse_report(raw):
    def invalid_report():
        return ValueError("Expected a match-destinations.py report with valid game, platform, region, and capture time.")

    if len(raw) > MAX_REPORT_BYTES:
        raise ValueError("Report exceeds the 256 KiB limit.")
    try:
        report = json.loads(raw)
    except (UnicodeError, ValueError, RecursionError) as error:
        raise invalid_report() from error
    if not isinstance(report, dict) or report.keys() != {
        "gameId", "platform", "gameRegion", "capturedAt", "attribution", "candidates",
    }:
        raise invalid_report()
    game_id, platform, region, captured_at, attribution = (
        report[key] for key in ("gameId", "platform", "gameRegion", "capturedAt", "attribution")
    )
    if (not all(isinstance(value, str) for value in (game_id, platform, region, captured_at, attribution))
            or not GAME_ID.fullmatch(game_id) or not REGION.fullmatch(region) or platform not in ATTRIBUTION
            or attribution != ATTRIBUTION[platform] or len(captured_at) > 40):
        raise invalid_report()
    try:
        captured_at = datetime.fromisoformat(captured_at)
        if timezone.is_naive(captured_at) or captured_at > timezone.now():
            raise invalid_report()
        captured_at = captured_at.astimezone(UTC)
    except (ValueError, OverflowError) as error:
        raise invalid_report() from error
    candidates = report["candidates"]
    if not isinstance(candidates, list) or len(candidates) > 512:
        raise ValueError("Expected up to 512 candidate destinations.")

    destinations = {}
    for candidate in candidates:
        address, protocol, port, shared, matches = parse_candidate(candidate)
        key = (address, protocol, port)
        if key in destinations:
            raise ValueError("The report repeats a destination.")
        destinations[key] = (shared, matches)
    report["capturedAt"] = captured_at.isoformat()
    report["candidates"] = [
        {"address": address, "protocol": protocol, "port": port, "sharedServicePort": shared, "matches": matches}
        for (address, protocol, port), (shared, matches) in sorted(destinations.items())
    ]
    digest = hashlib.sha256(json.dumps(report, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    return digest, {
        "game_id": game_id, "platform": platform, "game_region": region, "attribution": attribution,
        "captured_at": captured_at,
    }, destinations


def parse_candidate(candidate):
    error = ValueError("Expected an exact public IPv4 destination with protocol, port, and bounded match counts.")
    if not isinstance(candidate, dict) or candidate.keys() != {
        "address", "protocol", "port", "sharedServicePort", "matches",
    }:
        raise error
    address, protocol, port, shared, matches = (
        candidate[key] for key in ("address", "protocol", "port", "sharedServicePort", "matches")
    )
    if (not isinstance(address, str) or len(address) > 15 or protocol not in ("udp", "tcp")
            or type(port) is not int or not 0 < port < 65536 or type(shared) is not bool
            or not isinstance(matches, list) or not 1 <= len(matches) <= 12):
        raise error
    try:
        host = ipaddress.IPv4Address(address)
    except ipaddress.AddressValueError as exc:
        raise error from exc
    if (not host.is_global or host.is_multicast or host.is_reserved
            or address == "168.63.129.16" or host in ipaddress.IPv4Network("192.88.99.0/24")):
        raise error
    seen = set()
    for match in matches:
        if (not isinstance(match, dict) or match.keys() != {"match", "sent", "received"}
                or not isinstance(match["match"], str) or not MATCH_ID.fullmatch(match["match"])
                or match["match"] in seen
                or not all(type(match[key]) is int and 12 <= match[key] <= 10_000_000 for key in ("sent", "received"))):
            raise error
        seen.add(match["match"])
    return str(host), protocol, port, shared, sorted(matches, key=lambda match: match["match"])


def import_report(raw):
    digest, fields, destinations = parse_report(raw)
    with transaction.atomic():
        capture, created = MatchDestinationCapture.objects.get_or_create(digest=digest, defaults=fields)
        if created:
            MatchDestination.objects.bulk_create([
                MatchDestination(capture=capture, address=address, protocol=protocol, port=port,
                                 shared_service_port=shared, matches=matches)
                for (address, protocol, port), (shared, matches) in destinations.items()
            ])
    return capture, created


def approve_capture(capture_id, profile, endpoint_ids, evidence, valid_hours):
    evidence = evidence.strip()
    if not PROFILE.fullmatch(profile) or not evidence or len(evidence.encode()) > 200 or not 1 <= valid_hours <= 168:
        raise ValueError("Expected a relay profile, a verification reference of 1–200 characters, and 1–168 hours.")
    if not 1 <= len(endpoint_ids) <= 32 or len(endpoint_ids) != len(set(endpoint_ids)):
        raise ValueError("Select 1–32 distinct destination IDs from the capture.")
    capture = MatchDestinationCapture.objects.filter(pk=capture_id).first()
    if capture is None:
        raise ValueError("Capture does not exist.")
    now = timezone.now()
    valid_until = min(now + timedelta(hours=valid_hours), capture.captured_at + MAX_REVIEW_AGE)
    if valid_until <= now:
        raise ValueError("Capture is too old. Import a new match capture.")
    endpoints = list(capture.destinations.filter(pk__in=endpoint_ids).order_by("address", "protocol", "port"))
    if len(endpoints) != len(endpoint_ids):
        raise ValueError("Every selected destination must belong to the capture.")
    if any(endpoint.port < 1024 for endpoint in endpoints) or len({endpoint.protocol for endpoint in endpoints}) != 1:
        raise ValueError("A relay profile requires one protocol and exact ports of 1024 or higher.")
    return MatchDestinationReview.objects.create(
        capture=capture, profile=profile, revision=f"match-{uuid.uuid4().hex[:24]}",
        targets=[
            {"address": endpoint.address, "protocol": endpoint.protocol, "port": endpoint.port}
            for endpoint in endpoints
        ],
        evidence=evidence, verified_at=now, valid_until=valid_until,
    )


def current_review(profile):
    if not PROFILE.fullmatch(profile):
        raise ValueError("Invalid relay profile.")
    review = (MatchDestinationReview.objects.filter(profile=profile).select_related("capture")
              .order_by("-verified_at", "-id").first())
    if review is None or review.valid_until <= timezone.now():
        raise ValueError("No current reviewed destinations for this profile.")
    return review


def collector_document(profile):
    review = current_review(profile)
    return {
        "profile": review.profile, "revision": review.revision, "capturedAt": review.capture.captured_at.isoformat(),
        "verifiedAt": review.verified_at.isoformat(), "validUntil": review.valid_until.isoformat(),
        "evidence": review.evidence, "targets": review.targets,
    }


@never_cache
@require_GET
def reviewed_destinations(request, profile):
    digest = settings.DESTINATION_READ_TOKEN_SHA256
    authorization = READ_BEARER.fullmatch(request.headers.get("Authorization", ""))
    if (not TOKEN_DIGEST.fullmatch(digest) or not authorization
            or not compare_digest(hashlib.sha256(authorization[1].encode("ascii")).hexdigest(), digest)):
        return JsonResponse({"error": "DESTINATION_AUTH_REQUIRED"}, status=401,
                            headers={"WWW-Authenticate": 'Bearer realm="flagg-destinations"'})
    try:
        document = collector_document(profile)
    except ValueError:
        return JsonResponse({"error": "NO_CURRENT_DESTINATIONS"}, status=404)
    return JsonResponse(document)
