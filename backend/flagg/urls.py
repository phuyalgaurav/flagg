from django.conf import settings
from django.contrib import admin
from django.urls import include, path

from platform_api.routing_access import routing_access

urlpatterns = [
    path("internal/routing/v1/access/<uuid:account_id>/", routing_access, name="routing_access"),
    path("platform/", include("platform_api.urls")),
    path("quadmin/", admin.site.urls),
]
if settings.GOOGLE_ENABLED:
    urlpatterns.append(path("platform/oauth/", include("allauth.urls")))
