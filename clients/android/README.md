# Guphup Android

Native Kotlin/Jetpack Compose client for Shams's Galaxy phone. It uses the same Rust/OpenAPI control plane and server-issued LiveKit grants as the iOS app; it is not the preserved Expo prototype and it never derives its own media identity, room, or role.

## Build and test

The project pins Gradle 9.4.1, Android Gradle Plugin 9.2.0, Kotlin 2.3.21, Compose BOM `2026.06.00`, compile/target SDK 36, and LiveKit Android 2.25.3.

```bash
export ANDROID_SDK_ROOT=/opt/homebrew/share/android-commandlinetools
./gradlew testDebugUnitTest lintDebug assembleDebug
```

As of 2026-07-11, all ten JVM tests, lint, debug assembly, release compilation/minification, APK signature verification, and an Android 16 emulator launch pass. The emulator exercised create/detail and reached a real LiveKit `Connected` host room. Android Emulator 36.6.11 itself hangs in QEMU when virtual microphone capture starts on this Mac, so microphone publication and Samsung audio routing remain physical-Galaxy checks.

The emulator build defaults to `http://10.0.2.2:8080`. For a physical Galaxy on the same trusted LAN as the Mac:

```bash
adb devices -l
./gradlew -PguphupApiBaseUrl=http://192.168.68.72:8080 installDebug
adb shell am force-stop com.guphup.app
adb shell monkey -p com.guphup.app -c android.intent.category.LAUNCHER 1
```

Refresh the Mac address with `ipconfig getifaddr en0` when the LAN changes. The app also persists an endpoint override under Development settings.

## Galaxy setup

1. Enable Developer options by tapping Build number seven times, enable USB debugging, connect the phone, and accept the Mac's RSA fingerprint on the phone.
2. Keep the Galaxy and Mac on the same LAN. The local backend must opt into LAN binds as described in `docs/HANDOFF.md`.
3. Install the debug APK with the command above. Android will request microphone permission only when a server-authorized host, co-host, or speaker enables the microphone; listener roles never request or publish.

The merged APK deliberately removes LiveKit's optional camera, screen-capture service, and media-projection permissions. Guphup is audio-only.

Local HTTP and UUID-header identity are development-only. A beta build requires real authentication, HTTPS, and LiveKit Cloud. No command here publishes to Google Play or creates cloud resources.
