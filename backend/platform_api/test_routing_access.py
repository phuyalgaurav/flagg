from datetime import timedelta
from uuid import uuid4

from django.test import TestCase, override_settings
from django.urls import reverse
from django.utils import timezone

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
