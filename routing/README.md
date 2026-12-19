# Flagg routing

Flagg earns its place in the match by checking for a better connection and carrying eligible game traffic when it finds a qualified improvement. A check can save the player’s free minutes or give them a faster path to turn on.

Go services for a regional game routing network. The control binary serves the relay directory and records authenticated heartbeats in shared PostgreSQL. The relay binary reports its node identity to its regional control process and serves a fixed HTTPS reachability probe through the host proxy.

## Run locally

Requires Go 1.27.4 or newer and PostgreSQL. For an isolated development database with Docker:

```sh
docker run --rm --name flagg-routing-postgres \
  -p 127.0.0.1:55432:5432 \
  -e POSTGRES_USER=flagg -e POSTGRES_PASSWORD=flagg-local \
  -e POSTGRES_DB=flagg_routing -d postgres:17

cp .env.example .env
```

Set `IN_01_TOKEN` in `.env` to a value generated with `openssl rand -hex 32`. Build and migrate once, then start the API.

```sh
. ./.env
mkdir -p bin
go build -o bin/route-control ./cmd/route-control
go build -o bin/relay-agent ./cmd/relay-agent
bin/route-control -migrate
bin/route-control -inventory deploy/nodes.dev.json
```

Start the relay agent in another terminal.

```sh
. ./.env
RELAY_NODE_ID=in-01 RELAY_TOKEN="$IN_01_TOKEN" \
  ROUTING_MANAGEMENT_ORIGIN=http://127.0.0.1:8082 bin/relay-agent -listen 127.0.0.1:8084
```

`curl http://127.0.0.1:8081/v1/regions` returns the configured relay. Agents report every five seconds. An agent becomes stale after 15 seconds based on the database clock. The directory marks a relay `forwardingReady` only when both its heartbeat and a forwarding report are fresh. `/healthz` checks the process and `/readyz` checks the database connection. `/v1/probe` checks HTTPS reachability. Game-server latency requires separate measurements.

## Multiple VPSs

- Add a node only after deploying and qualifying its forwarding path. Each control process uses the same inventory and connects to the same private PostgreSQL database with TLS certificate validation. The control and agent units in `deploy/systemd/` bind to loopback and run as separate unprivileged services.
- Publish the public control listener on 8081 and probe listener on 8083 through HTTPS. Keep management on 8082 local to the host or expose it only on an authenticated private HTTPS network. In production, point `ROUTING_MANAGEMENT_ORIGIN` at that private TLS endpoint. Use different tokens for each node, and store environment files with restrictive access.
- Provision the routing database independently of Django's commerce schema. Apply `route-control -migrate` once before starting replicas. Copy `deploy/nodes.example.json` to `/etc/flagg/nodes.json` and set actual probe origins. Additional nodes use new identities, unique credentials and an inventory update deployed to each control replica.

## Game routing

The Go API exposes a platform-filtered [game catalog and route planner](docs/game-routing.md). Candidate relays require a signed game profile approval, a matching policy digest and fresh end-to-end forwarding readiness. Pre-match planning compares direct and approved relay paths for the same target.

## Session authority

The [private session API](docs/session-authority.md) uses PostgreSQL for device binding, session ownership, free-time reservations and command receipts. It issues short signed WireGuard permits and revocations after the relevant game approval and readiness checks. The relay applies the command locally and acknowledges it before a session becomes ready.

## Forwarding readiness and recovery

Use a dedicated forwarding tester with an OS route or namespace that sends traffic through the candidate tunnel and to a controlled target beyond the relay. `route-probe` authenticates each UDP request and reply, including its fresh nonce. Set `FLAGG_PATH_PROBE_KEY` to the same 32-byte hexadecimal key on that tester and its controlled target. The responder accepts only authenticated requests of the expected size.

```sh
go build -o bin/route-probe ./cmd/route-probe
bin/route-probe -listen 11.28.0.10:27015 serve
bin/route-probe -source 10.77.31.2 -target 11.28.0.10:27015 -count 80 check
```

A relay starts unready and loses readiness on the first failed probe. It needs 40 consecutive successful probes at four per second, two clean windows, to return to selection. An interrupted probe schedule resets the window. The tunnel owner must restore its destination route when the OS removes it during interface recovery. Route selection should use only eligible relays and can compare their performance to direct independently. This gate qualifies the forwarding path for new selections. Existing matches retain their egress until an explicit reconnect.

