# Guphup production-pivot handoff

Status date: 2026-07-11

## What is real now

- The original Expo MVP is preserved, executable, and isolated under `prototype/expo/`. The abandoned prototype-polish pass is recoverable from local branch `codex/prototype-polish-wip` at commit `661958f`.
- `make local` brings up PostgreSQL 16.4, all SQLx migrations, deterministic seed data, the Rust API, and self-hosted LiveKit 1.9.6 with per-workspace randomized credentials and loopback-only binds.
- The Rust/Axum control plane persists scheduled and spontaneous calls, public/private access, Argon2id access-code hashes, one-use hashed role invites, memberships, audience sessions, follows, ratings, reports, ranking inputs, and the advertising boundary.
- LiveKit identities, room names, roles, microphone publication, data publication, subscription, and five-minute token lifetime are derived by the server. Listener tokens cannot publish tracks or data; host/co-host/speaker tokens are restricted to the microphone source.
- Host end first persists the retryable `ending` state and closes active audience sessions, then disconnects/revokes known participants, deletes the room, and persists `ended`. Repeating end is safe and re-cleans the media room.
- `contracts/openapi.json` is generated from the Rust route/types and checked for drift.
- The SwiftUI iOS client browses authorized calls, creates scheduled or immediate public/private calls, opens a private call by ID plus code/invite, creates one-use listener/speaker/co-host invites, joins LiveKit, gates microphone UI by the server role, handles reconnect state, leaves/ends, follows, rates, and reports.
- iOS metadata includes microphone purpose, local-network purpose, background audio, strict ATS with local-network allowance, and a modern launch screen. The API URL and local identity persist on-device.

## Verification completed

- Rust format, check, Clippy with warnings denied, and unit tests pass.
- PostgreSQL integration tests apply the real migrations and exercise private discovery denial, enum-backed call creation/start, wrong-code denial, five-failure access lockout, one-use speaker invite consumption/replay denial, membership, verified-session rating eligibility, report deduplication, RFC 3339 timestamps, and non-plaintext code storage.
- Redocly validates the generated OpenAPI artifact without warnings, and the drift check compares it byte-for-byte with the backend exporter.
- `scripts/media-smoke.py` connects real LiveKit RTC participants using tokens returned by the Rust API. It proves host synthetic microphone frames arrive at the listener, RoomService confirms the listener has no publish/data/source permission, explicit disconnect/rejoin works, private-code denial/acceptance works, a fresh-token provider connectivity control succeeds, host end deletes the media room, the API refuses a new grant after end, repeated end is safe, and PostgreSQL records `ended`.
- The Swift target builds for both a generic iOS device and iOS Simulator with signing disabled. Four XCTest cases pass on iOS 26.5.
- The app was launched and clicked through in an iPhone 17 Pro simulator. Visual QA caught and fixed legacy letterboxing; the current build uses the full modern display and the home, detail, private-access, and live-room states render correctly. A separate LAN-path run used `http://192.168.68.72:8080` plus `ws://192.168.68.72:7880` in the real Swift client, created an immediate call, reached `Connected`, and ended cleanly without a provider-error alert.
- The preserved Expo reference still passes TypeScript, web export, and Expo Doctor from `prototype/expo/`.

## What is intentionally not production-ready

