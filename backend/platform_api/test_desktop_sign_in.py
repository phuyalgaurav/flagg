import base64
import hashlib
import json
import re
from datetime import timedelta
from urllib.parse import parse_qs, urlsplit
from uuid import uuid4

from django.test import Client, TestCase, override_settings
from django.urls import reverse
from django.utils import timezone

from .models import Account, DesktopSignInGrant, RoutingDevice


class DesktopSignInTests(TestCase):
    def setUp(self):
        self.account = Account.objects.create_user("player", email="player@example.test")
        self.browser = Client(enforce_csrf_checks=True)
        self.installation = str(uuid4())
        self.verifier = "v" * 43
        self.state = "s" * 43
        self.uri = "http://127.0.0.1:49152/oauth/callback"
        challenge = hashlib.sha256(self.verifier.encode()).digest()
        self.authorization = {
            "platform": "windows", "response_type": "code", "code_challenge_method": "S256",
            "redirect_uri": self.uri, "state": self.state,
            "code_challenge": base64.urlsafe_b64encode(challenge).decode().rstrip("="),
        }

    def connect_url(self):
        response = self.browser.get(reverse("desktop_connect"), self.authorization, secure=True)
        self.assertEqual(response.status_code, 302)
        return response.url

    def approve(self, url):
        page = self.browser.get(url, secure=True)
        self.assertContains(page, self.account.email)
        ticket = parse_qs(urlsplit(url).query)["request"][0]
        form = {"action": "approve", "request": ticket}
        self.assertEqual(self.browser.post(reverse("desktop_connect"), form, secure=True).status_code, 403)
        form["csrfmiddlewaretoken"] = re.search(rb'name="csrfmiddlewaretoken" value="([A-Za-z0-9]+)"', page.content)[1].decode()
        response = self.browser.post(reverse("desktop_connect"), form, secure=True, HTTP_ORIGIN="https://testserver")
        self.assertEqual(response.status_code, 302)
        self.assertTrue(response.url.startswith(self.uri + "?"))
        self.assertEqual(response["Referrer-Policy"], "no-referrer")
        result = parse_qs(urlsplit(response.url).query)
        self.assertEqual(result["state"], [self.state])
        return {
            "code": result["code"][0], "codeVerifier": self.verifier, "state": self.state,
            "redirectUri": self.uri, "platform": "windows", "installationId": self.installation,
            "peerKey": base64.b64encode(b"a" * 32).decode(),
        }

    def exchange(self, payload):
        return self.client.post(reverse("desktop_exchange"), json.dumps(payload), content_type="application/json", secure=True)

    def test_website_sign_in_return_and_single_use_device_exchange(self):
        url = self.connect_url()
        signed_out = self.browser.get(url, secure=True)
        self.assertEqual(urlsplit(signed_out.url).path, reverse("sign_in"))
        self.assertEqual(parse_qs(urlsplit(signed_out.url).query)["next"], [url])
        self.browser.force_login(self.account)
        payload = self.approve(url)
        self.assertEqual(self.exchange({**payload, "codeVerifier": "b" * 43}).status_code, 400)
        self.assertEqual(self.exchange({**payload, "state": "b" * 43}).status_code, 400)
        self.assertEqual(self.exchange({**payload, "redirectUri": self.uri.replace("49152", "49153")}).status_code, 400)
        response = self.exchange(payload)
        self.assertEqual(response.status_code, 200)
        device = response.json()
        self.assertEqual(device["accountId"], str(self.account.pk))
        self.assertEqual(self.exchange(payload).status_code, 400)

        access_url = reverse("desktop_access")
        self.assertEqual(self.client.get(access_url, secure=True).status_code, 401)
        snapshot = self.client.get(access_url, secure=True, HTTP_AUTHORIZATION="Bearer " + device["credential"])
        self.assertEqual(snapshot.json()["devices"], [{"id": device["deviceId"], "platform": "windows"}])
        self.assertIsNone(snapshot.json()["freeRemainingSeconds"])
        self.assertNotIn("credential", snapshot.json())

        retry = self.approve(self.connect_url())
        retry["peerKey"] = base64.b64encode(b"b" * 32).decode()
        reconnected = self.exchange(retry).json()
        self.assertEqual(reconnected["deviceId"], device["deviceId"])
        self.assertEqual(reconnected["peerKey"], device["peerKey"])
        self.assertEqual(RoutingDevice.objects.count(), 1)
        self.assertEqual(self.client.get(access_url, secure=True, HTTP_AUTHORIZATION="Bearer " + device["credential"]).status_code, 401)

    def test_signed_in_installation_can_explicitly_replace_its_peer(self):
        self.browser.force_login(self.account)
        original = self.exchange(self.approve(self.connect_url())).json()
        new_peer = base64.b64encode(b"n" * 32).decode()
        payload = {**self.approve(self.connect_url()), "peerKey": new_peer, "replacePeerKey": True}
        changed = self.exchange(payload)
        self.assertEqual(changed.status_code, 200)
        self.assertEqual(changed.json()["deviceId"], original["deviceId"])
        self.assertEqual(changed.json()["peerKey"], new_peer)
        self.assertEqual(RoutingDevice.objects.get().peer_key, new_peer)
        self.assertEqual(self.client.get(
            reverse("desktop_access"), secure=True, HTTP_AUTHORIZATION="Bearer " + original["credential"],
        ).status_code, 401)

    def test_rejects_invalid_redirect_and_expired_code(self):
        for uri in ("https://example.test/oauth/callback", "http://localhost:49152/oauth/callback",
                    "http://127.0.0.1:49152@outside.test/oauth/callback", self.uri + "?extra=1"):
            response = self.browser.get(reverse("desktop_connect"), {**self.authorization, "redirect_uri": uri}, secure=True)
            self.assertEqual(response.status_code, 400)
        self.browser.force_login(self.account)
        payload = self.approve(self.connect_url())
        DesktopSignInGrant.objects.update(expires_at=timezone.now() - timedelta(seconds=1))
        self.assertEqual(self.exchange(payload).status_code, 400)
        self.assertEqual(RoutingDevice.objects.count(), 0)

    @override_settings(
        ADMIN_HOST="backend.flagg.test",
        ALLOWED_HOSTS=["testserver", "backend.flagg.test", "127.0.0.1"],
        SITE_ORIGIN="https://flagg.test",
        VERCEL_TEAM_SLUG="example-team",
        VERCEL_PROJECT_NAME="flagg-platform",
    )
    def test_released_preview_uses_device_credentials_on_the_backend_host(self):
        native = Client()
        entry = "/platform/oauth/google/desktop/"
        self.assertEqual(entry, reverse("desktop_preview_entry"))
        local = {"HTTP_HOST": "127.0.0.1", "secure": True}
        self.assertEqual(native.get(entry, **local).status_code, 400)
        response = native.get(entry, self.authorization, **local)
        self.assertEqual(response.status_code, 302)
        destination = urlsplit(response.url)
        self.assertEqual(destination.scheme, "https")
        self.assertEqual(destination.hostname, "flagg.test")
        self.assertEqual(destination.path, reverse("desktop_connect"))
        self.assertEqual(set(parse_qs(destination.query)), {"request"})
        self.assertEqual(response["Referrer-Policy"], "no-referrer")
        malformed = {**self.authorization, "redirect_uri": "https://outside.test/oauth/callback"}
        self.assertEqual(native.get(entry, malformed, **local).status_code, 400)

        # The browser receives a website session behind the trusted edge.
        with override_settings(VERCEL_TEAM_SLUG="", VERCEL_PROJECT_NAME=""):
            self.browser = Client(enforce_csrf_checks=True)
            self.browser.force_login(self.account)
            payload = self.approve(destination.path + "?" + destination.query)
        del payload["installationId"]

        host = {"HTTP_HOST": "backend.flagg.test", "secure": True}
        path = reverse("desktop_legacy_exchange")
        self.assertEqual(native.post(path, payload, content_type="application/json", secure=True).status_code, 404)
        wrong = {**payload, "codeVerifier": "b" * 43}
        self.assertEqual(native.post(path, wrong, content_type="application/json", **host).status_code, 400)
        result = native.post(path, payload, content_type="application/json", **host)
        self.assertEqual(result.status_code, 200)
        credential = result.json()["credential"]
        self.assertEqual(result.json()["accessToken"], credential)
        self.assertEqual(native.post(path, payload, content_type="application/json", **host).status_code, 400)

        account_path = reverse("desktop_legacy_account")
        self.assertEqual(native.get(account_path, **host).status_code, 401)
        auth = {**host, "HTTP_AUTHORIZATION": "Bearer " + credential}
        self.assertEqual(native.get(account_path, **auth).json()["id"], str(self.account.pk))
        directory = native.get(reverse("desktop_legacy_devices"), **auth).json()["devices"]
        self.assertEqual([row["peer_key"] for row in directory], [payload["peerKey"]])
        self.assertEqual(native.get(reverse("account_json"), **auth).status_code, 404)
