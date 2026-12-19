# Onboard a game for relay routing

Use this workflow to turn publisher data or controlled matches into evidence
for a game, platform and game-server region. The Bengaluru relay can be assessed
for both India and Singapore game servers. The relay location is a separate choice.

## Queue and collect

From the repository root, list qualification work for one game-server region.

```sh
python3 routing/tools/game-relay-onboarding.py queue --region in
python3 routing/tools/game-relay-onboarding.py queue --region sg
```

The queue reads every game and platform from the routing catalog. It marks the
four titles with configured Valve SDR profiles and gives each remaining
game-platform-region combination its own proposed profile ID. Refresh the
publisher evidence for Valve profiles using
`python3 routing/tools/steam-relay-candidates.py`. The Valve POP records describe
where packets enter Valve's network. Match assignment and in-game performance
still need verification.

For a capture-based title, use a dedicated QA device and an authorized match.
Keep a separate recording for each match. Record the start time with timezone,
the device IPv4 address, and the start and end seconds for the lobby and actual
match. Export Windows event 5156 for each capture using the verified game's
executable filename. The export reads the existing Security log and keeps the
six connection fields required by the analyzer. On Android use a QA VPN
restricted to the game or an isolated device. On iOS use an isolated QA device
and a paired Mac. See [capture methods](match-destinations.md). [Microsoft event export](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.diagnostics/get-winevent) · [TShark field export](https://www.wireshark.org/docs/man-pages/tshark.html)

```sh
python3 routing/tools/game-relay-onboarding.py init ./valorant-qa.json \
  --game valorant --platform windows --region in \
  --process VALORANT-Win64-Shipping.exe

python3 routing/tools/game-relay-onboarding.py add-match ./valorant-qa.json "$PCAP" \
  --id "$MATCH_ID" --device-ip "$QA_DEVICE_IPV4" --captured-at "$CAPTURE_STARTED_AT" \
  --lobby "$LOBBY_START" "$LOBBY_END" --gameplay "$MATCH_START" "$MATCH_END" \
  --audit "$WINDOWS_MATCH_AUDIT"
```

For Windows, generate the XML with
`routing/tools/export-windows-match-audit.ps1` using
`-ProcessName`, `-DeviceIp`, `-Start`, `-End` and `-Output`. Include the
connection setup in the audit window. Run `add-match` for at least two distinct
recordings. PCAP and PCAPNG require TShark. The tool also accepts the seven-field
TSV described in the capture guide. Keep raw recordings and local metadata on
the QA machine.

```sh
python3 routing/tools/game-relay-onboarding.py report ./valorant-qa.json > candidate-report.json
python3 backend/manage.py match_destinations import candidate-report.json
```

The report contains exact remote addresses, protocols, ports and match counts.
It excludes sustained lobby flows and marks common service ports for review.
Investigate rotating or shared destinations with the matching publisher evidence
and controlled relay tests before selecting them.

## Review and prepare the canary

Use the imported capture and endpoint IDs. Record the evidence for any selected
endpoint and retain the publisher or server-owner authorization and comparable
probe target in the draft.

```sh
python3 backend/manage.py match_destinations approve "$CAPTURE_ID" \
  --profile valorant-windows-in --endpoint "$REVIEWED_ENDPOINT_ID" \
  --evidence "$QUALIFICATION_EVIDENCE_REF"

python3 backend/manage.py match_destinations draft valorant-windows-in \
  --policy "$CURRENT_POLICY" --feed-config "$CURRENT_FEED" \
  --output ./valorant-relay-draft --policy-revision "$NEW_POLICY_REVISION" \
  --comparable-target "$AUTHORIZED_PROBE_ID" --authorization "$AUTHORIZATION_REF"

relay-dataplane -policy ./valorant-relay-draft/policy.json \
  -feed-config ./valorant-relay-draft/feed.json check-policy
```

Repeat `--endpoint` to select up to 32 exact destinations using the same
protocol. By default, the new feed rule allows only the reviewed addresses as
IPv4 /32s. To allow publisher address rotation, supply independently verified
`--network` values up to /24. The collector still publishes only reviewed exact
endpoints. Supply the current feed configuration on an existing relay so its
publisher sources carry over.

The draft contains the proposed policy, feed configuration, unsigned canary
approval record and evidence receipt. The policy hash is calculated from the
files' exact bytes. Review expires with the source evidence. Sign and deploy
the policy and approval through the existing [release process](game-routing.md).
Changing a relay policy changes its hash, so rebind its other approvals to the
new reviewed policy before a cutover. Use a native QA match to verify forwarding,
isolation and route quality before promoting the canary to public.
