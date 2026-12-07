# Epicube Craft dans Roblox

Les joueurs de Roblox jouent dans les mêmes parties que ceux des autres plateformes. Roblox n'exécute aucun programme venu d'ailleurs : le jeu n'y est pas « porté », il y est **affiché**. La partie reste une vraie partie d'Epicube Craft, hébergée par un joueur sur ordinateur, téléphone ou tablette ; l'expérience Roblox en est une fenêtre.

```
joueur Roblox ── expérience Roblox ══ requêtes web ══ le pont ── connexion du jeu ── la partie
                 (roblox/)                            (pont/)                        (un joueur l'héberge)
```

Trois morceaux :

- **Le pont** (`pont/`, programme `epicube-craft-pont`) tourne à côté d'Epicube Hub. Pour la partie, chaque joueur du pont est un joueur ordinaire ; pour Roblox, le pont est un service web. Un serveur Roblox ne peut ouvrir aucune connexion directe : il échange avec le pont quatre fois par seconde.
- **L'expérience** (`roblox/`) : un script côté serveur qui parle au pont, garde les tranches du monde et place les joueurs, et des scripts côté joueur qui dessinent le monde où il se trouve (la surface, Yomi ou Takamagahara : deux joueurs d'une même salle peuvent être dans deux mondes), et lui font viser, casser, poser, choisir une case et envoyer une phrase.
- **Le jeu** lui-même n'a rien de spécial à faire : il sait seulement que ces joueurs viennent de Roblox, et l'affiche (voir « Plateformes »).

## Les règles que l'on s'impose

Relier Roblox à d'autres plateformes est peu courant. On applique donc des règles plus strictes que celles de Roblox, dans le pont **et** dans l'expérience :

| Sujet | Règle |
|---|---|
| Chat écrit | Aucun texte libre ne traverse, dans aucun sens. Seulement douze phrases toutes faites, écrites dans l'expérience, qui voyagent par leur numéro. Entre joueurs Roblox, le chat reste celui de Roblox. |
| Âge | Un joueur à qui Roblox ne permet pas de discuter (`TextChatService:CanUserChatAsync`) ne voit ni n'envoie les phrases toutes faites. |
| Voix | Aucune voix ne traverse. Le vocal est celui de Roblox, avec sa propre vérification d'âge. |
| Pseudos | Les joueurs d'ailleurs s'appellent « Explorateur N » dans Roblox ; les joueurs Roblox s'appellent « Roblox_1234 » ailleurs. Aucun nom choisi par un joueur ne traverse. |
| Données | Aucun identifiant Roblox ne sort : le pont ne connaît qu'un jeton tiré au hasard à chaque visite. |
| Textes de la partie | Noms des parties, raisons de refus, messages du serveur : tout texte libre s'arrête au pont. Dans Roblox, une partie se choisit par son numéro, son mode de jeu (un nom écrit dans l'expérience, jamais celui donné par l'hôte) et son nombre de joueurs. |
| Liens | Aucun lien ni invitation vers l'extérieur dans l'expérience. |
| Accès | Le pont n'obéit qu'à qui présente sa clé, et ne se connecte qu'aux parties publiques de l'annuaire. |

Ce que cela laisse passer : le monde, les positions, les gestes (casser, poser, frapper), la vie, le contenu du sac (des numéros d'objets et des nombres ; leurs noms sont écrits dans l'expérience), l'heure, et le numéro des phrases toutes faites.

## Ce qui fonctionne, ce qui manque

Fonctionne : choisir sa partie parmi celles qui sont ouvertes, et en changer en cours de jeu (bouton « Parties »), entrer dans la partie, voir le monde avec les vraies textures du jeu, son ciel (dégradé, coucher orange, nuit étoilée, soleil et lune), sa lumière (sans ombres portées, bleutée la nuit) et son brouillard couleur d'horizon, l'écran du jeu (barre rapide, cœurs, onigiris, viseur, nom de l'objet tenu, fenêtres « Inventaire » et « Recettes », info-bulles, boutons), dessiné avec ses couleurs, sa police à points et ses icônes (les blocs en petits cubes), le nom des joueurs au-dessus de leur tête avec le logo de leur plateforme, les sons du jeu (pas selon la matière foulée, casse et pose des blocs, coups, voix des créatures, sons de la partie et des mods, interface, ambiances de jour, de nuit, de grotte, de vent, de Yomi, sous l'eau, et du feu, de l'eau et de la lave tout près, musiques de chaque monde et du boss), les trois mondes avec leur ciel, leur brouillard et leur lumière, monter en chariot, s'y déplacer, voir les créatures avec leurs modèles du jeu, et tous les joueurs, ceux de Roblox compris, avec le modèle du joueur du jeu et son skin par défaut (les membres se balancent en marchant), la plateforme de chacun, l'heure du jour, casser des blocs (en gardant le bouton enfoncé, avec la même durée qu'ailleurs) et en poser, ramasser, la barre rapide, le sac de 36 cases (touche E ou bouton « Sac » : déplacer, partager une pile, jeter avec Q), la fabrication (la liste des recettes dont on a les ingrédients ; celles de l'établi s'ouvrent devant un établi), toutes les fenêtres du jeu (inventaire avec l'armure, la grille 2 × 2 et le personnage en volume, établi, four, coffre, marchand, autel d'enchantement, enclume), la palette du mode créatif, la barre d'expérience, l'objet tenu en main et l'armure portée, visibles sur chaque joueur, les traits d'encre autour des créatures et des joueurs, frapper les créatures et les autres joueurs (la partie décide si le coup porte), le recul, la vie, mourir et renaître, les phrases toutes faites.

