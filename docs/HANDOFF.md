# Guphup production-pivot handoff

Status date: 2026-07-11

## What is real now

- The original Expo MVP is preserved, executable, and isolated under `prototype/expo/`. The abandoned prototype-polish pass is recoverable from local branch `codex/prototype-polish-wip` at commit `661958f`.
- `make local` brings up PostgreSQL 16.4, all SQLx migrations, deterministic seed data, the Rust API, and self-hosted LiveKit 1.9.6 with per-workspace randomized credentials and loopback-only binds.
- The Rust/Axum control plane persists scheduled and spontaneous calls, public/private access, Argon2id access-code hashes, one-use hashed role invites, memberships, audience sessions, bilateral blocks, follows, ratings, reports, ranking inputs, and the advertising boundary.
- LiveKit identities, room names, roles, microphone publication, data publication, subscription, and five-minute token lifetime are derived by the server. Listener tokens cannot publish tracks or data; host/co-host/speaker tokens are restricted to the microphone source.
- LiveKit webhooks are verified with the provider JWT and exact-body SHA-256 digest, stored idempotently by provider event ID, and reconcile participant joins/leaves plus room completion into durable audience sessions and audit events. Verified sessions bind both the participant SID and immutable provider room SID, so a delayed completion from an older room generation cannot close a newly recreated room with the same product name.
- Host end first persists the retryable `ending` state and closes active audience sessions, then disconnects/revokes known participants, deletes the room, and persists `ended`. Repeating end is safe and re-cleans the media room.
- `contracts/openapi.json` is generated from the Rust route/types and checked for drift.
- The SwiftUI iOS client browses authorized calls, creates scheduled or immediate public/private calls, opens a private call by ID plus code/invite, creates one-use listener/speaker/co-host invites, joins LiveKit, gates microphone UI by the server role, handles reconnect state, leaves/ends, follows, rates, reports, and blocks hosts.
- The native Kotlin/Jetpack Compose Android client implements the same foreground vertical slice for Shams's Galaxy: development identity and endpoint settings, public/private discovery and creation, one-use role invites, server-issued LiveKit joins, listener-only enforcement, host microphone permission/control, reconnect state, leave/end, follow, rate, report, and block. The retained ViewModel owns the media room across Activity recreation.
- A read-only sponsorship-value endpoint exposes a versioned CPM estimate from verified listener retention, loyalty, reach, host quality, trust penalties, and available inventory. It is explicitly marked `billable: false` and is not an impression count or settlement record.
- iOS metadata includes microphone purpose, local-network purpose, background audio, strict ATS with local-network allowance, and a modern launch screen. The API URL and local identity persist on-device.

## Verification completed

