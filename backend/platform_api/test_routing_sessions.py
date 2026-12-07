import base64
import io
import json
import uuid
from unittest.mock import patch

from django.core.management import call_command
from django.core.management.base import CommandError
from django.http import JsonResponse
from django.test import Client, TestCase, override_settings

from .models import Account, RoutingDevice
from .routing_sessions import control_request, credential_digest


HOST = "routing.example.test"
BASE = "/routing/v1/sessions/"


@override_settings(ADMIN_HOST=HOST, ALLOWED_HOSTS=[HOST, "testserver"], ROUTING_BROKER_TOKEN="b" * 64)
class RoutingBrokerTests(TestCase):
    def setUp(self):
        self.account = Account.objects.create_user("routing-operator")
        self.peer_key = base64.b64encode(b"p" * 32).decode()
        self.device_id, self.token = self.provision().split()
        self.start = {"requestId": str(uuid.uuid4()), "gameId": "minecraft-java",
                      "gameRegion": "in", "relayId": "in-blr-01"}

    def provision(self, platform="windows", peer_key=None, account=None, **options):
        output = io.StringIO()
        call_command("provision_routing_device", str((account or self.account).pk),
                     peer_key or self.peer_key, platform, stdout=output, **options)
        return output.getvalue().strip()

    def post(self, body, token=None, host=HOST):
        return self.client.post(BASE + "start", body, content_type="application/json",
                                headers={"Host": host, "Authorization": "Bearer " + (token or self.token)})

    @patch("platform_api.routing_sessions.control_request", return_value=JsonResponse({"state": "prepared"}))
    def test_device_identity_and_scope_come_from_database(self, control):
        for field in ("accountId", "deviceId", "peerKey", "platform", "canary", "paidUntil"):
            self.assertEqual(self.post({**self.start, field: "override"}).status_code, 400)
        control.assert_not_called()
        self.assertEqual(self.post(self.start, host="testserver").status_code, 404)
        reply = self.post(self.start)
        self.assertEqual(reply.status_code, 200)
        self.assertIn("no-store", reply.headers["Cache-Control"])
        control.assert_called_once_with("POST", "start", {
            **self.start, "accountId": str(self.account.pk), "deviceId": self.device_id,
            "platform": "windows", "peerKey": self.peer_key,
        })
        session = uuid.uuid4()
        response = self.client.get(BASE + str(session) + "?accountId=fake&deviceId=fake",
                                   headers={"Host": HOST, "Authorization": "Bearer " + self.token})
        self.assertEqual(response.status_code, 200)
        control.assert_called_with("GET", f"{session}?accountId={self.account.pk}&deviceId={self.device_id}")

    @patch("platform_api.routing_sessions.control_request")
    def test_device_rotation_revocation_and_inactive_account(self, control):
        device = RoutingDevice.objects.get(pk=self.device_id)
        self.assertEqual(device.credential_digest, credential_digest(self.token))
        new_id, new_token = self.provision().split()
        self.assertEqual(new_id, self.device_id)
        self.assertNotEqual(new_token, self.token)
        self.assertEqual(self.post(self.start).status_code, 401)
        self.provision(revoke=True)
        self.assertEqual(self.post(self.start, new_token).status_code, 401)
        _, current_token = self.provision().split()
        device.refresh_from_db()
        self.assertIsNone(device.revoked_at)
        self.account.is_active = False
        self.account.save()
        self.assertEqual(self.post(self.start, token=current_token).status_code, 401)
        self.assertEqual(self.post(self.start, token="frt1_" + "z" * 43).status_code, 401)
        control.assert_not_called()

    def test_peer_is_unique_and_operator_device_limit_is_enforced(self):
        other = Account.objects.create_user("other-operator")
        with self.assertRaisesMessage(CommandError, "already registered"):
            self.provision(account=other)
        keys = [base64.b64encode(bytes([index]) * 32).decode() for index in range(1, 4)]
        self.provision(peer_key=keys[0])
        self.provision(peer_key=keys[1])
        with self.assertRaisesMessage(CommandError, "three registered"):
            self.provision(peer_key=keys[2])

    def test_browser_enrollment_requires_own_account_and_csrf(self):
        browser = Client(enforce_csrf_checks=True)
        url = "/platform/api/v1/routing/devices/"
        body = {"platform": "windows", "peerKey": base64.b64encode(b"x" * 32).decode()}
        self.assertEqual(browser.get(url).status_code, 401)
        browser.force_login(self.account)
        token = browser.get(url).json()["csrfToken"]
        self.assertEqual(browser.post(url, body, content_type="application/json").status_code, 403)
        response = browser.post(url, body, content_type="application/json", headers={"X-CSRFToken": token})
        self.assertEqual(response.status_code, 201)
        self.assertTrue(response.json()["credential"].startswith("frt1_"))
        update = browser.post(url, body, content_type="application/json", headers={"X-CSRFToken": token})
        self.assertEqual(update.status_code, 409)

    @patch("platform_api.routing_sessions.http.client.HTTPConnection")
    def test_only_client_response_fields_cross_boundary(self, connection):
        reply = connection.return_value.getresponse.return_value
        reply.read.return_value = b'{"state":"prepared","clientGrant":"device-grant","signedCommand":"protected","sequence":3,"other":"private"}'
        reply.status = 200
        response = control_request("POST", "start", self.start)
        self.assertEqual(json.loads(response.content), {"state": "prepared", "clientGrant": "device-grant"})
        connection.assert_called_once_with("127.0.0.1", 8082, timeout=5)
        self.assertEqual(connection.return_value.request.call_args.kwargs["headers"]["Authorization"],
                         "Bearer " + "b" * 64)
        reply.status = 302
        self.assertEqual(control_request("GET", "status").status_code, 503)

    @patch("platform_api.routing_sessions.http.client.HTTPConnection")
    def test_routing_options_forward_only_device_platform_and_location_metadata(self, connection):
        url = "/routing/v2/games/counter-strike-2/routing-options?gameRegion=sg"
        self.assertEqual(self.client.get(url, headers={"Host": HOST}).status_code, 401)
        headers = {"Host": HOST, "Authorization": "Bearer " + self.token}
        self.assertEqual(self.client.get(url + "&gameRegion=in", headers=headers).status_code, 400)
        self.assertEqual(self.client.get(url, headers={**headers, "Host": "testserver"}).status_code, 404)
        connection.assert_not_called()
        reply = connection.return_value.getresponse.return_value
        reply.status = 200
        reply.read.return_value = json.dumps({
            "gameId": "counter-strike-2", "gameRegions": ["sg"],
            "relayLocations": [{"id": "auto", "label": "Automatic"}, {"id": "in", "label": "India", "relayEndpoint": "11.28.1.1:51820"}],
            "directAvailable": True, "nodes": [{"tunnelEndpoint": "11.28.1.1:51820"}],
        }).encode()
        result = self.client.get(url + "&platform=ios", headers=headers)
        self.assertEqual(result.status_code, 200)
        connection.return_value.request.assert_called_once()
        self.assertEqual(connection.return_value.request.call_args.args,
                         ("GET", "/internal/v2/games/counter-strike-2/routing-options?platform=windows&gameRegion=sg"))
        self.assertEqual(result.json()["relayLocations"][1], {"id": "in", "label": "India"})
        self.assertNotIn("nodes", result.json())
        self.assertIn("no-store", result.headers["Cache-Control"])

    @patch("platform_api.routing_sessions.http.client.HTTPConnection")
    def test_v2_sessions_cannot_take_client_relay_or_identity(self, connection):
        url = "/routing/v2/sessions/start"
        headers = {"Host": HOST, "Authorization": "Bearer " + self.token}
        body = {"requestId": str(uuid.uuid4()), "decisionToken": "d" * 43}
        for field in ("relayId", "accountId", "deviceId", "peerKey", "platform"):
            response = self.client.post(url, {**body, field: "override"},
                                        content_type="application/json", headers=headers)
            self.assertEqual(response.status_code, 400)
        connection.assert_not_called()
        reply = connection.return_value.getresponse.return_value
        reply.status = 200
        reply.read.return_value = b'{"state":"prepared","profileId":"approved","signedCommand":"private"}'
        response = self.client.post(url, body, content_type="application/json", headers=headers)
        self.assertEqual(response.json(), {"state": "prepared", "profileId": "approved"})
        submitted = connection.return_value.request.call_args
        self.assertEqual(submitted.args, ("POST", "/internal/v2/sessions/start"))
        self.assertEqual(json.loads(submitted.kwargs["body"]), {
            **body, "accountId": str(self.account.pk), "deviceId": self.device_id,
            "peerKey": self.peer_key, "platform": "windows",
        })