- Authentication is a local-only `X-Guphup-Dev-User` boundary. Configuration refuses to enable it in staging/production, but a real Apple/OIDC session verifier and token lifecycle are not implemented. Do not expose this API publicly yet.
- The exercised media service is local LiveKit, not LiveKit Cloud. Cloud credentials and a Cloud device run are still required before calling the beta production-quality.
- LiveKit webhook reconciliation is not implemented. Normal client leave, explicit rejoin, and host end persist correctly; abrupt client death can leave a provider-confirmed audience session active and overstate its duration until a later leave/end or future reconciliation job. No advertising play is created from these sessions today, so none is billable.
- LiveKit Cloud token revocation is implemented at host end with the documented Unix-seconds cutoff. Self-hosted LiveKit cannot invalidate an already signed JWT: local smoke records that limitation, uses five-minute grants, refuses all new grants after end, and re-cleans a recreated room on an idempotent end retry. The Cloud smoke must run with `GUPHUP_SMOKE_EXPECT_TOKEN_REVOCATION=1` before beta.
- LiveKit SDK automatic reconnection state is surfaced, and disconnect/rejoin is exercised, but a forced network-transition test on two physical phones has not run.
- Ranking v1 is deterministic and transparent, but it is an initial online calculation. Provider verification, fraud scores, trustworthy provider events, offline snapshots, minimum sample disclosures, and operations review are incomplete.
- Reports and moderation/audit schemas exist, and reporting persists, but there is no moderation console, block enforcement, escalation workflow, or on-call runbook yet.
- Advertising is schema-only. There is no advertiser API/UI, auction, billing, payout, or claim that current audience counts are chargeable.
- The EC2/ALB/RDS document is a non-provisioning reference. Nothing has been deployed and no cloud cost has been incurred.
- The preserved Expo reference reports 10 moderate `uuid`/`xcode` advisories through Expo's tooling dependency chain. There is no high/critical finding; the offered `npm audit fix --force` would make a breaking downgrade to Expo 46, so the archival reference was not destructively rewritten. The native Swift client does not ship that dependency tree.

## Shortest path onto Sharif's iPhone

Current workstation evidence: Xcode sees `Sharif's iPhone` (iPhone 14 Pro) but reports it unavailable, and the login keychain has zero valid code-signing identities. Those are the remaining mechanical blockers to installing this build.

1. Connect and unlock the iPhone, trust this Mac, enable Developer Mode if Xcode requests it, and wait until `xcrun devicectl list devices` reports the phone as available.
2. In Xcode, add the Apple ID under Accounts and select a development team for target `Guphup`. Xcode can then create the development signing assets; no signing identity is currently installed.
3. Put the phone and Mac on the same LAN. The Mac address observed during this handoff was `192.168.68.72`; refresh it with `ipconfig getifaddr en0` if the network changes.
4. Run `bash scripts/init-env.sh`, then in `.env` set `API_BIND_ADDRESS=0.0.0.0`, `LIVEKIT_BIND_ADDRESS=0.0.0.0`, `LIVEKIT_NODE_IP=<mac-lan-ip>`, `LIVEKIT_URL=ws://<mac-lan-ip>:7880`, and `GUPHUP_PUBLIC_BASE_URL=http://<mac-lan-ip>:8080`. Run `make local`. The explicit bind changes opt into trusted-LAN exposure; defaults are loopback-only, and the script generates per-workspace LiveKit credentials. Compose uses its own internal service address while returning the LAN URL to the phone.
5. Run `make ios-project`, open `clients/ios/Guphup.xcodeproj`, choose the connected iPhone, and press Run.
6. In the app's gear menu, set the API URL to `http://<mac-lan-ip>:8080`. The setting persists. Select Host Alice on one device and Listener Bob on the other.
7. For a private smoke, Alice creates the call and shares its displayed call ID plus access code or one-use invite. Bob uses the unlocked-padlock button to enter them.

Local HTTP/WS is deliberately limited to same-LAN development. A production-quality device test should instead use an approved HTTPS API endpoint and LiveKit Cloud `wss://` credentials.

## Commands

```bash
make local
make check
make ios-check
make media-smoke
```

Stop local containers with `make infra-down`. No command in this repository provisions AWS or purchases a service.

## Next implementation gates

1. Add real Apple/OIDC authentication and authorization tests; only then expose a staging endpoint.
2. Configure LiveKit Cloud, run the provider token-revocation assertion, and add provider-signed webhook reconciliation for disconnect and room-finished events with idempotent audience verification.
3. Install on two provisioned iPhones and run microphone, speaker, Bluetooth/headset, background, interruption, route-change, forced reconnect, private invite, and host-end tests.
4. Add moderation/block enforcement and an operator queue before inviting untrusted users.
5. Add CI, immutable image publishing, approved AWS infrastructure, backups/restore testing, alerting, and rollback; obtain explicit approval before creating any cloud resource.
