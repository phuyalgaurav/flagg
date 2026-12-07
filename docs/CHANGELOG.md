# Flagg changelog

## 7 December 2026

### Dynamic relay implementation

- Add an opt-in PostgreSQL registry for restart-free relay registration, activation, draining, quarantine, retirement and signed game approval publication. Fence admission and renewals against the current relay state.
- Serve device-authenticated game-specific relay location options. Windows can render new locations using the same client build.
- Add device-bound paired UDP comparison and decision-token admission through Go, Django, and the Windows service. The isolated fixture measures actual direct and WireGuard packets and checks replanning after a drain.
- Add a bounded second comparison round that refreshes eligibility and keeps each relay paired with the direct baseline from its round. The two-relay fixture verifies different winners under different access delays.
- Document operator migration and the isolated relay fixture in the [relay registry runbook](../routing/docs/relay-registry.md).

### Technical specifications v4.3

- Define the private Go relay registry, versioned enrollment and readiness, and independent relay deployments with graceful drain and emergency quarantine.
- Move route selection to Go. Native clients request current location options, provide authorized probe evidence, and use the backend's decision token and signed tunnel grant. A selected relay location constrains assignment separately from the game-server region.
- Define race handling, lease fencing, direct fallback, migration from the existing client and control API, and operational qualification with multiple relay instances.
- Rebuild all seven chapters, the full product specification, and the source bundle. Dynamic fleet behavior is a target for implementation and qualification.

## 29 November 2026

### Live website

The public website release is commit [5fd6aab](https://github.com/phuyalgaurav/flagg/commit/5fd6aab8caab1abc767d177798564d615bb40e48) on the production `deploy/backend` branch.

- The homepage opens with **Stay in the fight** and the first free hour. The primary action follows download availability. The game library comes before the prepaid offer, and the old simulated latency carousel has been removed.
- Game cards distinguish available routing profiles, planned support, and unavailable status. Each game page shows platform-specific app availability.
- Pricing presents the free hour ahead of the prepaid passes. The 180-day pass costs NPR 999, a rounded-down 44% saving against six 30-day passes at NPR 299 each. The site computes the saving from the current catalog.
- Checkout actions follow the payment mode, enabled wallets, and promo availability. The selected pass stays visible through sign-in. The verified-order screen links back to app downloads.
- The account site labels acknowledged forwarding duration **Time with Flagg** and identifies sessions without a saved connection check.

Production verification covered the homepage, pricing, downloads, game library, monthly-pass sign-in handoff, and platform readiness. The scoped release passed the Next.js production build, typecheck, and 48 Django tests. Live payment settlement and native game performance require their own verification.

### Technical specs and design handoff

- Rebuilt the seven v4.2 specifications, full product PDF, combined PDF, and source bundle. The website specification records the released offer, catalog handling, and checkout states. The design and analytics specifications identify where to show measured outcomes and confirmed session time.
- Updated the editable Figma importer, design preview, and Windows layer sources. The website frames show the free-hour offer and the contract-derived long-pass saving. Use the linked Figma file for the shared design and the repository importer for a reproducible editable reference.
- The Windows and mobile chapters describe the intended client experience and its release criteria. This website release contains no new native app builds.
