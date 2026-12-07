# Flagg Windows engineering handoff

Players should reach the first connection result quickly, see a qualified gain when one is measured, and know what their free hour covered. The release gates below define the evidence behind each step.

The [Windows Figma design package](design/windows/README.md) links the 146 editable frames, previews, and implementation data. The [first-launch prototype](https://www.figma.com/proto/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=11-14743&starting-point-node-id=11%3A14743&page-id=1%3A3968) uses sample account and routing data. The [Windows spec](artifacts/pdf/production-v4/01-Windows-Frontend.pdf) defines supported Windows versions, accessibility, routing behavior and release acceptance.

## Earlier Rust availability viewer

This historical snapshot describes the desktop prototype as reviewed during the audit. The v4.3 requirements below govern new routing work. The [published desktop source](../apps/desktop/) tracks the repository baseline.

- Home shows relay heartbeat and forwarding reports from the public directory. Expired results prompt a refresh.
- Games offers search, on-device favorites, publisher art, and a bundled catalog when the public service is unavailable. Game detail keeps the game-server region separate from relay preference and requests eligible routes for the selected combination.
- Account and Activity open the website. Pass purchases, orders and receipts are handled in the browser. The desktop stores preferences and favorites locally.
- The window starts at 1200 × 800 with a 960 × 680 minimum. Controls support keyboard focus, larger interface text, and higher-contrast outlines.

## Windows Figma audit

The Windows page has seven sections and a shared components area. The audit covered the saved 146-frame design and its 25 prototype starting points. The graph contained 1,129 reactions and no broken node destinations. Seventeen frames were outside the named flows. All 15 external actions opened Flagg’s website. The hosted first-launch screen was also checked. Figma required reauthentication for a fresh connector-based check of the full file.

Use the existing Windows page and shared components as the baseline. Keep account access, selected game, game-server region, relay preference, routing status, and display preferences independent. Carry each value through back, cancel, retry, and return wherever the user is still in the same task.

| Screen or flow | Design acceptance |
| --- | --- |
| Welcome, sign-in, Home and Account | A returning user keeps their plan, last verified balance, and history after browser retry or cancellation. Selecting a chart period preserves the account. Offline Home shows when access was last confirmed and offers a retry. |
| Website handoff | Purchase and receipts open on the website. The desktop shows **Checking access** on return, then displays server-confirmed access or a recovery action. Cover pending, canceled, expired, offline, and wrong-account returns. |
| Games and route setup | Search and filters cover the 16-title Windows catalog. One setup flow handles Counter-Strike 2, Dota 2, Apex Legends, and Destiny 2. Keep game and both routing selections through checks, reports, back, and direct play. If a backend-provided relay location is unavailable, explain the result and let the player choose again. Automatic spans all eligible locations. |
| Setup, active session and recovery | Prompt for initial system setup when needed. Show distinct installation, repair, and update outcomes. Show **Connected** after the native route is confirmed. Use **Playing with Flagg** for verified forwarding. Active route details show the current session and return to it. Degraded routing prioritizes its status and recovery options. Continuing play preserves the displayed balance until it changes. |
| Home comparisons and Activity | Keep reports on the selected game. Show comparable targets, sample counts, check times, missing data, median and tail probe RTT, jitter, loss, and the rationale for the recommendation. Provide keyboard-accessible chart details and distinguish probe measurements from in-game latency. |
| Settings, accessibility and diagnostics | Show the saved theme, text size, contrast, motion, and combined startup and tray preferences. Show tray behavior while routing and give **Quit and disconnect** an explicit outcome. Diagnostics export covers the Windows save dialog, cancellation, failure, and success. |
| Window sizes and prototype coverage | Run sign-in recovery, game search and setup, route checks, session recovery, and account verification at both 1200 × 800 and 960 × 680. Use visibly focused controls, readable labels, and layouts that wrap. Add named entries for asynchronous failures and returns that cannot be reached through a normal click. |

Use the [frame index and snapshot manifest](design/windows/README.md) to record the design revision and frame IDs in implementation work. Verify artwork usage, attribution, and crop details before release. The [shared UI/UX specification](specifications/production-v4/sections/ui-ux.md) defines common navigation and route status. Android and iOS retain their platform-specific sign-in, game discovery, and eligible storefront behavior.

## Remaining release requirements

| Area | Implementation and acceptance |
| --- | --- |
| Native identity and entitlement | Complete system-browser sign-in with authorization code and PKCE, protected credential storage and device enrollment through Django. Exercise canceled sign-in, account switches, expired passes, offline verification and device limits. |
| Windows routing | Wire the unprivileged app to its Windows service and signed interception driver. The qualification build uses WinDivert. Validate game-process identity, traffic isolation, secure installation and repair, restart recovery, and disconnection. Show **Playing with Flagg** after the service validates forwarding. |
| Game discovery and measurement | Use launcher-based install discovery and backend-issued comparable-target probes. Go chooses the path from live relay and client evidence. Exercise insufficient evidence, direct wins, outages, and adding or removing a location with the same Windows build. |
| Native sessions and activity | Display authenticated access, balance, active-session health and reports. Exercise low balance and session limits, and compare report intervals to relay forwarding acknowledgments. |
| Production qualification | Verify keyboard and Narrator, 100–200% scaling, installer and update rollback, Secure Boot and Memory Integrity, game and anti-cheat compatibility, and real sessions across the intended ISP cohorts. Capture measured performance before publishing improvement claims. |

The desktop can ship internally as an availability viewer once its Windows build and keyboard checks pass. Publishing a routing-capable download requires native enrollment, driver signing and successful Windows routing qualification. Website purchases stay on the website throughout the rollout.
