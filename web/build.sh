#!/usr/bin/env bash
# Assemble le site de documentation dans dist/site : pages, captures et démonstration.
# Prérequis : la cible wasm32-unknown-unknown et wasm-bindgen, à la version de Cargo.lock.
set -euo pipefail

cd "$(dirname "$0")/.."

readonly output=dist/site
# Le lien conserve la section qui décrit les fonctions Wasm employées ; elle guide wasm-bindgen.
CARGO_PROFILE_RELEASE_STRIP=none cargo build --locked --release --package hdg-nm-web --target wasm32-unknown-unknown
rm -rf "$output"
mkdir -p "$output"
cp -r docs/site/. "$output/"
cp -r docs/captures "$output/captures"
cp data/hdg-nm.svg "$output/icone.svg"
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir "$output/demo" \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/hdg_nm_web.wasm"
echo "Site prêt : python3 -m http.server --directory $output"
