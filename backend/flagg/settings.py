import os
import re
from datetime import datetime
from pathlib import Path
from urllib.parse import urlsplit

from django.core.exceptions import ImproperlyConfigured

BASE_DIR = Path(__file__).resolve().parent.parent
DEBUG = os.getenv("FLAGG_DEBUG") == "1"
SECRET_KEY = os.getenv("DJANGO_SECRET_KEY") or ("flagg-development-only" if DEBUG else "")
if not DEBUG and len(SECRET_KEY) < 50:
    raise ImproperlyConfigured("Set a strong DJANGO_SECRET_KEY (at least 50 characters).")

SITE_ORIGIN = os.getenv("FLAGG_SITE_ORIGIN", "http://127.0.0.1:3000").rstrip("/")
site = urlsplit(SITE_ORIGIN)
if (
    site.scheme not in ({"https", "http"} if DEBUG else {"https"})
    or not site.hostname or site.path or site.query or site.fragment or site.username or site.password
):
    raise ImproperlyConfigured("FLAGG_SITE_ORIGIN must be a site origin with no path.")
ALLOWED_HOSTS = [site.hostname, *os.getenv("DJANGO_INTERNAL_HOSTS", "127.0.0.1,localhost,backend").split(",")]
CSRF_TRUSTED_ORIGINS = [SITE_ORIGIN]
ADMIN_HOST = os.getenv("FLAGG_ADMIN_HOST", "").strip().lower()
if ADMIN_HOST:
    if not re.fullmatch(r"[a-z0-9-]+(?:\.[a-z0-9-]+)+", ADMIN_HOST) or ADMIN_HOST == site.hostname:
        raise ImproperlyConfigured("FLAGG_ADMIN_HOST must be a separate hostname.")
    ALLOWED_HOSTS.append(ADMIN_HOST)
    CSRF_TRUSTED_ORIGINS.append("https://" + ADMIN_HOST)
SESSION_COOKIE_SECURE = site.scheme == "https"
CSRF_COOKIE_SECURE = SESSION_COOKIE_SECURE
SESSION_COOKIE_NAME = "flagg_session"
CSRF_COOKIE_NAME = "flagg_csrf"
CSRF_COOKIE_HTTPONLY = True
SECURE_PROXY_SSL_HEADER = ("HTTP_X_FORWARDED_PROTO", "https")
SECURE_CONTENT_TYPE_NOSNIFF = True
X_FRAME_OPTIONS = "DENY"

INSTALLED_APPS = [
    "platform_api.admin_site.FlaggAdminConfig", "django.contrib.auth", "django.contrib.contenttypes", "django.contrib.sessions",
    "django.contrib.messages", "django.contrib.staticfiles",
    "allauth", "allauth.account", "allauth.socialaccount", "allauth.socialaccount.providers.google",
    "platform_api",
]
MIDDLEWARE = [
    "django.middleware.security.SecurityMiddleware",
    "flagg.edge.VercelOIDCMiddleware",
    "django.contrib.sessions.middleware.SessionMiddleware",
    "django.middleware.common.CommonMiddleware",
    "django.middleware.csrf.CsrfViewMiddleware",
    "django.contrib.auth.middleware.AuthenticationMiddleware",
    "django.contrib.messages.middleware.MessageMiddleware",
    "django.middleware.clickjacking.XFrameOptionsMiddleware",
    "allauth.account.middleware.AccountMiddleware",
]
ROOT_URLCONF = "flagg.urls"
TEMPLATES = [{
    "BACKEND": "django.template.backends.django.DjangoTemplates", "APP_DIRS": True,
    "DIRS": [BASE_DIR / "platform_api" / "templates"],
    "OPTIONS": {"context_processors": [
        "django.template.context_processors.request", "django.contrib.auth.context_processors.auth",
        "django.contrib.messages.context_processors.messages",
    ]},
}]
WSGI_APPLICATION = "flagg.wsgi.application"
AUTH_USER_MODEL = "platform_api.Account"
AUTHENTICATION_BACKENDS = ["django.contrib.auth.backends.ModelBackend", "allauth.account.auth_backends.AuthenticationBackend"]
LOGIN_URL = "/platform/sign-in/"
LOGIN_REDIRECT_URL = "/platform/account/"
ACCOUNT_LOGOUT_REDIRECT_URL = "/"
ACCOUNT_ADAPTER = "platform_api.identity.AccountAdapter"
SOCIALACCOUNT_LOGIN_ON_GET = False
SOCIALACCOUNT_EMAIL_AUTHENTICATION = False
SOCIALACCOUNT_AUTO_SIGNUP = True
SOCIALACCOUNT_STORE_TOKENS = False
GOOGLE_ENABLED = bool(os.getenv("GOOGLE_CLIENT_ID") and os.getenv("GOOGLE_CLIENT_SECRET"))
SOCIALACCOUNT_PROVIDERS = {"google": {
    "OAUTH_PKCE_ENABLED": True,
    "SCOPE": ["openid", "email", "profile"],
    "APPS": [{"client_id": os.environ["GOOGLE_CLIENT_ID"], "secret": os.environ["GOOGLE_CLIENT_SECRET"]}]
    if GOOGLE_ENABLED else [],
}}
DEMO_LOGIN = DEBUG and os.getenv("FLAGG_DEMO_LOGIN") == "1"

