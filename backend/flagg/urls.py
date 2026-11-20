from django.conf import settings
from django.urls import include, path

urlpatterns = [path("platform/", include("platform_api.urls"))]
if settings.GOOGLE_ENABLED:
    urlpatterns.append(path("platform/oauth/", include("allauth.urls")))
