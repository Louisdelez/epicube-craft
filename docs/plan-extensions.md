# Plan : recréer les 100 mods client de Minecraft en extensions

Le 18 décembre 2026, on a classé les 100 mods « côté client » de Minecraft qui ajoutent de la jouabilité. Le classement suit les téléchargements Modrinth et compte les mods de triche, mais pas les mods d'optimisation, de pur décor, ni les bibliothèques. Ce plan dit comment les recréer en [extensions](extensions.md) d'Epicube Craft : ce que le système sait faire aujourd'hui, ce qu'il faut lui ajouter, et dans quel ordre.

## En bref

- **100 mods → 50 nouvelles extensions, 3 extensions du jeu enrichies (*Mini-carte*, *Images par seconde et ping*, *Équipement*), 8 fonctions du jeu lui-même.** Plusieurs mods font la même chose : les cinq zooms deviennent une seule extension *Zoom* avec des styles, JEI, EMI et REI deviennent *Recettes*, etc.
- **4 mods sont déjà couverts** par les extensions du jeu : Gamma Utils et Full Brightness Toggle (*Vision nocturne*), FPS Display (*Images par seconde et ping*), uku's Armor HUD (*Équipement*).
- **Presque tout le reste demande d'agrandir le kit.** Aujourd'hui une extension lit la position, la vie, la faim, le regard, les objets portés, la carte et les créatures autour, puis dessine sur le HUD. Pour aller plus loin il lui faut 18 capacités nouvelles (C1 à C18 ci-dessous), qu'on ajoute en six vagues.
- **Le grand choix est la vague 5 : laisser une extension agir** (cliquer dans l'inventaire, poser, frapper, envoyer une commande). C'est ce qui permet le tri d'inventaire, la pose façon Bedrock, mais aussi les triches. La règle actuelle, « une extension lit et dessine, jamais n'agit », change. Les propositions sont dans [Décisions](#décisions-à-prendre).

## Ce que le système sait faire aujourd'hui

D'après [`kit-go/client`](../kit-go/client) et [`client/src/extensions.rs`](../client/src/extensions.rs) :

| Sait faire | Ne sait pas faire |
|---|---|
| dessiner sur le HUD : texte, rectangle, icône d'objet, quadrilatère, grille | ouvrir sa propre fenêtre (`OpenScreen` n'est offert qu'aux mods) |
| lire la position, la vie, la faim, le cap, l'objet tenu, l'armure, le nombre d'un objet, l'heure, le monde, le mode, le F3 ouvert, les FPS, le ping | lire la saturation, l'expérience, l'air, les effets, la recharge d'attaque, la monture, le biome, la lumière, l'inventaire complet |
| lire la carte vue du ciel (256 × 256) et les créatures autour (sorte, x, z) | savoir ce que le joueur vise, lire un bloc, la vie d'une créature, un objet au sol |
| réagir aux touches enfoncées (`OnKey`, noms bruts) | déclarer ses touches dans *Contrôles*, savoir qu'une touche reste enfoncée, la molette |
| ses réglages (roue), la vision nocturne, réserver une zone de l'écran | garder des données (points de passage), dessiner dans le monde en 3D, toucher à la caméra |
| écrire dans son propre chat, jouer un son | agir : cliquer une case, poser, frapper, envoyer un message |

Le jeu a déjà, en natif, des fonctions que certains mods ajoutent à Minecraft : la manette et le tactile ([`pad.rs`](../client/src/pad.rs)), courir et s'accroupir en bascule, l'écran F3, les vues F5, la caméra cinématique, la capture F2 et la capture panoramique, le carnet des statistiques et l'emaki des exploits.

## Les capacités à ajouter

Chaque capacité se fait de la même façon : la fonction côté jeu ([`client/src/extensions.rs`](../client/src/extensions.rs), nouveaux codes `eop`), son appel en Go ([`kit-go/client/extension.go`](../kit-go/client/extension.go)) et en Rust ([`modkit`](../modkit)), un test comme ceux de `extensions.rs`, et sa ligne dans [Extensions](extensions.md).

| Code | Capacité | Ce qu'on ajoute au kit | Taille |
|---|---|---|---|
| **C1** | État du joueur | saturation, épuisement, niveau et barre d'expérience, air, points d'armure et de résistance, absorption, effets (nom, niveau, temps restant), recharge d'attaque, charge de l'objet utilisé (arc, trident, longue-vue), case choisie, les 36 cases de l'inventaire, vitesse, vol en élytre, monture (vie, saut, vitesse), biome, lumière (bloc, ciel), joueurs connectés et leur ping | M |
| **C2** | Visée | ce que le joueur regarde : bloc (mot, position, face, outil qui le casse, avancement du minage) ou créature (sorte, nom, numéro) ; option « en ignorant les plantes » | S |
| **C3** | Entités détaillées | `Nearby` enrichi : numéro, sorte, nom, y, vie et vie maximale, armure, nom affiché ; objets au sol (objet, âge), TNT (mèche), flotteur de canne à pêche, cristaux | M |
| **C4** | Blocs du monde chargé | bloc à (x, y, z), lumière d'un bloc, biome, « une créature peut apparaître ici » ; seulement dans les chunks que le joueur a reçus | S |
| **C5** | Événements | `OnTick` (20 par seconde), objet ramassé, dégâts reçus et donnés, coup porté, mort (position), exploit obtenu, entrée dans une contrée ou un monde, totem utilisé, écran ouvert ou fermé, refus de dormir, touche de pêche | M |
| **C6** | Remplacer un élément du HUD | `Hide("viseur" / "vie" / "faim" / "armure" / "effets" / "monture" / "f3" / "liste-joueurs")` : le jeu ne le dessine plus pour cette image, l'extension dessine le sien | S |
| **C7** | Fiches d'objets | pour un objet : enchantements (nom, niveau, description), nourriture (faim, saturation, effets), outil (dégâts, vitesse d'attaque, vitesse de minage par bloc), contenu (boîtes, bourses), rareté, durabilité, texte de description | M |
| **C8** | Infobulles et inventaires | case survolée dans un écran du jeu, contenu de l'écran ouvert (coffre, artisanat, commerce), `OnTooltip(objet) → lignes ajoutées`, dessin par-dessus un écran du jeu | L |
| **C9** | Fenêtres d'extension | `OpenScreen` / `CloseScreen` pour les extensions, clics, texte, molette, glisser ; la fenêtre peut aussi s'ouvrir par une touche | M |
| **C10** | Recettes et contenu | toutes les recettes (artisanat, cuisson, alambic, tailleur, forge), usages d'un objet, liste des objets par onglet créatif, commerces vus, exploits et leurs conditions, statistiques | L |
| **C11** | Mémoire | `Store(clé, valeur)` gardé par extension et par monde ou serveur (points de passage, coffres vus, carte explorée) ; importer ou exporter un fichier choisi par le joueur (plans Litematica) | M |
| **C12** | Touches déclarées | l'extension nomme ses actions (« Zoom », « Point de passage ») ; elles paraissent dans *Contrôles*, réglables ; touche maintenue, relâchée, molette, modificateurs | S |
| **C13** | Dessin dans le monde | en 3D, à une position du monde : texte et barre tournés vers le joueur, contour de bloc ou de boîte, ligne (rayon, chemin), carré coloré sur une face, bloc fantôme translucide | XL |
| **C14** | Caméra | champ de vision (zoom), position et orbite de la caméra (3ᵉ personne libre, épaule), caméra détachée du joueur (caméra libre), regard libre sans tourner le joueur, roulis | L |
| **C15** | Actions du joueur | ce que le joueur pourrait faire lui-même, au même rythme : cliquer une case (gauche, droit, Maj, échange), choisir une case de la barre, utiliser, attaquer une créature visée, sauter, s'accroupir, jeter, orienter le regard, poser sur une face, envoyer un message ou une commande ; et annuler une action du joueur (objet verrouillé) | L |
| **C16** | Chat | lire les messages reçus, réécrire leur affichage (tête, heure, filtre), garder l'historique, aider la saisie (emojis, calcul) | M |
| **C17** | Effets locaux | montrer chez soi seulement : un coup sur une créature, la disparition d'une entité, avant la réponse du serveur | M |
| **C18** | Captures et relecture | capture en très haute définition, galerie des captures, enregistrement des paquets reçus et relecture : **mieux dans le jeu lui-même** qu'en extension (fichiers, disque, mémoire) | XL |

## Les 100 mods, un par un

Taille de l'extension : **S** quelques heures, **M** un à deux jours, **L** une semaine, **XL** plusieurs semaines (la capacité à ajouter n'est pas comptée). ✅ : déjà couvert. ⚙️ : à faire dans le jeu, pas en extension. 🎯 : triche.

