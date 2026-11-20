#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: sudo tests/kernel.sh /absolute/path/to/relay-dataplane /absolute/path/to/dataplane.test" >&2
    exit 2
fi

# The names, links, routes, forwarding sysctls and ruleset live in temporary
# namespaces. Mount a private /run before ip netns creates its handles.
exec unshare --mount --net --propagation private bash -c '
    set -euo pipefail
    mount -t tmpfs tmpfs /run
    export FLAGG_KERNEL_TEST_BINARY="$1"
    exec "$2" -test.v -test.run "^(TestKernelForwarding|TestPermitAuthority|TestManagedSessionSwitch)$" -test.timeout=45s
' _ "$@"