- Rust format, check, Clippy with warnings denied, and unit tests pass.
- PostgreSQL integration tests apply the real migrations and exercise private discovery denial, enum-backed call creation/start, wrong-code denial, five-failure access lockout, one-use speaker invite consumption/replay denial, membership, signed webhook verification/tamper/replay handling, verified-session rating eligibility, report deduplication, bilateral block enforcement/auditing, sponsorship estimates, RFC 3339 timestamps, and non-plaintext code storage.
- Redocly validates the generated OpenAPI artifact without warnings, and the drift check compares it byte-for-byte with the backend exporter.
- `scripts/media-smoke.py` connects real LiveKit RTC participants using tokens returned by the Rust API. It proves host synthetic microphone frames arrive at the listener, RoomService confirms the listener has no publish/data/source permission, a real signed LiveKit webhook verifies the session and closes it after an abrupt listener disconnect, rejoin works, private-code denial/acceptance works, a fresh-token provider connectivity control succeeds, host end deletes the media room, the API refuses a new grant after end, repeated end is safe, and PostgreSQL records `ended`.
- The Swift target builds for both a generic iOS device and iOS Simulator with signing disabled. Five XCTest cases pass on iOS 26.5.
- The app was launched and clicked through in an iPhone 17 Pro simulator. Visual QA caught and fixed legacy letterboxing; the current build uses the full modern display and the home, detail, private-access, and live-room states render correctly. A separate LAN-path run used `http://192.168.68.72:8080` plus `ws://192.168.68.72:7880` in the real Swift client, created an immediate call, reached `Connected`, and ended cleanly without a provider-error alert.
- A signed build was installed and launched on Sharif's physical iPhone 17 Pro running iOS 26.6. Developer Mode, automatic device registration, the Apple Development certificate, and the managed provisioning profile are working. The device build embeds `http://192.168.68.72:8080`; a fresh device launch increased the API request counter from 64 to 67, proving the physical app reached the LAN control plane.
- The preserved Expo reference still passes TypeScript, web export, and Expo Doctor from `prototype/expo/`.
- The Android project pins Gradle 9.4.1, AGP 9.2.0, Kotlin 2.3.21, Compose BOM `2026.06.00`, SDK 36 and LiveKit Android 2.25.3. Ten JVM tests pass, Android lint passes, debug and minified release APKs assemble, and the LAN-configured debug APK verifies under APK Signature Scheme v2 with min SDK 26/target SDK 36. The merged audio-only manifest contains microphone/network/audio-routing permissions but strips LiveKit's unused camera and media-projection declarations.
- The signed debug APK installed and launched on an Android 16/Pixel 8 emulator against `http://192.168.68.72:8080`. Visual QA exercised home, call creation, quality detail, host join, the just-in-time microphone prompt, and a real LiveKit `Connected` host room. Enabling emulated microphone capture exposed an Android Emulator 36.6.11 QEMU/gfxstream hang and host-process SIGSEGV under both hardware and software rendering; no AndroidRuntime app crash was observed. Real microphone publication remains a physical-Galaxy gate.
- `make galaxy-preflight` now starts/verifies the LAN stack, runs Android unit tests and lint, assembles and verifies the signed LAN APK, and writes `dist/Guphup-Shams.apk` before the phone is connected. `make galaxy-install` and the double-clickable `Install Guphup on Galaxy.command` then wait for one authorized physical device, reject emulators/incompatible devices, install and launch Guphup, prove seeded API data is visible, inspect logs for a crash/ANR, and verify microphone permission was not changed. The no-device failure path and a simulated physical Samsung success path pass; the real Galaxy run remains pending.
- The iOS and Android home surfaces now share the same restrained information architecture: two primary actions (`View` and `Host`), a seven-day schedule selector, day-filtered scheduled calls with live calls kept visible, and compact call cards. Private-code access, development identity, refresh, settings, rankings, trust actions, and advertiser information remain available without competing with the primary actions. Both native renderings were checked at phone size; Host navigation and the Android calendar filter were exercised after the redesign.

## What is intentionally not production-ready

- Authentication is a local-only `X-Guphup-Dev-User` boundary. Configuration refuses to enable it in staging/production, but a real Apple/OIDC session verifier and token lifecycle are not implemented. Do not expose this API publicly yet.
- The exercised media service is local LiveKit, not LiveKit Cloud. Cloud credentials and a Cloud device run are still required before calling the beta production-quality.
- Signed LiveKit webhook reconciliation is implemented and locally proven, but delivery is still at-least-once/best-effort: a production deployment needs reconciliation-lag monitoring and a periodic RoomService repair job for provider events that never arrive. No advertising play is created from these sessions today, so none is billable.
- LiveKit Cloud token revocation is implemented at host end with the documented Unix-seconds cutoff. Self-hosted LiveKit cannot invalidate an already signed JWT: local smoke records that limitation, uses five-minute grants, refuses all new grants after end, and re-cleans a recreated room on an idempotent end retry. The Cloud smoke must run with `GUPHUP_SMOKE_EXPECT_TOKEN_REVOCATION=1` before beta.
- LiveKit SDK automatic reconnection state is surfaced, and disconnect/rejoin is exercised, but a forced network-transition test on two physical phones has not run.
- The Android slice is foreground-first. Background hosting/listening, Samsung battery-management behavior, Bluetooth/headset routing, interruptions and process-recreation behavior still require a Galaxy device run.
- Ranking v1 is deterministic and transparent, but it is an initial online calculation. Provider verification, fraud scores, trustworthy provider events, offline snapshots, minimum sample disclosures, and operations review are incomplete.
- Reports persist and bilateral blocks are enforced across discovery, direct fetch, join, follow, active audience-session closure, and best-effort LiveKit removal with durable audits. There is still no moderation console, escalation workflow, or on-call runbook.
- Advertising has a read-only, versioned sponsorship-value API and inventory-aware estimate. There is no advertiser campaign UI, verified-play ingestion, auction, billing, payout, or claim that current audience counts are chargeable.
- The EC2/ALB/RDS document is a non-provisioning reference. Nothing has been deployed and no cloud cost has been incurred.
- The preserved Expo reference reports 10 moderate `uuid`/`xcode` advisories through Expo's tooling dependency chain. There is no high/critical finding; the offered `npm audit fix --force` would make a breaking downgrade to Expo 46, so the archival reference was not destructively rewritten. The native Swift and Kotlin clients do not ship that dependency tree.

