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

# Se hai unha instancia antiga aberta, péchaa para que a próxima apertura use
# o binario recentemente instalado (a instancia única conserva o código vello).
if pgrep -x project-manager >/dev/null 2>&1; then
  echo "Pechando a instancia anterior de Project Manager..."
  pkill -x project-manager >/dev/null 2>&1 || true
  sleep 1
fi

"$ROOT/scripts/install-kde-integration.sh"

cat <<EOF

Instalación local completada:
  $HOME/.local/bin/project-manager
  $HOME/.local/share/applications/project-manager.desktop

Lanzar:
  project-manager
  ou desde o menú de KDE: Project Manager
EOF
