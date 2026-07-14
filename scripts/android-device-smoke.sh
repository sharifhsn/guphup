#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
android_root="${repo_root}/clients/android"
apk_path="${android_root}/app/build/outputs/apk/debug/app-debug.apk"
dist_path="${repo_root}/dist/Guphub-Android.apk"
package_name="com.guphub.app"
remote_ui="/sdcard/guphub-device-smoke.xml"
android_sdk_root="${ANDROID_SDK_ROOT:-/opt/homebrew/share/android-commandlinetools}"
adb_bin="${GUPHUB_ANDROID_ADB:-adb}"
wait_seconds="${GUPHUB_ANDROID_WAIT_SECONDS:-180}"
requested_serial="${GUPHUB_ANDROID_SERIAL:-}"
api_url="${GUPHUB_ANDROID_API_URL:-}"
api_url_was_explicit=false
[[ -n "${api_url}" ]] && api_url_was_explicit=true
preflight_only=false
selected_serial=""
diagnostic_log=""

export PATH="/opt/homebrew/bin:/usr/local/bin:${PATH}"

usage() {
  cat <<'EOF'
Usage: scripts/android-device-smoke.sh [--preflight]

Builds a LAN-configured Guphub debug APK, waits for one authorized physical
Android phone, verifies device/network compatibility, installs, launches, and
proves the seeded home screen loaded. It never grants microphone permission,
unlocks the phone, clears app data, or changes wireless-debugging settings.

Environment overrides:
  GUPHUB_ANDROID_API_URL       API URL embedded in the APK (auto-detected by default)
  GUPHUB_ANDROID_SERIAL        Exact adb serial when more than one device is attached
  GUPHUB_ANDROID_WAIT_SECONDS  Device wait timeout (default: 180)
  GUPHUB_ANDROID_ADB           adb executable override (primarily for harness testing)
  ANDROID_SDK_ROOT             Android SDK location
EOF
}

phase() {
  printf '\n==> %s\n' "$1"
}

note() {
  printf '    %s\n' "$1"
}

warn() {
  printf 'warning: %s\n' "$1" >&2
}

die() {
  printf 'error: %s\n' "$1" >&2
  if [[ -n "${diagnostic_log}" ]]; then
    printf 'diagnostics: %s\n' "${diagnostic_log}" >&2
  fi
  exit 1
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"
}

adb_device() {
  "${adb_bin}" -s "${selected_serial}" "$@"
}

env_value() {
  local key="$1"
  local file="$2"
  [[ -f "${file}" ]] || return 0
  awk -v key="${key}" 'index($0, key "=") == 1 { print substr($0, length(key) + 2); exit }' "${file}"
}

parse_url() {
  local value="$1"
  local default_port="$2"
  local scheme rest authority host port
  case "${value}" in
    http://*) scheme="http"; rest="${value#http://}" ;;
    https://*) scheme="https"; rest="${value#https://}" ;;
    ws://*) scheme="ws"; rest="${value#ws://}" ;;
    wss://*) scheme="wss"; rest="${value#wss://}" ;;
    *) return 1 ;;
  esac
  authority="${rest%%/*}"
  [[ "${authority}" != *"@"* ]] || return 1
  [[ "${authority}" != \[* ]] || return 1
  host="${authority%%:*}"
  port="${default_port}"
  if [[ "${authority}" == *:* ]]; then
    port="${authority##*:}"
  fi
  [[ "${host}" =~ ^[A-Za-z0-9.-]+$ ]] || return 1
  [[ "${port}" =~ ^[0-9]+$ ]] || return 1
  printf '%s\t%s\t%s\n' "${scheme}" "${host}" "${port}"
}

is_loopback_host() {
  case "$1" in
    localhost|127.*|0.0.0.0|10.0.2.2) return 0 ;;
    *) return 1 ;;
  esac
}

permission_state() {
  local dump
  dump="$(adb_device shell dumpsys package "${package_name}" 2>/dev/null | tr -d '\r' || true)"
  printf '%s\n' "${dump}" | awk '
    /android.permission.RECORD_AUDIO: granted=/ { line=$0 }
    END {
      if (line ~ /granted=true/) print "granted"
      else if (line ~ /granted=false/) print "not-granted"
      else print "unknown"
    }
  '
}

capture_diagnostics() {
  local timestamp
  timestamp="$(date '+%Y%m%d-%H%M%S')"
  diagnostic_log="/private/tmp/guphub-android-${timestamp}.log"
  adb_device logcat -d -v threadtime -t 1200 > "${diagnostic_log}" 2>/dev/null || true
}

