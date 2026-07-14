# Guphub

Guphub is an audio-only live network: hosts schedule or start public/private
conversations, invited speakers can talk, listeners discover trusted hosts, and
most participants remain listen-only. The working vertical slice uses native
iOS and Android clients, a Rust/Axum control plane, PostgreSQL, and self-hosted
LiveKit.

## Quick start

Prerequisites are Docker Desktop or OrbStack, Rust, `uv`, OpenSSL, and Make.
On a fresh clone:

```bash
make doctor
make local
curl --fail http://127.0.0.1:8080/health/ready
```

`make local` creates an ignored `.env`, generates random local media
credentials, starts PostgreSQL and LiveKit, applies migrations, seeds Host Alice
and Listener Bob, and starts the API.

Open this folder in Codex and use the following first prompt:

> Read AGENTS.md and docs/GETTING_STARTED.md. Run make doctor, then bring up and
> verify the local stack without changing production or cloud resources.

See [Getting started with Codex and mobile clients](docs/GETTING_STARTED.md) for
complete setup, simulator, physical-phone, and two-way-audio instructions.

### Windows + Android

For a Windows contributor iterating on a physical Android phone, install Docker
Desktop, Android Studio (including Platform Tools), Git, and Codex. Then use
PowerShell from the repository root:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\scripts\init-env.ps1
.\scripts\android-device-install.ps1
```

The installer starts a LAN-reachable local stack, builds the debug app against
it, installs it on one USB-debugged phone, and launches it. After an edit,
rerun the second command. [Windows Android instructions](docs/GETTING_STARTED.md#windows--android-phone-iteration)
cover the one-time phone and firewall setup.

## Repository map

- `backend/` — Rust/Axum API, SQLx migrations, authorization, ranking,
  sponsorship estimates, and LiveKit grants/webhooks
- `clients/ios/` — native SwiftUI client
- `clients/android/` — native Kotlin/Jetpack Compose client
- `contracts/` — generated OpenAPI contract checked against the backend
- `infrastructure/` — local Compose and optional AWS staging reference
- `docs/` — architecture, threat model, project status, and onboarding
- `prototype/expo/` — preserved original UX/product reference; not the active
  production client

## Common commands

```bash
make doctor                    # verify workstation prerequisites
make local                     # run the complete local stack
make local-lan                 # expose local services to physical phones
make check                     # Rust, database, Clippy, and OpenAPI checks
make media-smoke               # real synthetic audio through local LiveKit
make ios-check                 # unsigned generic iOS compile
make android-check             # Android tests, lint, and APK assembly
make android-device-preflight  # prepare a physical-phone APK
make android-device-install    # install on one authorized Android phone
make verify                    # all feasible local/native gates
make infra-down                # stop local containers
```

The archived Expo reference remains independently runnable:

```bash
cd prototype/expo
npm ci
npm run web
```

## Verified product behavior

- Immediate and scheduled public/private calls
- One-use listener, speaker, and co-host invitations
- Server-enforced listener subscribe-only media grants
- Native iOS and Android microphone/reconnect flows
- Signed LiveKit webhook reconciliation into durable audience sessions
- Follow, rating, report, and bilateral block enforcement
- Deterministic host-quality ranking
- Transparent, non-billable sponsorship-value estimates
- Real two-participant synthetic-audio smoke testing

## Development identities

- Host Alice: `11111111-1111-4111-8111-111111111111`
- Listener Bob: `22222222-2222-4222-8222-222222222222`
- Seeded private access code: `guphub-local`

These are local/trusted-test fixtures, not real authentication.

## Production boundary

This repository is publishable source code, not a production service. The
current `X-Guphub-Dev-User` identity mechanism must be replaced with real
Apple/OIDC authentication before exposing an API to untrusted users. Store
distribution, abuse operations, production persistence/backups, verified ad
plays, billing, and settlement are not complete.

Optional AWS templates create billable resources and intentionally describe a
single-instance trusted-test environment, not the production topology. They
must never be deployed without explicit authorization and review.

Read [project status](docs/HANDOFF.md), [architecture](docs/ARCHITECTURE.md),
[threat model](docs/THREAT_MODEL.md), and
[AWS deployment boundaries](infrastructure/aws/README.md) before widening the
deployment or security scope.
