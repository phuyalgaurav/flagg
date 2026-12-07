import base64
import hashlib
import http.client
import json
import re
import secrets
from urllib.parse import urlencode

from django.conf import settings
from django.db import IntegrityError, transaction
from django.http import JsonResponse
from django.middleware.csrf import get_token
from django.views.decorators.cache import never_cache
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_GET, require_POST, require_http_methods

from .models import Account, RoutingDevice


DEVICE_TOKEN = re.compile(r"frt1_[A-Za-z0-9_-]{43}")
BROKER_TOKEN = re.compile(r"[A-Za-z0-9_-]{32,128}")
SESSION_ACTION_FIELDS = {
    "start": {"requestId", "gameId", "gameRegion", "relayId"},
    "renew": {"requestId", "gameId", "gameRegion", "relayId", "sessionId"},
    "stop": {"requestId", "sessionId"},
}
PUBLIC_RESPONSE_FIELDS = {
    "error", "state", "sessionId", "relayId", "validUntil", "reservedUntil",
    "forwardingUntil", "freeRemaining", "billingBasis", "tunnel", "clientGrant", "profileId",
}
ROUTING_OPTION_FIELDS = {
    "error", "revision", "validUntil", "gameId", "gameRegion", "gameRegions", "relayLocations", "directAvailable", "reason",
}
ROUTING_SEGMENT = re.compile(r"[a-z][a-z0-9-]{0,47}")
ROUTE_V2_RESPONSE_FIELDS = {
    "error", "attemptId", "validUntil", "policyRevision", "mode", "reason", "round", "probes",
    "decisionToken", "relayLocationId", "relayLabel", "selectedProbeId", "comparableTarget", "evidenceIncomplete",
}
MAX_CONTROL_RESPONSE = 32 * 1024


def credential_digest(token):
    return hashlib.sha256(token.encode("ascii")).hexdigest()


def device_for_request(request):
    header = request.headers.get("Authorization", "")
    if not header.startswith("Bearer ") or not DEVICE_TOKEN.fullmatch(header[7:]):
        return None
    return RoutingDevice.objects.filter(
        credential_digest=credential_digest(header[7:]),
        revoked_at__isnull=True,
        account__is_active=True,
    ).first()


def control_request(method, path, body=None):
    return _control_request(method, "/internal/v1/leases/" + path, PUBLIC_RESPONSE_FIELDS, body)


