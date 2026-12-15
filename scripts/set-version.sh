#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [[ $# -ne 1 ]]; then
  echo "Uso: $0 <version>" >&2
  echo "Exemplo: $0 1.2.0" >&2
  exit 1
fi

VERSION="$1"

if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([+-][0-9A-Za-z.-]+)?$ ]]; then
  echo "Versión non válida: $VERSION" >&2
  echo "Usa SemVer, por exemplo 1.2.0." >&2
  exit 1
fi

perl -0pi -e 's/("version"\s*:\s*")[^"]+(")/${1}'"$VERSION"'${2}/' \
  package.json \
  src-tauri/tauri.conf.json

perl -0pi -e 's/^(version\s*=\s*")[^"]+(")/${1}'"$VERSION"'${2}/m' \
  src-tauri/Cargo.toml

perl -0pi -e 's/Project Manager_[0-9]+\.[0-9]+\.[0-9]+_amd64\.deb/Project Manager_'"$VERSION"'_amd64.deb/g' \
  README.md \
  README.en.md

cat <<EOF
Versión actualizada a $VERSION en:
  package.json
  src-tauri/tauri.conf.json
  src-tauri/Cargo.toml
  README.md
  README.en.md

Pasos seguintes:
  1. Compila ou executa cargo para actualizar Cargo.lock.
  2. fai commit dos cambios.
  3. crea o tag:
       git tag -a v$VERSION -m "v$VERSION"
EOF
