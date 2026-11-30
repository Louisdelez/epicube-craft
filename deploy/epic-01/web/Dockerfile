# La version web d'Epicube Craft (application installable) : des fichiers, servis par nginx.
# À bâtir depuis la racine du dépôt, après `sh scripts/web.sh` (dist/ n'entre pas dans le contexte
# ordinaire : le dossier du jeu est donné à part) :
#
#   docker build --platform linux/amd64 --build-context jeu=dist/web -t epicube-craft-web:AAAAMMJJ deploy/epic-01/web
FROM nginxinc/nginx-unprivileged:1.27-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=jeu . /usr/share/nginx/html/
