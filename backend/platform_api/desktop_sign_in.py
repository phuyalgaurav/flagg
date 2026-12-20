"""Connect the Windows app to the account authenticated on the Flagg website."""

import base64
import hashlib
import json
import re
import secrets
from datetime import timedelta
from hmac import compare_digest
from urllib.parse import urlencode
from uuid import UUID

from django.conf import settings
from django.contrib.auth import logout
from django.core import signing
from django.db import transaction
from django.http import JsonResponse
from django.shortcuts import redirect
from django.urls import reverse
from django.utils import timezone
from django.views.decorators.cache import never_cache
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_GET, require_POST, require_http_methods

from .catalog import CONTRACT
from .commerce import access_until
from .models import DesktopSignInGrant, RoutingDevice
from .routing_sessions import EnrollmentError, credential_digest, device_for_request, enroll_device, unauthorized
from .views import render_page


TOKEN = re.compile(r"[A-Za-z0-9_-]{43}")
VERIFIER = re.compile(r"[A-Za-z0-9._~-]{43,128}")
LOOPBACK = re.compile(r"http://127\.0\.0\.1:([1-9][0-9]{0,4})/oauth/callback")
REQUEST_SALT = "flagg.desktop.connect.v1"
REQUEST_SECONDS = 300
GRANT_SECONDS = 60


def valid_redirect(uri):
    match = LOOPBACK.fullmatch(uri)
    return match is not None and 1024 <= int(match[1]) <= 65535


def connect_page(request, *, status=200, **context):
    response = render_page(request, "desktop_connect", **context)
    response.status_code = status
    response["Referrer-Policy"] = "same-origin"
    return response


def sign_connect_request(query):
    state = query.get("state", "")
    challenge = query.get("code_challenge", "")
    uri = query.get("redirect_uri", "")
    if (query.get("response_type") != "code" or query.get("platform") != "windows"
            or query.get("code_challenge_method") != "S256"
            or not TOKEN.fullmatch(state) or not TOKEN.fullmatch(challenge) or not valid_redirect(uri)):
        return None
    return signing.dumps([state, challenge, uri], salt=REQUEST_SALT)


def connect_destination(ticket):
    return reverse("desktop_connect") + "?" + urlencode({"request": ticket})


@never_cache
@require_GET
def preview_entry(request):
    ticket = sign_connect_request(request.GET)
    if ticket is None:
        return connect_page(request, status=400, expired=True)
    response = redirect(settings.SITE_ORIGIN + connect_destination(ticket))
    response["Referrer-Policy"] = "no-referrer"
    return response


@never_cache
@require_http_methods(["GET", "POST"])
def connect(request):
    ticket = request.POST.get("request", "") if request.method == "POST" else request.GET.get("request", "")
    if request.method == "GET" and not ticket:
        ticket = sign_connect_request(request.GET)
        if ticket is None:
            return connect_page(request, status=400, expired=True)
        return redirect(connect_destination(ticket))

    try:
        if len(ticket) > 512:
            raise signing.BadSignature()
        state, challenge, uri = signing.loads(ticket, salt=REQUEST_SALT, max_age=REQUEST_SECONDS)
    except signing.BadSignature:
        return connect_page(request, status=400, expired=True)

    destination = connect_destination(ticket)
    sign_in = reverse("sign_in") + "?" + urlencode({"next": destination})
    if not request.user.is_authenticated:
        return redirect(sign_in)
    if request.method == "GET":
        return connect_page(request, ticket=ticket)
    if request.POST.get("action") == "switch":
        logout(request)
        return redirect(sign_in)
    if request.POST.get("action") != "approve":
        return connect_page(request, status=400, expired=True)

    now = timezone.now()
    DesktopSignInGrant.objects.filter(expires_at__lt=now).delete()
    code = secrets.token_urlsafe(32)
    DesktopSignInGrant.objects.create(
        digest=credential_digest(code), account=request.user, state=state, challenge=challenge,
        redirect_uri=uri, expires_at=now + timedelta(seconds=GRANT_SECONDS),
    )
    response = redirect(uri + "?" + urlencode({"state": state, "code": code}))
    response["Referrer-Policy"] = "no-referrer"
    return response


