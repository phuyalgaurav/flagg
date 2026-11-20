import json
from datetime import timedelta
from hashlib import sha256
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from django.core.management import CommandError, call_command
from django.test import TestCase
from django.utils import timezone

from .match_destinations import approve_capture, collector_document, import_report
from .models import MatchDestination, MatchDestinationCapture


def report(*, age=timedelta(minutes=5), address="11.28.0.10"):
    return {
        "gameId": "valorant",
        "platform": "windows",
        "gameRegion": "in",
        "capturedAt": (timezone.now() - age).isoformat(),
        "attribution": "windows-process-audit",
        "candidates": [
            {"address": address, "protocol": "udp", "port": 7400, "sharedServicePort": False,
             "matches": [{"match": "match-b", "sent": 19, "received": 24},
                         {"match": "match-a", "sent": 15, "received": 17}]},
            {"address": "11.28.0.11", "protocol": "udp", "port": 7500, "sharedServicePort": False,
             "matches": [{"match": "match-b", "sent": 12, "received": 20}]},
        ],
    }


class MatchDestinationTests(TestCase):
    def test_reports_store_each_exact_endpoint_and_reimport_idempotently(self):
        payload = report()
        capture, created = import_report(json.dumps(payload))
        self.assertTrue(created)
        payload["candidates"][0]["matches"].reverse()
        payload["candidates"].reverse()
        repeat, created = import_report(json.dumps(payload))
        self.assertFalse(created)
        self.assertEqual(capture, repeat)
        self.assertEqual(MatchDestinationCapture.objects.count(), 1)
        self.assertEqual(MatchDestination.objects.count(), 2)
        match = capture.destinations.get(address="11.28.0.10", protocol="udp", port=7400)
        self.assertEqual([item["match"] for item in match.matches], ["match-a", "match-b"])
        with self.assertRaisesRegex(ValueError, "No current reviewed"):
            collector_document("valorant-in")

    def test_invalid_reports_leave_no_partial_log(self):
        for address in ("127.0.0.1", "192.168.0.1", "168.63.129.16", "224.1.1.1", "2001:db8::1"):
            with self.subTest(address=address), self.assertRaises(ValueError):
                import_report(json.dumps(report(address=address)))
        payload = report()
        payload["candidates"].append(payload["candidates"][0])
        with self.assertRaisesRegex(ValueError, "repeats a destination"):
            import_report(json.dumps(payload))
        self.assertEqual(MatchDestinationCapture.objects.count(), 0)
        self.assertEqual(MatchDestination.objects.count(), 0)

    def test_approve_selected_destinations_and_export_latest_review(self):
        first, _ = import_report(json.dumps(report()))
        second, _ = import_report(json.dumps(report(address="11.28.0.12")))
        original = first.destinations.get(address="11.28.0.10")
        rotated = second.destinations.get(address="11.28.0.12")
        with self.assertRaisesRegex(ValueError, "belong to the capture"):
            approve_capture(first.pk, "valorant-in", [rotated.pk], "qa-match-proof", 24)
        review = approve_capture(first.pk, "valorant-in", [original.pk], "qa-match-proof", 24)
        self.assertEqual(collector_document("valorant-in")["revision"], review.revision)
        review = approve_capture(second.pk, "valorant-in", [rotated.pk], "qa-match-proof", 2)
        self.assertEqual(collector_document("valorant-in"), {
            "profile": "valorant-in", "revision": review.revision, "capturedAt": second.captured_at.isoformat(),
            "verifiedAt": review.verified_at.isoformat(), "validUntil": review.valid_until.isoformat(),
            "evidence": "qa-match-proof", "targets": [{"address": "11.28.0.12", "protocol": "udp", "port": 7400}],
        })
        with patch("platform_api.match_destinations.timezone.now", return_value=review.valid_until):
            with self.assertRaisesRegex(ValueError, "No current reviewed"):
                collector_document("valorant-in")

    def test_old_capture_is_kept_but_cannot_be_approved(self):
        capture, _ = import_report(json.dumps(report(age=timedelta(days=8))))
        with self.assertRaisesRegex(ValueError, "too old"):
            approve_capture(capture.pk, "valorant-in", [capture.destinations.first().pk], "qa-match-proof", 24)

    def test_command_import_approve_export(self):
        with TemporaryDirectory() as directory:
            path = Path(directory) / "capture.json"
            path.write_text(json.dumps(report()))
            output = StringIO()
            call_command("match_destinations", "import", str(path), stdout=output)
        imported = json.loads(output.getvalue())
        self.assertTrue(imported["created"])
        with self.assertRaises(CommandError):
            call_command("match_destinations", "export", "valorant-in", stdout=StringIO())
        call_command("match_destinations", "approve", str(imported["captureId"]), "--profile", "valorant-in",
                     "--endpoint", str(imported["destinations"][0]["id"]), "--evidence", "qa-match-proof",
                     stdout=StringIO())
        output = StringIO()
        call_command("match_destinations", "export", "valorant-in", stdout=output)
        self.assertEqual(json.loads(output.getvalue())["targets"],
                         [{"address": "11.28.0.10", "protocol": "udp", "port": 7400}])

    def test_relay_query_returns_only_approved_current_endpoints(self):
        token = "test-destination-reader-abcd123456"
        with self.settings(
            ADMIN_HOST="backend.flagg.test", ALLOWED_HOSTS=["backend.flagg.test", "testserver"],
            DESTINATION_READ_TOKEN_SHA256=sha256(token.encode()).hexdigest(),
        ):
            url = "/routing/v1/destinations/valorant-in/"
            host = {"HTTP_HOST": "backend.flagg.test"}
            auth = {"HTTP_AUTHORIZATION": f"Bearer {token}"}
            self.assertEqual(self.client.get(url, **host).status_code, 401)
            self.assertEqual(self.client.get(url, **auth).status_code, 404)
            self.assertEqual(self.client.get(url, **host, **auth).status_code, 404)
            capture, _ = import_report(json.dumps(report()))
            self.assertEqual(self.client.get(url, **host, **auth).status_code, 404)
            endpoint = capture.destinations.first()
            review = approve_capture(capture.pk, "valorant-in", [endpoint.pk], "qa-match-proof", 24)
            response = self.client.get(url, **host, **auth)
            self.assertEqual(response.status_code, 200)
            self.assertIn("no-store", response.headers["Cache-Control"])
            self.assertEqual(response.json(), collector_document("valorant-in"))
            self.assertEqual(self.client.post(url, **host, **auth).status_code, 405)
            with patch("platform_api.match_destinations.timezone.now", return_value=review.valid_until):
                self.assertEqual(self.client.get(url, **host, **auth).status_code, 404)