| # | Mod | Extension Epicube | Capacités | Taille | Vague |
|---|---|---|---|---|---|
| 1 | Xaero's Minimap | *Mini-carte* (existe) : points de passage, flèches vers eux, point de mort | C5, C11, C12, C13 | M | 3 |
| 2 | Xaero's World Map | **Carte du monde** : plein écran, zones explorées gardées, points de passage | C9, C11 | L | 3 |
| 3 | AppleSkin | **Faim détaillée** : saturation et épuisement sur la barre, valeur des aliments | C1, C6, C7, C8 | M | 2 |
| 4 | JEI | **Recettes** : liste des objets, recherche, recettes et usages, favoris | C8, C9, C10, C11, C12 | XL | 2 |
| 5 | Jade | **Visée** : nom et infos de ce qu'on regarde, outil nécessaire, vie | C2, C3, C7 | M | 1 |
| 6 | Zoomify | **Zoom** : zoom à la touche, molette, transition douce | C12, C14 | S | 4 |
| 7 | Mouse Tweaks | **Souris d'inventaire** : glisser pour répartir, molette pour déplacer | C8, C15 | M | 5 |
| 8 | Chat Heads | **Têtes dans le chat** | C16 | S | 5 |
| 9 | Controlling | ⚙️ recherche dans *Contrôles* | — | S | 6 |
| 10 | Inventory Profiles Next | **Tri de l'inventaire** : tri, réapprovisionnement, profils d'équipement | C5, C8, C11, C15 | L | 5 |
| 11 | Shulker Box Tooltip | **Contenu des boîtes** au survol | C7, C8 | S | 2 |
| 12 | Enchantment Descriptions | **Enchantements expliqués** | C7, C8 | S | 2 |
| 13 | BetterF3 | **Écran d'informations** : F3 en sections réglables et colorées | C1, C2, C4, C6 | M | 1 |
| 14 | EMI | → *Recettes* | — | — | 2 |
| 15 | More Chat History | → *Chat amélioré* (historique plus long) | C16 | S | 5 |
| 16 | Litematica | **Plans** : charger un plan, le voir en fantôme, liste des matériaux, erreurs de pose | C4, C9, C11, C13 | XL | 3 |
| 17 | Better Advancements | **Exploits** : emaki en arbre, plus grand, recherche | C9, C10 | M | 2 |
| 18 | REI | → *Recettes* | — | — | 2 |
| 19 | Better Mount HUD | **Monture** : vie de la monture et faim ensemble, saut | C1, C6 | S | 1 |
| 20 | Controlify | ⚙️ la manette existe ([`pad.rs`](../client/src/pad.rs)) | — | — | 6 |
| 21 | Freecam | **Caméra libre** 🎯 (voit à travers les murs) | C12, C14 | M | 4 |
| 22 | Better Third Person | **Troisième personne** : tourner autour du joueur | C14 | M | 4 |
| 23 | Dynamic Crosshair | **Viseur dynamique** : selon ce qu'on vise et ce qu'on tient | C1, C2, C6 | S | 1 |
| 24 | Better Statistics Screen | **Statistiques** : carnet lisible, tri, recherche | C9, C10 | M | 2 |
| 25 | Fabrishot | ⚙️ capture en très haute définition | C18 | S | 6 |
| 26 | ReplayMod | ⚙️ enregistrer et rejouer | C18 | XL | 6 |
| 27 | Cut Through | **Frapper à travers** les plantes | C2, C15 | S | 5 |
| 28 | Paginated Advancements | → *Exploits* | — | — | 2 |
| 29 | Item Highlighter | **Objets nouveaux** marqués dans l'inventaire | C5, C8 | S | 2 |
| 30 | InvMove | **Marcher inventaire ouvert** | C15 | S | 5 |
| 31 | Pick Up Notifier | **Objets ramassés** | C5 | S | 1 |
| 32 | JourneyMap | → *Mini-carte* et *Carte du monde* | — | — | 3 |
| 33 | Durability Tooltip | **Usure en chiffres** dans l'infobulle | C8 | S | 2 |
| 34 | AdvancementInfo | → *Exploits* (conditions manquantes) | — | — | 2 |
| 35 | Gamma Utils | ✅ *Vision nocturne* | — | — | — |
| 36 | Better Ping Display | *Images par seconde et ping* (existe) : ping des autres dans la liste Tab | C1, C6 | S | 1 |
| 37 | Flashback | ⚙️ → relecture (n° 26) | — | — | 6 |
| 38 | Shoulder Surfing Reloaded | → *Troisième personne*, vue d'épaule | — | — | 4 |
| 39 | Do a Barrel Roll | **Vol d'élytre** : roulis, pilotage façon avion | C1, C14, C15 | M | 5 |
| 40 | InventoryHUD+ | **Inventaire à l'écran** : inventaire, effets, armure | C1 | S | 1 |
| 41 | Zume | → *Zoom* | — | — | 4 |
| 42 | uku's Armor HUD | ✅ *Équipement* | — | — | — |
| 43 | Neat | **Barres de vie** au-dessus des créatures | C3, C13 | M | 3 |
| 44 | Just Zoom | → *Zoom*, et longue-vue améliorée | — | — | 4 |
| 45 | Crafting Tweaks | **Artisanat rapide** : tourner, équilibrer, vider la grille | C8, C10, C15 | M | 5 |
| 46 | Overflowing Bars | **Vie et armure au-delà de 20** | C1, C6 | S | 1 |
| 47 | Traveler's Titles | **Noms des contrées** à l'entrée d'un pays ou d'un monde | C1, C5 | S | 1 |
| 48 | Enhanced Attack Indicator | **Indicateur de recharge** : arc, bouclier, nourriture | C1, C6 | S | 1 |
| 49 | TslatEntityStatus | **État des créatures** : vie, dégâts qui s'envolent | C3, C5, C13 | M | 3 |
| 50 | Status Effect Bars | **Effets détaillés** : barres et minuteurs | C1, C6 | S | 1 |
| 51 | Tweakeroo | **Outils de construction** : pose rapide, main réapprovisionnée, pose miroir | C2, C12, C15 | L | 5 |
| 52 | Monsters in the Closet | **Monstres du sommeil** : contours de ceux qui empêchent de dormir | C3, C5, C13 | S | 3 |
| 53 | Full Brightness Toggle | ✅ *Vision nocturne* | — | — | — |
| 54 | Chat Patches | **Chat amélioré** : heure, historique gardé entre les parties | C11, C16 | M | 5 |
| 55 | Bridging Mod | **Pose façon Bedrock** : devant et sous soi | C2, C15 | M | 5 |
| 56 | MiniHUD | **Surcouches** : coordonnées, lumière, zones d'apparition, bordures | C1, C4, C13 | L | 3 |
| 57 | Client Sort | → *Tri de l'inventaire* | — | — | 5 |
| 58 | Tool Stats | **Fiche d'outil** dans l'infobulle | C7, C8 | S | 2 |
| 59 | SwingThrough | → *Frapper à travers* | — | — | 5 |
| 60 | Bulk Villager Trading | **Commerce rapide** avec les villageois | C8, C15 | M | 5 |
| 61 | Held Item Info | **Objet tenu** : enchantements sous son nom | C7 | S | 2 |
| 62 | Camera Utils | → *Zoom* et *Troisième personne* | — | — | 4 |
| 63 | Better Recipe Book | → *Recettes*, présentation en livre | — | — | 2 |
| 64 | Marlow's Crystal Optimizer | **Cristaux et ancres instantanés** 🎯 | C5, C17 | M | 5 |
| 65 | Chat Tools | **Outils de chat** : filtres, alertes, macros (sans traduction : pas de réseau) | C11, C15, C16 | M | 5 |
| 66 | Reacharound | → *Pose façon Bedrock* | — | — | 5 |
| 67 | Ok Zoomer | → *Zoom* | — | — | 4 |
| 68 | FPS Display | ✅ *Images par seconde et ping* | — | — | — |
| 69 | TotemCounter | **Compteur de totems** | C5, C13 | S | 3 |
| 70 | Detail Armor Bar Reconstructed | **Barre d'armure détaillée** : enchantements et matières | C1, C6, C7 | S | 2 |
| 71 | Status Effect Timer | → *Effets détaillés* | — | — | 1 |
| 72 | Accurate Block Placement Reborn | → *Pose façon Bedrock*, pose en ligne | — | — | 5 |
| 73 | WTHIT | → *Visée* | — | — | 1 |
| 74 | Lighty | → *Surcouches*, lumière au sol | — | — | 3 |
| 75 | Screenshot Viewer | ⚙️ galerie des captures | C18 | M | 6 |
| 76 | Emoji Type | → *Outils de chat* | — | — | 5 |
| 77 | Amecs | ⚙️ touches combinées dans *Contrôles* | — | S | 6 |
| 78 | Inventory Sorting | → *Tri de l'inventaire* | — | — | 5 |
| 79 | CalcMod | → *Outils de chat*, calculatrice | — | — | 5 |
| 80 | Crosshair Indicator | → *Viseur dynamique* | — | — | 1 |
| 81 | Command Keys | **Touches de commandes** | C12, C15 | S | 5 |
| 82 | Health Indicators | → *Barres de vie* | — | — | 3 |
| 83 | MidnightControls | ⚙️ manette et tactile existent | — | — | 6 |
| 84 | Item Scroller | → *Souris d'inventaire* | — | — | 5 |
| 85 | Litematica Printer | → *Plans*, mode « imprimante » 🎯 | C15 | L | 5 |
| 86 | Freelook | → *Troisième personne*, regard libre | — | — | 4 |
| 87 | Leawind's Third Person | → *Troisième personne* | — | — | 4 |
| 88 | ClearDespawn | **Objets qui vont disparaître** clignotent | C3, C13 | S | 3 |
| 89 | XPlus Autofish | **Pêche automatique** 🎯 | C3, C5, C15 | S | 5 |
| 90 | Hero's Anchor Optimizer | → *Cristaux et ancres instantanés* 🎯 | — | — | 5 |
| 91 | Mouse Wheelie | → *Souris d'inventaire* et *Tri de l'inventaire* | — | — | 5 |
| 92 | Effect Timer Plus | → *Effets détaillés* | — | — | 1 |
| 93 | Inventory Essentials | → *Souris d'inventaire* | — | — | 5 |
| 94 | More Overlays Updated | → *Surcouches* | — | — | 3 |
| 95 | ItemLocks | **Objets verrouillés** : impossible à jeter ou déplacer par erreur | C8, C11, C15 | M | 5 |
| 96 | ClickThrough Plus | **Ouvrir à travers** panneaux et cadres | C2, C15 | S | 5 |
| 97 | Pro Placer | → *Pose façon Bedrock* | — | — | 5 |
| 98 | Mining Speed Tooltips | → *Fiche d'outil* | — | — | 2 |
| 99 | Immersive Armor HUD | ✅ *Équipement* (une disposition de plus) | — | S | 1 |
| 100 | Equipment Compare | **Comparer l'équipement** au survol | C7, C8 | S | 2 |

