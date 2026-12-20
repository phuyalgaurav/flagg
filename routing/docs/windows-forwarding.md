# Windows game forwarding qualification

The Windows x64 routing service uses the upstream signed WinDivert 2.2.2 driver and a private WireGuard network stack. It captures IPv4 UDP for the configured game executable, validates the owning Windows account and the destinations in each signed grant, and returns relay traffic to the game's original socket. Windows keeps its existing system routes. Stop or lease expiry closes the capture handle and the tunnel.

The first qualification scope is Counter-Strike 2, Dota 2, Apex Legends and Destiny 2, with an approved Steam Datagram Relay profile for the selected game and region. Game executable names, relay profiles and the Windows 11 in-match experience each require live qualification.

## Install an operator qualification build

For a desktop preview, verify `flagg-windows-x64-with-routing.zip` against `SHA256SUMS-with-routing.txt` before extracting. The extracted `Flagg` folder includes `SHA256SUMS.txt` for its contents. The Windows qualification workflow also provides the `flagg-windows-desktop-and-routing` artifact with a file manifest.

Open PowerShell as administrator in the extracted folder. Use the verified production authority key below and your own installed game path.

```powershell
$game = 'C:\Program Files (x86)\Steam\steamapps\common\Counter-Strike Global Offensive\game\bin\win64\cs2.exe'
.\Install-FlaggRouting.ps1 -AuthorityPublicKey '6GEqA8wXTPY4HDdC1EfsjHqkuRxNpYeyDw2OV9Wch+s=' `
    -Game counter-strike-2 -GameExecutable $game
```

The installer verifies the archived driver hash and the Windows Authenticode signature before registering the service. It configures one game for this qualification run and uses the current Windows account. If you elevated using a different account, pass `-PlayerAccount` with the account that runs Flagg Desktop and the game. Open `flagg-desktop.exe` as that player. If you previously signed in, sign out and sign back in so Flagg enrolls the service's protected key.

Launch the game before pressing Connect and join a match while the desktop waits for game traffic. A verified relay connection requires a relay-authority acknowledgement and a UDP response reinjected into the game socket. If forwarding cannot be verified in the allowed time, Flagg keeps the session on the normal connection. Disconnect from Flagg and verify the service returns to Idle.

The native CI test launches a controlled Windows UDP process and checks its reply through the pinned driver and a local WireGuard peer. It also checks that the installed service advertises route comparison and rejects unsigned probes. The Linux pipeline separately exercises the signed client grant, platform broker, session authority, relay agent and kernel WireGuard path. See `routing/docs/route-comparisons.md` in the release source for v2 controller and responder setup.
