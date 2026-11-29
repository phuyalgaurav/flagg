## Player outcome / Let Flagg handle the connection

A player picks a game and region. Flagg looks for a faster path and only offers one after it passes the comparison policy. If the usual connection stays in place, the product can show that it completed the check and kept the player's free balance. Backend decisions and forwarding evidence support both outcomes.

## R01 / Topology and current inventory

Use a direct candidate and at most one regional WireGuard relay per route. The Go routing authority runs on gvps with the application services isolated in their own units. Routing state is durable in its own PostgreSQL database. A regional host runs Linux kernel WireGuard, nftables, the Go data-plane and agent services, and the destination collector as required. Region IDs identify user-facing locations. Relay IDs identify actual inventory entries.

On 20 November 2026 the public directory reported Bengaluru, in-blr-01, as forwarding-ready. The live service published eight India/Singapore game-region profiles for four Windows Steam Datagram Relay titles, Counter-Strike 2, Dota 2, Apex Legends and Destiny 2. Singapore as a game-server destination is supported by some India relay profiles. A dedicated Singapore egress is a separate deployment and qualification target. The catalog lists 26 titles tracked for qualification. [Routes] [Feed]

## R02 / Singapore and India deployment

Qualify Singapore and India separately. Record provider and measured location, public addresses, interfaces, tunnel pools, independent keys, transfer limits, UDP policy, chosen kernel and data-plane revision, capacity cohort and recovery time. Test from Nepal fixed-line and cellular networks at off-peak and busy hours. Choose deployment capacity from measured packet and latency limits and contracted transfer. Do not derive path quality from the host city alone.

For India, preserve in-blr-01 and its key and route policies through collector or control updates. For Singapore, enable region discovery after health, policy and admission checks, then qualify profiles through the new egress independently. Each relay region has a single host in the current plan. A failed host removes that path. Compare another path before offering it and get reconnect confirmation if the game-facing egress changes.

## R03 / Published catalog and controlled egress

An Ed25519-signed release binds gameId, platform, gameRegion, relayId and profileId to the exact policy SHA-256, a comparable target ID, authorization and qualification evidence, visibility and a validity window. Validate the release against live inventory and forwarding health. Only publish public approvals within their validity period. Keep pilot and public visibility distinct. Protect signing credentials independently of relay and destination-reader credentials. [Routes]

Platform classification is process-scoped on Windows, package-scoped on Android and destination-scoped on consumer iOS. The relay additionally validates exact public IPv4 address, protocol and ports and enforces a narrow approved publisher network. Route gameplay only. Keep authentication, content downloads, payments, region eligibility and anti-cheat on their normal paths. Confirm the applicable publisher rules and real gameplay before making a profile public. A listed title can remain direct and display a qualification state.

## R04 / Destination sources and shared match discoveries

Use publisher data first. The Steam SDR collector fetches app configuration and validates approved points of presence, publisher prefixes and UDP bounds. The main refresh is roughly hourly and the last valid publisher observation is bounded to three hours. A stable gameplay hostname may instead supply scoped DNS A results. Respect accepted record and alias TTLs.

For dynamic match assignments without a publisher feed, import controlled observations into the shared Django log. Use Windows connection auditing to attribute the game's flows, Android isolated or package-scoped diagnostics, and a Mac-attached iOS capture during controlled QA. Compare active match traffic with the lobby, and ensure protocol and remote port are preserved. Endpoint attribution may refer to a publisher relay. Use the destination the game actually reaches. [MatchFlow] [AppleTrace]

For each configured reviewedCapture profile, query the Django HTTPS reader about once per minute or force refresh during operations. Verify response size, exact profile, timestamps, validUntil, protocol, allowed prefix and observed ports. The collector signs the reviewed snapshot with its narrowly delegated key. The controller validates scope and stores the accepted snapshot in routing PostgreSQL. That shared profile becomes usable by all eligible new sessions. Clients never need to rediscover the same destination individually. An absent or failed fetch can retain the last valid observation only within its expiry. [Feed]

## R05 / Forwarding, admission and expiry

WireGuard authenticates peers. Bind each peer public key to its assigned address and install short-lived, profile-bound permits in nftables. Validate address, port and protocol at egress. Guard against IP spoofing, unintended Internet transit, private and special network ranges, and unmanaged traffic. The forwarding rules and deadlines must stay effective when control, database, agent or management HTTPS is unavailable.

The control plane pins destinations at admission. Existing peer rules keep their approved set during normal snapshot rotation. Renew a pinned set only within its configured maximum lifetime, authorized entitlement, approval and relay health. Missing or stale observations make new sessions ineligible for that relay profile and direct remains available. A revocation operates through the lease and relay authority. Never widen address scope to preserve routing after an evidence failure. [Authority]

## R06 / Measurement and route decisions

Run paired tests against the same authorized comparable target through direct and each eligible relay. Collect 20 to 160 probes per path over at least five seconds with equal payload, deadline and counts. At least 15 responses on each compared path are required. The current route evaluator requires a median gain of at least 8 ms and 10 percent and no p95 or loss regression. Among qualifying paths it orders by loss, p95 and median. Stale or incomplete evidence keeps the session direct. Keep the player's selected game-server region distinct from the relay preference. [Routes] [Quality]

Report probe RTT, jitter, loss and sample count. Label relay reachability separately. Use official game telemetry or diagnostics for in-game figures. Benchmark the publisher's real baseline, including its relay network. Record p50/p95, burst loss, reordering, load, access network, game region and sample age. Real measurements are required for marketing performance claims.

## R07 / Capacity and failure handling

Qualify peak small-UDP packets per second, encrypted throughput, CPU and steal, kernel and NIC drops, conntrack usage, memory, time sync, tunnel MTU and transfer costs. Set per-relay admission capacity and headroom from measured results. Test outages with active traffic, including relay loss, kernel update, control loss, nftables rule failure, NAT rebinding, IPv6-only access, MTU and clock changes. Keep the game-facing egress stable during a match.

For incidents, drain the impacted relay for new admissions, inspect heartbeat, forwarding health, accepted snapshots and lease receipts, and identify whether the fault is the game, path, host or control plane. Restore a signed release and known-good policy using a tested rollback. Reconcile stale peers and route approvals before undraining. No fixed ping or packet-loss outcome can be guaranteed across access networks and game regions.

## R08 / Operational acceptance

Keep staff and management listeners behind controlled access. Public ports are limited to the approved WireGuard and public API or probe entry points. Use separate dynamic service users and protected signing and reader credentials. Retain release identity, last-good control snapshot age, agent reachability, permit counts and outstanding receipts. Notify operators of expired review, policy drift, route evidence loss and resource pressure.

Exercise the authenticated reader, stale snapshot behavior and approved-profile publication in CI and a pilot. Prove real gameplay through the pinned destination and exercise active-session stability across a snapshot change. The deployed Django reader and Bengaluru refresh configuration were verified on 20 November. Publication with a live match-derived destination remains awaiting real capture and qualification. [Feed]
