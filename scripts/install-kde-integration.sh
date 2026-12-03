#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ -x "$HOME/.local/bin/project-manager" ]]; then
  EXEC="$HOME/.local/bin/project-manager"
elif command -v project-manager >/dev/null 2>&1; then
  EXEC="$(command -v project-manager)"
else
  cat >&2 <<'EOF'
Non se atopa o binario `project-manager`.

Instala primeiro:
  ./scripts/install-local.sh
ou:
  ./scripts/install-deb.sh
EOF
  exit 1
fi

ICON_DIR="$HOME/.local/share/icons/hicolor"
ICON_PATH="$ICON_DIR/256x256/apps/project-manager.png"

install -d "$HOME/.local/share/applications" \
  "$HOME/.local/share/kio/servicemenus" \
  "$ICON_DIR/32x32/apps" \
  "$ICON_DIR/128x128/apps" \
  "$ICON_DIR/256x256/apps" \
  "$ICON_DIR/512x512/apps" \
  "$ICON_DIR/scalable/apps"

# Instala PNGs ademais do SVG. KDE/Breeze resolve antes os PNGs e evita
# depender de que o SVG se renderice correctamente no menú.
install -Dm644 "$ROOT/src-tauri/icons/32x32.png" \
  "$ICON_DIR/32x32/apps/project-manager.png"
install -Dm644 "$ROOT/src-tauri/icons/128x128.png" \
  "$ICON_DIR/128x128/apps/project-manager.png"
install -Dm644 "$ROOT/src-tauri/icons/128x128@2x.png" \
  "$ICON_DIR/256x256/apps/project-manager.png"
install -Dm644 "$ROOT/src-tauri/icons/icon.png" \
  "$ICON_DIR/512x512/apps/project-manager.png"
install -Dm644 "$ROOT/packaging/project-manager.svg" \
  "$ICON_DIR/scalable/apps/project-manager.svg"

sed -e "s|@EXEC@|$EXEC|g" -e "s|@ICON@|$ICON_PATH|g" \
  "$ROOT/packaging/project-manager.desktop.in" \
  > "$HOME/.local/share/applications/project-manager.desktop"

sed -e "s|@EXEC@|$EXEC|g" -e "s|@ICON@|$ICON_PATH|g" \
  "$ROOT/packaging/project-manager-servicemenu.desktop.in" \
  > "$HOME/.local/share/kio/servicemenus/project-manager-servicemenu.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$ICON_DIR" >/dev/null 2>&1 || true
fi

# --noincremental forza a relectura dos .desktop e das iconas novas.
if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
elif command -v kbuildsycoca5 >/dev/null 2>&1; then
  kbuildsycoca5 --noincremental >/dev/null 2>&1 || true
fi

echo "Integración KDE instalada para: $EXEC"
echo "Icona: $ICON_PATH"
