# Flagg

Flagg was a game routing project built in Nepal. Development has ended. The routing code is available under the [MIT license](LICENSE).

A relay can help when an internet provider takes a congested route to a game server. Flagg measured the direct and relayed paths against the same target. It compared packet loss, delay and jitter before deciding whether to use a relay. An extra hop could make a good connection worse.

## Why we stopped

We were unsure how the Nepal Telecommunications Authority’s licensing rules would apply to a relay network. A relay also changes the IP address a game sees. Depending on the game, proxy use could put players at risk of account restrictions or bans. We decided against launching the service.

See [section 21 of Nepal’s Telecommunications Act](https://www.nta.gov.np/uploads/contents/Telecom%20Act%20Upto%20date%20Eng.pdf#page=6) and [Lost Ark’s account restrictions](https://help.playlostark.com/hc/en-us/articles/37754330044827-Account-Restrictions) for context.

## Explore the code

[Download the standalone Go source archive](web/public/flagg-routing.zip). The archive includes tests and instructions for running them locally. Start with [route selection](routing/internal/games/choice.go) and [relay readiness](routing/internal/pathprobe/probe.go).

The [website](web/README.md) serves the project history and source archive. The original clients, services, deployment files and design documents are historical material. Third-party artwork, fonts and dependencies remain subject to their respective licenses.
