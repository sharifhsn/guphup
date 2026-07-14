#!/usr/bin/env bash
set -euo pipefail

missing=0

check() {
  local command_name="$1"
  local purpose="$2"
  if command -v "${command_name}" >/dev/null 2>&1; then
    printf 'ok       %-12s %s\n' "${command_name}" "${purpose}"
  else
    printf 'missing  %-12s %s\n' "${command_name}" "${purpose}"
    missing=1
  fi
}

printf 'Guphup base toolchain\n'
check git 'source control'
check make 'project commands'
check docker 'local PostgreSQL, LiveKit, and API'
check cargo 'Rust backend'
check rustup 'pinned Rust toolchain installation'
check uv 'media smoke test runtime'
check openssl 'local credential generation'
check curl 'health checks'

if command -v docker >/dev/null 2>&1; then
  if docker info >/dev/null 2>&1 && docker compose version >/dev/null 2>&1; then
    printf 'ok       %-12s %s\n' 'docker' 'daemon and Compose are ready'
  else
    printf 'missing  %-12s %s\n' 'docker' 'start Docker Desktop or OrbStack'
    missing=1
  fi
fi

printf '\nOptional mobile toolchains\n'
for optional in xcodebuild xcodegen adb; do
  if command -v "${optional}" >/dev/null 2>&1; then
    printf 'ok       %s\n' "${optional}"
  else
    printf 'optional %s\n' "${optional}"
  fi
done

android_sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}"
if [[ -z "${android_sdk}" ]]; then
  if [[ -d "${HOME}/Library/Android/sdk" ]]; then
    android_sdk="${HOME}/Library/Android/sdk"
  elif [[ -d /opt/homebrew/share/android-commandlinetools ]]; then
    android_sdk=/opt/homebrew/share/android-commandlinetools
  fi
fi
if [[ -n "${android_sdk}" && -d "${android_sdk}/platforms/android-36" ]]; then
  printf 'ok       Android SDK  %s\n' "${android_sdk}"
else
  printf 'optional Android SDK platform 36 (needed for Android builds)\n'
fi

if [[ "${missing}" -ne 0 ]]; then
  printf '\nBase setup is incomplete. Install the missing tools and run make doctor again.\n' >&2
  exit 1
fi

printf '\nBase setup is ready. Next: make local\n'
