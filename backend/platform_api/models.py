import uuid
from decimal import Decimal

from django.contrib.auth.models import AbstractUser
from django.core.exceptions import ValidationError
from django.core.validators import MinValueValidator, RegexValidator
from django.db import models
from django.db.models import F, Q

from .catalog import PLANS


class Account(AbstractUser):
    id = models.UUIDField(primary_key=True, default=uuid.uuid4, editable=False)


class RoutingDevice(models.Model):
    class Platform(models.TextChoices):
        WINDOWS = "windows", "Windows"
        ANDROID = "android", "Android"
        IOS = "ios", "iOS"

    id = models.UUIDField(primary_key=True, default=uuid.uuid4, editable=False)
    account = models.ForeignKey(Account, on_delete=models.CASCADE, related_name="routing_devices")
    platform = models.CharField(max_length=7, choices=Platform)
    peer_key = models.CharField(max_length=44, unique=True)
    credential_digest = models.CharField(max_length=64, unique=True, editable=False)
    revoked_at = models.DateTimeField(null=True, blank=True)
    desktop_installation = models.UUIDField(null=True, blank=True, editable=False)

    class Meta:
        constraints = [
            models.UniqueConstraint(fields=["account", "desktop_installation"], name="unique_desktop_installation"),
        ]


class DesktopSignInGrant(models.Model):
    digest = models.CharField(primary_key=True, max_length=64, editable=False)
    account = models.ForeignKey(Account, on_delete=models.CASCADE)
    state = models.CharField(max_length=43)
    challenge = models.CharField(max_length=43)
    redirect_uri = models.CharField(max_length=80)
    expires_at = models.DateTimeField(db_index=True)


class PromoCode(models.Model):
    class Kind(models.TextChoices):
        PERCENT = "percent", "Percentage"
        FIXED = "fixed", "Fixed amount (NPR)"

    code = models.CharField(
        max_length=32, unique=True,
        validators=[RegexValidator(r"^[A-Za-z0-9][A-Za-z0-9_-]{2,31}\Z", "Use 3–32 letters, numbers, hyphens or underscores.")],
    )
    kind = models.CharField(max_length=7, choices=Kind)
    value = models.DecimalField(max_digits=9, decimal_places=2, validators=[MinValueValidator(Decimal("0.01"))])
    plan_id = models.CharField(
        "Eligible plan", max_length=32, blank=True,
        choices=[(plan_id, plan["name"]) for plan_id, plan in PLANS.items()],
        help_text="Leave blank to apply to all plans.",
    )
    enabled = models.BooleanField(default=False)
    starts_at = models.DateTimeField(null=True, blank=True)
    ends_at = models.DateTimeField(null=True, blank=True)
    max_uses = models.PositiveIntegerField(null=True, blank=True, validators=[MinValueValidator(1)])
    max_uses_per_account = models.PositiveIntegerField(default=1, validators=[MinValueValidator(1)])

    def clean_fields(self, exclude=None):
        self.code = self.code.strip().upper()
        super().clean_fields(exclude=exclude)

    def clean(self):
        if self.kind == self.Kind.PERCENT and self.value is not None and self.value > 100:
            raise ValidationError({"value": "Percentage discounts must be at most 100."})
        if self.starts_at and self.ends_at and self.ends_at <= self.starts_at:
            raise ValidationError({"ends_at": "The end must follow the start."})

    def save(self, *args, **kwargs):
        self.code = self.code.strip().upper()
        super().save(*args, **kwargs)

    def __str__(self):
        return self.code

    class Meta:
        constraints = [
            models.CheckConstraint(
                condition=Q(value__gt=0) & (~Q(kind="percent") | Q(value__lte=100)),
                name="valid_promo_value",
            ),
            models.CheckConstraint(condition=Q(max_uses_per_account__gt=0), name="positive_promo_account_limit"),
            models.CheckConstraint(
                condition=Q(max_uses__isnull=True) | Q(max_uses__gt=0), name="positive_promo_limit",
            ),
            models.CheckConstraint(
                condition=Q(starts_at__isnull=True) | Q(ends_at__isnull=True) | Q(ends_at__gt=F("starts_at")),
                name="valid_promo_window",
            ),
        ]


