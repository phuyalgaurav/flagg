import json
import uuid
from unittest.mock import patch

from django.test import TestCase, override_settings
from django.urls import reverse

from .analytics import _read_report
from .models import Account, RoutingDevice
from .routing_sessions import credential_digest


@override_settings(ADMIN_HOST="backend.flagg.test", ALLOWED_HOSTS=["backend.flagg.test", "testserver"],
                   ROUTING_BROKER_TOKEN="b" * 43)
class PlayerAnalyticsTests(TestCase):
    host = {"HTTP_HOST": "backend.flagg.test"}
    credential = "frt1_" + "a" * 43

    @classmethod
    def setUpTestData(cls):
        cls.account = Account.objects.create_user("player-one")
        cls.other = Account.objects.create_user("player-two")
        cls.device = RoutingDevice.objects.create(account=cls.account, platform="windows", peer_key="fixture-key",
                                                  credential_digest=credential_digest(cls.credential))

    def report(self):
        session = {
            "id": str(uuid.uuid4()), "gameId": "valorant", "gameName": "VALORANT", "relayId": "in-blr-01",
            "relayLabel": "Bengaluru relay", "gameRegion": "in", "platform": "windows", "forwardingSeconds": 90,
            "firstConfirmedAt": "2026-11-20T12:00:00Z", "lastConfirmedAt": "2026-11-20T12:01:30Z", "intervals": 1,
        }
        return {"schemaVersion": 1, "sessions": 1, "forwardingSeconds": 90, "recentSessions": [session],
                "games": [{"id": "valorant", "name": "VALORANT", "sessions": 1, "forwardingSeconds": 90}],
                "days": [{"date": "2026-11-20", "forwardingSeconds": 90}],
                "window": {"days": 7, "zone": "Asia/Kathmandu", "startDate": "2026-11-14"}}

    @patch("platform_api.analytics._read_report")
    def test_player_dashboard_and_session_detail_use_the_signed_in_owner(self, broker):
        path = reverse("game_activity")
        self.assertEqual(self.client.get(path).status_code, 302)
        broker.assert_not_called()
        self.client.force_login(self.account)
        payload = self.report()
        broker.return_value = 200, payload
        response = self.client.get(path, {"accountId": self.other.pk})
        broker.assert_called_once_with(self.account.pk, 7, "Asia/Kathmandu", None)
        self.assertContains(response, "VALORANT")
        self.assertContains(response, "1m 30s")
        self.assertContains(response, "Daily values")
        self.assertIn("no-store", response.headers["Cache-Control"])

        session = payload["recentSessions"][0]
        report_path = reverse("game_session_report", args=[session["id"]])
        broker.return_value = 200, {"session": session}
        response = self.client.get(report_path)
        self.assertContains(response, "Bengaluru relay")
        self.assertContains(response, "No comparable direct and Flagg route measurements")
        broker.return_value = 404, None
        self.assertEqual(self.client.get(report_path).status_code, 404)
        broker.return_value = 503, None
        response = self.client.get(path)
        self.assertContains(response, "temporarily unavailable", status_code=503)

    @patch("platform_api.analytics._read_report")
    def test_native_bearer_binds_account_and_revocation(self, broker):
        path = reverse("native_analytics")
        auth = {"HTTP_AUTHORIZATION": f"Bearer {self.credential}", **self.host}
        self.assertEqual(self.client.get(path, HTTP_AUTHORIZATION=f"Bearer {self.credential}").status_code, 404)
        self.assertEqual(self.client.get(path, **self.host).status_code, 401)
        self.assertEqual(self.client.get(path, {"days": "500"}, **auth).status_code, 400)
        broker.assert_not_called()
        broker.return_value = 200, self.report()
        response = self.client.get(path, {"days": "30", "zone": "UTC", "accountId": self.other.pk}, **auth)
        broker.assert_called_once_with(self.account.pk, 30, "UTC", None)
        self.assertEqual(response.json()["schemaVersion"], 1)
        self.assertIn("private", response.headers["Cache-Control"])
        self.account.is_active = False
        self.account.save(update_fields=["is_active"])
        self.assertEqual(self.client.get(path, **auth).status_code, 401)

    @patch("platform_api.analytics.http.client.HTTPConnection")
    def test_loopback_client_distinguishes_missing_session_from_unavailable_service(self, connection):
        backend = connection.return_value.getresponse.return_value
        backend.status = 404
        backend.read.return_value = b"404 page not found"
        session_id = uuid.uuid4()
        self.assertEqual(_read_report(self.account.pk, 7, "UTC", session_id), (503, None))
        backend.read.return_value = json.dumps({"error": "SESSION_NOT_FOUND"}).encode()
        self.assertEqual(_read_report(self.account.pk, 7, "UTC", session_id), (404, None))
        backend.status = 200
        backend.read.return_value = b'{"schemaVersion":1,"sessions":0}'
        self.assertEqual(_read_report(self.account.pk, 7, "UTC")[0], 200)
        self.assertEqual(connection.call_args.args, ("127.0.0.1", 8082))
