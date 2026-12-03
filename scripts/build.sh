#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

"$ROOT/scripts/check-env.sh"

echo
echo "Instalando dependencias de frontend..."
pnpm install --frozen-lockfile

echo
echo "Comprobando Svelte/TypeScript..."
pnpm check

if [[ "${SKIP_TESTS:-0}" != "1" ]]; then
  echo
  echo "Executando tests de Rust..."
  cargo test --manifest-path src-tauri/Cargo.toml
fi

echo
echo "Xerando paquete .deb..."
pnpm tauri build --bundles deb

DEB="$(find "$ROOT/src-tauri/target/release/bundle/deb" -maxdepth 1 -type f -name '*.deb' -print | sort | tail -n 1)"
if [[ -z "$DEB" ]]; then
  echo "Non se atopou ningún .deb en src-tauri/target/release/bundle/deb" >&2
  exit 1
fi

mkdir -p "$ROOT/dist"
install -Dm755 "$ROOT/src-tauri/target/release/project-manager" "$ROOT/dist/project-manager"
install -Dm644 "$DEB" "$ROOT/dist/$(basename "$DEB")"

echo
echo "Paquete xerado:"
echo "  $DEB"
echo "  $ROOT/dist/$(basename "$DEB")"
if command -v dpkg-deb >/dev/null 2>&1; then
  echo
  echo "Dependencias de runtime:"
  dpkg-deb -f "$DEB" Depends
fi

cat <<EOF

Lanzar desde o repositorio:
  ./scripts/run-local.sh

Instalar só para o usuario (sen sudo):
  ./scripts/install-local.sh

Instalar como paquete do sistema:
  ./scripts/install-deb.sh
EOF
