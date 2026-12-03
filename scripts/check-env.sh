#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ok=1

check_command() {
  local name="$1"
  if command -v "$name" >/dev/null 2>&1; then
    printf '  ok    %-12s %s\n' "$name" "$(command -v "$name")"
  else
    printf '  FALTA %-12s\n' "$name"
    ok=0
  fi
}

check_pkg() {
  local name="$1"
  local version
  if version="$(pkg-config --modversion "$name" 2>/dev/null)"; then
    printf '  ok    %-22s %s\n' "$name" "$version"
  else
    printf '  FALTA %-22s\n' "$name"
    ok=0
  fi
}

echo "Ferramentas:"
for command in rustc cargo node pnpm pkg-config gcc g++ make patchelf git; do
  check_command "$command"
done

echo
echo "Librarías nativas:"
if command -v pkg-config >/dev/null 2>&1; then
  for package in gtk+-3.0 webkit2gtk-4.1 libsoup-3.0; do
    check_pkg "$package"
  done
else
  ok=0
fi

if [[ -n "${CONDA_DEFAULT_ENV:-}" ]]; then
  echo
  echo "Contorna conda: $CONDA_DEFAULT_ENV"
  if [[ -n "${CONDA_PREFIX:-}" ]] && [[ -f "$CONDA_PREFIX/lib/pkgconfig/webkit2gtk-4.1.pc" ]]; then
    echo "AVISO: esta contorna conda fornece GTK/WebKit. O binario pode quedar ligado a conda."
    echo "       Para a build nativa, deixa GTK/WebKit fóra da contorna e instala os -dev con apt."
  fi
fi

if [[ "$ok" -ne 1 ]]; then
  cat <<'EOF'

Faltan dependencias de build. En Ubuntu/Kubuntu:

  sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
    libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
    librsvg2-dev libayatana-appindicator3-dev libxdo-dev \
    build-essential pkg-config patchelf

E para Rust/Node/pnpm:

  conda env create -f environment.yml
  conda activate project-manager-tools

EOF
  exit 1
fi

echo
echo "Entorno listo para compilar."
