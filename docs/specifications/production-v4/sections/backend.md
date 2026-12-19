## Player outcome / Buy more time with confidence

A player gets a single account for free time, confirmed sessions and prepaid passes. Show the pass duration, exact price and manual renewal up front. Preserve the chosen pass across sign-in and return, grant it after provider verification, and make any pending order easy to find again. Report confirmed game activity independently of access reservations.

## B01 / Ownership and deployment

Django owns Google identity, browser sessions, account UUIDs, device enrollment, the website plan catalog, payment and promo state, pass expiry, and match destination review. Go owns the game and relay directory, path recommendations, device-bound admission, free-time reservation, forwarding leases, agent commands and receipts, and accepted destination snapshots. PostgreSQL is durable authority for both services. The production application database and routing database are distinct, with separate roles on gvps. Data flows through authenticated service interfaces.

The public Next.js site runs on Vercel. Caddy serves the Django backend and staff admin on the backend host and routes the public discovery API to Go. Django and Go control listeners run privately on gvps. Bengaluru runs the production relay, agent and destination collector. Singapore is the second intended relay region and requires its own live inventory and qualification. The desktop and mobile foundations currently display the regional directory. Native auth and traffic steering are release targets.

## B02 / Identity, devices and authorization

Django verifies Google through django-allauth and assigns the stable Flagg account UUID. The browser uses secure HttpOnly session cookies and the same-origin site proxy preserves CSRF and cookie boundaries. The proxy presents a Vercel production OIDC assertion to Django. Restrict the staff admin and native broker to the backend hostname. Keep provider and service credentials in the relevant protected runtime.

The authenticated browser enrolls a native device with its platform and device-generated WireGuard public key. The API returns a random device bearer credential and stores its SHA-256 digest. Enforce the three-device policy serially under an account lock and permit explicit credential reissue and revocation. Store native credentials in the operating system's protected credential store. Device registration and active routing are separate states. The target consumer sign-in flow uses system-browser authorization with a one-time PKCE-bound exchange. [OAuth]

The Django broker resolves account, device, platform and peer identity from the credential, and derives session authority via a separate dedicated loopback token. Go looks up active paid access through another Django loopback credential. Neither side accepts a client-supplied price, entitlement expiry, device identity for a different account, or relay policy.

Customer device removal is a release requirement. Authorize the device against the signed-in account, revoke its credential, and fence or end active forwarding permits. Release the device slot in both Django and Go. Report a slot as available after both limits reconcile and any active permit is acknowledged stopped or has expired. Keep a pending state during reconciliation.

## B03 / Website plans, promos and providers

Offer prepaid website passes at NPR 149 for 7 days, NPR 299 for 30 days, and NPR 999 for 180 days. Store amounts in integer paisa and snapshot the exact duration, currency and plan on each order. Calculate promos on the server before creating an order. Support percentage and fixed NPR discounts, time windows, eligible plans, global and per-account reservations, and full discount grants. Keep sandbox reservations and settlements separate from live access.

Django has eSewa ePay, Khalti ePayment and CellPay UPG adapters. Khalti can surface merchant-enabled banking, card and wallet methods. Fonepay QR, NEPALPAY QR and other CellPay methods are conditional on the merchant's returned capabilities. Enable each live or sandbox method only with its own correct merchant configuration. The adapter and admin screens are distinct from an end-to-end settlement result. [eSewa] [Khalti] [CellPay]

Verify payment through the provider before granting access. Compare environment, order, currency, amount, status and the unique provider transaction reference. Reserve and settle atomically and keep duplicate callbacks idempotent. A verified pass stacks from the later of settlement time and current eligible expiry. A full refund removes the affected access in the recomputation. Track outcomes and support recovery of uncertain attempts, eligible refunds and late returns. CellPay transactions without a provider reference and refund outcomes that the adapter cannot resolve go to the merchant operations workflow.

## B04 / API boundaries

- Website sessions and commerce are under /platform/. The authenticated /platform/api/v1/routing/devices/ endpoint lists or enrolls the customer's devices with the account session and CSRF protection.
- Go public discovery is /routing/v1/regions and /routing/v1/games with platform filters, game details, routes and route-plan evaluation.
- The Django device broker accepts POST /routing/v1/sessions/start, /renew and /stop, and GET /routing/v1/sessions/<session UUID>. Use the device bearer credential. Start takes requestId, gameId, gameRegion and relayId. Renew adds sessionId. Stop takes requestId and sessionId.
- Django exposes live paid expiry through GET /internal/routing/v1/access/<account UUID>/ to the loopback authority. It returns paidUntil or null.
- The native release requires a separate read-only, device-authenticated access snapshot. Return the account's paid expiry, remaining free seconds, current access reason, device/session limits and snapshot timestamp. Report unavailable or partial data explicitly. Scope session occupancy to the authenticated account and show generic conflict copy when the active device or game is unavailable. Refreshing access does not admit a session, issue a permit, or debit free time.
- The relay receives only reviewed match destinations from GET /routing/v1/destinations/<profile>/. Use the dedicated destination-reader bearer credential over HTTPS. Staff use /quadmin/ for the full match log, reviews, promotions and orders.

A request ID is unique to a mutation and device context. On a timeout, query the known session or retry the same request ID and body. A changed payload under the same ID fails. Stable typed errors drive user recovery. Redact merchant credentials, authorization headers and private keys from logs.

