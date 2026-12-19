# Flagg current specifications v4.3

**Stay in the fight.** Flagg’s offer is a free hour of optimized play, visible results from the player’s own connection, and prepaid passes for more time. Read the [positioning and performance claim rules](product/POSITIONING.md) before publishing copy or a benchmark.

The 7 December 2026 revision defines dynamic relay enrollment, removal and backend selection. It is an implementation specification. Player positioning and copy were revised 29 November 2026. The Windows Figma handoff dates to 25 November 2026. Deployment observations keep their original dates. The [product contract](product/contract.json) supplies shared product values. The [release changelog](CHANGELOG.md) summarizes the live website update, the specification changes, and the design handoff. The [consistency audit](CONSISTENCY-AUDIT.md) records earlier product verification.

## Engineering documents

- [Full product engineering PDF](artifacts/pdf/Flagg-Full-Product-Specification.pdf) and [master LaTeX source](specifications/main.tex).
- [Combined seven-document PDF](artifacts/pdf/Flagg-Production-Technical-Specifications-v4.3.pdf) and [complete source and PDF bundle](artifacts/Flagg-Technical-Specifications-v4.3-TeX-and-PDF.zip).
- [Windows](artifacts/pdf/production-v4/01-Windows-Frontend.pdf), [React Native mobile](artifacts/pdf/production-v4/02-React-Native-Mobile.pdf), [Backend and control plane](artifacts/pdf/production-v4/03-Backend-Control-Plane.pdf), [Routing and VPS operations](artifacts/pdf/production-v4/04-Routing-VPS-Operations.pdf), [Website](artifacts/pdf/production-v4/05-Website.pdf), and [UI/UX](artifacts/pdf/production-v4/06-UI-UX.pdf).
- [Source directory and rebuild workflow](specifications/production-v4/README.md).
- [Player Analytics](artifacts/pdf/production-v4/07-Player-Analytics.pdf) defines signed-in Home, paired route metrics, session reports, API ownership, privacy and production acceptance.

## Product and deployment

Windows uses Rust. Android and iOS share React Native with platform-specific native routing planned. Next.js is deployed on Vercel. Django on gvps owns Google sign-in, account and commerce, and match observation and review. Go owns route discovery, session admission, usage and relay leases. Each service uses its own PostgreSQL database. The v4.3 target moves per-instance inventory to the private runtime registry and assigns routes from current client and relay observations. Clients request location options and receive scoped grants. Operators add or retire relays by changing registry state and operating the affected instance. The controller now has an opt-in PostgreSQL relay registry with signed approval publication and lease fencing. The [relay registry runbook](../routing/docs/relay-registry.md) covers migration, lifecycle operations and verification. The [v2 route comparison runbook](../routing/docs/route-comparisons.md) covers signed probe authorization and decision-token admission. The v1 broker remains available for existing clients. The [backend](specifications/production-v4/sections/backend.md) and [routing](specifications/production-v4/sections/routing.md) specs define the measurement, decision and cutover requirements.

A reviewed endpoint from one player's captures is shared with all eligible new sessions for the same routing profile. The destination collector queries Django for current reviewed endpoints, checks the approved network and port scope, and publishes bounded snapshots. Active sessions keep their admitted target set. The production observation log was empty when reviewed on 20 November. Native match collection and live match-derived routing remain release gates.

The 29 November website release is live at commit `5fd6aab`. Website passes are NPR 149 for 7 days, NPR 299 for 30 days and NPR 999 for 180 days, with manual renewal. Pricing shows a 44% saving against six monthly passes at those catalog prices. One lifetime allowance of 3600 seconds is shared across three registered devices with one optimized session at a time. Setup, measurement and direct play preserve the balance. Provider availability follows the active merchant configuration, including Fonepay QR through CellPay when enabled.

## Design references

The [UI/UX specification](artifacts/pdf/production-v4/06-UI-UX.pdf) requires real publisher artwork or permitted screenshots for game depictions. It specifies the five-character homepage hero, provenance and rights, Figma delivery, responsive crops and acceptance. [Flagg Product Design](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=33-39) is the design reference.

Start Windows implementation with the [Figma design package](design/windows/README.md) and [146-screen index](design/windows/SCREENS.md). The [Windows engineering handoff](WINDOWS-RELEASE.md) tracks release requirements and gaps in the prototype.

The signed-in Home designs use fixture data for route trends, plan balance and recent sessions. See [Android](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=53-365), [iOS](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=53-1315), and [Windows](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=53-2400).

The [brand kit](artifacts/design/Flagg-Brand-Kit.zip) supplies shared assets. The [design-state preview](design/preview/Flagg-Design-Preview.html), [visual review](artifacts/pdf/Flagg-Expanded-UI-Review.pdf), and [earlier editable product UI bundle](artifacts/design/Flagg-Expanded-Product-UI.zip) include earlier Windows layouts. The [v4.1 design and engineering bundle](archive/previous-exports/Flagg-Current-v4.1.zip) and the [v3.1 master](archive/specification-v3.1/main.tex) are historical snapshots. Older market and financial studies are dated research.

## Rebuild

```sh
python3 docs/specifications/production-v4/build_specs.py
node scripts/check-consistency.mjs
node docs/design/windows/render.mjs --check
```

Use Python 3, pdfLaTeX and Poppler. The design prototype has a separate [build workflow](design/README.md).
