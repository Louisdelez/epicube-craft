#!/bin/sh
# Construit extension.wasm dans ce dossier. Il faut Rust et sa cible WebAssembly :
#   rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/mon_extension_rust.wasm extension.wasm
echo "Prêt : copiez ce dossier dans le dossier extensions du jeu."
