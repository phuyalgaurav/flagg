import uuid

from django.contrib.auth.models import AbstractUser
from django.db import models
from django.db.models import F, Q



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
