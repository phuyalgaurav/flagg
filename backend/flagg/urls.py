from django.conf import settings
from django.contrib import admin
from django.urls import include, path

from platform_api.analytics import native_analytics
from platform_api.match_destinations import reviewed_destinations
from platform_api.routing_access import routing_access
from platform_api.route_telemetry import ingest_route_telemetry
from platform_api.routing_sessions import (
    routing_options, routing_session_action, routing_session_status, routing_v2_action, routing_v2_status,
)

urlpatterns = [
    path("internal/routing/v1/access/<uuid:account_id>/", routing_access, name="routing_access"),
    path("routing/v1/analytics/telemetry", ingest_route_telemetry, name="route_telemetry"),
    path("routing/v1/analytics/home", native_analytics, name="native_analytics"),
    path("routing/v1/analytics/sessions/<uuid:session_id>", native_analytics, name="native_session_analytics"),
    path("routing/v2/games/<slug:game_id>/routing-options", routing_options),
    path("routing/v2/route-attempts", routing_v2_action, {"action": "attempt"}),
    path("routing/v2/route-attempts/<uuid:attempt_id>/measurements", routing_v2_action, {"action": "measurements"}),
    path("routing/v2/sessions/start", routing_v2_action, {"action": "start"}),
    path("routing/v2/sessions/renew", routing_v2_action, {"action": "renew"}),
    path("routing/v2/sessions/stop", routing_v2_action, {"action": "stop"}),
    path("routing/v2/sessions/<uuid:session_id>", routing_v2_status),
    path("routing/v1/sessions/start", routing_session_action, {"action": "start"}),
    path("routing/v1/sessions/renew", routing_session_action, {"action": "renew"}),
    path("routing/v1/sessions/stop", routing_session_action, {"action": "stop"}),
    path("routing/v1/sessions/<uuid:session_id>", routing_session_status),
    path("routing/v1/destinations/<slug:profile>/", reviewed_destinations),
    path("platform/", include("platform_api.urls")),
    path("quadmin/", admin.site.urls),
]
if settings.GOOGLE_ENABLED:
    urlpatterns.append(path("platform/oauth/", include("allauth.urls")))
