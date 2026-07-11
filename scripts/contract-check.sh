#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
generated="$(mktemp)"
trap 'rm -f "${generated}"' EXIT

cargo run --quiet \
  --manifest-path "${repo_root}/backend/Cargo.toml" \
  --bin export-openapi -- "${generated}"

if ! cmp -s "${repo_root}/contracts/openapi.json" "${generated}"; then
  echo "contracts/openapi.json is stale; regenerate it with the export-openapi binary" >&2
  diff -u "${repo_root}/contracts/openapi.json" "${generated}" || true
  exit 1
fi

docker run --rm --pull=missing \
  -v "${repo_root}/contracts:/spec:ro" \
  redocly/cli:1.34.3 lint /spec/openapi.json
