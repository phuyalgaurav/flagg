import sys
from getpass import getpass

from django.contrib.auth.models import Permission
from django.contrib.auth.password_validation import validate_password
from django.core.exceptions import ValidationError
from django.core.management.base import BaseCommand, CommandError
from django.db import IntegrityError, transaction

from platform_api.models import Account


class Command(BaseCommand):
    help = "Create a staff account that can manage promotions and view orders."

    permissions = ("view_promocode", "add_promocode", "change_promocode", "view_order")
    success_message = "Created a promo staff account."

    def add_arguments(self, parser):
        parser.add_argument("username")
        parser.add_argument("--password-stdin", action="store_true")

    @transaction.atomic
    def handle(self, *args, **options):
        username = options["username"]
        if Account.objects.filter(username=username).exists():
            raise CommandError("That username already exists. Choose a new staff username.")
        user = Account(username=username, is_staff=True)
        password = sys.stdin.readline().rstrip("\r\n") if options["password_stdin"] else getpass("Staff password: ")
        if len(password) < 16:
            raise CommandError("Use a password with at least 16 characters.")
        try:
            user.full_clean(exclude=["password"])
            validate_password(password, user)
        except ValidationError as error:
            raise CommandError("; ".join(error.messages)) from error
        user.set_password(password)
        permissions = Permission.objects.filter(
            content_type__app_label="platform_api",
            codename__in=self.permissions,
        )
        permissions = list(permissions)
        if len(permissions) != len(self.permissions):
            raise CommandError("Run database migrations before provisioning staff.")
        try:
            user.save(force_insert=True)
        except IntegrityError as error:
            raise CommandError("That username already exists.") from error
        user.user_permissions.set(permissions)
        self.stdout.write(self.success_message)
