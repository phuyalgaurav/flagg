# Flagg routing

Go services for a regional game routing network. The control binary serves the relay directory and records authenticated heartbeats in shared PostgreSQL. The relay binary reports its node identity to its regional control process and serves a fixed HTTPS reachability probe through the host proxy.

## Run locally

Requires Go 1.25.6 or newer and PostgreSQL. For an isolated development database with Docker:

```sh
docker run --rm --name flagg-routing-postgres \
  -p 127.0.0.1:55432:5432 \
  -e POSTGRES_USER=flagg -e POSTGRES_PASSWORD=flagg-local \
  -e POSTGRES_DB=flagg_routing -d postgres:17

cp .env.example .env
```

Set both tokens in `.env` to independently generated values from `openssl rand -hex 32`. Build and migrate once, then start the API.

```sh
. ./.env
mkdir -p bin
go build -o bin/route-control ./cmd/route-control
go build -o bin/relay-agent ./cmd/relay-agent
bin/route-control -migrate
bin/route-control -inventory deploy/nodes.dev.json
```

Start the agents in two other terminals, sourcing `.env` in each.

```sh
. ./.env
RELAY_NODE_ID=sg-01 RELAY_TOKEN="$SG_01_TOKEN" \
  ROUTING_MANAGEMENT_ORIGIN=http://127.0.0.1:8082 bin/relay-agent
```

```sh
. ./.env
RELAY_NODE_ID=in-01 RELAY_TOKEN="$IN_01_TOKEN" \
  ROUTING_MANAGEMENT_ORIGIN=http://127.0.0.1:8082 bin/relay-agent -listen 127.0.0.1:8084
```

`curl http://127.0.0.1:8081/v1/regions` returns both nodes. Agents report every five seconds. An agent becomes stale after 15 seconds based on the database clock. `/healthz` checks the process and `/readyz` checks the database connection. `/v1/probe` checks HTTPS reachability. Game-server latency requires separate measurements.

## Multiple VPSs

- Start with `sg-01` in Singapore and `in-01` in India. Run one control process and one relay agent on each host. Each control uses the same inventory and connects to the same private PostgreSQL database with TLS certificate validation. The units in `deploy/systemd/` bind to loopback and run as separate unprivileged services.
- Publish the public control listener on 8081 and probe listener on 8083 through HTTPS. Keep management on 8082 local to the host or expose it only on an authenticated private HTTPS network. In production, point `ROUTING_MANAGEMENT_ORIGIN` at that private TLS endpoint. Use different tokens for each node, and store environment files with restrictive access.
- Provision the routing database independently of Django's commerce schema. Apply `route-control -migrate` once before starting replicas. Copy `deploy/nodes.example.json` to `/etc/flagg/nodes.json` and set actual probe origins. Additional nodes use new identities, unique credentials and an inventory update deployed to each control replica.

## Next routing layers

The current relay agent reports presence. The planned data plane uses Linux kernel WireGuard for encrypted traffic and nftables to enforce game destination ranges, protocols and ports. It installs per-session peer permissions with short expiries. Each relay owns a non-overlapping tunnel address pool and must expire permissions during control-plane outages.

The next Go coordinator will resolve game and destination-region profiles, compare direct and relayed measurements to the same target, and retain direct networking when measurement or authorization fails. Durable PostgreSQL admission records will enforce one active optimization per account across regions and fence stale renewals. Django will supply identity and paid access through a private service interface. Session admission, free-time accounting, peer installation and traffic forwarding are pending.

[WireGuard documentation](https://www.wireguard.com/quickstart/)
