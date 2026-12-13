@echo off
rem Construit le mod : serveur.wasm et client.wasm dans ce dossier. Il faut Rust et sa cible WebAssembly :
rem   rustup target add wasm32-unknown-unknown
cd /d "%~dp0"
for %%p in (serveur client) do (
    cargo build --release --target wasm32-unknown-unknown --manifest-path "%%p\Cargo.toml" || exit /b 1
    copy /y "%%p\target\wasm32-unknown-unknown\release\mon_mod_%%p.wasm" "%%p.wasm" >nul
)
echo Pret : copiez ce dossier dans le dossier mods du jeu ou du serveur.
