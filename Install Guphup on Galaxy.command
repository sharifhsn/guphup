#!/usr/bin/env bash
set -u

repo_root="$(cd "$(dirname "$0")" && pwd)"
cd "${repo_root}" || exit 1
export PATH="/opt/homebrew/bin:/usr/local/bin:${PATH}"

printf '\nGuphup Galaxy installer\n'
printf 'The build happens first. Plug in the unlocked Galaxy when prompted.\n\n'
bash scripts/android-device-smoke.sh
status=$?

printf '\n'
if [[ "${status}" -eq 0 ]]; then
  printf 'Finished. Guphup is installed and the USB cable can be unplugged.\n'
else
  printf 'Installation stopped with an error. Leave the phone connected and review the message above.\n'
fi
printf 'Press Return to close this window.'
read -r _
exit "${status}"
