# Specification consistency audit

This dated audit records the earlier product baseline. The [positioning guide](product/POSITIONING.md) describes the current offer and the evidence required for public performance claims.

## Engineering revision v4.3 / 7 December 2026

The [current engineering specifications](CURRENT.md) define the dynamic relay target. The private Go registry owns relay inventory and lifecycle. Go selects a path from current client measurements and the evidence available for every eligible relay. Desktop, mobile and web consume backend options and assigned session details. The prior audit below is historical.

## Engineering revision v4.2 / 20 November 2026

| Area | Reconciled specification | Evidence |
| --- | --- | --- |
| Service ownership | Django identity, commerce and reviewed endpoints. Go routing and admission. Separate PostgreSQL databases on gvps. | Platform and routing repositories and live backend release |
| Shared discoveries | One reviewed match profile serves eligible new sessions. Profile reader uses a dedicated credential. Exact scope and expiry control publication. | Django reader, Go collector, and production deployment |
| Deployment | Bengaluru is the active egress. Singapore is planned as a separate relay region and is also a possible game-server destination. | Public region directory and signed route discovery |
| Clients | Windows, Android and iOS foundations expose the directory. Native transport, consumer collection and end-to-end gameplay qualification remain release gates. | Native repository sources |
| Art and design | Approved Figma layouts and real publisher art or permitted gameplay captures required for game visuals. | Standalone Website and UI/UX specifications |
| Artifacts | Six standalone specifications, one shared master, combined PDF and reproducible source bundle. | Unified generator and compiled outputs |

## Historical v4.1 audit

Scope: current technical specifications, design source, generated UI assets, Next.js pricing/checkout presentation, sandbox ledger compatibility and downloadable packages. Historical research, immutable original SQL migrations and superseded exports are explicitly historical rather than current contracts.

| Conflict found | Correction | Verification |
|---|---|---|
| Separate master and v4 engineering architectures | main.tex now comes from the same four DOCS bodies; earlier master preserved in archive | Rebuild master and four PDFs from one generator |
| macOS/Linux and QUIC multipath/anchor chapters vs Windows/two single-hop relays | Archived older proposals; current scope is Windows, shared Android/iOS, web, Singapore and India | Shared contract plus explicit supersession in each spec |
| Redis described as queue authority in old material vs durable PostgreSQL outbox | Current backend uses PostgreSQL authority/outbox and reconstructible local Redis | Unified engineering bodies |
| Website NPR 399 vs UI 149/299/999 | Shared product JSON supplies all three website prices and days; DB validates selected product | Rendered local HTTP pages and PostgreSQL-engine fixtures |
| Six months/month calendar ambiguity | Website durations are exact 7/30/180 UTC days; native stores retain their provider-defined periods | UI copy scan, checkout fixture values, docs contract |
| Callback rendering current catalog instead of stored order | eSewa uses owned immutable order amount/duration | Source typecheck and migration fixtures |
| Historical orders risk being repriced | Prior 399/30-day orders retain amount/duration and legacy plan identity | Migration test inserts a legacy order before applying v4.1 |
| Different pass durations granted as 30 days | Sandbox ledger snapshots duration and recomputes with that duration | 217-day stacking; 180-day refund returns 37 days |
| Plan lost during login or retry | Plan-aware return path, hidden form ID and retry URL; invalid plan rejected | Typecheck/build; explicit branch inspection; no live OAuth/provider claim |
| Ready screen said Connected | Ready is measured but not connected; explicit start goes to the selected game's live session | Ready-copy and transition assertions |
| Start action disappeared during UI override | Preserved base primary action, retargeted explicitly | Start-transition regression test caught and prevents removal |
| Game lost across hub/start/details/report | Context-specific connected/recovery/report surfaces retain selected game; artwork regenerated | Every supported game checked, including hub permission destination |
| Low-balance disconnect jumped from 5 to 59 minutes | Separate low-balance paused/picker/session/direct-route states | Low-balance transition assertions |
| Direct result consumed a free minute through paused fixture | Direct return preserves the non-consuming picker/context | Context wiring and fixture inspection |
| Account-hub action covered Sign out; home actions overlapped | Removed competing duplicate actions and moved phone-home actions/footer | All clickable top-level controls scanned for conflicting intersections |
| Ice and Midnight described different preset sets | One canonical Midnight name and color; applied example returns to matching palette | Contract and theme-return assertions |
| Relay preference mislabeled as game server region | Explicit relay-preference wording; preference and actual game destination kept distinct | Design contract and selected-region state |
| Route-test review timer shorter than the specified five-second sample window | Route-comparison transitions last at least five seconds | Timing assertion on every measuring/comparison state |
| Figma organizer omitted new context groups | Include every constructed group in deterministic order | Assert every generated board belongs to an imported group |
| Obsolete SVGs/PNGs and old packages appeared current | Prune unreferenced generated SVGs; rebuild previews; archive superseded exports | Manifest and current index |
| Free scheduling tolerance could exceed reserved authority | Conservative internal deadline includes clock/enforcement guard within reservation | Same wording in backend and routing docs; actual kernel test remains a release gate |
| Database restore could reuse restored authority epochs | Require new authority generation, signer/agent reconciliation and old maximum-lease wait | Shared backend recovery contract |

## Evidence performed

- `node scripts/check-consistency.mjs` checks shared copies, stale copy, conflicting action hit areas, selected-game start/details/artwork, ready versus connected, low-balance/theme transitions and Figma organizer coverage.
- Existing design checks validate navigation targets, dimensions, free-balance examples and all three plans through both wallet design branches.
- `node web/tests/checkout-consistency.mjs` executes both SQL migrations inside PGlite's PostgreSQL engine. It validates amounts/durations, duplicates, stacking, refunds, malformed plans, conflicting idempotent requests, authenticated-role denial and legacy preservation. It does not certify cross-region concurrency or provider connectivity.
- Next.js typecheck and production build pass. Local rendered HTTP responses show 149/7, 299/30, 999/180 and correct pricing links. Google/provider integration is not configured for a live test.
- Each current specification is compiled twice. Every PDF is text-checked and rendered; detailed technical/UI pages are inspected. Current SVGs are rendered and dimension-checked.

## Remaining execution boundaries

Live Figma editing timed out on this pass. Current editable Design-import source and SVGs are shipped, but no updated native `.fig` export or cloud save is certified. No hosted Supabase migration, live payment, native build, driver signing, routing deployment, store approval or in-game latency acceptance was performed. These are implementation/release requirements, not reasons to mix old architecture or sample UI state with current verified behavior.
