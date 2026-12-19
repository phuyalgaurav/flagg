#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
bins=$(mktemp -d)
trap 'rm -rf "$bins"' EXIT
case "$(docker info --format '{{.Architecture}}')" in
    aarch64|arm64) arch=arm64 ;;
    x86_64|amd64) arch=amd64 ;;
    *) echo 'This fixture requires a Linux Docker engine on arm64 or amd64.' >&2; exit 1 ;;
esac
(
    cd "$root/routing"
    CGO_ENABLED=0 GOOS=linux GOARCH="$arch" go build -o "$bins/"         ./cmd/route-control ./cmd/relay-agent ./cmd/relay-dataplane ./cmd/route-probe ./cmd/relay-pilot
)
docker build -f "$root/routing/tests/relay_pipeline.Dockerfile" -t flagg-relay-pipeline-test "$root/backend"
docker run --rm --privileged --network none --tmpfs /run:exec -e FLAGG_TEST_LEGACY_RELAY_INVENTORY     -v "$root:/workspace:ro" -v "$bins:/flagg-bin:ro" flagg-relay-pipeline-test     bash -ec '
        install -d -m 2775 -o postgres -g postgres /run/postgresql
        pg_ctlcluster 16 main start
        exec /opt/backend/.venv/bin/python /workspace/routing/tests/relay_pipeline.py /workspace /flagg-bin
    '
