#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

IMAGE="project-manager-build"
HOST_UID="$(id -u)"
HOST_GID="$(id -g)"

if ! command -v docker >/dev/null 2>&1; then
  echo "Docker non está instalado ou non está no PATH." >&2
  exit 1
fi

echo "Construíndo a imaxe Docker de build..."
docker build \
  --pull \
  --build-arg "UID=$HOST_UID" \
  --build-arg "GID=$HOST_GID" \
  -f "$ROOT/docker/Dockerfile.build" \
  -t "$IMAGE" \
  "$ROOT"

CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/project-manager/docker"
mkdir -p "$CACHE_DIR/cargo-registry" \
  "$CACHE_DIR/cargo-git" \
  "$CACHE_DIR/pnpm-store"

COMMAND="pnpm install --frozen-lockfile && pnpm check"
if [[ "${SKIP_TESTS:-0}" != "1" ]]; then
  COMMAND="$COMMAND && cargo test --manifest-path src-tauri/Cargo.toml"
fi
COMMAND="$COMMAND && pnpm tauri build --bundles deb"

# Tauri crea un watcher de inotify mesmo en `build`. Se o UID do host xa ten
# esgotado `fs.inotify.max_user_instances` (VS Code, navegadores, etc.),
# executar como root dentro do contedor evita ese límite. Ao final devólvese
# a propiedade dos ficheiros xerados ao usuario do host.
CONTAINER_COMMAND="$COMMAND; status=\$?; chown -R $HOST_UID:$HOST_GID \
  /workspace/build \
  /workspace/node_modules \
  /workspace/src-tauri/target \
  /workspace/src-tauri/gen \
  /home/dev/.cargo/registry \
  /home/dev/.cargo/git \
  /home/dev/.local/share/pnpm/store \
  2>/dev/null || true; exit \$status"

echo
echo "Compilando dentro de Docker..."
docker run --rm \
  --ulimit nofile=65536:65536 \
  --user 0:0 \
  -e HOME=/home/dev \
  -e CARGO_HOME=/home/dev/.cargo \
  -e PNPM_HOME=/home/dev/.local/share/pnpm \
  -v "$ROOT:/workspace" \
  -v "$CACHE_DIR/cargo-registry:/home/dev/.cargo/registry" \
  -v "$CACHE_DIR/cargo-git:/home/dev/.cargo/git" \
  -v "$CACHE_DIR/pnpm-store:/home/dev/.local/share/pnpm/store" \
  -w /workspace \
  "$IMAGE" \
  bash -lc "$CONTAINER_COMMAND"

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

if command -v readelf >/dev/null 2>&1; then
  echo
  if readelf -d "$ROOT/src-tauri/target/release/project-manager" \
      | grep -Eq 'RPATH|RUNPATH'; then
    echo "AVISO: o binario ten RPATH/RUNPATH:"
    readelf -d "$ROOT/src-tauri/target/release/project-manager" \
      | grep -E 'RPATH|RUNPATH'
    echo "Revisa que non apunte a /workspace, /home/dev ou a unha contorna conda."
  else
    echo "Sen RPATH/RUNPATH no binario."
  fi
fi

cat <<EOF

Instalar só para o usuario (sen sudo):
  ./scripts/install-local.sh

Instalar como paquete do sistema:
  ./scripts/install-deb.sh
EOF