class Order(models.Model):
    class Provider(models.TextChoices):
        ESEWA = "esewa", "eSewa"
        KHALTI = "khalti", "Khalti"
        CELLPAY = "cellpay", "CellPay"
        PROMO = "promo", "Promo redemption"

    class Mode(models.TextChoices):
        SANDBOX = "sandbox", "Sandbox"
        LIVE = "live", "Live"

    class Status(models.TextChoices):
        PENDING = "pending", "Awaiting confirmation"
        PAID = "paid", "Verified"
        REFUNDED = "refunded", "Refunded"
        CANCELED = "canceled", "Canceled"
        EXPIRED = "expired", "Expired"

    id = models.UUIDField(primary_key=True, default=uuid.uuid4, editable=False)
    account = models.ForeignKey(Account, on_delete=models.PROTECT, related_name="orders")
    attempt = models.UUIDField(editable=False)
    provider = models.CharField(max_length=16, choices=Provider)
    mode = models.CharField(max_length=7, choices=Mode, default=Mode.SANDBOX)
    payment_method = models.CharField(max_length=48, blank=True)
    plan_id = models.CharField(max_length=32)
    plan_name = models.CharField(max_length=80)
    duration_days = models.PositiveSmallIntegerField()
    currency = models.CharField(max_length=3)
    amount_minor = models.PositiveIntegerField()
    promo = models.ForeignKey(PromoCode, on_delete=models.PROTECT, null=True, blank=True, related_name="orders")
    promo_label = models.CharField(max_length=32, blank=True)
    discount_minor = models.PositiveIntegerField(default=0)
    status = models.CharField(max_length=16, choices=Status, default=Status.PENDING)
    checkout_reference = models.CharField(max_length=128, null=True)
    checkout_url = models.URLField(max_length=1024, blank=True)
    transaction_reference = models.CharField(max_length=128, null=True)
    created_at = models.DateTimeField(auto_now_add=True)
    settled_at = models.DateTimeField(null=True)
    checked_at = models.DateTimeField(null=True)

    @property
    def payment_label(self):
        if self.provider == self.Provider.CELLPAY and self.payment_method == "FonePay":
            return "Fonepay QR via CellPay"
        return self.get_provider_display()

    @property
    def subtotal(self):
        return Decimal(self.amount_minor + self.discount_minor) / 100

    @property
    def discount(self):
        return Decimal(self.discount_minor) / 100

    @property
    def total(self):
        return Decimal(self.amount_minor) / 100

    class Meta:
        constraints = [
            models.UniqueConstraint(fields=["account", "attempt"], name="unique_account_attempt"),
            models.UniqueConstraint(fields=["provider", "mode", "checkout_reference"], name="unique_provider_checkout"),
            models.UniqueConstraint(fields=["provider", "mode", "transaction_reference"], name="unique_provider_transaction"),
            models.CheckConstraint(condition=Q(duration_days__gt=0), name="positive_order_duration"),
            models.CheckConstraint(
                condition=Q(amount_minor__gt=0) & ~Q(provider="promo") |
                    Q(amount_minor=0, provider="promo", discount_minor__gt=0, promo__isnull=False),
                name="valid_order_total",
            ),
        ]
        indexes = [models.Index(fields=["account", "status", "settled_at"])]


class PaymentEvent(models.Model):
    order = models.ForeignKey(Order, on_delete=models.PROTECT, related_name="events")
    status = models.CharField(max_length=16, choices=Order.Status)
    recorded_at = models.DateTimeField(auto_now_add=True)


class MatchDestinationCapture(models.Model):
    digest = models.CharField(max_length=64, unique=True, editable=False)
    game_id = models.CharField(max_length=48)
    platform = models.CharField(max_length=7, choices=RoutingDevice.Platform)
    game_region = models.CharField(max_length=32)
    attribution = models.CharField(max_length=24)
    captured_at = models.DateTimeField()
    imported_at = models.DateTimeField(auto_now_add=True)

    def __str__(self):
        return f"{self.game_id} · {self.platform} · {self.game_region} · capture {self.pk}"


class MatchDestination(models.Model):
    capture = models.ForeignKey(MatchDestinationCapture, on_delete=models.PROTECT, related_name="destinations")
    address = models.GenericIPAddressField(protocol="IPv4", db_index=True)
    protocol = models.CharField(max_length=3, choices=[("tcp", "TCP"), ("udp", "UDP")])
    port = models.PositiveIntegerField()
    shared_service_port = models.BooleanField()
    matches = models.JSONField()

    class Meta:
        constraints = [
            models.UniqueConstraint(fields=["capture", "address", "protocol", "port"], name="unique_match_destination"),
            models.CheckConstraint(condition=Q(port__range=(1, 65535)), name="valid_match_destination_port"),
            models.CheckConstraint(condition=Q(protocol__in=("tcp", "udp")), name="valid_match_destination_protocol"),
        ]

    def __str__(self):
        return f"{self.address}:{self.port}/{self.protocol}"


class MatchDestinationReview(models.Model):
    profile = models.CharField(max_length=32)
    revision = models.CharField(max_length=32, unique=True, editable=False)
    capture = models.ForeignKey(MatchDestinationCapture, on_delete=models.PROTECT, related_name="reviews")
    targets = models.JSONField()
    evidence = models.CharField(max_length=200)
    verified_at = models.DateTimeField()
    valid_until = models.DateTimeField()

    class Meta:
        indexes = [models.Index(fields=["profile", "-verified_at", "-id"], name="match_profile_latest_review")]
        constraints = [
            models.CheckConstraint(condition=Q(valid_until__gt=F("verified_at")), name="valid_match_review_window"),
        ]

    def __str__(self):
        return f"{self.profile} · {self.revision}"


class RouteTelemetry(models.Model):
    device = models.ForeignKey(RoutingDevice, on_delete=models.CASCADE, related_name="route_telemetry")
    event_id = models.UUIDField()
    observed_at = models.DateTimeField()
    received_at = models.DateTimeField(auto_now_add=True, db_index=True)
    game_id = models.CharField(max_length=48)
    game_region = models.CharField(max_length=32)
    kind = models.CharField(max_length=12)
    payload = models.JSONField()

    class Meta:
        constraints = [models.UniqueConstraint(fields=["device", "event_id"], name="unique_route_telemetry_event")]
        indexes = [models.Index(fields=["device", "-received_at"], name="route_telemetry_device_time")]
