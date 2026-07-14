# Production architecture

## Outcome and constraints

The first meaningful milestone is two authenticated physical phones exchanging real audio in one public or invite-only call, with server-authorized host/listener permissions, reconnection, durable call state and an explicit end operation. iOS remains the first client, and the native Android client now follows the same control/media-plane contract. Web and desktop remain deferred.

The system starts as a single-region modular monolith. The application/control plane and LiveKit media plane are separate. Guphub does not implement an SFU.

```mermaid
flowchart LR
  IOS["SwiftUI iPhone client"] -->|"HTTPS / OpenAPI"| ALB["ALB or local API endpoint"]
  ANDROID["Compose Android client"] -->|"HTTPS / OpenAPI"| ALB
  ALB --> API["Rust Axum control plane"]
  API --> PG["PostgreSQL authority"]
  API -.-> REDIS["Redis: TTL state only"]
  API -->|"short-lived room grant"| IOS
  API -->|"short-lived room grant"| ANDROID
  IOS -->|"WSS + WebRTC audio"| LK["LiveKit Cloud media plane"]
  ANDROID -->|"WSS + WebRTC audio"| LK
  API -.-> S3["S3 media and approved creative"]
  API --> OBS["Tracing, metrics and audit events"]
```

## Repository and ownership

| Area | Owns | Does not own |
| --- | --- | --- |
| `backend` | Identity boundary, call lifecycle, access control, role grants, ranking inputs, moderation, measurements, LiveKit token issuance | Audio routing or media forwarding |
| `clients/ios` | SwiftUI experience, device permissions, LiveKit connection, mic mute, subscription and interruption UI | Trust decisions, role selection, ranking or billing |
| `clients/android` | Compose experience, Android permissions, LiveKit connection, mic mute and subscription UI | Trust decisions, role selection, ranking or billing |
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
6. The native iOS or Android client connects directly to LiveKit. The API confirms the exact server-derived identity plus participant and room-generation SIDs with RoomService, while signed LiveKit webhooks verify the exact request-body digest and reconcile joins, abrupt disconnects, and room completion idempotently into durable sessions. Completion requires the immutable room SID, preventing delayed events from an older room generation from touching a recreated room with the same product name. A production repair job remains required because webhook delivery is not guaranteed; no current measurement is billable.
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

Campaigns target categories and brand-safety tiers. Hosts expose finite sponsorship inventory. Reservations bind a campaign to one inventory slot. A verified play is created only after server/provider reconciliation confirms a qualified connected listener interval; no code creates one yet. The `sponsorship-value-v1` read endpoint combines verified unique listeners, retention, repeat-listener rate, host quality, trust penalties, and available inventory into a bounded, fully decomposed development CPM estimate. It is always non-billable and is not a bid, market price, impression count, invoice, payout, or settlement. Real billing, payouts and an auction are deferred until audience measurement and moderation operations are proven.

## iOS media behavior

- LiveKit Swift is the only real-time media client.
- Listener tokens subscribe but cannot publish. Host/co-host/speaker publication grants are server-derived.
- LiveKit automatic `AVAudioSession` management remains enabled initially: playback for listeners and `playAndRecord` when the microphone is published.
- The app requests microphone permission only when a user with publish permission enables the microphone.
- Background audio capability is enabled. Interruption and route-change notifications update UI state; LiveKit remains responsible for automatic media-session recovery.
- Disconnect, reconnecting, connected and ended are distinct visible states. Leaving never silently ends a host-owned room; ending requires host authorization.

## Android media behavior

- LiveKit Android is the only real-time media client; the app accepts only the URL, token, room and role returned by the control plane.
- Listener roles never request microphone permission and cannot publish. Host/co-host/speaker roles request `RECORD_AUDIO` only when the user enables the microphone.
- The Compose UI exposes connecting, connected, reconnecting and ended states and keeps the audio-room owner in the retained ViewModel so Activity recreation does not split UI state from the active room.
- Same-LAN HTTP is enabled only in the debug manifest path. Physical-device builds must embed the development machine's LAN URL; release topology requires HTTPS/WSS.
- Unused camera, screen-capture service and media-projection permissions inherited from the general LiveKit SDK are removed during manifest merge; Guphub requests only microphone access at runtime.
- This first Android slice targets the foreground hosting/listening loop. Background microphone service behavior, Samsung battery-management behavior, Bluetooth/headset routing and interruption tests remain physical-device gates.

## Deployment shape

Production beta: one immutable API container deployed to private EC2 instances behind an HTTPS ALB, RDS PostgreSQL, optional ElastiCache only when measured need exists, S3/CloudFront, Secrets Manager/SSM and LiveKit Cloud. The ALB never proxies LiveKit media. Migrations run as a one-shot deployment job. No infrastructure is provisioned by this repository without explicit approval.

## Observability and operations

Every request carries a request ID and structured trace. Health exposes separate liveness and database readiness. The current metrics endpoint exposes a process-local request counter. Signed webhook reconciliation and user block/unblock transitions emit durable audits. Broader lifecycle audits, latency/status metrics, authorization/token counters, reconciliation lag, dashboards, and alerts are phase-four work.
