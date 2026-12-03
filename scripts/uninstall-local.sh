#!/usr/bin/env bash
set -euo pipefail

rm -f "$HOME/.local/bin/project-manager"
rm -f "$HOME/.local/share/applications/project-manager.desktop"
rm -f "$HOME/.local/share/kio/servicemenus/project-manager-servicemenu.desktop"
rm -f "$HOME/.local/share/icons/hicolor/32x32/apps/project-manager.png"
rm -f "$HOME/.local/share/icons/hicolor/128x128/apps/project-manager.png"
rm -f "$HOME/.local/share/icons/hicolor/256x256/apps/project-manager.png"
rm -f "$HOME/.local/share/icons/hicolor/512x512/apps/project-manager.png"
rm -f "$HOME/.local/share/icons/hicolor/scalable/apps/project-manager.svg"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 >/dev/null 2>&1 || true
elif command -v kbuildsycoca5 >/dev/null 2>&1; then
  kbuildsycoca5 >/dev/null 2>&1 || true
fi

echo "Instalación local eliminada. A base de datos de Project Manager non se toca."
