# Flagg website

The Flagg site sells the first match. It leads with the free hour, helps players find supported games and available apps, and offers prepaid passes when they want more time. Next.js serves the marketing, library, download, pricing, support and privacy pages. The public site forwards `/platform/` to the private Django backend for sign-in, account and wallet checkout. Pricing follows the Flagg 4.1 product catalog.

## Run locally

Start [Django](../backend/README.md) at `127.0.0.1:8000`, then run the website with Node 24 and pnpm.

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

Update [the shared product contract](../docs/product/contract.json) and run `node scripts/sync-contract.mjs` from the repository root to refresh the website and Django snapshots. Django uses its catalog to compute the price and term charged at checkout.

## Artwork

The site uses publisher artwork, resized to WebP. The homepage layers five publisher portraits, and all 26 current catalog titles have publisher artwork. The site serves locally optimized WebP derivatives and retains each source below. Game trademarks and artwork are credited to their rights holders. Confirm usage rights for each release surface before publication.

- Riot Games. [Jett agent art](https://playvalorant.com/en-us/agents/jett/) and [Ahri champion splash](https://www.leagueoflegends.com/en-us/champions/ahri/).
- Garena. [Kelly character render and background](https://ff.garena.com/en/chars/1).
- PUBG MOBILE. [Official mobile launch key art](https://www.pubgmobile.com/en_US/).
- MOONTON Games. [Miya hero art](https://www.mobilelegends.com/hero/detail?heroid=1).
- Valve. [Counter-Strike 2 store artwork](https://store.steampowered.com/app/730/CounterStrike_2/) and [Dota 2 store artwork](https://store.steampowered.com/app/570/Dota_2/).

### Additional catalog art

Publisher store images and screenshots were resized to fit the local cards. The artwork date is 20 November 2026.

- `apex-legends` · Electronic Arts · [Publisher listing](https://store.steampowered.com/app/1172470/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1172470/dc5c390e9a273a7248f75c1b2d59987f6179323c/header_alt_assets_7.jpg?t=1794958367)
- `bgmi` · KRAFTON Inc · [Publisher listing](https://apps.apple.com/in/app/battlegrounds-mobile-india/id1526436837) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource211/v4/10/8d/ee/108dee0b-dbcb-7631-362f-673f873a58d7/2.png/960x960bb.jpg)
- `brawl-stars` · Supercell · [Publisher listing](https://apps.apple.com/us/app/brawl-stars/id1229016807) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/2c/42/88/2c42883e-61d5-ac07-8707-57d96bc8476a/4c771473-7094-467a-8511-f5dc9394b22e_Fast_Paced_3v3_Battles_2732x2048_EN.png/960x960bb.jpg)
- `call-of-duty-mobile` · Activision Publishing, Inc. · [Publisher listing](https://apps.apple.com/us/app/call-of-duty-mobile/id1287282214) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/22/56/0a/22560ac7-3e43-39ea-dedc-5103e3594710/Sniper_Games_2688x1242.jpg/960x960bb.jpg)
- `call-of-duty-warzone` · Activision · [Publisher listing](https://store.steampowered.com/app/1962663/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1962663/c5be0e42beb9bc881855e5d8cbac003576c0ab4c/header.jpg?t=1794350475)
- `clash-royale` · Supercell · [Publisher listing](https://apps.apple.com/us/app/clash-royale/id1053012308) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/a5/88/3d/a5883d0f-eb3b-c8a0-3c18-76a7df7af251/CR_enUS_FullGameplay_V1_SS1_iOS_13_2048x2732.jpg/960x960bb.jpg)
- `destiny-2` · Bungie · [Publisher listing](https://store.steampowered.com/app/1085660/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1085660/0ccf0dc0a8c4ec078db7ab99ddc820b2fa884441/header.jpg?t=1781815889)
- `fortnite` · Epic Games Inc. · [Publisher listing](https://apps.apple.com/us/app/fortnite/id6483539426) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/f9/bc/1b/f9bc1b09-eb2a-a813-af12-69ba8e1dfb5b/EN_FNBR_43-00_C7S4_Shot_2_iOS_AppStore_Screenshot_iPhone_2868x1320.jpg/960x960bb.jpg)
- `free-fire-max` · GARENA INTERNATIONAL I PRIVATE LIMITED · [Publisher listing](https://apps.apple.com/us/app/free-fire-max-x-naruto/id1480516829) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource211/v4/e4/ee/7a/e4ee7a3d-3813-cc39-b0bd-f65bcb5b6fb2/2208_U00d71242.jpg/960x960bb.jpg)
- `honor-of-kings` · Level Infinite · [Publisher listing](https://apps.apple.com/us/app/honor-of-kings/id1619254071) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/33/54/e8/3354e89f-d6f9-7339-c44e-86760bc5c8b4/0.jpg/960x960bb.jpg)
- `league-of-legends` · Riot Games · [Publisher listing](https://www.leagueoflegends.com/en-us/champions/ahri/) · [Source image](https://ddragon.leagueoflegends.com/cdn/img/champion/splash/Ahri_0.jpg)
- `marvel-rivals` · NetEase Games · [Publisher listing](https://store.steampowered.com/app/2767030/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2767030/7478b178af13d5ca22214631366b08e867f7f9b0/header.jpg?t=1795078806)
- `overwatch` · Blizzard Entertainment, Inc. · [Publisher listing](https://store.steampowered.com/app/2357570/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2357570/5c208b2699cd38ed6125d039be388fa744db54a4/header_alt_assets_23.jpg?t=1793732501)
- `pubg-battlegrounds` · KRAFTON, Inc. · [Publisher listing](https://store.steampowered.com/app/578080/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/578080/841ea38bc58cabb70aef65365cf50bc2d79329d9/header.jpg?t=1792718193)
- `rainbow-six-siege` · Ubisoft · [Publisher listing](https://store.steampowered.com/app/359550/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/359550/1c7b1ea3405a69c54429e2aa3dc31f3cbbeaa456/header_alt_assets_28.jpg?t=1792001976)
- `roblox` · Roblox Corporation · [Publisher listing](https://apps.apple.com/us/app/roblox/id431946152) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/ae/ac/85/aeac850c-8b69-ccc7-e942-ccbe1401fd3e/ASO_Q1_26_Default_EEAO_2602_Apple_iPhone_SC2.jpg/960x960bb.jpg)
- `rocket-league` · Psyonix LLC · [Publisher listing](https://store.steampowered.com/app/252950/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/252950/3abd9ab079c8896a4762dbe34a853d89b7f704df/header_alt_assets_17.jpg?t=1791210513)
- `the-finals` · Embark Studios · [Publisher listing](https://store.steampowered.com/app/2073850/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2073850/4b0efa1275c8cedc030209eb174af726a5ca1776/header.jpg?t=1794480042)
- `warframe` · Digital Extremes · [Publisher listing](https://store.steampowered.com/app/230410/) · [Source image](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/230410/1a3e7c2a05ce4e5cad5ac4c7e858cf5b0934704e/header.jpg?t=1794847104)
- `wild-rift` · Riot Games · [Publisher listing](https://apps.apple.com/us/app/league-of-legends-wild-rift/id1480616990) · [Source image](https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/50/7c/37/507c3783-5e7c-6f3d-9a1f-7036047a99e6/6D_ASO_Screenshots-Hwei-2732-2048_IPAD_PRO_3GEN_129.jpg/960x960bb.jpg)
