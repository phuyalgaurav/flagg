# Routing session authority

The private control API accepts session commands from a trusted account and entitlement broker. Protect the management listener with a private network and authenticated TLS. The broker authenticates the account and device, verifies device ownership, and asks the authority to resolve paid access from Django. It provides a game and relay only after a valid route decision. Keep this credential server-side.

## Configuration

Enable the service by setting `FLAGG_LEASE_BROKER_TOKEN`, `FLAGG_LEASE_KEY_FILE`, and `FLAGG_RELAY_POLICY_DIR` together. The token is a dedicated 32–128 character URL-safe value. Keep the signing key file owner-restricted. It contains a standard-base64 32-byte Ed25519 seed independent of the catalog signing key. Each node policy is stored as `<relayId>.json` in the directory, with the same byte-for-byte policy on its relay. Its public authority key must match the signer. Use a dedicated authority and sequence namespace for centrally managed nodes. Install the current data-plane binary before accepting central commands.

On the authority host, set `FLAGG_COMMERCE_ORIGIN=http://127.0.0.1:8000` and a separate `FLAGG_ROUTING_ACCESS_TOKEN` in both the routing service and Django. Production start and renew resolve current entitlement over that loopback API and reject caller-supplied paid expiry. The development fixture may supply `paidUntil` when the commerce lookup is disabled.

Run `route-control -migrate` on the routing database. The PostgreSQL sequence fences commands across replicas and keeps advancing through failed or rolled-back operations. Preserve the database and relay journals when recovering a deployment.

## Private protocol

- `POST /internal/v1/leases/start` takes UUID `requestId`, `accountId`, and `deviceId`, the exact `gameId`, `platform`, `gameRegion`, `relayId`, `peerKey`, and the broker's verified route identity. The policy must already provision the WireGuard peer. One account holds at most one session while an issued interval can still forward. A peer key belongs to one registered account and at most three devices are registered per account.
- `POST /internal/v1/leases/renew` also takes `sessionId` and uses the same game, device, and policy. The broker rechecks access for each renewal. Free intervals last up to 15 seconds and only the extension is charged. Paid intervals last up to 60 seconds and stop by both paid expiry and game approval expiry.
- `POST /internal/v1/leases/stop` takes `requestId`, `accountId`, `deviceId`, and `sessionId`. It fences all earlier signed grants for the peer and holds the reservation until the old interval expires or the relay confirms the revocation.
- The relay runs `relay-dataplane pull` through [the lease delivery service](../deploy/systemd/flagg-relay-leases.service). It polls `GET /internal/v1/nodes/{id}/lease-commands` over the private management HTTPS origin using its node credential. The controller returns the latest pending command per session and prioritizes revocations. The worker checks the signature, policy, peer, expiry and sequence, then posts its `sessionId`, `sequence`, `policySha256` and `action` to the node's `lease-receipts` endpoint after kernel application.
- `GET /internal/v1/leases/{sessionId}?accountId=...&deviceId=...` reports the current prepared, ready, stopping, stopped or expired state. The ready response exposes the acknowledged forwarding deadline. The broker uses the acknowledged state for device connection and reconnection UX.

Use the same UUID and body when retrying a mutation. The transaction commits the reservation and the response together. A changed body under an existing request ID conflicts. Expired commands and grants for stopped sessions cannot be fetched through retries. Free intervals are debited conservatively at issuance. Early stop currently releases the account slot after acknowledgment. Automatic partial free-time refunds require additional timing evidence from the relay.

Trusted operators can set `canary: true` on start and renew for a signed private canary profile. Public discovery, public route planning, and ordinary lease requests consider only public profiles. The delivered grant must still match the signed canary profile and relay policy. A relay using private SSH transport can set `ROUTING_MANAGEMENT_SOCKET` to the protected local Unix socket for that tunnel instead of `ROUTING_MANAGEMENT_ORIGIN`.

The Bengaluru diagnostic uses the single-peer, single-destination WireGuard canary. On the checking VPS, the path-check service reaches the isolated challenge responder and submits authenticated forwarding reports through a protected Unix socket. The relay agent reports heartbeat separately. Production game forwarding still requires a qualified game policy and relay-side lease delivery.

Initialize the relay firewall before starting the worker and retain its private state directory across restarts. A lost acknowledgment retries without extending the kernel deadline. After a reset clears the kernel permit, an old command cannot reopen it. An ambiguous local application without a durable receipt needs a fresh signed sequence. The local grant and revoke commands remain available for operator maintenance.

Public operation requires connecting the account and device broker and the Windows, Android and iOS adapters to these session states. Profile qualification remains specific to game, platform and destination region.
