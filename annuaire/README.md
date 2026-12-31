# Annuaire d'Epicube Craft

`epicube-craft-annuaire` regroupe les services en ligne propres au jeu, qui vivaient jusqu'ici dans Epicube Hub :

- **l'annuaire des parties** : les serveurs s'y annoncent, les joueurs y cherchent une partie ;
- **les parties privées à la Fortnite** : demandes pour rejoindre et invitations, acceptées ou refusées ;
- **le relais** : héberger une partie derrière une box sans ouvrir de port, et la passerelle WebSocket de la version web (en pause dans le dépôt `epicube-craft-web` ; la passerelle reste dans le code, mais le frontal ne la publie plus) ;
- **la bibliothèque de skins** ;
- **la bibliothèque mondiale de schémas** des ateliers : la même pour tous les joueurs, où qu'ils jouent.

Epicube Hub reste le launcher, comme Steam ou Epic : **le compte et la liste d'amis lui appartiennent**. L'annuaire vérifie les jetons de compte **hors ligne**, avec la clé publique de `shared::account` (voir `docs/comptes.md`), et ne demande à Epicube Hub qu'une chose : **qui est ami de qui** (`GET {hub}/api/friends`, avec le jeton du joueur lui-même), pour décider qui voit une partie privée, qui peut demander à y entrer et qui peut y être invité. La réponse est gardée 30 secondes. Si Epicube Hub ne répond pas, l'annuaire refuse par prudence : les parties privées ne s'affichent pas, les demandes et invitations répondent 503 ; les parties publiques continuent de fonctionner.

Les parties, les salles du relais, les demandes et les invitations vivent en mémoire : après un redémarrage, les serveurs s'annoncent de nouveau. Les skins sont gardés dans le dossier de données (`skins.json` et `skins/<id>.png`), écrits d'un seul coup (fichier temporaire puis renommage) ; les schémas aussi, chacun dans son fichier (`schemas/<id>.json`, et ses cubes dans `schemas/<id>.ouvrage`).

## Lancer

```sh
cargo run -p annuaire --release
# ou, une fois compilé :
ANNUAIRE_RELAIS_PUBLIC=annuaire.exemple.fr:25601 ./target/release/epicube-craft-annuaire
```

| Variable | Rôle | Par défaut |
|---|---|---|
| `ANNUAIRE_ADRESSE` | adresse d'écoute HTTP | `0.0.0.0:8790` |
| `ANNUAIRE_DONNEES` | dossier des données gardées (skins, schémas) | `./donnees` |
| `ANNUAIRE_HUB` | adresse d'Epicube Hub, pour les listes d'amis | `https://epicube.ch` |
| `ANNUAIRE_RELAIS` | adresse d'écoute TCP du relais (vide : pas de relais) | `0.0.0.0:25601` |
| `ANNUAIRE_RELAIS_PUBLIC` | adresse du relais telle que les joueurs la composent ; **sans elle, pas de relais** | aucune |
| `ANNUAIRE_MODERATEURS` | comptes qui relisent les schémas signalés, séparés par des virgules | aucun |
| `EPICUBE_CLE_COMPTES` | clé publique du service de comptes (base64url ou hexadécimal) | celle inscrite dans le jeu |
| `RUST_LOG` | niveau des journaux | `info` |

Derrière un mandataire inverse (Caddy, nginx), l'annuaire lit la vraie adresse du client dans `X-Forwarded-For`, seulement quand la demande vient d'une adresse locale ou privée. Le relais est du TCP brut : son port doit être ouvert directement, pas passer par le mandataire HTTP.

## Authentification

Les routes qui demandent un compte attendent l'en-tête `Authorization: Bearer <jeton>`, le jeton que le launcher remet au jeu (`EPICUBE_JETON`). Sans jeton valide : `401`. Toutes les erreurs ont la forme `{"error": "phrase pour le joueur"}`.

## Routes

### Santé

`GET /api/health` → `ok` (texte).

### Annuaire des parties

Même contrat qu'Epicube Hub, plus le champ `allowed` et le champ `admitted`.

