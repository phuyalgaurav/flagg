import hashlib
import http.client
import json
import re
from urllib.parse import urlencode

from django.conf import settings
from django.http import JsonResponse
from django.views.decorators.cache import never_cache
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_GET, require_POST

from .models import RoutingDevice


DEVICE_TOKEN = re.compile(r"frt1_[A-Za-z0-9_-]{43}")
BROKER_TOKEN = re.compile(r"[A-Za-z0-9_-]{32,128}")
SESSION_ACTION_FIELDS = {
    "start": {"requestId", "gameId", "gameRegion", "relayId"},
    "renew": {"requestId", "gameId", "gameRegion", "relayId", "sessionId"},
    "stop": {"requestId", "sessionId"},
}
PUBLIC_RESPONSE_FIELDS = {
    "error", "state", "sessionId", "relayId", "validUntil", "reservedUntil",
    "forwardingUntil", "freeRemaining", "billingBasis",
}
MAX_CONTROL_RESPONSE = 16 * 1024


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
    token = settings.ROUTING_BROKER_TOKEN
    if not BROKER_TOKEN.fullmatch(token):
        return unavailable()
    connection = http.client.HTTPConnection("127.0.0.1", 8082, timeout=5)
    try:
        connection.request(method, "/internal/v1/leases/" + path, body=None if body is None else json.dumps(body),
                           headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"})
        response = connection.getresponse()
        raw = response.read(MAX_CONTROL_RESPONSE + 1)
        if len(raw) > MAX_CONTROL_RESPONSE or response.status not in {200, 400, 403, 404, 409, 422, 503}:
            return unavailable()
        payload = json.loads(raw)
        if not isinstance(payload, dict):
            return unavailable()
        return JsonResponse({key: value for key, value in payload.items() if key in PUBLIC_RESPONSE_FIELDS},
                            status=response.status)
    except (OSError, http.client.HTTPException, ValueError):
        return unavailable()
    finally:
        connection.close()


def unavailable():
    return JsonResponse({"error": "ROUTING_UNAVAILABLE"}, status=503)


def unauthorized():
    return JsonResponse({"error": "DEVICE_AUTH_REQUIRED"}, status=401,
                        headers={"WWW-Authenticate": 'Bearer realm="flagg-routing"'})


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
