#!/bin/sh
# Construit l'image de l'annuaire d'Epicube Craft sur Epic-01, depuis les sources d'une etiquette (ou d'un commit)
# publiee sur GitHub, puis l'enregistre en archive pour installer-annuaire.sh :
#
#   sh construire-annuaire.sh v0.20.0
#
# Donne epicube-craft-annuaire-0.20.0.tar.gz.
set -eu
etiquette=${1:?etiquette manquante, ex. v0.20.0}
version=${etiquette#v}
ici=$(cd "$(dirname "$0")" && pwd)
travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT
# `science` et `client/carte` (la carte des pays que lit `shared`) sont recents : les oter de la liste pour une etiquette d'avant.
curl -fsSL "https://codeload.github.com/Louisdelez/epicube-craft/tar.gz/$etiquette" \
    | tar -xz -C "$travail" --strip-components=1 \
        --wildcards '*/Cargo.toml' '*/Cargo.lock' '*/rust-toolchain.toml' '*/shared/*' '*/science/*' '*/modkit/*' '*/annuaire/*' '*/client/carte/*'
cp "$ici/Dockerfile" "$travail/Dockerfile"
docker build -q -t "epicube-craft-annuaire:$version" "$travail"
docker save "epicube-craft-annuaire:$version" | gzip > "$ici/epicube-craft-annuaire-$version.tar.gz"
echo "$ici/epicube-craft-annuaire-$version.tar.gz"
