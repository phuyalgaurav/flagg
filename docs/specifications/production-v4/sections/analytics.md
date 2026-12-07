## A01 / Home and reporting surfaces

Make confirmed Time with Flagg, games played and session history easy to find. On the live web dashboard, this duration comes from acknowledged forwarding. Session detail says when a connection check is unavailable. Lead each qualified check with the observed result and its unit. If the check found no qualified gain, show the completed check and saved free time. Keep the paired path evidence, source and sample count available for players who want to inspect it.

Home opens after sign-in on Windows, Android and iOS. Use a game artwork header and show the plan, remaining time, network performance and recent sessions. Windows pairs the chart and session list with a plan and limits rail. Mobile stacks the plan and limits together beneath the header, followed by performance and sessions. Keep Home, Games, Activity and Account reachable during scrolling. Session rows open a report for that session.

[[dashboard-evidence]]

### What each surface answers
- Home shows whether the account has access, how the latest comparable route check measured, and what the player recently used. Highlight a paid pass within 72 hours of expiry. Show the exact expiry timestamp in the account time zone and switch to hours below 24 hours. Free users see the server-reported remaining allowance. After expiry, show the available free balance and the expired pass date.
- Activity shows confirmed sessions and saved comparable route checks across registered devices. Provide All activity, Sessions and Route checks views. Allow filtering by game, platform, game-server region, route status and date in the full history. Session rows show the recorded duration. Route-check rows summarize the comparison outcome and open the evidence report. Display the game-server region and relay separately. A direct play session appears when Flagg has an explicit tracked session record.
- A session report distinguishes pre-session route checks and confirmed connected time. Associate a check through its session or start attempt ID. A session can have no measured comparison. Account and billing actions remain available through their own surfaces.

## A02 / Source and metric definitions
### Paired target checks
Use the same approved target, transport, payload, deadline, probe method and bounded measurement window for direct and Flagg. Each admitted comparison uses 20 to 160 transmitted probes per path over at least five seconds and at least 15 valid replies on both paths. Read limits from the current routing policy and record its revision. Keep cancelled, stale or incomparable checks out of the comparison series. Graph both measured paths in the evidence views when the pair is valid, including when the usual connection stays in place. The reporting pipeline never changes route decisions. Go uses the current attempt and live relay observations for selection. Keep that short-lived operational data separate from optional saved history.

- Median RTT is the median of valid round-trip durations measured with a monotonic clock. Compute p95 as nearest rank at index ceil(0.95 times n), using sorted samples and one-based indexes. Show milliseconds and the valid reply count.
- Jitter is the median absolute RTT difference between adjacent probe attempts with two on-time valid replies. A gap resets adjacency. Report unavailable when no adjacent valid pair exists.
- Probe loss is 100 times the count of sent probes without an on-time unique reply divided by sent probes. Exclude unsent attempts. Count duplicates once and late replies as timeouts. Show both counts in the report. With zero sent probes, loss is unavailable.
- A paired median difference is direct median minus Flagg median for the same check. Keep its sign and show both operands. Avoid summing RTT differences across sessions or translating them into time saved.

### Source labels and accounting
The trend and dashboard RTT, jitter and loss cards use paired target probes. Mark an independent echo to the relay as Relay reachability. A future approved publisher integration may report In-game ping in a separate series with its own provenance. Keep these sources distinct in storage, API and display.

Display optimized session duration from reconciled forwarding evidence when available. Split or clip confirmed intervals at the requested reporting boundary. Exclude setup, pending leases, direct fallback and unconfirmed periods. An unresolved session can appear as provisional with duration unavailable. Access uses the entitlement and reservation authorities. Charged free seconds and evidenced forwarding duration can diverge under conservative reservation.

## A03 / Trend calculations and UI states
### Date range and grouping
Support 7 and 30 local calendar dates including today. The response includes the IANA time zone, inclusive start date, exclusive end date, generated timestamp and source revision. Store evidence timestamps in UTC and convert using the chosen zone before bucketing. Respect DST and account time zone changes. Use the latest eligible comparison cohort in the selected interval by default. Show its game and game-server region and expose its device and route in the details.

A cohort fixes the device, platform, catalog game, game-server region, assigned relay generation, coarse access type, comparable target group and measurement revision. Store the location label at session time for readable history after a relay is removed. Normalize target identifiers internally without exposing raw destinations. A material target or measurement-policy change creates a new cohort. Compare like cohorts and identify the selected cohort on both ranges. Reset the series explicitly if the last selected cohort falls outside the time range.

Each day shows the median of its eligible per-check medians for each path over the same paired check IDs. Show the pair count on inspection. Do not derive aggregate p95 by averaging per-check p95 values. The metric strip uses the complete latest eligible check for the displayed cohort and includes its timestamp. Apply rounding at presentation. Use common axes and units for both series, mark individual points, and leave a gap on days with no valid measurements.

### States and accessibility
- First sign-in shows the account's available access, an empty performance section explaining route checks, and an empty session list. With one pair, show its points and metrics. Missing data stays unavailable. A measured 0 percent probe loss remains visible with its denominator.
- Loading preserves layout. On refresh failure, keep a prior snapshot only for the signed-in account and show Last updated plus Retry. A stale snapshot never changes access or connection status. With analytics collection disabled, explain the setting and keep account and session facts available.
- Chart axes show dates and units. Use a solid line for Flagg, a dashed line for Direct, and point markers. Provide a keyboard- and screen-reader-accessible table or summary with date, path, RTT and check count. Respect larger text, reduced motion, contrast and native navigation. Short windows and narrow phones may scroll content while keeping navigation reachable.
- Use permitted real publisher key art for identifiable games in recent session rows. Use the title alone when licensed art is unavailable. Figma figures are fixture data and are excluded from product claims and live views.