Manque encore : les traits d'encre sur les blocs (Roblox ne dessine des contours qu'autour de 31 objets à la fois : ils vont aux créatures et aux joueurs les plus proches), les skins choisis par les joueurs (aucune image faite par un joueur n'entre dans Roblox sans passer par sa modération : tout le monde y porte le skin par défaut).

Chaque partie a sa salle : un serveur Roblox réservé qui ne montre qu'elle. Un serveur public de l'expérience est un accueil, où l'on choisit sa partie avant d'y être envoyé. La mémoire partagée de l'expérience (`MemoryStoreService`) retient la salle de chaque partie, pour que tous les joueurs Roblox d'une même partie se retrouvent ensemble ; quand une salle est pleine, une autre s'ouvre pour la même partie. Quand une partie se termine, sa salle renvoie ses joueurs à l'accueil. Dans Studio, où l'on ne change pas de serveur, la partie choisie s'ouvre sur place.

Limites dues à Roblox : environ un quart de seconde de retard sur les autres joueurs (les échanges ne sont pas continus), et un monde affiché sur trois morceaux autour du joueur.

## Le pont

```bash
cargo build --release -p pont
PONT_CLE=<24 caractères au moins> ./target/release/epicube-craft-pont
```

| Variable | Rôle |
|---|---|
| `PONT_CLE` | La clé que l'expérience doit présenter (en-tête `X-Epicube-Pont`). Obligatoire. |
| `PONT_ADRESSE` | Adresse d'écoute, `0.0.0.0:8090` par défaut. |
| `EPICUBE_HUB` | L'annuaire des parties, `https://epicube.ch` par défaut. |
| `PONT_PARTIE` | Pour les essais : des parties données par leur adresse, à la place de l'annuaire, séparées par des virgules ; `adresse@mode` donne leur mode (`127.0.0.1:25565@creatif`). |

Le pont répond à `GET /pont/sante` (sans clé), `/pont/parties` (la liste des parties, par le numéro de leur mode dans `MODES`), `POST /pont/session` et `POST /pont/session/<id>/echange`. Un échange porte, dans un sens, les entrées, les sorties, la position et les gestes de chaque joueur ; dans l'autre, ce qui a changé. Le monde n'est pas envoyé bloc par bloc : par tranche de 16 × 16 × 16, le pont ne garde que les blocs qui se voient et les fusionne en grandes boîtes (`pont/src/maille.rs`).

`pont/Dockerfile` en fait une image, à construire depuis la racine du dépôt. Le serveur web qui la précède doit laisser passer `/pont/` vers elle.

Sur Epic-01 (`deploy/epic-01/`) : l'image est construite ailleurs, puis déposée avec `compose.yml`, `epicube-pont.service` et `installer-pont.sh` :

```
docker build --platform linux/amd64 -f pont/Dockerfile -t epicube-craft-pont:AAAAMMJJ-nom .
docker save epicube-craft-pont:AAAAMMJJ-nom | gzip > epicube-craft-pont-AAAAMMJJ-nom.tar.gz
sudo sh installer-pont.sh epicube-craft-pont-AAAAMMJJ-nom.tar.gz AAAAMMJJ-nom
```

La première installation tire une clé au hasard dans `/srv/epicube/epicube-pont/pont.env` : c'est le secret `epicube_pont` de l'expérience. Le pont écoute sur `10.0.0.4:30890` ; le frontal lui renvoie `https://craft.epicube.ch/pont/` (bloc `location /pont/` de `deploy/epic-01/web/craft.epicube.ch.nginx.conf`). Le pont fait partie d'Epicube Craft, pas du Hub : l'ancienne adresse `https://epicube.ch/pont/` renvoie là (308).

## L'expérience

Il faut [Rojo](https://rojo.space) (`cargo install rojo`) :

```bash
cd roblox
rojo build -o ../dist/EpicubeCraft.rbxlx
```

Le fichier s'ouvre dans Roblox Studio. Pour un essai local : lancer une partie, lancer le pont avec `PONT_PARTIE` et la clé d'essai de `roblox/src/commun/Reglages.luau`, puis « Play » dans Studio (l'expérience s'adresse alors à `127.0.0.1:8090`). `selene src` vérifie les scripts.

Pour la publier :

1. Dans Studio : *File > Publish to Roblox*.
2. *Game Settings > Security* : activer *Allow HTTP Requests*, et ajouter le secret `epicube_pont` dont la valeur est la `PONT_CLE` du pont. La clé n'est jamais écrite dans les scripts.
3. Remplir le questionnaire de maturité de l'expérience ; décrire honnêtement qu'elle affiche un monde partagé avec des joueurs d'autres plateformes.

## Les textures

L'expérience montre les textures du jeu, pixel pour pixel. Roblox ne répète une image sur une face que si elle tient seule dans son fichier, et limite le nombre d'images que l'on peut envoyer : les 232 textures voyagent donc rangées dans une seule planche, et chaque joueur les y redécoupe à son arrivée (`roblox/src/commun/Apparence.luau`, avec les images modifiables de Roblox). Le ciel est peint de la même façon, à chaque changement de couleur.

```bash
scripts/roblox-ressources.sh
```

écrit `dist/roblox/planche-1.png` (les textures), `dist/roblox/planche-modeles.png` et `dist/roblox/planche-modeles2.png` (les créatures et le joueur, seize modèles par planche : Roblox ne lit pas d'image de plus de 1024 pixels de côté), `dist/roblox/images/` (chaque texture à part, dont `t165.png` le soleil et `t166.png` la lune, et le ciel du jeu à quatre moments, `ciel-<moment>-<côté|dessus|dessous>.png`), `roblox/src/commun/Textures.luau` et `roblox/src/commun/Modeles.luau`. Roblox ne peint son ciel qu'avec des images envoyées : le dégradé du jeu y est calculé au lever, en plein jour, au coucher et la nuit, plus le ciel figé de Yomi, celui de Takamagahara et le bleu de sous l'eau (`yomi`, `takamagahara`, `eau`). L'outil `cargo test -p pont ecrire_les_modes_roblox -- --ignored` écrit l'écran de chaque mode livré (`roblox/src/client/Modes/`, ses `client.lua` tels quels) et leurs empreintes (`pont/src/livres.rs`) : le pont ne laisse passer que les messages des modes livrés intacts, et remplace les noms des joueurs par « Explorateur N ». Un essai vérifie que ces fichiers suivent les modes. Il écrit aussi `dist/roblox/sons/` : les 205 bruitages du jeu mis bout à bout dans `bruitages.wav` (l'expérience n'en joue que le morceau voulu), les ambiances et les musiques, et `roblox/src/commun/Sons.luau`. Sur un Mac où Studio est installé, il copie images et sons dans le dossier de Studio : les essais dans Studio les lisent là, sans rien envoyer.

Avant de publier :

1. Envoyer `planche-1.png`, `planche-2.png`, `planche-modeles.png`, `planche-modeles2.png` (et les suivantes, `planche-modeles3.png`, `planche-modeles4.png`, `planche-modeles5.png`), `planche-objets.png`, `planche-objets2.png` (la suite des objets, quand la première est pleine), `t165.png`, `t166.png` et les douze images du ciel à Roblox, ainsi que les sons de `dist/roblox/sons/` (*Asset Manager* de Studio, ou le *Creator Hub*), et écrire leurs numéros dans `roblox/src/commun/Images.luau`.
2. *Game Settings > Security* : activer *Allow Mesh / Image APIs*. Roblox demande pour cela que le propriétaire de l'expérience ait vérifié son âge et son identité.

Sans cela, les blocs gardent leur couleur moyenne et le jeu reste jouable.

Le pont dit, pour chaque boîte, quelles faces se voient : seules celles-là reçoivent une texture.

## Plateformes

Chaque joueur annonce d'où il joue en entrant dans une partie (`shared::proto::platform`) : ordinateur, mobile, navigateur, télévision ou Roblox. Un petit logo précède son pseudo au-dessus de sa tête ; dans Roblox, la plateforme est écrite à côté du nom neutre.
