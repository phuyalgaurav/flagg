# Flagg website

Next.js serves the Flagg homepage and route comparison, the searchable game library, platform downloads, pricing, support and privacy pages. The public site forwards `/platform/` to the private Django backend for sign-in, account and wallet checkout. Pricing follows the Flagg 4.1 product catalog.

## Run locally

Start `flagg-backend` at `127.0.0.1:8000`, then run the website with Node 24 and pnpm.

```sh
pnpm install --frozen-lockfile
cp .env.example .env.local
pnpm dev
```

Open http://127.0.0.1:3000. The landing page and fallback pricing are available during backend outages. When a provider is configured for the active environment, choose a pass to continue through Django sign-in and checkout. See the backend README to create a development user and enable Google or wallet sandbox credentials.

For deployment, point `FLAGG_BACKEND_ORIGIN` at the HTTPS gateway. The Git-connected Vercel production build uses its assigned production domain and sends a short-lived OIDC token to the backend. The browser sees the same site origin for login, checkout and receipts.

```sh
pnpm typecheck
pnpm build
```

Set the relevant `FLAGG_*_DOWNLOAD_URL` to an HTTPS distribution link when a client is ready to release. The downloads page shows development status until its release URL is configured.

When the Flagg product contract changes, update `src/lib/product-contract.json` and the corresponding snapshot in `flagg-backend` together. Django uses its catalog to compute the price and term charged at checkout.

## Artwork

The site uses publisher artwork, resized to WebP. The homepage layers five individually cropped portraits inside the route demo. League of Legends appears in the collage only and is absent from the routing catalog.

- Riot Games. [Jett agent art](https://playvalorant.com/en-us/agents/jett/) and [Ahri champion splash](https://www.leagueoflegends.com/en-us/champions/ahri/).
- Garena. [Kelly character render and background](https://ff.garena.com/en/chars/1).
- PUBG MOBILE. [Official mobile launch key art](https://www.pubgmobile.com/en_US/).
- MOONTON Games. [Miya hero art](https://www.mobilelegends.com/hero/detail?heroid=1).
- Valve. [Counter-Strike 2 store artwork](https://store.steampowered.com/app/730/CounterStrike_2/) and [Dota 2 store artwork](https://store.steampowered.com/app/570/Dota_2/).
