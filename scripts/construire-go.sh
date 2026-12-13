#!/bin/sh
# Construit tous les programmes Go du depot en WebAssembly : les modes de jeu (mod.wasm), les extensions du jeu
# (extension.wasm), les modeles, les exemples et les programmes d'essai. Il faut Go 1.24 ou plus.
#
#   scripts/construire-go.sh            tout
#   scripts/construire-go.sh modes/uhc  un seul dossier
#
# Les .wasm sont gardes dans le depot (le jeu et ses essais s'en servent sans Go) ; -trimpath les rend identiques
# d'une machine a l'autre.
set -e
cd "$(dirname "$0")/.."
export GOOS=wasip1 GOARCH=wasm GOFLAGS=-trimpath

# build <dossier> <fichier produit>
build() {
	go build -buildmode=c-shared -ldflags="-s -w" -o "$1/$2" "./$1"
	echo "  $1/$2"
}

# Le fichier que produit un dossier : celui que le jeu y lit.
target() {
	if [ -f "$1/plugin.json" ]; then echo plugin.wasm
	elif [ -f "$1/extension.json" ]; then echo extension.wasm
	else echo mod.wasm
	fi
}

if [ $# -gt 0 ]; then
	for d in "$@"; do build "${d%/}" "$(target "${d%/}")"; done
	exit 0
fi
for d in modes/*/ extensions-du-jeu/*/ modeles/*-go/ exemples/*/*/ essais-go/*/; do
	d=${d%/}
	[ -d "$d" ] || continue
	ls "$d"/*.go >/dev/null 2>&1 || continue
	build "$d" "$(target "$d")"
done
