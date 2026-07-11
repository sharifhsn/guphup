# Threat model

## Assets

Private-room existence and membership, live audio, identity/verification state, schedules/follows, moderation records, audience measurements, LiveKit/API secrets and future financial records.

## Trust boundaries

- The iOS client and all client-provided counters are untrusted.
- The Rust API is the product authorization boundary.
- PostgreSQL is durable authority; Redis is disposable cache.
- LiveKit is trusted for media transport and signed provider events, not product authorization policy.
- AWS and LiveKit credentials exist only in server-side secret stores.

## Required before public beta

- Implemented: five-minute LiveKit JWTs bind server-derived identity, room, microphone publication, data publication and subscription permissions. Host end supplies LiveKit Cloud's revocation cutoff; self-hosted LiveKit cannot invalidate an already signed JWT and is development-only.
- Implemented: unrelated private calls do not appear in discovery; invite tokens are random, hashed at rest, expiring, one-use and revocable in the schema.
- Implemented safety boundary: development identity headers are refused outside local/test. Pending: real Apple/OIDC authentication before any public endpoint.
- Pending: authorized role-change/removal APIs plus durable audit emission for lifecycle, access, report handling and verification changes.
- Implemented for private access: five failures within five minutes lock that user/call pair for fifteen minutes. Pending: rate limits for sign-in, invite validation, public join-token minting, reporting and call creation.
- Partially implemented: audience sessions use database uniqueness, LiveKit RoomService identity/role-permission confirmation, and explicit leave/end persistence. Pending: signed provider webhook reconciliation and stable device idempotency; no advertising plays are generated from audience sessions today.
- Partially implemented: ranking inputs contain verification/fraud fields and bounded contributions. Pending: trustworthy providers, minimum sample policy, offline snapshots and manipulation monitoring.
- Logs and metrics omit access codes, tokens, secrets, raw audio and private call content.
- Recordings are off by default; enabling them requires explicit participant notice, retention/access policy and region/legal review.

## Abuse cases to test

- Guessing or replaying private-call invites.
- Listener attempts to mint host/publisher grants.
- Host ends another host’s call or promotes an unauthorized speaker.
- Duplicate/replayed join events inflate audience or advertiser measurements.
- Rating/follow farms manipulate discovery.
- Report spam suppresses a legitimate host.
- Expired LiveKit token reconnect, Cloud-revoked token replay, and the documented self-hosted replay limitation.
- Background/route interruption leaves the microphone unintentionally active.
- Debug auth or local LiveKit secrets accidentally enabled in a production environment.

## Deferred policy decisions

Identity provider, age policy, geographic availability, recording/transcription, moderation staffing/appeals, data retention/deletion and advertiser brand-safety policy require product/legal decisions before public beta.
