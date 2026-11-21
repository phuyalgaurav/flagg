from datetime import timedelta
from decimal import Decimal
from io import StringIO
from unittest.mock import patch
from uuid import uuid4

from django.core.management import call_command
from django.test import Client, TestCase, override_settings
from django.urls import reverse
from django.utils import timezone

from .models import Account, Order, PaymentEvent, PromoCode


@override_settings(DEBUG=True, PAYMENT_MODE="sandbox", ESEWA_CODE="EPAYTEST", ESEWA_SECRET="test-key")
class PromoCheckoutTests(TestCase):
    def setUp(self):
        self.account = Account.objects.create_user("promo-buyer")
        self.client.force_login(self.account)
        self.checkout = reverse("checkout")
        self.data = {"plan": "weekly", "attempt": str(uuid4()), "mode": "sandbox"}

    def apply(self, code):
        return self.client.post(self.checkout, {**self.data, "promo_code": code, "action": "apply_promo"})

    def test_discount_uses_server_price_and_survives_code_changes(self):
        promo = PromoCode.objects.create(code="week-20", kind=PromoCode.Kind.PERCENT, value=20, enabled=True)
        preview = self.apply("  week-20 ")
        self.assertContains(preview, "NPR 119.20")
        self.assertFalse(Order.objects.exists())
        data = {**self.data, "promo_code": "WEEK-20", "provider": "esewa", "quoted_minor": 11920}
        invalid = self.client.post(self.checkout, {**data, "quoted_minor": 1})
        self.assertContains(invalid, "The price changed", status_code=400)
        self.assertFalse(Order.objects.exists())

        response = self.client.post(self.checkout, data)
        order = Order.objects.get()
        self.assertEqual((order.amount_minor, order.discount_minor, order.promo_label), (11920, 2980, "WEEK-20"))
        self.assertRedirects(response, reverse("esewa_handoff", args=[order.id]))
        self.assertEqual(self.client.post(response["Location"]).context["fields"]["total_amount"], "119.20")
        promo.value = 80
        promo.enabled = False
        promo.save()
        self.assertEqual(self.client.post(self.checkout, data)["Location"], response["Location"])
        self.assertEqual(Order.objects.count(), 1)

    def test_expired_and_plan_restricted_codes_do_not_apply(self):
        PromoCode.objects.create(
            code="MONTHLY", kind=PromoCode.Kind.FIXED, value=Decimal("25.50"), enabled=True, plan_id="monthly",
        )
        PromoCode.objects.create(
            code="ENDED", kind=PromoCode.Kind.FIXED, value=10, enabled=True,
            ends_at=timezone.now() - timedelta(days=1),
        )
        for code in ("MONTHLY", "ENDED"):
            self.assertContains(self.apply(code), "unavailable for this pass", status_code=400)
        self.data["plan"] = "monthly"
        self.assertContains(self.apply("monthly"), "NPR 273.50")

    @override_settings(PAYMENT_MODE="live", ESEWA_LIVE_CODE="", KHALTI_LIVE_KEY="")
    @patch("platform_api.wallets.request_json")
    def test_free_code_activates_pass_once_with_wallets_disabled(self, upstream):
        self.data["mode"] = "live"
        PromoCode.objects.create(code="TRIAL", kind=PromoCode.Kind.PERCENT, value=100, enabled=True, max_uses=1)
        catalog = self.client.get(reverse("catalog")).json()
        self.assertTrue(catalog["promoAvailable"])
        self.assertEqual(catalog["wallets"], [])
        self.assertContains(self.apply("trial"), "Redeem 7 days")
        data = {**self.data, "promo_code": "TRIAL", "quoted_minor": 0, "provider": "promo"}
        first = self.client.post(self.checkout, data)
        order = Order.objects.get()
        self.assertEqual((order.provider, order.status, order.amount_minor), ("promo", "paid", 0))
        self.assertRedirects(first, reverse("payment_return", args=[order.id]))
        self.assertEqual(self.client.post(self.checkout, data)["Location"], first["Location"])
        self.assertEqual(PaymentEvent.objects.count(), 1)
        self.assertIsNotNone(self.client.get(reverse("account_json")).json()["accessUntil"])
        receipt = self.client.get(reverse("receipt", args=[order.id]))
        self.assertContains(receipt, "Promo redemption")
        self.assertContains(receipt, "NPR 0.00")
        upstream.assert_not_called()

        other = Account.objects.create_user("other-promo-buyer")
        self.client.force_login(other)
        self.assertContains(self.apply("TRIAL"), "usage limit", status_code=400)
        self.assertEqual(Order.objects.count(), 1)


@override_settings(ADMIN_HOST="backend.flagg.test", ALLOWED_HOSTS=["backend.flagg.test", "testserver"])
class AdminHostTests(TestCase):
    def test_admin_is_host_scoped_and_grants_only_promo_and_read_only_order_permissions(self):
        output = StringIO()
        with patch("sys.stdin", StringIO("long-local-admin-test-password\n")):
            call_command("provision_promo_staff", "promo-staff", password_stdin=True, stdout=output)
        staff = Account.objects.get(username="promo-staff")
        self.assertTrue(staff.is_staff)
        self.assertFalse(staff.is_superuser)
        self.assertTrue(staff.has_perm("platform_api.change_promocode"))
        self.assertTrue(staff.has_perm("platform_api.view_order"))
        self.assertFalse(staff.has_perm("platform_api.change_order"))
        self.assertFalse(staff.has_perm("platform_api.change_account"))

        client = Client()
        self.assertEqual(client.get("/quadmin/").status_code, 404)
        host = {"HTTP_HOST": "backend.flagg.test"}
        self.assertEqual(client.get("/quadmin/", **host).status_code, 302)
        login = client.post("/quadmin/login/?next=/quadmin/", {
            "username": "promo-staff", "password": "long-local-admin-test-password", "next": "/quadmin/",
        }, **host)
        self.assertEqual(login.status_code, 302)
        self.assertContains(client.get("/quadmin/", **host), "Promo codes")
        self.assertEqual(client.get("/quadmin/platform_api/order/add/", **host).status_code, 403)