wait_for_physical_device() {
  local output lines line_count line state serial qemu model manufacturer last_message deadline
  last_message=""
  deadline=$((SECONDS + wait_seconds))
  while (( SECONDS < deadline )); do
    output="$("${adb_bin}" devices -l 2>/dev/null || true)"
    lines="$(printf '%s\n' "${output}" | awk 'NR > 1 && NF > 0')"

    if [[ -n "${requested_serial}" ]]; then
      line="$(printf '%s\n' "${lines}" | awk -v serial="${requested_serial}" '$1 == serial { print; exit }')"
      if [[ -z "${line}" ]]; then
        if [[ "${last_message}" != "missing-requested" ]]; then
          note "Waiting for adb serial ${requested_serial}..."
          last_message="missing-requested"
        fi
        sleep 1
        continue
      fi
    else
      line_count="$(printf '%s\n' "${lines}" | awk 'NF > 0 { count += 1 } END { print count + 0 }')"
      if [[ "${line_count}" -eq 0 ]]; then
        if [[ "${last_message}" != "missing" ]]; then
          note "Plug in the unlocked Android phone with USB debugging enabled."
          last_message="missing"
        fi
        sleep 1
        continue
      fi
      if [[ "${line_count}" -gt 1 ]]; then
        die "multiple adb devices are attached; set GUPHUB_ANDROID_SERIAL to the target phone"
      fi
      line="${lines}"
    fi

    serial="$(printf '%s\n' "${line}" | awk '{ print $1 }')"
    state="$(printf '%s\n' "${line}" | awk '{ print $2 }')"
    case "${state}" in
      unauthorized)
        if [[ "${last_message}" != "unauthorized" ]]; then
          note "Unlock the phone and tap Allow on the USB debugging fingerprint prompt."
          last_message="unauthorized"
        fi
        sleep 1
        continue
        ;;
      offline)
        if [[ "${last_message}" != "offline" ]]; then
          note "The Android phone is offline in adb; reconnect the USB cable and keep it unlocked."
          last_message="offline"
        fi
        sleep 1
        continue
        ;;
      device) ;;
      *) die "unexpected adb state for ${serial}: ${state}" ;;
    esac

    [[ "${serial}" != emulator-* ]] || die "refusing emulator serial ${serial}; attach a physical Android phone"
    selected_serial="${serial}"
    qemu="$(adb_device shell getprop ro.kernel.qemu 2>/dev/null | tr -d '\r' || true)"
    [[ "${qemu}" != "1" ]] || die "refusing a virtual Android device"
    model="$(adb_device shell getprop ro.product.model | tr -d '\r')"
    manufacturer="$(adb_device shell getprop ro.product.manufacturer | tr -d '\r')"
    case "${model} ${manufacturer}" in
      *Emulator*|*emulator*|*sdk_gphone*) die "refusing virtual device ${manufacturer} ${model}" ;;
    esac
    note "Authorized physical device: ${manufacturer} ${model} (${serial})"
    return 0
  done
  die "no authorized physical Android phone appeared within ${wait_seconds} seconds"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --preflight) preflight_only=true ;;
    --help|-h) usage; exit 0 ;;
    *) usage >&2; die "unknown argument: $1" ;;
  esac
  shift
done

[[ "${wait_seconds}" =~ ^[0-9]+$ ]] || die "GUPHUB_ANDROID_WAIT_SECONDS must be a positive integer"
[[ "${wait_seconds}" -gt 0 ]] || die "GUPHUB_ANDROID_WAIT_SECONDS must be greater than zero"

require_command "${adb_bin}"
require_command curl
require_command git
require_command ipconfig
require_command nc
require_command route

phase "Prepare the LAN build before the phone is connected"
if [[ -z "${api_url}" ]]; then
  default_interface="$(route -n get default 2>/dev/null | awk '/interface:/ { print $2; exit }')"
  lan_ip=""
  if [[ -n "${default_interface}" ]]; then
    lan_ip="$(ipconfig getifaddr "${default_interface}" 2>/dev/null || true)"
  fi
  if [[ -z "${lan_ip}" ]]; then
    lan_ip="$(ipconfig getifaddr en0 2>/dev/null || true)"
  fi
  [[ -n "${lan_ip}" ]] || die "could not determine the Mac LAN address; set GUPHUB_ANDROID_API_URL"
  api_url="http://${lan_ip}:8080"
fi
api_url="${api_url%/}"
api_parts="$(parse_url "${api_url}" 80)" || die "invalid GUPHUB_ANDROID_API_URL: ${api_url}"
IFS=$'\t' read -r api_scheme api_host api_port <<< "${api_parts}"
if [[ "${api_scheme}" == "https" && "${api_port}" == "80" ]]; then
  api_port=443
fi
is_loopback_host "${api_host}" && die "physical devices cannot use loopback/emulator API host ${api_host}"
note "Embedding API URL: ${api_url}"

