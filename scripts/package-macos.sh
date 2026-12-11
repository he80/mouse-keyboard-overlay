#!/usr/bin/env bash
set -euo pipefail

# Build & Package KeyPulse Studio for macOS (.app bundle + portable .tar.gz)
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

ARCH="${1:-$(uname -m)}"
echo "Building KeyPulse Studio (macOS $ARCH)..."
cargo build --release --package overlay-app

APP_DIR="$ROOT/dist/KeyPulseStudio-macos-$ARCH/KeyPulse Studio.app"
rm -rf "$ROOT/dist/KeyPulseStudio-macos-$ARCH"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$ROOT/target/release/keypulse-overlay" "$APP_DIR/Contents/MacOS/keypulse-overlay"
chmod +x "$APP_DIR/Contents/MacOS/keypulse-overlay"
cp -R "$ROOT/assets" "$APP_DIR/Contents/MacOS/assets"

cat > "$APP_DIR/Contents/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>KeyPulse Studio</string>
  <key>CFBundleDisplayName</key>
  <string>KeyPulse Studio</string>
  <key>CFBundleIdentifier</key>
  <string>com.keypulse.studio</string>
  <key>CFBundleVersion</key>
  <string>1.0.0</string>
  <key>CFBundleShortVersionString</key>
  <string>1.0.0</string>
  <key>CFBundleExecutable</key>
  <string>keypulse-overlay</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSInputMonitoringUsageDescription</key>
  <string>KeyPulse Studio displays your live keystrokes and mouse actions on screen for tutorials and recordings.</string>
</dict>
</plist>
EOF

cat > "$ROOT/dist/KeyPulseStudio-macos-$ARCH/README-macOS.txt" << 'EOF'
KeyPulse Studio for macOS
=========================
1. Drag "KeyPulse Studio.app" to Applications (or run directly from this folder).
2. On first launch, macOS will ask for Input Monitoring & Accessibility permissions:
   System Settings -> Privacy & Security -> Input Monitoring & Accessibility -> enable KeyPulse Studio.
3. Right-click the overlay card (or click the keyboard icon) to open Settings Studio.
   Shortcuts work with both Ctrl+Alt and Cmd+Alt!
EOF

TAR_PATH="$ROOT/dist/KeyPulseStudio-macos-$ARCH.tar.gz"
rm -f "$TAR_PATH"
tar -czf "$TAR_PATH" -C "$ROOT/dist" "KeyPulseStudio-macos-$ARCH"

echo "Packaged macOS release: $TAR_PATH"
