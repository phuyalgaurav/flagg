# Game catalog and route planning

Help players find their game and understand where Flagg can improve the connection. Catalog visibility, qualified routes and installable apps each answer a different question in that journey.

The [embedded catalog](../internal/games/catalog.json) lists 26 titles across Windows, Android and iOS. A listed title is tracked for qualification. PUBG: BATTLEGROUNDS, PUBG MOBILE and BATTLEGROUNDS MOBILE INDIA have separate identities, as do Free Fire and Free Fire MAX and League of Legends and Wild Rift.

Windows uses verified game processes. Android uses the selected game package. iOS uses approved destinations. The native adapter owns those boundaries and the operating system's permissions. The API returns the routing scope so each client can describe it correctly.

## API

| Request | Response |
| --- | --- |
| `GET /v1/games` | Catalog revision and games with `planned` or `profile_approved` status. Pass `platform=windows`, `android` or `ios` to filter. |
| `GET /v1/games/{id}` | Game, per-platform scopes, and currently approved game-server regions. |
| `GET /v1/games/{id}/routes?platform=windows&gameRegion=sg&relayPreference=auto` | Candidate relays that have an active public approval for the game, match the configured relay policy hash, and have fresh forwarding readiness. |
| `GET /routing/v2/games/{id}/routing-options?gameRegion=sg` | Django device-authenticated location options for the enrolled platform and requested game-server region. The response includes Automatic, currently eligible locations, direct availability, a revision, and a display expiry. |
| `POST /v1/games/{id}/route-plan` | Advisory direct or relay recommendation from a paired measurement window. |

`gameRegion` identifies the game destination. `relayPreference` filters relay locations and defaults to Auto. A game server in Singapore may have a better route through an India relay. Clients keep the game's region and account eligibility intact.

The plan request includes `revision`, `platform`, `gameRegion`, optional `relayPreference`, and `measurement`. The measurement includes the candidate's `comparableTarget` ID, UTC `measuredAt`, `windowMs`, `deadlineMs`, `payloadBytes`, `direct: {"rttMs":[…]}`, and a `relays` object keyed by relay ID with the same sample shape. Use 0 for a missed reply. Collect 20–160 probes per path over a shared window of at least five seconds. The direct and candidate paths must use the same authorized target, packet size, deadline and probe count. `route-probe -count 80 -samples check` includes ordered RTTs and measurement metadata for operator-controlled targets.

The evaluator requires at least 15 replies on each compared path. It selects the eligible candidate with the lowest loss, then lowest p95 RTT, jitter, and median RTT. Exact measurement ties favor greater available relay capacity, then use a stable instance-ID order. A candidate must improve median RTT by at least 8 ms and 10% and preserve or improve p95 RTT and loss. Stale or malformed measurements return a typed error. With incomplete evidence or no eligible improvement, the result is direct. Keep the selected egress for an active match.

Only the separately authenticated session authority can issue a forwarding permit. A route plan is a pre-match recommendation. Clients must honor the relay's authorization and expiry checks even when a plan looks favorable.

## Qualifying a game profile

Use the [game onboarding workflow](game-relay-onboarding.md) to queue captures, import reviewed endpoints, and generate a canary policy draft.

1. Identify the exact title, platform, game-server region and matchmaking mode. Record the applicable publisher terms or the server owner's authorization. Obtain additional publisher permission when the documented rules require it. Keep account, purchase, region entitlement and anti-cheat flows on their normal paths.
2. Review the gameplay destination addresses, protocol and ports. Configure the narrow policy on the intended relay. Document an authorized comparable probe target and test direct versus relay with real sessions, including busy periods. Record the qualification evidence.
3. Sign the approval release with a dedicated Ed25519 key. The envelope is the unpadded base64url payload, a period, and the unpadded base64url signature over the original payload bytes. The JSON payload contains `version: 1`, a unique `revision`, and an `approvals` array.
4. Each approval specifies `gameId`, `platform`, `gameRegion`, `relayId`, `profileId`, the exact relay policy file hash as lowercase `policySha256`, a `comparableTarget` ID, operator references in `authorizationRef` and `qualificationRef`, RFC 3339 `notBefore` and `expiresAt`, and `visibility` of `canary` or `public`. The public API publishes public approvals within their validity window and keeps the operator references private.
5. Put the reviewed policy hash in the relay metadata as `gamePolicySha256`. Publish the full signed bundle through the [live relay registry](relay-registry.md) using the provisioned Ed25519 verification key. Each admission checks the current published edition. In file-inventory compatibility mode, deploy the bundle with `-game-approvals` and the key with `-game-approval-key` or their environment equivalents. Expired approvals stop qualifying immediately.

Start publisher-hosted qualification with Valve's game-specific SDR destinations. The [destination register](destination-register.md) records source evidence for the catalog. See the [route quality test plan](route-quality.md) for in-match evidence.
