from datetime import timedelta

from django.conf import settings
from django.db import IntegrityError, transaction
from django.db.models import Q
from django.utils import timezone

from . import promos, wallets
from .models import Account, Order, PaymentEvent


class CheckoutConflict(Exception):
    pass


@transaction.atomic
def reserve(
    account, attempt, plan, provider, mode=Order.Mode.SANDBOX, payment_method="",
    promo_code="", expected_minor=None,
):
    Account.objects.select_for_update().get(pk=account.pk)
    order = Order.objects.filter(account=account, attempt=attempt).first()
    if order:
        if (order.plan_id, order.provider, order.mode, order.payment_method, order.promo_label) != (
            plan["id"], provider, mode, payment_method, promo_code,
        ):
            raise CheckoutConflict("This checkout attempt already belongs to another plan, payment method or environment.")
        return order, False

    recent = timezone.now() - timedelta(minutes=10)
    if Order.objects.filter(account=account, created_at__gte=recent).count() >= 10:
        raise CheckoutConflict("Too many recent checkouts. Try again in a few minutes.")
    quote = promos.quote(account, mode, plan, promo_code, lock=True)
    if promo_code and expected_minor != quote.total_minor:
        raise promos.PromoError("The price changed. Apply the code again to review the new total.")
    redeem = provider == Order.Provider.PROMO
    if redeem != (quote.total_minor == 0) or (redeem and mode not in Order.Mode.values):
        raise promos.PromoError("Review the total and payment method before continuing.")
    if provider == Order.Provider.KHALTI and quote.total_minor < 1000:
        raise promos.PromoError("Khalti requires at least NPR 10. Choose another payment method.")

    order = Order.objects.create(
        account=account, attempt=attempt, provider=provider, mode=mode, payment_method=payment_method,
        plan_id=plan["id"], plan_name=plan["name"],
        duration_days=plan["days"], amount_minor=quote.total_minor, currency=plan["currency"],
        promo=quote.promo, promo_label=promo_code, discount_minor=quote.discount_minor,
        status=Order.Status.PAID if redeem else Order.Status.PENDING,
        settled_at=timezone.now() if redeem else None,
    )
    if redeem:
        PaymentEvent.objects.create(order=order, status=Order.Status.PAID)
    return order, True


@transaction.atomic
def record_verification(order, result, checkout_reference=None):
    Account.objects.select_for_update().get(pk=order.account_id)
    current = Order.objects.select_for_update().get(pk=order.pk)
    if checkout_reference:
        if current.checkout_reference not in (None, checkout_reference):
            raise wallets.WalletError("Conflicting checkout reference.")
        current.checkout_reference = checkout_reference
        current.checked_at = timezone.now()
    status = result.status
    if status == Order.Status.PAID:
        if current.status == Order.Status.REFUNDED:
            return current
        if current.transaction_reference not in (None, result.transaction):
            raise wallets.WalletError("Conflicting wallet transaction reference.")
        current.transaction_reference = result.transaction
        current.settled_at = current.settled_at or timezone.now()
    elif status in (Order.Status.CANCELED, Order.Status.EXPIRED):
        if current.status != Order.Status.PENDING:
            status = current.status
    elif status == Order.Status.PENDING:
        status = current.status

    updated = current.status != status
    current.status = status
    current.save(update_fields=["status", "transaction_reference", "settled_at", "checkout_reference", "checked_at"])
    if updated:
        PaymentEvent.objects.create(order=current, status=status)
    return current


def reconcile(order, cooldown=timedelta(seconds=30)):
    now = timezone.now()
    claimed = Order.objects.filter(pk=order.pk).filter(
        Q(checked_at__isnull=True) | Q(checked_at__lt=now - cooldown)
    ).update(checked_at=now)
    order.refresh_from_db()
    if not claimed or order.status == Order.Status.REFUNDED:
        return order
    result = wallets.verify(order)
    try:
        return record_verification(order, result)
    except IntegrityError as error:
        raise wallets.WalletError("Wallet transaction is already bound to another order.") from error


def esewa_test_access_expiry(now):
    start = settings.ESEWA_TEST_ACCESS_START
    if settings.PAYMENT_MODE == Order.Mode.SANDBOX and start is not None:
        end = start + timedelta(hours=24)
        if start <= now < end:
            return end
    return None


def access_until(account, *, mode=None):
    if mode is None:
        mode = Order.Mode.SANDBOX if settings.DEBUG and settings.PAYMENT_MODE == Order.Mode.SANDBOX else Order.Mode.LIVE
    paid = account.orders.filter(mode=mode, status=Order.Status.PAID, settled_at__isnull=False).order_by("settled_at", "id")
    end = None
    for settled, days in paid.values_list("settled_at", "duration_days"):
        end = max(end or settled, settled) + timedelta(days=days)

    if mode == Order.Mode.LIVE:
        now = timezone.now()
        test_expiry = esewa_test_access_expiry(now)
        if test_expiry and (end is None or end < test_expiry):
            verified_test_payment = account.orders.filter(
                mode=Order.Mode.SANDBOX,
                provider=Order.Provider.ESEWA,
                status=Order.Status.PAID,
                settled_at__gte=settings.ESEWA_TEST_ACCESS_START,
                settled_at__lte=now,
                transaction_reference__isnull=False,
            ).exclude(transaction_reference="").exists()
            if verified_test_payment:
                return test_expiry
    return end
