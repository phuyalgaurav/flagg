import json
import shutil
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile
ROOT = Path(__file__).resolve().parent
WORKSPACE = ROOT.parents[2]
SPEC_VERSION = '4.3'
SPEC_DATE = '2026-12-07'
SOURCES={
'WFP':('Windows Filtering Platform','https://learn.microsoft.com/en-us/windows/win32/fwp/about-windows-filtering-platform'),
'Driver':('Callout driver signing','https://learn.microsoft.com/en-us/windows-hardware/drivers/network/digital-signatures-for-callout-drivers'),
'Egui':('egui official crate documentation','https://docs.rs/egui/latest/egui/'),
'OAuth':('RFC 8252: OAuth for native apps','https://www.rfc-editor.org/rfc/rfc8252'),
'RN':('React Native architecture','https://reactnative.dev/architecture/landing-page'),
'Android':('Android VPN developer guide','https://developer.android.com/develop/connectivity/vpn'),
'AppleVPN':('Apple NETunnelProviderManager and per-app VPN restrictions','https://developer.apple.com/documentation/networkextension/netunnelprovidermanager'),
'AppleReview':('Apple App Review Guidelines','https://developer.apple.com/app-store/review/guidelines/'),
'PlayVPN':('Google Play sensitive APIs and VpnService policy','https://support.google.com/googleplay/android-developer/answer/16558241'),
'WG':('WireGuard quick start','https://www.wireguard.com/quickstart/'),
'NFT':('nftables element timeouts','https://wiki.nftables.org/wiki-nftables/index.php/Element_timeouts'),
'eSewa':('eSewa ePay documentation','https://developer.esewa.com.np/pages/Epay'),
'Khalti':('Khalti web checkout and payment lookup','https://docs.khalti.com/khalti-epayment/'),
'CellPay':('CellPay merchant payment methods','https://upgdocs.cellpay.com.np/docs/getting-started/supported-payment-methods/'),
'PlatformRepo':('Flagg platform architecture and operator documentation','https://github.com/phuyalgaurav/flagg'),
'WebArt':('Flagg website asset provenance','https://github.com/phuyalgaurav/flagg/blob/main/web/README.md#artwork'),
'Design':('Flagg Product Design in Figma','https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design'),
'WindowsDesign':('Flagg Windows Figma implementation package','https://github.com/phuyalgaurav/flagg/tree/main/docs/design/windows'),
'Authority':('Flagg Go session authority','https://github.com/phuyalgaurav/flagg/blob/main/routing/docs/session-authority.md'),
'MatchFlow':('Flagg match capture and review workflow','https://github.com/phuyalgaurav/flagg/blob/main/routing/docs/match-destinations.md'),
'Feed':('Flagg destination collector','https://github.com/phuyalgaurav/flagg/blob/main/routing/docs/destination-feed.md'),
'Routes':('Flagg game catalog and route planning','https://github.com/phuyalgaurav/flagg/blob/main/routing/docs/game-routing.md'),
'Quality':('Flagg route quality research and field tests','https://github.com/phuyalgaurav/flagg/blob/main/routing/docs/route-quality.md'),
'AppleTrace':('Apple iPhone packet trace with a connected Mac','https://developer.apple.com/documentation/network/recording-a-packet-trace'),
}
DOCS={}
DOCS['01-Windows-Frontend']=('Windows Frontend','A fast path from game selection to a measured result and confirmed play',['WFP','Driver','Egui','OAuth','MatchFlow','WindowsDesign'],r'''
## Player outcome / Get into the next match
Show the player that Flagg is checking the connection, what it found, and how to play. The first hour with Flagg is free. Offer the qualified gain as the headline of a ready result, with the full measurement and source underneath. When no route qualifies, show Connection checked and explain that free time was saved. Put the technical route choice in details. Show Playing with Flagg only after the service and local validation confirm forwarding.

## W01 / Scope and architectural decisions
The Rust client uses a stable routing API for service options and signed session grants. The target spec covers game discovery, Google authentication, account access, one lifetime free hour, purchasing handoff, measured routing, live sessions, recovery, history, support, appearance, installation and updates. macOS and Linux are outside this Windows acceptance matrix.

The application is Rust-native. Select egui/eframe for rendering, Tokio for asynchronous orchestration, serde for typed messages, tracing for redacted structured events, and a maintained Windows API binding for OS integration. Pin the complete toolchain and dependency graph in the release lockfile; validate the chosen egui release against accessibility and GPU compatibility before production sign-off. Do not interpret an upstream latest version as a validated dependency baseline. [Egui]

Use four trust boundaries: unprivileged UI; per-user session broker; privileged Windows routing service; signed packet interception driver. The existing Windows qualification build uses a Go service with signed WinDivert. The UI never changes routes, installs drivers or receives administrative tokens directly. A small WDK-native driver is permitted beneath the Rust application when necessary; a requirement for Rust UI does not make unsigned kernel packet interception deployable. [WFP] [Driver]

Target Windows 11 x64 on supported Microsoft servicing releases. Qualify ARM64 independently before listing it as supported. Run ordinary interaction without elevation; request elevation only for signed installation, repair or service/driver changes. The release must work with Secure Boot and Memory Integrity enabled.

## W02 / Product information architecture and visual system
Sign-in opens Home, which shows paired route trends, recent sessions, account limits and remaining access. Use a 1200 by 800 reference layout, a minimum 960 by 680 window and adaptive scaling at 100, 125, 150 and 200 percent. A narrow sidebar contains Home, Games, Activity and Account. Games owns game selection and route setup. Check route can start from Games or the matching Home game context. A qualified result offers Turn on Flagg. Appearance and support remain within Account. Follow the Player Analytics specification for reporting and evidence and use the repository's Windows Figma screen index for frame-level implementation references. [WindowsDesign]

Apply approved colors and components from Figma. Use real publisher game art and permitted gameplay captures as required by the shared UI and UX specification. Reserve the brightest action color for the primary action and current selection. Avoid decorative metrics that have no measurement source. Local components include GameCover, AccessBalance, RouteComparison, SessionHealth, ProgressSteps, EmptyState, RecoveryPanel and PlanHandoff. Tokens control color, spacing, typography, focus ring, density and motion rather than per-screen hardcoded styling.

Every measurement component carries units, sample age, source and confidence state. Display relay-probe RTT as relay RTT; never label it in-game ping. A graph must expose a readable summary, distinguish missing samples from zero, and preserve independent color and line-style encodings. When the current connection stays in place, lead with the completed check and preserved free time. The evidence remains available on demand.

Required complete surfaces:
- First launch, consent explanation, Google browser handoff, canceled login, unavailable login and expired session.
- Installed games, all supported games, favorites, search results, empty search, unsupported title and missing installation.
- Game detail, automatic region, explicit region selection, route comparison, checking, insufficient evidence and direct-is-best.
- Optimized session, direct session, degraded connection, reconnect confirmation, stopped session and session report.
- Free balance, five-minute warning, exhausted balance, paid access, expired pass, device/session limits and account mismatch.
- Account and devices, website links for passes and account management, and checking, confirmed, stale and unavailable routing access. The website owns checkout, orders, receipts, payment status and refunds.
- Theme presets, custom appearance, accessibility preferences, diagnostics preview, export, update availability and repair.

## W03 / State ownership and navigation
Keep server snapshots, service state and transient UI state separate. A reducer consumes typed events; rendering is a pure read of the resulting view model. Persist selected game, appearance and window geometry locally. Do not persist authorization decisions as trusted state. On launch, show cached catalog immediately with its age, then reconcile identity, access and local service status.

The routing state machine is Idle -> Preparing -> Measuring -> Ready -> Starting -> Connected -> Stopping -> Idle. Explicit side states are DirectBest, NoEvidence, PermissionRequired, ServiceUnavailable, Reconnecting and AccessDenied. The native service reports the actual path. Show Connected for a confirmed direct session or a confirmed relay session. Playing with Flagg requires a relay acknowledgement and native data-path validation. HTTP admission or a WireGuard handshake alone is insufficient.

Each start attempt owns an attempt_id and cancellation token. Selecting another game cancels outstanding measurement and invalidates its result. Late responses with another attempt_id are ignored. One start request maps to one idempotency key. On a start timeout, retry the identical request ID and decision token or reconcile the authorized session. Never submit a second start because an earlier response was lost.

Closing the window preserves a paid active route only when the user has explicitly enabled tray operation. The default onboarding explains this behavior. Exit and disconnect waits for service confirmation or shows that disconnect is pending. A UI crash cannot extend a lease. After relaunch, query the service and backend before showing the active session.

## W04 / Authentication, local IPC and secrets
Use Django-backed Google sign-in in the system browser, with authorization code plus PKCE and request-bound state. The client is public and contains no OAuth client secret. Bind a temporary loopback callback to 127.0.0.1 with an ephemeral port, validate the exact callback route and close it after one successful exchange. Do not load provider login in an embedded web view. [OAuth]

Store refresh credentials using Windows protected credential storage scoped to the signed-in Windows user. Keep access tokens in memory where practical, redact URLs and tokens from logs, and clear local credentials on sign-out. The service receives short-lived backend-issued session authority rather than a long-lived browser refresh credential. An account switch disconnects the old account before admitting a new session.

Use a named pipe with explicit ACLs, server impersonation checks and caller SID validation. The service does not trust a JSON field claiming a SID. Require protocol version, request_id, command and payload length; cap a frame at 64 KiB. Reject unknown commands, paths, executable arguments, oversized frames and replayed privileged operations. No general shell-execution command is exposed.

```json
{"protocol":1,"request_id":"uuid","command":"start",
 "payload":{"session_id":"uuid","lease":"signed-envelope",
 "game_profile_revision":42,"expected_service_epoch":8}}
```

Events carry service_epoch and monotonic sequence. A gap triggers a full GetState reconciliation. Driver IOCTLs accept only validated bounded records; pointer arithmetic and unsafe Rust FFI require focused review and fuzzing. Web content and deep links cannot inject service commands.

## W05 / Game discovery and traffic boundary
Use signed catalog profiles containing stable game IDs, supported regions, process ancestry rules, publisher identity, executable discovery hints and destination policy revisions. Discover only documented installation paths, user-selected directories and supported launcher manifests. Do not scan entire disks or infer authorization from executable names alone. PID reuse is handled using process creation time plus executable identity.

Search and filters cover the complete Windows catalog. Preserve game, game-server region and relay location preference independently. Load location IDs and labels from the backend for the selected game and server region. Default to Automatic. Treat a removed or stale location as requiring a refresh or explicit preference change. Windows uses the same shipped build when relays or locations change. Store an opaque location preference in local settings and keep relay inventory, fixed location enums and endpoint defaults out of the client.

The service owns flow classification. Associate approved game processes with flow contexts, then apply the backend-bound profile at the packet interception layer verified by the networking implementation. Define interception, injection, checksum handling, loop prevention, fragmentation and teardown behavior in a driver interface review before release. Generic destination-only system routes do not satisfy a promise of Windows per-process routing.

Route only supported game traffic. Keep launcher downloads, browser traffic, the auth callback and Flagg's own control channel outside the tunnel unless the approved profile explicitly requires an endpoint. Shared CDN addresses are not proof that unrelated traffic belongs to a game. Never inject into the game process, modify memory, bypass anti-cheat, or claim compatibility without testing that title and anti-cheat version.

For unsupported protocol, unknown process tree or stale destination policy, refuse optimization and offer direct play. IPv6 must have an explicit supported path or be excluded from the profile with a visible unsupported result. Silent IPv6 bypass cannot coexist with a claim that the entire selected game's traffic was optimized.

For QA, use Windows connection auditing to attribute destination IP, protocol and port to the game during active matches. Import analyzed metadata into the shared Django review log. An endpoint reviewed from one player's captures can serve every eligible new session for the same routing profile. A future opt-in client contribution should read remote tuples from the scoped native flow lifecycle, associate them with a designated match window and keep payload and local addresses out of the uploaded report. [MatchFlow]

## W06 / Route measurement and live controls
Request an authenticated route attempt with the selected game, game-server region, relay location preference and service capabilities. Run only the short-lived, authorized probes described by the backend. Send bounded observations keyed by attempt and probe IDs and ignore late responses from canceled attempts or a changed network. Go returns the route decision. The UI and native service do not rank relays or reuse cached endpoints. Start with the decision token and pass the chosen signed grant to the privileged service.

Measure authorized samples with a monotonic clock. Use source-labeled backend results for median, p95, loss and jitter. A relay echo establishes reachability only. Sections B04 and R06 define sample validation, comparable targets, decision thresholds and stale evidence handling. When the backend returns REPLAN_REQUIRED, obtain a fresh backend decision without changing the requested location. If the API or relay path fails, restore direct play and keep the failed attempt visible in details.

Live controls are Disconnect, View route, Recheck and Open game. Do not switch egress IP during an active match without explicit reconnect consent. Wi-Fi changes, resume from sleep or relay loss enter Reconnecting and describe that the game may need to reconnect. Direct fallback restores normal networking but does not preserve a remote NAT binding or guarantee an uninterrupted match.

The report compares only comparable measurements from the same attempt and target. Record route, region, profile revision, source, session duration and why the route won. Display no saved-ping total or improvement percentage when the evidence is missing.

## W07 / Free time, passes and browser checkout
The backend owns the lifetime 3600-second allowance and access precedence. Display remaining seconds from a server snapshot, interpolate with a monotonic local clock while the route is active, then reconcile. Interpolation is presentation only. Setup, measuring, direct play and denial before permit issuance preserve the allowance. An issued free forwarding permit can reserve time as described in B05. A paid pass takes priority and leaves unused free balance intact.

At five minutes, show a dismissible warning; at zero, stop the optimized session and show the exhausted gate. Reinstall, account refresh and another device cannot reset the allowance. Start buttons are blocked when access is exhausted. A canceled checkout returns to the same exhausted state. No unlimited grace period is granted while offline.

Open Flagg pricing or account management in the system browser. The website presents authoritative offer amounts and durations, runs checkout, and owns payment status and purchase recovery. Keep routing credentials out of these URLs. The desktop retains the player context and offers Recheck access when the player returns.

While refreshing the authenticated access snapshot, show Checking access. Display confirmed access on success and preserve the last verified result with its timestamp, reason and a retry where appropriate. Browser cancellation, pending settlement and wrong-account return preserve the existing entitlement. A browser event can trigger a refresh but never grants access by itself. The website resolves order-level status and recovery.

## W08 / Performance, accessibility and fault handling
Release targets: first usable cached library within two seconds on the reference device; no UI-thread network or filesystem waits; input feedback within 100 ms; telemetry at most one view update per second; idle application memory below 150 MiB and CPU below one percent on the published reference machine. Record measured reference hardware and results; these values are acceptance targets.

Virtualize large game collections, decode image thumbnails off the render thread, bound graph buffers and stop animation when minimized. Honor reduced motion, text scaling, keyboard navigation, visible focus, high contrast and screen reader names. egui selection is conditional on passing Windows accessibility acceptance; otherwise replace the rendering layer with a validated Rust-compatible accessible UI integration without changing the service contracts.

Map typed errors to recovery. AUTH_REQUIRED and ACCESS_EXHAUSTED open the appropriate account flow. GAME_REGION_UNAVAILABLE and RELAY_LOCATION_UNAVAILABLE preserve the other choice. REPLAN_REQUIRED makes a fresh backend attempt and SERVICE_UNAVAILABLE allows direct play. Distinguish an unavailable relay, unsupported profile, and missing approved destinations in recovery copy. Expose a correlation ID for support. Diagnostics are opt-in and previewed; default exports exclude tokens, destination payloads, full executable paths and account email. Cover Windows Save As, cancellation, write failure and success. Keep installation, repair and update outcomes distinct.

## W09 / Installation, update and production acceptance
Ship a signed installer with verified publisher identity, a service and signed driver package. Apply an update only after verifying signed metadata, artifact hash, compatibility and monotonic release sequence. Never replace the kernel driver mid-session. Keep the previous compatible signed build and restore it if health checks fail; security rollback floors prevent downgrade to a revoked build.

Uninstall ends sessions, removes owned filters, tunnel adapters and scheduled tasks, then removes the service and driver using supported Windows procedures. It does not delete account purchases. Test interrupted installation, reboot during upgrade, partial rollback, multiple Windows users, sleep/resume, driver crash and full disk.

Production sign-off requires keyboard and screen-reader testing; eight-hour active and 24-hour idle runs; process-tree and PID reuse tests; IPv4/IPv6 and MTU coverage; other-VPN conflicts; service/GUI crash recovery; real supported-game sessions on multiple Nepal ISP cohorts; and confirmation that unrelated application traffic is unchanged. Driver signing and anti-cheat compatibility are release blockers, not backlog items. Unit tests and screenshots alone cannot establish these results.
''')
DOCS['02-React-Native-Mobile']=('Mobile Frontend','Find your game, try your free hour and see your play history',['RN','Android','AppleVPN','AppleReview','PlayVPN','OAuth','MatchFlow'],r'''
## Player outcome / Try Flagg from your phone
Players should find their game, see where they can play, and use the free hour before deciding whether to buy more time. Use plain labels for checking, ready, active play, saved minutes and a required reconnect. Present system permissions at the moment the player needs them. The current foundation shows Flagg network availability while native game optimization is in development.

## M01 / Shared application and native boundaries
Native game routing is a release target. Fetch routing options and location preferences from the backend. Maintain one React Native TypeScript repository and one shared product state machine for Android and iOS. Share navigation, game catalog, identity orchestration, access presentation, decision display, telemetry models, account screens, themes, localization and API clients. Use the supported React Native architecture and typed native module interfaces. Pin dependencies and native build tools after qualification rather than freezing this document to an untested latest release. [RN]

Native differences are adapters within this product, not independently developed mobile applications. Android supplies Kotlin VpnService integration and package selection. iOS supplies Swift NetworkExtension integration and a Packet Tunnel Provider extension. A common audited Rust transport core can be linked into both native implementations using a stable bounded FFI; JavaScript never processes tunnel packets.

Separate app, extension/service and backend lifecycles. A suspended JavaScript runtime cannot own lease renewal or routing authority. The native tunnel adapter and relay enforce lease expiration. React Native subscribes to snapshots and sequenced events and can be killed without corrupting the routing state. Native renewal sends the bound session ID, and the server keeps its assigned relay generation through renewal.

Reference layouts are 390 logical points wide, with adaptive constraints for small phones, tablets, safe areas and enlarged text. Both platforms use the same information architecture with native permission, authentication, billing and system-settings surfaces where required. Every platform-specific capability is explicitly declared by the adapter.

Sign-in opens Home. Keep Home, Games, Activity and Account in persistent navigation. Follow the Player Analytics specification for Home content, date ranges, accessible charts, recent sessions and report drilldown. The native module reports bounded measurement summaries to the shared client state. Disabling saved analytics leaves route selection and required session accounting available.

## M02 / Capability differences that affect the promise
Android can create an allowlist of packages for a VPN using VpnService. Obtain system consent using the documented preparation flow, protect transport sockets from being captured by the VPN, and show the required persistent service notification during active routing. The OS supports one active VPN service per user/profile; another VPN is a visible conflict. [Android]

Ordinary consumer iOS distribution cannot promise Android-equivalent selection of arbitrary third-party app identities. Apple's managed per-app VPN configuration requires MDM-managed applications. Consumer iOS therefore uses an approved packet tunnel with explicit destination-based split routes for supported profiles, and clearly explains the scope. Shared IP destinations may include unrelated traffic, so unsafe shared endpoints must be excluded or the profile declared unsupported. [AppleVPN]

Do not display an Installed games scan on iOS or imply that Flagg can enumerate arbitrary installed applications. Present the supported catalog and user-selected favorites. Opening a game requires a documented, tested URL scheme or a manual instruction; the absence of a launch scheme does not justify inventing a deep link. Android package discovery must stay within the platform's package-visibility rules.

These restrictions are product requirements, not an MVP exception. If a title cannot be isolated safely on iOS, it remains visible as Unsupported on this device with a reason and direct-play guidance. Do not silently turn a selected-game product into a device-wide consumer VPN.

## M03 / Navigation, screens and game experience
Use four primary destinations: Home, Games, Activity and Account. Show network controls and status in route and session details. A returning user lands on Home with their verified remaining free balance or paid access. Restore saved game and region preferences. Restore Connected only after revalidating the current route.

Games contains a cover-art game grid, search, supported-platform filters, favorites and one main action. A game detail screen contains supported regions, routing scope, last comparable test and connection requirements. Use separate game-server region and relay location controls. Automatic lets the backend choose across eligible locations. Manual location applies only to relay assignment. Fetch eligible locations and their availability on demand. Keep cached display data read-only until refreshed. Neither JavaScript nor the native adapters carry a relay inventory, fixed relay regions, or a ranking policy.

Required states include first launch; signed-out and returning account; sign-in cancel/offline; VPN consent explanation; consent denied/revoked; access check; free start; insufficient evidence; direct best; optimized ready; connected; permission changed; network changed; disconnected; exhausted free time; purchase pending; access expired; wrong-account restore; and other active device. Each state has a primary action and a safe back destination.

Session details show source-labelled RTT, jitter, loss, region, connection age, balance and last refresh. The user can disconnect, recheck, view a report or open the selected game. The app never overlays game controls, captures the game screen or manipulates the game process. Themes include Night Shift, Midnight, Ember, Arcade and custom colors with contrast validation, reduced motion and a preview before applying.

## M04 / State model and native interface
Keep identity, entitlement, routing, permission and network reachability as independent state domains. The composed view model derives which actions are enabled. A successful auth callback cannot automatically imply available access, and active paid access cannot imply VPN permission. API responses carry server revision. Obsolete revisions and earlier attempts cannot overwrite current state. The app obtains the backend decision token, then forwards the selected signed grant to the native adapter. The adapter verifies that grant and enforces its scope and expiry. Network changes invalidate unsubmitted measurements. Resume resolves the bound backend session before reopening a tunnel. A new egress during a match requires an explicit reconnect.

```typescript
type TunnelState = {
  state: 'idle'|'preparing'|'measuring'|'ready'|'connected'|
         'reconnecting'|'stopping'|'blocked';
  serviceEpoch: number; sequence: number;
  attemptId?: string; sessionId?: string;
  leaseExpiresAt?: string; routingScope: string;
  reasonCode?: string;
};
interface NativeRouting {
  capabilities(): Promise<Capabilities>;
  prepare(profileRevision: number): Promise<PermissionResult>;
  start(sessionId: string, signedClientGrant: string): Promise<void>;
  stop(sessionId: string): Promise<void>;
  snapshot(): Promise<TunnelState>;
}
```

A native event stream exposes ordered snapshots, aggregate statistics and lifecycle events. It never exposes private tunnel keys or packet contents to JavaScript. Bound individual messages to 64 KiB, events to one statistics update per second and native ring buffers to a configured maximum. A sequence gap triggers snapshot reconciliation. A JS reload does not create another tunnel.

Persist only non-sensitive preferences and sanitized catalog data in ordinary app storage. Native Keychain/Keystore-backed storage owns refresh credentials. Separate build-time public configuration from service credentials. Merchant secrets and relay service credentials stay in their owning runtime.

## M05 / Identity and account lifecycle
The proposed native sign-in uses Django-backed Google identity in a system browser session and PKCE, state and exact redirect validation. Use an associated HTTPS app/universal link where supported; reject arbitrary nested redirects. Where an approved custom scheme is needed, bind its callback to the current request and one-time verifier. Follow native-app browser authentication guidance. [OAuth]

Include Sign in with Apple when the store's login rules require an equivalent option; it links to the same internal Flagg account model. Account linking requires fresh authenticated confirmation from both identities. Matching email text alone does not merge two accounts or move purchased access. Show the current account before purchase and restore.

On sign-out, request disconnect, revoke the local auth session, erase cached credentials and show any pending remote disconnect status. Existing relay authority ends by its bounded lease even if revocation communication fails. On account deletion, explain the purchase/account consequence, reauthenticate and queue data deletion with documented retention exceptions. Store transaction records required for reconciliation remain access-controlled and separated from ordinary profile data.

Expired authentication during a session must not strand a stale Connected badge. The native adapter reports actual routing until its lease expires; the UI requests sign-in to renew. No background browser login is launched unexpectedly while a game is in progress.

## M06 / Android native implementation contract
VpnService owns the TUN interface, selected allowed packages, route setup, native transport and notification. Create routes only after backend admission and relay install acknowledgement. Protect control and transport sockets before connecting. Use foreground-service behavior and permission declarations appropriate to the supported Android target release; store review must include the VPN disclosure and encrypted transport explanation. [Android] [PlayVPN]

Handle service restart, onRevoke, process death, device reboot, app upgrade, battery restrictions and connectivity callbacks explicitly. Automatic restart cannot grant an old session fresh access. Restore only a still-valid lease and exact session generation, or stop and require a new admission. Never rely on background JavaScript timers.

Use connectivity APIs to rebind the outer tunnel transport after Wi-Fi/mobile change. Preserve a session only if the relay, lease, profile and authorized endpoint remain valid. Inform the user when re-establishment can interrupt the game. Enforce destination policy in addition to package selection so an exploited selected process cannot turn the relay into unrestricted Internet transit.

Test Android's IPv6-only/NAT64 access, DNS behavior, app package upgrades, missing packages, work profiles and another VPN. Device-specific OEM behavior is recorded by supported device cohort, with reproduction traces and concrete fallback instructions rather than a generic disable-all-battery-security instruction.

## M07 / iOS native implementation contract
Use an entitled containing application and Packet Tunnel Provider extension with minimal shared app-group state. Native Swift lifecycle owns startTunnel, stopTunnel, path monitoring and transport management. Store secrets in the appropriate Keychain access group; keep extension configuration minimal and signed where it conveys backend authority.

The profile supplies explicit IPv4/IPv6 destination routes and DNS behavior. Exclude the outer relay and control plane to prevent recursion. Do not use all-default routes as an undocumented convenience. DNS must not globally hijack unrelated applications simply to discover game traffic. Dynamic destinations are admitted only through a reviewed profile revision and safe policy refresh.

iOS suspension and extension memory termination are normal failure cases. Persist a bounded recovery record, query current backend session ownership after restart and never assume that the old extension still owns the route. The extension stops on lease expiry even when the containing app is suspended. Its memory and energy budgets are measured on physical supported devices; simulator success is insufficient.

App Review VPN requirements, organizational enrollment and applicable storefront rules are release gates. The iOS marketing copy states destination-scoped routing and supported-title limitations. A consumer iOS build that cannot receive the needed entitlement or meet review requirements is not production releasable. [AppleReview]

For Android QA, capture the chosen game's flow metadata in an isolated test or package-scoped VPN session. For iOS QA, collect a trace on a connected Mac and review controlled game and lobby windows. Both feed the shared Django log through the analyzer. A future Android contribution can extract remote tuples from the selected package tunnel while forwarding normally. The iOS packet tunnel sees destinations included in its routes. Continue to use controlled QA captures for unknown iOS destinations. An eligible player can use a reviewed shared profile without a capture on their own device. [MatchFlow]

## M08 / Free time, purchasing and cross-device access
The same account allowance is 3600 seconds across Windows, Android and iOS. Direct mode, permission prompts, measurement and denial before permit issuance preserve it. An issued free forwarding permit can reserve time as described in B05. The relay and backend enforce exhaustion; a client clock cannot refill it. Show Paid active, Free remaining, Verifying, Expired and Locked as separate access states.

Store distribution uses a backend-provided capability matrix keyed by platform, build channel and approved storefront policy. Native purchase flows use the appropriate store system where required. Website access can be consumed by the signed-in account subject to storefront rules; this does not automatically permit an in-app wallet link. A global server flag cannot enable a payment feature prohibited for that distribution.

Django implements website adapters for eSewa, Khalti and CellPay. Fonepay QR is available when the configured CellPay merchant supplies it. No app creates merchant signatures. Backend verification binds a transaction to exactly one Flagg account. Restore invokes server reconciliation and keeps access locked until ownership and provider status are verified.

Pending, canceled, refunded, already-owned and wrong-account purchase states require distinct copy and next actions. At free exhaustion, cancel/back from a purchase returns to the exhausted gate. A new verified paid pass allows admission without granting a second free hour. Price labels come from the relevant checkout/store source, not a hardcoded NPR label inside a foreign store purchase sheet.

## M09 / Performance, security and release acceptance
Proposed targets: cached library usable within two seconds on the reference midrange device; no packet work on JS; 60 Hz normal interaction where the reference device supports it; no unbounded image, log or graph caches; and no more than one UI statistics event per second. Measure cold start, active-session energy use and extension/service memory across at least three physical device generations per platform.

Support VoiceOver and TalkBack, scalable text, contrast, safe areas, touch targets at least 44 logical points, focus after modal close and motion reduction. Color is never the only distinction between direct, optimized and degraded states. Do not publish store screenshots with measured-looking invented performance claims.

Required acceptance includes eight-hour gameplay sessions, backgrounding and app kill, airplane mode, Wi-Fi/cellular switching, permission revocation, NAT64 and IPv6, MTU black holes, low memory, store interruptions, duplicate purchase callbacks, restore on a different account and simultaneous Windows/mobile admissions. Sign store artifacts, protect signing identities, stage rollout and retain a compatible prior release. The client must tolerate the current and previous backend contract during rollout.
''')
for key, title, subtitle, refs, source in [
    ('03-Backend-Control-Plane', 'Backend and Control Plane',
     'Identity, private relay registry, route decisions and signed admission',
     ['OAuth', 'eSewa', 'Khalti', 'CellPay', 'PlatformRepo', 'Authority', 'MatchFlow', 'Feed'], 'backend.md'),
    ('04-Routing-VPS-Operations', 'Routing and VPS Operations',
     'Independent WireGuard relay lifecycle, measured selection and failure recovery',
     ['WG', 'NFT', 'Routes', 'Authority', 'Feed', 'MatchFlow', 'Quality', 'AppleTrace'], 'routing.md'),
    ('05-Website', 'Website Engineering',
     'Vercel, Next.js, Django-backed checkout, accounts and the public game library',
     ['PlatformRepo', 'WebArt', 'Design'], 'website.md'),
    ('06-UI-UX', 'UI/UX',
     'Figma handoff, authentic game imagery, platform states and acceptance',
     ['Design', 'WindowsDesign', 'WebArt'], 'ui-ux.md'),
    ('07-Player-Analytics', 'Player Analytics',
     'Home dashboards, comparable route evidence, session history and reporting contracts',
     ['Design', 'Authority', 'Quality'], 'analytics.md'),
]:
    DOCS[key] = (title, subtitle, refs, (ROOT / 'sections' / source).read_text())

