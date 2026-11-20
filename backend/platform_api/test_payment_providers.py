import hmac
from datetime import timedelta
from unittest.mock import patch
from uuid import uuid4

from django.test import Client, TestCase, override_settings
from django.urls import reverse

from . import commerce, wallets
from .catalog import PLANS
from .models import Account, Order, PaymentEvent

CELLPAY_SANDBOX = {
    "api": "https://uatupgapi.cellpay.com.np/api",
    "merchant_id": "7",
    "merchant_name": "Flagg Demo",
    "secret": "merchant-test-key",
    "callback_token": "x" * 44,
}


@override_settings(PAYMENT_MODE="sandbox", CELLPAY={"sandbox": CELLPAY_SANDBOX})
class CellPayTests(TestCase):
    def setUp(self):
        self.owner = Account.objects.create_user("cellpay-owner")
        self.client.force_login(self.owner)
        self.url = reverse("cellpay_return", args=[CELLPAY_SANDBOX["callback_token"]])

    @patch("platform_api.wallets.request_json")
    def test_discovery_checkout_handoff_and_attempt_replay(self, request_json):
        request_json.return_value = {
            "status": 1, "data": [
                {"valueToSend": "FonePay", "valueToShow": "FonePay"},
                {"valueToSend": "NepalPay", "valueToShow": "NEPALPAY QR"},
                {"valueToSend": "bad:code", "valueToShow": "Invalid"},
            ],
        }
        url = reverse("checkout")
        response = self.client.get(url, {"plan": "weekly"})
        self.assertContains(response, "Fonepay QR via CellPay")
        self.assertContains(response, "NEPALPAY QR via CellPay")
        self.assertNotContains(response, "merchant-test-key")
        data = {
            "provider": "cellpay:FonePay", "plan": "weekly", "mode": "sandbox",
            "attempt": response.context["attempt"], "cellpay_phone": "9800000000", "amount": "1",
        }
        self.assertEqual(self.client.post(url, {**data, "provider": "cellpay:NotEnabled"}).status_code, 400)
        self.assertEqual(self.client.post(url, {**data, "cellpay_phone": "abc"}).status_code, 400)
        self.assertFalse(Order.objects.exists())

        response = self.client.post(url, data)
        order = Order.objects.get()
        self.assertContains(response, '/api/upg/checkout')
        self.assertContains(response, 'enctype="multipart/form-data"')
        self.assertEqual((order.provider, order.payment_method, order.mode), ("cellpay", "FonePay", "sandbox"))
        self.assertEqual(response.context["fields"]["amount"], "149.00")
        expected = f"149.00WeeklypassFlaggcustomer98000000007FlaggDemo{order.id.hex}FonePay"
        signature = hmac.digest(b"merchant-test-key", expected.encode(), "sha512").hex()
        self.assertEqual(response.context["fields"]["signature"], signature)
        self.assertNotContains(response, "merchant-test-key")
        order_url = reverse("payment_return", args=[order.id])
        self.assertRedirects(self.client.post(url, data), order_url)
        self.assertEqual(self.client.post(url, {**data, "provider": "cellpay:NepalPay"}).status_code, 409)

    @patch("platform_api.wallets.request_json")
    def test_callback_requires_matching_verified_reference_order_currency_and_amount(self, request_json):
        order = commerce.reserve(self.owner, uuid4(), PLANS["weekly"], "cellpay", "sandbox", "FonePay")[0]
        ref = "UPG_1234567890123456"
        body = {"transaction_id": ref, "status": "SUCCESS", "totalAmount": 149}
        webhook = Client(enforce_csrf_checks=True)
        invalid_url = reverse("cellpay_return", args=["y" * 44])
        self.assertEqual(webhook.post(invalid_url, body).status_code, 404)
        self.assertEqual(webhook.post(self.url, {"transaction_id": "../other"}).status_code, 400)
        request_json.assert_not_called()

        verified = {"merchantTxnId": ref, "totalAmount": 149, "orderId": order.id.hex, "transactionStatus": "SUCCESS"}
        for changes in (
            {"orderId": uuid4().hex},
            {"totalAmount": 1},
            {"merchantTxnId": "UPG_aDifferentRef"},
            {"currency": "USD"},
        ):
            request_json.return_value = {"status": 1, "data": verified | changes}
            self.assertIn(webhook.post(self.url, body).status_code, (404, 503))
            order.refresh_from_db()
            self.assertEqual(order.status, Order.Status.PENDING)
            self.assertIsNone(order.checkout_reference)

        request_json.return_value = {"status": 1, "data": verified}
        self.assertEqual(webhook.post(self.url, body, content_type="application/json").status_code, 200)
        order.refresh_from_db()
        self.assertEqual(order.status, Order.Status.PAID)
        self.assertEqual(order.checkout_reference, ref)
        self.assertEqual(order.transaction_reference, ref)
        self.assertEqual(PaymentEvent.objects.filter(order=order).count(), 1)
        request_json.reset_mock()
        target = reverse("payment_return", args=[order.id])
        self.assertRedirects(self.client.get(self.url, {"transaction_id": ref}), target)
        request_json.assert_not_called()
        self.client.force_login(Account.objects.create_user("cellpay-other"))
        self.assertRedirects(self.client.get(self.url, {"transaction_id": ref}), reverse("account"))
        self.assertEqual(self.client.get(target).status_code, 404)


