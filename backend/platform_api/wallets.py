import base64
import hmac
from hashlib import sha512
import re
from dataclasses import dataclass
from decimal import Decimal
from urllib.parse import parse_qs, urlsplit

import httpx
from django.conf import settings
from django.urls import reverse

from .models import Order

ESEWA_FORM = "https://rc-epay.esewa.com.np/api/epay/main/v2/form"
ESEWA_STATUS = "https://rc.esewa.com.np/api/epay/transaction/status/"
ESEWA_LIVE_FORM = "https://epay.esewa.com.np/api/epay/main/v2/form"
ESEWA_LIVE_STATUS = "https://esewa.com.np/api/epay/transaction/status/"
KHALTI_API = "https://dev.khalti.com/api/v2/epayment/"
KHALTI_LIVE_API = "https://khalti.com/api/v2/epayment/"
REFERENCE = re.compile(r"[A-Za-z0-9_-]{1,128}")
RUPEES = re.compile(r"(?:\d{1,7}|\d{1,3}(?:,\d{3}){1,2})(?:\.\d{1,2})?")


CELLPAY_REFERENCE = re.compile(r"UPG_[A-Za-z0-9_-]{6,96}")
CELLPAY_METHOD = re.compile(r"[A-Za-z][A-Za-z0-9_-]{0,47}")
CELLPAY_PHONE = re.compile(r"[0-9]{10}")
CALLBACK_TOKEN = re.compile(r"[A-Za-z0-9_-]{32,128}")


class WalletError(Exception):
    pass


@dataclass(frozen=True)
class Verification:
    status: Order.Status
    transaction: str | None = None


def esewa_credentials(mode):
    if mode == Order.Mode.LIVE:
        return settings.ESEWA_LIVE_CODE, settings.ESEWA_LIVE_SECRET
    return settings.ESEWA_CODE, settings.ESEWA_SECRET


def khalti_key(mode):
    return settings.KHALTI_LIVE_KEY if mode == Order.Mode.LIVE else settings.KHALTI_KEY


def cellpay_config(mode):
    config = settings.CELLPAY.get(mode)
    if not config:
        return None
    try:
        url = urlsplit(config["api"])
    except ValueError:
        return None
    if (
        url.scheme == "https" and url.hostname and url.hostname.endswith(".cellpay.com.np")
        and url.netloc == url.hostname and not url.query and not url.fragment
        and url.path == "/api" and (mode != Order.Mode.LIVE or url.hostname != "uatupgapi.cellpay.com.np")
        and re.fullmatch(r"[1-9][0-9]{0,11}", config["merchant_id"]) and config["merchant_name"]
        and config["secret"] and CALLBACK_TOKEN.fullmatch(config["callback_token"])
    ):
        return config
    return None


def available_wallets(mode=None):
    if mode is None:
        mode = settings.PAYMENT_MODE
    code, secret = esewa_credentials(mode)
    enabled = mode in Order.Mode.values
    return {
        Order.Provider.ESEWA: enabled and bool(REFERENCE.fullmatch(code) and secret)
        and (mode != Order.Mode.LIVE or code != "EPAYTEST"),
        Order.Provider.KHALTI: enabled and bool(khalti_key(mode)),
        Order.Provider.CELLPAY: enabled and cellpay_config(mode) is not None,
    }


def can_check(order):
    return available_wallets(order.mode).get(order.provider) and (
        order.provider == Order.Provider.ESEWA or bool(order.checkout_reference)
    )


def request_json(method, url, allowed_statuses=(200,), **kwargs):
    try:
        response = httpx.request(method, url, timeout=8, follow_redirects=False, **kwargs)
        if response.status_code not in allowed_statuses:
            raise WalletError("Wallet request failed.")
        result = response.json()
    except (httpx.HTTPError, ValueError) as error:
        raise WalletError("Wallet verification is unavailable.") from error
    if not isinstance(result, dict):
        raise WalletError("Invalid wallet response.")
    return result


