import base64
import uuid
from binascii import Error

from django.core.management.base import BaseCommand, CommandError
from django.db import transaction
from django.utils import timezone

from ...models import Account, RoutingDevice
from ...routing_sessions import EnrollmentError, enroll_device


class Command(BaseCommand):
    help = "Issue, rotate or revoke a routing credential for an operator-provisioned WireGuard peer."

    def add_arguments(self, parser):
        parser.add_argument("account_id", type=uuid.UUID)
        parser.add_argument("peer_key")
        parser.add_argument("platform", choices=RoutingDevice.Platform.values)
        parser.add_argument("--revoke", action="store_true")

    def handle(self, *, account_id, peer_key, platform, revoke, **options):
        if not revoke:
            try:
                device_id, token = enroll_device(account_id, peer_key, platform, rotate=True)
            except EnrollmentError as error:
                messages = {
                    "INVALID_PEER_KEY": "Enter a canonical WireGuard public key.",
                    "ACCOUNT_ACCESS_UNAVAILABLE": "Active account not found.",
                    "DEVICE_LIMIT": "This account already has three registered peers.",
                    "DEVICE_ALREADY_REGISTERED": "This peer is already registered.",
                }
                raise CommandError(messages[str(error)]) from error
            self.stdout.write(f"{device_id} {token}")
            return
        try:
            raw_key = base64.b64decode(peer_key, validate=True)
        except (ValueError, Error):
            raw_key = b""
        if len(raw_key) != 32 or not any(raw_key) or base64.b64encode(raw_key).decode() != peer_key:
            raise CommandError("Enter a canonical WireGuard public key.")
        with transaction.atomic():
            account = Account.objects.select_for_update().filter(pk=account_id, is_active=True).first()
            if account is None:
                raise CommandError("Active account not found.")
            device = RoutingDevice.objects.filter(account=account, peer_key=peer_key, platform=platform).first()
            if device is None:
                raise CommandError("Registered device not found.")
            device.revoked_at = timezone.now()
            device.save(update_fields=["revoked_at"])
        self.stdout.write(str(device.pk))