@override_settings(
    PAYMENT_MODE="live", ESEWA_CODE="EPAYTEST", ESEWA_SECRET="test-secret",
    ESEWA_LIVE_CODE="LIVE-MERCHANT", ESEWA_LIVE_SECRET="live-secret",
    KHALTI_KEY="test-khalti", KHALTI_LIVE_KEY="live-khalti",
)
class LivePaymentTests(TestCase):
    def setUp(self):
        self.owner = Account.objects.create_user("live-owner")
        self.client.force_login(self.owner)

    @patch("platform_api.wallets.request_json")
    def test_live_and_existing_sandbox_orders_use_their_own_provider_environments(self, request_json):
        self.assertEqual(self.client.get(reverse("catalog")).json()["paymentMode"], "live")
        sandbox = commerce.reserve(self.owner, uuid4(), PLANS["weekly"], "esewa")[0]
        live = commerce.reserve(self.owner, uuid4(), PLANS["weekly"], "esewa", "live")[0]
        for order, code, base in [
            (sandbox, "EPAYTEST", wallets.ESEWA_STATUS),
            (live, "LIVE-MERCHANT", wallets.ESEWA_LIVE_STATUS),
        ]:
            request_json.return_value = {
                "status": "COMPLETE", "transaction_uuid": str(order.id), "product_code": code,
                "total_amount": "149", "ref_id": "overlapping-ref",
            }
            settled = commerce.reconcile(order)
            self.assertEqual(settled.status, Order.Status.PAID)
            self.assertEqual(request_json.call_args.args[:2], ("GET", base))
            self.assertEqual(wallets.esewa_form(order)["product_code"], code)
        self.assertEqual(wallets.esewa_action(live), wallets.ESEWA_LIVE_FORM)
        live.refresh_from_db()
        self.assertEqual(commerce.access_until(self.owner), live.settled_at + timedelta(days=7))

    @patch("platform_api.wallets.request_json")
    def test_live_khalti_checkout_validates_redirect_and_prevents_mode_switch(self, request_json):
        request_json.return_value = {"pidx": "live-ref", "payment_url": "https://pay.khalti.com/?pidx=live-ref"}
        data = {"attempt": uuid4(), "plan": "weekly", "provider": "khalti"}
        url = reverse("checkout")
        self.assertEqual(self.client.post(url, {**data, "mode": "sandbox"}).status_code, 409)
        request_json.assert_not_called()
        response = self.client.post(url, {**data, "mode": "live"})
        self.assertEqual(response["Location"], request_json.return_value["payment_url"])
        self.assertEqual(request_json.call_args.args[1], wallets.KHALTI_LIVE_API + "initiate/")
        self.assertEqual(request_json.call_args.kwargs["headers"]["Authorization"], "Key live-khalti")
        with self.assertRaises(wallets.WalletError):
            wallets.khalti_url("https://test-pay.khalti.com/?pidx=live-ref", "live-ref", Order.Mode.LIVE)

    @override_settings(PAYMENT_MODE="sandbox")
    def test_test_settlement_never_grants_production_access(self):
        test_order = commerce.reserve(self.owner, uuid4(), PLANS["weekly"], "esewa")[0]
        commerce.record_verification(test_order, wallets.paid("sandbox-ref"))
        self.assertIsNone(commerce.access_until(self.owner))
