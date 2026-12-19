import jwt
from django.conf import settings
from django.core.exceptions import ImproperlyConfigured
from django.http import HttpResponseNotFound


DESKTOP_PREVIEW_ROUTES = {
    ("POST", "/platform/desktop/legacy/exchange/"),
    ("GET", "/platform/desktop/legacy/account/"),
    ("GET", "/platform/desktop/legacy/devices/"),
}


class VercelOIDCMiddleware:
    """Authenticate the website deployment independently of the visitor's session."""

    def __init__(self, get_response):
        self.get_response = get_response
        team = settings.VERCEL_TEAM_SLUG
        project = settings.VERCEL_PROJECT_NAME
        if bool(team) != bool(project):
            raise ImproperlyConfigured("Configure both Vercel OIDC identity settings.")
        self.jwks = None
        if team:
            self.issuer = f"https://oidc.vercel.com/{team}"
            self.audience = f"https://vercel.com/{team}"
            self.subject = f"owner:{team}:project:{project}:environment:production"
            self.jwks = jwt.PyJWKClient(f"{self.issuer}/.well-known/jwks", lifespan=60, timeout=2)

    def accepts(self, token):
        if not token or len(token) > 8192:
            return False
        try:
            header = jwt.get_unverified_header(token)
            kid = header.get("kid")
            if header.get("alg") != "RS256" or not isinstance(kid, str):
                return False
            # Look up cached signing keys without forcing an outbound refresh on an unknown key ID.
            key = next((key for key in self.jwks.get_signing_keys() if key.key_id == kid), None)
            if key is None:
                return False
            jwt.decode(
                token, key.key, algorithms=["RS256"],
                issuer=self.issuer, audience=self.audience, subject=self.subject,
                options={"require": ["exp", "iat", "iss", "aud", "sub"]},
            )
            return True
        except jwt.PyJWTError:
            return False

    def __call__(self, request):
        admin_path = request.path_info == "/quadmin" or request.path_info.startswith("/quadmin/")
        routing_path = request.path_info.startswith((
            "/routing/v1/sessions/", "/routing/v1/destinations/", "/routing/v1/analytics/", "/routing/v2/",
        ))
        if admin_path or routing_path or (request.method, request.path_info) in DESKTOP_PREVIEW_ROUTES:
            return (
                self.get_response(request)
                if settings.ADMIN_HOST and request.get_host().split(":", 1)[0].lower() == settings.ADMIN_HOST
                else HttpResponseNotFound()
            )
        if request.path_info.startswith("/internal/routing/v1/access/"):
            return self.get_response(request)
        public_entry = request.path_info in ("/platform/healthz", "/platform/readyz") or (
            request.method == "GET" and request.path_info == "/platform/oauth/google/desktop/"
        )
        if self.jwks and not public_entry and not self.accepts(request.headers.get("X-Flagg-Vercel-Token")):
            return HttpResponseNotFound()
        return self.get_response(request)