COMMON=r'''
\documentclass[10pt,a4paper]{article}
\usepackage[T1]{fontenc}
\usepackage[utf8]{inputenc}
\usepackage{lmodern,microtype}
\usepackage[margin=21mm,headheight=15pt]{geometry}
\usepackage{xcolor,booktabs,tabularx,longtable,enumitem,listings,fancyhdr,titlesec,xurl,hyperref,needspace,tikz}
\usetikzlibrary{arrows.meta,positioning}
\definecolor{ink}{HTML}{172334}
\definecolor{brand}{HTML}{16645E}
\definecolor{muted}{HTML}{526176}
\definecolor{pale}{HTML}{EFF5F4}
\hypersetup{colorlinks=true,linkcolor=brand,urlcolor=brand,pdfauthor={Flagg Product and Engineering}}
\urlstyle{same}
\pagestyle{fancy}\fancyhf{}
\fancyhead[L]{\small\textcolor{muted}{FLAGG / PRODUCTION ENGINEERING}}
\fancyhead[R]{\small\textcolor{muted}{v4.3 / 07 DEC 2026}}
\fancyfoot[L]{\small\textcolor{muted}{Specification / implementation and acceptance required}}
\fancyfoot[R]{\small\thepage}
\renewcommand{\headrulewidth}{0.3pt}
\setlength{\parindent}{0pt}\setlength{\parskip}{6pt}
\setlength{\emergencystretch}{4em}
\widowpenalty=10000\clubpenalty=10000
\setlist[itemize]{leftmargin=*,itemsep=3pt,topsep=3pt}
\titleformat{\section}{\Large\bfseries\color{ink}}{\thesection}{0.6em}{}
\titleformat{\subsection}{\large\bfseries\color{brand}}{}{0em}{}
\lstset{basicstyle=\ttfamily\footnotesize,breaklines=true,columns=fullflexible,keepspaces=true,showstringspaces=false,frame=single,backgroundcolor=\color{pale},rulecolor=\color{muted},xleftmargin=3pt,xrightmargin=3pt}
\setcounter{tocdepth}{1}
'''
def esc(s):
    chars={'\\':r'\textbackslash{}','&':r'\&','%':r'\%','$':r'\$','#':r'\#','_':r'\_','{':r'\{','}':r'\}','~':r'\textasciitilde{}','^':r'\textasciicircum{}'}
    return ''.join(chars.get(c,c) for c in s).replace(' -> ',r' $\rightarrow$ ')