`POST /api/games/{jeu}/servers` (jeton de l'hôte facultatif, mais nécessaire pour une partie privée) — une partie s'annonce :

```json
{"name": "Ma partie", "mode": "survie", "mode_name": "Survie", "tags": ["pvp"], "players": 1, "max_players": 8,
 "protocol": 7, "version": "0.19.0", "port": 25600, "private": true, "mods": 0, "host_name": "Hanako",
 "relay": null, "secret": ""}
```

L'annuaire essaie de se connecter à la partie (4 s au plus). Réponse :

```json
{"id": "…", "secret": "…", "address": "203.0.113.5:25600", "reachable": true, "expires_in": 80,
 "relay": "annuaire.exemple.fr:25601", "allowed": []}
```

`relay` : adresse du relais (ou `null`), pour une partie injoignable. Elle ouvre alors une salle sur le relais et s'annonce de nouveau avec `"relay": "annuaire.exemple.fr:25601#<salle>"` ; l'annuaire n'accepte que ses propres salles. Le même serveur (même adresse, même port, même jeu) qui s'annonce de nouveau remplace sa fiche ; s'il est au même compte, il garde ses joueurs admis et ses demandes en cours.

`PUT /api/games/{jeu}/servers/{id}` — des nouvelles, toutes les 25 s environ ; même corps, avec le `secret` reçu. Même réponse. `404` : la partie a été oubliée, elle doit s'annoncer de nouveau. Sans nouvelles pendant 80 s, une partie quitte l'annuaire, avec ses demandes, ses invitations et ses admis.

> **`allowed`** : identifiants des comptes que le serveur de la partie doit laisser entrer, en plus de l'hôte : ceux dont l'hôte a accepté la demande et ceux qui ont accepté son invitation. La liste dure autant que la partie. Pour une partie privée, le serveur n'admet que l'hôte et ces comptes.

`DELETE /api/games/{jeu}/servers/{id}?secret=…` → `{"ok": true}`.

`GET /api/games/{jeu}/servers?q=&mode=&tag=&protocol=` (jeton facultatif) — les parties rejoignables, les plus peuplées d'abord (500 au plus) :

```json
[{"id": "…", "name": "Ma partie", "mode": "survie", "mode_name": "Survie", "tags": ["pvp"], "players": 1,
  "max_players": 8, "protocol": 7, "version": "0.19.0", "address": "", "mods": 0, "host_name": "Hanako",
  "private": true, "friend": true, "admitted": false}]
```

- Partie **publique** : visible de tous, `admitted: true`, `address` donnée.
- Partie **privée** : visible **seulement de l'hôte et de ses amis** (`friend: true`) ; absente pour tous les autres. `address` est vide et `admitted` faux tant que le joueur n'est pas admis (demande acceptée, invitation acceptée) ; l'hôte, lui, est toujours admis.

### Parties privées : demandes et invitations

Comme dans Fortnite : voir une partie privée ne suffit pas. Un ami de l'hôte **demande à rejoindre** et l'hôte accepte ou refuse, ou bien l'hôte **invite** un ami qui accepte ou refuse. Personne d'autre n'entre. Une partie publique se rejoint directement, sans demande (on peut tout de même y inviter un ami). Toutes ces routes demandent un jeton.

`POST /api/parties/invitations` — l'hôte invite un ami :

```json
{"to": "<identifiant du compte de l'ami>", "server": "<id de la partie dans l'annuaire>"}
```

→ `{"id": "<id de l'invitation>"}`. `403` si l'on n'est pas l'hôte de la partie ou si ce compte n'est pas son ami, `404` partie inconnue, `503` Epicube Hub injoignable. Réinviter le même ami rend la même invitation.

`POST /api/parties/requests` — un ami de l'hôte demande à entrer dans une partie privée :

```json
{"server": "<id de la partie>"}
```

→ `{"id": "<id de la demande>"}`. `400` partie publique (on la rejoint directement) ou partie à soi, `403` pas ami de l'hôte, `404` partie inconnue, `503` Epicube Hub injoignable, `429` trop de demandes (10 par minute, 20 en attente au plus, par compte ; 64 en attente par partie). Redemander rend la même demande ; un joueur déjà admis retrouve aussitôt la partie dans `accepted`.

`POST /api/parties/invitations/{id}/answer` (par l'invité) et `POST /api/parties/requests/{id}/answer` (par l'hôte) :

```json
{"accept": true}
```

→ `{"ok": true}` ; `404` si elle n'existe plus, a déjà reçu une réponse ou ne s'adresse pas à vous. Un refus l'efface ; une acceptation admet le compte dans la partie (champ `allowed` des nouvelles de la partie).

`GET /api/parties/inbox` — à relire toutes les quelques secondes :

```json
{
  "invitations": [{"id": "…", "server": "…", "host": "<compte de l'hôte>", "host_name": "Hanako",
                   "name": "Ma partie", "mode": "survie", "mode_name": "Survie", "private": true,
                   "players": 1, "max_players": 8, "expires_in": 287}],
  "requests":    [{"id": "…", "server": "…", "name": "Ma partie",
                   "from": "<compte de celui qui demande>", "username": "Taro", "expires_in": 251}],
  "accepted":    [{"id": "…", "kind": "request", "server": "…", "name": "Ma partie", "mode": "survie",
                   "mode_name": "Survie", "host": "…", "host_name": "Hanako",
                   "address": "203.0.113.5:25600", "expires_in": 296}]
}
```

- `invitations` : invitations reçues, en attente.
- `requests` : demandes reçues pour mes parties, en attente.
- `accepted` : mes demandes acceptées par l'hôte et les invitations que j'ai acceptées (`kind` : `"request"` ou `"invitation"`), avec l'adresse où se connecter (`hôte:port`, ou `relais#salle`). Chaque entrée y reste 5 minutes : le jeu ne doit agir qu'une fois par `id`.

Une demande ou une invitation sans réponse tombe au bout de 5 minutes (`expires_in`, en secondes). Tout ce qui se rattache à une partie disparaît avec elle.

### Relais

TCP, sur `ANNUAIRE_RELAIS`. Une ligne de texte, puis les octets du jeu passent tels quels (protocole du relais d'Epicube Hub) :

| Ligne | Sens |
|---|---|
| `HOST <salle> <secret>` | l'hôte ouvre (ou reprend, avec le même secret) sa salle et garde la connexion ouverte ; réponse `OK` |
| `PING` | l'hôte donne signe de vie (sans rien pendant 70 s, la salle ferme) |
| `CONN <numéro>` | le relais prévient l'hôte qu'un joueur arrive |
| `DATA <salle> <numéro>` | l'hôte ouvre une connexion pour ce joueur (dans les 12 s) |
| `JOIN <salle>` | un joueur demande à entrer ; réponse `OK`, puis le jeu |

Salle et secret : 8 à 64 lettres ou chiffres. 8 salles par adresse, 64 joueurs en attente par salle. Le jeu compose `relais#salle` pour rejoindre une partie relayée.

`GET /api/relay/ws?to=<adresse>` — passerelle WebSocket pour la version web : `to` est l'adresse que le jeu aurait composée (`relais#salle`, ou `hôte:port` d'une partie de l'annuaire joignable directement). Les octets passent dans des messages binaires. `404` pour toute autre adresse : ce n'est pas un proxy ouvert.

### Bibliothèque de skins

Un skin est une image PNG de **128 × 128** pixels (ou de 64 × 64, l'ancien format), de **256 Kio** au plus.

- `GET /api/skins?q=&page=&per=&mine=<compte>` → `{"skins": [{"id", "name", "author", "owner"}], "pages": 1, "total": 2}` (les plus récents d'abord, 24 par page, 48 au plus).
- `GET /api/skins/{id}/png` → l'image (`image/png`).
- `GET /api/skins/me` (jeton) → `{"id": "<compte>"}`.
- `POST /api/skins?name=<nom>` (jeton, le corps est l'image) → `{"id": "…"}`. Nom de 1 à 24 caractères, 30 skins par compte.
- `DELETE /api/skins/{id}` (jeton, l'auteur seulement) → `{"ok": true}`.

### Bibliothèque mondiale de schémas

Un schéma est un plan : le jeu le montre en transparence, et chacun le construit lui-même avec ses matériaux. Les types sont ceux de `shared::ateliers` (`Fiche`, `Page`, `Detail`, `Propos`). Les numéros 1 à 1000 sont ceux du jeu (`shared/src/departs.rs`) : ni retirés, ni signalés.

- `GET /api/schemas?q=&rayon=&tri=&page=&par=` (jeton facultatif) → `{"fiches": […], "total", "comptes", "moderateur"}`. Recherche sans accents ni majuscules ; rayons : 0 tout, 1 à l'aide, 2 les siens, 3 ceux qu'on aime, 4 à 13 les catégories, puis les signalés (modérateurs) ; tris : récents, aimés, montés, nom.
- `GET /api/schemas/{id}` (jeton facultatif) → `{"fiche", "propos", "versions"}` ; `GET /api/schemas/{id}/ouvrage` → ses cubes (binaire).
- `POST /api/schemas` (jeton) `{"ouvrage": "<base64url>", "genre", "categorie", "description", "de"}` → `{"id"}`. Republier sous le même nom fait une nouvelle version du même schéma. L'ouvrage est relu et vérifié avant d'être gardé (400 Kio au plus).
- `POST /api/schemas/{id}/{geste}` (jeton) : `aimer {"aime"}`, `monter`, `dire {"genre", "texte"}`, `signaler {"n", "raison"}` ; l'auteur : `marquer {"genre"}` ; `taire {"n"}` par qui a écrit le message, l'auteur du schéma ou un modérateur ; `blanchir` par un modérateur.
- `DELETE /api/schemas/{id}` (jeton, l'auteur ou un modérateur).

Contre les abus : une cadence par compte (`429`), cinq comptes différents qui signalent un schéma le cachent jusqu'à sa relecture, trois pour un message.

## Limites

Corps de requête : 64 Kio (256 Kio + 1 Kio pour une image de skin, 550 Kio pour un schéma). Annuaire : 5 000 parties, 8 par adresse, 20 annonces par minute et par adresse. Relais : 5 000 salles. Schémas : 200 000, 200 par compte ; par minute et par compte, 10 messages et 60 gestes.

## Essais

```sh
cargo test -p annuaire
```

Les essais lancent l'annuaire sur `127.0.0.1`, un faux Epicube Hub qui donne les listes d'amis, et signent leurs jetons avec une clé d'essai passée dans la `Config` (la vérification de production n'est pas touchée).
