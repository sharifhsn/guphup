# Guphub repository guidance

## Product intent

Guphub is an audio-only live network. Hosts schedule or start public/private
calls, authorized speakers publish microphone audio, and listeners are
subscribe-only. Host quality, loyalty, verified attention, moderation, and a
non-billable sponsorship estimate live in the Rust control plane.

## Start here

1. Run `git status --short` before editing; preserve unrelated local work.
2. Run `make doctor` to check the workstation.
3. Run `make local` for PostgreSQL, migrations, seed data, LiveKit, and the API.
4. Read `docs/GETTING_STARTED.md` for mobile and two-phone instructions.

The original Expo prototype under `prototype/expo/` is an archived product
reference. New product work belongs in the native clients and Rust backend
unless the task explicitly targets the prototype.

## Architecture invariants

- PostgreSQL is authoritative for product, authorization, moderation, and
  measured audience state.
- The backend alone grants media room, identity, and role. Clients must never
  make listeners publish-capable or derive media authorization locally.
- Listener tokens remain subscribe-only. Speaker, co-host, and host tokens may
  publish microphone audio only.
- Private access codes and one-use invites must not be logged or stored in
  plaintext.
- Advertising estimates are informational and `billable: false` until verified
  play, billing, settlement, and fraud controls exist.
- Keep iOS and Android behavior aligned for shared product flows.

## Security boundaries

- `.env` is local and ignored. Commit only `.env.example` placeholders.
- Never commit signing material, provisioning profiles, APK/IPA artifacts,
  access tokens, AWS credentials, database dumps, or LiveKit secrets.
- `X-Guphub-Dev-User` and the seeded Alice/Bob identities are local/trusted-test
  scaffolding, not authentication. Do not describe an internet-facing build as
  production-ready until real identity verification is implemented.
- AWS templates are optional staging references and create billable resources.
  Never deploy or delete cloud resources without explicit user authorization.

## Validation

Use the narrowest relevant gate, then run the broader gate for cross-cutting
changes:

- Rust/API/contracts/database: `make check`
- Real local media path: `make media-smoke`
- iOS: `make ios-check`
- Android: `make android-check`
- Everything feasible on the current machine: `make verify`

When code changes and `graphify-out/graph.json` already exists, run
`graphify update .` after validation when reasonably scoped. `graphify-out/` is
local-only and must not be committed.

## Handoff expectations

Report what changed, which commands passed, and any physical-device or external
account gate that remains. Do not claim microphone, Bluetooth, background,
store-distribution, or two-phone behavior without exercising that exact path.
