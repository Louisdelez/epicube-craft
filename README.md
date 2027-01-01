# Epicube Craft

Un jeu de survie en blocs, écrit en Rust, dans un Japon de légende : villages aux toits de tuiles, sanctuaires, yōkai, katanas, et de vrais circuits électriques. On y retrouve les grandes mécaniques du genre (récolter, fabriquer, cultiver, explorer, construire des machines), dans un style pixel art inspiré du manga.

![Un village](docs/images/village.png)

Le jeu tourne sur **macOS, Linux et Windows**, en solo ou à plusieurs, avec un serveur qui fait autorité sur le monde.

> Epicube Craft est un projet indépendant. Il n'est ni affilié à Mojang ou Microsoft, ni approuvé par eux, et ne contient aucun élément de Minecraft : code, textures, modèles et sons sont originaux ou sous licence libre.

## Ce qu'on y trouve

- **Un monde immense** : 60 millions de blocs de côté, 384 de haut, 54 pays (biomes) à la surface et sous terre, grottes, ravins, nappes d'eau et de lave, mines abandonnées et géodes, le tout tiré d'une graine avec le relief et les grottes de Minecraft. Types de monde : ordinaire, archipel, kami, tatami (plat, personnalisable couche par couche), un seul pays, monde-grotte, nuages et grille de débogage.
- **Trois mondes** : la surface, Yomi (le pays des morts) et Takamagahara (la plaine céleste), où attend le dragon Ryūjin.
- **Des structures** : villages (maisons, ateliers des métiers, enclos et écuries) et leurs habitants qui commercent en koban, sanctuaires, tombes kofun piégées, temples moussus, yagura des ronin, yashiki hanté, palais englouti Ryūgū-jō, Cité de Kurayami et son sculk, dōjō des épreuves, épaves, torii engloutis, Chika-jingū ; `/batir structure` en pose une où l'on veut.
- **Survie** : vie, faim, souffle, armures en six matières, outils en cinq, armes japonaises (yumi, yari, naginata, tantō, tetsubō, kunai, bouclier tate).
- **Ferme et cuisine** : riz, soja, thé, daikon, kabocha, élevage, pêche, et une vingtaine de plats, de l'onigiri au bento.
- **Un vrai courant électrique** : batteries, fils, relais, panneaux solaires, et des pièces libres dessinées case par case dans de vraies matières (moteurs, ampoules, piles, hélices…), dont le jeu calcule la physique ; pistons, distributeurs, entonnoirs, rails et chariots.
- **Modes de jeu** : survie, créatif, aventure, spectateur, extrême ; quatre difficultés.
- **Jouer** : un seul écran, les modes de jeu à gauche et leurs parties en ligne à droite avec leur ping, hébergement depuis le jeu sans rien régler, parties publiques ou réservées aux amis, une trentaine de modes de jeu tout faits (UHC, Bed Wars, Sky Wars, Hunger Games et les jeux d'Epicube : SheepWars, Fallen Kingdoms, PvPSwap, Totem...), chat, commandes, chat vocal de proximité.
- **Ressources modifiables** : textures en PNG, modèles au format Blockbench, sons remplaçables.
- **Trois langues** : français, anglais et japonais (日本語), avec une police à points pour les kana et les kanji et la saisie par méthode d'entrée dans le chat, les panneaux et les livres.

![Inventaire créatif](docs/images/inventaire-creatif.png)

## Jouer

Téléchargez l'archive de votre système depuis la page des [versions](../../releases/latest), décompressez-la et lancez `epicube-craft`. Le dossier `audio` doit rester à côté de l'exécutable.

| Système | Ce qu'il faut |
|---|---|
| Windows 10 ou 11 | carte graphique compatible Vulkan ou DirectX 12, pilotes à jour |
| Linux | carte graphique compatible Vulkan, bibliothèque son ALSA |
| macOS | Metal (tous les Mac récents) ; clic droit puis « Ouvrir » au premier lancement, l'exécutable n'étant pas signé |

Les commandes principales : `ZQSD` (ou `WASD`) pour bouger, `Espace` pour sauter, `E` pour l'inventaire, `T` pour le chat, `/` pour une commande, `V` pour parler, `F3` pour les informations. Une manette est reconnue toute seule ; sur un écran tactile, des commandes s'affichent. Le détail est dans le [guide du joueur](docs/jouer.md).

## Compiler

Il faut [Rust](https://rustup.rs) ; la version utilisée est fixée par le projet et s'installe toute seule. Sous Linux, ajoutez les en-têtes de la bibliothèque son, par exemple `sudo apt install build-essential pkg-config libasound2-dev`.

```bash
cargo run --release -p client
```

Pour produire un dossier prêt à distribuer : `sh scripts/empaqueter.sh` (macOS, Linux) ou `scripts\empaqueter.ps1` (Windows). Voir [compiler et distribuer](docs/compiler.md).

## Documentation

| Page | Contenu |
|---|---|
| [Guide du joueur](docs/jouer.md) | commandes, modes de jeu, difficultés, chat et commandes, chat vocal, réglages |
| [Tout se fabrique à l'atelier](docs/plan-fabrication.md) | bâtir morceau par morceau, les matières au kilo, la forge et le four, les 2 492 schémas du jeu |
| [Les postes](docs/plan-postes.md) | le four, la forge, les machines, les coffres et l'inventaire : des interfaces réelles, sans cases |
| [Porter pour de vrai](docs/plan-portage.md) | un sac de 35 kg, les gros blocs par morceaux, la brouette et la charrette |
| [L'interface](docs/plan-interface.md) | ses règles, la carte, la barre latérale |
| [Le monde](docs/monde.md) | biomes, mondes, structures, créatures, objets, armures, ferme, circuits |
| [Jouer et serveur](docs/serveur.md) | rejoindre et héberger une partie, amis, modes de jeu, serveur dédié, sauvegardes |
| [Comptes des joueurs](docs/comptes.md) | jeton signé, branchement du launcher et du service de comptes, réglage d'un serveur |
| [Modifier le jeu](docs/modifier-le-jeu.md) | les quatre sortes de modifications (mods, plugins, extensions, packs de ressources), les modèles à copier |
| [Mods](docs/mods.md) | installer des mods (serveur et joueur), en écrire en Go ou en Rust, modes de jeu, les publier |
| [Plugins](docs/plugins.md) | ce qui ne tourne que sur le serveur : accueil, modération, commandes ; en écrire en Go ou en Rust |
| [Extensions](docs/extensions.md) | ce qui ne change que l'expérience du joueur : boussole, images par seconde, vision nocturne, équipement ; toutes éteintes au départ ; en écrire en Go ou en Rust |
| [Modifier les ressources](docs/ressources.md) | textures (résolution 16 à 128, relief profond, ombres du soleil, eau, halo), packs de ressources (une texture par fichier, sons), modèles Blockbench, sons |
| [Compiler et distribuer](docs/compiler.md) | compilation par système, empaquetage, tests, mesure des performances |
| [Architecture](docs/architecture.md) | organisation du code, protocole, rendu, formats de sauvegarde |
| [Parité avec Minecraft](docs/parite-minecraft.md) | inventaire complet face à Minecraft 26.3, et l'ordre des chantiers |
| [Plan du monde des USA](docs/plan-usa.md) | un monde par pays relié par des portails, aucune limite de contenu, les USA en détail ; rien n'est encore programmé |
| [Plan du monde Astral et du réalisme](docs/plan-realisme-astral.md) | où en est le jeu et ce qui reste à faire : le monde Astral (vasque, retour par l'eau, mort), puis le jeu réaliste âge par âge ; 155 lots et les décisions à prendre |
| [Plan des mods Minecraft](docs/plan-mods.md) | Create et toute sa suite, SpaceCraft et les autres mods réalistes, étudiés puis refaits avec nos ateliers et nos lois ; 94 lots et 560 schémas ; rien n'est encore programmé |

![Les objets du jeu](docs/images/objets.png)

## Hiérarchie des dépôts

Epicube Craft se concentre sur l'ordinateur. Ce dépôt ne contient que la version PC (Windows, macOS, Linux), son serveur et ses services en ligne. Les autres plateformes sont **en pause** depuis le 13 décembre 2026 : chacune a son propre dépôt, figé à la version 0.20.3 (étiquette `pause-0.20.3`) et archivé sur GitHub.

| Dépôt | Contenu | État |
|---|---|---|
| **epicube-craft** (ce dépôt) | `client` (le jeu), `server` (le serveur, aussi embarqué pour le solo), `shared`, `modkit` (mods, plugins et extensions en Rust), `kit-go` (mods, plugins et extensions en Go), `modes` (les modes de jeu), `extensions-du-jeu`, `modeles`, `annuaire` (parties en ligne, relais, skins) | actif |
| [epicube-craft-web](https://github.com/Louisdelez/epicube-craft-web) | le jeu dans le navigateur (WebAssembly) | en pause, retiré de la production |
| [epicube-craft-mobile](https://github.com/Louisdelez/epicube-craft-mobile) | iPhone, iPad, Android (téléphones, tablettes, télévisions), Apple TV | en pause, plus publié |
| [epicube-craft-roblox](https://github.com/Louisdelez/epicube-craft-roblox) | l'expérience Roblox et son pont vers les parties | en pause, retiré de la production |

L'étiquette `avant-separation` de ce dépôt marque le dernier état commun. En production, il ne reste que le PC : la version web (craft.epicube.ch affiche une page « Coming soon ») et le pont Roblox sont arrêtés depuis le 13 décembre 2026 ; craft.epicube.ch ne sert plus que l'API du jeu PC (annuaire, skins, relais). Les numéros de plateforme du protocole, la règle de vitesse des joueurs Roblox et la passerelle WebSocket de l'annuaire restent dans le code, pour pouvoir relancer ces versions.

Sur le disque de développement, les versions en pause sont rangées à part : `EpicubeCraft-en-pause/{web,mobile,roblox}`, à côté de `EpicubeCraft`.

## État du projet

**Parité avec Minecraft Java 26.3** : sur les 3 158 éléments de Minecraft passés en revue (blocs, objets, créatures, mécaniques, génération du monde, interface), 3 157 fonctionnent à l'identique, le seul écart étant voulu (l'écran titre n'a qu'un bouton « Jouer ») ; Epicube y ajoute la résolution de rendu et le chat vocal. Les règles et les chiffres sont ceux de Minecraft ; le code, les textures, les sons et les noms sont propres au jeu. Le détail et ce qui reste sont dans [Parité avec Minecraft](docs/parite-minecraft.md).

Le jeu est développé et joué sur macOS. Le code compile pour Windows et Linux, mais ces deux versions n'ont pas encore été essayées en jeu : les retours sont bienvenus. Les limites connues sont listées à la fin de chaque page de la documentation.

## Licences

- **Code** : [MIT](LICENSE).
- **Sons et musiques** : domaine public (CC0), sources et auteurs dans [audio/CREDITS.md](audio/CREDITS.md).
- **Police** : l'alphabet latin est dessiné pour le jeu, sous la même licence que le code ; les kana et les kanji viennent de la police libre Misaki Gothic de Num Kadoma (licence dans [client/src/police/LISEZMOI.md](client/src/police/LISEZMOI.md)).
