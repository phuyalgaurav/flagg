# Flagg engineering foundations

The product experience goes from finding a game to checking its connection, playing with Flagg, seeing confirmed activity and buying more time when the player needs it. Each service owns a part of that promise.

The [monorepo](../README.md) contains the application code and engineering specifications. The [current index](CURRENT.md) links the current specifications and artifacts.

| Directory | Responsibility |
| --- | --- |
| [web](../web/README.md) and [backend](../backend/README.md) | Next.js website and Django identity, payments, administration, device enrollment, destination observations, and player analytics |
| [routing](../routing/README.md) | Go routing control and relay agents, path measurement, destination collection, WireGuard policy, and forwarding |
| [desktop](../apps/desktop/README.md) | Windows-first Rust egui/eframe client foundation, regional directory, and future native route adapter |
| [mobile](../apps/mobile/README.md) | React Native Android and iOS foundation, regional directory, and future Kotlin and Swift tunnel adapters |

Next.js runs on Vercel. Django and Go control use separate PostgreSQL databases on gvps. Bengaluru hosts the active relay and destination collector. Singapore is the second planned egress.

Django verifies Google identities and payment results, tracks paid access, and brokers device-authenticated requests. Go enforces global session and free-time limits, distributes permits and accepts relay receipts. The relay checks peer and target policy in the actual packet path.

Django stores analyzed QA match reports and exact reviewed destinations. A review belongs to a shared game, platform and game-region profile. Relay retrieves the current review through its dedicated authenticated HTTPS endpoint. Publishing is bounded by the signed approval, publisher scope and expiry. Any eligible new session for the profile can use the reviewed destination.