## Physical mobile status and second-device path

Guphup is installed and running on the connected iPhone 17 Pro. Xcode team selection, Developer Mode, device registration, certificate creation, signing, installation, launch, and LAN API reachability are complete. The Android SDK, guarded installer, and Galaxy-ready APK are complete, but no Android device is currently visible to `adb`, so its physical install and the two-phone audio milestone are not complete.

1. Before connecting the phone, run `make galaxy-preflight`. On the Galaxy, enable Developer options by tapping Build number seven times and enable USB debugging.
2. Put both phones and the Mac on the same LAN. The Mac address observed during this handoff was `192.168.68.72`; refresh it with `ipconfig getifaddr en0` if the network changes.
3. Keep `.env` configured with `API_BIND_ADDRESS=0.0.0.0`, `LIVEKIT_BIND_ADDRESS=0.0.0.0`, `LIVEKIT_NODE_IP=<mac-lan-ip>`, `LIVEKIT_URL=ws://<mac-lan-ip>:7880`, and `GUPHUP_PUBLIC_BASE_URL=http://<mac-lan-ip>:8080`, then run `make local`.
4. Double-click `Install Guphup on Galaxy.command` (or run `make galaxy-install`), connect and unlock the Galaxy when prompted, then accept this Mac's RSA fingerprint. The installer reports when it is safe to unplug. Build iOS with `GUPHUP_API_BASE_URL=http://<mac-lan-ip>:8080`; both clients persist an endpoint override in settings.
5. Select Host Alice on one device and Listener Bob on the other, then test both iPhone-host/Galaxy-listener and Galaxy-host/iPhone-listener directions. For a private smoke, Alice shares the displayed call ID plus access code or one-use invite.

Local HTTP/WS is deliberately limited to same-LAN development. A production-quality device test should instead use an approved HTTPS API endpoint and LiveKit Cloud `wss://` credentials.

## Commands

```bash
make local
make check
make ios-check
make android-check
make galaxy-preflight
make galaxy-install
make media-smoke
```

Stop local containers with `make infra-down`. No command in this repository provisions AWS or purchases a service.

## Next implementation gates

1. Authorize Shams's Galaxy over USB, install the LAN-configured debug APK, and run iPhone/Galaxy host-listener audio in both directions.
2. Add real Apple/OIDC authentication and authorization tests; only then expose a staging endpoint.
3. Configure LiveKit Cloud, run the provider token-revocation assertion, and add webhook delivery-lag monitoring plus a periodic RoomService reconciliation repair job.
4. Run microphone, speaker, Bluetooth/headset, background, interruption, route-change, forced reconnect, private invite, block-ejection, and host-end tests across both physical phones.
5. Add a moderation operator queue, escalation policy, and abuse-response runbook before inviting untrusted users.
6. Add CI, immutable image publishing, approved AWS infrastructure, backups/restore testing, alerting, and rollback; obtain explicit approval before creating any cloud resource.
