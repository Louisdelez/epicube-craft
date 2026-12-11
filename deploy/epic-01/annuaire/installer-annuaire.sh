#!/bin/sh
# Installe ou met a jour l'annuaire d'Epicube Craft sur Epic-01, avec l'archive de son image
# (construire-annuaire.sh). A lancer en administrateur depuis ce dossier :
#
#   sudo sh installer-annuaire.sh epicube-craft-annuaire-0.20.0.tar.gz 0.20.0
#
# En cas d'echec, l'ancienne image est remise en service.
set -eu

archive=${1:?archive de l\'image manquante}
version=${2:?version de l\'image manquante, ex. 0.20.0}
dossier=/srv/epicube/epicube-craft-annuaire
compose=$dossier/compose.yml
sante=http://127.0.0.1:30892/api/health
ici=$(dirname "$0")

[ "$(id -u)" = 0 ] || { echo "A lancer avec sudo." >&2; exit 1; }
[ -f "$archive" ] || { echo "Archive introuvable : $archive" >&2; exit 1; }

gunzip -c "$archive" | docker load
docker image inspect "epicube-craft-annuaire:$version" >/dev/null

# Les skins publies sont gardes ici ; le conteneur tourne sous l'utilisateur 10001.
mkdir -p "$dossier/donnees"
chown 10001:10001 "$dossier/donnees"
chmod 700 "$dossier/donnees"

ancienne=
[ -f "$compose" ] && ancienne=$(sed -n 's/^ *image: *//p' "$compose" | head -1)
horodatage=$(date +%Y%m%d-%H%M%S)
[ -f "$compose" ] && cp -p "$compose" "$compose.avant-$horodatage"
sed "s|epicube-craft-annuaire:IMAGE|epicube-craft-annuaire:$version|" "$ici/compose.yml" > "$compose"
install -m 644 "$ici/epicube-craft-annuaire.service" /etc/systemd/system/epicube-craft-annuaire.service
systemctl daemon-reload
systemctl enable epicube-craft-annuaire >/dev/null

attendre() {
    i=0
    while [ $i -lt 30 ]; do
        curl --fail --silent --max-time 3 "$sante" >/dev/null 2>&1 && return 0
        i=$((i + 1))
        sleep 2
    done
    return 1
}

systemctl restart epicube-craft-annuaire
if attendre; then
    echo "L'annuaire repond avec epicube-craft-annuaire:$version."
    docker ps --filter name=epicube-craft-annuaire --format '{{.Names}}  {{.Image}}  {{.Status}}'
    exit 0
fi

echo "L'annuaire ne repond pas." >&2
docker logs --tail 30 epicube-craft-annuaire >&2 || true
if [ -n "$ancienne" ]; then
    echo "Retour a $ancienne." >&2
    cp -p "$compose.avant-$horodatage" "$compose"
    systemctl restart epicube-craft-annuaire
fi
exit 1
