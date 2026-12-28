# Publisher destination collector

Players should be able to get on with the match even when a publisher changes its servers. The destination feed keeps eligible game locations fresh so a new session can start on reviewed evidence.

The Go collector runs beside the game relay as `flagg-destination-feed.service`. Its root-owned source configuration delegates specific public profiles, publisher network boundaries, transport, and ports to a dedicated Ed25519 key. The service runs with a dynamic user and has no relay lease or catalog signing credential.

## Sources

The India relay configuration covers eight Windows Steam SDR profiles for Counter-Strike 2, Dota 2, Destiny 2, and Apex Legends. Valve is fetched roughly hourly, once per app per refresh. The source must return every configured relay point, and results must fit the approved IPv4 and UDP bounds. A failed refresh retains the most recent valid observation for at most three hours from the successful fetch.

An operator can also configure a verified gameplay `hostname`, one `protocol`, equal `minPort` and `maxPort`, and narrow IPv4 `prefixes`. The collector uses the A records reached by the hostname's DNS chain. It refreshes before the earliest accepted alias or address TTL and rejects answers outside the configured network boundary. Production currently uses only Valve.

Titles with matchmaking-assigned endpoints can use [reviewed match destinations](match-destinations.md) as a source. The collector queries Django for each configured profile and publishes its exact IPv4 addresses and ports within the approved egress scope.

## Publication

The production collector publishes signed snapshots through a private Unix socket on the control host. A separate host can publish through a trusted HTTPS management origin. The controller verifies the dedicated signature and destination bounds, then stores the newest accepted observation in PostgreSQL. Only configured profiles with an unexpired observation can start new relayed sessions. The route API keeps direct play available if a source becomes stale. The release approval still controls which games and regions may be routed.

The controller pins exact destinations when a session starts. Renewals use those same destinations for up to eight hours from admission and still require an active account, approval, and relay health. Each packet must match the signed destinations for its peer. The outer firewall limits dynamic egress to the approved publisher prefixes and ports. Routine feed changes leave the WireGuard interface, relay process, and active peer rules in place.

## Operations

- Read collector activity with `journalctl -u flagg-destination-feed`.
- Request a fresh publisher fetch with `systemctl kill --signal=HUP --kill-who=main flagg-destination-feed`.
- Install the same read-only source configuration on the relay and controller. Large scope changes require reviewing both and updating the relay's outer firewall boundaries.
- Store the publisher seed on the relay as root-only. The controller receives the corresponding public key through `FLAGG_DESTINATION_FEED_KEY` and the configuration path through `FLAGG_DESTINATION_FEED_CONFIG`.
- On the control host, install the two `flagg-destination-control` units from `deploy/gvps`, create the `flagg_destination_feed` system group, and install `flagg-destination-feed-local.conf` as a drop-in on the base collector service. The Unix socket limits transport access to that group. The controller still verifies every snapshot signature.
- Keep the initial signed catalog release valid for the period in which a profile should be public. Source refreshes extend the lifetime of a destination observation and leave catalog approval expiry in force.

## Django review reader

In the collector's systemd drop-in, set `FLAGG_DESTINATION_REVIEW_ORIGIN` to the Django backend HTTPS origin and set `LoadCredential=review-reader:/etc/flagg-destinations/review-reader.token`. Protect the credential file with root ownership and mode 0600. Django uses the SHA-256 hex digest of the dedicated bearer token through `FLAGG_DESTINATION_READ_TOKEN_SHA256`. The reader checks the destination scope, review expiry and maximum response size. With no review origin, the collector supports a protected local JSON file for offline deployments.
