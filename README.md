# Guphup

Guphup is an iPhone-first, audio-only live network with native iOS and Android clients: hosts start public or invite-only conversations, listeners discover and follow trusted hosts, and most participants remain listen-only. The first production milestone is a real two-person LiveKit audio path backed by a Rust control plane and PostgreSQL—not superficial platform scaffolding.

## Repository map

- `prototype/expo/` — preserved executable UX/product reference from the original MVP
- `backend/` — Rust/Axum control plane, PostgreSQL migrations, authorization, ranking and LiveKit token issuance
- `clients/ios/` — native SwiftUI iPhone client
- `clients/android/` — native Kotlin/Jetpack Compose client for Galaxy and other Android phones
- `contracts/` — generated OpenAPI contract checked against the backend
- `infrastructure/` — local Compose and an EC2/ALB-oriented deployment reference; nothing is deployed automatically
- `docs/` — audit, architecture, implementation plan, security model and handoff

## Local development

Prerequisites: Docker Desktop (or OrbStack) and Rust 1.96+. iOS development additionally needs Xcode 26+, XcodeGen, and an installed iOS Simulator runtime. Android development needs an accepted Android SDK installation with platform 36 and build tools 36.1.0. The local defaults contain development-only credentials and must never be reused outside local development.

```bash
make local
```

That one command creates `.env`, starts PostgreSQL, runs all migrations, seeds Host Alice and Listener Bob, starts local LiveKit, and starts the API. Then generate/open the native project:

```bash
make ios-project
open clients/ios/Guphup.xcodeproj
```

Build and verify the native Android client with:

```bash
make android-check
```

Prepare everything before Shams's Galaxy is connected:

```bash
make galaxy-preflight
```

Then double-click `Install Guphup on Galaxy.command`, or run `make galaxy-install`. The installer auto-detects the Mac's LAN address, builds and verifies the signed APK, waits for one authorized physical phone, installs and launches Guphup, proves seeded calls loaded from the API, checks for crashes, and confirms it did not silently grant microphone permission. It also creates `dist/Guphup-Shams.apk`. See [the Android device instructions](clients/android/README.md) for the one-time USB-debugging setup.

Run the backend, contract and database checks with:

```bash
make check
```

Exercise two real API-issued LiveKit participants, synthetic microphone audio, RoomService-confirmed listener publish denial, signed webhook reconciliation, abrupt listener disconnect, reconnect, private access, provider connectivity control, room deletion, ended-call rejoin denial, and persisted end state with:

```bash
make media-smoke
```

The local smoke output deliberately reports `ended_token_replay_rejected_by_provider: false`: token revocation is a LiveKit Cloud feature, not a self-hosted LiveKit capability. Local grants expire after five minutes, the API never mints a new grant for an ended call, and a repeated host-end request cleans up any locally recreated room. Set `GUPHUP_SMOKE_EXPECT_TOKEN_REVOCATION=1` when running the same smoke against LiveKit Cloud so provider replay becomes a hard assertion.

Local identities:

- Host Alice: `11111111-1111-4111-8111-111111111111`
- Listener Bob: `22222222-2222-4222-8222-222222222222`
- Seeded private access code: `guphup-local`

The Expo reference remains runnable independently:

```bash
cd prototype/expo
npm ci
npm run web
```

## Production boundaries

PostgreSQL is authoritative for users, calls, access, moderation and measured events. LiveKit is the media plane; the backend alone issues short-lived, room-scoped tokens and verifies signed provider webhooks. Redis is optional and non-authoritative. The read-only sponsorship-value API is a transparent, non-billable estimate from verified audience history; advertising plays, billing, and settlement remain deferred. The committed authentication implementation is deliberately local-only; do not expose it to the internet before replacing the development identity header with a real identity provider.

See [current handoff and phone install](docs/HANDOFF.md), [Architecture](docs/ARCHITECTURE.md), [Phased implementation](docs/PHASED_IMPLEMENTATION.md), [Prototype audit](docs/PROTOTYPE_AUDIT.md), [Threat model](docs/THREAT_MODEL.md), and [primary references](docs/REFERENCES.md).
