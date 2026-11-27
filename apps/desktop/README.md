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
Windows x64 when desktop changes land on `main`. Wait for that run to pass before
tagging: a tag for the same commit can reuse its unexpired artifact and skip the
Windows rebuild. If no tested artifact is available, the tag triggers a Windows
build with the Rust cache. The workflow creates a draft named **Flagg Desktop v0.1.0-preview.1 (Windows x64)** for
`desktop-v0.1.0-preview.1`. It attaches `flagg-desktop-windows-x64.zip` and
`SHA256SUMS.txt`. Use `Get-FileHash .\flagg-desktop-windows-x64.zip -Algorithm SHA256`
to verify the download against the checksum file. The executable is unsigned.

Keep the preview internal. Review artwork rights and complete the Windows smoke
checks in the [release handoff](../../docs/WINDOWS-RELEASE.md) before publishing.
This build is not a production routing client.
