# Flagg desktop

A Windows-first Rust app using egui and eframe 0.37 with wgpu rendering and AccessKit. The UI runs without elevation. Relay-directory requests run on a background thread with a timeout and use the platform TLS trust store.

## Run

Install Rust 1.95 or newer. For a Windows build, use Visual Studio Build Tools with the Desktop development with C++ workload and the Windows SDK.

```sh
cargo run --locked
cargo clippy --locked --all-targets -- -D warnings
```

Debug builds default to `http://127.0.0.1:8081`. Set `FLAGG_ROUTING_ORIGIN` to the Go directory origin for another environment. Release builds require an HTTPS origin.

Windows routing will use a separate privileged service and a signed WFP component with process-scoped policy. The desktop shell can refresh regional relay availability. Windows service IPC, sign-in, the driver and actual traffic steering are pending.