def dashboard_evidence():
    return r'''
\Needspace{15\baselineskip}
\begin{center}
\begin{tikzpicture}[x=1cm,y=1cm]
\fill[ink,rounded corners=5pt] (0,0) rectangle (16,5.15);
\node[anchor=west,font=\large\bfseries,text=white] at (.5,4.62) {Network performance};
\node[anchor=west,font=\small,text=white!76] at (.5,4.11) {VALORANT / Mumbai game region / 7 days};
\node[anchor=east,font=\small,text=white!76] at (10.25,4.11) {Probe RTT (ms)};
\foreach \y/\label in {1.03/40,1.79/60,2.55/80,3.31/100} {
  \draw[white!20!ink] (1.12,\y)--(10.27,\y);
  \node[anchor=east,font=\scriptsize,text=white!72] at (1,\y) {\label};
}
\foreach \x/\date in {1.12/14 Nov,4.14/16 Nov,7.16/18 Nov,10.18/20 Nov}{
  \node[font=\scriptsize,text=white!72] at (\x,.6) {\date};
}
\draw[white!69!ink,thick,densely dashed] (2.63,2.47)--(4.14,2.74)--(5.65,2.51) (8.67,2.66)--(10.18,2.40);
\draw[green!38!yellow!78!white,thick] (2.63,1.83)--(4.14,1.75)--(5.65,1.79) (8.67,1.64)--(10.18,1.56);
\foreach \x/\y in {2.63/1.83,4.14/1.75,5.65/1.79,8.67/1.64,10.18/1.56}
  \fill[green!38!yellow!78!white] (\x,\y) circle (1.6pt);
\foreach \x/\y in {2.63/2.47,4.14/2.74,5.65/2.51,8.67/2.66,10.18/2.40}
  \fill[white!69!ink] (\x,\y) circle (1.6pt);
\draw[white!21!ink] (10.75,.56)--(10.75,4.58);
\node[anchor=west,font=\small\bfseries,text=white] at (11.18,4.21) {Latest paired check};
\draw[white!69!ink,thick,densely dashed] (11.22,3.58)--(11.73,3.58);
\node[anchor=west,font=\small,text=white!76] at (11.86,3.58) {Direct};
\node[anchor=east,font=\large\bfseries,text=white] at (15.48,3.58) {76 ms};
\draw[green!38!yellow!78!white,thick] (11.22,2.96)--(11.73,2.96);
\node[anchor=west,font=\small,text=white!76] at (11.86,2.96) {Flagg};
\node[anchor=east,font=\large\bfseries,text=green!38!yellow!78!white] at (15.48,2.96) {54 ms};
\node[anchor=north west,text width=4.3cm,font=\small,text=white!76] at (11.18,2.37)
  {Median probe RTT to the same target. The gap marks a day with no valid pair.};
\node[anchor=west,font=\scriptsize,text=white!72] at (11.18,.61) {Illustrative data / 20 Nov 2026};
\end{tikzpicture}
\end{center}
'''


