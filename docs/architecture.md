# Architecture

Le projet est un espace de travail Cargo, pour Windows, macOS et Linux. Les autres plateformes (web, mobile, Roblox) sont en pause dans leurs propres dépôts : voir [la hiérarchie des dépôts](../README.md#hiérarchie-des-dépôts).

| Paquet | Rôle |
|---|---|
| `science` | le noyau scientifique : vraies matières, courant, chaleur, aimants, piles, rotation, vent ; aucune dépendance, unités SI, comparé à de vraies valeurs par ses essais |
| `shared` | tout ce que client et serveur doivent comprendre de la même façon : blocs, objets, schémas, génération du monde, règles des circuits, physique, protocole, commandes, voix |
| `server` | la simulation : il fait autorité sur le monde, les inventaires, les créatures et la survie |
| `client` | la fenêtre, le rendu, le son, l'interface ; il embarque aussi le serveur pour le solo |
| `modkit` | le kit `epicube-mod`, avec lequel s'écrivent les mods en Rust |
| `annuaire` | les services en ligne du jeu : annuaire des parties, invitations, relais, skins (voir `annuaire/README.md`) |

## shared

| Module | Contenu |
|---|---|
| `blocks` | les blocs, leur forme, leurs tuiles de texture |
| `items` | objets, outils, armes, armures, nourriture, durabilité |
| `craft` | familles de matières, ce que devient une chose au four, combustibles |
| `modeles`, `sortes`, `outils`, `finitions`, `cuisson` | les schémas de tous les objets, les matières au kilo, les outils inventés, ce qui se finit à la main, la chaleur que demande chaque cuisson |
| `gen` | génération : relief, biomes, grottes, minerais, mondes de Yomi et de Takamagahara |
| `structures` | villages, sanctuaires, tombes, temples |
| `chunk` | stockage d'un chunk (16 × 384 × 16) et son codage |
| `signal` | ce qui se pousse et se touche (leviers, boutons, fils, tringlerie) |
| `science` | le vrai courant : ce que chaque bloc est pour le noyau (`science/`), les pièces libres, leur prix |
| `physics` | collisions, en simple et double précision |
| `proto` | messages échangés et leur codage |
| `rules` | modes de jeu et difficultés |
| `commands` | table des commandes, analyse et complétion |
| `voice` | format de la voix : compression, rééchantillonnage, portée |
| `mods`, `script` | paquet d'un mod ou d'un plugin, blocs ajoutés par les mods, bac à sable WebAssembly (wasmtime, programmes compilés gardés en cache) |
| `trade`, `mobs`, `seed`, `util` | commerce, créatures, graines, bruit et hasard |

## Le serveur

- **20 ticks par seconde**. Chaque tick traite les messages reçus, puis fait avancer la simulation : fluides, chutes de blocs, pousse des plantes, fours, créatures, projectiles, circuits, survie des joueurs.
- **Plusieurs mondes** : à chaque tick, chaque monde ouvert avance à son tour ; un monde vide se ferme.
- **Double précision** partout : positions et physique restent exactes jusqu'à la bordure du monde.
- **Génération en parallèle** : les chunks à envoyer sont générés sur plusieurs cœurs avant d'être chargés, pour ne pas ralentir le tick.
- **Circuits** : un moteur à « battements » (deux ticks), avec événements programmés, verrouillage des relais et extinction des lanternes qui clignotent trop vite.

## Le protocole

TCP, messages codés avec `bincode` et préfixés par leur longueur. Le client annonce sa version à la connexion ; une version différente est refusée.

- Le client envoie ses intentions : position, creuser, utiliser, frapper, cliquer une case, ligne de chat, tranche de voix.
- Le serveur répond par l'état : chunks, changements de blocs, positions, inventaire, statistiques, créatures, sons, lignes de chat, voix des joueurs proches.

Le serveur vérifie ce qu'il reçoit : portée des actions, durée de minage, mode de jeu, droits des commandes, débit de la voix.

## Le client

| Module | Contenu |
|---|---|
| `main` | boucle de jeu, entrées, déplacement, réception des messages |
| `gfx` | rendu avec `wgpu` : scène, contours à l'encre, interface |
| `mesh`, `mesher` | maillage des chunks et lumière, sur des fils de travail |
| `atlas`, `pixels` | textures dessinées par le code, en pixel art |
| `models`, `items3d`, `itemdefs` | modèles des créatures et des objets |
| `assets` | export et relecture des ressources (PNG, Blockbench) |
| `hud`, `ui`, `menu`, `chatbox` | interface |
| `fond` | les longues listes (recherche du créatif, mots proposés au chat) calculées sur un fil à part : l'image ne les attend jamais plus de 4 ms |
| `audio`, `sounds`, `mic` | sons, musique, voix, micro |
| `net`, `settings`, `prof` | réseau, réglages, mesure du temps par étape |

### Le rendu

1. **Scène** dans une image hors écran : ciel, blocs pleins du plus proche au plus lointain (faces arrière écartées), formes à deux faces, créatures et objets, puis transparents du plus lointain au plus proche.
2. **Contours à l'encre** : une passe plein écran repère les ruptures de profondeur et les arêtes.
3. **Interface** par-dessus.

Seuls les chunks qui coupent le champ de vision sont dessinés. La scène peut être calculée plus petite que l'écran puis agrandie (réglage « Résolution »).

**Origine flottante** : les coordonnées affichées sont relatives à une origine qui suit le joueur, pour garder la précision des nombres en simple précision à des millions de blocs du centre.

### Le son

Les bruitages sont décodés au démarrage et placés dans l'espace (distance et gauche/droite). Les ambiances sont des boucles dont le niveau glisse selon le lieu, l'heure et la lumière. La musique dépend du monde et de la situation. Les voix des joueurs sont des flux séparés, chacun placé à la position de celui qui parle.

## Formats de sauvegarde

Voir [Multijoueur et serveur](serveur.md#sauvegardes). Les fichiers portent un en-tête de version ; les sauvegardes des versions précédentes (mondes de 128 blocs de haut, positions en simple précision, blocs sur un octet, mondes d'avant la version 0.14) sont relues et converties.

### Numéros des blocs et des objets

Blocs, objets, créatures, textures et mondes portent un numéro sur 32 bits. Un bloc qui se pose a le même numéro comme objet. Les numéros du jeu d'origine ne bougent plus : leur liste est `shared/src/registre_noms.txt` (« objet baton=256 »), et un essai refuse les doublons et les changements.

| Numéros | Contenu |
|---|---|
| 0 à 65 535 | le jeu d'origine (avec, pour les anciens mods, les blocs 160 à 255 et les objets 1000 à 1999) |
| à partir de 65 536 (`registre::PAYS`) | les pays |
| à partir de 2^29 (`registre::LIBRE`) | ce que numérote une partie : blocs, créatures et mondes de ses mods |
| à partir de 2^30 (`registre::BLOCS_END`) | les objets des pays et des mods qui ne sont pas des blocs |

Chaque partie garde dans le fichier `registre` le numéro donné à chaque nom (« bloc rubis:minerai=160 ») : ajouter ou retirer un mod n'abîme pas le monde. Les mondes d'avant (`mods_blocs.txt`) y entrent à la première ouverture.

Un chunk s'enregistre et voyage compressé par plages : blocs sur 16 bits (sur 32 si l'un d'eux dépasse 65 535), puis métadonnées sur 8 bits. Les petits numéros s'écrivent comme avant : les mondes, les chunks et les inventaires d'avant se relisent sans conversion.

### Mondes

`shared/src/terre.rs` dit ce qu'est chaque monde (jour, météo, lits, chaleur, plafond, échelle). Le reste du code interroge ces propriétés, jamais un numéro. Un monde s'ouvre à la première visite et se ferme, enregistré, quand il est vide depuis 15 secondes ; seul le Japon, qui porte l'horloge commune, reste ouvert.

Un **pays** est un monde relié aux autres par un portail. Sa fiche (`terre::Nation`, dans la liste `NATIONS`) dit son nom, son sceau, son voile, ses couleurs, son avance sur l'heure du Japon, son générateur, et s'il entre dans le tirage du pays de départ (fichier `pays_depart` de la partie). Attention aux mots : dans le code, `pays` désigne une contrée (un biome), `terre` un monde.

Le contenu d'un pays tient dans son dossier (`shared/src/usa/` et `shared/src/suisse/` : régions, relief, contrées, arbres, mines, cultures, bêtes, recettes, métiers, villages ; la Suisse ajoute le fromage, l'horlogerie, la montagne, le ciel, les avalanches, les eaux, les glaciers, les grottes, l'alpage, le ski, les langues, les bateaux, la cuisine, le jass et les donjons). Sa fiche y mène par `Sol` : le générateur de chunk, la colonne, l'habitant, le village le plus proche, les boîtes bâties et leurs bêtes. Ses blocs et objets sont des lignes de `shared/src/apport.rs`, ajoutées à la fin ; ses noms écrits, dans `registre_noms.txt`. Une créature d'un pays reprend la conduite d'un genre du Japon (`kind`) et garde son propre numéro (`skin`). Un métier est un numéro de 32 bits : ceux du Japon d'abord, ceux d'un pays à partir de `PAYS`. Les textures sont peintes dans `client/src/pixel_usa.rs` et ses voisins (`pixel_suisse_terre.rs`, `pixel_suisse_ferme.rs`, `pixel_suisse_objets.rs`, `pixel_suisse_eaux.rs`, `pixel_suisse_alpage.rs`, `pixel_suisse_gens.rs`, `pixel_suisse_legendes.rs`), à la demande. Le jeu exige un nom anglais et japonais pour chaque nom français (`client/src/namae.rs`).

**Le code commun ne nomme aucun pays** : il interroge la fiche. Ce qu'un pays ne dit pas prend la valeur de `terre::VIERGE`.

| Ce que dit la fiche | Le code commun qui s'en sert |
|---|---|
| `betes`, `metiers` : des tranches de numéros, qui ne se croisent jamais | `shared/src/betes.rs`, `metiers.rs` |
| `monnaie`, `niveaux` : un métier est payé dans la monnaie de son pays, changée un pour un | `shared/src/trade.rs` |
| `sol.villages` : les sortes de villages et la façon de les poser | `shared/src/villages.rs` |
| `coffres`, `cuit`, `roches` | `shared/src/gen.rs`, `craft.rs` |
| `carnet`, `commune` (réunion, fêtes, cirque), `ciel` (tempêtes, couleurs) | `shared/src/carnet.rs`, `fetes.rs`, `ciel.rs` |
| `nature`, `lignes`, `pont` : l'œuf, les poissons, les trains, l'arbre planté au loin | le serveur |

Ce qui a besoin du serveur (naissances, légendes) est une ligne de `VIVANTS`, dans `server/src/pays.rs`. Trois essais gardent ces règles :

- `aucun_pays_en_dur` refuse un nom de pays écrit dans le code commun du serveur ;
- `les_usa_n_ont_pas_bouge` compare mille chunks, tous les villages et tous les lieux des USA à leur empreinte : un seul bloc changé, et il échoue ;
- `aucun_echange_en_boucle_si_nombreux_que_soient_les_pays` cherche un commerce qui rapporterait sans fin, avec trois monnaies.

Les portails entre pays (`shared/src/portail.rs`, `server/src/portail.rs`) vont par paires, gardées dans `portails.txt`. Un passage touche deux mondes et le sac du joueur : la sauvegarde qui suit écrit tout d'un seul tenant, à travers un journal (`disque::debut_ensemble`, fichiers `passage-<n>.journal`). Si le jeu se coupe au milieu, l'ouverture suivante reprend le journal : rien n'est perdu ni doublé.

## Atlas de textures

Trois pages de 2048 × 2048, empilées dans les coordonnées de texture (v de 0 à 3) et rangées en carré de 4096 × 4096 sur la carte graphique :

| Page | Place dans la texture | Contenu |
|---|---|---|
| 1 (v de 0 à 1) | en haut à gauche | tuiles des blocs et icônes (64 × 64), cases des modèles de créatures (256 × 256), police, cases des modèles d'objets (96 × 96) |
| 2 (v de 1 à 2) | en bas à gauche | textures des mods et skins des joueurs, peintes à part |
| 3 (v de 2 à 3) | en haut à droite | la suite du jeu : tuiles 2048 à 2175 pour les nouveaux blocs, icônes des nouveaux objets (2176 à 2303), une rangée de huit cases de modèles de créatures, puis les cases des modèles des nouveaux objets |

Le shader passe des coordonnées empilées à la place réelle dans la texture.

Les textures des pays et des mods n'ont pas de place fixe (`client/src/pages.rs`) : chacune entre dans l'atlas la première fois qu'on la dessine, dans la page 2 puis dans les couches 8 à 31, et laisse sa case quand on change de monde. Il peut donc y en avoir autant qu'on veut ; seules 25 600 différentes peuvent être à l'écran en même temps. Les modèles de leurs créatures suivent la même règle.
