#!/bin/zsh
# Builds LibreCorsa's live HUD page (src/app/hud-live in the local LibreCorsa checkout) and copies it into Monzaire's
# user data folder, where the game serves it to the web layer it draws over its window. AGPL-3.0, as LibreCorsa.
set -e
LC=${LIBRECORSA:-$HOME/LibreCorsa/librecorsa}
OUT="$HOME/Library/Application Support/Monzaire/hud"
# The page itself is kept here (tools/hud-live) and copied into the LibreCorsa checkout to build
mkdir -p "$LC/src/app/hud-live"
cp "$(dirname "$0")/hud-live/"*.tsx "$LC/src/app/hud-live/"
(cd "$LC" && npx next build >/dev/null)
rm -rf "$OUT"; mkdir -p "$OUT"
cp "$LC/out/hud-live.html" "$OUT/index.html"
cp -R "$LC/out/_next" "$OUT/_next"
echo "HUD page copied to $OUT"
