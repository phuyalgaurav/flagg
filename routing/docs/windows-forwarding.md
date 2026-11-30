# Windows game forwarding qualification

The Windows x64 routing service uses the upstream signed WinDivert 2.2.2 driver and a private WireGuard network stack. It captures IPv4 UDP for the configured game executable, validates the owning Windows account and the destinations in each signed grant, and returns relay traffic to the game's original socket. Windows keeps its existing system routes. Stop or lease expiry closes the capture handle and the tunnel.

The first qualification scope is Counter-Strike 2, Dota 2, Apex Legends and Destiny 2, with an approved Steam Datagram Relay profile for the selected game and region. Game executable names, relay profiles and the Windows 11 in-match experience each require live qualification.

## Install an operator qualification build

Download the service package from the Windows routing qualification run and verify `SHA256SUMS.txt`. Place the two binaries and installer together. In an elevated PowerShell, pass the public Ed25519 key from the verified relay policy, the installed game executable and the Windows account that will play.

```powershell
.\Install-FlaggRouting.ps1 -AuthorityPublicKey $verifiedRelayAuthorityKey `
    -Game counter-strike-2 -GameExecutable $installedCs2Path -PlayerAccount $playerAccount
```

The installer verifies the archived driver hash and the Windows Authenticode signature before registering the service. It configures one game for this qualification run. The bundled desktop build must use a control plane and backend that issue signed client grants and accept device-key updates. Sign in again after installation to register the service's protected key.

Press Connect, then open the game and join a match. While waiting, the desktop shows that the tunnel is ready for game traffic. A verified relay connection requires a relay-authority acknowledgement and a UDP response reinjected into the game socket. If forwarding cannot be verified, Flagg keeps the session on the normal connection. Disconnect from Flagg and verify the service returns to Idle.

The native CI test launches a controlled Windows UDP process and checks its reply through the pinned driver and a local WireGuard peer. The Linux pipeline separately exercises the signed client grant, platform broker, session authority, relay agent and kernel WireGuard path.
