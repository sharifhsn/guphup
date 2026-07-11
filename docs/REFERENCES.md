# Architecture references

Verified against primary sources on 2026-07-11. Dependency locks remain the reproducible source after selection.

## Rust control plane

- [Rust releases](https://blog.rust-lang.org/releases/) — local toolchain is Rust 1.96.0; the crate MSRV is 1.94 because SQLx 0.9 requires it.
- [Axum 0.8](https://docs.rs/axum/0.8.9/axum/) — router/state/server APIs.
- [Tokio 1.52](https://docs.rs/tokio/1.52.3/tokio/) — async runtime.
- [tower-http 0.7](https://docs.rs/tower-http/0.7.0/tower_http/) and [tracing](https://docs.rs/tracing/latest/tracing/) — HTTP middleware and structured telemetry.
- [SQLx 0.9](https://docs.rs/sqlx/0.9.0/sqlx/) — PostgreSQL, embedded migrations and compile-time checked query support. Offline query metadata requirements are documented by the [SQLx query macro](https://docs.rs/sqlx/latest/sqlx/macro.query.html).
- [utoipa 5.5](https://docs.rs/utoipa/5.5.0/utoipa/) and [utoipa-axum](https://docs.rs/utoipa-axum/0.2.0/utoipa_axum/) — generated OpenAPI 3.1 contract.

## LiveKit

- [LiveKit token grants](https://docs.livekit.io/frontends/reference/tokens-grants/) — server-issued identity, room, publish-source, data and subscribe permissions.
- [Room service API](https://docs.livekit.io/reference/other/roomservice-api/) — authenticated room deletion disconnects every participant when a host ends a call.
- [Participant management](https://docs.livekit.io/intro/basics/rooms-participants-tracks/participants/) — `revoke_token_ts` uses Unix seconds and immediate JWT revocation is a LiveKit Cloud capability.
- [Webhook events](https://docs.livekit.io/intro/basics/rooms-participants-tracks/webhooks-events/) — `application/webhook+json`, signed authorization JWT, exact-body SHA-256 verification, retries, and non-guaranteed delivery.
- [LiveKit server configuration](https://github.com/livekit/livekit/blob/master/config-sample.yaml) — webhook API key and callback URL configuration for the local media service.
- [Cloud and self-hosting comparison](https://docs.livekit.io/transport/self-hosting/) — access-token revocation is unavailable on self-hosted LiveKit, so local development uses short TTLs and the control-plane state gate.
- [Official Rust SDK](https://github.com/livekit/rust-sdks) — `livekit-api` token signing and Tokio room-service client; the control plane does not link the real-time Rust client.
- [Swift quickstart](https://docs.livekit.io/transport/sdk-platforms/swift/) — SPM installation, permissions, background audio and server-token flow.
- [LiveKit Swift SDK](https://github.com/livekit/client-sdk-swift) — Room lifecycle, strict concurrency and automatic audio-session management.
- [Swift LocalParticipant reference](https://docs.livekit.io/reference/client-sdk-swift/documentation/livekit/localparticipant/) — microphone publication API.
- [Android SDK quickstart](https://docs.livekit.io/transport/sdk-platforms/android/) and [LiveKit Android SDK](https://github.com/livekit/client-sdk-android) — native Room lifecycle, events, microphone publication and server-token flow.
- [Official Python SDK](https://github.com/livekit/python-sdks) — the local two-participant smoke uses the RTC client with control-plane-issued tokens and synthetic audio frames.

Production beta uses LiveKit Cloud. A local-only LiveKit container may be offered as an optional development profile, but is not the production topology.

## Apple audio behavior

- [AVAudioSession](https://developer.apple.com/documentation/avfaudio/avaudiosession) — playback versus play-and-record categories.
- [Handling audio interruptions](https://developer.apple.com/documentation/avfaudio/handling-audio-interruptions) — interruption notifications and conditional resume.
- [Audio background mode](https://developer.apple.com/documentation/bundleresources/information-property-list/uibackgroundmodes) — `UIBackgroundModes = audio`.
- [Bluetooth A2DP option](https://developer.apple.com/documentation/avfaudio/avaudiosession/categoryoptions-swift.struct/allowbluetootha2dp) — output-only profile caveat; initial implementation lets LiveKit/system routing choose.

## Android client

- [Android Gradle Plugin releases](https://developer.android.com/build/releases/gradle-plugin) — AGP/Gradle/JDK compatibility for the pinned native build.
- [Built-in Kotlin migration](https://developer.android.com/build/migrate-to-built-in-kotlin) — AGP 9's built-in Kotlin support; Compose and serialization compiler plugins remain explicit.
- [Compose BOM](https://developer.android.com/develop/ui/compose/bom) — compatible Compose library version management.
- [Request runtime permissions](https://developer.android.com/training/permissions/requesting) — microphone permission is requested only at the user action that needs it.

## Data and deployment

- [PostgreSQL constraints](https://www.postgresql.org/docs/current/ddl-constraints.html) — schema invariants.
- [Redis rate limiting](https://redis.io/docs/latest/develop/use-cases/rate-limiter/) and [TTL](https://redis.io/docs/latest/commands/ttl/) — optional, non-authoritative ephemeral use only.
- [S3 presigned uploads](https://docs.aws.amazon.com/AmazonS3/latest/userguide/PresignedUrlUploadObject.html) and [EC2 IAM roles](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/iam-roles-for-amazon-ec2.html) — clients never receive AWS credentials.
- [ALB target groups and health](https://docs.aws.amazon.com/elasticloadbalancing/latest/application/load-balancer-target-groups.html) — API health and draining.
- [Docker Compose startup order](https://docs.docker.com/compose/how-tos/startup-order/) — health-gated local dependencies and one-shot migrations.