## B05 / Session authority and free time

One lifetime allowance of 3600 seconds is shared by the account's devices. Admission enforces one optimized session account-wide. Paid access takes precedence and preserves unused free time. Setup, path measurement, direct play and denial before permit issuance leave the free allowance intact. A free permit can reserve time before forwarding is confirmed. Show a five-minute warning and reconcile the UI to server state on foreground and renewal.

Serialize admission and free reservations in the routing database. Issued forwarding deadlines must fit the paid entitlement or already-reserved free window. The deployed authority debits free extensions conservatively at issuance, in intervals of up to 15 seconds. Releasing a stopped session slot requires acknowledgment or permit expiry. Partial free-time refunds require timing evidence and remain a future capability. Paid permits last up to 60 seconds or the earliest paid or approval expiry. A storage or control outage cannot extend the existing kernel permit. The relay and native adapter independently enforce local shutdown.

The controller tracks prepared, ready, stopping, stopped or expired sessions and persists idempotency, permit, receipt and account reservation state. The client presents Connected after relay forwarding acknowledgment and native confirmation that the approved traffic is using the path. A signed permit is authority for a specific peer, generation, deadline and destination set. Renewals retain the admitted destinations within the allowed pinned-lifetime window. [Authority]

Player Analytics is a separate read surface for confirmed session evidence and eligible route checks. The native broker authorizes each read, Go owns the report evidence and database, and the analytics endpoint may fail independently of session admission and access. The Player Analytics specification defines the proposed broker response, account isolation, retention and load acceptance.

## B06 / Match destination observations and review

Import the Relay match analyzer report through the Django management command, which accepts JSON by file or stdin. A capture stores the game ID, platform, game-server region, time and attribution. Each MatchDestination row stores an exact public IPv4 address, TCP or UDP, port, shared-service flag, match IDs and directional packet counts. PostgreSQL enforces unique tuples within a capture. Equivalent reports import idempotently, and the Django admin allows search by IP or title.

Compare lobby and gameplay in controlled matches and verify observed candidates using game attribution and actual gameplay evidence. One player can supply the captures and rotating endpoints can appear once within a report. A reviewer selects exact observed tuples within the configured publisher scope, supplies an evidence reference and sets a bounded expiry. The command defaults to 24 hours and caps eligibility at seven days after capture. Pending observations remain available in the admin log. Raw packet traces remain on the capture device. [MatchFlow]

A future client contributor flow may upload a bounded, consented metadata report using its enrolled device credential. Validate the game, platform, region, capture window and report fields at ingestion. Apply per-device rate limits and idempotency, omit the player IP and raw payload, and record provenance for reviewers. Sharing starts when the profile review is published. Capture ingestion carries no relay-writing credential.

The review belongs to the shared routing profile. Once the collector and Go controller accept it, every eligible new session on the matching game, platform and game-server region can use the destination. They need no individual capture. The profile also carries a relay ID in the signed release. Existing sessions keep their pinned destinations. A new review can follow rotating addresses, and an expired review stops authorizing new sessions through that source. [Feed]

## B07 / Django destination reader

The relay holds the dedicated reader token and Django stores only its SHA-256 digest in runtime configuration. A valid GET returns the most recent unexpired reviewed document for the profile. Respond 401 for absent or incorrect authorization and 404 when the profile has no current review. Do not cache responses at intermediaries. An older review cannot reappear after the most recent expires.

```json
{
  "profile": "valorant-in",
  "revision": "match-example",
  "capturedAt": "2026-11-20T11:00:00Z",
  "verifiedAt": "2026-11-20T12:00:00Z",
  "validUntil": "2026-11-21T12:00:00Z",
  "evidence": "operator-verification-reference",
  "targets": [{"address": "<observed IPv4>", "protocol": "udp", "port": 7400}]
}
```

The document above is illustrative. Go bounds response size, verifies the profile and timestamps, and validates IPv4 and exact port scope before publishing a signed snapshot. The controller persists accepted signed snapshots in the routing database. It authorizes each new lease from its locally accepted snapshot so forwarding does not depend on a Django lookup per packet or per player.

## B08 / Deployment, recovery and acceptance

On the application repo, CI runs Django migration and payment/session tests against PostgreSQL and builds and type-checks Next.js. CI promotes the tested revision to the backend deployment branch. The gvps service checks for releases, backs up the database before migration, applies migrations, switches the release and checks readiness. Preserve both databases with scheduled backups. A restore requires entitlement and lease reconciliation before accepting new state. Rotate any compromised credential independently.

Test duplicate settlement and callbacks, promo contention, concurrent admission, free-interval exhaustion, revocation, PostgreSQL restart, restore, credential separation and stale approvals. Exercise provider sandbox and merchant-authorized live transactions before declaring a method ready. Track authorization outcomes, reconciliation backlog, database health, accepted snapshot age and receipt lag with secret-free logs.

The PostgreSQL match log and private destination reader are deployed. At the 20 November verification the production match log was empty, and the Bengaluru collector had no match-capture profile enabled. Automated collection from consumer clients is a future integration. The website catalog reported live payment mode and an empty wallet list on 20 November. Live gameplay qualification and provider settlement require separate evidence. [PlatformRepo]
