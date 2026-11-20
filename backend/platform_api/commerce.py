from datetime import timedelta

from django.db import IntegrityError, transaction
from django.db.models import Q
from django.utils import timezone

from . import wallets
from .models import Account, Order, PaymentEvent


class CheckoutConflict(Exception):
    pass


@transaction.atomic
def reserve(account, attempt, plan, provider):
    Account.objects.select_for_update().get(pk=account.pk)
    order = Order.objects.filter(account=account, attempt=attempt).first()
    if order:
        if (order.plan_id, order.provider) != (plan["id"], provider):
            raise CheckoutConflict("This checkout attempt already belongs to another plan or wallet.")
        return order, False

    recent = timezone.now() - timedelta(minutes=10)
    if Order.objects.filter(account=account, created_at__gte=recent).count() >= 10:
        raise CheckoutConflict("Too many recent checkouts. Try again in a few minutes.")
    order = Order.objects.create(
        account=account, attempt=attempt, provider=provider, plan_id=plan["id"], plan_name=plan["name"],
        duration_days=plan["days"], amount_minor=plan["amountMinor"], currency=plan["currency"],
    )
    return order, True


@transaction.atomic
def record_verification(order, result):
    Account.objects.select_for_update().get(pk=order.account_id)
    current = Order.objects.select_for_update().get(pk=order.pk)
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
    current.save(update_fields=["status", "transaction_reference", "settled_at"])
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
    paid = account.orders.filter(status=Order.Status.PAID, settled_at__isnull=False).order_by("settled_at", "id")
    end = None
    for settled, days in paid.values_list("settled_at", "duration_days"):
        end = max(end or settled, settled) + timedelta(days=days)
    return end
