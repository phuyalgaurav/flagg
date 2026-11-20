# Flagg website

Next.js serves the Flagg landing page, illustrative route demo, pricing and privacy page. The public site forwards `/platform/` to the private Django backend for sign-in, account and wallet checkout. Pricing follows the Flagg 4.1 product catalog.

## Run locally

Start `flagg-backend` at `127.0.0.1:8000`, then run the website with Node 24 and pnpm.

```sh
pnpm install --frozen-lockfile
cp .env.example .env.local
pnpm dev
```

Open http://127.0.0.1:3000. The landing and pricing pages render independently of Django. Choose a pass to continue through Django sign-in and checkout. See the backend README to create a development user and enable Google or wallet sandbox credentials.

For deployment, set `FLAGG_SITE_ORIGIN` to the same public HTTPS origin as Django and `FLAGG_BACKEND_ORIGIN` to its private listener. Keep the service on the same public origin so the browser can use Django session cookies and CSRF protections. Terminate TLS at the site edge.

```sh
pnpm typecheck
pnpm build
```

When the Flagg product contract changes, update `src/lib/product-contract.json` and the corresponding snapshot in `flagg-backend` together. Django uses its catalog to compute the price and term charged at checkout.
