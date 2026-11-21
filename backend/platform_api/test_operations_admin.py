import io
import uuid
from datetime import timedelta
from unittest.mock import patch

from django.core.management import call_command
from django.test import TestCase, override_settings
from django.urls import reverse
from django.utils import timezone

from .models import Account, MatchDestination, MatchDestinationCapture, MatchDestinationReview, Order, RoutingDevice


@override_settings(ADMIN_HOST="backend.flagg.test", ALLOWED_HOSTS=["backend.flagg.test", "testserver"])
class OperationsAdminTests(TestCase):
    host = {"HTTP_HOST": "backend.flagg.test"}
    password = "synthetic-operations-password"

    @classmethod
    def setUpTestData(cls):
        with patch("sys.stdin", io.StringIO(cls.password + "\n")):
            call_command("provision_operations_admin", "operations", password_stdin=True, stdout=io.StringIO())
        cls.staff = Account.objects.get(username="operations")
        cls.account = Account.objects.create_user("customer", "customer@example.com")
        cls.device = RoutingDevice.objects.create(
            account=cls.account, platform="windows", peer_key="public-key", credential_digest="private-digest",
        )
        for mode, amount in [(Order.Mode.LIVE, 29900), (Order.Mode.SANDBOX, 14900)]:
            Order.objects.create(
                account=cls.account, attempt=uuid.uuid4(), provider=Order.Provider.ESEWA, mode=mode,
                plan_id="monthly", plan_name="Monthly pass", duration_days=30, currency="NPR", amount_minor=amount,
                status=Order.Status.PAID, settled_at=timezone.now(), checkout_url="https://example.com/private-checkout",
            )
        cls.capture = MatchDestinationCapture.objects.create(
            digest="capture-fixture", game_id="valorant", platform="windows", game_region="ap",
            attribution="process", captured_at=timezone.now(),
        )
        cls.destination = MatchDestination.objects.create(
            capture=cls.capture, address="192.0.2.55", protocol="udp", port=7000, shared_service_port=False,
            matches=[],
        )
        now = timezone.now()
        MatchDestinationReview.objects.bulk_create([
            MatchDestinationReview(profile="valorant-ap", revision="valid-old", capture=cls.capture, targets=[],
                                   verified_at=now - timedelta(days=2), valid_until=now + timedelta(days=2)),
            MatchDestinationReview(profile="valorant-ap", revision="expired-new", capture=cls.capture, targets=[],
                                   verified_at=now - timedelta(days=1), valid_until=now - timedelta(hours=1)),
            MatchDestinationReview(profile="valorant-sg", revision="current", capture=cls.capture, targets=[],
                                   verified_at=now, valid_until=now + timedelta(days=1)),
        ])

    def setUp(self):
        self.client.force_login(self.staff)

    def test_login_and_operations_overview(self):
        self.client.logout()
        index = reverse("admin:index")
        self.assertEqual(self.client.get(index).status_code, 404)
        response = self.client.get(index, follow=True, **self.host)
        self.assertContains(response, "Staff sign-in")
        self.assertNotContains(response, "customer@example.com")
        response = self.client.post(reverse("admin:login"), {
            "username": self.staff.username, "password": self.password, "next": index,
        }, **self.host)
        self.assertRedirects(response, index, fetch_redirect_response=False)
        with patch("platform_api.admin_overview._relay_snapshot", return_value=[
            {"id": "in-blr-01", "label": "Bengaluru relay", "agentReporting": True, "forwardingReady": True},
        ]):
            dashboard = self.client.get(index, {"mode": "live", "days": "7"}, **self.host)
        self.assertContains(dashboard, "Forwarding ready")
        self.assertContains(dashboard, "valorant-sg")
        self.assertNotContains(dashboard, "valorant-ap")
        self.assertContains(dashboard, "Game IPs")
        data = dashboard.context["overview"]
        self.assertEqual(data["payments"]["gross"], 299)
        self.assertEqual(data["payments"]["settled"]["total"], 1)
        self.assertEqual(len(data["payments"]["settled"]["points"]), 7)
        self.assertEqual(data["users"]["total"], 1)
        self.assertEqual(data["devices"], 1)

    def test_records_are_searchable_and_sensitive_fields_are_hidden(self):
        accounts = self.client.get(reverse("admin:platform_api_account_changelist"),
                                   {"q": self.account.email}, **self.host)
        self.assertContains(accounts, self.account.email)
        account = self.client.get(reverse("admin:platform_api_account_change", args=[self.account.pk]), **self.host)
        self.assertContains(account, "Production access until")
        devices = self.client.get(reverse("admin:platform_api_routingdevice_changelist"),
                                  {"q": self.account.pk}, **self.host)
        self.assertContains(devices, str(self.device.pk))
        device = self.client.get(reverse("admin:platform_api_routingdevice_change", args=[self.device.pk]), **self.host)
        self.assertNotContains(device, self.device.credential_digest)
        order = Order.objects.get(mode=Order.Mode.LIVE)
        order_url = reverse("admin:platform_api_order_change", args=[order.pk])
        self.assertNotContains(self.client.get(order_url, **self.host), order.checkout_url)
        self.assertEqual(self.client.post(order_url, {"status": "refunded"}, **self.host).status_code, 403)
        self.assertTrue(self.staff.has_perm("platform_api.change_promocode"))
        self.assertFalse(self.staff.is_superuser)
        self.assertFalse(self.staff.has_perm("platform_api.change_account"))
        destinations = reverse("admin:platform_api_matchdestination_changelist")
        self.assertContains(self.client.get(destinations, {"q": self.destination.address}, **self.host),
                            self.destination.address)
        self.assertContains(self.client.get(destinations, {"capture__id__exact": self.capture.pk}, **self.host),
                            self.destination.address)

    def test_promo_staff_cannot_see_customers_or_game_destinations(self):
        promo_staff = Account.objects.create_user("promo-operator", is_staff=True)
        promo_staff.user_permissions.add(*self.staff.user_permissions.filter(codename__in=["view_order", "view_promocode"]))
        self.client.force_login(promo_staff)
        with patch("platform_api.admin_overview._relay_snapshot") as relay:
            overview = self.client.get(reverse("admin:index"), **self.host)
        self.assertContains(overview, "Recent orders")
        self.assertNotContains(overview, "Game IPs")
        self.assertNotContains(overview, "Customer accounts")
        self.assertNotContains(overview, "Enabled devices")
        relay.assert_not_called()
        self.assertEqual(self.client.get(reverse("admin:platform_api_account_changelist"), **self.host).status_code, 403)
