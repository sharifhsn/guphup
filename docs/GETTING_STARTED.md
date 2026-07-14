# Getting started with Guphup and Codex

This guide takes a new contributor from a fresh clone to a running local stack.
The normal development path does not need AWS, an Apple Developer Program
membership, a Google Play account, or paid LiveKit Cloud credentials.

## 1. Install the base tools

On macOS, install:

- Git
- Docker Desktop or OrbStack
- Rust via `rustup`
- `uv`
- OpenSSL
- GNU Make

For iPhone development, also install Xcode and XcodeGen. For Android, install
Android Studio or the Android command-line tools with SDK platform 36, build
tools, and `adb`.

After cloning:

```bash
git clone <repository-url> guphup
cd guphup
make doctor
```

`make doctor` reports missing base tools separately from optional iOS/Android
tools. Ask Codex to fix any reported setup issue, or install it manually.

## 2. Open the repository in Codex

Open the cloned `guphup` folder in the Codex app, IDE extension, or start Codex
CLI from the repository root. Codex automatically reads the checked-in
`AGENTS.md`, which contains the architecture, security boundaries, and
verification commands for this project.

A useful first prompt is:

> Read AGENTS.md and docs/GETTING_STARTED.md. Run make doctor, explain any
> missing prerequisites, then bring up the local stack and verify readiness.

Keep project-specific instructions in this repository's `AGENTS.md`; personal
preferences belong in the contributor's global Codex configuration.

## 3. Start the complete local backend

```bash
make local
curl --fail http://127.0.0.1:8080/health/ready
```

The command creates an ignored `.env` from `.env.example`, generates random
local LiveKit credentials, starts PostgreSQL and self-hosted LiveKit, applies
migrations, seeds two development users, and starts the Rust API.

Development identities:

- Host Alice: `11111111-1111-4111-8111-111111111111`
- Listener Bob: `22222222-2222-4222-8222-222222222222`
- Seeded private access code: `guphup-local`

Stop the containers with `make infra-down`.

## 4. Run a client

### iOS Simulator

```bash
make ios-project
open clients/ios/Guphup.xcodeproj
```

Choose an iPhone Simulator and run. The simulator can use
`http://127.0.0.1:8080`.

### Android emulator

Start an Android emulator, then run:

```bash
make android-install
```

The emulator build defaults to `http://10.0.2.2:8080`.

### Physical Android phone

Put the Mac and phone on the same Wi-Fi. Enable Developer options and USB
debugging on the phone, then run:

```bash
make android-device-preflight
make android-device-install
```

The first command builds and verifies the APK before the cable is needed. The
second waits for one authorized physical Android device, installs Guphup,
launches it, and verifies the seeded schedule appears. The reusable APK is
written to ignored path `dist/Guphup-Android.apk`.

### Physical iPhone

A physical iPhone build requires an Apple signing team available to Xcode and
Developer Mode enabled on the phone. Start the LAN stack and note the printed
API URL:

```bash
make local-lan
```

Then build with that LAN API URL:

```bash
GUPHUP_API_BASE_URL=http://<mac-lan-ip>:8080 \
  xcodebuild -project clients/ios/Guphup.xcodeproj \
  -scheme Guphup -destination 'generic/platform=iOS' build
```

Xcode can handle signing, installation, and launch interactively. Do not commit
the selected development team or provisioning material.

## 5. Test two-way audio

1. Use Host Alice on one phone and Listener Bob on the other.
2. Alice creates an immediate call and enters as host.
3. Alice creates a one-use **Speaker** invite.
4. Bob uses **Have a code?** with the call ID and invite token.
5. Both grant microphone access and confirm the room says **Connected**.

Use headphones or separate rooms to prevent acoustic feedback. A normal
listener join is intentionally one-way; a speaker/co-host invite is required
for two-way audio.

## 6. Verify changes

```bash
make check
make media-smoke
make ios-check
make android-check
```

`make verify` runs the base, Rust, contract, media, and native compile checks
that are available on the current macOS workstation.

## What is not production-ready

The current identity header is development scaffolding. Store distribution,
real identity verification, abuse operations, production backups, billing,
advertiser settlement, and complete physical-device audio QA remain separate
release gates. See `docs/HANDOFF.md` and `docs/THREAT_MODEL.md`.
