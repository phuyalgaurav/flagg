import base64
import secrets
import uuid
from binascii import Error

from django.core.management.base import BaseCommand, CommandError
from django.db import IntegrityError, transaction
from django.utils import timezone

from ...models import Account, RoutingDevice
from ...routing_sessions import credential_digest


class Command(BaseCommand):
    help = "Issue, rotate or revoke a routing credential for an operator-provisioned WireGuard peer."

    def add_arguments(self, parser):
        parser.add_argument("account_id", type=uuid.UUID)
        parser.add_argument("peer_key")
        parser.add_argument("platform", choices=RoutingDevice.Platform.values)
        parser.add_argument("--revoke", action="store_true")

    def handle(self, *, account_id, peer_key, platform, revoke, **options):
        try:
            raw_key = base64.b64decode(peer_key, validate=True)
        except (ValueError, Error):
            raw_key = b""
        if len(raw_key) != 32 or not any(raw_key) or base64.b64encode(raw_key).decode() != peer_key:
            raise CommandError("Enter a canonical WireGuard public key.")
        try:
            with transaction.atomic():
                account = Account.objects.select_for_update().filter(pk=account_id, is_active=True).first()
                if account is None:
                    raise CommandError("Active account not found.")
                devices = RoutingDevice.objects.filter(account=account)
                registered = devices.filter(peer_key=peer_key, platform=platform).first()
                if revoke:
                    if registered is None:
                        raise CommandError("Registered device not found.")
                    devices.filter(pk=registered.pk).update(revoked_at=timezone.now())
                    self.stdout.write(str(registered.pk))
                    return
                if registered is None and devices.count() >= 3:
                    raise CommandError("This account already has three registered peers.")
                token = "frt1_" + secrets.token_urlsafe(32)
                device = registered or RoutingDevice(account=account, peer_key=peer_key, platform=platform)
                device.credential_digest = credential_digest(token)
                device.revoked_at = None
                device.save()
        except IntegrityError as error:
            raise CommandError("This peer is already registered.") from error
        self.stdout.write(f"{device.pk} {token}")