health_live="$(curl --fail --silent --show-error --max-time 5 "${api_url}/health/live" 2>/dev/null || true)"
health_ready="$(curl --fail --silent --show-error --max-time 5 "${api_url}/health/ready" 2>/dev/null || true)"
if [[ "${health_live}" != *'"status":"ok"'* || "${health_ready}" != *'"status":"ready"'* ]]; then
  if [[ "${api_url_was_explicit}" == true ]]; then
    die "the explicitly configured API is not ready at ${api_url}"
  fi
  note "Local API is not ready; starting PostgreSQL, LiveKit, migrations, seed data, and API."
  (
    cd "${repo_root}"
    API_BIND_ADDRESS=0.0.0.0 \
    LIVEKIT_BIND_ADDRESS=0.0.0.0 \
    LIVEKIT_NODE_IP="${api_host}" \
    LIVEKIT_URL="ws://${api_host}:7880" \
    GUPHUB_PUBLIC_BASE_URL="${api_url}" \
      make local
  )
  health_ready="$(curl --fail --silent --show-error --max-time 10 "${api_url}/health/ready")"
fi
[[ "${health_ready}" == *'"status":"ready"'* ]] || die "API readiness failed at ${api_url}"

if [[ -n "${GUPHUB_ANDROID_LIVEKIT_URL:-}" ]]; then
  livekit_url="${GUPHUB_ANDROID_LIVEKIT_URL}"
elif [[ "${api_url_was_explicit}" == false ]]; then
  livekit_url="ws://${api_host}:7880"
else
  livekit_url="$(env_value LIVEKIT_URL "${repo_root}/.env")"
fi
livekit_url="${livekit_url#\"}"
livekit_url="${livekit_url%\"}"
if [[ -z "${livekit_url}" ]]; then
  livekit_url="ws://${api_host}:7880"
fi
livekit_parts="$(parse_url "${livekit_url}" 7880)" || die "invalid LIVEKIT_URL in .env: ${livekit_url}"
IFS=$'\t' read -r livekit_scheme livekit_host livekit_port <<< "${livekit_parts}"
if [[ "${livekit_scheme}" == "wss" && "${livekit_port}" == "7880" ]]; then
  livekit_port=443
fi
is_loopback_host "${livekit_host}" && die "the backend would issue an unreachable LiveKit URL: ${livekit_url}"
nc -z -w 3 "${livekit_host}" "${livekit_port}" >/dev/null 2>&1 \
  || die "LiveKit is not reachable at ${livekit_host}:${livekit_port}"
note "LiveKit reachable: ${livekit_url}"

[[ -x "${android_root}/gradlew" ]] || die "Gradle wrapper is missing"
[[ -d "${android_sdk_root}/platforms/android-36" ]] || die "Android SDK platform 36 is not installed under ${android_sdk_root}"
(
  cd "${android_root}"
  ANDROID_SDK_ROOT="${android_sdk_root}" ./gradlew \
    "-PguphubApiBaseUrl=${api_url}" \
    :app:testDebugUnitTest :app:lintDebug :app:assembleDebug
)
[[ -f "${apk_path}" ]] || die "APK was not produced at ${apk_path}"

