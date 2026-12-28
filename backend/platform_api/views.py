from urllib.parse import urlsplit

from django.conf import settings
from django.contrib.auth import login, logout
from django.contrib.auth.decorators import login_required
from django.contrib.auth.forms import AuthenticationForm
from django.db import DatabaseError, connection
from django.http import JsonResponse
from django.shortcuts import redirect, render
from django.urls import reverse
from django.utils.http import url_has_allowed_host_and_scheme
from django.views.decorators.cache import never_cache
from django.views.decorators.http import require_GET, require_POST, require_http_methods



def render_page(request, template, **context):
    return render(request, f"platform_api/{template}.html", context)


@require_GET
def health(request):
    return JsonResponse({"status": "ok"})


@require_GET
def ready(request):
    try:
        with connection.cursor() as cursor:
            cursor.execute("SELECT 1")
    except DatabaseError:
        return JsonResponse({"status": "unavailable"}, status=503)
    return JsonResponse({"status": "ready"})


@never_cache
@require_GET
def account_json(request):
    if not request.user.is_authenticated:
        return JsonResponse({"error": "sign_in_required"}, status=401)
    return JsonResponse({"id": request.user.id, "email": request.user.email})


def safe_next(request):
    candidate = request.POST.get("next") or request.GET.get("next", "")
    if candidate.startswith("/") and url_has_allowed_host_and_scheme(candidate, allowed_hosts=set()):
        return candidate
    return reverse("account")


@never_cache
@require_http_methods(["GET", "POST"])
def sign_in(request):
    destination = safe_next(request)
    if request.user.is_authenticated:
        return redirect(destination)
    form = AuthenticationForm(request, data=request.POST if request.method == "POST" else None) if settings.DEMO_LOGIN else None
    if form and form.is_bound and form.is_valid():
        login(request, form.get_user())
        return redirect(destination)
    target = urlsplit(destination)
    desktop_next = target.path == reverse("desktop_connect")
    return render_page(
        request, "sign_in", google_enabled=settings.GOOGLE_ENABLED, form=form,
        destination=destination, desktop_next=desktop_next,
    )


@require_POST
def sign_out(request):
    logout(request)
    return redirect("sign_in")


@never_cache
@login_required
@require_GET
def account(request):
    return render_page(request, "account")