def body(text, section_pages=False):
    out=[];listing=False;items=False;para=[]
    section_count = 0
    def flush():
        if para:out.append(esc(' '.join(para))+'\n');para.clear()
    def close_items():
        nonlocal items
        if items:out.append(r'\end{itemize}');items=False
    lines=text.strip().splitlines()
    for idx,line in enumerate(lines):
        if line.startswith('```'):
            flush();close_items()
            if not listing:
                end=next(j for j in range(idx+1,len(lines)) if lines[j].startswith('```'))
                out.append(r'\Needspace{'+str(int((end-idx)*0.85)+4)+r'\baselineskip}')
            out.append(r'\end{lstlisting}' if listing else r'\begin{lstlisting}');listing=not listing;continue
        if listing:out.append(line);continue
        if line.startswith('## '):
            flush();close_items()
            if section_pages and section_count:
                out.append(r'\clearpage')
            section_count += 1
            out.append(r'\Needspace{7\baselineskip}\section{'+esc(line[3:])+'}');continue
        if line.startswith('### '):
            flush();close_items();out.append(r'\Needspace{4\baselineskip}\subsection{'+esc(line[4:])+'}');continue
        if line == '[[dashboard-evidence]]':
            flush();close_items();out.append(dashboard_evidence());continue
        if line.startswith('- '):
            flush()
            if not items:out.append(r'\begin{itemize}');items=True
            out.append(r'\item '+esc(line[2:]));continue
        if not line.strip():flush();close_items();continue
        close_items();para.append(line)
    flush();close_items();return '\n'.join(out)
