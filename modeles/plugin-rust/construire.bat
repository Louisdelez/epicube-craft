@echo off
rem Construit plugin.wasm dans ce dossier. Il faut Rust et sa cible WebAssembly :
rem   rustup target add wasm32-unknown-unknown
cd /d "%~dp0"
cargo build --release --target wasm32-unknown-unknown || exit /b 1
copy /y "target\wasm32-unknown-unknown\release\mon_plugin_rust.wasm" "plugin.wasm" >nul
echo Pret : copiez ce dossier dans le dossier plugins du serveur.
