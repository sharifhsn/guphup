#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
target="${repo_root}/.env"

if [[ ! -f "${target}" ]]; then
  cp "${repo_root}/.env.example" "${target}"
elif grep -q '^GUPHUP_' "${target}" \
  || grep -q '^DATABASE_URL=.*guphup' "${target}"; then
  # Preserve a contributor's local values while moving pre-rename checkouts to
  # the current configuration namespace.
  temporary="$(mktemp)"
  trap 'rm -f "${temporary}"' EXIT
  sed \
    -e 's/^GUPHUP_/GUPHUB_/' \
    -e '/^DATABASE_URL=/s/guphup/guphub/g' \
    "${target}" > "${temporary}"
  mv "${temporary}" "${target}"
  chmod 600 "${target}"
  trap - EXIT
elif [[ "${1:-}" != "--rotate" ]] \
  && grep -Eq '^LIVEKIT_API_KEY=.+$' "${target}" \
  && grep -Eq '^LIVEKIT_API_SECRET=.+$' "${target}" \
  && ! grep -q '=generated-by-scripts-init-env$' "${target}"; then
  exit 0
fi

api_key="dev_$(openssl rand -hex 8)"
api_secret="$(openssl rand -hex 32)"
temporary="$(mktemp)"
trap 'rm -f "${temporary}"' EXIT

awk -v key="${api_key}" -v secret="${api_secret}" '
  /^LIVEKIT_API_KEY=/ { print "LIVEKIT_API_KEY=" key; key_seen=1; next }
  /^LIVEKIT_API_SECRET=/ { print "LIVEKIT_API_SECRET=" secret; secret_seen=1; next }
  { print }
  END {
    if (!key_seen) print "LIVEKIT_API_KEY=" key
    if (!secret_seen) print "LIVEKIT_API_SECRET=" secret
  }
' "${target}" > "${temporary}"
mv "${temporary}" "${target}"
chmod 600 "${target}"
trap - EXIT
