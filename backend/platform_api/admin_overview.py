import http.client
import json
from datetime import datetime, time, timedelta, timezone as utc_timezone
from decimal import Decimal
from urllib.parse import urlencode

from django.conf import settings
from django.db.models import Count, OuterRef, Subquery, Sum
from django.db.models.functions import TruncDate
from django.urls import reverse
from django.utils import timezone

from .models import Account, MatchDestination, MatchDestinationReview, Order, RoutingDevice


PERIODS = (7, 30, 90)
MAX_RELAY_RESPONSE = 32 * 1024


def _daily_chart(records, field, first_day, days):
    daily = dict(records.annotate(day=TruncDate(field, tzinfo=utc_timezone.utc))
                 .values("day").annotate(total=Count("pk")).order_by().values_list("day", "total"))
    dates = [first_day + timedelta(days=offset) for offset in range(days)]
    points = [(day, daily.get(day, 0)) for day in dates]
    peak = max(daily.values(), default=0)
    return {
        "total": sum(daily.values()),
        "peak": peak,
        "points": [(day, count, round(count * 100 / peak) if peak else 0) for day, count in points],
    }


def _relay_snapshot():
    # This is the routing controller's public status interface on the local host.
    connection = http.client.HTTPConnection("127.0.0.1", 8081, timeout=0.8)
    try:
        connection.request("GET", "/v1/regions")
        response = connection.getresponse()
        raw = response.read(MAX_RELAY_RESPONSE + 1)
        if response.status != 200 or len(raw) > MAX_RELAY_RESPONSE:
            return None
        nodes = json.loads(raw).get("nodes")
        if not isinstance(nodes, list) or any(
            not isinstance(node, dict) or not isinstance(node.get("label"), str)
            or not isinstance(node.get("id"), str)
            or type(node.get("agentReporting")) is not bool
            or type(node.get("forwardingReady")) is not bool
            for node in nodes
        ):
            return None
        return nodes
    except (OSError, http.client.HTTPException, ValueError, AttributeError):
        return None
    finally:
        connection.close()


def operations_overview(request):
    request_mode = request.GET.get("mode")
    default_mode = settings.PAYMENT_MODE if settings.PAYMENT_MODE in Order.Mode.values else Order.Mode.LIVE
    mode = request_mode if request_mode in Order.Mode.values else default_mode
    days = next((period for period in PERIODS if request.GET.get("days") == str(period)), 30)
    now = timezone.now()
    today = now.astimezone(utc_timezone.utc).date()
    first_day = today - timedelta(days=days - 1)
    start = datetime.combine(first_day, time.min, tzinfo=utc_timezone.utc)
    overview = {
        "days": days, "periods": PERIODS,
        "mode": mode, "modes": Order.Mode.choices,
        "first_day": first_day, "today": today,
    }
    user = request.user

    if user.has_perm("platform_api.view_account"):
        accounts = Account.objects.filter(is_staff=False)
        overview["users"] = {
            "total": accounts.count(),
            "chart": _daily_chart(accounts.filter(date_joined__gte=start, date_joined__lte=now),
                                  "date_joined", first_day, days),
        }
    if user.has_perm("platform_api.view_routingdevice"):
        overview["devices"] = RoutingDevice.objects.filter(revoked_at__isnull=True, account__is_active=True).count()

    if user.has_perm("platform_api.view_order"):
        orders = Order.objects.filter(mode=mode)
        verified = orders.filter(status=Order.Status.PAID, settled_at__gte=start, settled_at__lte=now)
        received = verified.exclude(provider=Order.Provider.PROMO).filter(currency="NPR")
        methods = [
            {
                "label": Order(provider=row["provider"], payment_method=row["payment_method"]).payment_label,
                "count": row["count"],
                "amount": Decimal(row["amount"]) / 100,
            }
            for row in received.values("provider", "payment_method").annotate(
                count=Count("pk"), amount=Sum("amount_minor"),
            ).order_by("-amount", "provider", "payment_method")
        ]
        overview["payments"] = {
            "settled": _daily_chart(verified, "settled_at", first_day, days),
            "gross": sum((method["amount"] for method in methods), start=Decimal(0)),
            "methods": methods,
            "pending": orders.filter(status=Order.Status.PENDING).count(),
            "recent": orders.order_by("-created_at", "-id")[:8],
            "url": reverse("admin:platform_api_order_changelist") + "?" + urlencode({"mode__exact": mode}),
        }
    if user.has_perm("platform_api.view_matchdestination"):
        overview["destinations"] = MatchDestination.objects.values("address", "port", "protocol").distinct().count()
    if user.has_perm("platform_api.view_matchdestinationreview"):
        reviews = MatchDestinationReview.objects.all()
        latest = reviews.filter(profile=OuterRef("profile")).order_by("-verified_at", "-pk").values("pk")[:1]
        current = reviews.filter(pk=Subquery(latest), valid_until__gt=now)
        overview["routes"] = {
            "profile_count": current.count(),
            "reviews": current.select_related("capture").order_by("valid_until", "profile")[:6],
            "relays": _relay_snapshot(),
        }

    return {"overview": overview}
