from datetime import timedelta
from hmac import compare_digest
import json
from urllib.parse import parse_qs, urlsplit
from uuid import UUID, uuid4

from django.conf import settings
from django.contrib.auth import login, logout
from django.contrib.auth.decorators import login_required
from django.contrib.auth.forms import AuthenticationForm
from django.core.paginator import Paginator
from django.db import DatabaseError, IntegrityError, connection
from django.http import Http404, JsonResponse
from django.shortcuts import get_object_or_404, redirect, render
from django.urls import reverse
from django.utils import timezone
from django.utils.http import url_has_allowed_host_and_scheme
from django.views.decorators.cache import never_cache
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_GET, require_POST, require_http_methods

from . import commerce, promos, wallets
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
    public_catalog["paymentMode"] = settings.PAYMENT_MODE
    public_catalog["promoAvailable"] = settings.PAYMENT_MODE in Order.Mode.values and promos.active_codes().exists()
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
    target = urlsplit(destination)
    checkout_next = target.path == reverse("checkout")
    desktop_next = target.path == reverse("desktop_connect")
    selected_plan = parse_qs(target.query).get("plan", ["monthly"])[0]
    plan = PLANS.get(selected_plan) if checkout_next else None
    return render_page(
        request, "sign_in", google_enabled=settings.GOOGLE_ENABLED, form=form,
        destination=destination, checkout_next=checkout_next, desktop_next=desktop_next, plan=plan,
        quote=promos.Quote(plan["amountMinor"], 0) if plan else None,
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
    now = timezone.now()
    return render_page(
        request, "account", until=until, now=now, active=bool(until and until > now),
        orders=request.user.orders.order_by("-created_at", "-id")[:6],
        sandbox=settings.DEBUG and settings.PAYMENT_MODE == Order.Mode.SANDBOX,
        checkout_available=any(wallets.available_wallets().values()),
    )


@never_cache
@login_required
@require_GET
def orders(request):
    status = request.GET.get("status", "")
    if status not in Order.Status.values:
        status = ""
    history = request.user.orders.order_by("-created_at", "-id")
    if status:
        history = history.filter(status=status)
    page = Paginator(history, 12).get_page(request.GET.get("page"))
    return render_page(
        request, "orders", page=page, status=status, statuses=Order.Status.choices,
    )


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


def checkout_page(request, plan, attempt, availability, methods, error=None, quote=None, draft_code=""):
    quote = quote or promos.Quote(plan["amountMinor"], 0)
    options = [
        (provider.value, provider.label)
        for provider, enabled in availability.items() if enabled and provider != Order.Provider.CELLPAY
        and (provider != Order.Provider.KHALTI or quote.total_minor >= 1000)
    ] if quote.total_minor else []
    if quote.total_minor:
        options.extend((f"cellpay:{code}", label + " via CellPay") for code, label in methods.items())
    return render(request, "platform_api/checkout.html", {
        "plan": plan, "attempt": attempt, "wallets": options, "cellpay": bool(methods and quote.total_minor),
        "mode": settings.PAYMENT_MODE, "error": error, "quote": quote, "draft_code": draft_code,
        "esewa_test_access_until": (
            commerce.esewa_test_access_expiry(timezone.now()) if availability[Order.Provider.ESEWA] else None
        ),
    }, status=400 if error else 200)


@never_cache
@login_required
@require_http_methods(["GET", "POST"])
def checkout(request):
    data = request.POST if request.method == "POST" else request.GET
    plan = PLANS.get(data.get("plan", "monthly"))
    if plan is None:
        raise Http404
    mode = settings.PAYMENT_MODE
    availability = wallets.available_wallets()
    provider, _, method = data.get("provider", "").partition(":")
    applying = request.method == "POST" and data.get("action") == "apply_promo"
    methods = {}
    if availability[Order.Provider.CELLPAY] and (
        request.method == "GET" or applying or provider == Order.Provider.CELLPAY
    ):
        try:
            methods = wallets.cellpay_methods(mode)
        except wallets.WalletError:
            pass
    if request.method == "GET":
        return checkout_page(request, plan, uuid4(), availability, methods)

    if data.get("mode", Order.Mode.SANDBOX) != mode:
        return JsonResponse({"error": "checkout_mode_changed"}, status=409)
    try:
        attempt = UUID(data.get("attempt", ""))
    except ValueError:
        return JsonResponse({"error": "invalid_checkout_attempt"}, status=400)

    code = promos.normalize(data.get("promo_code", ""))[:33]
    if applying and mode in Order.Mode.values:
        try:
            quote = promos.quote(request.user, mode, plan, code)
        except promos.PromoError as error:
            return checkout_page(request, plan, attempt, availability, methods, str(error), draft_code=code)
        return checkout_page(request, plan, attempt, availability, methods, quote=quote, draft_code=code)

    redeem = provider == Order.Provider.PROMO and mode in Order.Mode.values
    if not (availability.get(provider) or redeem) or (provider != Order.Provider.CELLPAY and method):
        return JsonResponse({"error": "wallet_unavailable"}, status=503)

    expected_minor = None
    if code:
        try:
            expected_minor = int(data.get("quoted_minor", ""))
        except ValueError:
            return checkout_page(request, plan, attempt, availability, methods, "Apply the promo code to review your total.")
    phone = data.get("cellpay_phone", "").strip()
    validation_error = None
    if provider == Order.Provider.CELLPAY:
        if method not in methods:
            validation_error = "This CellPay method is currently unavailable."
        elif not wallets.CELLPAY_PHONE.fullmatch(phone):
            validation_error = "Enter a 10-digit phone number for CellPay."
    if validation_error:
        try:
            quote = promos.quote(request.user, mode, plan, code)
        except promos.PromoError:
            quote = None
        return checkout_page(request, plan, attempt, availability, methods, validation_error, quote, code)

    try:
        order, created = commerce.reserve(request.user, attempt, plan, provider, mode, method, code, expected_minor)
    except commerce.CheckoutConflict as error:
        return JsonResponse({"error": str(error)}, status=409)
    except promos.PromoError as error:
        return checkout_page(request, plan, attempt, availability, methods, str(error), draft_code=code)

    if order.status != Order.Status.PENDING:
        return redirect("payment_return", order_id=order.id)
    if provider == Order.Provider.ESEWA:
        return redirect("esewa_handoff", order_id=order.id)
    if provider == Order.Provider.CELLPAY:
        if not created:
            return redirect("payment_return", order_id=order.id)
        action, fields = wallets.cellpay_form(order, phone)
        return render_page(request, "handoff", order=order, action=action, fields=fields, multipart=True)
    try:
        if created:
            order.checkout_reference, order.checkout_url = wallets.start_khalti(order)
            order.save(update_fields=["checkout_reference", "checkout_url"])
        if order.checkout_url:
            return redirect(wallets.khalti_url(order.checkout_url, order.checkout_reference, order.mode))
    except (wallets.WalletError, DatabaseError):
        # An uncertain initiate cannot safely be replayed with this attempt ID.
        pass
    return redirect("payment_return", order_id=order.id)


@never_cache
@login_required
@require_http_methods(["GET", "POST"])
def esewa_handoff(request, order_id):
    order = owned_order(request, order_id)
    if order.provider != Order.Provider.ESEWA or not wallets.available_wallets(order.mode)[Order.Provider.ESEWA]:
        raise Http404
    if order.status != Order.Status.PENDING or order.checkout_reference:
        return redirect("payment_return", order_id=order.id)
    if request.method == "GET":
        return render_page(request, "handoff", order=order, prepare_esewa=True)
    # eSewa accepts a transaction UUID once. Keep the original order for status lookup.
    claimed = Order.objects.filter(
        pk=order.pk, status=Order.Status.PENDING, checkout_reference__isnull=True,
    ).update(checkout_reference=str(order.id))
    if not claimed:
        return redirect("payment_return", order_id=order.id)
    return render_page(
        request, "handoff", order=order, action=wallets.esewa_action(order),
        fields=wallets.esewa_form(order), auto_submit=True,
    )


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
    can_check = wallets.can_check(order)
    can_resume = order.status == Order.Status.PENDING and can_check and bool(order.checkout_url)
    can_retry = order.status == Order.Status.PENDING and order.provider == Order.Provider.ESEWA
    return render_page(
        request, "order", order=order, error=error, can_resume=can_resume, can_check=can_check, can_retry=can_retry,
    )


@never_cache
@login_required
@require_GET
def resume_wallet(request, order_id):
    order = owned_order(request, order_id)
    if order.status == Order.Status.PENDING and wallets.available_wallets(order.mode).get(order.provider):
        if order.provider == Order.Provider.KHALTI and order.checkout_url and order.checkout_reference:
            try:
                return redirect(wallets.khalti_url(order.checkout_url, order.checkout_reference, order.mode))
            except wallets.WalletError:
                pass
    return redirect("payment_return", order_id=order.id)


@never_cache
@csrf_exempt
@require_http_methods(["GET", "POST"])
def cellpay_return(request, token):
    if not wallets.CALLBACK_TOKEN.fullmatch(token):
        raise Http404
    modes = [
        mode for mode in Order.Mode
        if (config := wallets.cellpay_config(mode)) and compare_digest(token, config["callback_token"])
    ]
    if len(modes) != 1:
        raise Http404
    mode = modes[0]
    payload = request.GET if request.method == "GET" else request.POST
    if request.method == "POST" and request.content_type == "application/json":
        try:
            payload = json.loads(request.body)
        except (ValueError, UnicodeDecodeError):
            return JsonResponse({"error": "invalid_payment_notice"}, status=400)
    reference = payload.get("transaction_id") if isinstance(payload, dict) else None
    if not isinstance(reference, str) or not wallets.CELLPAY_REFERENCE.fullmatch(reference):
        return JsonResponse({"error": "invalid_payment_reference"}, status=400)

    # The notice provides only a lookup key. The gateway must return the stored
    # merchant order ID, matching NPR amount, and an authoritative status.
    orders = Order.objects.filter(provider=Order.Provider.CELLPAY, mode=mode)
    order = orders.filter(checkout_reference=reference).first()
    try:
        if order:
            order = commerce.reconcile(order)
        else:
            details = wallets.cellpay_lookup(mode, reference)
            try:
                order_id = UUID(details.get("orderId", ""))
            except (ValueError, AttributeError, TypeError):
                raise Http404
            order = get_object_or_404(orders, id=order_id)
            status = wallets.cellpay_verification(order, reference, details)
            order = commerce.record_verification(order, status, checkout_reference=reference)
    except (wallets.WalletError, IntegrityError):
        return JsonResponse({"error": "payment_verification_unavailable"}, status=503)

    if request.method == "POST":
        return JsonResponse({"received": True})
    response = redirect("payment_return", order_id=order.id) if request.user.pk == order.account_id else redirect("account")
    response["Referrer-Policy"] = "no-referrer"
    return response
