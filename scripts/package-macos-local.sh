#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="OpenCanopy Theme Studio"
APP_DIR="$ROOT/dist/${APP_NAME}.app"
BIN="$ROOT/src-tauri/target/release/opencanopy-theme-studio"

if [[ ! -x "$BIN" ]]; then
  echo "Building release binary..."
  cargo build --release --manifest-path "$ROOT/src-tauri/Cargo.toml"
fi

rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources/resources"
cp "$BIN" "$APP_DIR/Contents/MacOS/opencanopy-theme-studio"
cp "$ROOT/src-tauri/icons/icon.icns" "$APP_DIR/Contents/Resources/icon.icns"
cp -R "$ROOT/src-tauri/resources/themes" "$APP_DIR/Contents/Resources/resources/"

cat > "$APP_DIR/Contents/Info.plist" << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleDisplayName</key><string>OpenCanopy Theme Studio</string>
  <key>CFBundleExecutable</key><string>opencanopy-theme-studio</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundleIdentifier</key><string>io.github.yangcheng811.opencanopy-theme-studio</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>OpenCanopy Theme Studio</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>1.0.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$APP_DIR"
echo "Packaged: $APP_DIR"