def diagram(key):
    labels={
      '01':('Rust UI and user identity','Native service and authority','Signed driver and traffic'),
      '02':('Shared React Native UI','Kotlin or Swift adapter','Native tunnel / relay'),
      '03':('Website and clients','Django / Go authority','PostgreSQL data stores'),
      '05':('Next.js on Vercel','Django account and checkout','Google and payment providers'),
      '06':('Figma design source','Approved publisher artwork','Website and native UI'),
      '07':('Approved route checks and session evidence','Go analytics and PostgreSQL','Device broker and player reports'),
      '04':('Client observations and preferences','Go registry and route decision','Independent relay instances'),
    }[key[:2]]
    return r'''\begin{center}\begin{tikzpicture}[node distance=5mm,box/.style={draw=brand,fill=pale,rounded corners=2pt,align=center,text width=42mm,minimum height=14mm,font=\small},arr/.style={-{Latex},thick,brand}]
\node[box](a){'''+esc(labels[0])+r'''};
\node[box,right=of a](b){'''+esc(labels[1])+r'''};
\node[box,right=of b](c){'''+esc(labels[2])+r'''};
\draw[arr](a)--(b);\draw[arr](b)--(c);
\end{tikzpicture}\end{center}'''
def document(key,title,subtitle,refs,content):
    analytics = key.startswith('07-')
    cover=r'''\begin{document}
\hypersetup{pageanchor=false}
\begin{titlepage}
\vspace*{10mm}
{\Huge\bfseries\color{ink} FLAGG\par}
\vspace{7mm}{\Large\color{brand} Production specification / v4.3\par}
\vspace{17mm}{\huge\bfseries '''+esc(title)+r'''\par}
\vspace{5mm}{\large '''+esc(subtitle)+r'''\par}
\vspace{12mm}'''+diagram(key)+r'''
\vspace{8mm}
\begin{tabularx}{\textwidth}{@{}lX@{}}\toprule
Scope & Production requirements and implementation status\\
Document date & 7 December 2026 / Asia-Kathmandu\\
Status & Dated deployment evidence and release requirements\\
Topology & Django account broker, Go route control, private registry and independent WireGuard relays\\
Access model & Google identity; one lifetime free hour per account; prepaid passes\\
Website passes & NPR 149 / 7 days, NPR 299 / 30 days, NPR 999 / 180 days\\
Review owners & Client engineering, backend engineering, networking, security and release operations\\\bottomrule
\end{tabularx}
\vfill
{\small\color{muted}Platform references and project evidence appear at the end of each document. Store approval, kernel safety and in-game performance require separate qualification.}
\end{titlepage}
\hypersetup{pageanchor=true}\pagenumbering{roman}
\tableofcontents\clearpage\pagenumbering{arabic}
\section*{Reading contract}
The words must and required identify release obligations. The dynamic relay architecture is a target for implementation. Earlier deployment evidence keeps its original date. Product requirements, current service behavior, design previews and successful live qualification describe distinct kinds of evidence.

The release uses the product values in docs/product/contract.json (v4.1). Website passes are prepaid for exact durations of 7, 30 and 180 days. Native store terms follow the approved storefront. The lifetime allowance belongs to the account. Relay preference and game-server region are independent.

The engineering specifications share one source build. Django owns identity, commerce and reviewed match observations. Go owns the runtime relay registry, route selection, session admission and relay policy distribution. The routing and client specifications govern data-plane enforcement. The UI/UX specification governs design handoff and real game imagery. The Player Analytics specification defines Home reporting and its evidence requirements.
'''
    if analytics:
        cover = cover.split(r'\section*{Reading contract}', 1)[0]
        cover = cover.replace(r'\vspace{17mm}', r'\vspace{9mm}', 1)
        cover = cover.replace(r'\vspace{12mm}', r'\vspace{8mm}', 1)
        cover = cover.replace(r'\vfill', r'\vspace{4mm}\tableofcontents\vfill', 1)
        cover = cover.replace(
            r'\hypersetup{pageanchor=true}\pagenumbering{roman}' + '\n'
            + r'\tableofcontents\clearpage\pagenumbering{arabic}',
            r'\hypersetup{pageanchor=true}\pagenumbering{arabic}',
        )
        cover += r'''\noindent\textcolor{muted}{\small
Requirements for native Home, Activity and session reports. Measurements in the chart are illustrative.}
'''
    references_break = r'\clearpage' if key.startswith('02-') else r'\Needspace{7\baselineskip}'
    references=f'\n{references_break}\\section{{References}}\nThe project references describe the implementation and operating procedures consulted for this revision. Platform references describe the relevant technical constraints.\n\\begin{{itemize}}\n'
    for ref in refs:
        label,url=SOURCES[ref];references+=r'\item \textbf{['+esc(ref)+']} '+esc(label)+r'. \url{'+url+'}\n'
    references+='\\end{itemize}\n\\end{document}\n'
    return COMMON+cover+body(content, section_pages=analytics)+references

