# Flagg desktop

A Windows-first Rust app built with `egui`, `eframe`, `wgpu`, and `AccessKit`. It runs unprivileged with a 44px Flagg header bar, adaptive left navigation rail (`Home`, `Games`, `Activity`, `Account`), 1200×800 reference / 960×680 compact responsive layouts, and full offline/design frame support (`W01`–`W09`). Preview the full Figma flow inventory in [`SCREENS.md`](../../docs/design/windows/SCREENS.md) and release checks in [`WINDOWS-RELEASE.md`](../../docs/WINDOWS-RELEASE.md).

## Environment Variables

- `FLAGG_ROUTING_ORIGIN`: Overrides the Go routing service base URL (debug defaults to `http://127.0.0.1:8081`; release defaults to `https://backend.flagg.dankey.tech/routing` and requires HTTPS).
- `FLAGG_BACKEND_ORIGIN`: Overrides the Django platform/auth/account/analytics API base URL (debug defaults to `http://127.0.0.1:8000`; release defaults to `https://backend.flagg.dankey.tech` and requires HTTPS).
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
