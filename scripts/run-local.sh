#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

PROFILE="release"
if [[ "${1:-}" == "--debug" ]]; then
  PROFILE="debug"
  shift
fi

BIN="$ROOT/src-tauri/target/$PROFILE/project-manager"
if [[ "$PROFILE" == "release" ]] && [[ ! -x "$BIN" ]]; then
  BIN="$ROOT/dist/project-manager"
fi

if [[ ! -x "$BIN" ]]; then
  cat >&2 <<EOF
Non existe o binario de $PROFILE.

Compila primeiro:
  ./scripts/build-docker.sh

Para desenvolver directamente:
  pnpm tauri dev
EOF
  exit 1
fi

exec "$BIN" "$@"
