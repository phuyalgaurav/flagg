# Game destination register

A player looking up their game needs an accurate answer about where Flagg can help. The register records the evidence behind each game and region claim.

The register tracks evidence for the 26 game entries. An exact address, protocol and port can move into a public policy after a real game session verifies that it carries gameplay and keeps the player's selected region intact.

| Game | Destination evidence and coverage |
| --- | --- |
| Counter-Strike 2 and Dota 2 | Public Windows Steam Datagram Relay routes use Valve's per-app IPv4 addresses and UDP port ranges for Mumbai, Chennai, and Singapore. Custom servers have separate destinations. [Valve SDR](https://partner.steamgames.com/doc/features/multiplayer/steamdatagramrelay) |
| VALORANT | Riot publishes peering communities for VALORANT and regional troubleshooting endpoints. Confirm the observed gameplay tuple for Mumbai and Singapore in an actual session. [Riot peering](https://www.riotgames.com/en/peering-information) |
| League of Legends | Riot publishes League-specific peering communities and confirms a unified Singapore-based Southeast Asia server. Confirm the actual match flows for each supported server region. [Riot network support](https://support-leagueoflegends.riotgames.com/hc/en-us/sections/115002164588-Network-logs-peering-partners-other-tech) |
| Wild Rift | Riot publishes a connection test and a Wild Rift peering community. Capture actual match flows on both mobile platforms before releasing a destination policy. [Wild Rift support](https://support-wildrift.riotgames.com/hc/en-us/sections/360010846313-Technical-Information) |
| Fortnite | Epic publishes regional latency hosts and explains that actual server placement varies by experience. Use those hosts for diagnostics and obtain exact gameplay addresses by platform and experience. [Epic latency guide](https://www.epicgames.com/help/c-34254770/c-38015632/a22355516) |
| Apex Legends | The public Windows route covers the Steam Datagram Relay destinations in Valve's Apex-specific feed. That feed also describes cloud data centers with no Valve UDP entry points. EA documents in-game data-center selection and measurement. [Valve Apex feed](https://api.steampowered.com/ISteamApps/GetSDRConfig/v1?appid=1172470) · [EA support](https://help.ea.com/en/articles/apex-legends/troubleshoot-ping-packet-loss-lag/) |
| PUBG MOBILE | Official troubleshooting confirms network and app requirements. Exact gameplay hosts and ports still need match verification on Android and iOS. [PUBG MOBILE support](https://pubgmobile.helpshift.com/hc/en/3-pubg-mobile/) |
| BATTLEGROUNDS MOBILE INDIA | Use a BGMI session and retain the game's own regional constraints. Verify separately on Android and iOS. [BGMI support](https://bgmi.helpshift.com/hc/en/6-bgmi/) |
| PUBG: BATTLEGROUNDS | Verify PC match flows separately from PUBG MOBILE and BGMI. |
| Free Fire and Free Fire MAX | Verify match flows for each package and regional server. The base and MAX entries remain distinct. [Garena support](https://ffsupport.garena.com/) |
| Mobile Legends: Bang Bang | Use the in-game network diagnostic for baseline and verify actual match traffic by mobile platform. |
| Call of Duty: Mobile and Warzone | Use the game-specific publisher ports as a troubleshooting reference. Capture exact gameplay hosts for the mobile and PC editions separately. [Activision support](https://support.activision.com/articles/ports-used-for-call-of-duty-games) |
| Overwatch | Capture match traffic and identify gameplay destinations separately from Battle.net and content distribution. |
| Marvel Rivals | Capture the match flow for the selected region. Match host evidence is still pending. |
| Rainbow Six Siege | Verify the assigned gameplay hosts for the selected Ubisoft data center. |
| Rocket League | Verify the assigned match host separately from Epic login and content services. |
| THE FINALS | Verify the region, gameplay transport and actual match destinations. |
| Destiny 2 | The public Windows route covers the exact Steam Datagram Relay destinations in Valve's Destiny-specific feed. Direct connections remain outside the profile. [Valve Destiny feed](https://api.steampowered.com/ISteamApps/GetSDRConfig/v1?appid=1085660) |
| Warframe | Validate dedicated gameplay destinations for each supported platform. Player-hosted sessions require separate handling. |
| Roblox | Verify the gameplay host assigned to a specific experience. A broad client UDP port range does not identify the destination addresses. [Roblox connection support](https://en.help.roblox.com/hc/en-us/articles/203312880-General-Connection-Problems) |
| Honor of Kings | Verify official regional matchmaking on both mobile platforms. Keep tournament and ordinary matchmaking policies distinct. |
| Brawl Stars and Clash Royale | Verify gameplay destinations per title on Android and iOS. |

Refresh the Valve evidence with `python3 tools/steam-relay-candidates.py`. A returned POP identifies the entry point into Valve's network. The match server's game region remains an independent field in the Flagg approval.

The deployed Bengaluru relay enforces each signed profile in the WireGuard namespace and again at host egress. The India profile includes Mumbai and Chennai, and the Singapore profile includes Singapore ingress. Tests send bounded UDP datagrams to actual publisher endpoints and observe relay egress. In-game latency, loss, and match compatibility need native tests.
