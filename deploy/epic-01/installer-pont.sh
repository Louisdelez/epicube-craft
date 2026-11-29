#!/bin/sh
# Installe ou met à jour le pont d'Epicube Craft sur Epic-01, avec une image déjà déposée sur la machine.
# À lancer en administrateur, depuis le dossier où ont été déposés ce script, compose.yml,
# epicube-pont.service et l'archive de l'image :
#
#   sudo sh installer-pont.sh epicube-craft-pont-20261129-roblox.tar.gz 20261129-roblox
#
# La première fois, une clé est tirée au hasard dans /srv/epicube/epicube-pont/pont.env : c'est le
# secret « epicube_pont » à donner à l'expérience Roblox (sudo cat /srv/epicube/epicube-pont/pont.env).
# En cas d'échec, l'ancienne image est remise en service.
set -eu

archive=${1:?archive de l\'image manquante}
version=${2:?version de l\'image manquante, ex. 20261129-roblox}
dossier=/srv/epicube/epicube-pont
compose=$dossier/compose.yml
env=$dossier/pont.env
sante=http://127.0.0.1:30890/pont/sante
ici=$(dirname "$0")

[ "$(id -u)" = 0 ] || { echo "À lancer avec sudo." >&2; exit 1; }
[ -f "$archive" ] || { echo "Archive introuvable : $archive" >&2; exit 1; }

gunzip -c "$archive" | docker load
docker image inspect "epicube-craft-pont:$version" >/dev/null

mkdir -p "$dossier"
chmod 700 "$dossier"
if [ ! -f "$env" ]; then
    umask 077
    printf 'PONT_CLE=%s\n' "$(head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 40)" > "$env"
    echo "Clé du pont créée dans $env."
fi
chmod 600 "$env"
# Le conteneur tourne sous l'utilisateur 10001 : il doit pouvoir lire sa configuration.
chown 10001:10001 "$env"

ancienne=
[ -f "$compose" ] && ancienne=$(sed -n 's/^ *image: *//p' "$compose" | head -1)
horodatage=$(date +%Y%m%d-%H%M%S)
[ -f "$compose" ] && cp -p "$compose" "$compose.avant-$horodatage"
sed "s|epicube-craft-pont:IMAGE|epicube-craft-pont:$version|" "$ici/compose.yml" > "$compose"
install -m 644 "$ici/epicube-pont.service" /etc/systemd/system/epicube-pont.service
systemctl daemon-reload
systemctl enable epicube-pont >/dev/null

attendre() {
    i=0
    while [ $i -lt 30 ]; do
        curl --fail --silent --max-time 3 "$sante" >/dev/null 2>&1 && return 0
        i=$((i + 1))
        sleep 2
    done
    return 1
}

systemctl restart epicube-pont
if attendre; then
    echo "Le pont répond avec epicube-craft-pont:$version."
    docker ps --filter name=epicube-pont --format '{{.Names}}  {{.Image}}  {{.Status}}'
    exit 0
fi

echo "Le pont ne répond pas." >&2
docker logs --tail 30 epicube-pont >&2 || true
if [ -n "$ancienne" ]; then
    echo "Retour à $ancienne." >&2
    cp -p "$compose.avant-$horodatage" "$compose"
    systemctl restart epicube-pont
fi
exit 1
