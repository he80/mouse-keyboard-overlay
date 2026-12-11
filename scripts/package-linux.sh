#!/usr/bin/env bash
set -euo pipefail

# Build & Package KeyPulse Studio for Linux (X11 & Wayland portable .tar.gz + .desktop launcher)
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

ARCH="${1:-$(uname -m)}"
echo "Building KeyPulse Studio (Linux $ARCH)..."
cargo build --release --package overlay-app

OUT_DIR="$ROOT/dist/KeyPulseStudio-linux-$ARCH"
rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

cp "$ROOT/target/release/keypulse-overlay" "$OUT_DIR/keypulse-overlay"
chmod +x "$OUT_DIR/keypulse-overlay"
cp -R "$ROOT/assets" "$OUT_DIR/assets"

cat > "$OUT_DIR/keypulse-studio.desktop" << 'EOF'
[Desktop Entry]
Type=Application
Name=KeyPulse Studio
Comment=Lightweight Mouse & Keyboard Input Overlay (X11 & Wayland)
Exec=./keypulse-overlay
Terminal=false
Categories=AudioVideo;Utility;
EOF

cat > "$OUT_DIR/README-Linux.txt" << 'EOF'
KeyPulse Studio for Linux (X11 & Wayland)
=========================================
1. Global keyboard & mouse capture reads /dev/input/event* directly (works on BOTH Wayland & X11).
   Grant your user read permission once:
       sudo usermod -aG input $USER
   Then log out and back in once.
2. Run:
       ./keypulse-overlay
3. Right-click the overlay card (or click the keyboard icon / press Ctrl+Alt+S) to open Settings Studio.
4. Optional for Per-App Auto-Profile Switching:
   - X11: install `xdotool`
   - Hyprland: uses `hyprctl` automatically
EOF

TAR_PATH="$ROOT/dist/KeyPulseStudio-linux-$ARCH.tar.gz"
rm -f "$TAR_PATH"
tar -czf "$TAR_PATH" -C "$ROOT/dist" "KeyPulseStudio-linux-$ARCH"

echo "Packaged Linux release: $TAR_PATH"
