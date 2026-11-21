from ipaddress import AddressValueError, IPv4Address

from django.contrib import admin
from django.db.models import Count, OuterRef, Q, Subquery
from django.utils import timezone

from .commerce import access_until
from .models import (
    Account, MatchDestination, MatchDestinationCapture, MatchDestinationReview,
    Order, PaymentEvent, PromoCode, RoutingDevice,
)


class RecordsAdmin(admin.ModelAdmin):
    list_per_page = 40
    show_full_result_count = False
    actions = None

    def has_add_permission(self, request):
        return False

    def has_change_permission(self, request, obj=None):
        return False

    def has_delete_permission(self, request, obj=None):
        return False


@admin.register(Account)
class AccountAdmin(RecordsAdmin):
    list_display = ("username", "email", "date_joined", "last_login", "is_active", "is_staff")
    list_filter = ("is_active", "is_staff", ("date_joined", admin.DateFieldListFilter))
    search_fields = ("username", "email", "first_name", "last_name", "=id")
    search_help_text = "Search by email, name, username, or account ID."
    ordering = ("-date_joined", "-id")
    fieldsets = (
        ("Account", {"fields": ("id", "username", "email", "first_name", "last_name")}),
        ("Access", {"fields": ("is_active", "is_staff", "date_joined", "last_login")}),
    )
    readonly_fields = ("id", "pass_expiry")
    change_form_template = "admin/record.html"

    def get_fieldsets(self, request, obj=None):
        if request.user.has_perm("platform_api.view_order"):
            return (*self.fieldsets, ("Routing pass", {"fields": ("pass_expiry",)}))
        return self.fieldsets

    @admin.display(description="Production access until")
    def pass_expiry(self, account):
        expiry = access_until(account, mode=Order.Mode.LIVE) if account.is_active else None
        return expiry if expiry and expiry > timezone.now() else "No active pass"


@admin.register(RoutingDevice)
class RoutingDeviceAdmin(RecordsAdmin):
    list_display = ("id", "account", "platform", "enabled", "revoked_at")
    list_filter = ("platform", ("revoked_at", admin.EmptyFieldListFilter))
    list_select_related = ("account",)
    search_fields = ("=id", "=account__id", "account__email", "account__username")
    ordering = ("platform", "id")
    fields = ("id", "account", "platform", "peer_key", "revoked_at")
    readonly_fields = ("id",)
    change_form_template = "admin/record.html"

    @admin.display(description="Credential enabled", boolean=True)
    def enabled(self, device):
        return device.revoked_at is None and device.account.is_active


@admin.register(PromoCode)
class PromoCodeAdmin(admin.ModelAdmin):
    list_display = ("code", "kind", "value", "plan_id", "enabled", "live_reservations", "max_uses", "ends_at")
    list_filter = ("enabled", "kind", "plan_id")
    search_fields = ("code",)
    readonly_fields = ("live_reservations", "sandbox_reservations")
    ordering = ("-pk",)
    fieldsets = (
        ("Discount", {"fields": ("code", "kind", "value", "plan_id")}),
        ("Availability", {"fields": ("enabled", "starts_at", "ends_at", "max_uses", "max_uses_per_account")}),
        ("Reservations", {"fields": ("live_reservations", "sandbox_reservations")}),
    )
    change_form_template = "admin/record.html"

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
class OrderAdmin(RecordsAdmin):
    list_display = ("id", "account", "plan_name", "wallet", "mode", "status", "amount", "created_at")
    list_filter = ("mode", "status", "provider", ("created_at", admin.DateFieldListFilter))
    search_fields = ("=id", "promo_label", "account__email", "account__username",
                     "=account__id", "transaction_reference")
    search_help_text = "Search by account email, account ID, order ID, promo code, or transaction reference."
    list_select_related = ("account",)
    ordering = ("-created_at", "-id")
    readonly_fields = ("id", "wallet", "amount", "discount_amount")
    fieldsets = (
        ("Order", {"fields": ("id", "account", "plan_name", "plan_id", "duration_days")}),
        ("Payment", {"fields": ("wallet", "mode", "status", "amount", "promo_label", "discount_amount",
                                "transaction_reference")}),
        ("Timeline", {"fields": ("created_at", "settled_at", "checked_at")}),
    )
    change_form_template = "admin/record.html"

    @admin.display(description="Payment method", ordering="provider")
    def wallet(self, order):
        return order.payment_label

    @admin.display(description="Amount", ordering="amount_minor")
    def amount(self, order):
        return f"{order.currency} {order.total:,.2f}"

    @admin.display(description="Discount")
    def discount_amount(self, order):
        return f"{order.currency} {order.discount:,.2f}"


