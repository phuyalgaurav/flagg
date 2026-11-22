import re
from hmac import compare_digest

from django.conf import settings
from django.http import Http404, JsonResponse
from django.utils import timezone
from django.views.decorators.cache import never_cache
from django.views.decorators.http import require_GET

from .commerce import access_until
from .models import Account, Order


@never_cache
@require_GET
def routing_access(request, account_id):
    """Verify production paid access for the loopback routing authority."""
    token = settings.ROUTING_ACCESS_TOKEN
    prefix = "Bearer "
    header = request.headers.get("Authorization", "")
    if (
        request.META.get("REMOTE_ADDR") not in {"127.0.0.1", "::1"}
        or request.get_host().split(":", 1)[0] not in {"127.0.0.1", "localhost"}
        or re.fullmatch(r"[A-Za-z0-9_-]{32,128}", token) is None
        or not header.startswith(prefix)
        or re.fullmatch(r"[A-Za-z0-9_-]{32,128}", header[len(prefix):]) is None
        or not compare_digest(header[len(prefix):], token)
    ):
        raise Http404

    account = Account.objects.filter(pk=account_id, is_active=True).first()
    if account is None:
        raise Http404
    paid_until = access_until(account, mode=Order.Mode.LIVE)
    return JsonResponse({"paidUntil": paid_until if paid_until and paid_until > timezone.now() else None})
