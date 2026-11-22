from datetime import timedelta
from unittest.mock import patch
from uuid import uuid4

from django.test import Client, TestCase, override_settings
from django.urls import reverse
from django.utils import timezone

from . import commerce, wallets
from .catalog import PLANS
from .models import Account, Order, PaymentEvent


@override_settings(DEBUG=True, PAYMENT_MODE="sandbox", ESEWA_CODE="TEST", ESEWA_SECRET="test-secret", KHALTI_KEY="test-key")
class CommerceTests(TestCase):
    def setUp(self):
        self.owner = Account.objects.create_user("owner")
        self.client.force_login(self.owner)

    def reserve(self, plan="weekly", provider="esewa"):
        return commerce.reserve(self.owner, uuid4(), PLANS[plan], provider)[0]

    def test_checkout_requires_csrf_and_uses_idempotent_plan_snapshot(self):
        client = Client(enforce_csrf_checks=True)
        client.force_login(self.owner)
        url = reverse("checkout")
        page = client.get(url, {"plan": "half-year"})
        attempt = page.context["attempt"]
        csrf = client.cookies["flagg_csrf"].value
        data = {"attempt": attempt, "plan": "half-year", "provider": "esewa", "amount": "1"}
        self.assertEqual(client.post(url, data).status_code, 403)
        first = client.post(url, data, headers={"X-CSRFToken": csrf})
        duplicate = client.post(url, data, headers={"X-CSRFToken": csrf})
        mismatch = client.post(url, {**data, "plan": "weekly"}, headers={"X-CSRFToken": csrf})
        order = Order.objects.get()
        self.assertRedirects(first, reverse("esewa_handoff", args=[order.id]))
        self.assertEqual(duplicate["Location"], first["Location"])
        self.assertEqual(mismatch.status_code, 409)
        self.assertEqual((order.amount_minor, order.duration_days, order.currency), (99900, 180, "NPR"))

    def test_esewa_opens_each_transaction_once_and_preserves_the_original_order(self):
        client = Client(enforce_csrf_checks=True)
        client.force_login(self.owner)
        order = self.reserve()
        handoff = reverse("esewa_handoff", args=[order.id])
        status = reverse("payment_return", args=[order.id])
        self.assertContains(client.get(handoff), "Open eSewa")
        self.assertContains(client.get(handoff), "Open eSewa")
        self.assertEqual(client.post(handoff).status_code, 403)
        csrf = client.cookies["flagg_csrf"].value
        response = client.post(handoff, headers={"X-CSRFToken": csrf})
        self.assertContains(response, "data-wallet-forward")
        self.assertEqual(response.context["fields"]["transaction_uuid"], str(order.id))
        self.assertRedirects(client.get(handoff), status)
        self.assertRedirects(client.post(handoff, headers={"X-CSRFToken": csrf}), status)
        self.assertRedirects(client.get(reverse("resume_wallet", args=[order.id])), status)
        self.assertContains(client.get(status), "Start a new checkout")
        retry = self.reserve()
        self.assertNotEqual(retry.id, order.id)
        order.refresh_from_db()
        self.assertEqual(order.status, Order.Status.PENDING)

    @patch("platform_api.wallets.request_json")
    def test_browser_return_and_wrong_amount_cannot_settle(self, request_json):
        order = self.reserve()
        url = reverse("payment_return", args=[order.id])
        self.assertEqual(self.client.get(url, {"status": "COMPLETE", "amount": "149"}).status_code, 200)
        request_json.assert_not_called()
        request_json.return_value = {
            "status": "COMPLETE", "ref_id": "tx-one", "product_code": "TEST",
            "transaction_uuid": str(order.id), "total_amount": "1",
        }
        self.assertContains(self.client.post(url), "wallet status is unavailable")
        order.refresh_from_db()
        self.assertEqual(order.status, Order.Status.PENDING)
        self.assertIsNone(commerce.access_until(self.owner))

    @patch("platform_api.wallets.request_json")
    def test_duplicate_payment_refund_and_other_account(self, request_json):
        order = self.reserve()
        request_json.return_value = {
            "status": "COMPLETE", "ref_id": "tx-one", "product_code": "TEST",
            "transaction_uuid": str(order.id), "total_amount": "149.0",
        }
        url = reverse("payment_return", args=[order.id])
        self.client.post(url)
        self.client.post(url)
        self.assertEqual(request_json.call_count, 1)
        order.refresh_from_db()
        self.assertEqual(commerce.access_until(self.owner), order.settled_at + timedelta(days=7))
        commerce.record_verification(order, wallets.Verification(Order.Status.PENDING))
        self.assertEqual(PaymentEvent.objects.count(), 1)

        another = self.reserve()
        request_json.return_value["transaction_uuid"] = str(another.id)
        with self.assertRaises(wallets.WalletError):
            commerce.reconcile(another)
        another.refresh_from_db()
        self.assertEqual(another.status, Order.Status.PENDING)

        request_json.return_value["transaction_uuid"] = str(order.id)
        request_json.return_value["status"] = "FULL_REFUND"
        Order.objects.filter(pk=order.pk).update(checked_at=timezone.now() - timedelta(minutes=1))
        self.client.post(url)
        commerce.record_verification(order, wallets.paid("tx-one"))
        order.refresh_from_db()
        self.assertEqual(order.status, Order.Status.REFUNDED)
        self.assertIsNone(commerce.access_until(self.owner))
        self.client.force_login(Account.objects.create_user("other"))
        self.assertEqual(self.client.post(url).status_code, 404)

    @patch("platform_api.wallets.request_json")
    def test_khalti_uses_saved_checkout_reference(self, request_json):
        request_json.return_value = {
            "pidx": "sandbox-ref", "payment_url": "https://test-pay.khalti.com/?pidx=sandbox-ref",
        }
        url = reverse("checkout")
        data = {"attempt": uuid4(), "plan": "monthly", "provider": "khalti"}
        first = self.client.post(url, data)
        self.assertEqual(first["Location"], request_json.return_value["payment_url"])
        self.assertEqual(self.client.post(url, data)["Location"], first["Location"])
        self.assertEqual(request_json.call_count, 1)
        order = Order.objects.get()
        self.assertEqual(order.checkout_reference, "sandbox-ref")
        request_json.return_value = {
            "pidx": "sandbox-ref", "total_amount": 29900, "status": "Completed",
            "refunded": False, "transaction_id": "sandbox-txn",
        }
        status = reverse("payment_return", args=[order.id])
        response = self.client.post(status + "?pidx=forged")
        self.assertRedirects(response, status)
        order.refresh_from_db()
        self.assertEqual(order.status, Order.Status.PAID)
        self.assertEqual(order.transaction_reference, "sandbox-txn")

    def test_valid_purchase_stacks_and_refund_rebuilds_access(self):
        first = self.reserve()
        second = self.reserve("monthly")
        first = commerce.record_verification(first, wallets.paid("a"))
        second = commerce.record_verification(second, wallets.paid("b"))
        self.assertEqual(commerce.access_until(self.owner), first.settled_at + timedelta(days=37))
        commerce.record_verification(first, wallets.Verification(Order.Status.REFUNDED))
        self.assertEqual(commerce.access_until(self.owner), second.settled_at + timedelta(days=30))

    @patch("platform_api.wallets.request_json")
    def test_resume_uses_saved_reference_without_reinitiating(self, request_json):
        order = self.reserve(provider="khalti")
        order.checkout_reference = "sandbox-ref"
        order.checkout_url = "https://test-pay.khalti.com/?pidx=sandbox-ref"
        order.save(update_fields=["checkout_reference", "checkout_url"])
        url = reverse("resume_wallet", args=[order.id])
        self.assertEqual(self.client.get(url)["Location"], order.checkout_url)
        request_json.assert_not_called()
        self.client.force_login(Account.objects.create_user("different-owner"))
        self.assertEqual(self.client.get(url).status_code, 404)
        self.client.force_login(self.owner)
        order.checkout_url = "https://different.example/?pidx=sandbox-ref"
        order.save(update_fields=["checkout_url"])
        self.assertRedirects(self.client.get(url), reverse("payment_return", args=[order.id]))

    def test_receipt_requires_verified_settlement_and_remains_after_refund(self):
        order = self.reserve("half-year")
        url = reverse("receipt", args=[order.id])
        self.assertEqual(self.client.get(url).status_code, 404)
        self.assertNotContains(self.client.get(reverse("receipts")), str(order.id))
        commerce.record_verification(order, wallets.paid("wallet-reference"))
        receipt = self.client.get(url)
        self.assertContains(receipt, "NPR 999.00")
        self.assertContains(receipt, "180 days")
        self.assertContains(receipt, "wallet-reference")
        self.assertIn("private", receipt["Cache-Control"])
        self.assertContains(self.client.get(reverse("receipts")), str(order.id))

        commerce.record_verification(order, wallets.Verification(Order.Status.REFUNDED))
        self.assertContains(self.client.get(url), "The wallet confirmed a full refund")
        self.client.force_login(Account.objects.create_user("other-receipts"))
        self.assertEqual(self.client.get(url).status_code, 404)
        self.assertNotContains(self.client.get(reverse("receipts")), str(order.id))

    def test_catalog_discloses_available_wallets_without_credentials(self):
        response = self.client.get(reverse("catalog"))
        self.assertEqual(response.json()["wallets"], [
            {"id": "esewa", "label": "eSewa"}, {"id": "khalti", "label": "Khalti"},
        ])
        self.assertNotContains(response, "test-secret")
        self.assertNotContains(response, "test-key")