## A04 / Ingestion, persistence and read contract
### Ownership and integrity
The native adapter measures approved probes. Go owns session identity, route check validation, aggregation and reconciled session evidence. Django owns account identity and commerce, and exposes the authenticated native broker. Use the Go PostgreSQL database for route checks and session history. Maintain Django and Go database boundaries. The analytics read path uses a dedicated authenticated service operation and can fail independently of routing or account access.

Accept an allowlisted typed check record through the existing device broker. Derive account and device from verified credentials. Resolve the attempt, server decision, session binding, profile, verified target group and relay generation against server data. Keep client-to-relay RTT, relay-to-target observations and actual paired path samples in separate source classes. Report an improvement only for a qualified comparable pair. Validate source, clock skew, payload and deadline bounds, finite numeric values, counts and array limits. Keep no probe payloads in persisted analytics. Treat client metrics as diagnostic input, not verification of throughput, access or optimization.

Write a unique check ID scoped to the enrolled account and device. Retry identical writes idempotently. Reject a reused ID with changed contents. Keep eligible per-check summaries for date queries, with UTC timestamp, cohort, source, counts, p50, p95, jitter and check state. Enforce session and owner integrity for associations. Index owner plus check time and owner plus session end time, and bound all reads by ownership, retention and range. Count exact paired checks over the window. Keep any derived cache rebuildable and invalidate on late evidence or deletion.

### Proposed native API
GET /routing/v1/analytics/home?days=7 accepts the existing device bearer credential. Allow days=7 or days=30. Resolve the time zone from a validated account setting and return a versioned response. Keep account access and current route status in their existing contracts so loss of the analytics read does not block the Home screen.

```json
{
  "schemaVersion": 1,
  "generatedAt": "2026-11-20T14:30:00Z",
  "window": {"days": 7, "zone": "Asia/Kathmandu",
             "startDate": "2026-11-14", "endDateExclusive": "2026-11-21"},
  "trend": {
    "source": "paired_target_probe",
    "cohort": {"gameId": "valorant", "gameRegion": "mumbai",
               "relayLocationLabel": "India", "deviceLabel": "My PC"},
    "points": [{"date": "2026-11-20", "pairs": 1,
                "directMedianMs": 76, "flaggMedianMs": 54}]
  },
  "latestCheck": {"id": "opaque-check-id", "measuredAt": "2026-11-20T13:55:00Z",
                  "flagg": {"medianMs": 54, "p95Ms": 66, "jitterMs": 3,
                           "sent": 100, "onTimeReplies": 99}},
  "recentSessions": [], "coverage": "partial"
}
```

This is an abbreviated wire example. Define both path objects symmetrically, emit a point for every date and use pairs=0 with null path values for a gap. Return typed coverage and partial errors for independent summary sections. Activity paginates by event time, event type and stable ID within the owner scope and selected filter. Session and route-check reports use their own opaque IDs, and ownership is verified at every hop. Apply an account and device rate limit and a short private in-memory cache keyed by owner, range, cohort and zone. Revalidate credential and access to cached data on each read. Never put analytics in a shared HTTP cache.

## A05 / Privacy, performance and release checks
### Data lifecycle
Collect reportable route-check history only under the analytics preference. Keep route selection and required session accounting available independently. Flush the local queue on opt-out or sign-out, and clear account-scoped caches on switch or revocation. Default to 90 days for analytics summaries and reports, subject to documented privacy approval. Keep entitlement ledgers and legally required records under their separate policy. Provide account-scoped deletion of analytics records and invalidate derived caches. Backups follow a documented expiry and replay deletion tombstones on restore.

Avoid raw IP addresses, packet payloads, SSIDs, hardware identifiers or email in analytics rows or exports. Keep the shared game destination review database separate. Limit staff access and audit any support read. Operational metrics aggregate API latency, bounded queue size, ingestion rejection, late-evidence rate and analytics availability. Keep account IDs, device IDs and game endpoints out of metric labels.

### Acceptance
- Fixture tests cover direct wins, negative paired differences, sparse dates, deactivated relays, mixed targets and sources, exact percentile and loss calculations, zero, null, duplicates, late replies and DST boundaries.
- Session tests cover teardown, reconnect, revocation, unconfirmed intervals, cross-device reports, free versus paid accounting and expired tier fallback. Auth tests prove isolation for cursor, report, shared cache and deletion paths.
- Native QA walks sign-in to Home, 7-day and 30-day trends, session drilldown and return, offline and first-run states on Windows, iOS and Android. Verify content, legibility, scaling and assistive navigation on reference devices. Compare rendered trend points and values against the same deterministic fixture.
- Target Home analytics p95 under 400 ms at 50 requests per second on the intended backend allocation, with a bounded 30-point series and two recent sessions. Measure requests, query plans, DB connections, memory, CPU and relay admission latency during simultaneous load. Fail gracefully before analytics crowds out identity, commerce or lease renewal. The latency and load numbers are proposed release criteria.

This chapter defines the implementation and release contract. Figma prototypes demonstrate the interaction and visual design. Live collection, storage, privacy workflows and device and load qualification require implementation and evidence.
