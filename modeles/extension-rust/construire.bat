@echo off
rem Construit extension.wasm dans ce dossier. Il faut Rust et sa cible WebAssembly :
rem   rustup target add wasm32-unknown-unknown
cd /d "%~dp0"
cargo build --release --target wasm32-unknown-unknown || exit /b 1
copy /y "target\wasm32-unknown-unknown\release\mon_extension_rust.wasm" "extension.wasm" >nul
echo Pret : copiez ce dossier dans le dossier extensions du jeu.
