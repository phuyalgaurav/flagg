import re
from dataclasses import dataclass
from decimal import ROUND_HALF_UP, Decimal

from django.db.models import Q
from django.utils import timezone

from .models import PromoCode

CODE = re.compile(r"[A-Z0-9][A-Z0-9_-]{2,31}")


class PromoError(Exception):
    pass


@dataclass(frozen=True)
class Quote:
    subtotal_minor: int
    discount_minor: int
    promo: PromoCode | None = None

    @property
    def total_minor(self):
        return self.subtotal_minor - self.discount_minor

    @property
    def subtotal(self):
        return Decimal(self.subtotal_minor) / 100

    @property
    def discount(self):
        return Decimal(self.discount_minor) / 100

    @property
    def total(self):
        return Decimal(self.total_minor) / 100


def normalize(code):
    return code.strip().upper()


def active_codes():
    now = timezone.now()
    return PromoCode.objects.filter(enabled=True).filter(
        Q(starts_at__isnull=True) | Q(starts_at__lte=now),
        Q(ends_at__isnull=True) | Q(ends_at__gt=now),
    )


def quote(account, mode, plan, code="", *, lock=False):
    subtotal = plan["amountMinor"]
    if not code:
        return Quote(subtotal, 0)
    if not CODE.fullmatch(code):
        raise PromoError("Enter a valid promo code.")

    promos = active_codes().filter(code=code, plan_id__in=("", plan["id"]))
    if lock:
        promos = promos.select_for_update()
    promo = promos.first()
    if promo is None:
        raise PromoError("This promo code is unavailable for this pass.")

    # Count reservations even when a payment is abandoned. A provider may
    # still settle an outstanding checkout, so reusing a reservation would
    # allow the campaign to exceed its configured limit.
    reservations = promo.orders.filter(mode=mode)
    if promo.max_uses and reservations.count() >= promo.max_uses:
        raise PromoError("This promo code has reached its usage limit.")
    if reservations.filter(account=account).count() >= promo.max_uses_per_account:
        raise PromoError("You have reached the account limit for this promo code.")

    discount = promo.value * 100
    if promo.kind == PromoCode.Kind.PERCENT:
        discount = (subtotal * promo.value / 100).quantize(Decimal("1"), rounding=ROUND_HALF_UP)
    return Quote(subtotal, min(subtotal, int(discount)), promo)
