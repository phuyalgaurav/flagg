# Flagg engineering foundations

The product experience goes from finding a game to checking its connection, playing with Flagg, seeing confirmed activity and buying more time when the player needs it. Each service owns a part of that promise.

The [monorepo](../README.md) contains the application code and engineering specifications. The [current index](CURRENT.md) links the current specifications and artifacts.

| Directory | Responsibility |
| --- | --- |
| [web](../web/README.md) and [backend](../backend/README.md) | Next.js website and Django identity, payments, administration, device enrollment, destination observations, and player analytics |
| [routing](../routing/README.md) | Go routing control and relay agents, path measurement, destination collection, WireGuard policy, and forwarding |
| [desktop](../apps/desktop/README.md) | Windows-first Rust client, Windows routing service, and native traffic adapter |
| [mobile](../apps/mobile/README.md) | React Native Android and iOS foundation and planned Kotlin and Swift tunnel adapters |

Next.js runs on Vercel. Django and Go control use separate PostgreSQL databases on gvps. In the v4.3 target architecture, a private Go registry governs a fleet of independently managed WireGuard relays. Destination collection runs independently of relay lifecycle.

Django verifies Google identities and payment results, tracks paid access, and brokers device-authenticated requests. Go uses live registry state and client and relay measurements to assign a route, enforces global access limits, distributes permits and accepts relay receipts. Clients discover the current location options and hold only the grant material needed by the current attempt or session. The relay checks peer and target policy in the actual packet path.

Django stores analyzed QA match reports and exact reviewed destinations. A review belongs to a shared game, platform and game-region profile. The destination collector retrieves the current review through its dedicated authenticated HTTPS endpoint. Publishing is bounded by the signed approval, publisher scope and expiry. Any eligible new session for the profile can use the reviewed destination.
