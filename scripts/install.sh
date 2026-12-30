#!/usr/bin/env sh
set -eu

REPO="gustavofvs/monzaire"
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS-$ARCH" in
  Darwin-arm64) PLATFORM="macos-arm64"; INSTALL_DIR="$HOME/Applications/Monzaire" ;;
  Darwin-x86_64) PLATFORM="macos-arm64"; INSTALL_DIR="$HOME/Applications/Monzaire"; echo "Nota: pacote nativo disponível é macos-arm64 (Rosetta não aplicável)." ;;
  Linux-x86_64) PLATFORM="linux-x64"; INSTALL_DIR="$HOME/.local/share/monzaire/app" ;;
  *) echo "Plataforma não suportada automaticamente: $OS-$ARCH"; exit 1 ;;
esac

echo "Consultando última release de $REPO ($PLATFORM)..."
TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | node -e "const d=JSON.parse(require('fs').readFileSync(0,'utf8'));console.log(d.tag_name||'')" 2>/dev/null || curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | grep -m1 '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/')"
[ -n "$TAG" ] || { echo "Nenhuma release encontrada."; exit 1; }

URL="https://github.com/$REPO/releases/download/$TAG/Monzaire-$PLATFORM.tar.gz"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Baixando $URL..."
curl -fL "$URL" -o "$TMP/monzaire.tar.gz"

rm -rf "$INSTALL_DIR"
mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP/monzaire.tar.gz" -C "$INSTALL_DIR" --strip-components=1 2>/dev/null || tar -xzf "$TMP/monzaire.tar.gz" -C "$INSTALL_DIR"
chmod +x "$INSTALL_DIR/monzaire" "$INSTALL_DIR/runtime/node" 2>/dev/null || true

printf '{"version":"%s","platform":"%s"}\n' "$TAG" "$PLATFORM" > "$INSTALL_DIR/version.json"

if [ "$OS" = "Linux" ]; then
  mkdir -p "$HOME/.local/share/applications"
  cat > "$HOME/.local/share/applications/monzaire.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Monzaire
Exec="$INSTALL_DIR/monzaire"
Path="$INSTALL_DIR"
Categories=Game;Simulation;
Terminal=false
EOF
else
  APP_DIR="$HOME/Applications/Monzaire.app"
  rm -rf "$APP_DIR"
  mkdir -p "$APP_DIR/Contents/MacOS"
  cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>Monzaire</string>
  <key>CFBundleIdentifier</key>
  <string>com.monzaire.game</string>
  <key>CFBundleName</key>
  <string>Monzaire</string>
  <key>CFBundleDisplayName</key>
  <string>Monzaire</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleVersion</key>
  <string>$TAG</string>
  <key>CFBundleShortVersionString</key>
  <string>${TAG#v}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF
  cat > "$APP_DIR/Contents/MacOS/Monzaire" <<EOF
#!/bin/sh
cd "$INSTALL_DIR" && exec "$INSTALL_DIR/monzaire"
EOF
  chmod +x "$APP_DIR/Contents/MacOS/Monzaire"
fi

echo "Monzaire $TAG instalado em $INSTALL_DIR!"
