# Flagg desktop

Get ready for your next match. The Windows app checks the game connection, presents a qualified improvement when available, and gives players a history of confirmed sessions. Display the measured gain first and keep the technical evidence in details.

A Windows-first Rust app built with `egui`, `eframe`, `wgpu`, and `AccessKit`. It runs unprivileged with a 54px Flagg header bar, adaptive left navigation rail (`Home`, `Games`, `Activity`, `Account`), 1200×800 reference / 960×680 compact responsive layouts, and full offline/design frame support (`W01`–`W09`). Preview the full Figma flow inventory in [`SCREENS.md`](../../docs/design/windows/SCREENS.md) and release checks in [`WINDOWS-RELEASE.md`](../../docs/WINDOWS-RELEASE.md).

## Environment Variables

- `FLAGG_ROUTING_ORIGIN`: Overrides the Go routing service base URL (debug defaults to `http://127.0.0.1:8081`; release defaults to `https://backend.flagg.dankey.tech/routing` and requires HTTPS).
- `FLAGG_BACKEND_ORIGIN`: Overrides the Django platform/auth/account/analytics API base URL (debug defaults to `http://127.0.0.1:8000`; release defaults to `https://backend.flagg.dankey.tech` and requires HTTPS).
- `FLAGG_WEBSITE_ORIGIN`: Debug-only override for the Flagg website and desktop sign-in broker. Release builds open `https://flagg.dankey.tech` in the system browser.
- `FLAGG_FRAME`: Optional Figma frame key from `docs/design/windows/SCREENS.md` (all 146 frames, e.g., `FLAGG_FRAME=welcome`, `FLAGG_FRAME=ready`, `FLAGG_FRAME=compactHome`) to launch the desktop shell directly into that state for UI inspection or verification.

## Verification

Install Rust `1.95.0` or newer. For Windows builds, use Visual Studio Build Tools with the Desktop development with C++ workload and Windows SDK (or cross-check via `x86_64-pc-windows-msvc`).

```sh
cargo +1.95.0 fmt --check
cargo +1.95.0 test --locked
cargo +1.95.0 clippy --locked --all-targets -- -D warnings
CARGO_TARGET_DIR=../../.cache/desktop-win-target cargo +1.95.0 check --locked --target x86_64-pc-windows-msvc --all-targets
```

Run a specific Figma screen interactively with:

```sh
FLAGG_FRAME=home cargo +1.95.0 run --locked
```


## Desktop preview releases

From a clean checkout of the current default-branch tip, with PowerShell 7,
Rust 1.95.0, and authenticated Git access:

```powershell
pwsh -NoProfile -File apps/desktop/scripts/release.ps1 -WhatIf
pwsh -NoProfile -File apps/desktop/scripts/release.ps1
```

The first command previews the annotated tag. The second pushes only
`desktop-v<version>`, using the version committed in `apps/desktop/Cargo.toml`.
For a new version, update that manifest and its matching `Cargo.lock` entry,
then land the change on the default branch first.

The [release workflow](../../.github/workflows/desktop-release.yml) builds and tests
Windows x64 when desktop changes land on `main`. A release tag reuses the
unexpired artifact for the same commit after the main build passes. If that build
is already queued or running, the tag waits up to about three and a half minutes
for it. If no tested artifact is available, the tag starts a Windows build with
the Rust cache. The workflow creates a draft for the tagged version.
On a desktop tag the [Windows qualification workflow](../../.github/workflows/windows-routing.yml)
builds the routing service and tests the driver, UDP round trip and installed
service protocol. [Package assembly](scripts/package_routing.py) checks both
artifacts against the tagged commit and their checksums. The draft contains
the same desktop executable in both downloads.

| Download | Contents | Checksum |
| --- | --- | --- |
| `flagg-desktop-windows-x64.zip` | Portable desktop client | `SHA256SUMS.txt` |
| `flagg-windows-x64-with-routing.zip` | Client, routing service, installer and setup guide | `SHA256SUMS-with-routing.txt` |

Verify the selected ZIP with `Get-FileHash -Algorithm SHA256` before extracting.
Both Flagg executables are unsigned. The [installer](../../routing/docs/windows-forwarding.md)
verifies the WinDivert driver signature and archive hash.

Keep the preview internal. Review artwork rights and complete the Windows smoke
checks in the [release handoff](../../docs/WINDOWS-RELEASE.md) before publishing.
This build is not a production routing client.

## Connect and live telemetry

**Connect** opens a session. When relay access, the Windows routing service, or
a qualified route is unavailable, **Direct session** uses the normal game
connection and preserves Flagg play time. Its response time measures the Flagg
HTTPS health endpoint. If the relay was skipped, the session explains why and
offers **Retry relay** or **Reconnect this PC** when enrollment is needed.

**Relay connected** shows the relay, selected game region, and session time.
Live telemetry shows Windows game UDP packets sent through the relay and
replies delivered to the game. The updated Windows service also reports UDP
payload totals and the age of the latest game reply. If the Windows reading
becomes unavailable, the view marks earlier counters as last known. A failed
relay authorization check displays the cause alongside any available Windows
readings. **Recheck route** refreshes Windows forwarding and relay authorization
on the current route.

A relay connection needs the Windows service, signed driver and an active
game-region approval from the backend. The UI requests paired game
route samples through the service's `measure_route` IPC command and submits
them to the route planner. Activation uses the signed lease and authorized
tunnel configuration. Both the Windows service and the relay authority must
confirm forwarding before the UI shows the relay as connected.


### Reliability telemetry

Signed-in desktop clients send connection outcomes, sampled service response
times, and paired direct and relay probe summaries when available. The outbox
queues observations during temporary upload failures and deduplicates them by
event ID. Players can turn off sharing under **Account → Support →
Diagnostics**. The client sends timing and connection metadata and leaves
game packets and destination IP addresses on the device. Live packet counts,
payload totals, and reply ages also stay on the device.

Use `python3 backend/manage.py route_telemetry --game counter-strike-2` for a
game summary or `--account <account-uuid>` for a player. Probe improvements
use the difference between measured medians on comparable paths. The service
response timing is a separate measurement. The report reads the most recent
30 days. Device uploads remove their older records, and running
`route_telemetry --prune` also removes expired records for inactive devices.
