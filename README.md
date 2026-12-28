# Flagg

I built Flagg in Nepal to find faster paths to game servers. Development has ended. The source code is available under the [MIT license](LICENSE).

A relay can help when an internet provider takes a congested route to a game server. Flagg measured the direct and relayed paths against the same target. It compared packet loss, delay and jitter before deciding whether to use a relay. An extra hop could make a good connection worse.

## Why I stopped

I was unsure how the Nepal Telecommunications Authority’s licensing rules would apply to a relay network. A relay also changes the IP address a game sees. Depending on the game, proxy use could put players at risk of account restrictions or bans. I decided against launching the service.

See [section 21 of Nepal’s Telecommunications Act](https://www.nta.gov.np/uploads/contents/Telecom%20Act%20Upto%20date%20Eng.pdf#page=6) and [Lost Ark’s account restrictions](https://help.playlostark.com/hc/en-us/articles/37754330044827-Account-Restrictions) for context.

## Explore the code

| Component | What you’ll find |
| --- | --- |
| [Windows client](apps/desktop/README.md) | Rust desktop UI, device sign-in, route selection and session management |
| [Android and iOS](apps/mobile/README.md) | React Native dashboard and native project files |
| [Django backend](backend/README.md) | Accounts, enrolled devices, routing API and analytics |
| [Go routing services](routing/README.md) | Controller, relay agents, probes, session authority and traffic forwarding |
| [Website](web/README.md) | The project archive at [flagg.dankey.tech](https://flagg.dankey.tech) |
| [Deployment](deploy/gvps/) | Original infrastructure configuration for self-hosting reference |

Start with [route selection](routing/internal/games/choice.go) and [relay readiness](routing/internal/pathprobe/probe.go). To run the Go tests locally, use Go 1.27.4 or newer and run `go test ./...` inside `routing/`. The database and kernel integration tests require additional setup.

The public website is an archive. Running the clients against your own infrastructure requires configuring your own origins, credentials, and approved targets. The mobile client shows relay availability and does not implement a native tunnel.

The MIT license covers original Flagg code. [Game artwork](apps/desktop/assets/ARTWORK.md), fonts and third-party dependencies remain subject to their own terms.
