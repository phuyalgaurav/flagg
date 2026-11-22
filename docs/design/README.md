# Flagg UI - contract v4.1

The [UI/UX engineering specification](../artifacts/pdf/production-v4/06-UI-UX.pdf) requires publisher artwork or permitted real gameplay captures for all game depictions. The current product decisions and release status are in [../CURRENT.md](../CURRENT.md) and [../product/contract.json](../product/contract.json). Run `node ../../scripts/sync-contract.mjs` from this directory after changing shared product values.

Open `preview/Flagg-Design-Preview.html` for the clickable design-state browser. It starts with the Windows Play hub. The navigation lists iOS, Android, Windows, website and system pages, including first launch, free-hour access, paid routing, direct results, purchase recovery and support. This is a review of designed sample states, not a live login, payment system or tunnel. Each latency value is illustrative and does not certify real-game improvement.

## Brand assets

[Download the Flagg brand kit](../artifacts/design/Flagg-Brand-Kit.zip) for vector, raster, print, browser and platform assets. The logo source is in `src/brand.js` and the design system includes a dedicated lockup and mark artboard.

## Editable Design import

Import `figma-plugin/manifest.json` through Figma Desktop > Plugins > Development > Import plugin from manifest, then run Flagg Design Kit in the existing generated file or a blank Design file. Choose **Import product layouts** to build native text, vector shapes, frames, styles and prototype links on numbered platform pages. Choose **Replace Flagg logos only** to patch legacy logos and add the brand components in an existing file. Every flow group, including game-specific contexts, is retained. Run `pnpm build` to generate individually editable SVGs under `preview/artboards/`. Re-running updates generated frames using their stable names/revisions.

The 20 November logo refresh replaced 338 legacy placements in [the existing Figma file](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=33-39). The logo components and preview are on the Design system page. The expanded v4.1 product flows are available through this local importer.

## Contract and behavior

Website prices are NPR 149 / 7 days, NPR 299 / 30 days and NPR 999 / 180 days, with manual renewal. Native checkout shows store-provided terms. The prototype shows the earlier wallet configuration. Production Fonepay QR availability depends on the active CellPay merchant. The five appearance names are Night Shift, Midnight, Ember, Arcade and Custom.

Ready means a route comparison finished; Connected means a forwarding session started. The selected game survives start, route details, disconnect and report. Relay preference is distinct from game-server region. The one lifetime free hour counts enabled optimized routing, including idle connected time; measurement, setup and direct play preserve the balance. Low-balance disconnect and device removal keep their updated states rather than returning to earlier example values. Appearance apply has an explicit return example reflecting the selected Midnight palette.

The states illustrate specific moments and approved/unavailable channel branches. Time is not simulated and successful payment/auth states are examples, not assertions that a provider has authorized a real transaction. See the backend specification for authoritative enforcement.

## Rebuild and verification

Run `pnpm install --frozen-lockfile`, `pnpm build`, and `pnpm check` from this directory. `build.mjs` emits SVGs, preview metadata, offline HTML and the native importer and removes unreferenced generated SVGs. `check-polish.mjs` verifies price/checkout and free-balance contracts. `check-expanded.mjs` verifies recovery and selected-game details. `../../scripts/check-consistency.mjs` also detects stale product copy, competing action areas, ready/connected confusion, low-balance and theme regressions, and native organizer omissions. PNG previews and the 14-page UI review are regenerated from these same boards.
