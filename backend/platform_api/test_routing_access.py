from datetime import timedelta
from unittest.mock import patch
from uuid import uuid4

from django.test import TestCase, override_settings
from django.urls import reverse
from django.utils import timezone

from . import commerce, wallets
from .catalog import PLANS
from .models import Account, Order


@override_settings(DEBUG=True, PAYMENT_MODE="sandbox", ROUTING_ACCESS_TOKEN="test_token_" + "x" * 32)
class RoutingAccessTests(TestCase):
    def setUp(self):
        self.account = Account.objects.create_user("routing-test")
        self.url = reverse("routing_access", args=[self.account.pk])
        self.headers = {"HTTP_HOST": "127.0.0.1", "HTTP_AUTHORIZATION": "Bearer test_token_" + "x" * 32}

    def order(self, mode):
        return Order.objects.create(
            account=self.account, attempt=uuid4(), plan_id="weekly", plan_name="Weekly",
            duration_days=7, amount_minor=14900, currency="NPR", provider=Order.Provider.ESEWA,
            mode=mode, status=Order.Status.PAID, settled_at=timezone.now() - timedelta(minutes=1),
        )

    def test_requires_the_service_token_and_loopback(self):
        self.assertEqual(self.client.get(self.url, HTTP_HOST="127.0.0.1").status_code, 404)
        self.assertEqual(self.client.get(self.url, REMOTE_ADDR="192.0.2.1", **self.headers).status_code, 404)

    @override_settings(SECURE_SSL_REDIRECT=True, VERCEL_TEAM_SLUG="fixture", VERCEL_PROJECT_NAME="routing-fixture")
    def test_loopback_lookup_with_production_transport_settings(self):
        self.assertEqual(self.client.get(self.url, **self.headers).json(), {"paidUntil": None})

    def test_only_active_production_grants_count(self):
        self.order(Order.Mode.SANDBOX)
        self.assertEqual(self.client.get(self.url, **self.headers).json(), {"paidUntil": None})
        order = self.order(Order.Mode.LIVE)
        response = self.client.get(self.url, **self.headers)
        self.assertEqual(response.status_code, 200)
        self.assertIsNotNone(response.json()["paidUntil"])
        self.assertIn("no-store", response["Cache-Control"])
        order.status = Order.Status.REFUNDED
        order.save(update_fields=["status"])
        self.assertEqual(self.client.get(self.url, **self.headers).json(), {"paidUntil": None})
        self.account.is_active = False
        self.account.save(update_fields=["is_active"])
        self.assertEqual(self.client.get(self.url, **self.headers).status_code, 404)

    @override_settings(DEBUG=False, ESEWA_CODE="EPAYTEST", ESEWA_SECRET="fixture")
    @patch("platform_api.wallets.request_json")
    def test_verified_esewa_sandbox_order_unlocks_routing_during_test_window(self, request_json):
        start = timezone.now().replace(microsecond=0) - timedelta(minutes=5)
        expiry = start + timedelta(hours=24)
        self.client.force_login(self.account)
        order = commerce.reserve(self.account, uuid4(), PLANS["weekly"], Order.Provider.ESEWA)[0]
        status_url = reverse("payment_return", args=[order.id])

        with self.settings(ESEWA_TEST_ACCESS_START=start):
            self.assertContains(self.client.get(reverse("checkout")), "Verified eSewa test payments unlock")
            self.client.get(status_url, {"status": "COMPLETE"})
            self.assertEqual(self.client.get(self.url, **self.headers).json(), {"paidUntil": None})

            request_json.return_value = {
                "status": "COMPLETE", "ref_id": "sandbox-test-ref", "product_code": "EPAYTEST",
                "transaction_uuid": str(order.id), "total_amount": "149.00",
            }
            self.assertRedirects(self.client.post(status_url), status_url)
            order.refresh_from_db()
            self.assertEqual((order.mode, order.status), (Order.Mode.SANDBOX, Order.Status.PAID))
            self.assertEqual(commerce.access_until(self.account), expiry)
            self.assertEqual(
                self.client.get(self.url, **self.headers).json(),
                {"paidUntil": expiry.isoformat().replace("+00:00", "Z")},
            )
            self.assertEqual(
                self.client.get(reverse("account_json")).json()["accessUntil"],
                expiry.isoformat().replace("+00:00", "Z"),
            )

            live = self.order(Order.Mode.LIVE)
            live_expiry = live.settled_at + timedelta(days=live.duration_days)
            self.assertEqual(commerce.access_until(self.account), live_expiry)
            commerce.record_verification(live, wallets.Verification(Order.Status.REFUNDED))
            self.assertEqual(commerce.access_until(self.account), expiry)
            commerce.record_verification(order, wallets.Verification(Order.Status.REFUNDED))
            self.assertIsNone(commerce.access_until(self.account))

    @override_settings(DEBUG=False)
    def test_test_access_excludes_old_orders_and_other_wallets_and_expires(self):
        start = timezone.now() - timedelta(minutes=5)
        old = self.order(Order.Mode.SANDBOX)
        old.settled_at = start - timedelta(minutes=1)
        old.transaction_reference = "old-settlement"
        old.save(update_fields=["settled_at", "transaction_reference"])
        other = self.order(Order.Mode.SANDBOX)
        other.provider = Order.Provider.KHALTI
        other.transaction_reference = "other-wallet"
        other.save(update_fields=["provider", "transaction_reference"])
        self.order(Order.Mode.SANDBOX)  # Paid states without a wallet reference cannot grant access.

        with self.settings(ESEWA_TEST_ACCESS_START=start):
            self.assertEqual(self.client.get(self.url, **self.headers).json(), {"paidUntil": None})
            fresh = self.order(Order.Mode.SANDBOX)
            fresh.transaction_reference = "new-esewa-settlement"
            fresh.save(update_fields=["transaction_reference"])
            self.assertEqual(commerce.access_until(self.account), start + timedelta(hours=24))
            with self.settings(PAYMENT_MODE=Order.Mode.LIVE):
                self.assertIsNone(commerce.access_until(self.account))
            with patch("platform_api.commerce.timezone.now", return_value=start + timedelta(hours=24)):
                self.assertIsNone(commerce.access_until(self.account))
