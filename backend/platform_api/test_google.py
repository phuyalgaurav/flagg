from unittest.mock import patch
from urllib.parse import parse_qs, urlsplit

from allauth.socialaccount.models import SocialAccount
from django.test import Client, TestCase, override_settings
from django.urls import include, path, reverse

from .models import Account

urlpatterns = [
    path("platform/", include("platform_api.urls")),
    path("platform/oauth/", include("allauth.urls")),
]

SITE = "https://flagg-platform.vercel.app"
HOST = urlsplit(SITE).netloc
CLIENT_ID = "flagg-test.apps.googleusercontent.com"
GOOGLE_APP = {
    "google": {
        "OAUTH_PKCE_ENABLED": True,
        "SCOPE": ["openid", "email", "profile"],
        "APPS": [{"client_id": CLIENT_ID, "secret": "test-secret"}],
    }
}


@override_settings(
    ROOT_URLCONF=__name__, ALLOWED_HOSTS=[HOST], GOOGLE_ENABLED=True,
    SOCIALACCOUNT_PROVIDERS=GOOGLE_APP, CSRF_TRUSTED_ORIGINS=[SITE],
)
class GoogleSignInTests(TestCase):
    def setUp(self):
        self.browser = Client(enforce_csrf_checks=True, headers={"host": HOST})

    def begin(self, destination):
        page = self.browser.get(reverse("sign_in"), {"next": destination}, secure=True)
        self.assertContains(page, "Sign in with Google")
        return self.browser.post(reverse("google_login"), {
            "csrfmiddlewaretoken": self.browser.cookies["flagg_csrf"].value,
            "next": page.context["destination"],
        }, secure=True, headers={"origin": SITE})

    def test_google_handoff_requires_csrf_and_keeps_the_selected_pass(self):
        url = reverse("google_login")
        self.assertEqual(self.browser.post(url, secure=True, headers={"origin": SITE}).status_code, 403)
        destination = reverse("checkout") + "?plan=half-year"
        response = self.begin(destination)
        google = urlsplit(response["Location"])
        parameters = parse_qs(google.query)
        self.assertEqual(google.netloc, "accounts.google.com")
        self.assertEqual(parameters["client_id"], [CLIENT_ID])
        self.assertEqual(parameters["redirect_uri"], [SITE + reverse("google_callback")])
        self.assertEqual(parameters["code_challenge_method"], ["S256"])

        with patch("allauth.socialaccount.providers.oauth2.client.OAuth2Client.get_access_token",
                   return_value={"access_token": "test-access-token", "id_token": "test-id-token"}) as exchange:
            with patch("allauth.socialaccount.providers.google.views.GoogleOAuth2Adapter._decode_id_token",
                       return_value={"sub": "google-account-id", "email": "player@example.com", "email_verified": True}):
                callback = self.browser.get(reverse("google_callback"), {
                    "code": "google-code", "state": parameters["state"][0],
                }, secure=True)
        self.assertEqual(callback["Location"], destination)
        self.assertTrue(exchange.call_args.kwargs["pkce_code_verifier"])
        identity = SocialAccount.objects.get(provider="google", uid="google-account-id")
        self.assertEqual(identity.user.email, "player@example.com")
        account = self.browser.get(reverse("account_json"), secure=True)
        self.assertEqual(account.json()["id"], str(identity.user.pk))

    @patch("allauth.socialaccount.providers.oauth2.client.OAuth2Client.get_access_token")
    def test_invalid_state_does_not_contact_google_or_create_an_account(self, exchange):
        self.begin("https://other.example/")
        self.browser.get(reverse("google_callback"), {"state": "unrecognized", "code": "invalid"}, secure=True)
        exchange.assert_not_called()
        self.assertEqual(Account.objects.count(), 0)
        self.assertEqual(self.browser.get(reverse("account_json"), secure=True).status_code, 401)

    def test_google_returns_to_the_windows_confirmation_page(self):
        desktop = self.browser.get(reverse("desktop_connect"), {
            "platform": "windows", "response_type": "code", "code_challenge_method": "S256",
            "redirect_uri": "http://127.0.0.1:49152/oauth/callback", "state": "s" * 43,
            "code_challenge": "c" * 43,
        }, secure=True)
        destination = desktop.url
        sign_in = self.browser.get(destination, secure=True)
        self.assertEqual(parse_qs(urlsplit(sign_in.url).query)["next"], [destination])
        google = urlsplit(self.begin(destination).url)
        self.assertEqual(google.hostname, "accounts.google.com")
        with patch("allauth.socialaccount.providers.oauth2.client.OAuth2Client.get_access_token",
                   return_value={"access_token": "test-access-token", "id_token": "test-id-token"}):
            with patch("allauth.socialaccount.providers.google.views.GoogleOAuth2Adapter._decode_id_token",
                       return_value={"sub": "desktop-google-id", "email": "desktop@example.com", "email_verified": True}):
                callback = self.browser.get(reverse("google_callback"), {
                    "code": "google-code", "state": parse_qs(google.query)["state"][0],
                }, secure=True)
        self.assertEqual(callback.url, destination)
        page = self.browser.get(callback.url, secure=True)
        self.assertContains(page, "Connect Windows app")
        self.assertContains(page, "desktop@example.com")
