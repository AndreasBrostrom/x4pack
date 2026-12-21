#!/usr/bin/env bash
# Writes the section of CHANGELOG.md for a version, for example: notes.sh v0.2.0. Fails if there is no text for it.
set -euo pipefail
notes=$(awk -v head="## $1" '$0 == head { on = 1; next } /^## / { on = 0 } on' "$(dirname "$0")/../CHANGELOG.md")
if [[ -z "${notes//[[:space:]]/}" ]]; then
  echo "CHANGELOG.md has no section \"## $1\"" >&2
  exit 1
fi
printf '%s\n' "$notes"
