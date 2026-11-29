import json
from datetime import timedelta
from io import StringIO
from uuid import uuid4
from unittest.mock import patch

from django.core.management import call_command
from django.test import TestCase, override_settings
from django.utils import timezone

from .models import Account, RouteTelemetry, RoutingDevice
from .routing_sessions import credential_digest


@override_settings(ADMIN_HOST="backend.flagg.test", ALLOWED_HOSTS=["backend.flagg.test", "testserver"])
class RouteTelemetryTests(TestCase):
    def setUp(self):
        self.account = Account.objects.create_user("telemetry-operator")
        self.token = "frt1_" + "a" * 43
        self.device = RoutingDevice.objects.create(
            account=self.account, platform="windows", peer_key="a" * 44,
            credential_digest=credential_digest(self.token),
        )
        path = {"medianMs": 50, "p95Ms": 56, "jitterMs": 4, "sent": 20, "replies": 19}
        self.event = {
            "eventId": str(uuid4()), "attemptId": str(uuid4()), "observedAt": timezone.now().isoformat(),
            "gameId": "counter-strike-2", "gameRegion": "sg", "kind": "route_check",
            "data": {"target": "steam-sdr-sg", "revision": "rev+1", "relayId": "in-blr-01",
                     "outcome": "relay_selected", "direct": path, "relay": {**path, "medianMs": 32}},
        }

    def post(self, rows, *, authenticated=True, host="backend.flagg.test"):
        auth = {"HTTP_AUTHORIZATION": "Bearer " + self.token} if authenticated else {}
        return self.client.post("/routing/v1/analytics/telemetry", rows, content_type="application/json",
                                HTTP_HOST=host, **auth)

    def test_authentication_idempotency_and_account_scoped_summary(self):
        self.assertEqual(self.post([self.event], authenticated=False).status_code, 401)
        self.assertEqual(self.post([self.event], host="testserver").status_code, 404)
        for _ in range(2):
            self.assertEqual(self.post([self.event]).json(), {"accepted": 1})
        row = RouteTelemetry.objects.get()
        self.assertEqual(row.device_id, self.device.pk)
        self.assertEqual(row.payload["medianImprovementMs"], 18)
        report = StringIO()
        call_command("route_telemetry", "--account", str(self.account.pk), stdout=report)
        self.assertEqual(json.loads(report.getvalue())["medianProbeImprovementMs"], 18)

    def test_never_compares_service_response_or_unpaired_probes(self):
        self.event["data"]["relay"]["replies"] = 7
        self.assertEqual(self.post([self.event]).status_code, 200)
        self.assertNotIn("medianImprovementMs", RouteTelemetry.objects.get().payload)
        sample = {**self.event, "eventId": str(uuid4()), "kind": "sample", "data": {
            "path": "direct", "relayId": None, "status": "service_response", "serviceRttMs": 23, "seconds": 30,
        }}
        self.assertEqual(self.post([sample]).status_code, 200)
        report = StringIO()
        call_command("route_telemetry", stdout=report)
        result = json.loads(report.getvalue())
        self.assertIsNone(result["medianProbeImprovementMs"])
        self.assertEqual(result["medianServiceResponseMs"], 23)

    def test_rejects_unknown_fields_invalid_metrics_and_excess_volume(self):
        self.assertEqual(self.post([{**self.event, "accountId": str(uuid4())}]).status_code, 400)
        self.assertEqual(self.post([{**self.event, "data": {**self.event["data"], "remoteIp": "8.8.8.8"}}]).status_code, 400)
        self.assertEqual(self.post([{**self.event, "observedAt": (timezone.now() - timedelta(days=31)).isoformat()}]).status_code, 400)
        with patch("platform_api.route_telemetry.MAX_EVENTS_PER_DAY", 0):
            self.assertEqual(self.post([self.event]).status_code, 429)
        self.assertFalse(RouteTelemetry.objects.exists())
