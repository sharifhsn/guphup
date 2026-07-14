# Guphub project status

Status date: 2026-07-13

## Working vertical slice

- `make local` starts PostgreSQL 16, applies all SQLx migrations, seeds local
  users/calls, starts the Rust/Axum API, and runs self-hosted LiveKit with
  generated local credentials.
- Native SwiftUI and Kotlin/Compose clients support public/private discovery,
  immediate and scheduled calls, one-use role invitations, server-issued media
  roles, microphone controls, reconnect state, leave/end, follows, ratings,
  reports, and bilateral blocks.
- Listener media grants cannot publish tracks or data. Host, co-host, and
  speaker grants are restricted to microphone audio.
- Signed LiveKit webhooks are verified, stored idempotently, and reconcile
  provider joins/leaves into durable audience sessions.
- Host end is retryable and idempotent across product state and media-room
  cleanup.
- Ranking and sponsorship-value calculations are deterministic and tested. The
  sponsorship response is explicitly non-billable.
- The OpenAPI contract is generated from Rust types and checked byte-for-byte.

## Verified checks

- Rust format, Clippy with warnings denied, unit tests, and PostgreSQL
  integration tests
- OpenAPI drift and Redocly validation
- Real two-participant synthetic audio, reconnect, permissions, private access,
  block ejection, signed webhook reconciliation, and host-end media smoke
- Generic iOS device and simulator compilation
- Android unit tests, lint, debug assembly, release minification, and APK
  signature verification
- Native iOS and Android rendering of the shared View/Host calendar-first UI
- Physical iPhone and Android installation against a trusted HTTPS staging
  endpoint

These checks prove the exercised paths only. Bluetooth/headset behavior,
background operation, interruption handling, network handoff, and sustained
two-way physical-device audio still require explicit device QA before release.

## Deliberately incomplete

- Authentication is still a development UUID header. Real Apple/OIDC identity,
  session expiry/revocation, and account recovery are not implemented.
- Self-hosted LiveKit cannot revoke an already issued JWT. Grants are short
  lived and the API refuses new grants after a call ends, but production token
  revocation still needs a capable provider or a different media design.
- There is no moderation console, abuse escalation workflow, or on-call runbook.
- Advertising has no verified-play ingestion, campaign auction, billing,
  settlement, or payout implementation.
- Store signing, listings, privacy disclosures, and review are not complete.
- The included AWS template is a single-instance trusted-test reference with an
  on-instance PostgreSQL volume. It is not highly available and has no automated
  database backup/restore workflow.

## Next gates

1. Run the two-phone checklist in `docs/GETTING_STARTED.md` in both host/device
   directions and record microphone, speaker, Bluetooth, interruption,
   background, and Wi-Fi/cellular-transition results.
2. Implement real identity verification before inviting untrusted users or
   publishing an internet endpoint.
3. Add moderation operations and durable abuse-response procedures.
4. Choose the long-term media plane: retain LiveKit or prototype the proposed
   Rust/iroh/Opus relay behind a provider boundary and benchmark it first.
5. Move production persistence to backed-up RDS, add multi-instance API
   deployment, monitoring, alerting, and a tested rollback plan.
6. Complete App Store and Play distribution requirements only after the above
   security and operational gates.

## Commands

```bash
make doctor
make local
make check
make media-smoke
make ios-check
make android-check
make android-device-preflight
make android-device-install
```

Stop local services with `make infra-down`. Cloud deployment is optional,
billable, and always requires explicit authorization.
