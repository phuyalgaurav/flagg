from ipaddress import AddressValueError, IPv4Address

from django.contrib import admin
from django.db.models import Count, Q

from .models import MatchDestination, MatchDestinationCapture, MatchDestinationReview, Order, PromoCode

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


class MatchDestinationLogAdmin(admin.ModelAdmin):
    def has_add_permission(self, request):
        return False

    def has_change_permission(self, request, obj=None):
        return False

    def has_delete_permission(self, request, obj=None):
        return False


@admin.register(MatchDestination)
class MatchDestinationAdmin(MatchDestinationLogAdmin):
    list_display = ("id", "address", "protocol", "port", "capture", "match_count", "shared_service_port")
    list_filter = ("capture__platform", "capture__game_region", "protocol", "shared_service_port")
    list_select_related = ("capture",)
    search_fields = ("capture__game_id",)
    search_help_text = "Search by game ID or exact IPv4 address."
    ordering = ("-id",)

    def get_search_results(self, request, queryset, search_term):
        try:
            address = IPv4Address(search_term.strip())
        except AddressValueError:
            return super().get_search_results(request, queryset, search_term)
        return queryset.filter(address=str(address)), False

    @admin.display(description="Matches")
    def match_count(self, destination):
        return len(destination.matches)


@admin.register(MatchDestinationCapture)
class MatchDestinationCaptureAdmin(MatchDestinationLogAdmin):
    list_display = ("id", "game_id", "platform", "game_region", "captured_at", "imported_at")
    list_filter = ("platform", "game_region")
    search_fields = ("game_id",)
    ordering = ("-captured_at",)


@admin.register(MatchDestinationReview)
class MatchDestinationReviewAdmin(MatchDestinationLogAdmin):
    list_display = ("profile", "revision", "capture", "verified_at", "valid_until")
    list_select_related = ("capture",)
    search_fields = ("profile", "capture__game_id")
    ordering = ("-verified_at",)