def return_url(order):
    return settings.SITE_ORIGIN + reverse("payment_return", args=[order.id])


def esewa_action(order):
    return ESEWA_LIVE_FORM if order.mode == Order.Mode.LIVE else ESEWA_FORM


def esewa_form(order):
    code, secret = esewa_credentials(order.mode)
    amount = f"{Decimal(order.amount_minor) / 100:.2f}"
    fields = {
        "amount": amount, "tax_amount": "0", "total_amount": amount,
        "transaction_uuid": str(order.id), "product_code": code,
        "product_service_charge": "0", "product_delivery_charge": "0",
        "success_url": return_url(order), "failure_url": return_url(order),
    }
    keys = ("total_amount", "transaction_uuid", "product_code")
    message = ",".join(f"{key}={fields[key]}" for key in keys)
    fields["signed_field_names"] = ",".join(keys)
    fields["signature"] = base64.b64encode(hmac.digest(secret.encode(), message.encode(), "sha256")).decode()
    return fields


def khalti_request(mode, path, body, allowed_statuses=(200,)):
    base = KHALTI_LIVE_API if mode == Order.Mode.LIVE else KHALTI_API
    return request_json("POST", base + path, allowed_statuses,
                        headers={"Authorization": f"Key {khalti_key(mode)}"}, json=body)


def khalti_url(value, reference, mode=Order.Mode.SANDBOX):
    host = "pay.khalti.com" if mode == Order.Mode.LIVE else "test-pay.khalti.com"
    if not isinstance(value, str) or len(value) > 1024:
        raise WalletError("Invalid Khalti payment URL.")
    try:
        url = urlsplit(value)
        if (url.scheme, url.netloc, url.path, url.fragment) == ("https", host, "/", ""):
            if parse_qs(url.query).get("pidx") == [reference]:
                return value
    except ValueError as error:
        raise WalletError("Invalid Khalti payment URL.") from error
    raise WalletError("Invalid Khalti payment URL.")


def start_khalti(order):
    data = khalti_request(order.mode, "initiate/", {
        "purchase_order_id": str(order.id), "purchase_order_name": order.plan_name,
        "amount": order.amount_minor, "return_url": return_url(order), "website_url": settings.SITE_ORIGIN,
    })
    reference = data.get("pidx")
    if not isinstance(reference, str) or not REFERENCE.fullmatch(reference):
        raise WalletError("Invalid Khalti checkout reference.")
    return reference, khalti_url(data.get("payment_url"), reference, order.mode)


def verify_esewa(order):
    code, _ = esewa_credentials(order.mode)
    url = ESEWA_LIVE_STATUS if order.mode == Order.Mode.LIVE else ESEWA_STATUS
    data = request_json("GET", url, params={
        "product_code": code, "transaction_uuid": str(order.id),
        "total_amount": f"{Decimal(order.amount_minor) / 100:.2f}",
    })
    amount = str(data.get("total_amount"))
    if (data.get("product_code") != code or data.get("transaction_uuid") != str(order.id)
            or not same_amount(amount, order)):
        raise WalletError("eSewa returned a different order or amount.")
    status = data.get("status")
    if status == "COMPLETE":
        return paid(data.get("ref_id"))
    if status == "FULL_REFUND":
        return Verification(Order.Status.REFUNDED)
    if status == "CANCELED":
        return Verification(Order.Status.CANCELED)
    if status in ("NOT_FOUND", "PENDING", "AMBIGUOUS", "PARTIAL_REFUND"):
        return Verification(Order.Status.PENDING)
    raise WalletError("Unknown eSewa status.")


def verify_khalti(order):
    if not order.checkout_reference:
        return Verification(Order.Status.PENDING)
    data = khalti_request(order.mode, "lookup/", {"pidx": order.checkout_reference}, (200, 400))
    if data.get("pidx") != order.checkout_reference or data.get("total_amount") != order.amount_minor:
        raise WalletError("Khalti returned a different order or amount.")
    status = data.get("status")
    if status == "Completed" and data.get("refunded") is False:
        return paid(data.get("transaction_id"))
    if status == "Refunded" and data.get("refunded") is True:
        return Verification(Order.Status.REFUNDED)
    if status == "User canceled":
        return Verification(Order.Status.CANCELED)
    if status == "Expired":
        return Verification(Order.Status.EXPIRED)
    if status in ("Pending", "Initiated", "Partially Refunded"):
        return Verification(Order.Status.PENDING)
    raise WalletError("Unknown Khalti status.")


