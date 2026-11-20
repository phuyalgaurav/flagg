# Flagg website

The Next.js website includes a game-route demo, pricing, Google sign-in with Supabase Auth, a protected account, and the contract v4.1 passes (NPR 149 / 7 days, NPR 299 / 30 days, NPR 999 / 180 days) in a sandbox checkout. It uses a responsive layout for PC and phone browsers. The route demo uses illustrative measurements.

## Run locally

```sh
pnpm install --frozen-lockfile
cp .env.example .env.local
pnpm dev
```

Open `http://127.0.0.1:3000`. The landing page and pricing are available before configuration.

### Google and Supabase

1. Create or use a Flagg development Supabase project. Set its URL and publishable key in `.env.local`.
2. Configure its Google provider. Set the Google OAuth client's authorized redirect URI to the callback URL shown by Supabase, typically `https://<project-ref>.supabase.co/auth/v1/callback`.
3. Set the Supabase Site URL to the exact public origin and allowlist that origin's `/auth/callback`. For local testing use `http://127.0.0.1:3000/auth/callback` and use the same origin when opening the app.
4. Apply all migrations under `supabase/migrations/` to the isolated development project. If using `supabase db push`, first confirm the CLI is linked to that project.
5. Supply the server-only `SUPABASE_SECRET_KEY` for this development project. Leave it out of public environment variables and client code.

[Supabase Google Auth setup](https://supabase.com/docs/guides/auth/social-login/auth-google)

### Wallet checkout

- eSewa ePay v2 uses an HMAC-signed UAT form and server-side status verification. Set `ESEWA_UAT_PRODUCT_CODE` and `ESEWA_UAT_SECRET_KEY`. [eSewa developer documentation](https://developer.esewa.com.np/pages/Epay)
- Khalti KPG-2 uses sandbox initiation and server-side lookup. Set `KHALTI_SANDBOX_SECRET_KEY`. [Khalti Web Checkout documentation](https://docs.khalti.com/khalti-epayment/)
- Fonepay appears as unavailable until the merchant receives its Checkout by Fonepay integration contract and sandbox credentials. [Fonepay merchant integration FAQ](https://fonepay.com/faqs)

For provider testing use an HTTPS test origin if required by your merchant configuration. Set `NEXT_PUBLIC_SITE_URL` to that origin and allowlist its `/auth/callback` in Supabase. Test desktop and phone redirects, duplicate returns, abandoned orders and provider-confirmed refunds. The server checks the stored order and amount before access changes.

For scheduled rechecks of missed returns and refunds, set a random `CHECKOUT_RECONCILE_SECRET` of at least 32 characters. POST to `/api/checkout/reconcile` with `Authorization: Bearer <secret>` from a server-side scheduler.

Live commerce needs merchant approvals, provider contracts and the production Go entitlement service described in the specification. This website's adapters and ledger target test environments.

```sh
pnpm typecheck
pnpm build
```

## Contract v4.1 reconciliation

Shared plans come from `src/lib/product-contract.json`, generated from `../product/contract.json`. A selected plan survives Google sign-in and checkout retry. Provider handoffs use the stored order snapshot. The v4.1 migration adds immutable plan/duration snapshots, preserves historical NPR 399 orders, disables creation through the old single-price RPC, and uses the selected duration when rebuilding sandbox access after verification/refund. Apply both checked-in migrations to the isolated test project before running checkout; no hosted changes were applied during the document/UI correction. The test ledger remains separate from the production Go authority described in the specifications.

Run `node tests/checkout-consistency.mjs` to apply both migrations to a disposable embedded PostgreSQL engine and verify prices, durations, duplicate requests/payments, stacking, refunds, historical-order preservation and role denial. This tests database semantics, not provider connectivity or multi-host concurrency.
