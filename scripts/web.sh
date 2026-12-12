#!/bin/sh
# Construit la version web d'Epicube Craft (une application installable, « PWA ») dans dist/web/.
#
# Il faut la cible de Rust (rustup target add wasm32-unknown-unknown) et wasm-bindgen
# (cargo install wasm-bindgen-cli, a la meme version que dans Cargo.lock).
#
# Le dossier produit est servi tel quel a la racine de https://craft.epicube.ch (deploy/epic-01/web/) :
# le jeu y rejoint les parties par la passerelle de l'annuaire d'Epicube Craft, que le frontal relaie sous /api/.
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' web/Cargo.toml | head -1)
out=dist/web
rm -rf "$out"
mkdir -p "$out/audio/musique"

# EPICUBE_ESSAI=1 : une construction rapide, pour essayer une modification (le jeu est plus gros et plus lent).
if [ -n "${EPICUBE_ESSAI:-}" ]; then
    cargo build -p epicube-craft-web --target wasm32-unknown-unknown
    built=target/wasm32-unknown-unknown/debug/epicube_craft_web.wasm
else
    cargo build --release -p epicube-craft-web --target wasm32-unknown-unknown
    built=target/wasm32-unknown-unknown/release/epicube_craft_web.wasm
fi
wasm-bindgen --target web --no-typescript --out-dir "$out" "$built"

cp web/page/index.html web/page/page.js web/page/maillage.js web/page/page.css web/page/lua.js web/page/fengari-web.js web/page/manifest.webmanifest "$out/"
sed "s/__VERSION__/$version-$(date +%s)/" web/page/sw.js > "$out/sw.js"
sips -Z 192 client/icon/icon-512.png --out "$out/icone-192.png" >/dev/null 2>&1 || cp client/icon/icon-256.png "$out/icone-192.png"
cp client/icon/icon-512.png "$out/icone-512.png"

# Les sons : bruitages et ambiances en deux archives, la musique morceau par morceau, a la demande.
python3 - "$out" <<'PY'
import os, struct, sys
out = sys.argv[1]
for kind in ("sfx", "ambiance"):
    with open(f"{out}/audio/{kind}.pak", "wb") as pak:
        for name in sorted(os.listdir(f"audio/{kind}")):
            if name.rsplit(".", 1)[-1] not in ("ogg", "wav", "mp3", "flac"):
                continue
            data = open(f"audio/{kind}/{name}", "rb").read()
            raw = name.encode()
            pak.write(struct.pack("<H", len(raw)) + raw + struct.pack("<I", len(data)) + data)
tracks = sorted(n for n in os.listdir("audio/musique") if n.rsplit(".", 1)[-1] in ("ogg", "wav", "mp3", "flac"))
open(f"{out}/audio/musique.txt", "w").write("\n".join(tracks) + "\n")
PY
cp audio/musique/*.ogg audio/musique/*.mp3 audio/musique/*.flac audio/musique/*.wav "$out/audio/musique/" 2>/dev/null || true
cp audio/CREDITS.md "$out/audio/"

# Le code part compresse : le serveur web sert le .gz a qui le demande.
gzip -9 -k "$out/epicube_craft_web_bg.wasm" "$out/epicube_craft_web.js" "$out/fengari-web.js"
echo "Version web $version : $(du -sh "$out" | cut -f1) dans $out ($(du -h "$out/epicube_craft_web_bg.wasm.gz" | cut -f1) de code compresse)"
