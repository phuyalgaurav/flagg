# Flagg engineering repositories

The engineering and design repositories sit beside this specification workspace. The [current index](CURRENT.md) provides the authoritative spec revision and artifact links.

| Repository | Current responsibility |
| --- | --- |
| [flagg-platform](../flagg-platform/README.md) | Next.js website, Django identity, payments and admin, device enrollment, destination observations, and deployment |
| [flagg-routing](../flagg-routing/README.md) | Go routing control and relay agents, path measurement, destination collection, WireGuard policy and forwarding |
| [flagg-desktop](../flagg-desktop/README.md) | Windows-first Rust egui/eframe client foundation, regional directory, and future native route adapter |
| [flagg-mobile](../flagg-mobile/README.md) | React Native Android and iOS foundation, regional directory, and future Kotlin and Swift tunnel adapters |

Next.js runs on Vercel. Django and Go control use separate PostgreSQL databases on gvps. Bengaluru hosts the active relay and destination collector. Singapore is the second planned egress. The earlier standalone website and backend repositories and the local website prototype are engineering reference snapshots.

Django verifies Google identities and payment results, tracks paid access, and brokers device-authenticated requests. Go enforces global session and free-time limits, distributes permits and accepts relay receipts. The relay checks peer and target policy in the actual packet path.

Django stores analyzed QA match reports and exact reviewed destinations. A review belongs to a shared game, platform and game-region profile. Relay retrieves the current review through its dedicated authenticated HTTPS endpoint. Publishing is bounded by the signed approval, publisher scope and expiry. Any eligible new session for the profile can use the reviewed destination.
