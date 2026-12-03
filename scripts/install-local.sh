#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$ROOT/src-tauri/target/release/project-manager"

if [[ ! -x "$BIN" ]]; then
  BIN="$ROOT/dist/project-manager"
fi

if [[ ! -x "$BIN" ]]; then
  cat >&2 <<EOF
Non existe o binario de release.

Compila primeiro:
  ./scripts/build-docker.sh
EOF
  exit 1
fi

install -Dm755 "$BIN" "$HOME/.local/bin/project-manager"

"$ROOT/scripts/install-kde-integration.sh"

cat <<EOF

Instalación local completada:
  $HOME/.local/bin/project-manager
  $HOME/.local/share/applications/project-manager.desktop

Lanzar:
  project-manager
  ou desde o menú de KDE: Project Manager
EOF
