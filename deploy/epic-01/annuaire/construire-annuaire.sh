#!/bin/sh
# Construit l'image de l'annuaire d'Epicube Craft sur Epic-01, depuis les sources d'une etiquette publiee
# sur GitHub, puis l'enregistre en archive pour installer-annuaire.sh :
#
#   sh construire-annuaire.sh v0.20.0
#
# Donne epicube-craft-annuaire-0.20.0.tar.gz, et le pont pour Linux (epicube-craft-pont-linux-x86_64),
# construit dans la meme etape.
set -eu
etiquette=${1:?etiquette manquante, ex. v0.20.0}
version=${etiquette#v}
ici=$(cd "$(dirname "$0")" && pwd)
travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT
curl -fsSL "https://codeload.github.com/Louisdelez/epicube-craft/tar.gz/$etiquette" \
    | tar -xz -C "$travail" --strip-components=1 \
        --wildcards '*/Cargo.toml' '*/Cargo.lock' '*/rust-toolchain.toml' '*/shared/*' '*/modkit/*' '*/annuaire/*' '*/pont/*' '*/vendor/*'
cp "$ici/Dockerfile" "$travail/Dockerfile"
docker build -q -t "epicube-craft-annuaire:$version" "$travail"
docker build -q --target construction -t "epicube-craft-construction:$version" "$travail"
boite=$(docker create "epicube-craft-construction:$version")
docker cp "$boite:/src/target/release/epicube-craft-pont" "$ici/epicube-craft-pont-linux-x86_64"
docker rm "$boite" >/dev/null
docker save "epicube-craft-annuaire:$version" | gzip > "$ici/epicube-craft-annuaire-$version.tar.gz"
echo "$ici/epicube-craft-annuaire-$version.tar.gz"
