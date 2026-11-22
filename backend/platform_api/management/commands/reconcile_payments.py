from datetime import timedelta

from django.core.management.base import BaseCommand
from django.db.models import F, Q
from django.utils import timezone

from platform_api import commerce, wallets
from platform_api.models import Order


class Command(BaseCommand):
    help = "Check a bounded batch of recent pending and paid wallet orders."

    def handle(self, *args, **options):
        enabled = Q(pk__in=[])
        for mode in Order.Mode:
            providers = [provider for provider, available in wallets.available_wallets(mode).items() if available]
            enabled |= Q(mode=mode, provider__in=providers)
        orders = Order.objects.filter(
            enabled, status__in=[Order.Status.PENDING, Order.Status.PAID],
            created_at__gte=timezone.now() - timedelta(days=200),
        ).filter(Q(provider=Order.Provider.ESEWA) | Q(checkout_reference__isnull=False))
        orders = orders.order_by(F("checked_at").asc(nulls_first=True), "created_at")[:50]
        failures = 0
        for order in orders:
            try:
                commerce.reconcile(order)
            except wallets.WalletError:
                failures += 1
                self.stderr.write(f"Wallet check failed for order {order.pk}")
        self.stdout.write(f"Checked {len(orders)} orders, {failures} wallet errors.")
