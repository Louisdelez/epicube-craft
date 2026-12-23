# Installer le service Terre (lot J8)

> Le guide pour un serveur neuf, du système vide au premier joueur sur la Terre. **Rien n'est en service aujourd'hui** : c'est à Louis de décider où et quand (décision 15).

## 1. Les trois morceaux

| Morceau | Programme | Ce qu'il fait | Ce qu'il garde |
|---|---|---|---|
| Le service Terre | `epicube-craft-terre` | lit la recette, calcule cubes et horizon, répond en HTTP | rien : il se relance sans rien perdre |
| Le serveur de partie | `epicube-craft-server` | fait jouer les gens, sauve ce qu'ils changent | le dossier `saves/<monde>` : **la seule chose à sauvegarder** |
| Le cache (facultatif) | nginx, ou un réseau de diffusion | garde les tuiles d'horizon déjà calculées, porte le HTTPS | des copies, jetables |

Les trois tiennent sur une seule machine pour commencer. Le service Terre peut servir plusieurs serveurs de partie.

## 2. Le matériel

Les tailles viennent des mesures de la [fiche 07](07-jeu-et-service.md#6-les-chiffres-mesurés), faites sur un Mac à 8 cœurs ; à revoir sur la vraie machine.

| Pour | Processeur | Mémoire |
|---|---|---|
| Quelques amis | 4 cœurs | 8 Go |
| Une quarantaine de joueurs éparpillés | 8 cœurs rapides | 16 Go |
| Davantage | une partie par tranche de 40 à 60 joueurs, et un service Terre commun de 16 cœurs ou plus | 1 à 2 Go par partie, 8 Go pour le service |

- **Le processeur** sert surtout à calculer le terrain neuf : c'est quand les joueurs arrivent ou voyagent qu'il travaille. Une partie, elle, tourne sur un seul fil : c'est la vitesse d'un cœur qui compte, pas leur nombre.

- **Disque** : la recette pèse **175 Go** (163 Gio), les niveaux d'horizon calculés d'avance **1 Go**. Il faut un SSD : elle se lit par petits morceaux, partout à la fois. Compter 250 Go avec le système, le cache et les sauvegardes ; **deux recettes à la fois** le jour d'une nouvelle version, donc 450 Go pour être tranquille.
- **Réseau** : voir les débits mesurés dans la [fiche 07](07-jeu-et-service.md#6-les-chiffres-mesurés).
- **Système** : Linux 64 bits. Les commandes ci-dessous sont pour Debian ou Ubuntu.

## 3. Installer

### Les programmes

Il faut Rust (`https://rustup.rs`), un compilateur C et les sources du jeu.

```bash
sudo apt install build-essential git curl
```

```bash
git clone <adresse du dépôt> epicube && cd epicube
```

```bash
cargo build --release --bin epicube-craft-terre --bin epicube-craft-server
```

Puis, l'utilisateur et les dossiers :

```bash
sudo useradd --system --home /srv/epicube --create-home epicube
```

```bash
sudo install -d -o epicube -g epicube /srv/epicube/recette /srv/epicube/horizon /srv/epicube/partie
```

```bash
sudo install -m 755 target/release/epicube-craft-terre target/release/epicube-craft-server /usr/local/bin/
```

### Les données

Depuis la machine qui a la recette, copier `recette/v1` et `horizon/v1` :

```bash
rsync -a --info=progress2 "/Volumes/Gdisk 500to/planete/recette/v1" serveur:/srv/epicube/recette/
```

```bash
rsync -a --info=progress2 "/Volumes/Gdisk 500to/planete/horizon/v1" serveur:/srv/epicube/horizon/
```

`rsync` reprend là où il s'est arrêté : le relancer après une coupure. Le dossier d'une version s'appelle toujours `v1`, `v2`… et contient `manifeste.json`.

### La clé

Les serveurs de partie prouvent qui ils sont avec une clé partagée. Sans elle, n'importe qui peut faire calculer des cubes au service. L'horizon, lui, reste ouvert à tous.

```bash
sudo sh -c 'umask 077; echo "EPICUBE_TERRE_CLE=$(openssl rand -hex 24)" > /etc/epicube-terre.env'
```

### Les services

`/etc/systemd/system/epicube-terre.service` :

```ini
[Unit]
Description=Service Terre d'EpicubeCraft
After=network.target

[Service]
User=epicube
EnvironmentFile=/etc/epicube-terre.env
ExecStart=/usr/local/bin/epicube-craft-terre --port 25680 --recette /srv/epicube/recette/v1 --horizon /srv/epicube/horizon/v1
Restart=always
RestartSec=2
LimitNOFILE=65536
ProtectSystem=strict
ReadOnlyPaths=/srv/epicube/recette /srv/epicube/horizon
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
```

`/etc/systemd/system/epicube-partie.service` :

```ini
[Unit]
Description=Serveur de partie EpicubeCraft
After=epicube-terre.service

[Service]
User=epicube
WorkingDirectory=/srv/epicube/partie
EnvironmentFile=/etc/epicube-terre.env
Environment=EPICUBE_TERRE=http://127.0.0.1:25680
ExecStart=/usr/local/bin/epicube-craft-server --port 25600 --world terre --pays terre --sans-annuaire
KillSignal=SIGINT
TimeoutStopSec=120
Restart=always
LimitNOFILE=65536

[Install]
WantedBy=multi-user.target
```

`--pays terre` fait naître les joueurs sur la Terre, au hasard sur une terre tempérée. Pour que chacun choisisse sur la carte du monde, créer un fichier vide `saves/terre/naissance_choisie`. `--sans-annuaire` : la partie ne se montre à personne ; l'enlever le jour où Louis veut l'ouvrir.

```bash
sudo systemctl daemon-reload && sudo systemctl enable --now epicube-terre epicube-partie
```

### Vérifier

```bash
curl http://127.0.0.1:25680/sante
```

Doit répondre `ok`. Puis `journalctl -u epicube-partie` doit dire « Serveur Epicube Craft en ecoute sur le port 25600 ».

### Le cache et le HTTPS

Tant que rien n'est devant, les joueurs reçoivent l'horizon par le serveur de partie, et tout marche. Avec un cache, ils le prennent directement : c'est ce qui évite de recalculer la même tuile pour chacun. Dans nginx :

```nginx
proxy_cache_path /var/cache/nginx/terre levels=1:2 keys_zone=terre:50m max_size=50g inactive=1y use_temp_path=off;

server {
    listen 443 ssl;
    http2 on;
    server_name terre.exemple.ch;
    # ssl_certificate et ssl_certificate_key : certbot les ajoute.

    # Seul l'horizon est public. Les cubes, les chiffres et les versions restent sur la machine.
    location ~ ^/[0-9a-f.]+/horizon/ {
        proxy_pass http://127.0.0.1:25680;
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        proxy_cache terre;
        proxy_cache_lock on;
        proxy_cache_use_stale error timeout http_500 http_503;
        proxy_cache_valid 200 301 1y;
    }
    location / { return 404; }
}
```

Puis, dans `epicube-partie.service`, `Environment=EPICUBE_HORIZON_URL=https://terre.exemple.ch`, et relancer la partie. Un réseau de diffusion se met devant de la même façon : chaque adresse d'horizon répond toujours la même chose, et le dit (`Cache-Control: immutable`).

**Le pare-feu** n'ouvre que 25600 (le jeu) et 443 (l'horizon). Le port 25680 n'écoute que sur la machine ; si le service est ailleurs, le mettre sur un réseau privé (`--ecoute 10.0.0.2`) : il parle en HTTP simple, la clé y passe en clair.

## 4. Sauvegarder

| Quoi | Comment |
|---|---|
| `/srv/epicube/partie/saves` | **chaque nuit**, vers une autre machine ; garder sept jours et quatre semaines |
| `/etc/epicube-terre.env`, les deux fichiers systemd | une fois, et à chaque changement |
| la recette, l'horizon | rien : ils sont sur le SSD de Louis, et se refont avec `planete-prep` |
| le service Terre, le cache | rien |

Le fichier `d7_cubes.base` d'une partie est un journal où l'on n'écrit qu'à la fin : une copie faite pendant que le jeu tourne est lisible, au pire il y manque les dernières secondes. **`d7_editions.json` va avec lui** : il dit de quelle version de la recette vient le terrain autour de chaque construction. Restaurer l'un sans l'autre déplacerait le sol sous les maisons.

```bash
rsync -a /srv/epicube/partie/saves/ sauvegarde:/epicube/$(date +%F)/
```

## 5. Surveiller

- **`/sante`** répond `ok` si la recette se lit encore, 503 sinon : à interroger chaque minute.
- **`/chiffres`** (avec l'en-tête `X-Epicube-Cle`) donne, au format de Prometheus, les demandes, les octets et le temps par sorte, les refus, les connexions et la file d'attente (`terre_attente`). S'alarmer si `terre_attente` reste au-dessus de 100 pendant cinq minutes : il manque des cœurs, ou un cache.
- **La partie** : `EPICUBE_CHRONO_SERVEUR=1` écrit le temps de chaque étape de son tour de jeu ; au-delà de 50 ms, le jeu ralentit.
- **Le disque** : la place, et l'usure du SSD (`smartctl -a`).

## 6. Si ça tombe

| Ce qui tombe | Ce que voient les joueurs | Quoi faire |
|---|---|---|
| Le service Terre | le jeu continue là où le terrain est déjà chargé ; dès qu'il faut un terrain nouveau, **la partie s'arrête et attend**, puis reprend toute seule. Rien ne se perd : elle n'invente jamais un terrain, donc n'en sauve jamais un faux | systemd le relance en deux secondes ; sinon `journalctl -u epicube-terre` |
| Le service, au démarrage de la partie | une partie qui commence sur la Terre attend le service pour s'ouvrir ; les autres s'ouvrent, leur Terre reste fermée tant qu'il manque | relancer le service |
| Le serveur de partie | tout le monde est déconnecté ; au plus les dernières secondes se perdent | systemd le relance |
| Le cache | l'horizon revient par le serveur de partie, plus lentement | relancer nginx ; son dossier peut être vidé |
| Le disque de la recette | `/sante` répond 503 | recopier la recette ; `empreintes.txt` dit si chaque fichier est entier |

## 7. Une nouvelle version de la recette

1. Copier `v2` à côté de `v1`, **sans toucher à `v1`** : les parties en ont besoin autour de leurs constructions.
2. Mettre `--recette /srv/epicube/recette/v2` (et l'horizon `v2`), relancer le service, puis chaque partie.
3. À sa réouverture, une partie passe toute seule à la v2 : elle garde l'ancien terrain à moins de 48 m de ce qui a été changé (et des joueurs absents), le mélange au nouveau sur 64 m, et prend le nouveau partout ailleurs.
4. Garder `v1` tant qu'un `d7_editions.json` la cite. Si elle manque, la Terre de cette partie reste fermée plutôt que de s'abîmer.

Revenir en arrière demande la sauvegarde d'avant : sauvegarder `saves` avant l'étape 2.