def invalid_exchange():
    return JsonResponse({"error": "INVALID_DESKTOP_SIGN_IN"}, status=400)


@csrf_exempt
@never_cache
@require_POST
def exchange(request, *, legacy=False):
    if request.content_type != "application/json" or len(request.body) > 2048:
        return invalid_exchange()
    try:
        body = json.loads(request.body)
        fields = {"code", "codeVerifier", "state", "redirectUri", "platform", "peerKey"}
        if not legacy:
            fields.add("installationId")
        if not isinstance(body, dict):
            return invalid_exchange()
        replace_peer_key = body.pop("replacePeerKey", False) if not legacy else False
        if (body.keys() != fields or not isinstance(replace_peer_key, bool)
                or not all(isinstance(value, str) for value in body.values())):
            return invalid_exchange()
        installation = None if legacy else UUID(body["installationId"])
        if (body["platform"] != "windows" or (installation is not None and installation.version != 4)
                or not TOKEN.fullmatch(body["code"]) or not TOKEN.fullmatch(body["state"])
                or not VERIFIER.fullmatch(body["codeVerifier"]) or not valid_redirect(body["redirectUri"])):
            return invalid_exchange()
    except (ValueError, TypeError):
        return invalid_exchange()

    digest = hashlib.sha256(body["codeVerifier"].encode("ascii")).digest()
    challenge = base64.urlsafe_b64encode(digest).decode("ascii").rstrip("=")
    with transaction.atomic():
        grant = DesktopSignInGrant.objects.select_for_update().filter(
            pk=credential_digest(body["code"]), expires_at__gt=timezone.now(),
        ).first()
        if (grant is None or not compare_digest(grant.challenge, challenge)
                or not compare_digest(grant.state, body["state"]) or grant.redirect_uri != body["redirectUri"]):
            return invalid_exchange()
        grant.delete()
        try:
            device_id, token = enroll_device(
                grant.account_id, body["peerKey"], RoutingDevice.Platform.WINDOWS,
                rotate=True, desktop_installation=installation, replace_peer_key=replace_peer_key,
            )
        except EnrollmentError as error:
            status = 409 if str(error) == "DEVICE_LIMIT" else 400
            return JsonResponse({"error": str(error)}, status=status)
        device = RoutingDevice.objects.get(pk=device_id)
        account = device.account
        response = {
            "accountId": str(account.pk), "email": account.email,
            "deviceId": str(device_id), "credential": token, "peerKey": device.peer_key,
        }
        if legacy:
            response["accessToken"] = token
        return JsonResponse(response)


@never_cache
@require_GET
def legacy_snapshot(request, *, resource):
    device = device_for_request(request)
    if device is None or device.platform != RoutingDevice.Platform.WINDOWS:
        return unauthorized()
    account = device.account
    if resource == "devices":
        devices = account.routing_devices.order_by("id").values("id", "platform", "peer_key", "revoked_at")
        return JsonResponse({"devices": list(devices)})
    return JsonResponse({
        "id": str(account.pk), "email": account.email, "accessUntil": access_until(account),
        "maxDevices": CONTRACT["maxDevices"],
    })


@never_cache
@require_GET
def access(request):
    device = device_for_request(request)
    if device is None:
        return unauthorized()
    account = device.account
    devices = account.routing_devices.filter(revoked_at__isnull=True).order_by("id").values("id", "platform")
    return JsonResponse({
        "accountId": str(account.pk), "email": account.email, "deviceId": str(device.pk),
        "paidUntil": access_until(account), "freeRemainingSeconds": None,
        "maxDevices": CONTRACT["maxDevices"], "checkedAt": timezone.now(),
        "devices": list(devices),
    })