## Les vagues

Chaque vague commence par ses capacités (jeu, kit Go, kit Rust, tests, documentation), puis ses extensions. Une vague est finie quand chaque extension a été vue marcher en jeu, dans le monde de démonstration.

### Vague 1 : lire plus, remplacer le HUD (C1 à C6)

Les capacités qui ne font que lire, sans changer la règle « lire et dessiner ».

Extensions : *Visée*, *Écran d'informations*, *Monture*, *Viseur dynamique*, *Objets ramassés*, *Inventaire à l'écran*, *Vie et armure au-delà de 20*, *Noms des contrées*, *Indicateur de recharge*, *Effets détaillés*. Plus le ping des autres dans *Images par seconde et ping* et une disposition de plus dans *Équipement*.

16 mods couverts (n° 5, 13, 19, 23, 31, 36, 40, 46, 47, 48, 50, 71, 73, 80, 92, 99).

**Faite** (décembre 2026). Ce qui diffère du plan :

- La saturation et l'épuisement ne sont pas lus : le serveur ne les envoie pas au joueur (Minecraft non plus). Ils reviennent à *Faim détaillée*, en vague 2, avec un message de plus.
- La vie des créatures, elle, est envoyée : le serveur la dit à ceux qui sont autour quand elle change (`MobHealth`, protocole 55). Le prochain déploiement doit donc partir avec la version du jeu.
- L'événement « entrée dans un monde » est le même que « entrée dans une contrée » (`OnBiome` donne aussi le monde) ; « coucher refusé » attend C9.
- Deux lectures de plus : `Taken()`, la place déjà prise par les autres extensions (la *Visée* se range sous la boussole, les *Effets détaillés* à côté de la mini-carte), et `TextSize`, un texte plus grand ou plus petit.
- Les extensions de la vague sont livrées avec le jeu, éteintes sauf la *Visée*.

