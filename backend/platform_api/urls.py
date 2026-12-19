from django.urls import path

from . import analytics, desktop_sign_in, views
from .routing_sessions import routing_device_enrollment

urlpatterns = [
    path("healthz", views.health),
    path("readyz", views.ready),
    path("api/v1/catalog/", views.catalog, name="catalog"),
    path("api/v1/account/", views.account_json, name="account_json"),
    path("oauth/google/desktop/", desktop_sign_in.preview_entry, name="desktop_preview_entry"),
    path("desktop/connect/", desktop_sign_in.connect, name="desktop_connect"),
    path("api/v1/auth/desktop/exchange/", desktop_sign_in.exchange, name="desktop_exchange"),
    path("api/v1/auth/desktop/access/", desktop_sign_in.access, name="desktop_access"),
    path("desktop/legacy/exchange/", desktop_sign_in.exchange, {"legacy": True}, name="desktop_legacy_exchange"),
    path("desktop/legacy/account/", desktop_sign_in.legacy_snapshot, {"resource": "account"}, name="desktop_legacy_account"),
    path("desktop/legacy/devices/", desktop_sign_in.legacy_snapshot, {"resource": "devices"}, name="desktop_legacy_devices"),
    path("api/v1/routing/devices/", routing_device_enrollment),
    path("sign-in/", views.sign_in, name="sign_in"),
    path("sign-out/", views.sign_out, name="sign_out"),
    path("account/", views.account, name="account"),
    path("account/activity/", analytics.game_activity, name="game_activity"),
    path("account/activity/<uuid:session_id>/", analytics.game_activity, name="game_session_report"),
    path("account/orders/", views.orders, name="orders"),
    path("account/receipts/", views.receipts, name="receipts"),
    path("account/receipts/<uuid:order_id>/", views.receipt, name="receipt"),
    path("payments/cellpay/return/<str:token>/", views.cellpay_return, name="cellpay_return"),
    path("checkout/", views.checkout, name="checkout"),
    path("checkout/<uuid:order_id>/esewa/", views.esewa_handoff, name="esewa_handoff"),
    path("checkout/<uuid:order_id>/wallet/", views.resume_wallet, name="resume_wallet"),
    path("checkout/<uuid:order_id>/", views.payment_return, name="payment_return"),
]
