# Flagg UI

Lead screens with the value of the next action. Show what Flagg found, whether it is carrying traffic, and the player’s remaining time. The [positioning guide](../product/POSITIONING.md) defines the public offer and state copy.

The [UI/UX engineering specification](../artifacts/pdf/production-v4/06-UI-UX.pdf) requires publisher artwork or permitted real gameplay captures for all game depictions. The current product decisions and release status are in [../CURRENT.md](../CURRENT.md) and [../product/contract.json](../product/contract.json). Run `node ../../scripts/sync-contract.mjs` from this directory after changing shared product values.

For current Windows implementation, use the [Figma handoff](windows/README.md) and [146-screen index](windows/SCREENS.md).

`preview/Flagg-Design-Preview.html` and the generated artboards are editable reference layouts with the 29 November player-facing copy. The [website release changelog](../CHANGELOG.md) records the production behavior. They use sample data for sign-in, payments, and route measurements.

## Brand assets

[Download the Flagg brand kit](../artifacts/design/Flagg-Brand-Kit.zip) for vector, raster, print, browser and platform assets. The logo source is in `src/brand.js` and the design system includes a dedicated lockup and mark artboard.

## Editable Design import

Import `figma-plugin/manifest.json` through Figma Desktop > Plugins > Development > Import plugin from manifest. Run **Import product layouts** in a separate Design file to build editable reference layouts on the platform pages. The importer detects the current Windows design and stops before making changes. In generated reference files, reruns update frames by their stable names and revisions. **Replace Flagg logos only** updates the brand assets independently.

Run `pnpm build` to generate editable SVGs under `preview/artboards/`.

The 20 November logo refresh replaced 338 legacy placements in [the existing Figma file](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=33-39). The logo components and preview are on the Design system page. The expanded v4.1 product flows are available through this local importer.

## Contract and behavior

Website prices are NPR 149 / 7 days, NPR 299 / 30 days and NPR 999 / 180 days, with manual renewal. Windows opens the website for buying passes, orders and receipts. The desktop displays routing access and can refresh it after the native account connection is implemented. Mobile store terms follow the platform storefront. The five designed appearance presets are Night Shift, Midnight, Ember, Arcade and Custom.

Ready offers a qualified route. Connected requires confirmed forwarding and local validation. Preserve the game, game-server region, relay preference and verified access through route and account transitions. Follow the [Windows handoff](windows/README.md#engineering-cross-check) for prototype gaps and release behavior.

The states illustrate specific moments and approved/unavailable channel branches. Time is not simulated and successful payment/auth states are examples, not assertions that a provider has authorized a real transaction. See the backend specification for authoritative enforcement.

## Rebuild and verification

Run `pnpm install --frozen-lockfile`, `pnpm build`, and `pnpm check` from this directory. `build.mjs` emits SVGs, preview metadata, offline HTML and the native importer and removes unreferenced generated SVGs. `check-polish.mjs` verifies price/checkout and free-balance contracts. `check-expanded.mjs` verifies recovery and selected-game details. `../../scripts/check-consistency.mjs` also detects stale product copy, competing action areas, ready/connected confusion, low-balance and theme regressions, and native organizer omissions. PNG previews and the UI review are regenerated from these same boards.
