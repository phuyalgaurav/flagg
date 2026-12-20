# Flagg application backend

Players can try Flagg first, buy a pass when they want more time, and see their verified purchases and sessions in one account. Sign-in, checkout and recovery carry the player back to that account.

Django 5.2 LTS owns Flagg accounts, browser sessions, the web pass catalog, wallet orders, payment verification, and access expiry. PostgreSQL is the shared database. A SQLite database is available for single-process development.

Windows sign-in starts at `/platform/desktop/connect/` on the website. Older
clients enter through `/platform/oauth/google/desktop/` on the backend host.
[Caddy](../deploy/gvps/Caddyfile) strips cookies on that request. Both paths
use the [same Django validation](platform_api/desktop_sign_in.py) for the loopback
address, state and PKCE challenge before redirecting with a signed ticket.

## Run locally

Requires Python 3.13 and uv.

```sh
uv sync --locked
cp .env.example .env
uv run --locked --env-file .env python manage.py migrate
uv run --locked --env-file .env python manage.py createsuperuser
uv run --locked --env-file .env python manage.py runserver 127.0.0.1:8000
```

The local account can sign in through the website when `FLAGG_DEMO_LOGIN=1` and `FLAGG_DEBUG=1`. For Google sign-in, configure a Google web OAuth client and set `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`. Register `<FLAGG_SITE_ORIGIN>/platform/oauth/google/login/callback/` verbatim. New accounts require a verified Google email. Returning accounts are associated through their provider subject. The development login is disabled outside debug mode. [Google provider configuration](https://docs.allauth.org/en/latest/socialaccount/providers/google.html)

- `GET /platform/healthz` is the liveness check. `GET /platform/readyz` checks database connectivity.
- `GET /platform/api/v1/catalog/` returns the plan catalog. `GET /platform/api/v1/account/` uses the browser session.
- `/platform/account/` shows pass access and recent orders. The Orders and Receipts tabs open the full payment history and verified receipts. `/platform/checkout/?plan=weekly` opens checkout.

## Promo codes and staff admin

[Flagg Operations](https://backend.flagg.dankey.tech/quadmin/) shows customer accounts, routing pass expiry, devices, orders, payment events, promo codes, and captured and reviewed game destinations. The dashboard chart dates are UTC. Its payment mode filter controls the order counts and verified NPR total. The total uses currently verified wallet orders settled in the selected period and excludes refunded orders and promo-only redemptions. Relay status comes from the controller's local public status listener on port 8081.

Set `FLAGG_ADMIN_HOST=backend.flagg.dankey.tech` in production. Run `manage.py provision_operations_admin <username>` in the backend service environment to create individual staff access, including promo editing. Use `manage.py provision_promo_staff <username>` for promo and order access only. Both commands prompt for a password without echoing it. Staff can change their own password from the console.

A promo can be a percentage or an NPR amount. It can apply to one plan or every plan, with optional start and end dates, a total reservation limit, and a per-account limit. New codes are disabled until a staff member enables them. Use counts are reserved when checkout starts, including abandoned attempts, because an outstanding provider session can settle later. Sandbox and live reservations count separately.

Checkout recalculates the quote server-side and saves the promo and pre-discount amount with the order. A code covering the whole price can activate access without a wallet transaction. Positive totals follow the existing provider verification. Sandbox redemptions do not activate production access.

## Payment providers

| Provider | Sandbox settings | Live settings |
| --- | --- | --- |
| eSewa ePay | `ESEWA_UAT_PRODUCT_CODE`, `ESEWA_UAT_SECRET_KEY` | `ESEWA_LIVE_PRODUCT_CODE`, `ESEWA_LIVE_SECRET_KEY` |
| Khalti ePayment | `KHALTI_SANDBOX_SECRET_KEY` | `KHALTI_LIVE_SECRET_KEY` |
| CellPay UPG | `CELLPAY_SANDBOX_MERCHANT_ID`, `CELLPAY_SANDBOX_MERCHANT_NAME`, `CELLPAY_SANDBOX_SECRET_KEY`, `CELLPAY_SANDBOX_CALLBACK_TOKEN` | The corresponding `CELLPAY_LIVE_*` values and the merchant-issued `CELLPAY_LIVE_API_URL` ending in `/api` |

Khalti hosts the available wallet, connectIPS, banking and card options for the merchant. Flagg lists the CellPay categories returned for that merchant, which can include Fonepay QR, NEPALPAY QR, banking and wallets. [eSewa ePay](https://developer.esewa.com.np/pages/Epay), [Khalti gateway](https://docs.khalti.com/), [CellPay payment methods](https://upgdocs.cellpay.com.np/docs/getting-started/supported-payment-methods/)

Set `FLAGG_PAYMENT_MODE=sandbox` on a test install. The default is sandbox in local debug and live outside debug. Use `disabled` to close new checkout while preserving reconciliation for existing orders. Install approved live credentials on gvps through its protected backend environment before enabling real payments. Older orders are classified as sandbox because the previous integration used only sandbox endpoints. Production pass access counts live settlements.

Create a separate random URL-safe callback token per CellPay environment and register `<FLAGG_SITE_ORIGIN>/platform/payments/cellpay/return/<token>/` in that merchant portal. The callback accepts the `transaction_id` as a query parameter or POST field. Django looks it up on the matching CellPay environment and checks the returned order ID, transaction reference and NPR amount. The customer phone is sent on the hosted handoff and is absent from Flagg's order records. Confirm the signing and callback contract with the merchant sandbox before enabling the live configuration. [CellPay onboarding](https://upgdocs.cellpay.com.np/docs/integration-guide/prerequisites/), [signature](https://upgdocs.cellpay.com.np/docs/api-reference/generate-signature/), [status lookup](https://upgdocs.cellpay.com.np/docs/api-reference/check-transaction-status/)

eSewa and Khalti return the customer to their order. **Check wallet status** asks the provider directly. The scheduled reconciler also checks eligible orders. CellPay reconciliation requires the provider transaction ID from the return or notification. CellPay refund status and any payment without a provider reference require merchant-dashboard reconciliation with the payment provider.

At order creation, Django snapshots the price in paisa, currency and duration. Checkout attempts are idempotent per account. A provider transaction can settle one order. Full refunds remove the affected order from the access calculation and paid passes stack in settlement order. The event table records status transitions. A failed Khalti initiation can leave an order without a hosted URL. That attempt is recoverable through merchant reconciliation or a fresh checkout.

Run the bounded reconciliation command from a scheduler under the same environment as the web workers. It checks up to 50 pending or paid orders from the preceding 200 days per invocation, prioritizing orders least recently checked.

```sh
uv run --locked --env-file .env python manage.py reconcile_payments
uv run --locked --env-file .env python manage.py test
```

## Deployment layout

Build the Dockerfile as a private Django service behind the Next.js site or its reverse proxy. Set `FLAGG_SITE_ORIGIN` to the public HTTPS origin, generate a strong `DJANGO_SECRET_KEY`, and configure a separate PostgreSQL database and credentials using `POSTGRES_*`. Configure certificate validation with `POSTGRES_SSLMODE=verify-full` and the managed database CA. Run the migrations once before starting workers. Keep the backend listener private and set forwarded host and scheme at the trusted site proxy.

The implemented adapters target UAT and sandbox. Enabling live commerce requires approved merchant configurations, tests with each provider, an operations workflow for ambiguous initiations and partial refunds, and a migration plan if existing sandbox identities or orders need to be carried over.

## Routing entitlement lookup

The Go session authority reads production paid access from `GET /internal/routing/v1/access/<account UUID>/` on Django's loopback listener. Set the same dedicated `FLAGG_ROUTING_ACCESS_TOKEN` on both services. The check requires loopback and the bearer credential. It returns only the active live pass expiry for an active account.

## Routing session broker

Set the same dedicated `FLAGG_LEASE_BROKER_TOKEN` in Django and the controller. Django uses the controller's loopback listener on port 8082. After installing a device's WireGuard public key in a relay policy, run `manage.py provision_routing_device <account UUID> <peer public key> <windows|android|ios>` under the backend service environment. Deliver the returned device token through a protected channel. Running the command again rotates the token for that peer. Add `--revoke` to disable the token. Any active kernel permit expires at its existing deadline.

On a managed relay, a signed-in account can enroll a device through the website origin. `GET /platform/api/v1/routing/devices/` lists that account's devices and returns the session's CSRF token. `POST` accepts `platform` and the device-generated WireGuard `peerKey` with the `X-CSRFToken` header and returns the device bearer credential. Reissue an existing device credential with `rotate: true`. The relay allocates an address and registers the WireGuard peer when the first session is admitted.

On the backend API host, the device sends its credential as `Authorization: Bearer <device token>`. The broker looks up the active account, device ID, platform, and peer key. It accepts these requests under `/routing/v1/sessions/`.

| Endpoint | Fields |
| --- | --- |
| `POST start` | `requestId`, `gameId`, `gameRegion`, `relayId` |
| `POST renew` | Start fields and `sessionId` |
| `POST stop` | `requestId` and `sessionId` |
| `GET <session UUID>` | Uses the account and device associated with the credential |

Retry a mutation with the same request UUID and payload. A prepared result means the controller queued the action. The status endpoint returns the relay-acknowledged forwarding deadline when the permit reaches the kernel. Device credentials can use approved public profiles. Private canary operations use the separate internal operator credential.

When the selected relay publishes WireGuard connection details, a successful start or renewal returns `tunnel.address`, `tunnel.endpoint`, `tunnel.relayPublicKey`, and `tunnel.destinations`. Route only the returned destinations through that interface. The relay also enforces the protocol and port of each destination.

## Match destination logs

The [Relay match analyzer](../routing/tools/match-destinations.py) extracts remote IPv4 addresses, exact ports, and TCP or UDP from opt-in QA matches. Compare lobby and active match traffic and keep the raw traces on the QA device. Import the analyzer's JSON into Django under the backend service environment.

```sh
python manage.py match_destinations import report.json
```

Use `import -` to read the report from stdin. Importing an equivalent report twice returns the original capture and destination IDs. Match destinations can be searched by IP or game ID in Django admin. The log also has the game-server region, platform, capture time, observed match IDs, and packet counts by direction.

Confirm the exact destination carried gameplay and that the profile's publisher network, protocol, and port bounds cover it. Use the destination IDs from the import output. Add one `--endpoint` per verified destination.

```sh
python manage.py match_destinations approve "$CAPTURE_ID" --profile "$PROFILE" \
  --endpoint "$ENDPOINT_ID" --evidence "$MATCH_VERIFICATION_REF"
```

The default review lasts 24 hours. The review expires no later than seven days after the capture. Relay can query `GET /routing/v1/destinations/<profile>/` on the backend API host with its dedicated bearer credential. Configure Django with the credential's SHA-256 hex digest in `FLAGG_DESTINATION_READ_TOKEN_SHA256`. The API returns the current reviewed destinations and their expiry. Use `match_destinations export <profile>` for an offline install. The collector checks the profile's existing signed approval and publisher scope. Established sessions retain their pinned destinations.


## Player game activity

The signed-in web dashboard links to `/platform/account/activity/` for
calendar-day trends, game totals and recent session reports. The native broker
exposes `GET /routing/v1/analytics/home` and
`GET /routing/v1/analytics/sessions/<session UUID>` to enrolled devices using
the existing bearer credential. Both support `days=7` or `days=30` and the
optional `zone` IANA time zone. It defaults to Asia/Kathmandu.

Django derives ownership from the account session or device credential and
reads the loopback Go controller. Forwarding duration comes from acknowledged
relay grant windows in the routing registry. Client route comparisons and
in-game performance measurements require their own telemetry. The endpoints
keep accounting and routing access independent of reporting outages.
