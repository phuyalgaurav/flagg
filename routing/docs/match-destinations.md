# Match destinations for VALORANT and mobile games

Players pick their game and region. Flagg handles discovery behind the scenes so a reviewed match destination can benefit the next player who queues in the same region.

When a publisher supplies no match-endpoint feed, Flagg uses controlled device captures. The analyzer produces evidence for exact IPv4 address, transport and remote port. The published routing profile stays scoped to a game, platform and game-server region. Repeating the capture across matches keeps addresses that rotate between sessions visible to the reviewer.

## Collect and analyze

- **VALORANT on Windows.** Run the official client on a supported Windows test machine. Record connection audit event 5156 for the match window and retain the game executable name. The analyzer correlates each packet's local port and remote tuple with that executable. Riot publishes UDP 7000–8000 in its connection guide. Its IP assignments can change between matches. [Microsoft audit fields](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/auditing/event-5156) · [Riot connection guide](https://support.riotgames.com/en-us/valorant/support-tools/how-to-set-up-port-forwarding/) · [Riot Direct](https://technology.riotgames.com/news/leveling-networking-multi-game-future)
- **Android and iOS.** Capture on a dedicated QA device. On Android, use a QA VPN restricted to the title's package or an isolated test-device network. For iOS, use a paired Mac and Apple's USB Remote Virtual Interface. Record lobby and gameplay timing separately and repeat for each platform and region. Keep capture files on the QA machine. [Android per-app VPN](https://developer.android.com/develop/connectivity/vpn) · [Apple packet tracing](https://developer.apple.com/documentation/network/recording-a-packet-trace)

Export IPv4 connection metadata with TShark. Replace the device IPv4 value below with the address in the QA capture.

```sh
tshark -r match.pcapng -Y 'ip.addr == 10.42.0.10 && (tcp || udp)' \
  -T fields -E occurrence=f -e frame.time_relative -e ip.src -e ip.dst \
  -e udp.srcport -e udp.dstport -e tcp.srcport -e tcp.dstport > match.tsv
```

Use a JSON manifest with `gameId`, `platform`, `gameRegion` and at least two `matches`. Each match supplies distinct `id`, `deviceIp`, `capture` (the TSV's relative path), `capturedAt` (ISO 8601 with timezone), and `lobby` and `gameplay` arrays containing start and end seconds relative to the recording. For Windows, also set `windowsProcess` in the manifest and `windowsEvents` in each match. The audit XML can be exported from an authorized, time-bounded Security log query that wraps the raw `ToXml()` records in an `Events` element.

```sh
python3 tools/match-destinations.py manifest.json
python3 tools/riot-network-evidence.py valorant asia 151.106.248.1
```

The candidate list removes sustained flows present in the lobby and flags common service ports. A rotating address seen in only one match remains available for review. Include pilot evidence showing the exact tuple carried gameplay through the relay. Shared cloud ownership alone does not establish gameplay, especially for destination-scoped iOS routing. Riot's published BGP community tags provide publisher and title evidence when the same observed advertisement carries both the game and regional tags. Its Asia tag covers a broader area than Singapore. [Riot peering](https://www.riotgames.com/en/peering-information) · [RIPE RIS looking glass](https://data.stat.ripe.net/docs/data-api/api-endpoints/looking-glass)

## Publish verified results

Add the game/platform/region's signed routing approval and configure the desired profile in the controller and relay feed configuration. Its `reviewedCapture` value equals the profile ID, and the configuration supplies an independently approved IPv4 prefix, protocol and port boundary. VALORANT's published UDP client range can serve as an outer port boundary. The bot publishes the specific observed ports from the reviewed file.

Import the analyzer's JSON into the Django match destination log. After verifying exact endpoints, use Django's `match_destinations approve` command to select the endpoint IDs and record the evidence for the profile. The collector reads reviewed endpoints from `GET /routing/v1/destinations/<profile>/` on the backend hostname using its dedicated read credential.

The collector refreshes configured reviewed profiles every minute. Verified replacements feed new sessions through the existing signed publication pipeline. Active leases retain their pinned destinations. The controller uses direct fallback for new sessions when the latest valid review expires. See [collector operations](destination-feed.md).
