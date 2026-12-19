# Version 2 route comparisons

The version 2 broker asks Go to select a relay after an enrolled device measures both paths to an approved UDP responder. The native service uses its enrolled WireGuard key and a private userspace tunnel for comparison traffic. The operating system's ordinary connection carries the direct probes. Comparison peers receive a short permit for one UDP address and port, and the comparison uses no free time. Game admission uses a separate permit for the chosen game profile.

## Enable a qualified comparison

1. Place a controlled UDP responder in the network you intend to compare. Verify that testing this target represents the path you are qualifying and record the evidence in the signed game approval. The same exact address and port must be reached over the direct and relay paths.
2. Provision a dedicated 32-byte random hexadecimal `FLAGG_COMPARISON_PROBE_KEY` in the controller and at the responder. Keep it out of relay inventory and client settings. Run `route-probe -listen ADDRESS:PORT serve-comparison` on the responder. Update the private service configuration through the usual protected environment mechanism.
3. Record the relay's observed public source IP as `probeEgress` in its registry metadata. Each compared relay needs a distinct public egress address so the responder can identify its path. Give the relay policy a separate comparison profile containing exactly one UDP destination and port. Use the relay's current policy digest. Add `comparisonTarget` and `comparisonProfile` to the public signed game approval. The comparison and game profiles use different IDs.
4. Run the shared controller with the live registry and lease authority enabled. Publish the signed approval release through the registry. Expose the device-authenticated paths under `/routing/v2/` on the Django backend edge. The relay agent still receives commands and sends acknowledgments on its private management channel.
5. Run the current Windows service and client together. The service exposes its comparison capability through the named pipe. The client sends the resulting samples to Go and uses only the selected decision to start a v2 session. Existing clients continue using the v1 endpoints during the transition.

## Protocol

| Endpoint | Operation |
| --- | --- |
| `POST /routing/v2/route-attempts` | Accepts the request ID, game, game-server region, relay location, and native capability. Returns a direct outcome or signed authorizations for up to three relays and one direct path per round. |
| `POST /routing/v2/route-attempts/{id}/measurements` | Accepts the issued round and opaque probe IDs. A reply receipt authenticates its specific target, path, and packet. Go returns a decision, a direct outcome, or one follow-up round. |
| `POST /routing/v2/sessions/start` | Accepts the request ID and opaque decision. Its database transaction checks device identity, the approved relay generation, current readiness and capacity, and account access before consuming the decision and issuing the lease. |
| `POST /routing/v2/sessions/renew` and `/stop` | Accept the request ID and session ID. The controller loads the already assigned route for renewal. |
| `GET /routing/v2/sessions/{id}` | Returns the authenticated owner's session state. |

The responder accepts one use of each ticket, verifies the expected source address for the relay leg, and returns a reply of equal size. The selector compares loss, p95, jitter, median and headroom within the existing improvement thresholds. If it has insufficient evidence, the client can use direct play. A drain between measurement and start requires a fresh decision. Retries with the same start request ID recover the accepted result within its lease window. A different request ID cannot consume the same decision.

Each relay leg gets three separately signed warm-up packets before sampling. They give WireGuard time to establish its peer handshake and are excluded from latency and loss measurements. Keep controller, client and responder clocks synchronized. The responder accepts tickets up to 25 milliseconds before their scheduled send time.

The controller can issue two parallel rounds inside one 15-second window. It refreshes eligible candidates between rounds and gives untested relays the next measurement opportunity. A manual location can use an alternate only with player permission and when it has no qualifying result or untested comparable option at the chosen location. Every candidate is compared with the direct measurements from its own round. The Windows service checks that the direct source address stays the same across rounds. If the second round has too little time, the device can submit the previously verified result and the controller marks the evidence as incomplete.

## Verify

Run `bash tests/relay_pipeline.sh` from the routing directory. The isolated fixture injects delay on its direct leg, then uses actual UDP on both the direct and WireGuard paths. The fixture puts two distinct WireGuard relays on different access links, varies the link delay so each can win, and tests an allowed alternate in round two. It also checks receipt substitution, measurement and admission retries, refusal after draining the selected relay, replanning, start, renewal, and revocation. The alternate legacy-mode fixture checks the v1 broker and packet path. These fixtures exercise an owned target in Linux namespaces. In-game performance requires separate match evidence.

[Relay registry runbook](relay-registry.md) · [Routing acceptance criteria](../../docs/specifications/production-v4/sections/routing.md)
