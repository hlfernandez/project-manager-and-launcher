#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -gt 0 ]]; then
  DEB="$(realpath "$1")"
else
  DEB="$(find "$ROOT/src-tauri/target/release/bundle/deb" -maxdepth 1 -type f -name '*.deb' -print 2>/dev/null | sort | tail -n 1)"
  if [[ -z "$DEB" ]]; then
    DEB="$(find "$ROOT/dist" -maxdepth 1 -type f -name '*.deb' -print 2>/dev/null | sort | tail -n 1)"
  fi
fi

if [[ -z "${DEB:-}" ]] || [[ ! -f "$DEB" ]]; then
  cat >&2 <<EOF
Non se atopou ningún .deb.

Compila primeiro:
  ./scripts/build-docker.sh
EOF
  exit 1
fi

echo "Instalando $DEB"
sudo apt install "$DEB"

echo
echo "Instalado. Lanzar con:"
echo "  project-manager"
echo "  ou desde o menú de KDE: Project Manager"
