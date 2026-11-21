import http.client
import json
import re
from datetime import date, datetime
from urllib.parse import urlencode
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from django.conf import settings
from django.contrib.auth.decorators import login_required
from django.http import Http404, JsonResponse
from django.shortcuts import render
from django.views.decorators.cache import never_cache
from django.views.decorators.http import require_GET

from .routing_sessions import BROKER_TOKEN, device_for_request, unauthorized


DEFAULT_ZONE = "Asia/Kathmandu"
MAX_RESPONSE = 64 * 1024
ZONE_NAME = re.compile(r"(?:[A-Za-z0-9_+-]+/){0,3}[A-Za-z0-9_+-]+")
ARTWORK_GAMES = frozenset("""
    apex-legends bgmi brawl-stars call-of-duty-mobile call-of-duty-warzone clash-royale counter-strike-2
    destiny-2 dota-2 fortnite free-fire free-fire-max honor-of-kings league-of-legends marvel-rivals mobile-legends
    overwatch pubg-battlegrounds pubg-mobile rainbow-six-siege roblox rocket-league the-finals valorant warframe wild-rift
""".split())
PLATFORMS = {"windows": "Windows", "android": "Android", "ios": "iOS"}


def _selection(request):
    days = request.GET.get("days", "7")
    zone = request.GET.get("zone", DEFAULT_ZONE)
    if days not in {"7", "30"} or len(zone) > 64 or not ZONE_NAME.fullmatch(zone) or zone == "Local":
        raise ValueError
    try:
        ZoneInfo(zone)
    except ZoneInfoNotFoundError as exc:
        raise ValueError from exc
    return int(days), zone


def _read_report(account_id, days, zone, session_id=None):
    token = settings.ROUTING_BROKER_TOKEN
    if not BROKER_TOKEN.fullmatch(token):
        return 503, None
    params = urlencode({"accountId": str(account_id), "days": days, "zone": zone})
    path = f"sessions/{session_id}" if session_id else "home"
    connection = http.client.HTTPConnection("127.0.0.1", 8082, timeout=1.25)
    try:
        connection.request("GET", f"/internal/v1/analytics/{path}?{params}",
                           headers={"Authorization": f"Bearer {token}"})
        response = connection.getresponse()
        raw = response.read(MAX_RESPONSE + 1)
        if len(raw) > MAX_RESPONSE:
            return 503, None
        if response.status == 404 and session_id:
            error = json.loads(raw)
            if isinstance(error, dict) and error.get("error") == "SESSION_NOT_FOUND":
                return 404, None
        if response.status == 200:
            payload = json.loads(raw)
            if isinstance(payload, dict) and payload.get("schemaVersion") == 1:
                return 200, payload
    except (OSError, http.client.HTTPException, ValueError):
        pass
    finally:
        connection.close()
    return 503, None


def _clock(seconds):
    hours, remainder = divmod(seconds, 3600)
    minutes, seconds = divmod(remainder, 60)
    if hours:
        return f"{hours}h {minutes:02d}m"
    return f"{minutes}m {seconds:02d}s" if minutes else f"{seconds}s"


def _art(game_id):
    return f"/art/games/{game_id}.webp" if game_id in ARTWORK_GAMES else ""


def _session(row):
    return {
        **row,
        "art": _art(row["gameId"]),
        "duration": _clock(row["forwardingSeconds"]),
        "platformLabel": PLATFORMS.get(row["platform"], row["platform"]),
        "first": datetime.fromisoformat(row["firstConfirmedAt"]),
        "last": datetime.fromisoformat(row["lastConfirmedAt"]),
    }


def _home_context(payload):
    if not payload:
        return {}
    peak = max((row["forwardingSeconds"] for row in payload["days"]), default=0)
    return {
        "payload": payload,
        "duration": _clock(payload["forwardingSeconds"]),
        "recent": [_session(row) for row in payload["recentSessions"]],
        "games": [
            {**row, "art": _art(row["id"]), "duration": _clock(row["forwardingSeconds"])}
            for row in payload["games"]
        ],
        "series": [
            {
                "date": date.fromisoformat(row["date"]),
                "duration": _clock(row["forwardingSeconds"]),
                "bar": round(row["forwardingSeconds"] * 100 / peak) if peak else 0,
                "recorded": row["forwardingSeconds"] > 0,
            }
            for row in payload["days"]
        ],
        "first_date": date.fromisoformat(payload["window"]["startDate"]),
        "last_date": date.fromisoformat(payload["days"][-1]["date"]),
    }


@never_cache
@login_required
@require_GET
def game_activity(request, session_id=None):
    try:
        days, zone = _selection(request)
    except ValueError:
        days, zone = 7, DEFAULT_ZONE
    status, payload = _read_report(request.user.pk, days, zone, session_id)
    if status == 404:
        raise Http404
    context = {"days": days, "zone": zone, "report_status": status}
    if session_id and payload:
        context["session"] = _session(payload["session"])
    elif not session_id:
        context.update(_home_context(payload))
    return render(request, "platform_api/analytics_session.html" if session_id else "platform_api/analytics.html",
                  context, status=status)


@never_cache
@require_GET
def native_analytics(request, session_id=None):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    try:
        days, zone = _selection(request)
    except ValueError:
        return JsonResponse({"error": "INVALID_ANALYTICS_WINDOW"}, status=400)
    status, payload = _read_report(device.account_id, days, zone, session_id)
    if payload is None:
        payload = {"error": "SESSION_NOT_FOUND" if status == 404 else "ANALYTICS_UNAVAILABLE"}
    return JsonResponse(payload, status=status)
