# Flagg application backend

Django 5.2 LTS owns Flagg accounts, browser sessions, the web pass catalog, wallet orders, payment verification, and access expiry. PostgreSQL is the shared database. A SQLite database is available for single-process development.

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
- `/platform/account/` shows the pass and wallet order history. `/platform/checkout/?plan=weekly` opens checkout.

## Wallet sandbox

Set the eSewa UAT and Khalti sandbox variables in `.env` to enable those adapters. Use the website origin for the wallet return URLs. A browser return displays the owned order. The **Check wallet status** action asks the provider directly and verifies the stored reference and amount. Fonepay requires merchant onboarding. [eSewa ePay](https://developer.esewa.com.np/pages/Epay), [Khalti Web Checkout](https://docs.khalti.com/khalti-epayment/)

At order creation, Django snapshots the price in paisa, currency and duration. Checkout attempts are idempotent per account. A provider transaction can settle one order. Full refunds remove the affected order from the access calculation and paid passes stack in settlement order. The event table records status transitions. A failed Khalti initiation can leave an order without a hosted URL. That attempt is recoverable through merchant reconciliation or a fresh checkout.

Run the bounded reconciliation command from a scheduler under the same environment as the web workers. It checks up to 50 pending or paid orders from the preceding 200 days per invocation, prioritizing orders least recently checked.

```sh
uv run --locked --env-file .env python manage.py reconcile_payments
uv run --locked --env-file .env python manage.py test
```

## Deployment layout

Build the Dockerfile as a private Django service behind the Next.js site or its reverse proxy. Set `FLAGG_SITE_ORIGIN` to the public HTTPS origin, generate a strong `DJANGO_SECRET_KEY`, and configure a separate PostgreSQL database and credentials using `POSTGRES_*`. Configure certificate validation with `POSTGRES_SSLMODE=verify-full` and the managed database CA. Run the migrations once before starting workers. Keep the backend listener private and set forwarded host and scheme at the trusted site proxy.

The implemented adapters target UAT and sandbox. Enabling live commerce requires approved merchant configurations, tests with each provider, an operations workflow for ambiguous initiations and partial refunds, and a migration plan if existing sandbox identities or orders need to be carried over.