class VercelEdgeTests(TestCase):
    def test_only_the_production_deployment_can_reach_private_routes(self):
        from types import SimpleNamespace

        import jwt
        from cryptography.hazmat.primitives.asymmetric import rsa

        private_key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
        key = SimpleNamespace(key_id="test-key", key=private_key.public_key())
        now = timezone.now()
        payload = {
            "iss": "https://oidc.vercel.com/example-team",
            "aud": "https://vercel.com/example-team",
            "sub": "owner:example-team:project:flagg-platform:environment:production",
            "iat": now,
            "exp": now + timedelta(minutes=10),
        }
        with override_settings(VERCEL_TEAM_SLUG="example-team", VERCEL_PROJECT_NAME="flagg-platform"):
            with patch("jwt.PyJWKClient.get_signing_keys", return_value=[key]) as signing_keys:
                path = reverse("catalog")
                client = Client()
                self.assertEqual(client.get("/platform/readyz").status_code, 200)
                self.assertEqual(client.get(path).status_code, 404)
                signing_keys.assert_not_called()

                for overrides, expected in [
                    ({}, 200),
                    ({"sub": payload["sub"].replace("production", "preview")}, 404),
                    ({"aud": "https://vercel.com/different-team"}, 404),
                    ({"exp": now - timedelta(seconds=1)}, 404),
                ]:
                    token = jwt.encode(payload | overrides, private_key, algorithm="RS256", headers={"kid": "test-key"})
                    self.assertEqual(client.get(path, headers={"X-Flagg-Vercel-Token": token}).status_code, expected)