### Vague 2 : objets, infobulles, fenêtres, recettes (C7 à C10)

Le plus gros morceau est *Recettes* : il remplace JEI, EMI, REI et le livre de recettes amélioré, quatre mods parmi les plus téléchargés. Les fenêtres d'extension (C9) servent aussi aux *Exploits* et aux *Statistiques*.

Extensions : *Faim détaillée*, *Recettes*, *Contenu des boîtes*, *Enchantements expliqués*, *Exploits*, *Statistiques*, *Objets nouveaux*, *Usure en chiffres*, *Fiche d'outil*, *Objet tenu*, *Barre d'armure détaillée*, *Comparer l'équipement*.

18 mods couverts (n° 3, 4, 11, 12, 14, 17, 18, 24, 28, 29, 33, 34, 58, 61, 63, 70, 98, 100).

**Faite** (décembre 2026). Ce qui diffère du plan :

- La saturation et l'épuisement arrivent du serveur, au dixième près et seulement quand ils changent (`Satiety`, protocole 56). Comme pour la vague 1, le prochain déploiement doit partir avec la version du jeu.
- *Recettes* n'attend pas C11 et C12 : ses favoris durent le temps de la partie, et ses touches sont fixes (**R** la liste, **R** et **U** sur un objet d'un écran du jeu). *Exploits* s'ouvre par **J**, *Statistiques* par **K**. Toutes trois passeront aux Contrôles et à la mémoire avec la vague 3.
- La liste des objets ne coûte rien à chaque image : elle est lue une fois, à l'ouverture, et la recherche ne filtre que les noms. La borne des 10 ms n'a pas été un problème.
- Les fenêtres d'extension s'ouvrent aussi par-dessus un écran du jeu (*Recettes* sur l'inventaire) : tant qu'elles sont ouvertes, l'écran du dessous ne reçoit ni clic, ni molette, ni touche, et Échap ferme d'abord la fenêtre de l'extension.
- Deux fonctions de plus : `Slots()`, toutes les cases de l'écran ouvert, pour dessiner sur elles (*Usure en chiffres*, *Objets nouveaux*) ; `Above()`, pour dessiner par-dessus le HUD du jeu (les chiffres sur la barre rapide, la barre de *Faim détaillée*).
- *Objets nouveaux* regarde l'inventaire deux fois par seconde plutôt que les ramassages : un objet fabriqué, sorti d'un coffre ou donné par une commande est nouveau lui aussi.
- Les extensions de la vague sont livrées avec le jeu, éteintes.

### Vague 3 : mémoire, touches, dessin dans le monde (C11 à C13)

C13 est la capacité la plus lourde côté rendu : des textes, des barres et des blocs fantômes dessinés dans la scène 3D, avec la profondeur. Elle ouvre les barres de vie, les surcouches et *Plans*.

Extensions : *Mini-carte* (points de passage), *Carte du monde*, *Plans*, *Barres de vie*, *État des créatures*, *Monstres du sommeil*, *Surcouches*, *Compteur de totems*, *Objets qui vont disparaître*.

**Faite** (décembre 2026). Ce qui diffère du plan :

- La mémoire (`Store`) est gardée pour chaque monde, dans `extensions-donnees/<extension>/<monde>.txt` ; les fichiers d'une extension (ses plans) vont dans son dossier `fichiers`, le même partout, que `OpenFiles()` ouvre chez le joueur : pas de boîte de choix de fichier (décision 5).
- Les touches des extensions sont des réglages `touche`, qu'on change dans la roue de l'extension ou dans les Contrôles (vague 6). Elles ne partent pas quand une autre extension a sa fenêtre ouverte.
- Une extension peut lire la mémoire et les fichiers d'une autre qu'elle nomme (`"lit"`) : la *Carte du monde* montre les points de la *Mini-carte*, *Plans en imprimante* lit le plan posé par *Plans*.
- `Block()` rend `"air"`, `"eau"` et `"lave"` ; un bloc sans nom propre rend `"bloc_<numéro>"`.
- *Plans* s'ouvre par **[** (H est la liste des points de la *Mini-carte*), *Surcouches* par **F7**.

### Vague 4 : caméra (C14)

Extensions : *Zoom* (5 mods), *Troisième personne* (5 mods), *Caméra libre*.

**Faite** (décembre 2026). *Zoom* sur **C** (tenue, ou en bascule), *Troisième personne* sur **F4** (derrière, épaule) avec le regard libre sur **Alt**, *Caméra libre* sur **F8**. La caméra libre est marquée triche : un serveur qui refuse les extensions qui agissent la coupe aussi.

### Vague 5 : agir, le chat, les triches (C15 à C17)

Cette vague change la règle des extensions : elles agissent comme le joueur. À ne commencer qu'après les décisions ci-dessous.

Extensions : *Souris d'inventaire*, *Tri de l'inventaire*, *Artisanat rapide*, *Commerce rapide*, *Objets verrouillés*, *Marcher inventaire ouvert*, *Frapper à travers*, *Pose façon Bedrock*, *Outils de construction*, *Ouvrir à travers*, *Touches de commandes*, *Vol d'élytre*, *Têtes dans le chat*, *Chat amélioré*, *Outils de chat*. Les triches 🎯 : *Plans* en imprimante, *Pêche automatique*, *Cristaux et ancres instantanés*.

**Faite** (décembre 2026), selon les décisions proposées plus bas :

- Une extension n'agit qu'avec `"actions": true` ; la Bibliothèque l'écrit (`[agit]`, `[triche]`) avant qu'on l'allume. Ses actions passent dans une file, vingt par seconde au plus pour toutes les extensions (une ligne du chat en vaut dix), et le serveur juge chacune.
- La règle du monde `extensions_agissantes` (vraie d'origine) part au joueur à son arrivée et quand elle change (`ExtPolicy`, protocole 57). Fausse, les fonctions qui agissent rendent une erreur et les triches ne tournent plus.
- Les gestes (`Press`, `Hold`) sont des touches et des clics du joueur : le jeu les traite comme les siens (le retour en garde de l'arme, la portée, la prévision d'un bloc posé).
- Une ligne du chat passe d'une extension à l'autre : chacune lit ce que les précédentes en ont fait.
- Ce qui manque encore, faute de quoi certaines extensions font moins que leur mod : prendre dans le sac sans écran ouvert (le réapprovisionnement ne prend que dans la barre rapide), casser un bloc à une case donnée (le miroir ne casse pas), savoir si un bloc s'utilise au clic droit, annuler le clic du joueur (*Ouvrir à travers* passe par une touche sur les panneaux).
- *Cristaux et ancres* : le cristal est le reiseki, l'ancre le toro de rappel.

### Vague 6 : dans le jeu lui-même (C18 et le reste)

Ces mods comblent des manques de Minecraft qu'Epicube a déjà comblés, ou qui seraient bancals en extension :

- **Contrôles** : la recherche (Controlling) et les touches combinées (Amecs). **Faite** (décembre 2026) : un champ de recherche (l'action ou sa touche), la molette pour la suite ; Ctrl, Maj ou Alt tenus en choisissant la touche en font une touche combinée ; les touches des extensions allumées suivent celles du jeu.
- **Manette** : déjà là ; vérifier qu'elle va aussi loin que Controlify (vibrations, menu radial, liaisons par manette). **Faite** (décembre 2026) : les vibrations (coup reçu, bloc cassé, explosion proche, omamori, arc bandé, touche à la pêche ; réglage *Vibrations*, sans effet sur macOS où gilrs ne fait pas vibrer), le menu radial (croix haut tenue, manche droit pour choisir : vue, chat, capture, interface, exploits, amis, actions rapides, jeter) et la page *Manette* des Contrôles (un bouton par action, changé en appuyant sur la manette).
- **Captures** : une capture en très haute définition (Fabrishot), une galerie (Screenshot Viewer). **Fait** ([`shashin.rs`](../client/src/shashin.rs)) :
  - « Taille des captures » (Écran, 2×, 4×, 8K, 16K sur le grand côté) : F2 dessine l'image suivante hors écran à cette taille, l'interface agrandie avec elle, ou sans elle (« Capture sans interface », comme F1). La taille tient dans la plus grande texture et le plus grand tampon de la carte, et dans 16K ; sans la mémoire, la capture se fait à la taille de l'écran. Le PNG s'écrit sur un fil à part : le jeu ne s'arrête que le temps de l'image.
  - La galerie « Captures » (écran titre et pause) : les captures du dossier, de la plus récente à la plus ancienne, douze vignettes par page ; une capture en grand avec son nom, sa taille, son poids et sa date, ouvrir, le dossier, supprimer (après confirmation, sans corbeille), précédente et suivante (flèches, Suppr, Échap). Les réglages de la capture sont en haut de la galerie. Les images sont lues ligne à ligne et réduites sur deux fils ; seules les vignettes de la page et une image en grand tiennent en mémoire, dans une page à part (16 Mo), rendue à la fermeture.
- **Relecture** : enregistrer les paquets reçus, puis rejouer avec une caméra libre et des trajectoires de caméra (ReplayMod, Flashback). C'est la fonction la plus lourde du plan.
  - Faite sans les trajectoires de caméra ([`client/src/relecture.rs`](../client/src/relecture.rs)). L'écran titre ouvre **Relectures** : l'interrupteur *Enregistrer mes parties*, puis la liste (nom, date, durée, taille) avec *Regarder*, *Renommer* et *Supprimer*.
  - L'enregistrement part avec la connexion (voyant **REC** en jeu, *Arrêter l'enregistrement* dans la pause) : tout ce que le serveur envoie, à l'heure de son arrivée, et vingt fois par seconde l'état du joueur (position, regard, coup de bras, objets tenus, armure, accroupi...). Le fichier `relectures/<date>.relecture` s'écrit par blocs compressés de cinq secondes au plus ; il porte la version du protocole, et une relecture d'une autre version est refusée avec un message clair.
  - La relecture remplace le serveur : le joueur enregistré devient un autre joueur, on regarde d'une caméra libre qui traverse tout (la souris, les touches de déplacement, E et Maj pour monter et descendre, la course plus vite, la molette règle sa vitesse). Espace met en pause, Haut et Bas changent la vitesse (de x0,25 à x8), Gauche et Droite reculent ou avancent de dix secondes, Tab rend la souris pour cliquer sur la frise, N donne la vision nocturne, H masque les commandes. Reculer reprend la relecture du début et rejoue vite jusqu'au point voulu, la caméra restant où elle est.
  - Reste à faire : les trajectoires de caméra (images clés), et commencer un enregistrement au milieu d'une partie (il faudrait d'abord recevoir tout ce qui entoure le joueur).

## Décisions à prendre

Les cinq décisions ont été prises comme proposé (décembre 2026), sauf la cinquième : pas de boîte de choix de fichier, un dossier de fichiers par extension.

1. **Les extensions peuvent-elles agir ?** Proposition : oui, mais seulement avec une permission `"actions": true` dans `extension.json`, affichée au joueur à l'installation. Les actions sont limitées au rythme d'un humain (par exemple 20 par seconde), et le serveur reste seul juge de ce qu'elles font.
2. **Un serveur peut-il refuser les extensions qui agissent ?** Proposition : oui. Le serveur envoie un drapeau, et le jeu officiel coupe C15 et C17 chez ceux qui le rejoignent. Un client trafiqué pourra passer outre, mais pas les joueurs ordinaires. Les extensions 🎯 sont ainsi permises en solo et sur les serveurs qui les acceptent.
3. **Les triches dans la Bibliothèque.** Proposition : les publier avec une étiquette « triche » visible, ou ne pas les publier du tout et les laisser aux dossiers `extensions`.
4. **Lesquelles sont « du jeu ».** Aujourd'hui, cinq extensions sont livrées avec le jeu. Proposition : livrer celles de la vague 1, éteintes par défaut sauf *Visée*, et publier les autres dans la Bibliothèque d'Epicube Hub.
5. **Les fichiers de plans.** *Plans* doit lire des fichiers. Comme une extension n'a pas accès au disque, proposition : le jeu ouvre lui-même la boîte de choix de fichier, puis donne son contenu à l'extension (C11).

## Limites à garder en tête

- **10 ms par événement** : *Recettes* (recherche sur 1 800 objets) et *Carte du monde* devront répartir leur travail sur plusieurs images, ou être écrites en Rust.
- **2 000 dessins par image et par extension**, 512 créatures par `Nearby` : C13 aura besoin de ses propres limites.
- **Ce qu'une extension voit, le joueur l'a déjà reçu** : C3 et C4 ne lisent que les chunks et les entités envoyés par le serveur. Une extension X-ray ne verrait donc que les minerais déjà connus du client. Si le serveur cache les minerais non exposés (anti-X-ray), elle ne voit rien de plus.
- **Pas de réseau** : la traduction de Chat Tools ou les mises à jour de Resourcify restent impossibles.
