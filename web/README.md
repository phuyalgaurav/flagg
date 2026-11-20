# Flagg website

Next.js serves the Flagg landing page, illustrative route demo, pricing and privacy page. The public site forwards `/platform/` to the private Django backend for sign-in, account and wallet checkout. Pricing follows the Flagg 4.1 product catalog.

## Run locally

Start `flagg-backend` at `127.0.0.1:8000`, then run the website with Node 24 and pnpm.

```sh
pnpm install --frozen-lockfile
cp .env.example .env.local
pnpm dev
```

Open http://127.0.0.1:3000. The landing page and fallback pricing are available during backend outages. Choose a pass to continue through Django sign-in and checkout. See the backend README to create a development user and enable Google or wallet sandbox credentials.

For deployment, point `FLAGG_BACKEND_ORIGIN` at the HTTPS gateway. The Git-connected Vercel production build uses its assigned production domain and sends a short-lived OIDC token to the backend. The browser sees the same site origin for login, checkout and receipts.

```sh
pnpm typecheck
pnpm build
```

When the Flagg product contract changes, update `src/lib/product-contract.json` and the corresponding snapshot in `flagg-backend` together. Django uses its catalog to compute the price and term charged at checkout.