@admin.register(PaymentEvent)
class PaymentEventAdmin(RecordsAdmin):
    list_display = ("order_id", "status", "payment_mode", "recorded_at")
    list_filter = ("status", "order__mode", ("recorded_at", admin.DateFieldListFilter))
    list_select_related = ("order",)
    search_fields = ("=order__id", "order__transaction_reference")
    ordering = ("-recorded_at", "-id")
    fields = ("order", "status", "recorded_at")
    change_form_template = "admin/record.html"

    @admin.display(description="Mode", ordering="order__mode")
    def payment_mode(self, event):
        return event.order.get_mode_display()


@admin.register(MatchDestination)
class MatchDestinationAdmin(RecordsAdmin):
    list_display = ("address", "port", "protocol", "game", "platform", "region",
                    "match_count", "shared_service_port", "last_observed")
    list_filter = ("capture__game_id", "capture__platform", "capture__game_region", "protocol", "shared_service_port")
    list_select_related = ("capture",)
    search_fields = ("capture__game_id",)
    search_help_text = "Search by game ID or exact IPv4 address."
    ordering = ("-capture__captured_at", "-id")
    change_form_template = "admin/record.html"

    def get_search_results(self, request, queryset, search_term):
        try:
            address = IPv4Address(search_term.strip())
        except AddressValueError:
            return super().get_search_results(request, queryset, search_term)
        return queryset.filter(address=str(address)), False

    @admin.display(description="Game", ordering="capture__game_id")
    def game(self, destination):
        return destination.capture.game_id

    @admin.display(description="Platform", ordering="capture__platform")
    def platform(self, destination):
        return destination.capture.get_platform_display()

    @admin.display(description="Region", ordering="capture__game_region")
    def region(self, destination):
        return destination.capture.game_region

    @admin.display(description="Matches")
    def match_count(self, destination):
        return len(destination.matches)

    @admin.display(description="Captured", ordering="capture__captured_at")
    def last_observed(self, destination):
        return destination.capture.captured_at


@admin.register(MatchDestinationCapture)
class MatchDestinationCaptureAdmin(RecordsAdmin):
    list_display = ("id", "game_id", "platform", "game_region", "captured_at", "imported_at")
    list_filter = ("platform", "game_region", ("captured_at", admin.DateFieldListFilter))
    search_fields = ("game_id",)
    ordering = ("-captured_at", "-id")
    change_form_template = "admin/record.html"


class ReviewStatusFilter(admin.SimpleListFilter):
    title = "review status"
    parameter_name = "review_status"

    def lookups(self, request, model_admin):
        return (("current", "Current"), ("expired", "Expired"), ("superseded", "Superseded"))

    def queryset(self, request, queryset):
        if self.value() == "superseded":
            return queryset.exclude(pk=Subquery(latest_review()))
        if self.value() == "current":
            return queryset.filter(pk=Subquery(latest_review()), valid_until__gt=timezone.now())
        if self.value() == "expired":
            return queryset.filter(pk=Subquery(latest_review()), valid_until__lte=timezone.now())
        return queryset


def latest_review():
    return (MatchDestinationReview.objects.filter(profile=OuterRef("profile"))
            .order_by("-verified_at", "-id").values("pk")[:1])


@admin.register(MatchDestinationReview)
class MatchDestinationReviewAdmin(RecordsAdmin):
    list_display = ("profile", "review_status", "revision", "capture", "verified_at", "valid_until")
    list_filter = (ReviewStatusFilter, "capture__platform", "capture__game_region")
    list_select_related = ("capture",)
    search_fields = ("profile", "revision", "capture__game_id")
    ordering = ("-verified_at", "-id")
    change_form_template = "admin/record.html"

    def get_queryset(self, request):
        return super().get_queryset(request).annotate(latest_id=Subquery(latest_review()))

    @admin.display(description="State")
    def review_status(self, review):
        if review.pk != review.latest_id:
            return "Superseded"
        return "Current" if review.valid_until > timezone.now() else "Expired"
