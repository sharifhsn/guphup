# Production architecture

## Outcome and constraints

The first meaningful milestone is two authenticated iPhones exchanging real audio in one public or invite-only call, with server-authorized host/listener permissions, reconnection, durable call state and an explicit end operation. iOS is first. Android, web and desktop clients follow only after this loop is trustworthy.

The system starts as a single-region modular monolith. The application/control plane and LiveKit media plane are separate. Guphup does not implement an SFU.

```mermaid
flowchart LR
  IOS["SwiftUI iPhone client"] -->|"HTTPS / OpenAPI"| ALB["ALB or local API endpoint"]
  ALB --> API["Rust Axum control plane"]
  API --> PG["PostgreSQL authority"]
  API -.-> REDIS["Redis: TTL state only"]
  API -->|"short-lived room grant"| IOS
  IOS -->|"WSS + WebRTC audio"| LK["LiveKit Cloud media plane"]
  API -.-> S3["S3 media and approved creative"]
  API --> OBS["Tracing, metrics and audit events"]
```

## Repository and ownership

| Area | Owns | Does not own |
| --- | --- | --- |
| `backend` | Identity boundary, call lifecycle, access control, role grants, ranking inputs, moderation, measurements, LiveKit token issuance | Audio routing or media forwarding |
| `clients/ios` | SwiftUI experience, device permissions, LiveKit connection, mic mute, subscription and interruption UI | Trust decisions, role selection, ranking or billing |
| LiveKit | Signaling, WebRTC transport, publication/subscription, reconnection and media quality | Product identity, private-call authorization or settlement |
| PostgreSQL | Durable users, calls, memberships, invites, ratings, reports, events and advertising records | Ephemeral presence heartbeats |
| Redis | Optional TTL presence cache, rate limits, idempotency and ranking cache | Source of truth for calls, roles, money or moderation |
| S3/CloudFront | Approved static media and eventual recordings/creative | API secrets or mutable product state |

## Control-plane request flow

1. A client authenticates. Local development uses an explicitly insecure development identity mode that cannot start in a production environment.
2. Discovery returns public calls plus private calls the authenticated user already hosts or belongs to. Unrelated private metadata is not leaked.
3. Starting a call transitions `scheduled -> live` in PostgreSQL and assigns an opaque LiveKit room name.
4. Joining re-checks call state, visibility, invite/access grant and membership. The client never supplies its own LiveKit identity, room name or role.
5. The backend mints a five-minute LiveKit JWT. Hosts/co-hosts/speakers may publish microphone audio; listeners may subscribe only.
6. The iOS client connects directly to LiveKit, then asks the API to confirm that exact server-derived identity with RoomService before the audience session is marked verified. Explicit leave, rejoin, and host end update durable sessions. Provider-webhook reconciliation remains required for abrupt disconnect timing and before any measurement becomes billable.
7. Ending is host-authorized and retryable: PostgreSQL moves `live -> ending` and closes sessions, the backend disconnects/revokes known identities and deletes the room, then PostgreSQL moves `ending -> ended`. Provider failure leaves `ending` visible only to the host for retry. An already-ended retry is idempotent media cleanup.

## Domain model

The initial schema separates these concepts:

- Identity: `users`, provider identities and profile/verification state.
- Calls: status, visibility, schedule, host, category, LiveKit room, policy flags and timestamps.
- Access: memberships, roles, hashed/expiring invites and private-call grants.
- Social quality: follows, one rating per listener/call, would-return signal and versioned ranking snapshots.
- Safety: reports, moderation actions, blocks and immutable audit events.
- Measurement: audience sessions with stable client idempotency keys, connection intervals, reconnects and verification state.
- Advertising boundary: campaigns, targeting, inventory, bids/reservations, verified plays and settlement ledger states. No payment provider is integrated in phase one.

## Ranking v1

`host-quality-v1` is deterministic, versioned and explainable. It uses a Bayesian rating estimate rather than a raw average, then combines:

- 40% Bayesian rating confidence with a documented prior.
- 20% observed listener-session retention relative to call duration.
- 15% repeat-listener rate.
- 10% square-root-normalized follow count, capped at 100 follows in v1.
- 10% schedule reliability, excluding future scheduled calls.
- 5% provider-identity verification state.
- Explicit moderation and fraud-confidence penalties.

Inputs and penalties are clamped, and the API returns the ranking version plus transparent component values. The Bayesian rating falls back toward its documented prior; missing behavioral evidence remains zero except schedule reliability, which is neutral until a scheduled start is due. Unit tests pin determinism and bounds. These inputs are not represented as production intelligence or billable audience verification.

## Advertising boundary

Campaigns target categories and brand-safety tiers. Hosts expose finite sponsorship inventory. Reservations bind a bid to one inventory slot. A verified play is created only after server/provider reconciliation confirms a qualified connected listener interval. Settlement records are append-only accounting concepts. Real billing, payouts and an auction are deferred until audience measurement and moderation operations are proven.

## iOS media behavior

- LiveKit Swift is the only real-time media client.
- Listener tokens subscribe but cannot publish. Host/co-host/speaker publication grants are server-derived.
- LiveKit automatic `AVAudioSession` management remains enabled initially: playback for listeners and `playAndRecord` when the microphone is published.
- The app requests microphone permission only when a user with publish permission enables the microphone.
- Background audio capability is enabled. Interruption and route-change notifications update UI state; LiveKit remains responsible for automatic media-session recovery.
- Disconnect, reconnecting, connected and ended are distinct visible states. Leaving never silently ends a host-owned room; ending requires host authorization.

## Deployment shape

Production beta: one immutable API container deployed to private EC2 instances behind an HTTPS ALB, RDS PostgreSQL, optional ElastiCache only when measured need exists, S3/CloudFront, Secrets Manager/SSM and LiveKit Cloud. The ALB never proxies LiveKit media. Migrations run as a one-shot deployment job. No infrastructure is provisioned by this repository without explicit approval.

## Observability and operations

Every request carries a request ID and structured trace. Health exposes separate liveness and database readiness. The current metrics endpoint exposes a process-local request counter. Durable audit, latency/status metrics, authorization/token/lifecycle counters, reconciliation lag, dashboards, and alerts are phase-four work; the schema already reserves audit events without pretending those operations exist today.
