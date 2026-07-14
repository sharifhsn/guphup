#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
lan_ip="${GUPHUP_LAN_IP:-}"

if [[ -z "${lan_ip}" && "$(uname -s)" == "Darwin" ]]; then
  default_interface="$(route -n get default 2>/dev/null | awk '/interface:/ { print $2; exit }')"
  if [[ -n "${default_interface}" ]]; then
    lan_ip="$(ipconfig getifaddr "${default_interface}" 2>/dev/null || true)"
  fi
  if [[ -z "${lan_ip}" ]]; then
    lan_ip="$(ipconfig getifaddr en0 2>/dev/null || true)"
  fi
fi

if [[ -z "${lan_ip}" ]] && command -v hostname >/dev/null 2>&1; then
  lan_ip="$(hostname -I 2>/dev/null | awk '{ print $1 }' || true)"
fi

if [[ ! "${lan_ip}" =~ ^[0-9A-Fa-f:.]+$ ]]; then
  printf 'error: could not detect a LAN address; set GUPHUP_LAN_IP explicitly\n' >&2
  exit 1
fi

printf 'Starting Guphup for physical devices at %s\n' "${lan_ip}"
API_BIND_ADDRESS=0.0.0.0 \
LIVEKIT_BIND_ADDRESS=0.0.0.0 \
LIVEKIT_NODE_IP="${lan_ip}" \
LIVEKIT_URL="ws://${lan_ip}:7880" \
GUPHUP_PUBLIC_BASE_URL="http://${lan_ip}:8080" \
  make -C "${repo_root}" local

printf 'API:     http://%s:8080\n' "${lan_ip}"
printf 'LiveKit: ws://%s:7880\n' "${lan_ip}"
