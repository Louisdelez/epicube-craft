#!/bin/sh
# Installe ou met à jour la version web d'Epicube Craft sur Epic-01, avec une image déjà déposée.
# À lancer en administrateur, depuis le dossier où ont été déposés ce script, compose.yml,
# epicube-craft-web.service et l'archive de l'image :
#
#   sudo sh installer-web.sh epicube-craft-web-20261130.tar.gz 20261130
#
# En cas d'échec, l'ancienne image est remise en service.
set -eu

archive=${1:?archive de l\'image manquante}
version=${2:?version de l\'image manquante, ex. 20261130}
dossier=/srv/epicube/epicube-craft-web
compose=$dossier/compose.yml
sante=http://127.0.0.1:30891/sante
ici=$(dirname "$0")

[ "$(id -u)" = 0 ] || { echo "À lancer avec sudo." >&2; exit 1; }
[ -f "$archive" ] || { echo "Archive introuvable : $archive" >&2; exit 1; }

gunzip -c "$archive" | docker load
docker image inspect "epicube-craft-web:$version" >/dev/null

mkdir -p "$dossier"
chmod 755 "$dossier"

ancienne=
[ -f "$compose" ] && ancienne=$(sed -n 's/^ *image: *//p' "$compose" | head -1)
horodatage=$(date +%Y%m%d-%H%M%S)
[ -f "$compose" ] && cp -p "$compose" "$compose.avant-$horodatage"
sed "s|epicube-craft-web:IMAGE|epicube-craft-web:$version|" "$ici/compose.yml" > "$compose"
install -m 644 "$ici/epicube-craft-web.service" /etc/systemd/system/epicube-craft-web.service
systemctl daemon-reload
systemctl enable epicube-craft-web >/dev/null

attendre() {
    i=0
    while [ $i -lt 30 ]; do
        curl --fail --silent --max-time 3 "$sante" >/dev/null 2>&1 && return 0
        i=$((i + 1))
        sleep 2
    done
    return 1
}

systemctl restart epicube-craft-web
if attendre; then
    echo "Le jeu web répond avec epicube-craft-web:$version."
    docker ps --filter name=epicube-craft-web --format '{{.Names}}  {{.Image}}  {{.Status}}'
    exit 0
fi

echo "Le jeu web ne répond pas." >&2
docker logs --tail 30 epicube-craft-web >&2 || true
if [ -n "$ancienne" ]; then
    echo "Retour à $ancienne." >&2
    cp -p "$compose.avant-$horodatage" "$compose"
    systemctl restart epicube-craft-web
fi
exit 1
