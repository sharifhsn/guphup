# Phased implementation

## Phase 0 — preserved product reference

Acceptance:

- Exact repository and Graphify audit is recorded.
- Original Expo application runs from `prototype/expo`.
- Prototype polish experiments remain recoverable on a local branch.
- Production claims explicitly distinguish real integrations from fixtures.

## Phase 1 — control-plane foundation

Deliver:

- Axum/Tokio service with validated environment, structured tracing, request IDs, liveness/readiness and graceful shutdown.
- PostgreSQL migrations for identity, calls/access, social quality, safety, measurement, advertising boundary and audit events.
- Development identity boundary that is impossible to enable in production configuration.
- Public/private call lifecycle, invite/access checks, host/co-host/listener roles and short-lived LiveKit token issuance.
- Generated OpenAPI 3.1 artifact and drift check.
- Versioned deterministic ranking with tests.

Exit gate: backend tests pass against a real migrated PostgreSQL instance; an unauthorized user cannot discover or join a private call; generated OpenAPI matches the committed contract.

## Phase 2 — native mobile listening and hosting loop

Deliver:

- Native SwiftUI app with development identity, public discovery, details and public/private call creation.
- Join-grant request followed by direct LiveKit connection.
- Listener subscription, host microphone publication, mute, participant/connection state, leave and host end.
- Background audio entitlement, microphone purpose string, interruption and route-change handling.
- Clear error states for expired grants, denied mic access, offline API, LiveKit disconnect and revoked access.
- Native Kotlin/Jetpack Compose app using the same OpenAPI control plane and server-issued LiveKit roles, with public/private discovery and creation, invitations, listener/host media behavior, follows, ratings, reports, and bilateral blocks.
- Debug-only same-LAN endpoint configuration for a physical Galaxy; no client derives its own room identity or publication role.

Exit gate: generic iOS and Android builds succeed; with signing/device authorization and LiveKit credentials, two distinct physical phones exchange audio with correct publish permissions and recover from a forced reconnect.

## Phase 3 — trustworthy social and safety loop

Deliver follows, ratings, would-return signal, reports, moderation queue/audit, block enforcement, verified audience-session reconciliation and ranking snapshots. Bilateral block enforcement and signed webhook reconciliation are now implemented; the operator queue, repair sweep, broader audits, and offline snapshots remain. Do not promote unverified client counters into ranking inputs.

Exit gate: ranking results are reproducible from persisted inputs and moderation/access decisions are auditable.

## Phase 4 — beta operations

Deliver EC2/ALB/RDS deployment automation, secret injection, migration job, dashboards/alerts, backups/restore exercise and operator runbooks. LiveKit Cloud remains separate. This phase requires explicit approval before any AWS or paid-service action.

## Deferred clients and monetization

Responsive PWA, Tauri desktop clients, recordings, real campaign billing, auctions and payouts are explicitly deferred. Their contracts are modeled so they do not force a call/measurement rewrite, but they do not block the physical mobile audio milestone.

## Required external inputs

- LiveKit Cloud URL, API key and API secret for a production-quality device test.
- Apple developer team/signing access for the iPhone and USB-debug authorization for the Galaxy physical smoke test.
- An API endpoint and LiveKit node reachable by both phones; same-LAN HTTP/WS is development-only and a public beta requires HTTPS/WSS.
- Explicit approval before provisioning AWS, purchasing services, registering domains or submitting builds.
