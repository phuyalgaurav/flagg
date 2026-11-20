from datetime import timedelta

from django.conf import settings
from django.db import IntegrityError, transaction
from django.db.models import Q
from django.utils import timezone

from . import wallets
from .models import Account, Order, PaymentEvent


class CheckoutConflict(Exception):
    pass


@transaction.atomic
def reserve(account, attempt, plan, provider, mode=Order.Mode.SANDBOX, payment_method=""):
    Account.objects.select_for_update().get(pk=account.pk)
    order = Order.objects.filter(account=account, attempt=attempt).first()
    if order:
        if (order.plan_id, order.provider, order.mode, order.payment_method) != (plan["id"], provider, mode, payment_method):
            raise CheckoutConflict("This checkout attempt already belongs to another plan, payment method or environment.")
        return order, False

    recent = timezone.now() - timedelta(minutes=10)
    if Order.objects.filter(account=account, created_at__gte=recent).count() >= 10:
        raise CheckoutConflict("Too many recent checkouts. Try again in a few minutes.")
    order = Order.objects.create(
        account=account, attempt=attempt, provider=provider, mode=mode, payment_method=payment_method,
        plan_id=plan["id"], plan_name=plan["name"],
        duration_days=plan["days"], amount_minor=plan["amountMinor"], currency=plan["currency"],
    )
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


def access_until(account):
    access_mode = Order.Mode.SANDBOX if settings.DEBUG and settings.PAYMENT_MODE == Order.Mode.SANDBOX else Order.Mode.LIVE
    paid = account.orders.filter(mode=access_mode, status=Order.Status.PAID, settled_at__isnull=False).order_by("settled_at", "id")
    end = None
    for settled, days in paid.values_list("settled_at", "duration_days"):
        end = max(end or settled, settled) + timedelta(days=days)
    return end
