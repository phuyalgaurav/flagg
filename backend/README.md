# Flagg application backend

Django manages accounts, device registration, relay admission, activity reports and destination review. Use SQLite locally or PostgreSQL for concurrent workers.


Windows sign-in starts at `/platform/desktop/connect/` on a self-hosted Django origin. Older
clients enter through `/platform/oauth/google/desktop/` on the backend host.
[Caddy](../deploy/gvps/Caddyfile) strips cookies on that request. Both paths
use the [same Django validation](platform_api/desktop_sign_in.py) for the loopback
address, state and PKCE challenge before redirecting with a signed ticket.

## Run locally

Requires Python 3.13 and uv.

```sh
uv sync --locked
cp .env.example .env
uv run --locked --env-file .env python manage.py migrate
uv run --locked --env-file .env python manage.py createsuperuser
uv run --locked --env-file .env python manage.py runserver 127.0.0.1:8000
```

The local account can sign in at `/platform/sign-in/` when `FLAGG_DEMO_LOGIN=1` and `FLAGG_DEBUG=1`. For Google sign-in, configure a Google web OAuth client and set `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`. Register `<FLAGG_SITE_ORIGIN>/platform/oauth/google/login/callback/` verbatim. New accounts require a verified Google email. Returning accounts are associated through their provider subject. The development login is disabled outside debug mode. [Google provider configuration](https://docs.allauth.org/en/latest/socialaccount/providers/google.html)

- `GET /platform/healthz` is the liveness check. `GET /platform/readyz` checks database connectivity.
## Routing session broker

Configure the authority with `FLAGG_ACCOUNT_ORIGIN=http://127.0.0.1:8000`. Set a distinct random `FLAGG_ROUTING_ACCESS_TOKEN` in Django and the Go service. The authority verifies the account over loopback when starting or renewing a session.

Set the same dedicated `FLAGG_LEASE_BROKER_TOKEN` in Django and the controller. Django uses the controller's loopback listener on port 8082. After installing a device's WireGuard public key in a relay policy, run `manage.py provision_routing_device <account UUID> <peer public key> <windows|android|ios>` under the backend service environment. Deliver the returned device token through a protected channel. Running the command again rotates the token for that peer. Add `--revoke` to disable the token. Any active kernel permit expires at its existing deadline.

On a managed relay, a signed-in account can enroll a device at `/platform/sign-in/` origin. `GET /platform/api/v1/routing/devices/` lists that account's devices and returns the session's CSRF token. `POST` accepts `platform` and the device-generated WireGuard `peerKey` with the `X-CSRFToken` header and returns the device bearer credential. Reissue an existing device credential with `rotate: true`. The relay allocates an address and registers the WireGuard peer when the first session is admitted.

On the backend API host, the device sends its credential as `Authorization: Bearer <device token>`. The broker looks up the active account, device ID, platform, and peer key. It accepts these requests under `/routing/v1/sessions/`.

| Endpoint | Fields |
| --- | --- |
| `POST start` | `requestId`, `gameId`, `gameRegion`, `relayId` |
| `POST renew` | Start fields and `sessionId` |
| `POST stop` | `requestId` and `sessionId` |
| `GET <session UUID>` | Uses the account and device associated with the credential |

Retry a mutation with the same request UUID and payload. A prepared result means the controller queued the action. The status endpoint returns the relay-acknowledged forwarding deadline when the permit reaches the kernel. Device credentials can use approved public profiles. Private canary operations use the separate internal operator credential.

When the selected relay publishes WireGuard connection details, a successful start or renewal returns `tunnel.address`, `tunnel.endpoint`, `tunnel.relayPublicKey`, and `tunnel.destinations`. Route only the returned destinations through that interface. The relay also enforces the protocol and port of each destination.

## Match destination logs

The [Relay match analyzer](../routing/tools/match-destinations.py) extracts remote IPv4 addresses, exact ports, and TCP or UDP from opt-in QA matches. Compare lobby and active match traffic and keep the raw traces on the QA device. Import the analyzer's JSON into Django under the backend service environment.

```sh
python manage.py match_destinations import report.json
```

Use `import -` to read the report from stdin. Importing an equivalent report twice returns the original capture and destination IDs. Match destinations can be searched by IP or game ID in Django admin. The log also has the game-server region, platform, capture time, observed match IDs, and packet counts by direction.

Confirm the exact destination carried gameplay and that the profile's publisher network, protocol, and port bounds cover it. Use the destination IDs from the import output. Add one `--endpoint` per verified destination.

```sh
python manage.py match_destinations approve "$CAPTURE_ID" --profile "$PROFILE" \
  --endpoint "$ENDPOINT_ID" --evidence "$MATCH_VERIFICATION_REF"
```

The default review lasts 24 hours. The review expires no later than seven days after the capture. Relay can query `GET /routing/v1/destinations/<profile>/` on the backend API host with its dedicated bearer credential. Configure Django with the credential's SHA-256 hex digest in `FLAGG_DESTINATION_READ_TOKEN_SHA256`. The API returns the current reviewed destinations and their expiry. Use `match_destinations export <profile>` for an offline install. The collector checks the profile's existing signed approval and publisher scope. Established sessions retain their pinned destinations.


## Player game activity

The signed-in web dashboard links to `/platform/account/activity/` for
calendar-day trends, game totals and recent session reports. The native broker
exposes `GET /routing/v1/analytics/home` and
`GET /routing/v1/analytics/sessions/<session UUID>` to enrolled devices using
the existing bearer credential. Both support `days=7` or `days=30` and the
optional `zone` IANA time zone. It defaults to Asia/Kathmandu.

Django derives ownership from the account session or device credential and
reads the loopback Go controller. Forwarding duration comes from acknowledged
relay grant windows in the routing registry. Client route comparisons and
in-game performance measurements require their own telemetry. The endpoints
keep session admission independent of reporting outages.
