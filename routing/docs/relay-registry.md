# Operate the live relay registry

Run the controller with `-relay-registry` to use PostgreSQL for relay identities, lifecycle, readiness, and signed game approvals. Each controller reads the same committed state. Existing clients still use the v1 route and session APIs. Signed-in clients can request game-specific location options through `GET /routing/v2/games/{gameId}/routing-options?gameRegion=sg`. Enable the [v2 comparison broker](route-comparisons.md) for profiles with a qualified probe target.

## Enable the registry

1. Apply `route-control -migrate` to the routing database. Set `ROUTING_DATABASE_URL` in the controller and in the authorized local operator environment. Keep the database and relay management listeners private.
2. Import the currently qualified relay with `route-control relays register -inventory /etc/flagg-routing/nodes.json`. Load the token environment variables referenced by the inventory as well as any configured broker and commerce tokens. The registry stores credential digests. Each relay and independent forwarding tester needs its own random credential.
3. Publish the current signed game approval bundle with `route-control relays publish-approvals -edition 0 -bundle /etc/flagg-routing/game-approvals.token`. Set `FLAGG_GAME_APPROVAL_KEY_FILE` to the provisioned verification key in both the operator and controller environments. Supply the actual installed bundle path. Subsequent publications use the current edition as the expected edition and replace the entire release.
4. Wait for fresh heartbeat, forwarding, and policy reports. Run `route-control relays list` to get the current revision and `route-control relays activate -id in-blr-01 -revision 1` for the imported instance. Use the ID installed on the relay. The service checks readiness again at admission.
5. Start the controller with `-relay-registry` in place of `-inventory`. Clear the controller's legacy `FLAGG_GAME_APPROVAL_BUNDLE` setting and keep the verification key configured. Verify the directory, game routes, signed-in location options, and the full start, renew, and stop flow before switching additional traffic.

Importing the same metadata and credentials is safe to retry. It preserves the current lifecycle revision. After cutover, register additional instances and publish their approvals without restarting the controllers. If an instance uses a managed tunnel, stage its exact signed policy file on the relay and the controller's policy directory before activation. Keep the original controller revision and configuration available during rollout. A rollback must honor the current database fences and signed approvals.

## Enroll a remote relay

Use `route-control relays stage -inventory FILE -until TIMESTAMP` with a bootstrap token in the inventory's `tokenEnv` variable. Choose an expiry no more than 15 minutes ahead. Provision a separate `probeTokenEnv` credential for the forwarding checker. Staging preserves the operator-approved endpoint, key, capacity, and location. It accepts no workload heartbeat until enrollment succeeds.

On the relay, pre-generate and locally retain an independent `RELAY_TOKEN` and pass the bootstrap as `RELAY_ENROLLMENT_TOKEN` for `relay-agent -enroll`. Configure `RELAY_NODE_ID` with the exact instance ID and `ROUTING_MANAGEMENT_ORIGIN` with the private TLS control origin. Allow the private management path `POST /internal/v2/relays/{id}/enroll` through the enrollment gateway. The relay submits only a digest of its workload token. The controller consumes the bootstrap in the same transaction as binding that digest. Remove the bootstrap from the deployment environment and use the workload token for the ordinary agent and dataplane processes.

If the enrollment response is lost, try a heartbeat with the existing workload token. If enrollment expired before it committed, retire the unused ID and stage a replacement generation with fresh credentials.

## Add or replace an instance

Start with the [example inventory](../deploy/nodes.example.json). Align `id` with the relay agent, probe reporter, WireGuard policy, and signed approval. `region` is the stable location ID. Set `locationLabel` to the same display label for all instances in a location. Set `label` to the name of the individual relay.

Use `stableId` to identify a relay across replacements. The first instance defaults to generation 1. Register a replacement with the same `stableId`, the next generation number, a new unique `id`, and fresh agent and probe credentials. The unique instance ID is carried by v1 commands and grants and fences traffic for older generations. A replacement can qualify before draining its predecessor. Existing sessions keep their pinned instance and destination set.

Set `failureDomain` to describe the host or provider failure domain. Set `maxSessions` after measuring capacity. Omit the cap to use the existing peer-pool limit. Controllers enforce a configured session cap in the same transaction as the lease reservation.

| Operator command | Effect |
| --- | --- |
| `relays list` | Shows private inventory, state, revision, and drain deadline. Credential digests are excluded. |
| `relays register -inventory FILE` | Writes one or more registered instances atomically. Reports can arrive before activation. |
| `relays publish-approvals -edition N -bundle FILE` | Verifies and replaces the signed release. Controllers pick up the new edition on the next request. |
| `relays activate -id ID -revision N` | Checks authenticated heartbeat, independent forwarding readiness, and the applied policy digest for managed tunnels before serving. Repair and requalify the path before activating after quarantine. |
| `relays drain -id ID -revision N -until TIMESTAMP` | Withdraws the instance from new plans and starts. Set an RFC 3339 deadline that covers existing permits. Renewals can continue on that instance up to the deadline. |
| `relays quarantine -id ID -revision N` | Closes admission and queues fenced revocations. If the relay is unreachable, signed deadlines bound how long forwarding can continue. |
| `relays retire -id ID -revision N` | Disables the instance's credentials after its reservations have released or expired. Retains the identity and lifecycle audit history. |

Refresh the revision after a conflict. Drain a reachable relay before decommissioning. For an abrupt failure, quarantine first. Wait for the existing reservations to be reconciled before retiring the instance. Keep a relay and its local policy available through drain so it can still receive stop commands and send receipts.

## Share publisher destinations

In registry mode, the feed config's `node` identifies the collector namespace. It can stay stable when a forwarding instance drains or retires. An operator-authorized approval with `sharedDestinations: true` uses the fresh signed snapshot for its exact profile ID. Configure the profile's bounded publisher scope on the collector. Use the same scope and profile ID for each relay that receives the approval. An unconfigured or expired snapshot blocks new sessions. Active sessions keep their already pinned destinations until the lease or pinning deadline.

## Verify locally

`bash tests/relay_pipeline.sh` builds an isolated Linux fixture. It stages and enrolls a relay, rejects bootstrap replay, and publishes approvals while the controller is already running. The fixture exercises authenticated location options, a signed WireGuard lease, real probe packets, renewal while draining, revocation, and rejection of the retired instance's heartbeat. Run it with `FLAGG_TEST_LEGACY_RELAY_INVENTORY=1` to exercise the file-inventory compatibility mode. Run the routing Go tests with `FLAGG_TEST_DATABASE_URL` pointing to a disposable PostgreSQL database to exercise lifecycle and lease concurrency checks.

The v2 broker supports two bounded native comparison rounds and decision-token admission. The remaining v4.3 work includes staged qualification across live hosts, Windows clients, and player networks. The Linux fixture uses a controlled probe target. Player performance claims need real match evidence.

- [Game approval format](game-routing.md)
- [Session authority](session-authority.md)
- [v4.3 routing specification](../../docs/specifications/production-v4/sections/routing.md)
