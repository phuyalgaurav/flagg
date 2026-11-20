# Flagg website

Next.js serves the Flagg homepage and route comparison, the searchable game library, platform downloads, pricing, support and privacy pages. The public site forwards `/platform/` to the private Django backend for sign-in, account and wallet checkout. Pricing follows the Flagg 4.1 product catalog.

## Run locally

Start `flagg-backend` at `127.0.0.1:8000`, then run the website with Node 24 and pnpm.

```sh
pnpm install --frozen-lockfile
cp .env.example .env.local
pnpm dev
```

Open http://127.0.0.1:3000. The landing page and fallback pricing are available during backend outages. When a sandbox wallet is configured, choose a pass to continue through Django sign-in and checkout. See the backend README to create a development user and enable Google or wallet sandbox credentials.

For deployment, point `FLAGG_BACKEND_ORIGIN` at the HTTPS gateway. The Git-connected Vercel production build uses its assigned production domain and sends a short-lived OIDC token to the backend. The browser sees the same site origin for login, checkout and receipts.

```sh
pnpm typecheck
pnpm build
```

Set the relevant `FLAGG_*_DOWNLOAD_URL` to an HTTPS distribution link when a client is ready to release. The downloads page shows development status until its release URL is configured.

When the Flagg product contract changes, update `src/lib/product-contract.json` and the corresponding snapshot in `flagg-backend` together. Django uses its catalog to compute the price and term charged at checkout.

## Artwork

The campaign and category assets in `public/art` were made with the built-in ImageGen tool. The prompts requested a dark Himalayan foothill city with mint and periwinkle route trails, a cobalt industrial training compound at blue hour, and a fictional island coast with jade cliffs and aquamarine water. All three were text-free landscape compositions with original scenery.
