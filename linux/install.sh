#!/usr/bin/env bash
# SlaxxCOPY – install the normal Linux app (no root needed)
# Done by IT-DUMMKOPFEN – GPL-3.0-or-later
#
# Copies SlaxxCOPY to ~/IT-Dummkopfen/SlaxxCOPY and adds it to the start menu.
#   ./install.sh            install / update
#   ./install.sh --remove   uninstall
set -euo pipefail

APP=SlaxxCOPY
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEST="$HOME/IT-Dummkopfen/$APP"
DESKTOP="${XDG_DATA_HOME:-$HOME/.local/share}/applications/slaxxcopy.desktop"

de() { [[ "${LANG:-}" == de* ]]; }
say() { if de; then echo "$1"; else echo "$2"; fi; }

if [[ "${1:-}" == "--remove" || "${1:-}" == "--uninstall" ]]; then
  rm -rf "$DEST" "$DESKTOP"
  rmdir "$HOME/IT-Dummkopfen" 2>/dev/null || true
  command -v update-desktop-database >/dev/null && update-desktop-database "$(dirname "$DESKTOP")" 2>/dev/null || true
  say "SlaxxCOPY wurde entfernt." "SlaxxCOPY has been removed."
  exit 0
fi

if [[ "$SRC" != "$DEST" ]]; then
  mkdir -p "$DEST"
  cp -f "$SRC/slaxxcopy" "$SRC/slaxxcopy.png" "$SRC/install.sh" "$DEST/"
  cp -f "$SRC"/LIESMICH.txt "$SRC"/LICENSE "$DEST/" 2>/dev/null || true
fi
chmod +x "$DEST/slaxxcopy" "$DEST/install.sh"

mkdir -p "$(dirname "$DESKTOP")"
cat > "$DESKTOP" <<DESK
[Desktop Entry]
Type=Application
Name=SlaxxCOPY
GenericName=SD Card Image Writer
GenericName[de]=SD-Karten-Image-Schreiber
Comment=Write images to SD cards and create images from SD cards
Comment[de]=Images auf SD-Karten schreiben und von SD-Karten erstellen
Exec="$DEST/slaxxcopy"
Icon=$DEST/slaxxcopy.png
Terminal=false
Categories=Utility;System;
Keywords=SD;image;img;iso;raspberry;usb;
StartupWMClass=slaxxcopy
DESK
chmod +x "$DESKTOP"
command -v update-desktop-database >/dev/null && update-desktop-database "$(dirname "$DESKTOP")" 2>/dev/null || true

# check the system libraries SlaxxCOPY needs
missing=()
ldconfig -p 2>/dev/null | grep -q 'libwebkit2gtk-4.1.so.0' || missing+=(libwebkit2gtk-4.1-0)
command -v udisksctl >/dev/null || missing+=(udisks2)

say "SlaxxCOPY ist installiert: $DEST" "SlaxxCOPY is installed: $DEST"
say "Starten über das Startmenü (Zubehör / Systemwerkzeuge) oder: $DEST/slaxxcopy" \
    "Start it from the menu (Accessories / System) or: $DEST/slaxxcopy"
if (( ${#missing[@]} )); then
  echo
  say "Es fehlen noch Pakete. Bitte installieren mit:" "Some packages are missing. Please install them with:"
  echo "  sudo apt install ${missing[*]}"
fi
