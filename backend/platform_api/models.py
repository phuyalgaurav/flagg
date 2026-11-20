import uuid
from decimal import Decimal

from django.contrib.auth.models import AbstractUser
from django.db import models
from django.db.models import Q


class Account(AbstractUser):
    id = models.UUIDField(primary_key=True, default=uuid.uuid4, editable=False)


class Order(models.Model):
    class Provider(models.TextChoices):
        ESEWA = "esewa", "eSewa"
        KHALTI = "khalti", "Khalti"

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
    plan_id = models.CharField(max_length=32)
    plan_name = models.CharField(max_length=80)
    duration_days = models.PositiveSmallIntegerField()
    currency = models.CharField(max_length=3)
    amount_minor = models.PositiveIntegerField()
    status = models.CharField(max_length=16, choices=Status, default=Status.PENDING)
    checkout_reference = models.CharField(max_length=128, null=True)
    checkout_url = models.URLField(max_length=1024, blank=True)
    transaction_reference = models.CharField(max_length=128, null=True)
    created_at = models.DateTimeField(auto_now_add=True)
    settled_at = models.DateTimeField(null=True)
    checked_at = models.DateTimeField(null=True)

    @property
    def total(self):
        return Decimal(self.amount_minor) / 100

    class Meta:
        constraints = [
            models.UniqueConstraint(fields=["account", "attempt"], name="unique_account_attempt"),
            models.UniqueConstraint(fields=["provider", "checkout_reference"], name="unique_provider_checkout"),
            models.UniqueConstraint(fields=["provider", "transaction_reference"], name="unique_provider_transaction"),
            models.CheckConstraint(condition=Q(amount_minor__gt=0, duration_days__gt=0), name="positive_order_snapshot"),
        ]
        indexes = [models.Index(fields=["account", "status", "settled_at"])]


class PaymentEvent(models.Model):
    order = models.ForeignKey(Order, on_delete=models.PROTECT, related_name="events")
    status = models.CharField(max_length=16, choices=Order.Status)
    recorded_at = models.DateTimeField(auto_now_add=True)
