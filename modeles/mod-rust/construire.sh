#!/bin/sh
# Construit le mod : serveur.wasm et client.wasm dans ce dossier. Il faut Rust et sa cible WebAssembly :
#   rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
for part in serveur client; do
    cargo build --release --target wasm32-unknown-unknown --manifest-path "$part/Cargo.toml"
    cp "$part/target/wasm32-unknown-unknown/release/mon_mod_$part.wasm" "$part.wasm"
done
echo "Prêt : copiez ce dossier dans le dossier mods du jeu ou du serveur."
