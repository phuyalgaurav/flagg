from uuid import uuid4

from django.test import TestCase
from django.urls import reverse

from . import commerce, wallets
from .catalog import PLANS
from .models import Account, Order


class AccountOrderHistoryTests(TestCase):
    def test_private_history_filters_and_retains_the_filter_when_paginating(self):
        owner = Account.objects.create_user("owner-history", first_name="Maya")
        outsider = Account.objects.create_user("outsider-history")
        paid = commerce.reserve(owner, uuid4(), PLANS["monthly"], Order.Provider.KHALTI)[0]
        commerce.record_verification(paid, wallets.paid("own-receipt"))
        Order.objects.bulk_create([
            Order(account=owner, attempt=uuid4(), provider=Order.Provider.ESEWA, plan_id="weekly",
                  plan_name="Weekly pass", duration_days=7, amount_minor=14900, currency="NPR")
            for _ in range(13)
        ])
        foreign = commerce.reserve(outsider, uuid4(), PLANS["half-year"], Order.Provider.ESEWA)[0]
        url = reverse("orders")
        self.assertRedirects(self.client.get(url), reverse("sign_in") + "?next=" + url)

        self.client.force_login(owner)
        overview = self.client.get(reverse("account"))
        self.assertContains(overview, "Welcome back, Maya.")
        self.assertEqual(len(overview.context["orders"]), 6)
        pending = self.client.get(url, {"status": "pending"})
        self.assertContains(pending, "?status=pending&amp;page=2")
        self.assertEqual(len(pending.context["page"].object_list), 12)
        self.assertNotContains(pending, "Monthly pass")
        self.assertNotContains(pending, str(foreign.id))
        self.assertIn("private", pending["Cache-Control"])
        filtered = self.client.get(url, {"status": "paid"})
        self.assertContains(filtered, reverse("receipt", args=[paid.id]))
        self.assertEqual(len(filtered.context["page"].object_list), 1)
        self.assertNotContains(self.client.get(reverse("receipts")), str(foreign.id))
