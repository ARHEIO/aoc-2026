#!/usr/bin/env bash
# Shortcut for the justfile: `./do run 3` is the same as `just run 3`.
set -euo pipefail

if ! command -v just >/dev/null 2>&1; then
  echo "just is not installed. Install it with: brew install just" >&2
  exit 1
fi

cd "$(dirname "${BASH_SOURCE[0]}")"
exec just "$@"