For the directory, add the optional `probeTokenEnv` to the node inventory and provision its own token, distinct from the matching heartbeat credential. Set `FLAGG_PATH_REPORT_TOKEN` on one checker for the node. Run continuous `check` with `-node <id> -management <private HTTPS origin>`. Apply `route-control -migrate` before deploying the updated registry API. Reports go out on state changes and every five seconds. A lost checker ages out after ten seconds. Clients can read `forwardingReady` on `/v1/regions`.

The [isolated canary service](deploy/systemd/flagg-relay-canary.service) provides a controlled forwarding target with one provisioned peer and a dedicated WireGuard UDP port. It uses two network namespaces and has no default route out of the relay namespace. Limit inbound UDP 51820 to the test peer's public source address. The operator keeps the Ed25519 signing key off the relay and issues a short permit for each test. The deployment paths and fixed fixture addresses are in the [canary setup script](deploy/canary/flagg-relay-canary).

## Verify the packet path

`relay-dataplane` is the Linux operator command for a dedicated WireGuard interface. It configures nftables with an IPv4 allowlist of exact destinations, protocols, and ports per peer. A locally provisioned WireGuard peer needs a signed permit to forward. Kernel timeouts close forwarding in both directions, including established flows. The relay owns the source NAT mapping and blocks tunneled access to local services.

On a Linux host with kernel WireGuard and the `ip`, `wg`, and `nft` tools, run:

```sh
mkdir -p bin
go build -o bin/relay-dataplane ./cmd/relay-dataplane
go test -c -o bin/dataplane.test ./internal/dataplane
sudo tests/kernel.sh "$PWD/bin/relay-dataplane" "$PWD/bin/dataplane.test"
```

The test runs two relays in isolated network namespaces. It checks encrypted UDP and TCP to an authorized destination, NAT, rejection of unapproved destinations and relay-local services, lease expiry, revocation and replay rejection. It uses controlled echo servers. Use [the research and field test plan](docs/route-quality.md) to qualify real games and networks.

### Data-plane operation

Keep `relay-dataplane` separate from the unprivileged HTTP services. It takes a local policy file and uses a private persistent directory for permit sequences. The policy contains `node`, `wireGuardInterface`, `egressInterface`, a canonical RFC 1918 IPv4 `pool`, the `authorityKey` as standard base64 Ed25519 public key, and a `policyRevision`. The `profiles` object maps each profile ID to a list of `address`, `protocol`, and `port` objects. The `peers` array binds each WireGuard `publicKey` to a unique tunnel `address` and a `profile`. Provision each WireGuard peer with exactly one corresponding /32. Give each relay its own tunnel pool.

Keep forwarding denied at boot and initialize the policy before enabling IPv4 forwarding. The dedicated tunnel must stay out of flow offload or any separate forwarding path. Keep the local policy, WireGuard configuration and state directory under operator control. The state directory must persist across restarts. `init` replaces only the Flagg firewall table, atomically clears grants, and preserves consumed sequences.

```sh
sudo install -d -m 0700 /var/lib/flagg/relay
sudo relay-dataplane init
sudo relay-dataplane grant < signed-permit.txt
sudo relay-dataplane revoke 10.22.50.2
```

The permit envelope is unpadded base64url for the JSON payload, a period, and unpadded base64url for the Ed25519 signature over the original payload bytes. Version 1 binds the `node`, `peerKey`, `address`, `profile`, `policyRevision`, and SHA-256 of the exact policy file as `policySha256`. It also includes `version`, strictly increasing per-address `sequence`, RFC 3339 `notBefore`, and `expires`. The maximum signed interval is 60 seconds. The relay subtracts three seconds from the remaining lifetime before programming the kernel. Qualify clock synchronization and monitor uncertainty before using timed access with customers. Reserve a new sequence to retry any ambiguous installation.

This first slice uses statically provisioned test peers. Production needs authenticated device and session admission, signed permit issuance, clock health gating, authorized game profiles, native clients, and qualified regional nodes.

[WireGuard documentation](https://www.wireguard.com/quickstart/) · [nftables reference](https://netfilter.org/projects/nftables/manpage.html)


## Player activity reports

The loopback controller exposes `GET /internal/v1/analytics/home` and
`GET /internal/v1/analytics/sessions/{session}` to the authenticated Django
broker. The broker supplies the authenticated account UUID. Reports accept
seven or thirty calendar days and a time zone. Session lookups use the same
account boundary and date range as the dashboard.

Reporting reads the lease registry independently of admission. It merges
acknowledged grant windows, clips them to the firewall deadline guard and
stop time, and excludes canary, direct and unacknowledged activity. These
windows describe forwarding authorized and acknowledged by the relay. The
report contains no peer address, destination, key, or packet-level data.
