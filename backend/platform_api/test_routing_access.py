from django.test import TestCase, override_settings
from django.urls import reverse
from .models import Account


@override_settings(DEBUG=True, ROUTING_ACCESS_TOKEN="test_token_" + "x" * 32)
class RoutingAccessTests(TestCase):
    def setUp(self):
        self.account = Account.objects.create_user("routing-test")
        self.url = reverse("routing_access", args=[self.account.pk])
        self.headers = {"HTTP_HOST": "127.0.0.1", "HTTP_AUTHORIZATION": "Bearer test_token_" + "x" * 32}

    def test_requires_the_service_token_and_loopback(self):
        self.assertEqual(self.client.get(self.url, HTTP_HOST="127.0.0.1").status_code, 404)
        self.assertEqual(self.client.get(self.url, REMOTE_ADDR="192.0.2.1", **self.headers).status_code, 404)

    @override_settings(SECURE_SSL_REDIRECT=True, VERCEL_TEAM_SLUG="fixture", VERCEL_PROJECT_NAME="routing-fixture")
    def test_loopback_lookup_with_production_transport_settings(self):
        self.assertEqual(self.client.get(self.url, **self.headers).json(), {"active": True})


    def test_disabled_account_cannot_route(self):
        self.account.is_active = False
        self.account.save()
        self.assertEqual(self.client.get(self.url, **self.headers).status_code, 404)
