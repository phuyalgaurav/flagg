import base64
import hmac
import re
from dataclasses import dataclass
from decimal import Decimal
from urllib.parse import parse_qs, urlsplit

import httpx
from django.conf import settings
from django.urls import reverse

from .models import Order

ESEWA_FORM = "https://rc-epay.esewa.com.np/api/epay/main/v2/form"
ESEWA_STATUS = "https://uat.esewa.com.np/api/epay/transaction/status/"
KHALTI_API = "https://dev.khalti.com/api/v2/epayment/"
REFERENCE = re.compile(r"[A-Za-z0-9_-]{1,128}")
RUPEES = re.compile(r"(?:\d{1,7}|\d{1,3}(?:,\d{3}){1,2})(?:\.\d{1,2})?")


class WalletError(Exception):
    pass


@dataclass(frozen=True)
class Verification:
    status: Order.Status
    transaction: str | None = None


def available_wallets():
    return {
        Order.Provider.ESEWA: bool(REFERENCE.fullmatch(settings.ESEWA_CODE) and settings.ESEWA_SECRET),
        Order.Provider.KHALTI: bool(settings.KHALTI_KEY),
    }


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


def esewa_form(order):
    amount = f"{Decimal(order.amount_minor) / 100:.2f}"
    fields = {
        "amount": amount, "tax_amount": "0", "total_amount": amount,
        "transaction_uuid": str(order.id), "product_code": settings.ESEWA_CODE,
        "product_service_charge": "0", "product_delivery_charge": "0",
        "success_url": return_url(order), "failure_url": return_url(order),
    }
    keys = ("total_amount", "transaction_uuid", "product_code")
    message = ",".join(f"{key}={fields[key]}" for key in keys)
    fields["signed_field_names"] = ",".join(keys)
    fields["signature"] = base64.b64encode(hmac.digest(settings.ESEWA_SECRET.encode(), message.encode(), "sha256")).decode()
    return fields


def khalti_request(path, body, allowed_statuses=(200,)):
    return request_json("POST", KHALTI_API + path, allowed_statuses,
                        headers={"Authorization": f"Key {settings.KHALTI_KEY}"}, json=body)


def khalti_url(value, reference):
    if not isinstance(value, str) or len(value) > 1024:
        raise WalletError("Invalid Khalti payment URL.")
    try:
        url = urlsplit(value)
        if (url.scheme, url.netloc, url.path, url.fragment) == ("https", "test-pay.khalti.com", "/", ""):
            if parse_qs(url.query).get("pidx") == [reference]:
                return value
    except ValueError as error:
        raise WalletError("Invalid Khalti payment URL.") from error
    raise WalletError("Invalid Khalti payment URL.")


def start_khalti(order):
    data = khalti_request("initiate/", {
        "purchase_order_id": str(order.id), "purchase_order_name": order.plan_name,
        "amount": order.amount_minor, "return_url": return_url(order), "website_url": settings.SITE_ORIGIN,
    })
    reference = data.get("pidx")
    if not isinstance(reference, str) or not REFERENCE.fullmatch(reference):
        raise WalletError("Invalid Khalti checkout reference.")
    return reference, khalti_url(data.get("payment_url"), reference)


def verify_esewa(order):
    data = request_json("GET", ESEWA_STATUS, params={
        "product_code": settings.ESEWA_CODE, "transaction_uuid": str(order.id),
        "total_amount": f"{Decimal(order.amount_minor) / 100:.2f}",
    })
    amount = str(data.get("total_amount"))
    if (data.get("product_code") != settings.ESEWA_CODE or data.get("transaction_uuid") != str(order.id)
            or not RUPEES.fullmatch(amount) or Decimal(amount.replace(",", "")) * 100 != order.amount_minor):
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
    data = khalti_request("lookup/", {"pidx": order.checkout_reference}, (200, 400))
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


def verify(order):
    if not available_wallets()[order.provider]:
        raise WalletError("Wallet is disabled.")
    if order.provider == Order.Provider.ESEWA:
        return verify_esewa(order)
    return verify_khalti(order)
