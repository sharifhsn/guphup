# Guphub Android

Native Kotlin/Jetpack Compose client for Galaxy and other Android phones. It
uses the same Rust/OpenAPI control plane and server-issued LiveKit grants as the
iOS app; it is not the preserved Expo prototype and never derives its own media
identity, room, or role.

## Build and test

The project pins Gradle 9.4.1, Android Gradle Plugin 9.2.0, Kotlin 2.3.21, Compose BOM `2026.06.00`, compile/target SDK 36, and LiveKit Android 2.25.3.

```bash
export ANDROID_SDK_ROOT=/opt/homebrew/share/android-commandlinetools
./gradlew testDebugUnitTest lintDebug assembleDebug
```

As of 2026-07-11, all ten JVM tests, lint, debug assembly, release compilation/minification, APK signature verification, and an Android 16 emulator launch pass. The emulator exercised create/detail and reached a real LiveKit `Connected` host room. Android Emulator 36.6.11 itself hangs in QEMU when virtual microphone capture starts on this Mac, so microphone publication and Samsung audio routing remain physical-Galaxy checks.

The emulator build defaults to `http://10.0.2.2:8080`. For the shortest physical-phone handoff, prepare the build and services before connecting the Galaxy:

```bash
make android-device-preflight
```

Then double-click `Install Guphub on Android.command` at the repository root, or
run `make android-device-install`. It waits for the phone only after tests,
lint, signing verification, and APK assembly finish. It refuses emulators,
checks Android/ABI compatibility, installs and starts the app, proves the seeded
home screen loaded over the LAN, scans launch logs for crashes/ANRs, and leaves
microphone permission untouched. The generated APK is copied to
`dist/Guphub-Android.apk` for direct sideloading.

Set `GUPHUB_ANDROID_API_URL=http://<mac-lan-ip>:8080` only to override auto-detection. The app also persists an endpoint override under Development settings.

## Windows physical-phone iteration

Install Docker Desktop and Android Studio with SDK Platform 36, Build-Tools,
and Platform-Tools. Enable USB debugging, connect and unlock one Android phone,
and accept its RSA prompt. In PowerShell at the repository root:

```powershell
.\scripts\init-env.ps1
.\scripts\android-device-install.ps1
```

The installer starts a LAN-reachable local backend, embeds its API URL in the
debug APK, installs it, and launches `com.guphub.app`. Edit Android code in
Codex or Android Studio and rerun the second command to refresh the phone.
Windows-specific troubleshooting and firewall rules are in
`docs/GETTING_STARTED.md`.

## Physical-phone setup

1. Enable Developer options by tapping Build number seven times and enable USB debugging.
2. Keep the phone and Mac on the same LAN. The local backend must opt into LAN binds as described in `docs/GETTING_STARTED.md`.
3. Run the installer above, connect and unlock the phone when prompted, and accept the Mac's RSA fingerprint. Android will request microphone permission only when a server-authorized host, co-host, or speaker enables the microphone; listener roles never request or publish.

The merged APK deliberately removes LiveKit's optional camera, screen-capture service, and media-projection permissions. Guphub is audio-only.

Local HTTP and UUID-header identity are development-only. A beta build requires real authentication, HTTPS, and LiveKit Cloud. No command here publishes to Google Play or creates cloud resources.
