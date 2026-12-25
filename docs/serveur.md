# Multijoueur et serveur

Le jeu fonctionne toujours avec un serveur, qui fait autorité sur le monde, les inventaires et la survie. En solo, ce serveur tourne à l'intérieur du jeu ; à plusieurs, les joueurs se connectent à une partie ouverte ou à un serveur dédié.

## Jouer

À l'écran titre, **Jouer** ouvre la liste des modes de jeu. Il n'y a pas de solo d'un côté et de multijoueur de l'autre : on choisit un mode, puis on rejoint une partie ou l'on crée la sienne.

- **À gauche**, les modes de jeu (Survie, Créatif, UHC, Bed Wars, et ceux qu'apportent les mods), avec leur nombre de parties en ligne et une recherche.
- **À droite**, les parties du mode choisi, qu'elles tournent dans un centre de données, sur un NAS ou dans le jeu d'un joueur, avec une recherche par nom, étiquette ou pseudo de l'hôte. Chaque partie montre son ping : quatre barres vertes et le temps de réponse en millisecondes. **Rejoindre** y entre.
- **Le « + »**, en haut à droite, crée aussitôt sa propre partie de ce mode : elle tourne dans le jeu de celui qui la crée, et s'arrête quand il la quitte.

Il n'y a rien à régler : ni port à ouvrir, ni box à toucher. Une partie que l'on ne peut pas joindre directement (derrière une box, c'est presque toujours le cas) passe d'elle-même par le relais d'Epicube Hub.

### Publique ou privée

À côté du « + », un interrupteur dit qui pourra venir dans la partie que l'on crée :

- **Publique** : elle figure dans la liste, tout le monde peut la rejoindre.
- **Privée** : elle figure dans la liste avec un cadenas ; seuls les **amis** de celui qui l'héberge peuvent y entrer.

Le « + » crée aussitôt la partie du mode choisi, sans rien demander d'autre.

### Parties sauvegardées

Les mini-jeux et les arènes se jouent d'une traite, dans un monde neuf à chaque fois. Les modes **sans fin** (Survie, Créatif, SMP, PvP Faction) gardent leur monde :

- chaque « + » y crée une **nouvelle partie**, sauvegardée toute seule (« SMP 1 », « SMP 2 »...) ;
- à côté du « + », la **disquette** ouvre la liste des parties que l'on a créées dans ce mode, la plus récente d'abord : **Reprendre** la relance là où on l'avait laissée, publique ou privée selon l'interrupteur ;
- **Supprimer** efface la partie et son monde ; il faut cliquer une seconde fois pour confirmer.

Il n'y a rien à faire pour sauvegarder. Les parties sont des dossiers de `saves` ; le monde de survie d'avant cette version y figure sous le nom « Survie (monde d'origine) ».

### Amis

Les amis sont ceux du compte Epicube : la même liste que dans Epicube Hub. Leur barre se déplie à droite de tous les écrans (bouton **Amis**), et en pleine partie avec la touche `O` (elle se change dans **Paramètres → Contrôles**) ; `Échap` la replie. On y demande quelqu'un par son pseudo, on accepte ou refuse les demandes, on retire un ami, on voit qui est en ligne et l'on s'écrit ; un message envoyé depuis le jeu se lit aussi dans le lanceur, et inversement. Il faut être connecté à son compte, donc avoir lancé le jeu depuis Epicube Hub.

### Modes de jeu

| Mode | En bref |
|---|---|
| Survie | récolter, fabriquer, bâtir, se défendre ; le monde est gardé d'une partie à l'autre |
| Créatif | tous les objets, vol libre ; le monde est gardé |
| SMP | la survie à plusieurs : maisons, téléportation entre joueurs, argent, hôtel des ventes ; le monde est gardé |
| PvP Faction | factions, terres revendiquées, puissance, pillages ; le monde est gardé |
| UHC | la vie ne remonte pas toute seule, la zone rétrécit, le dernier en vie gagne |
| Bed Wars | des îles dans le ciel, un lit par équipe, une boutique ; la dernière équipe gagne |
| Sky Wars | chacun sur son île, des coffres à vider, le centre mieux garni ; le dernier debout gagne |
| Hunger Games | les tributs partent de la corne d'abondance et s'arment dans les coffres de l'arène ; le dernier gagne |

Ces quatre modes commencent dès que deux joueurs sont là (ou tout de suite avec `/uhc demarrer`, `/bedwars demarrer`, `/skywars demarrer`, `/hungergames demarrer`), dans un monde neuf à chaque partie ; leur carte se bâtit toute seule. Qui arrive en cours de partie la regarde en spectateur. L'état de la partie s'affiche en haut de l'écran. En survie et en créatif, les mods installés par l'hôte accompagnent la partie ; les autres joueurs les reçoivent en entrant.

**UHC.** Chacun pour soi, dans un monde de survie. La vie ne remonte jamais seule : seules la **pomme dorée** (une pomme entourée de huit lingots d'or) et la **tête** que laisse un joueur vaincu la rendent. 90 secondes de paix, puis le combat s'ouvre et la zone se referme de 260 à 24 blocs en un quart d'heure ; en dehors, on perd de la vie, deux fois plus vite à la mort subite.

**Bed Wars.** Jusqu'à quatre équipes, chacune sur son île avec son lit, sa boutique et sa forge (du fer, un peu d'or). Tant que le lit tient, on revient en jeu cinq secondes après sa mort ; le lit détruit, la mort est définitive. Les îlots de diamant et le centre (cristaux de braise) paient les meilleurs articles ; six diamants doublent la forge de l'équipe. Seuls se cassent les blocs posés par les joueurs et les lits adverses. Après 6 minutes les diamants tombent deux fois plus vite, à 10 minutes tous les lits sont détruits, à 15 c'est la mort subite.

**Sky Wars.** Huit îles autour d'une île centrale. On attend huit secondes dans une cage au-dessus de la sienne ; les cages s'ouvrent, on vide ses deux coffres, on bâtit un pont. Le centre a quatre coffres mieux garnis. Tomber dans le vide tue, il n'y a pas de seconde vie. Les coffres se regarnissent après trois minutes ; à huit minutes vient la mort subite.

**Hunger Games.** Douze socles en cercle autour de la corne d'abondance et de ses huit coffres ; vingt-quatre autres coffres sont dispersés dans une arène de 180 blocs de côté. Dix secondes immobile sur son socle, puis le signal, et quinze secondes pour courir avant que le combat s'ouvre. On ne casse ni ne pose rien. Les coffres se regarnissent après cinq minutes ; à dix minutes, ou quand il ne reste que trois tributs, vient le match à mort : tout le monde est ramené à la corne, dans une zone de 36 blocs.

### SMP

La survie à plusieurs, dans un monde **gardé d'une partie à l'autre**. Le jeu reste celui de la survie ; le mode y ajoute ce qu'on trouve sur les serveurs SMP (`/regles` le rappelle en jeu).

| Commande | Rôle |
|---|---|
| `/spawn` | retourne au point de départ du monde |
| `/sethome [nom]`, `/home [nom]`, `/homes`, `/delhome <nom>` | jusqu'à trois maisons où revenir |
| `/tpa <joueur>`, `/tpaccept`, `/tpdeny` | demande à rejoindre un joueur ; elle tient une minute |
| `/back` | retourne là où l'on est mort |
| `/pvp oui`, `/pvp non` | accepte ou refuse le combat entre joueurs |
| `/dormir` | vote pour passer la nuit ; la moitié des joueurs suffit |
| `/argent`, `/payer <joueur> <somme>` | son compte en kobans (cent offerts à l'arrivée) |
| `/banque deposer <n>`, `/banque retirer <n>` | change les pièces (l'objet koban) en argent de compte, et l'inverse |
| `/ah` | ouvre l'hôtel des ventes |
| `/ah vendre <prix>` | met en vente la pile que l'on tient |

- **Téléportations.** On ne part qu'après quatre secondes sans bouger.
- **Point de départ.** Seize blocs autour : on n'y casse rien, on n'y pose rien, on ne s'y bat pas.
- **Hôtel des ventes.** Six ventes en cours par joueur. Un clic achète ; un clic sur sa propre vente la retire. L'objet garde son usure et ses enchantements ; le vendeur est payé même s'il n'est pas là.
- **Arrivée.** La première fois, on reçoit une pioche, une hache et de quoi manger.

### PvP Faction

Un monde de survie **gardé d'une partie à l'autre**, où les joueurs se regroupent en factions. Tout passe par la commande `/f` (`/f aide` les rappelle).

| Commande | Rôle |
|---|---|
| `/f creer <nom>` | fonde une faction |
| `/f inviter <joueur>`, `/f rejoindre <faction>`, `/f quitter`, `/f exclure <joueur>` | les membres |
| `/f claim`, `/f unclaim` | revendique ou rend le chunk où l'on se tient |
| `/f sethome`, `/f home` | la base de la faction (retour après 5 secondes sans bouger) |
| `/f allie <faction>`, `/f ennemi <faction>`, `/f neutre <faction>` | les relations (le chef décide ; une alliance doit être acceptée) |
| `/f info [faction]`, `/f liste`, `/f carte`, `/f power` | renseignements ; la carte montre les chunks alentour |
| `/f chef <joueur>`, `/f dissoudre` | le commandement |
| `/f c <message>` | parle à sa faction |

- **Terres.** Sur ses terres, une faction est seule à bâtir, casser, ouvrir les coffres et actionner quoi que ce soit (ses alliés peuvent ouvrir et actionner). On est prévenu en changeant de territoire.
- **Puissance.** Chaque joueur a 10 de puissance au plus, en perd 4 à chaque mort et en regagne 1 toutes les 5 minutes en jeu. Une faction tient autant de chunks que la somme de la puissance de ses membres.
- **Prise de terres.** Une faction qui tient plus de terres qu'elle n'a de puissance peut se faire prendre ses chunks, un par un, par `/f claim`.
- **Combat.** Pas de coup entre membres ni entre alliés. Les explosifs ne respectent aucune frontière : c'est ainsi qu'on pille une base.
- **Zone sûre.** Trois chunks de côté autour du point de départ : on n'y bâtit pas, on ne s'y bat pas, on n'y revendique rien.

### Les jeux d'Epicube

Les jeux du serveur Epicube (2014-2018) sont refaits pour Epicube Craft, d'après les fiches de son site quand elles existent. Chacun se lance dès que deux joueurs sont là, ou tout de suite avec `/<nom> demarrer` (`/sheepwars demarrer`, `/totem demarrer`...).

| Jeu | En bref |
|---|---|
| SheepWars | deux navires dans le ciel, des arcs, et des moutons aux pouvoirs à lancer sur l'ennemi |
| PvPSwap | chacun sur son île, on s'équipe ; toutes les 40 secondes tout le monde change de place |
| Fallen Kingdoms | de deux à six royaumes en survie, une salle d'attente, deux cartes ; on détruit le cœur des autres |
| Age Of Empire | Fallen Kingdoms qui traverse les âges : pierre, fer, diamant |
| PayDay | braqueurs contre policiers : dix lingots de la banque à rapporter au fourgon |
| PitchOut | une plateforme, cinq vies, un bâton qui envoie valser |
| Hunger Games | la corne d'abondance, les coffres de l'arène, le match à mort |
| Catch The Cow | capture de drapeau : la vache d'en face à ramener chez soi, trois fois |
| Domination | trois points à prendre et à tenir ; la première équipe à 200 gagne |
| TeamFortress | capture de mallette avec quatre classes (`/classe`) |
| MouTron | chacun laisse une traînée mortelle derrière lui |
| UHC, UHC Run, UHC Theme | l'UHC ; sa version accélérée ; sa version à thème tiré au sort |
| Survivor | ensemble contre dix manches d'oni |
| Arrow | un arc, une flèche qui tue d'un coup ; le premier à 10 gagne |
| Totem | deux équipes, un totem de cinq blocs chacune à abattre |
| IceRunner | un pont de glace vers le plateau central, à tenir 60 secondes |
| DiscoSheep | la piste de danse : restez sur la bonne dalle |
| EpicSmash | trois vies, des coups qui repoussent de plus en plus fort |
| Gladiators | deux équipes, des manches sans retour ; la première à trois gagne |
| FightClub | une arène, le même équipement pour tous ; le premier à 15 victoires gagne |
| SkyFall | le sol s'efface sous les pas, trois étages au-dessus du vide |
| BuildWar | un thème, une parcelle, trois minutes ; puis on note avec `/note` |
| Chaos | une arène où un événement tombe toutes les quinze secondes |
| King Of The Hill | seul au sommet de la colline, on marque ; le premier à 60 gagne |
| Rush | deux îles, deux lits : l'ancêtre du Bed Wars |

Onze de ces jeux avaient une présentation sur le site d'Epicube et la suivent (SheepWars, PvPSwap, Fallen Kingdoms, PayDay, PitchOut, Hunger Games, Catch The Cow, Domination, MouTron, Survivor, UHC), ainsi que Totem et IceRunner, décrits par des joueurs de l'époque. Les autres n'avaient pas de fiche : leurs règles sont reconstituées d'après leur nom et le genre. Ce que le moteur ne sait pas faire est adapté : MouTron se court à pied, les moutons de SheepWars vont d'eux-mêmes à l'ennemi le plus proche, la glace d'IceRunner se pose à la main.

**Fallen Kingdoms.** De deux à six royaumes. On attend dans une salle d'attente suspendue au-dessus de la carte et l'on choisit son royaume en marchant sur le tapis de sa couleur (ou avec `/royaume rouge`, `bleue`, `verte`, `jaune`, `orange`, `magenta`) ; les équipes restent égales à un joueur près.

- **Bases.** Chaque royaume reçoit une base toute prête : une esplanade bordée de sa couleur, un torii, un coffre garni, un établi, un fourneau, une mine sous la base, et son **cœur**.
- **Cartes.** Au choix de l'hôte : **Royaumes**, sur le relief du monde, ou **Archipel céleste**, des îles dans le ciel que l'on relie par des ponts (on y pose des blocs partout) ; ou l'une des deux au hasard. Un trésor est enfoui sous le sanctuaire du centre.
- **Pomme dorée.** Une pomme entourée de huit lingots d'or ; elle rend quatre cœurs (réglable). Le trésor en contient trois.
- **Construction.** On ne pose de blocs que dans sa base, sauf échelles, lanternes, eau et, une fois les assauts ouverts, feux d'artifice. Les bases ennemies (blocs, coffres, cœur) sont intouchables jusqu'aux assauts.
- **Temps.** Par défaut : 5 minutes de paix, le Yomi et Takamagahara à 10 minutes, les assauts à 15, le match à mort à 40 (tous les cœurs tombent), une heure au plus.
- **Cœur.** Chaque coup porté lui retire un point (dix par défaut). Tant qu'il bat, l'équipe revient en jeu après chaque mort et un joueur déconnecté garde sa place ; détruit, chacun n'a plus qu'une vie. Un nouveau venu rejoint le royaume le moins peuplé dont le cœur bat.
- **Victoire.** Le dernier royaume debout gagne ; au temps, celui dont le cœur a le plus de vie. Vingt secondes après, tout le monde revient en salle d'attente, et la partie suivante se joue sur une carte neuve.
- **Chat.** En partie, un message va à son royaume ; commencé par `!`, à tous.
- **Écran.** Le tableau à droite montre chaque royaume, la vie de son cœur, ses joueurs et la distance à sa base.

Un mode de jeu est un [mod](mods.md#modes-de-jeu) : chacun peut en écrire d'autres. Ceux du jeu sont dans le dossier `modes`.

Client et serveur doivent être de la même version : la liste ne montre que les parties de la version du joueur.

## Serveur dédié

Un serveur dédié s'inscrit lui aussi à l'annuaire : les joueurs le trouvent dans **Multijoueur**, sans adresse à saisir.

```bash
epicube-craft-server --nom "Le Dojo" --mode survie --etiquettes francais,calme --joueurs 20
```

| Option | Rôle | Valeur par défaut |
|---|---|---|
| `--port` | port d'écoute (TCP) | 25600 |
| `--seed` | graine d'un monde neuf | 1337 |
| `--world` | nom du monde, dans le dossier `saves` | `serveur` |
| `--pays` | pays de départ d'un monde neuf : `japon`, `usa`… ou `hasard` ; on peut aussi l'écrire dans le `regles.txt` du monde (`pays=japon`). Le pays d'un monde déjà commencé ne change jamais | `hasard` |
| `--comptes` | `obligatoires` ou `facultatifs` : exiger un compte vérifié | celui de `comptes.txt` |
| `--nom` | nom du serveur dans la liste | `Serveur Epicube Craft` |
| `--mode`, `--nom-du-mode` | mode de jeu : son identifiant, et son nom affiché | `survie` |
| `--etiquettes` | étiquettes, séparées par des virgules | aucune |
| `--joueurs` | nombre de places | 20 |
| `--prive` | le serveur figure dans la liste avec un cadenas | public |
| `--sans-annuaire` | le serveur ne s'annonce pas | il s'annonce |

Les [mods](mods.md) déposés dans le dossier `mods`, à côté du serveur, sont chargés au démarrage et envoyés automatiquement aux joueurs qui le rejoignent.

`Ctrl+C` sauvegarde le monde puis arrête le serveur. Pour jouer depuis Internet, il faut ouvrir ce port sur le routeur de l'hôte.

Le serveur peut n'admettre que les joueurs connectés à leur **compte** : c'est le fichier `comptes.txt`, créé à côté de lui au premier démarrage. Voir [Comptes des joueurs](comptes.md).

Le serveur tourne à 20 ticks par seconde. L'écran `F3` du client affiche sa cadence réelle, la durée moyenne d'un tick et le ping.

### Contrôle des déplacements

Le serveur rejoue chaque déplacement annoncé par un joueur, avec la même physique que le jeu :

- passer à travers un bloc ramène le joueur là où il était ;
- aller trop vite aussi : à pied, pas plus de 12 blocs par seconde, 32 en vol créatif, 50 en vol plané. Une réserve absorbe les messages arrivés en paquet, et un recul reçu d'un coup est permis ;
- « je touche le sol » n'est cru que s'il y a vraiment un bloc sous les pieds : pas de chute sans dégâts ;
- rester plus de deux secondes en l'air sans redescendre (hors vol, eau, lave et échelle) ramène au dernier endroit où l'on touchait le sol.

Chaque refus est noté dans le journal du serveur (« Déplacement refusé pour … »). Les spectateurs, les joueurs montés sur une monture ou un wagonnet, et ceux venus de Roblox n'y sont pas soumis.

## Options du client

```bash
epicube-craft [--solo] [--connect hote:port] [--name Pseudo] [--seed 1337] [--world monde] [--lan]
```

| Option | Rôle |
|---|---|
| `--solo` | lance directement une partie solo |
| `--connect hote:port` | se connecte directement à un serveur |
| `--name` | pseudo |
| `--seed` | graine du monde à créer (chiffres ou texte) |
| `--world` | nom du monde |
| `--heberger mode` | crée directement une partie de ce mode (`--prive` : privée, `--seul` : solo, `--world` : son monde) |
| `--export-assets` | écrit textures et modèles dans le dossier `assets`, puis quitte |
| `--item-sheet fichier.png` | écrit une planche de toutes les icônes d'objets, puis quitte |

Sans option, le jeu s'ouvre sur l'écran titre.

## Sauvegardes

Chaque monde a son dossier dans `saves/` :

| Fichier | Contenu |
|---|---|
| `graine.txt` | la graine, telle qu'elle a été saisie |
| `regles.txt` | les règles du monde (voir ci-dessous) |
| `monde.bin`, `monde_d1.bin`, `monde_d2.bin`, `monde_d<numéro>.bin` | état de chaque monde : heure, coffres, fours, créatures |
| `pays_depart` | le pays où la partie a commencé (`japon`, `usa`…) |
| `portails.txt` | les portails entre pays, par paires |
| `registre` | le numéro donné à chaque bloc, objet, créature et monde des mods (« bloc rubis:minerai=160 ») ; ne pas l'effacer |
| `c_X_Z.bin` | les chunks modifiés ; les autres sont régénérés depuis la graine |
| `joueurs/<uuid>.bin` | position, vie, faim, inventaire, équipement, mode de jeu ; un fichier par compte (ou par pseudo, pour un joueur sans compte) |

Le monde est enregistré toutes les trente secondes, et à l'arrêt. Pour sauvegarder un monde, copiez son dossier.

Un fichier n'est jamais réécrit sur place : la nouvelle version est écrite à côté (`.tmp`), puis prend la place de l'ancienne d'un seul coup. Une coupure de courant ou un arrêt brutal laisse donc l'ancienne version ou la nouvelle, jamais un fichier à moitié écrit. Les fichiers du monde, des joueurs et des numéros de blocs de mods gardent aussi leur version précédente (`.prec`). Un fichier illisible n'est ni effacé ni écrasé : il est renommé en `.illisible`, et sa version précédente le remplace si elle existe ; le serveur l'écrit dans son journal.

Quand quelque chose vient de changer de pays, la sauvegarde passe d'abord par un fichier `passage-<n>.journal` : coupée au milieu, elle se termine à l'ouverture suivante. Ne l'effacez pas.

## Règles d'un monde

Le fichier `regles.txt` se modifie à la main, serveur arrêté :

```text
mode=0
difficulte=2
extreme=0
triche=0
```

| Ligne | Valeurs |
|---|---|
| `pays` | pays de départ d'un monde neuf (`japon`, `usa`…) ; absent : au hasard. Lu une seule fois, à la naissance du monde |
| `mode` | mode donné aux nouveaux joueurs : 0 survie, 1 créatif, 2 aventure, 3 spectateur |
| `difficulte` | 0 paisible, 1 facile, 2 normale, 3 difficile |
| `extreme` | 1 : difficile imposé, une seule vie, pas de triche |
| `triche` | 1 : autorise `/mode`, `/donner`, `/tp`... et la touche `F4` |

Un monde créé avant l'existence de ce fichier garde la triche autorisée.

## Limites connues

- Une partie hébergée derrière une box passe par le relais d'Epicube Hub : tout son trafic transite par lui, avec un peu plus de délai qu'une connexion directe.
- Pas de liste blanche, de bannissement ni de rôles : tout joueur connecté a les mêmes droits, ceux que donnent les règles du monde.
- Les échanges ne sont pas chiffrés. Sans `comptes=obligatoires`, les pseudos des joueurs sans compte ne sont pas authentifiés.
- La voix passe par le serveur, sur la même connexion que le reste : environ 16 ko par seconde et par joueur qui parle.