def paid(reference):
    if not isinstance(reference, str) or not REFERENCE.fullmatch(reference):
        raise WalletError("Invalid wallet transaction reference.")
    return Verification(Order.Status.PAID, reference)


def same_amount(amount, order):
    text = str(amount)
    return bool(RUPEES.fullmatch(text) and Decimal(text.replace(",", "")) * 100 == order.amount_minor)


def cellpay_methods(mode):
    config = cellpay_config(mode)
    if not config:
        return {}
    response = request_json("GET", config["api"] + "/upg/payment-methods/" + config["merchant_id"])
    if response.get("status") != 1 or not isinstance(response.get("data"), list):
        raise WalletError("CellPay payment methods are unavailable.")
    methods = {}
    for row in response["data"]:
        if not isinstance(row, dict):
            continue
        code, label = row.get("valueToSend"), row.get("valueToShow")
        if isinstance(code, str) and CELLPAY_METHOD.fullmatch(code) and isinstance(label, str) and 0 < len(label) <= 80:
            methods[code] = "Fonepay QR" if code == "FonePay" else label
    return methods


def cellpay_form(order, phone):
    config = cellpay_config(order.mode)
    if not config:
        raise WalletError("CellPay is unavailable.")
    display_name = order.account.get_full_name().strip() or "Flagg customer"
    fields = {
        "merchantId": config["merchant_id"],
        "orderId": order.id.hex,
        "merchantName": config["merchant_name"],
        "amount": f"{order.total:.2f}",
        "paymentMethod": order.payment_method,
        "description": order.plan_name,
        "merchantCustomerName": display_name[:80],
        "merchantCustomerPhoneNumber": phone,
    }
    # The signature-specific guide specifies SHA-512 and ordered, whitespace-free values.
    payload = re.sub(r"\s+", "", "".join(fields[key] for key in sorted(fields)))
    fields["signature"] = hmac.new(config["secret"].encode(), payload.encode(), sha512).hexdigest()
    return config["api"] + "/upg/checkout", fields


def cellpay_lookup(mode, reference):
    config = cellpay_config(mode)
    if not config or not CELLPAY_REFERENCE.fullmatch(reference):
        raise WalletError("Invalid CellPay payment reference.")
    response = request_json("GET", config["api"] + "/upg/check-status/" + reference)
    data = response.get("data")
    if response.get("status") != 1 or not isinstance(data, dict) or data.get("merchantTxnId") != reference:
        raise WalletError("CellPay could not verify the transaction.")
    return data


def cellpay_verification(order, reference, data):
    if data.get("orderId") != order.id.hex or not same_amount(data.get("totalAmount"), order):
        raise WalletError("CellPay returned a different order or amount.")
    if data.get("currency", "NPR") != order.currency:
        raise WalletError("CellPay returned a different currency.")
    status = data.get("transactionStatus")
    if status == "SUCCESS":
        return paid(reference)
    if status in ("FAILED", "CANCELLED"):
        return Verification(Order.Status.CANCELED)
    if status == "PENDING":
        return Verification(Order.Status.PENDING)
    raise WalletError("Unknown CellPay transaction status.")


def verify(order):
    if not available_wallets(order.mode).get(order.provider):
        raise WalletError("Payment service is disabled for this order.")
    if order.provider == Order.Provider.ESEWA:
        return verify_esewa(order)
    if order.provider == Order.Provider.KHALTI:
        return verify_khalti(order)
    data = cellpay_lookup(order.mode, order.checkout_reference or "")
    return cellpay_verification(order, order.checkout_reference, data)