if os.getenv("POSTGRES_HOST"):
    DATABASES = {"default": {
        "ENGINE": "django.db.backends.postgresql", "HOST": os.environ["POSTGRES_HOST"],
        "PORT": os.getenv("POSTGRES_PORT", "5432"), "NAME": os.getenv("POSTGRES_DB", "flagg"),
        "USER": os.getenv("POSTGRES_USER", "flagg"), "PASSWORD": os.getenv("POSTGRES_PASSWORD", ""),
        "OPTIONS": {"sslmode": os.getenv("POSTGRES_SSLMODE", "require")},
    }}
elif DEBUG:
    DATABASES = {"default": {"ENGINE": "django.db.backends.sqlite3", "NAME": BASE_DIR / "db.sqlite3"}}
else:
    raise ImproperlyConfigured("Set POSTGRES_HOST for a shared PostgreSQL deployment.")

LANGUAGE_CODE = "en-us"
TIME_ZONE = "UTC"
USE_TZ = True
STATIC_URL = "/quadmin/static/"
STATIC_ROOT = BASE_DIR / "staticfiles"
DEFAULT_AUTO_FIELD = "django.db.models.BigAutoField"
DATA_UPLOAD_MAX_MEMORY_SIZE = 16_384
PAYMENT_MODE = os.getenv("FLAGG_PAYMENT_MODE", "sandbox" if DEBUG else "live")
if PAYMENT_MODE not in ("sandbox", "live", "disabled"):
    raise ImproperlyConfigured("FLAGG_PAYMENT_MODE must be sandbox, live or disabled.")

# A bounded production-access test. A blank setting leaves sandbox orders isolated.
esewa_test_access_start = os.getenv("FLAGG_ESEWA_TEST_ACCESS_START", "").strip()
try:
    ESEWA_TEST_ACCESS_START = datetime.fromisoformat(esewa_test_access_start) if esewa_test_access_start else None
except ValueError as error:
    raise ImproperlyConfigured("FLAGG_ESEWA_TEST_ACCESS_START must be an ISO 8601 timestamp.") from error
if ESEWA_TEST_ACCESS_START is not None and ESEWA_TEST_ACCESS_START.utcoffset() is None:
    raise ImproperlyConfigured("FLAGG_ESEWA_TEST_ACCESS_START must include a time-zone offset.")

ESEWA_CODE = os.getenv("ESEWA_UAT_PRODUCT_CODE", "")
ESEWA_SECRET = os.getenv("ESEWA_UAT_SECRET_KEY", "")
KHALTI_KEY = os.getenv("KHALTI_SANDBOX_SECRET_KEY", "")
ESEWA_LIVE_CODE = os.getenv("ESEWA_LIVE_PRODUCT_CODE", "")
ESEWA_LIVE_SECRET = os.getenv("ESEWA_LIVE_SECRET_KEY", "")
KHALTI_LIVE_KEY = os.getenv("KHALTI_LIVE_SECRET_KEY", "")
CELLPAY = {
    mode: {
        "merchant_id": os.getenv(f"CELLPAY_{mode.upper()}_MERCHANT_ID", ""),
        "merchant_name": os.getenv(f"CELLPAY_{mode.upper()}_MERCHANT_NAME", ""),
        "secret": os.getenv(f"CELLPAY_{mode.upper()}_SECRET_KEY", ""),
        "callback_token": os.getenv(f"CELLPAY_{mode.upper()}_CALLBACK_TOKEN", ""),
        "api": (
            "https://uatupgapi.cellpay.com.np/api" if mode == "sandbox"
            else os.getenv("CELLPAY_LIVE_API_URL", "").rstrip("/")
        ),
    }
    for mode in ("sandbox", "live")
}

# The same-origin site proxy supplies this header on the private listener.
USE_X_FORWARDED_HOST = True
SOCIALACCOUNT_ADAPTER = "platform_api.identity.SocialAccountAdapter"
SOCIALACCOUNT_ONLY = True
ACCOUNT_EMAIL_VERIFICATION = "none"

SECURE_SSL_REDIRECT = not DEBUG
SECURE_REDIRECT_EXEMPT = [r"^platform/(healthz|readyz)$", r"^internal/routing/v1/access/[0-9a-f-]{36}/$"]
ROUTING_ACCESS_TOKEN = os.getenv("FLAGG_ROUTING_ACCESS_TOKEN", "")
ROUTING_BROKER_TOKEN = os.getenv("FLAGG_LEASE_BROKER_TOKEN", "")
DESTINATION_READ_TOKEN_SHA256 = os.getenv("FLAGG_DESTINATION_READ_TOKEN_SHA256", "")
SECURE_HSTS_SECONDS = 0 if DEBUG else 31_536_000

VERCEL_TEAM_SLUG = os.getenv("FLAGG_VERCEL_TEAM_SLUG", "")
VERCEL_PROJECT_NAME = os.getenv("FLAGG_VERCEL_PROJECT_NAME", "")
