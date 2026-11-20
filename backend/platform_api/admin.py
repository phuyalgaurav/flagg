from django.contrib import admin
from django.db.models import Count, Q

from .models import Order, PromoCode

admin.site.site_header = "Flagg administration"
admin.site.site_title = "Flagg Admin"
admin.site.index_title = "Promotions and orders"


@admin.register(PromoCode)
class PromoCodeAdmin(admin.ModelAdmin):
    list_display = ("code", "kind", "value", "plan_id", "enabled", "live_reservations", "max_uses", "ends_at")
    list_filter = ("enabled", "kind", "plan_id")
    search_fields = ("code",)
    readonly_fields = ("live_reservations", "sandbox_reservations")

    def get_queryset(self, request):
        return super().get_queryset(request).annotate(
            _live=Count("orders", filter=Q(orders__mode=Order.Mode.LIVE)),
            _sandbox=Count("orders", filter=Q(orders__mode=Order.Mode.SANDBOX)),
        )

    @admin.display(description="Live reservations", ordering="_live")
    def live_reservations(self, promo):
        return getattr(promo, "_live", 0)

    @admin.display(description="Sandbox reservations", ordering="_sandbox")
    def sandbox_reservations(self, promo):
        return getattr(promo, "_sandbox", 0)


@admin.register(Order)
class OrderAdmin(admin.ModelAdmin):
    list_display = ("id", "plan_name", "promo_label", "provider", "mode", "status", "amount_minor", "created_at")
    list_filter = ("mode", "status", "provider")
    search_fields = ("id", "promo_label", "account__email", "transaction_reference")
    list_select_related = ("account",)

    def has_add_permission(self, request):
        return False

    def has_change_permission(self, request, obj=None):
        return False

    def has_delete_permission(self, request, obj=None):
        return False
