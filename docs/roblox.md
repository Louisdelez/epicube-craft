# Epicube Craft dans Roblox

Les joueurs de Roblox jouent dans les mêmes parties que ceux des autres plateformes. Roblox n'exécute aucun programme venu d'ailleurs : le jeu n'y est pas « porté », il y est **affiché**. La partie reste une vraie partie d'Epicube Craft, hébergée par un joueur sur ordinateur, téléphone ou tablette ; l'expérience Roblox en est une fenêtre.

```
joueur Roblox ── expérience Roblox ══ requêtes web ══ le pont ── connexion du jeu ── la partie
                 (roblox/)                            (pont/)                        (un joueur l'héberge)
```

Trois morceaux :

- **Le pont** (`pont/`, programme `epicube-craft-pont`) tourne à côté d'Epicube Hub. Pour la partie, chaque joueur du pont est un joueur ordinaire ; pour Roblox, le pont est un service web. Un serveur Roblox ne peut ouvrir aucune connexion directe : il échange avec le pont quatre fois par seconde.
- **L'expérience** (`roblox/`) : un script côté serveur qui parle au pont, dessine le monde et place les joueurs, et un script côté joueur pour viser, casser, poser, choisir une case et envoyer une phrase.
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
| Textes de la partie | Noms des parties, raisons de refus, messages du serveur : tout texte libre s'arrête au pont. |
| Liens | Aucun lien ni invitation vers l'extérieur dans l'expérience. |
| Accès | Le pont n'obéit qu'à qui présente sa clé, et ne se connecte qu'aux parties publiques de l'annuaire. |

Ce que cela laisse passer : le monde, les positions, les gestes (casser, poser, frapper), la vie, le contenu du sac (des numéros d'objets et des nombres ; leurs noms sont écrits dans l'expérience), l'heure, et le numéro des phrases toutes faites.

## Ce qui fonctionne, ce qui manque

Fonctionne : entrer dans une partie, voir le monde en blocs (couleurs tirées des textures du jeu), s'y déplacer, voir les autres joueurs et leur plateforme, les créatures, l'heure du jour, casser des blocs (en gardant le bouton enfoncé, avec la même durée qu'ailleurs) et en poser, ramasser, la barre rapide, le sac de 36 cases (touche E ou bouton « Sac » : déplacer, partager une pile, jeter avec Q), la fabrication (la liste des recettes dont on a les ingrédients ; celles de l'établi s'ouvrent devant un établi), frapper les créatures et les autres joueurs (la partie décide si le coup porte), le recul, la vie, mourir et renaître, les phrases toutes faites.

Manque encore : les coffres, le four et les autres meubles (leurs fenêtres se referment aussitôt), l'armure, les textures (les blocs sont unis), la forme des créatures (des boîtes), le choix de la partie depuis Roblox (l'expérience entre dans la partie que le pont lui donne), les interfaces propres aux modes de jeu.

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
| `PONT_PARTIE` | Pour les essais : l'adresse d'une seule partie, sans passer par l'annuaire. |

Le pont répond à `GET /pont/sante` (sans clé), `GET /pont/parties`, `POST /pont/session` et `POST /pont/session/<id>/echange`. Un échange porte, dans un sens, les entrées, les sorties, la position et les gestes de chaque joueur ; dans l'autre, ce qui a changé. Le monde n'est pas envoyé bloc par bloc : par tranche de 16 × 16 × 16, le pont ne garde que les blocs qui se voient et les fusionne en grandes boîtes (`pont/src/maille.rs`).

`pont/Dockerfile` en fait une image, à construire depuis la racine du dépôt. Le serveur web qui la précède doit laisser passer `/pont/` vers elle.

## L'expérience

Il faut [Rojo](https://rojo.space) (`cargo install rojo`) :

```bash
cd roblox
rojo build -o ../dist/EpicubeCraft.rbxlx
```

Le fichier s'ouvre dans Roblox Studio. Pour un essai local : lancer une partie, lancer le pont avec `PONT_PARTIE` et la clé d'essai de `roblox/src/commun/Reglages.luau`, puis « Play » dans Studio (l'expérience s'adresse alors à `127.0.0.1:8090`).

Pour la publier :

1. Dans Studio : *File > Publish to Roblox*.
2. *Game Settings > Security* : activer *Allow HTTP Requests*, et ajouter le secret `epicube_pont` dont la valeur est la `PONT_CLE` du pont. La clé n'est jamais écrite dans les scripts.
3. Remplir le questionnaire de maturité de l'expérience ; décrire honnêtement qu'elle affiche un monde partagé avec des joueurs d'autres plateformes.

## Plateformes

Chaque joueur annonce d'où il joue en entrant dans une partie (`shared::proto::platform`) : ordinateur, mobile, navigateur, télévision ou Roblox. Un petit logo précède son pseudo au-dessus de sa tête ; dans Roblox, la plateforme est écrite à côté du nom neutre.
