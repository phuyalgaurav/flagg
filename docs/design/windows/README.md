# Flagg Windows Figma handoff

Start with the player’s next match. Surface the result of the check, time with Flagg and pass access. Use the linked Figma frames for current copy and the original preview exports for layout reference.

Use the [screen index](SCREENS.md) to find the editable Figma node, preview, and layer data for each of the 146 Windows screens. It includes 25 named prototype starting points. The snapshot is dated 25 November 2026 and covers the seven sections on the [Windows Figma page](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=1-3968).

| Resource | How to use it |
| --- | --- |
| [Screen index](SCREENS.md) | Find a screen by feature or frame key. Use the editable Figma link to inspect or measure it. |
| [Manifest](manifest.json) | Match stable frame keys to exact Figma node IDs, section geometry, dimensions, entry points, palette, and website destinations. |
| [Frame definitions](frames/) | Inspect screen copy, component geometry, layer order, image placements, actions, and example timer transitions. |
| [Components](components.json) | Reuse the button and icon patterns from the source illustration. |
| [PNG previews](previews/) and [direct Figma renders](figma-renders/) | Compare the rendered UI. The previews were rebuilt from the authoring data. The nine direct renders show Figma's own typography and rasterization. |
| [Windows release handoff](../../WINDOWS-RELEASE.md) | Read the production requirements and known prototype gaps before wiring behavior. |

The saved frame inventory was checked against the final Figma placement. The offline layers come from the authoring source with the verified late edits for the Route Ready panel, Account sign-out, and Apex session links. Use the linked Figma node for exact visual inspection. The connector required reauthentication during packaging, so the repository includes the available direct renders and a reproducible approximation for the full set.

## Layout and interaction data

- Standard frames are 1200 × 800. Source positions use a 1440-unit grid multiplied by 1200/1440. The six compact frames are 960 × 680 and use their own 1:1 coordinates. Group coordinates are relative to the parent. Preserve spacing, hierarchy and responsive behavior with native layouts. Use [the readiness checks](../../WINDOWS-RELEASE.md#windows-figma-audit) for accessibility and reflow.
- Use Inter and the palette in the manifest. `nodes` are in paint order. Rectangles, text, icons, image placements, gradients and paths carry their visual properties. Image keys map to `art/<key>-<width>x<height>.jpg` using the source layer dimensions. The Flagg mark comes from the [brand kit](../../artifacts/design/Flagg-Brand-Kit/).
- A layer's `to` names either another frame or a website destination. A board's `after` and `delay` describe the prototype's timed transition in milliseconds. Production transitions depend on actual browser, service, and server results. The prototype's timers, user names, access amounts, latency and session records are fixtures.
- Preserve the selected game, game-server region, relay preference, verified account and access, session status, and saved preferences independently. Bind selection and recovery to the same context. Use **Check route** to begin a comparison, **Turn on Flagg** on a qualified result, and **Connected** after confirmed forwarding and native validation.
- Windows opens pricing, checkout and receipts in the browser. In the desktop, **Recheck access** initiates an authenticated read and **Checking access** describes that read. Preserve the previous verified access on cancellation or failure, with its timestamp and a retry where relevant.

## Engineering cross-check

| Area | Frames and implementation requirements |
| --- | --- |
| Windows navigation and state | `welcome`, `browserExisting`, `home`, `games`, `activity`, and `account` establish the shared shell. Keep returned sign-in and account state through chart changes, back and retry. [Windows W02–W04](../../specifications/production-v4/01-Windows-Frontend.tex) |
| Game catalog and session | Build from `game`, `region`, `relay`, `checking`, `ready`, `live`, `degraded`, and their recovery frames. Search all Windows titles and apply the shared flow to all routing-approved titles. The prototype has partial coverage for Dota 2, Apex Legends and Destiny 2. Keep active-route details read-only during a session. [Windows W05–W06](../../specifications/production-v4/01-Windows-Frontend.tex) |
| Browser commerce and device state | `passes`, `website`, `restore`, `accessOffline`, and `wrongAccount` show the boundary. Use fresh server entitlement, a read-only account snapshot, and reconciliation before showing a freed device slot. A free permit can reserve allowance before forwarding confirmation. [Windows W07](../../specifications/production-v4/01-Windows-Frontend.tex) · [Backend B02–B05](../../specifications/production-v4/sections/backend.md) · [Website V03–V04](../../specifications/production-v4/sections/website.md) |
| Home and Activity evidence | `home`, `home30`, `checks`, `routeReport`, and `sessionReport` establish the presentation. Complete cohort, timestamp, sample counts, missing-day gaps, accessible chart details and same-game report drilldown. Calculate median and p95 RTT, jitter and loss from the matching evidence. [Player Analytics A01–A03](../../specifications/production-v4/sections/analytics.md) |
| System and accessibility | Use `setup`, `update`, `diagnostics`, `accessibility`, and the six compact frames as visual starting points. Cover native setup, update and Save As failure outcomes. Preserve preferences and maintain the compact layout through full flows. [Windows W08–W09](../../specifications/production-v4/01-Windows-Frontend.tex) · [UI/UX U05](../../specifications/production-v4/sections/ui-ux.md) |

The engineering cross-check aligned the source specs and identified prototype details that still need production work. See the [release checklist](../../WINDOWS-RELEASE.md#remaining-release-requirements) for native identity, signed service and driver, accessibility, real measurement and forwarding qualification.

## Assets and verification

The 63 artwork crops reproduce the design placements. Their source game images are also in the [repository artwork library](../../../apps/desktop/assets/games/). Credits and source references are in the [artwork inventory](../../../apps/desktop/assets/ARTWORK.md). Check the source and usage rights before shipping each native asset.

From the repository root, run `node docs/design/windows/render.mjs --check` to validate frame keys, node IDs, action targets, timers, website destinations and crops. To regenerate self-contained SVG previews, run `node docs/design/windows/render.mjs /tmp/flagg-windows-previews`.