build_tools_dir=""
for candidate in "${android_sdk_root}"/build-tools/*; do
  [[ -d "${candidate}" ]] && build_tools_dir="${candidate}"
done
[[ -n "${build_tools_dir}" ]] || die "Android build-tools are not installed"
"${build_tools_dir}/apksigner" verify --verbose "${apk_path}" >/dev/null
apk_badging="$("${build_tools_dir}/aapt2" dump badging "${apk_path}")"
[[ "${apk_badging}" == *"package: name='${package_name}'"* ]] || die "APK package identity is not ${package_name}"
generated_config="${android_root}/app/build/generated/source/buildConfig/debug/com/guphub/app/BuildConfig.java"
grep -Fq "GUPHUB_API_BASE_URL = \"${api_url}\";" "${generated_config}" \
  || die "generated APK configuration does not contain ${api_url}"
mkdir -p "$(dirname "${dist_path}")"
cp "${apk_path}" "${dist_path}"
note "Verified APK: ${dist_path}"
note "Source commit: $(git -C "${repo_root}" rev-parse --short HEAD)"

if [[ "${preflight_only}" == true ]]; then
  phase "Preflight complete"
  note "The APK and local services are ready. Run make android-device-install when the phone is available."
  exit 0
fi

phase "Connect the Android phone"
"${adb_bin}" start-server >/dev/null
wait_for_physical_device
trap 'adb_device shell rm -f "${remote_ui}" >/dev/null 2>&1 || true' EXIT

device_sdk="$(adb_device shell getprop ro.build.version.sdk | tr -d '\r')"
[[ "${device_sdk}" =~ ^[0-9]+$ ]] || die "could not read the device Android SDK version"
[[ "${device_sdk}" -ge 26 ]] || die "Guphub requires Android 8.0/API 26 or newer; device reports API ${device_sdk}"
device_abis="$(adb_device shell getprop ro.product.cpu.abilist | tr -d '\r')"
abi_supported=false
IFS=',' read -r -a abi_list <<< "${device_abis}"
for abi in "${abi_list[@]}"; do
  if [[ "${apk_badging}" == *"'${abi}'"* ]]; then
    abi_supported=true
    break
  fi
done
[[ "${abi_supported}" == true ]] || die "device ABIs ${device_abis} are not present in the APK"
note "Android API ${device_sdk}; supported ABI ${abi}"

if [[ "${api_scheme}" == "http" ]]; then
  if adb_device shell "toybox nc --help" >/dev/null 2>&1; then
    device_health="$(adb_device shell "printf 'GET /health/live HTTP/1.0\\r\\nHost: ${api_host}\\r\\nConnection: close\\r\\n\\r\\n' | toybox nc -w 5 ${api_host} ${api_port}" 2>/dev/null | tr -d '\r' || true)"
    if [[ "${device_health}" == *"200"* && "${device_health}" == *'"status":"ok"'* ]]; then
      note "Android phone can reach the LAN API before installation."
    elif adb_device shell "toybox nc -z -w 5 ${api_host} ${api_port}" >/dev/null 2>&1; then
      warn "device netcat did not return the HTTP body; TCP reachability passed and the post-launch seeded-call check will prove the API response"
    else
      die "the Android phone cannot reach ${api_host}:${api_port}; put it on the same Wi-Fi and allow LAN access"
    fi
  else
    warn "device netcat is unavailable; the post-launch seeded-call check will prove LAN reachability instead"
  fi
fi

phase "Install and launch Guphub"
adb_device install -r -t "${apk_path}" >/dev/null
adb_device shell pm path "${package_name}" >/dev/null \
  || die "Android package manager did not retain ${package_name}"
permission_before="$(permission_state)"
note "Microphone permission before launch: ${permission_before} (not changed by this installer)"

adb_device logcat -c >/dev/null 2>&1 || true
adb_device shell input keyevent KEYCODE_WAKEUP >/dev/null 2>&1 || true
adb_device shell am force-stop "${package_name}"
launch_output="$(adb_device shell am start -W -n "${package_name}/.MainActivity" | tr -d '\r')"
[[ "${launch_output}" == *"Status: ok"* ]] || die "Android did not report a successful activity launch"

pid=""
for _ in 1 2 3 4 5 6 7 8 9 10; do
  pid="$(adb_device shell pidof "${package_name}" 2>/dev/null | tr -d '\r' || true)"
  [[ -n "${pid}" ]] && break
  sleep 1
done
[[ -n "${pid}" ]] || { capture_diagnostics; die "Guphub did not remain running after launch"; }

ui_loaded=false
ui_error=false
for _ in 1 2 3 4 5 6; do
  adb_device shell uiautomator dump "${remote_ui}" >/dev/null 2>&1 || true
  ui_xml="$(adb_device exec-out cat "${remote_ui}" 2>/dev/null || true)"
  if [[ "${ui_xml}" == *"Coffee and product craft"* || "${ui_xml}" == *"Private founder roundtable"* ]]; then
    ui_loaded=true
    break
  fi
  if [[ "${ui_xml}" == *"complete request"* || "${ui_xml}" == *"API could not be reached"* ]]; then
    ui_error=true
    break
  fi
  sleep 1
done
if [[ "${ui_loaded}" != true ]]; then
  capture_diagnostics
  if [[ "${ui_error}" == true ]]; then
    die "Guphub launched but showed an API error; verify Wi-Fi and the Development settings URL"
  fi
  die "Guphub launched, but the seeded home screen was not visible; keep the phone unlocked and rerun"
fi

capture_diagnostics
if grep -Eq 'FATAL EXCEPTION|ANR in com[.]guphub[.]app|Process: com[.]guphub[.]app' "${diagnostic_log}"; then
  die "Android reported an app crash or ANR after launch"
fi
permission_after="$(permission_state)"
[[ "${permission_after}" == "${permission_before}" ]] \
  || die "microphone permission changed unexpectedly during non-audio launch"

phase "Android installation complete"
note "Guphub is installed and running as process ${pid}."
note "The phone loaded seeded calls from ${api_url}."
note "Microphone permission remains ${permission_after}; the user must approve it in-app when hosting."
note "It is safe to unplug the USB cable."