def compile_pdf(tex, build):
    command = ['pdflatex', '-interaction=nonstopmode', '-halt-on-error',
               '-output-directory', str(build), str(tex)]
    for _ in range(2):
        result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if result.returncode:
            raise RuntimeError(result.stdout[-6000:])
    return build / (tex.stem + '.pdf')


def main():
    contract = json.loads((WORKSPACE / 'docs/product/contract.json').read_text())
    assert [(plan['amountMinor'], plan['days']) for plan in contract['plans']] == [
        (14900, 7), (29900, 30), (99900, 180),
    ]
    assert contract['freeSeconds'] == 3600 and contract['maxOptimizedSessions'] == 1
    assert contract['maxDevices'] == 3

    out = WORKSPACE / 'docs/artifacts/pdf/production-v4'
    out.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix='flagg-specs-') as scratch:
        build = Path(scratch)
        compiled = []
        sources = []
        for key, (title, subtitle, refs, content) in DOCS.items():
            tex = ROOT / (key + '.tex')
            tex.write_text(document(key, title, subtitle, refs, content))
            pdf = out / (key + '.pdf')
            shutil.copy2(compile_pdf(tex, build), pdf)
            compiled.append(pdf)
            sources.append(tex)
            print(key, 'built', flush=True)

        master_refs = list(dict.fromkeys(ref for _, _, refs, _ in DOCS.values() for ref in refs))
        master_body = '\n'.join(content for _, _, _, content in DOCS.values())
        master = ROOT.parent / 'main.tex'
        master.write_text(document(
            '03-Master', 'Full Product Engineering',
            'Windows, mobile, Django and Go, routing, website, UI/UX and player analytics',
            master_refs, master_body,
        ))
        master_pdf = out.parent / 'Flagg-Full-Product-Specification.pdf'
        shutil.copy2(compile_pdf(master, build), master_pdf)
    combined = out.parent / f'Flagg-Production-Technical-Specifications-v{SPEC_VERSION}.pdf'
    subprocess.run(['pdfunite', *map(str, compiled), str(combined)], check=True)

    manifest = ROOT / 'manifest.json'
    manifest.write_text(json.dumps({
        'version': SPEC_VERSION,
        'date': SPEC_DATE,
        'productContractVersion': contract['version'],
        'documents': list(DOCS),
        'masterPdf': str(master_pdf.relative_to(WORKSPACE)),
        'combinedPdf': str(combined.relative_to(WORKSPACE)),
        'status': 'target dynamic relay architecture with dated implementation evidence',
    }, indent=2) + '\n')

    archive = WORKSPACE / 'docs/artifacts' / f'Flagg-Technical-Specifications-v{SPEC_VERSION}-TeX-and-PDF.zip'
    package_files = [
        WORKSPACE / 'docs/CURRENT.md', WORKSPACE / 'docs/CHANGELOG.md', WORKSPACE / 'docs/FOUNDATIONS.md',
        WORKSPACE / 'docs/WINDOWS-RELEASE.md', WORKSPACE / 'docs/product/contract.json',
        WORKSPACE / 'docs/CONSISTENCY-AUDIT.md', WORKSPACE / 'docs/product/POSITIONING.md', ROOT / 'README.md', Path(__file__).resolve(), manifest, master,
        *sorted((ROOT / 'sections').glob('*.md')), *sources, master_pdf, combined, *compiled,
    ]
    with ZipFile(archive, 'w', compression=ZIP_DEFLATED) as bundle:
        for path in package_files:
            bundle.write(path, path.relative_to(WORKSPACE))


if __name__ == '__main__':
    main()
