from datetime import timedelta
from urllib.parse import urlsplit
from uuid import UUID, uuid4

from django.conf import settings
from django.contrib.auth import login, logout
from django.contrib.auth.decorators import login_required
from django.contrib.auth.forms import AuthenticationForm
from django.core.paginator import Paginator
from django.db import DatabaseError, connection
from django.http import Http404, JsonResponse
from django.shortcuts import get_object_or_404, redirect, render
from django.urls import reverse
from django.utils import timezone
from django.utils.http import url_has_allowed_host_and_scheme
from django.views.decorators.cache import never_cache
from django.views.decorators.http import require_GET, require_POST, require_http_methods

from . import commerce, wallets
from .catalog import CONTRACT, PLANS
from .models import Order


def render_page(request, template, **context):
    return render(request, f"platform_api/{template}.html", context)


def owned_order(request, order_id):
    return get_object_or_404(Order, id=order_id, account=request.user)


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


@require_GET
def catalog(request):
    public_catalog = {key: CONTRACT[key] for key in ("version", "plans", "freeSeconds", "maxDevices")}
    public_catalog["wallets"] = [
        {"id": provider.value, "label": provider.label}
        for provider, enabled in wallets.available_wallets().items() if enabled
    ]
    return JsonResponse(public_catalog)


@never_cache
@require_GET
def account_json(request):
    if not request.user.is_authenticated:
        return JsonResponse({"error": "sign_in_required"}, status=401)
    return JsonResponse({"id": request.user.id, "email": request.user.email, "accessUntil": commerce.access_until(request.user)})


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
    return render_page(
        request, "sign_in", google_enabled=settings.GOOGLE_ENABLED, form=form,
        destination=destination, checkout_next=urlsplit(destination).path == reverse("checkout"),
    )


@require_POST
def sign_out(request):
    logout(request)
    return redirect("/")


@never_cache
@login_required
@require_GET
def account(request):
    until = commerce.access_until(request.user)
    return render_page(request, "account", until=until, active=bool(until and until > timezone.now()),
                       orders=request.user.orders.order_by("-created_at", "-id")[:10])


@never_cache
@login_required
@require_GET
def receipts(request):
    settled = request.user.orders.filter(settled_at__isnull=False).order_by("-settled_at", "-id")
    page = Paginator(settled, 12).get_page(request.GET.get("page"))
    return render_page(request, "receipts", page=page)


@never_cache
@login_required
@require_GET
def receipt(request, order_id):
    order = get_object_or_404(request.user.orders, id=order_id, settled_at__isnull=False)
    return render_page(request, "receipt", order=order)


@never_cache
@login_required
@require_http_methods(["GET", "POST"])
def checkout(request):
    data = request.POST if request.method == "POST" else request.GET
    plan = PLANS.get(data.get("plan", "monthly"))
    if plan is None:
        raise Http404
    availability = wallets.available_wallets()
    if request.method == "GET":
        enabled = [(provider, provider.label) for provider, available in availability.items() if available]
        return render_page(request, "checkout", plan=plan, attempt=uuid4(), wallets=enabled)

    provider = data.get("provider")
    if not availability.get(provider):
        return JsonResponse({"error": "wallet_unavailable"}, status=503)
    try:
        attempt = UUID(data.get("attempt", ""))
        order, created = commerce.reserve(request.user, attempt, plan, provider)
    except ValueError:
        return JsonResponse({"error": "invalid_checkout_attempt"}, status=400)
    except commerce.CheckoutConflict as error:
        return JsonResponse({"error": str(error)}, status=409)

    if order.status != Order.Status.PENDING:
        return redirect("payment_return", order_id=order.id)
    if provider == Order.Provider.ESEWA:
        return redirect("esewa_handoff", order_id=order.id)
    try:
        if created:
            order.checkout_reference, order.checkout_url = wallets.start_khalti(order)
            order.save(update_fields=["checkout_reference", "checkout_url"])
        if order.checkout_url:
            return redirect(wallets.khalti_url(order.checkout_url, order.checkout_reference))
    except (wallets.WalletError, DatabaseError):
        # An uncertain initiate cannot safely be replayed with this attempt ID.
        pass
    return redirect("payment_return", order_id=order.id)


@never_cache
@login_required
@require_GET
def esewa_handoff(request, order_id):
    order = owned_order(request, order_id)
    if order.provider != Order.Provider.ESEWA or not wallets.available_wallets()[Order.Provider.ESEWA]:
        raise Http404
    if order.status != Order.Status.PENDING:
        return redirect("payment_return", order_id=order.id)
    return render_page(request, "esewa", order=order, action=wallets.ESEWA_FORM, fields=wallets.esewa_form(order))


@never_cache
@login_required
@require_http_methods(["GET", "POST"])
def payment_return(request, order_id):
    order = owned_order(request, order_id)
    error = None
    if request.method == "POST":
        try:
            order = commerce.reconcile(order, cooldown=timedelta(seconds=5))
        except wallets.WalletError:
            error = "The wallet status is unavailable. Try again in a moment."
        else:
            return redirect("payment_return", order_id=order.id)
    wallet_enabled = wallets.available_wallets()[order.provider]
    can_check = wallet_enabled and (order.provider == Order.Provider.ESEWA or bool(order.checkout_reference))
    can_resume = order.status == Order.Status.PENDING and can_check and (
        order.provider == Order.Provider.ESEWA or bool(order.checkout_url)
    )
    return render_page(request, "order", order=order, error=error, can_resume=can_resume, can_check=can_check)


@never_cache
@login_required
@require_GET
def resume_wallet(request, order_id):
    order = owned_order(request, order_id)
    if order.status == Order.Status.PENDING and wallets.available_wallets()[order.provider]:
        if order.provider == Order.Provider.ESEWA:
            return redirect("esewa_handoff", order_id=order.id)
        if order.checkout_url and order.checkout_reference:
            try:
                return redirect(wallets.khalti_url(order.checkout_url, order.checkout_reference))
            except wallets.WalletError:
                pass
    return redirect("payment_return", order_id=order.id)