def _control_request(method, path, fields, body=None):
    token = settings.ROUTING_BROKER_TOKEN
    if not BROKER_TOKEN.fullmatch(token):
        return unavailable()
    connection = http.client.HTTPConnection("127.0.0.1", 8082, timeout=5)
    try:
        connection.request(method, path, body=None if body is None else json.dumps(body),
                           headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"})
        response = connection.getresponse()
        raw = response.read(MAX_CONTROL_RESPONSE + 1)
        if len(raw) > MAX_CONTROL_RESPONSE or response.status not in {200, 400, 403, 404, 409, 422, 503}:
            return unavailable()
        if response.status == 404 and path.startswith("/internal/v2/") and raw == b"404 page not found\n":
            return JsonResponse({"error": "ROUTING_V2_UNAVAILABLE"}, status=404)
        payload = json.loads(raw)
        if not isinstance(payload, dict):
            return unavailable()
        result = {key: value for key, value in payload.items() if key in fields}
        if "relayLocations" in result:
            locations = result["relayLocations"]
            if not isinstance(locations, list) or any(not isinstance(location, dict) or
                    not isinstance(location.get("id"), str) or not ROUTING_SEGMENT.fullmatch(location["id"]) or
                    not isinstance(location.get("label"), str) or not location["label"].strip()
                    for location in locations):
                return unavailable()
            result["relayLocations"] = [{"id": location["id"], "label": location["label"]} for location in locations]
        if "probes" in result:
            probes = result["probes"]
            if not isinstance(probes, list) or len(probes) > 4 or any(
                not isinstance(probe, dict) or not isinstance(probe.get("probeId"), str)
                or not isinstance(probe.get("authorization"), str) or not isinstance(probe.get("direct"), bool)
                for probe in probes
            ):
                return unavailable()
            result["probes"] = [
                {"probeId": probe["probeId"], "authorization": probe["authorization"], "direct": probe["direct"]} for probe in probes
            ]
        return JsonResponse(result, status=response.status)
    except (OSError, http.client.HTTPException, ValueError):
        return unavailable()
    finally:
        connection.close()


def unavailable():
    return JsonResponse({"error": "ROUTING_UNAVAILABLE"}, status=503)


def unauthorized():
    return JsonResponse({"error": "DEVICE_AUTH_REQUIRED"}, status=401,
                        headers={"WWW-Authenticate": 'Bearer realm="flagg-routing"'})


class EnrollmentError(ValueError):
    pass


def enroll_device(account_id, peer_key, platform, *, rotate=False, desktop_installation=None,
                  replace_peer_key=False):
    try:
        key = base64.b64decode(peer_key, validate=True)
    except (ValueError, TypeError):
        key = b""
    if len(key) != 32 or not any(key) or base64.b64encode(key).decode() != peer_key:
        raise EnrollmentError("INVALID_PEER_KEY")
    if platform not in RoutingDevice.Platform.values:
        raise EnrollmentError("INVALID_PLATFORM")
    try:
        with transaction.atomic():
            account = Account.objects.select_for_update().filter(pk=account_id, is_active=True).first()
            if account is None:
                raise EnrollmentError("ACCOUNT_ACCESS_UNAVAILABLE")
            devices = RoutingDevice.objects.filter(account=account)
            if desktop_installation is None:
                device = devices.filter(peer_key=peer_key, platform=platform).first()
            else:
                device = devices.filter(desktop_installation=desktop_installation, platform=platform).first()
            if device is not None and not rotate:
                raise EnrollmentError("DEVICE_ALREADY_REGISTERED")
            if device is None and devices.count() >= 3:
                raise EnrollmentError("DEVICE_LIMIT")
            token = "frt1_" + secrets.token_urlsafe(32)
            device = device or RoutingDevice(account=account, peer_key=peer_key, platform=platform,
                                             desktop_installation=desktop_installation)
            if replace_peer_key and rotate and desktop_installation is not None:
                device.peer_key = peer_key
            device.credential_digest = credential_digest(token)
            device.revoked_at = None
            device.save()
    except IntegrityError as error:
        raise EnrollmentError("DEVICE_ALREADY_REGISTERED") from error
    return device.pk, token


@never_cache
@require_http_methods(["GET", "POST"])
def routing_device_enrollment(request):
    if not request.user.is_authenticated:
        return JsonResponse({"error": "ACCOUNT_AUTH_REQUIRED"}, status=401)
    if request.method == "GET":
        devices = request.user.routing_devices.order_by("id").values("id", "platform", "peer_key", "revoked_at")
        return JsonResponse({"devices": list(devices), "csrfToken": get_token(request)})
    if request.content_type != "application/json" or len(request.body) > 1024:
        return JsonResponse({"error": "INVALID_ENROLLMENT"}, status=400)
    try:
        body = json.loads(request.body)
    except ValueError:
        body = None
    if not isinstance(body, dict) or body.keys() not in ({"platform", "peerKey"}, {"platform", "peerKey", "rotate"}) or (
        not isinstance(body.get("rotate", False), bool)
    ):
        return JsonResponse({"error": "INVALID_ENROLLMENT"}, status=400)
    try:
        device_id, token = enroll_device(request.user.pk, body["peerKey"], body["platform"],
                                         rotate=body.get("rotate", False))
    except EnrollmentError as error:
        status = 409 if str(error) in {"DEVICE_ALREADY_REGISTERED", "DEVICE_LIMIT"} else 400
        return JsonResponse({"error": str(error)}, status=status)
    return JsonResponse({"deviceId": str(device_id), "credential": token}, status=201)


@csrf_exempt
@never_cache
@require_POST
def routing_session_action(request, action):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    if request.content_type != "application/json" or len(request.body) > 2048:
        return JsonResponse({"error": "INVALID_LEASE_REQUEST"}, status=400)
    try:
        body = json.loads(request.body)
    except ValueError:
        body = None
    if not isinstance(body, dict) or body.keys() != SESSION_ACTION_FIELDS[action] or not all(
        isinstance(value, str) and 0 < len(value) <= 128 for value in body.values()
    ):
        return JsonResponse({"error": "INVALID_LEASE_REQUEST"}, status=400)
    body.update(accountId=str(device.account_id), deviceId=str(device.pk))
    if action != "stop":
        body.update(platform=device.platform, peerKey=device.peer_key)
    return control_request("POST", action, body)


@never_cache
@require_GET
def routing_session_status(request, session_id):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    query = urlencode({"accountId": device.account_id, "deviceId": device.pk})
    return control_request("GET", f"{session_id}?{query}")


@never_cache
@require_GET
def routing_options(request, game_id):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    regions = request.GET.getlist("gameRegion")
    if not ROUTING_SEGMENT.fullmatch(game_id) or len(regions) != 1 or not ROUTING_SEGMENT.fullmatch(regions[0]):
        return JsonResponse({"error": "INVALID_REGION"}, status=400)
    query = urlencode({"platform": device.platform, "gameRegion": regions[0]})
    return _control_request("GET", f"/internal/v2/games/{game_id}/routing-options?{query}", ROUTING_OPTION_FIELDS)

@csrf_exempt
@never_cache
@require_POST
def routing_v2_action(request, action, attempt_id=None):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    limit = 12 * 1024 if action == "measurements" else 2048
    if request.content_type != "application/json" or len(request.body) > limit:
        return JsonResponse({"error": "INVALID_ROUTE_REQUEST"}, status=400)
    try:
        body = json.loads(request.body)
    except ValueError:
        body = None
    fields = {
        "attempt": {"requestId", "gameId", "gameRegion", "relayLocationId", "capability", "allowAlternateLocation"},
        "measurements": {"round", "paths", "usePrior"},
        "start": {"requestId", "decisionToken"},
        "renew": {"requestId", "sessionId"},
        "stop": {"requestId", "sessionId"},
    }
    required = {
        "attempt": {"requestId", "gameId", "gameRegion"},
        "measurements": {"round", "paths"},
    }.get(action, fields[action])
    if not isinstance(body, dict) or not required <= body.keys() <= fields[action]:
        return JsonResponse({"error": "INVALID_ROUTE_REQUEST"}, status=400)
    body.update(accountId=str(device.account_id), deviceId=str(device.pk),
                platform=device.platform, peerKey=device.peer_key)
    if action == "attempt":
        path = "/internal/v2/route-attempts"
    elif action == "measurements":
        path = f"/internal/v2/route-attempts/{attempt_id}/measurements"
    else:
        return _control_request("POST", f"/internal/v2/sessions/{action}", PUBLIC_RESPONSE_FIELDS, body)
    return _control_request("POST", path, ROUTE_V2_RESPONSE_FIELDS, body)


@never_cache
@require_GET
def routing_v2_status(request, session_id):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    query = urlencode({"accountId": device.account_id, "deviceId": device.pk})
    return _control_request("GET", f"/internal/v2/sessions/{session_id}?{query}", PUBLIC_RESPONSE_FIELDS)
