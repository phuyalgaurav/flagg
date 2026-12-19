# Flagg route quality and game compatibility

The commercial proof is a smoother match on the player’s own internet provider and game server. Use these tests to establish which cohorts see a real improvement and what metric the public claim can name.

Research and release criteria reviewed 20 November 2026. Test the configured relay candidates against a direct baseline. Measure routes to the same destination and preserve the player's selected game region.

## Research and implications

| Source | Finding | Flagg implication |
| --- | --- | --- |
| [Resilient Overlay Networks, SOSP 2001](https://web.mit.edu/6.033/2021/wwwdocs/papers/ron-sosp2001.pdf) | The study routed around 32 major outages in one measurement run. A single intermediate node was usually enough to improve a path where an alternative existed. | Compare direct and each single relay. Measure through the relay's real egress. |
| [Examining Lower Latency Routing with Overlay Networks, 2023 preprint](https://arxiv.org/abs/2306.15174) | RIPE Atlas measurements showed alternative paths with lower estimated RTT, while a case-study overlay estimate remained slower because one leg also detoured. | Qualify provider and peering per Nepal ISP, destination and time of day. City names alone do not predict route quality. |
| [BLADE, NSDI 2026](https://www.usenix.org/conference/nsdi26/presentation/guo-fengqian) | Wi-Fi contention produced long delivery gaps in a cloud-gaming system despite other network optimizations. The intervention changed Wi-Fi contention control. | Record access type and loaded latency. Offer Ethernet or local queue management where access is the bottleneck. CAKE can help on a gateway that controls the bottleneck. [CAKE paper](https://arxiv.org/abs/1804.07617) |
| [Tencent START LADR, NSDI 2026](https://www.usenix.org/conference/nsdi26/presentation/wang-jing) and [Judicious QoS using Cloud Overlays](https://arxiv.org/abs/1906.02562) | Controlled senders and receivers used pacing, loss detection, and selective redundancy to improve timely delivery. Residual loss remained. | First measure packet loss, burst loss, late arrivals and congestion. Any repair experiment may operate only between Flagg-controlled endpoints and should deliver a single original datagram to the game side. |

Valve's Steam Datagram Relay and Riot Direct establish useful comparisons. Valve can select a faster path through its own relay network and has documented cases where relaying can instead increase latency. Riot uses a private backbone and ISP peering to reach its games. Flagg should benchmark against each game as players already connect, including its publisher-provided network. [Steam Datagram Relay](https://partner.steamgames.com/doc/features/multiplayer/steamdatagramrelay) · [Riot Direct](https://www.riotgames.com/en/news/leveling-networking-multi-game-future)

## Transport and field tests

Use kernel WireGuard and nftables for the pilot. Build the control plane and operator tools on the current supported Go patch. Use authenticated, rate-limited sequence-numbered UDP probes with identical target, payload sizes, timeout and time window across all candidates. Follow STAMP measurement semantics. Prefer a publisher-approved same-server diagnostic, then a controlled target with comparable ingress. A comparable target produces **probe RTT**. Only an official game diagnostic or in-game telemetry supplies **in-game RTT**. [STAMP](https://datatracker.ietf.org/doc/html/rfc8762) · [Go release history](https://go.dev/doc/devel/release)

- Start the pre-match comparison with 20 probes per path over at least five seconds and at least 15 responses. Interleave candidates. Keep direct when evidence is incomplete. The v4.1 initial threshold is an improvement of at least 8 ms and 10% with no material loss regression. Qualify thresholds with repeat runs before using them in automatic selection.
- Measure median and p95 RTT, delay variation, loss with a stated packet deadline, longest loss burst, reordering and disconnects. Compare paired runs at peak hours across Nepal fiber and cellular providers. Report sample counts. Zero observed loss in a short sample gives weak evidence about the underlying loss rate.
- Before match experiments, verify outer tunnel MTU at realistic datagram sizes and run impairments in an isolated lab. Include burst and correlated loss, asymmetric delay, Wi-Fi or mobile path changes, saturated uplinks and expired leases. Keep a stable game-facing address for an active match. Changing relay egress requires a game reconnect or publisher-supported migration. [Datagram path MTU discovery](https://www.rfc-editor.org/rfc/rfc8899.html)
- Evaluate Multipath QUIC and QUIC DATAGRAM in a separate transport experiment between a Flagg client and one fixed egress. RFC 10069 gives path management and per-path loss and congestion state. Packet scheduling, duplicate suppression and shared-bottleneck fairness are application concerns. Start with Wi-Fi and cellular failover. Compare added latency, data use and CPU before testing any concurrent sending. L4S requires compatible congestion control and network support. [Multipath QUIC](https://www.rfc-editor.org/rfc/rfc10069.html) · [QUIC DATAGRAM](https://www.rfc-editor.org/rfc/rfc9221.html) · [L4S ECN](https://datatracker.ietf.org/doc/html/rfc9331)

## Game release decisions

The game profile is a product gate. Keep logins, purchases and entitlement checks direct. Forward reviewed gameplay destinations only, preserve the user's real eligibility and game region, and keep payloads intact. Record the publisher's documented position or written approval for the exact game, region, mode and routing method before enabling a public profile. Treat tournament rules separately.

| Game | Evidence and first test |
| --- | --- |
| Counter-Strike 2 and Dota 2 | Start with organizer-authorized private or community server tests and use official network telemetry where available. For official matchmaking, benchmark the existing Steam relay path and confirm third-party relay policy. Steam restricts IP proxying to disguise residence. [Steam agreement](https://store.steampowered.com/subscriber_agreement/) · [Steam Datagram Relay](https://partner.steamgames.com/doc/features/multiplayer/steamdatagramrelay) |
| VALORANT and League of Legends | Use direct diagnostics first and seek Riot guidance on external relays. Riot recommends turning off VPNs and proxies when troubleshooting. Successful login or a private match is evidence of connectivity only. [Riot connectivity guidance](https://support.riotgames.com/en-us/riot/performance/troubleshoot-pc-connection/) |
| PUBG MOBILE and Free Fire | Leave relay profiles disabled until the applicable regional terms and the actual egress behavior are confirmed. PUBG MOBILE's published EULA restricts proxying to disguise residence, and Garena restricts VPNs used to reach unavailable regional content or features. [PUBG MOBILE EULA](https://www.pubgmobile.com/terms/GBR/) · [Garena Community Standards](https://content.garena.com/legal/ugc/ugc-EN.html) |
| Mobile Legends: Bang Bang | Leave relay profiles disabled until Moonton confirms the intended regional use. Its published terms supply no affirmative authorization for Flagg. [Moonton terms](https://mlbbesports.com/legal/terms) |

Publish only measured results from the relevant ISP, game region, and test period. Use observed median, p95 and loss figures with their sample sizes.
