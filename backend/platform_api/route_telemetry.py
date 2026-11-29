"""Bounded reliability observations from authenticated routing devices."""

import json
import math
import re
from datetime import datetime, timedelta
from uuid import UUID

from django.db import transaction
from django.http import JsonResponse
from django.utils import timezone
from django.views.decorators.cache import never_cache
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_POST

from .models import RouteTelemetry, RoutingDevice
from .routing_sessions import device_for_request, unauthorized

SLUG = re.compile(r"[a-z0-9][a-z0-9-]{0,47}")
REVISION = re.compile(r"[A-Za-z0-9._+-]{1,128}")
MAX_BODY = 32 * 1024
MAX_BATCH = 32
MAX_EVENTS_PER_DAY = 4096
RETENTION = timedelta(days=30)
SAMPLES = {"service_response", "service_unreachable", "forwarding_confirmed", "forwarding_unconfirmed"}


def number(value, low, high):
    return type(value) in (int, float) and low <= value <= high and math.isfinite(value)


def path_metrics(value):
    if not isinstance(value, dict) or value.keys() != {"medianMs", "p95Ms", "jitterMs", "sent", "replies"}:
        raise ValueError("invalid path metrics")
    sent, replies = value["sent"], value["replies"]
    if type(sent) is not int or type(replies) is not int or not 0 <= replies <= sent <= 160:
        raise ValueError("invalid probe counts")
    for field in ("medianMs", "p95Ms", "jitterMs"):
        item = value[field]
        if item is not None and (not replies or not number(item, 0, 2000)):
            raise ValueError("invalid probe timing")
    return value


def parse_event(item, now):
    required = {"eventId", "attemptId", "observedAt", "gameId", "gameRegion", "kind", "data"}
    if not isinstance(item, dict) or item.keys() != required or not isinstance(item["data"], dict):
        raise ValueError("invalid telemetry event")
    for key in required - {"data"}:
        if not isinstance(item[key], str):
            raise ValueError("invalid event field")
    event_id, attempt_id = UUID(item["eventId"]), UUID(item["attemptId"])
    observed_at = datetime.fromisoformat(item["observedAt"])
    if (str(event_id) != item["eventId"] or event_id.version != 4 or str(attempt_id) != item["attemptId"]
            or attempt_id.version != 4 or timezone.is_naive(observed_at)
            or not now - RETENTION < observed_at <= now + timedelta(minutes=5)
            or not SLUG.fullmatch(item["gameId"]) or not SLUG.fullmatch(item["gameRegion"])
            or len(item["gameRegion"]) > 32):
        raise ValueError("invalid event identity or timestamp")

    data = item["data"]
    kind = item["kind"]
    if kind == "route_check":
        if data.keys() != {"target", "revision", "relayId", "outcome", "direct", "relay"}:
            raise ValueError("invalid route check")
        if (not isinstance(data["target"], str) or (data["target"] and not SLUG.fullmatch(data["target"]))
                or not isinstance(data["revision"], str)
                or (data["revision"] and not REVISION.fullmatch(data["revision"]))
                or not isinstance(data["outcome"], str)
                or data["outcome"] not in {"relay_selected", "direct_selected", "unavailable", "insufficient"}):
            raise ValueError("invalid comparison scope")
        direct = path_metrics(data["direct"])
        relay = None if data["relay"] is None else path_metrics(data["relay"])
        if direct["sent"] and relay and direct["sent"] != relay["sent"]:
            raise ValueError("probe denominators differ")
        # Improvement compares two sufficiently sampled paths to the same target.
        if (relay and data["target"] and data["relayId"] and min(direct["replies"], relay["replies"]) >= 15
                and direct["medianMs"] is not None and relay["medianMs"] is not None):
            data["medianImprovementMs"] = round(direct["medianMs"] - relay["medianMs"], 2)
    elif kind == "sample":
        if data.keys() != {"path", "relayId", "status", "serviceRttMs", "seconds"}:
            raise ValueError("invalid connection sample")
        status, path, rtt, seconds = (data[key] for key in ("status", "path", "serviceRttMs", "seconds"))
        if (not isinstance(status, str) or status not in SAMPLES or path not in ("direct", "relay")
                or (path == "relay") != status.startswith("forwarding_")
                or (rtt is not None and (type(rtt) is not int or not 1 <= rtt <= 60000))
                or (rtt is not None) != (status == "service_response")
                or type(seconds) is not int or not 0 <= seconds <= 604800):
            raise ValueError("invalid connection sample")
    elif kind == "transition":
        if (data.keys() != {"status", "relayId", "seconds"} or data["status"] not in
                ("connected_direct", "connected_relay", "disconnected", "failed", "degraded")
                or type(data["seconds"]) is not int or not 0 <= data["seconds"] <= 604800):
            raise ValueError("invalid connection outcome")
    else:
        raise ValueError("unknown telemetry event")
    relay_id = data["relayId"]
    if relay_id is not None and (not isinstance(relay_id, str) or not SLUG.fullmatch(relay_id)):
        raise ValueError("invalid relay ID")
    return dict(event_id=event_id, observed_at=observed_at, game_id=item["gameId"], game_region=item["gameRegion"],
                kind=kind, payload={"attemptId": str(attempt_id), **data})


@csrf_exempt
@never_cache
@require_POST
def ingest_route_telemetry(request):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    if request.content_type != "application/json":
        return JsonResponse({"error": "INVALID_TELEMETRY"}, status=400)
    raw = request.read(MAX_BODY + 1)
    try:
        if len(raw) > MAX_BODY:
            raise ValueError("invalid batch size")
        request_json = json.loads(raw)
        if not isinstance(request_json, list) or not 1 <= len(request_json) <= MAX_BATCH:
            raise ValueError("invalid batch")
        now = timezone.now()
        events = {row["event_id"]: row for row in (parse_event(item, now) for item in request_json)}
    except (ValueError, TypeError, UnicodeError, OverflowError, RecursionError, AttributeError):
        return JsonResponse({"error": "INVALID_TELEMETRY"}, status=400)
    with transaction.atomic():
        RoutingDevice.objects.select_for_update().get(pk=device.pk)
        existing = set(device.route_telemetry.filter(event_id__in=events).values_list("event_id", flat=True))
        rows = [RouteTelemetry(device=device, **row) for event_id, row in events.items() if event_id not in existing]
        if rows and device.route_telemetry.filter(received_at__gte=now-timedelta(days=1)).count() + len(rows) > MAX_EVENTS_PER_DAY:
            return JsonResponse({"error": "TELEMETRY_LIMIT"}, status=429)
        RouteTelemetry.objects.bulk_create(rows, ignore_conflicts=True)
        device.route_telemetry.filter(received_at__lt=now-RETENTION).delete()
    return JsonResponse({"accepted": len(events)})
