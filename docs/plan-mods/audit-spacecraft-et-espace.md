# Audit de SpaceCraft et des mods spatiaux

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Lecture du 1er janvier 2027. Les chemins `depot/…` partent de `sources/`. Les mentions [R1]… renvoient aux sources
des vraies valeurs (§ 6). « Calcul » veut dire : mon calcul, avec la formule écrite. Les lots RN, RS, RV… sont ceux de
`docs/plan-realisme-astral/`. Tout le spatial réel part de la **Terre** ; l'Astral reste un monde de fiction, sans orbite.

## 0. L'essentiel

**En une phrase** : notre noyau sait déjà mettre un objet en orbite avec la vraie loi, ce qu'aucun mod lu ne fait à taille et à durée réelles ;
il lui manque les ergols liquides, le guidage, le vide, la rentrée, l'amarrage et l'air à bord.

### 0.1 Ce que le noyau sait déjà

| besoin | ce qui existe | où |
|---|---|---|
| voler, tourner autour de la Terre | corps articulé, pas de 4 ms ; tour à 400 km : 92,42 min (vrai 92,4) | `science/src/engin.rs`, `engin/corps.rs` |
| quitter le haut du monde | au-dessus de 20 km, l'engin avance dans le vrai espace | `server/src/engins.rs` (`passer_les_bords`) |
| pousser à la poudre | col, pression, tuyère, éclatement ; 2 866 m/s contre 2 867 | `science/src/machine/propergol.rs` (`Moteur::lire`, `poussee`) |
| tourner sans rien rejeter | un volant lancé fait tourner son châssis à l'envers | essai `un_volant_se_lance_contre_son_chassis` (`corps.rs`) |
| casser, se couper en morceaux | énergie mangée pièce par pièce ; chaque morceau garde son élan | `engin/casse.rs` |
| tenir une pression, fuir, éclater | creux, débit sonique, paroi mince (48 bars contre 50) | `science/src/fluides.rs` |
| faire de la tôle de quelques millimètres | forme `Feuille`, au micromètre | `science/src/plan.rs` |
| séparer l'eau en O₂ et H₂ | rien sous 1,23 V ; 53 kWh/kg d'H₂ à 2 V | `science/src/fluides/cuves.rs` |
| calculer, mesurer, commander | moteurs, piles, processeur, langage, écran, radio | `electronique.rs`, `informatique.rs`, `machine/radio.rs` |
| nourrir, chauffer, user un corps | énergie, eau, sommeil, température | `science/src/vivant/corps.rs`, `server/src/organisme.rs` |
| cultiver, fermenter | 34 cultures ; l'alcool (15° au plus), futur ergol, reste à distiller | `vivant/cultures.rs`, `vivant/conserve.rs` |
| placer Soleil, Lune, planètes | vraies positions, éclipses | `shared/src/planete/astres.rs` |

### 0.2 Ce qui lui manque, dans l'ordre où le joueur en a besoin

1. **Faire bouillir autre chose que l'eau** (O₂, N₂, H₂ liquides, alcool, kérosène) : c'est aussi le mur de RN56 et de RN57.
2. **Le moteur à liquides** : chambre, pompe, paroi refroidie. La tuyère existe (`poussee`) ; il faut l'alimenter par deux liquides.
3. **Sentir et se tenir droit** : gyromètre, accéléromètre et chronomètre en pièces, tuyère sur cardan, petits jets de gaz froid.
4. **La rentrée** : le choc de l'air qui chauffe chaque face, la matière qui se consume.
5. **Le vide pour un corps** : aujourd'hui `Milieu.oxygene` est un oui/non (`science/src/machine.rs:57`) ; il faut des pressions par gaz (RN46).
6. **Deux engins qui se touchent** : aujourd'hui ils se traversent ; sans choc, pas d'amarrage.
7. **L'air, la chaleur et les écrans à bord** d'un engin (RS24, RS25, RN46 ne visent que des lieux fixes).
8. **Rayonner sa chaleur et recevoir le soleil** (RN47, RN54 : la lumière qui chauffe, puis celle qui donne du courant).
9. **Le temps accéléré en orbite**, pour un seul engin : il faut cinq jours vers la Lune et deux cents à deux cent soixante vers Mars (M12).
10. **Un sol et une pesanteur sur la Lune**, puis sur Mars. Aujourd'hui elles ne sont que dans le ciel.

### 0.3 Ce qu'un joueur construit, du banc d'essai à la Lune

| étape | ce qu'il bâtit (vraie taille, vraie masse) | modèle réel | manque |
|---|---|---|---|
| 1. Banc | moteur à poudre de 5 kg poussant sur une bascule ; on lit la poussée | — | rien |
| 2. Fusée-sonde | 300 kg, 6 m, un étage à propergol solide, parachute de soie | — | parachute qui s'ouvre |
| 3. Satellite | trois étages solides, 2,6 t, 9,54 m × 0,52 m ; 3 kg en orbite | SS-520-5 [R10] | tenir son cap |
| 4. Saut dans l'espace | 30 t, 351 kN, alcool + O₂ liquide ; capsule de 1,8 t ; 187 km | Mercury-Redstone [R11] | points 1 à 5 |
| 5. Orbite habitée | deux étages kérosène + O₂ : 91 t au départ pour 2 t en orbite (calcul, § M4) | Atlas, 120 t pour 1,36 t [R12] | les mêmes |
| 6. Retour | bouclier qui se consume, parachute de 23,6 m pour 2 t | Mercury | point 4 |
| 7. Station | module de 4,2 × 8 m, paroi de 4,8 mm : 1,7 t de coque nue | modules de l'ISS | points 6 à 8 |
| 8. Pesanteur | deux modules de 10 t et un câble de 112 m (172 kg), 4 tr/min | jamais fait à cette taille | câble (RN44) |
| 9. Lune | 8,7 km/s de plus, aller et retour, depuis l'orbite basse ; O₂ tiré du sol | Apollo | points 9 et 10 |

Rien de cela n'est donné : chaque ligne est un ouvrage à monter cube par cube. Les pièces sont détaillées dans chaque mécanisme (§ 2).

## 1. Mods lus

Téléchargements au 01/01/2027 : `M` = Modrinth, `C` = CurseForge. « Lu » : l'essentiel du code sur le thème (plus de 120 Ko lus) ;
« en partie » : les classes qui portent les mécanismes (20 à 115 Ko) ; « réglages » : constantes et quelques calculs (15 Ko au plus).
Dépôts dans `sources/`.

| mod | dépôt, version, Minecraft | licence | téléch. | ce qu'il apporte | code |
|---|---|---|---|---|---|
| **SpaceCraft** (Oxilac) | `spacecraft` 0.4.0, 26.2 | tous droits réservés | non trouvé | vaisseaux en blocs, toute la chaîne | lu |
| ses 35 extensions | `spacecraft-addon`, état du 31/12/2026 | MIT (code) | — | radar, accostage, robots (§ 2.C) | lu |
| **Space Reloaded** | `spacereloaded` 1.0.2, 26.2 | MIT | non trouvé | **presque toutes nos lois, testées** | lu |
| **Orbitalis** (Azzukashi) | `orbitalis` 0.11.1, 26.2 | tous droits réservés | non trouvé | vrais moteurs, compte à rebours | lu |
| **Create: Cosmonautics** | `create-cosmonautics` 1.4.0-rc1, 1.21.1 | GPL-3 | M 166 722 | vraies orbites, satellite programmé | lu |
| Create: Rocketnautics | `create-rocketnautics` 1.3.3 | MIT | non trouvé | première version du précédent | réglages |
| **Creating Space** | `creating_space` 1.7.23, 1.21.1 | MIT | M 86 245, C 1 724 299 | vraie tuyère, cycles, ergols | en partie |
| **Astronautics** | `astronautics` 0.7, 1.21.1 | PolyForm Shield | M 16 807 | O₂ et CO₂ en moles, rentrée par faces | en partie |
| **Apoapsis** | `apoapsis_mc` 0.0.2, 26.3 | MIT | non trouvé | Kepler, temps accéléré, lissage | en partie |
| Starflight | `starflight-innovation` 1.4.0, 1.21.1 | MIT | M 3 657 | Isp selon la pression, vraies planètes | lu |
| NTM Space | `ntm-space` 1.0.27, 1.7.10 | GPL-3 | C 145 521 | calcul de Δv entre astres, étages | en partie |
| **Advanced Rocketry** | `advancedrocketry` 2.0.1, 1.12.2 | MIT | C 22 942 430 | satellites, stations, climat d'un astre | lu |
| son portage (Marvin) | `marvins-minecraft-mods/advRocketry` 3.0b | MIT | — | programmes de fusée, mers | en partie |
| **Galacticraft** ancien | `galacticraft-legacy` 4.0.8, 1.12.2 | MIT | M 271 587, C 3 837 182 | station tournante calculée | en partie |
| Galacticraft 5 | `galacticraft` 5.0.0-prealpha | MIT | — | bêtes qui respirent selon leur taille | en partie |
| Ad Astra | `ad-astra` 1.16.26, 1.21.1 | Terrarium | M 6 293 037 | planètes en fichiers, air des volumes | en partie |
| Stellaris | `stellaris-2.0` 2.0.12, 26.1.2 | MIT / CC BY-NC-SA | M 213 156, C 2 329 503 | pétrole, atterrisseur | en partie |
| Beyond Earth | `beyond-earth` 6.4b, 1.19.2 | propre | M 91 654, C 5 781 044 | ancêtre d'Ad Astra, rien de neuf | en partie |
| Northstar | `northstar` 0.1c, 1.19.2 | MIT | M 153 907 | astronomie, air et froid par planète | en partie |
| Northstar Redux | `northstar-redux`, 1.20.1-1.21.1 | MIT | M 329 906 | orbites de Kepler, énergie du voyage | en partie |
| NeroSpace | `nerospace` 2.25.3, 26.x | propre | M 7 763 | oxygène qui se répand case par case | lu |
| Galaxia | `galaxia`, 1.7.10 | LGPL-3 | non trouvé | réseau de satellites, Lambert, dangers | en partie |
| GTNH-Intergalactic | `gtnh-intergalactic`, 1.7.10 | MIT | dans GTNH | drones mineurs, ascenseur | réglages |
| Gregicality Rocketry | `gcys` 0.2.9, 1.20.1 | LGPL-3 | M 42 166 | carburant selon la distance | réglages |
| Warp Drive | `warpdrive` 1.5.30, 1.12.2 | non écrite à la racine | C 953 824 | air avec pression et direction | en partie |
| Genesis | `genesis` 0.8.0, 1.20.1 | Apache | M 22 897 | espace au 1/16 pour Valkyrien Skies | réglages |
| Starlance | `starlance` 2.0.1, 1.20.1 | GPL-3 | M 121 924 | propulseurs, semelles aimantées | en partie |
| VS Orbit | `vs_orbit` 0.0.4.2, 1.20.1 | GPL-3 | M 12 524 | attraction à N corps | en partie |
| Beyond Oxygen | `beyond-oxygen` 0.12.6 | GPL-3 | M 26 707 | poches d'air, sous-marins | en partie |
| AeroIE (VSIE) | `vsie` 1.1.58 | GPL-3 | M 14 184 | siège maître, rails de lancement | en partie |
| Zero-Point Labs | `zero-point-labs` 1.5.1 | Apache | M 15 405 | ionique 512 kN, gyroscopes | réglages |
| Cosmonautics: Deep Air | `cosmonautics-deep-air` 1.0.2 | MIT | M 122 050 | gravité de bord, rien de neuf | réglages |
| Cosmic Horizons | `cosmichorizons` 0.1.0.4 | CC BY-NC-SA | M 309 829 | ciel, lumière dirigée | réglages |
| Practical Space Fireworks | `practicalspacefireworks`, 1.12.2 | Apache | C 171 359 | satellite bâti bloc par bloc | réglages |
| Astromine | `astromine` 2.1.0, 1.21.1 | MIT | C 363 898 | coque qui s'use à chaque vol | réglages |
| Planet Progression | `planet-progression` 0.4.2, 1.10.2 | sans fichier | C 2 504 493 | observer un astre avant d'y aller | réglages |
| Galactic Research | `galacticresearch` 1.1.3, 1.12.2 | MIT | M 44 158 | télescope, puis sonde, puis homme | réglages |
| GC Physics | `gc-physics-addon` 0.1.0 | — | non trouvé | fusée de Galacticraft en corps physique | réglages |
| HBs Satellites | `mcm_005_hbs-satellites` 1.2.10 | GPL-3 / MIT | M 2 508 | carte en relief vue d'un satellite | réglages |
| Caelum | `caelum` 2.0.0, 1.20.1 | MIT | M 320 634 | vraies étoiles, latitude | réglages |
| Stellar Sky | `stellarsky` | non trouvée | C 1 002 573 | vrai ciel | réglages |
| GalaxySpace | `galaxyspace` 2.2.0, 1.12.2 | non écrite à la racine | C 2 637 463 | quatre fiches par planète : pression, chaleur, rayons, air acide | réglages |
| Astrocraft | aucun code publié | MIT (fiche) | M 1 565 779 | vraies étoiles, planètes, pluies d'étoiles filantes à date fixe, éclipses | fiche seulement |
| Machina | `machina` 0.2.0, 1.21.1 | GPL-3 / LGPL-3 | M 776 | systèmes solaires au hasard | réglages |
| Not Enough Oxygen | `not-enough-oxygen` 0.9.0 | GPL-3 | M 1 188 | bouche d'air à volume borné | réglages |
| Player Real Zero Gravity | `player-real-space_gravity` 1.0.3 | GPL-3 | M 2 416 | six degrés de liberté | réglages |
| Pet Bottle Rocket | `petbottlerocket` 1.2.0, 1.20.4 | MIT | M 2 182 | fusée à eau | réglages |
| Spaceward | `spaceward-expansion` 1.2 | tous droits réservés | M 4 070 | espace à 500 m, parachute | réglages |

## 2. Mécanismes

### 2.A SpaceCraft en chiffres (tableau complet des blocs fonctionnels)

Tout vient de `spacecraft/src/main/java/com/spacecraft/core/definition/` : `BlockDefinitions.java` (`B:ligne`),
`LargeBlockDefinitions.java` (`G:ligne`), `ConstructionDefinitions.java` (coûts), et `ship/physics/BlockMass.java` (masses).
Un bloc = 1 m³. Les pièces se posent dans l'ordre écrit ; `*` = pièce critique : le bloc marche dès qu'elle est soudée.

**Abréviations des pièces** (ce qu'une pièce coûte en lingots) : PA plaque d'acier = 3 fer ; PI plaque intérieure = 1 fer ;
CC composant de construction = 2 fer ; GM grille métallique = 2 fer, nickel, cobalt ; PO poutrelle = 2 fer ; PT petit tube = 1 fer ;
GT grand tube = 3 fer ; MT moteur = 2 fer, nickel ; OR ordinateur = fer, silicium ; EC écran = fer, silicium ; VB verre blindé = 3 silicium ;
CP composant de propulseur = 3 fer, cobalt, or, platine ; SU supraconducteur = 2 fer, or ; CE cellule d'énergie = 2 fer, nickel, silicium ;
CS cellule solaire = nickel, 2 silicium ; CR composant de réacteur = 3 fer, 2 gravier, argent ; CM composant médical = 2 fer, nickel, argent ;
CG composant de gravité = argent, 2 or, 2 cobalt, 2 fer ; RA composant radio = fer, silicium ; DE détecteur.

**Énergie** (une grille = un seul réseau, sans câble)

| bloc | nombres | masse | pièces | où |
|---|---|---|---|---|
| panneau solaire (4×2 m) | 20 kW en plein soleil | 1 t | fer 3, verre 3, capteur*, fer 2 | B:35 |
| panneau solaire avancé | 40 kW | 1 t | PO2 CC2 OR CS4* PA | B:37 |
| batterie (1 m³) | 40 kWh ; charge 0,5 MW, décharge 1 MW | 1 t | fer 2, cuivre 2, redstone 3*, fer 2 | B:39 |
| batterie avancée (2×2×2) | 960 kWh ; 8 MW / 16 MW | 8 t | PA24 CC16 OR8 CE24* PA8 | B:45 |
| moteur à hydrogène | 500 kW pour 200 L/s d'H₂ ; tampon 1 000 L | 2 t | PA3 GT MT2 CE OR* PA | B:157 |
| petit réacteur | 1 MW ; 3 cases ; un lingot = 83 kWh (5 min) | 2,5 t | PA3 CC2 GT2 GM OR CR4* PA2 | B:184, 189 |
| grand réacteur | 5 MW ; 9 cases ; un lingot = 1 min | 9 t | PA6 CC4 GT4 GM4 MT2 OR2 SU2 CR12* PA4 | B:194 |

**Pousser et tourner**

| bloc | nombres | masse | pièces | où |
|---|---|---|---|---|
| propulseur atmosphérique (1×1×2) | 920 kN, 280 kW, air seulement | 2 t | PA3 CC2 GT2 GM MT3* PA | B:72 |
| grand atmosphérique (2×2×4) | 9,2 MN, 1,96 MW | 16,5 t | PA12 CC8 GT8 GM6 MT24* PA8 | B:82 |
| propulseur ionique | 600 kN, 450 kW dans le vide ; 30 % au sol | 1,5 t | PA3 CC2 GT CP4* PA | B:77 |
| gros ionique (3×2×4) | 6 MN, 4,5 MW | 14,8 t | PA12 CC10 GT6 CP32* PA8 | B:85 |
| propulseur à hydrogène | 1,104 MN, 0 kW, 200 L/s d'H₂, air et vide | 2 t | PA3 CC GM GT3* PA | B:128, 134 |
| gros hydrogène (4×3×4) | 7,36 MN, 1 333 L/s | 9,8 t | PA12 CC8 GM6 GT12* PA8 | B:141 |
| gyroscope | 0,75 MN·m, 20 kW, sans saturation | 1,5 t | PA3 CC2 GM GT MT2 SU2 OR* PA | B:95 |

**Gaz et vie**

| bloc | nombres | masse | pièces | où |
|---|---|---|---|---|
| générateur O₂/H₂ | 120 kW ; 1 glace/s → 100 L O₂ + 200 L H₂ | 1,5 t | PA3 CC GT MT2 OR* PA | B:122 |
| réservoir d'oxygène | 20 000 L (grand : 40 000 L) | 2 t (4 t) | PA3 GT2 PT2 OR* PA (×2) | B:114, G:42 |
| réservoir d'hydrogène | 50 000 L (grand : 100 000 L) | 2,5 t (5 t) | PA3 GT4 OR* PA (×2) | B:116, G:42 |
| bouche d'aération | 400 L/s, 25 kW | 1 t | PA3 CC4 MT2 OR2* PA | `PressureSettings.java:25` |
| porte coulissante / volet de hangar | ferme une face, s'ouvre en 3 ou 8 tics | 0,8 t / 2 t | PI4 CC4 PT MT OR* PA2 | `BlockMass.java` |
| salle médicale | 50 kW ; 1 point de vie/s ; recharge la combinaison | 3 t | PI18 CC7 GM5 PT2 EC OR CM2* PI2 | B:159 |
| kit de survie | 50 kW ; affine à 70 %, assemble, soigne, électrolyse | — | fer 3, établi, four*, redstone 2, fer 2 | B:48, 164 |
| générateur de gravité | boîte ≤ 65³ m, 1 g, 2 à 252 kW | 2 t | PA3 CC3 GT MT2 OR CG2* PA | B:199 |

**Commander, voir, communiquer**

| bloc | nombres | masse | pièces | où |
|---|---|---|---|---|
| poste de pilotage / cabine / siège passager | 1 place ; recharge la combinaison (10 kW) | 1,2 / 1 / 0,3 t | PA PI CC EC2 OR VB3 PA | B:97-108 |
| balise | portée 0,05 à 2 km, 1 à 20 kW | 0,8 t | PA5 CC3 GT2 OR RA3* PA2 | B:205 |
| antenne | portée ≤ 2 km, 2 à 13,6 kW | 1,5 t | PA5 GT3 PT5 CC3 OR RA4* PA2 | B:211 |
| commande à distance (drone) | 2 kW | 140 kg | PI3 CC3 MT OR5 PI | B:237 |
| caméra | 0,5 kW ; zoom ×1 à ×20 ; vise à 2 000 m | 70 kg | PA VB OR2 PA | B:239 |
| bloc programmable | 0,5 kW ; 10 000 instructions par lancement | 0,8 t | PA2 CC2 GT MT EC OR2* PA | B:228 |
| écrans 1×1, 2×1, 3×2 | 0,1 / 0,2 / 0,6 kW | 100 / 200 / 600 kg | PI2 CC VB OR EC2* PI (1×1) | B:230-232 |
| minuterie, capteur, contrôleur, boutons | 0,2 / 2 / 0,2 / 0,1 kW | 200 à 300 kg | PI2 CC2 OR* PI (minuterie) | B:218-224 |

**Usine, chantier, mécanique**

| bloc | nombres | masse | pièces | où |
|---|---|---|---|---|
| raffinerie (2×4×2) | 120 kW | 16 t | PA3 CC2 GT2 MT2 GM OR* PA | B:50 |
| assembleur | 80 kW | 2 t | PA3 CC2 MT2 GM EC OR* PA | B:51 |
| grand conteneur (3×3×3) | 729 cases, contenu sans masse | 4 t | PI30 CC8 GM4 PT5 MT2 OR2* PI6 | `G`, `BlockMass.java:258` |
| trieur de convoyeurs | 32 objets par demi-seconde, 2 kW | 0,8 t | PI3 CC3 PT3 MT OR2* PI | B:62 |
| foreuse (1×1×3) | 150 kW ; rayon 1,3 m | 5 t | PA12 CC4 GT3 MT4* PA4 | B:249 |
| soudeuse / meuleuse de vaisseau | 100 kW ; 4 blocs à la fois ; rayon 1,5 m | 1,5 t | PA3 CC2 GT MT2 OR* PA | B:251, 253 |
| projecteur de plan | 10 kW | 1,2 t | PA3 CC2 GT MT OR2* PA | B:258 |
| rotor / charnière | 30 tr/min, 10 MN·m, 0,5 à 10 kW ; charnière ±90° | 1,8 / 1,5 t | PA3 CC2 GT MT2* OR PA | B:265, 268 |
| piston | 5 m/s, 10 MN, course 10 m | 2 t | PA3 CC2 GT3 MT2* OR PA | B:271 |
| roues 1, 2 et 3 m | 30 / 60 / 200 kN ; 50 / 150 / 450 kW | 0,6 / 1,6 / 3,6 t | PA2 CC2 PT2 GT MT* PA (1 m) | B:288-294 |
| train d'atterrissage / plaque | prise 3 000 kN | 2 t / 0,5 t | PA8 CC2 GT MT PA4 | `DockSettings.java:17` |
| connecteur | prise à 0,5 m, 15°, 1 m/s ; 1 280 objets/s | 1,5 t | PA3 CC2 PT4 MT OR2* PA | `ShipSettings.java` |
| bloc de fusion | à 0,35 m et 5°, soude deux vaisseaux en 0,5 s | 1,2 t | PA3 CC2 GT MT2* OR PA | `ShipSettings.java` |

**Armes et protections** (hors de notre sujet, pour mémoire) : gatling 10 coups/s à 400 m/s, 1 t (B:311) ; missile 50 → 200 m/s, 500 points
sur 4 m, 1,5 t (B:314) ; tourelles 2 kW/2 t et 5 kW/3 t (B:320, 334) ; bouclier 4 000 points + 10 par bloc, 20 kW + 0,4 kW par bloc, 4 t
(`shield/ShieldSettings.java`) ; champ de force 1 kW par case, 300 kg (`forcefield/ForceFieldSettings.java`).
**Coque** : armure légère 500 kg/m³ (PA2), lourde 3,3 t/m³ (PA4 GM2 PA2), fenêtre 400 kg (PO VB2). Un vrai m³ d'acier plein pèse 7,85 t.
**Le contenu des coffres et des réservoirs ne pèse rien** (README, « Masses simplifiées ») : c'est la faille qui casse toute la physique du vol.

### 2.B Comment SpaceCraft le résout techniquement

Chemins relatifs à `spacecraft/src/main/java/com/spacecraft/`. Le code est « tous droits réservés » : on garde l'idée, jamais le texte.

**1. Un vaisseau = un corps rigide fait d'une grille de blocs.** `ship/physics/MassProperties.java` tient la masse, le centre et l'inertie à jour
en temps constant par bloc posé ou retiré (sommes de m, m·p et m·p·pᵀ, inertie propre m/6 par cube). `ShipPhysics.java` avance la vitesse
puis la pose (quaternion), avec 1 à 12 sous-pas par tic pour qu'aucun point n'avance de plus de 0,45 m. Bornes : 100 m/s et π rad/s.
Sommeil après 1 s sous 0,01 m/s (`ship/ShipSettings.java`) ; au plus 16 384 blocs par vaisseau.

**2. Sous-vaisseaux (rotor, charnière, piston).** La tête est un autre vaisseau, mais le groupe entier est **un seul corps rigide** dont la masse et
l'inertie sont recomposées quand l'articulation bouge (`ship/dock/ClusterBody.java`, `ClusterMass.java`, `ship/joint/JointService.java`).
Un arbre couvrant donne la pose de chaque membre ; une boucle est « en conflit » et reste figée. Le moment cinétique interne est rendu au
corps (`joint/JointMomentum.java`) : tourner un bras fait tourner le vaisseau à l'envers, comme en vrai. Un bras **s'arrête** au contact
(balayage par pas de 0,25 m puis 6 dichotomies, `JointSweep.java`), il ne pousse jamais, et ne casse jamais.

**3. Collisions.** Points de coque tous les 0,5 m sur les faces libres (`ship/collision/HullSampler.java`) contre la grille d'en face, dans les deux
sens ; résolution par impulsions (8 itérations, frottement 0,6, rebond 0,1) ; les corps qui se touchent sont regroupés en îlots
(`physics/world/IslandBuilder.java`). Limite avouée : une pièce plus fine qu'un demi-bloc peut passer entre deux points.

**4. Dégâts d'un choc.** Énergie par face touchée E = ½·J·(v − v₀²/v), avec v₀ = 5 m/s sans dégât (`grid/construction/GridDamage.java`). L'énergie
entre dans la coque et descend **couche par couche** : chaque bloc perd E/5 000 J points ; le surplus passe derrière lui ×0,75, dont 30 % sur
les quatre côtés (`CrashPropagation.java`). Au plus 512 blocs par tic et 64 de profondeur ; le reste attend le tic suivant. Le terrain reçoit un
cratère de puissance 1,25 × (∛(E/1 MJ) − 1) (`CollisionCraters.java`). Passagers : rien sous 12 m/s, mort à 32 m/s.

**5. Vaisseau coupé en deux.** Après chaque bloc retiré, des parcours partent de ses voisins et avancent d'une case à tour de rôle ; on s'arrête dès
qu'ils se rejoignent (`ship/assembly/ShipConnectivity.java`). Le coût est celui du **petit** morceau, pas du vaisseau. Le plus gros garde
l'identité, chaque morceau part avec la vitesse de son propre centre, v + ω×r (`ShipSplitter.java`).

**6. Pièces étanches.** Chaque face de case est pleine, vide ou partielle ; deux faces partielles ferment si, réunies, elles couvrent tout le carré
(`pressure/Airtightness.java`, `AirtightFace.java`). Un parcours borné à 4 096 m³ part de la bouche d'aération ; s'il touche le dehors, la pièce
fuit (`RoomSolver.java`). Recalcul 4 tics après un changement, 16 384 cases par tic au plus. L'oxygène est un seul nombre par pièce (100 L/m³) ;
il est partagé au prorata quand une cloison coupe ou réunit (`OxygenRedistribution.java`). Une brèche **vide la pièce d'un coup**, quelle que soit
sa taille, puis pousse les gens vers le trou pendant 12 tics le long d'un champ d'écoulement qui contourne les murs (`Decompression.java`).

**7. Espace.** Aucune orbite. On passe du monde à l'espace à y = 1 200 m ; l'espace est une pile de 15 mondes de 4 064 m de haut, refermée en
boucle (`space/slice/SpaceSlices.java`). La Terre y est un cube de 2 km, carte au 1/8 (`space/earth/EarthLayout.java`), le Soleil est fixe. Le
passage précharge l'arrivée 3 s avant, cherche une place libre, tourne le repère et garde la norme de la vitesse
(`space/orbit/OrbitTransitions.java`, `space/transit/ShipTransfer.java`).

**8. Pilotage.** Propulseurs rangés en 6 directions, poussée **appliquée au centre de masse** : un moteur excentré ne fait jamais tourner
(`ship/control/FlightForces.java`). Amortisseurs : F = −m·(v/0,3 s + g), bornée par la poussée disponible (`ThrustAllocator.java`).
Gyroscopes : τ = I·(ω_voulu − ω)/0,15 s, borné (`GyroController.java`). Le client du pilote rejoue la même loi que le serveur, entrée par
entrée, et corrige en douceur (`PilotPredictor.java`, `PredictedFlight.java`) : rien à attendre du réseau pour sentir le manche.

**9. Pilote automatique.** Vitesse visée vers le point, bornée par v = √(2·a·d) avec 80 % de la décélération possible dans cette direction, gravité
comprise ; arrivé à 2 m sous 0,5 m/s ; coupé si la poussée manque 1 s ; interception d'une cible mobile sur 30 s d'avance
(`remote/autopilot/AutopilotMath.java:19-60`). 32 points, aller simple, aller-retour ou patrouille.

**10. Langage du bloc programmable (GS).** Analyse en deux temps (descente récursive, puis priorités) vers un arbre où chaque variable a déjà sa
case ; un interpréteur compte chaque opération : 1 par nœud, 5 par fonction pure, 20 par lecture ou par action (`script/Builtin.java:70-82`).
10 000 par lancement, 100 000 par tic pour tout le serveur, 5 ms au plus. Les actions ne partent **qu'à la fin, si rien n'a échoué**.
Une file par propriétaire, servie à tour de rôle (`logic/program/ProgramScheduler.java`).

**11. Hologramme du plan et soudure.** Un plan garde blocs et orientations (4 096 au plus). Le projecteur l'affiche à moins de 64 m, couche par
couche, et compare 262 144 cases par tic avec la vraie construction (`blueprint/BlueprintSettings.java`). Couleurs : à poser, posable, gêné,
faux. Le joueur pose un squelette avec la première pièce puis soude les autres dans l'ordre ; le bloc marche à partir de la pièce critique.

**12. Roues.** Rayons lancés vers le sol depuis l'essieu ; ressort et amortisseur résolus comme un contact mou dans la même boucle que les chocs ;
adhérence dans un disque √(Fx² + Fy²) ≤ μN ; roulement 0,015 (`ship/wheel/WheelSolver.java:30-42`).

**13. Flammes.** La flamme d'un propulseur est une zone dangereuse testée tous les 4 tics : 60 points de bloc par seconde, 8 points de vie par
seconde, de moins en moins avec la distance (`combat/ThrusterDamageSettings.java:23-37`).

### 2.C Les extensions de SpaceCraft, une ligne chacune

Code dans `spacecraft-addon/` (`addons/`, `communaute/` ; `socle/` = les outils communs de compilation). Code MIT, modèles CC-BY.

| extension | ce qu'elle fait | à garder ? |
|---|---|---|
| **sc-radar** | parabole de 2×2×3 m ; vaisseaux à 2 km, filons de plus de 100 blocs à 1 km | oui : voir M15 |
| **spacetractor** | rayon qui tire objets (0,45 m/tic) et vaisseaux ≤ 100 t : 250 kN, 32 m, 400 kW | non : force sans contact ; un câble ou un bras |
| **astral-assistant…** | pilote d'accostage : aligne les ports, dégage, entre à 0,30-0,48 m/s, choisit les pistons | oui : la méthode, voir M13 |
| **spacebuild-ship** | bras sur socle 2×2 qui bâtit le plan du projecteur collé, matières des coffres voisins | oui : grue et bras de chantier |
| **robot-printer** | station et 6 robots qui bâtissent, réparent et recyclent un plan ; file de 5 plans | oui : réparer d'après un plan |
| **spacestorage** | tous les conteneurs reliés dans un écran, avec recherche et tri | l'écran oui, la prise à distance non |
| **spacecraft-suit** | 15 casques, visière teintée, marquages, porte-scaphandre, voyants visibles par les autres | oui : les voyants et le portant |
| **programme-v1…** | 17 propriétés de plus pour GS, marché de programmes, détecteur de dégâts (rayon 5 à 8) | oui : vendre un programme |
| **spacecrash** | épaves au hasard : une chance sur trois par case de 512 m (espace) ou 416 m (sol), sillon, cratère | pour l'Astral seulement |
| **spacecraft-combat** | 18 armes, impulsion qui grille l'électronique, délestage, réserve d'urgence, avance de tir | délestage et réserve : oui |
| **spaceshield** | camouflage : tout le vaisseau invisible 20 s (400 kW + 1,5 kW par bloc), recharge 90 s | non : magie |
| **joshs-utilities** | camouflage, bouclier, champ, aspirateur d'objets, haut-parleur de bord, jukebox | sono de bord : oui |
| **creatif-spacecraft** | blocs d'essai sans limite, bâton à vaisseaux, dépanneur | non (outil d'essai) |
| **sc-resizer** | pentes, coins et escaliers à la taille voulue, tirés à la flèche | déjà chez nous (34 formes, échelle choisie) |
| **spacecraft-painter**, **peinture-machines** | peindre blindage, vitres et machines, 16 matériaux | voir la note sur l'habillage |
| **spacecraft-horizon** | vaisseaux visibles à 4 000 m avec forme et peinture | oui : nos engins se voient à 1 500 m |
| **sc-smooth-ships** | vaisseaux gardés sur la carte graphique (18 → 160 images/s pour 15 709 blocs, dit l'auteur) | oui : principe de rendu |
| **sc-upscaler**, **custom-hud**, **sctool-ui** | image agrandie ; HUD déplaçable ; palette de blocs par catégories | interface seulement |
| **spaceguide** | touche H sur un bloc : petite scène 3D animée qui l'explique | oui : aide de nos ateliers |
| **spacetransfert**, **spacebounty**, **spacechat**, **spacemenu** | donner un vaisseau ; primes ; chat ; écran titre | hors sujet |
| **spacedeco**, **spacecraft-mobs** | trappes, néons, enseignes ; créatures | hors sujet |
| **arkilus** | une planète de décor | non |
| t-fighter, x-wing, rick-et-morty, medical-room, interfaces, spaceui | plans et images, aucun code | non |

### 2.D Tous les mécanismes, un par un

Chemins abrégés (sous `sources/`) : `SC` = `spacecraft/src/main/java/com/spacecraft` ;
`SR` = `spacereloaded/core/src/main/java/org/alex_melan/spacereloaded/core` ; `CC` = `create-cosmonautics/src/main/java/dev/devce/rocketnautics` ;
`OR` = `orbitalis/src/main/java/com/orbitalis` ; `CS` = `creating_space/src/main/java/com/rae/creatingspace` ;
`AS` = `astronautics/src/main/java/com/encdata/astronautics` ; `AP` = `apoapsis_mc` ; `NT` = `ntm-space/src/main/java/com/hbm` ;
`ST` = `starflight-innovation/src/main/java/space` ; `AR` = `advancedrocketry/src/main/java/zmaster587/advancedRocketry` ;
`GC` = `galacticraft-legacy/src/main/java/micdoodle8/mods/galacticraft` ; `VH` = `starlance/src/main/java/net/jcm/vsch`.
Les masses « à l'atelier » sont mes estimations à partir des volumes et des densités.

#### Construire

<a id="m1"></a>

#### M1. Bâtir un engin d'après un plan fantôme, puis le souder

— SpaceCraft, Orbitalis, Space Reloaded, Creating Space

- **Dans notre plan** : [RN44](../plan-realisme-astral/04-machines.md), [MO65](08-espace.md#mo65).
- *Le mod* : SpaceCraft montre le plan à 64 m, pose un squelette, puis soude pièce par pièce (§ 2.B, 11). Orbitalis fait de même pour la fusée
  et pour son pas de tir de 3×3 à 11×11, tour de 96 blocs au plus (`OR/phase1/rocket/RocketPlan.java`, `OR/phase1/spaceport/PadPlan.java`).
- *En vrai* : Falcon 9 : cuves d'aluminium-lithium soudées par friction, 3,66 m de large, 70 m de haut [R1].
- *Écart* : la coque légère de SpaceCraft pèse 500 kg/m³, soit un cube creux à parois d'acier de 10,6 mm (calcul) : crédible.
- *Verdict* : **reprendre**, c'est déjà notre règle.
- *Chez nous* : existe : plan fantôme, 60 étapes, 34 formes, 4 096 blocs (`science/src/ouvrage.rs:10-18`, `taille.rs`), tôle au micromètre
  (`plan.rs`). Un engin libre s'arrête à 1 200 blocs (`GRAND`, `server/src/engins.rs:24`) : assez pour 70 × 4 × 4 m. Manque : la grue (RN44).
- *À l'atelier* : viroles de tôle d'alu de 2 mm, 2,5 m de large, 1 m de haut : 42 kg, deux personnes les portent ; berceaux de bois ;
  portique roulant de 12 m en acier (≈ 3 t) avec palan ; paliers pour souder en hauteur.

<a id="m2"></a>

#### M2. L'engin est un corps : chocs, casse, coupure en deux

— SpaceCraft, Apoapsis, Cosmonautics et Astronautics (moteur Sable), Starlance

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30).
- *Le mod* : § 2.B, points 1 à 5. Apoapsis : 1 024 blocs au plus, 4 à 16 sous-pas par tic, dégâts dès 10 m/s, perte à 30 m/s
  (`AP/src/main/java/dev/apoapsis/ship/ShipEntity.java:58-94`).
- *En vrai* : l'énergie est ½mv² : 94 t à 5 m/s font 1,2 MJ, et tout ce qui est à bord pèse.
- *Écart* : SpaceCraft ôte un point par 5 kJ ; 200 points pour 500 kg, c'est 2 kJ/kg : tout vaisseau s'anéantit à 63 m/s (calcul √(2·2 000)).
  Le contenu des coffres et des réservoirs y est sans masse : une fusée pleine et une fusée vide volent pareil.
- *Verdict* : **refaire selon la loi** (fait), et reprendre trois méthodes : des points tous les 0,5 m sur les faces libres, des îlots de corps
  qui se touchent, une coupure dont le coût est celui du petit morceau.
- *Chez nous* : existe (`science/src/engin/corps.rs`, `casse.rs` : `ecrasement`, `trier`). Manque : deux engins ne se heurtent pas,
  les contacts se prennent aux coins seulement (`docs/plan-science/07-vehicules.md`, « Approximations »).
- *À l'atelier* : pieds d'atterrissage à tube mince d'alu qui s'écrase une seule fois : 4 pieds de 25 kg pour une capsule de 2 t.

<a id="m3"></a>

#### M3. Pièces qui bougent : rotor, charnière, piston, bras

— SpaceCraft, Starlance, Create

- **Dans notre plan** : [MO26](03-deplacer-trier-commander.md#mo26), [MO36](04-lever-creuser-batir.md#mo36),
  [RN41](../plan-realisme-astral/04-machines.md).
- *Le mod* : rotor de 10 MN·m à 30 tr/min pour 0,5 à 10 kW (§ 2.A) ; l'articulation s'arrête au contact, ne force pas, ne casse jamais.
- *En vrai* : P = C·ω. Le bras de la station : 17 m, 1 497 kg, sept articulations ; il déplace 116 t en apesanteur, à 2 cm/s [R13].
- *Écart* : 10 MN·m à 30 tr/min font 31,4 MW, pour 10 kW payés : ×3 140.
- *Verdict* : **refaire selon la loi**. Garder l'idée du moment cinétique rendu au corps (`SC/ship/joint/JointMomentum.java`).
- *Chez nous* : paliers, moteurs et pistons existent (`Corps`, `Membre`). Manquent les réducteurs (RN41) et la tenue d'une position.
- *À l'atelier* : bras de 6 m en tubes d'alu de 20 cm, trois moteurs à réducteur 1:500, freins serrés sans courant, pince : ≈ 150 kg.

#### Pousser

<a id="m4"></a>

#### M4. La fusée : poussée, gaz éjectés, étages

— presque tous

- **Dans notre plan** : [MO65](08-espace.md#mo65).
- *Le mod* : Space Reloaded applique la vraie loi, étage par étage, et donne un **rapport avant le tir** (`SR/rocketry/StagedPerformance.java`).
  Orbitalis demande 9 400 m/s pour l'orbite, 12 550 pour la Lune (`OR/phase1/rocket/RocketStats.java:27-38`). Creating Space : 1 500 m/s
  pour l'orbite. NTM Space compte le carburant au quart de son poids (`NT/handler/RocketStruct.java`). Advanced Rocketry : masse = nombre de blocs.
- *En vrai* : Δv = Isp·g₀·ln(m₀/m₁). Isp : poudre 242 s [R6] ; kérosène 282 s au sol, 311 s dans le vide [R2] ; hydrogène 449,7 à 465,5 s [R3].
  Orbite basse 9,4 km/s ; puis 3,2 vers la Lune, 0,9 pour tourner autour, 1,87 pour s'y poser [R8].
- *Écart* : SpaceCraft tire 1,104 MN de 18 g/s d'H₂ : le gaz sortirait à 61 000 km/s, 20 % de la lumière ; il en faudrait 250 kg/s (×13 900).
  Creating Space : orbite 6 fois trop facile, Isp jusqu'à 794 s, 1,7 fois trop.
- *Verdict* : **refaire selon la loi** ; reprendre le rapport avant tir et la liste des défauts.
- *Chez nous* : existe pour le solide, masse qui fond comprise (`propergol.rs`). Manquent les liquides et l'étage qu'on détache sur commande.
- *À l'atelier* (calcul, pour 2 t en orbite basse) : 91 t au départ, 1 160 kN. Étage 1 : 68 t d'ergols, 4,35 t à vide, 295 s. Étage 2 : 15 t,
  1,5 t, 330 s. En tout 59,8 t d'O₂ et 23,4 t de kérosène, 81 m³ : un fût de 2,5 m × 16,4 m. Paroi à 3 bars : 1,1 mm d'alu-lithium suffit ;
  2 mm pour la tenir debout. Repère : Atlas, 120 t pour 1,36 t [R12].

<a id="m5"></a>

#### M5. Le moteur à liquides et sa tuyère

— Creating Space, Starflight, Orbitalis, Space Reloaded

- **Dans notre plan** : [MO65](08-espace.md#mo65), [RN56](../plan-realisme-astral/04-machines.md).
- *Le mod* : Creating Space calcule une vraie tuyère : température de chambre, vitesse du son, détente
  (`CS/content/rocket/engine/design/PropellantType.java:72-131`). Starflight change l'Isp avec la pression de l'air (`ST/craft/Thruster.java`).
  Space Reloaded : un moteur usiné au plus juste gagne 1,6 % d'Isp (`SR/industry/EngineQuality.java`).
- *En vrai* : Merlin 845 kN pour 470 kg, 184 fois son poids [R2] ; Raptor 2 : 2 256 kN, 1 600 kg, 300 bars [R7] ; Rutherford : 24,9 kN, 35 kg,
  311 s au sol, des batteries et deux moteurs électriques de 37 kW à 40 000 tr/min au lieu d'une turbine [R14].
- *Écart* : Space Reloaded : 60 kN pour 400 kg, 15 fois son poids, 12 fois moins que le Merlin : prudent, pas faux.
- *Verdict* : **refaire selon la loi**. Commencer par la pompe électrique : elle n'emploie que ce que le joueur sait déjà bâtir.
- *Chez nous* : tuyère et détente (`poussee`, `mach`, `propergol.rs:99`), pompes (`fluides.rs`), moteurs et piles. Manquent O₂ liquide, alcool,
  kérosène, leur ébullition (le mur de RN56), l'injecteur qui mélange, la paroi refroidie par l'ergol.
- *À l'atelier* (calcul) : moteur de 25 kN à 40 bars : 8,5 kg/s, col de 7,3 cm, chambre de cuivre à canaux de 12 × 25 cm, tuyère d'acier,
  plaque de 60 trous ; deux pompes et 70 kW de moteurs électriques, 30 kg de batteries : ≈ 90 kg en tout. Neuf ensemble : 225 kN.

<a id="m6"></a>

#### M6. Tenir en l'air par une hélice ou un réacteur

— SpaceCraft, Starlance, Cosmonautics

- **Dans notre plan** : [MO63](07-vehicules.md#mo63), [RN57](../plan-realisme-astral/04-machines.md).
- *Le mod* : propulseur atmosphérique : 920 kN pour 280 kW par une bouche de 1 m² (§ 2.A).
- *En vrai* : au moins P = T^1,5/√(2ρA). Le plus gros hélicoptère, 56 t, rotor de 32 m, a deux turbines de 11 400 ch, 17 MW [R15] ; la formule
  demande 9,2 MW : elle est bonne.
- *Écart* : tenir 94 t sur 1 m² demande **564 MW, 2 013 fois plus**. Avec 280 kW, il faudrait une hélice de 2,28 km de large.
- *Verdict* : **refaire selon la loi**.
- *Chez nous* : existe (`helice`, `science/src/engin/flot.rs`). Manque un moteur léger et fort (RN57).
- *À l'atelier* : soulever 150 kg : rotor de 8 m, 5,1 kW au minimum, 8 à 10 en pratique, pales de bois entoilé, ≈ 40 kg.

<a id="m7"></a>

#### M7. Moteur ionique, voile solaire

— SpaceCraft, Cosmonautics, Zero-Point Labs, Orbitalis

- **Dans notre plan** : [MO66](08-espace.md#mo66).
- *Le mod* : SpaceCraft : 600 kN pour 450 kW. Cosmonautics : 180 N dans le vide (`CC/content/blocks/ion/IonEngineBlockEntity.java:30-31`).
  Orbitalis : 0,5 N et 3 100 s (`OR/phase1/rocket/RocketParts.java`).
- *En vrai* : F = 2ηP/v. NEXT (NASA) : 237 mN pour 6,9 kW, 4 190 s, rendement 0,71 [R4].
- *Écart* : SpaceCraft : ×39 000. Orbitalis est juste.
- *Verdict* : **refaire selon la loi**, pour pousser une sonde des mois durant ; jamais pour décoller.
- *Chez nous* : manque tout : xénon, faisceau d'ions, haute tension dans le vide. Tard.
- *À l'atelier* : grilles de molybdène percées, cathode creuse, 17 m² de panneaux pour 7 kW, 50 kg de xénon.

<a id="m8"></a>

#### M8. Tourner : volants, petits jets, tuyère sur cardan

— SpaceCraft, Space Reloaded, Cosmonautics, Starflight, Starlance

- **Dans notre plan** : [MO66](08-espace.md#mo66).
- *Le mod* : gyroscope de SpaceCraft : 0,75 MN·m pour 20 kW, sans jamais s'épuiser (§ 2.A) ; Space Reloaded : 200 kN·m pour 200 kg ; Cosmonautics :
  jets de 12 N en bas à 105 N en haut (`CC/content/blocks/ThrustBehaviour.java`) ; Starflight : tuyère orientable.
- *En vrai* : un volant se remplit. Station : quatre gyroscopes de 4 760 N·m·s chacun [R16]. SAFER : 24 jets d'azote, 38 kg [R17].
- *Écart* : le couple de SpaceCraft remplirait un gyroscope de la station en 6 millièmes de seconde.
- *Verdict* : **refaire selon la loi**. Reprendre la règle τ = I·(ω voulu − ω)/temps, bornée (`SC/ship/control/GyroController.java`).
- *Chez nous* : le volant qui fait tourner son châssis existe (`corps.rs`). Manquent le cardan de tuyère et la petite vanne rapide.
- *À l'atelier* : tourner 10 t (3 × 8 m) d'un quart de tour en une minute : 103 N·m et 3 090 N·m·s. Trois volants d'acier de 150 kg et 1 m
  de large à 800 tr/min, plus seize jets d'azote de 50 N pour les vider.

<a id="m9"></a>

#### M9. Tenir son cap : pilote automatique, guidage, programmes

— SpaceCraft, Astronautics, Cosmonautics, Apoapsis, Space Reloaded

- **Dans notre plan** : [MO62](07-vehicules.md#mo62), [MO66](08-espace.md#mo66).
- *Le mod* : vitesse d'approche √(2ad) avec 80 % du freinage possible (§ 2.B, 9) ; langage dont chaque opération se paie (§ 2.B, 10) ; satellite
  programmé par nœuds (`CC/content/sputnik/node/SputnikNodeRegistry.java:18-44`) ; instant d'allumage pour se poser, marge 1,10
  (`AP/orbit/src/main/java/dev/apoapsis/orbit/Landing.java`) ; réserve v·TWR/(TWR − 1) (`SR/rocketry/LandingBudget.java`).
- *En vrai* : on ne sait que ce qu'on mesure. Le moteur de descente du module lunaire se réglait de 46,7 à 4,7 kN [R18].
- *Écart* : dans les mods, le pilote connaît sa place, sa masse et sa vitesse sans aucun capteur.
- *Verdict* : **refaire selon la loi** : reprendre les formules, les nourrir de mesures.
- *Chez nous* : le processeur et le langage remplacent le bloc programmable (`science/src/informatique/`). Manquent les capteurs, et l'écran
  et le clavier utilisables sur un engin.
- *À l'atelier* : boîte de guidage de 30 cm : trois toupies sur cardans, trois masses sur ressort, quartz, carte à processeur, pile : ≈ 15 kg.

<a id="m10"></a>

#### M10. Le pas de tir : plein, froid, compte à rebours

— Orbitalis, Space Reloaded, Galacticraft, GC Physics, Advanced Rocketry

- **Dans notre plan** : [MO65](08-espace.md#mo65), [RN56](../plan-realisme-astral/04-machines.md).
- *Le mod* : Orbitalis fait tout faire à la main : vannes, mise en pression (tient 120 s), mise en froid (120 s), bras écartés, tour de table,
  déluge, allumage, lâcher, puis en vol réduire, séparer, larguer la coiffe (`OR/phase1/spaceport/LaunchStep.java:21-58`).
- *En vrai* : Falcon 9 reste tenu au sol tant que ses moteurs ne sont pas vérifiés [R1]. O₂ à 90 K, H₂ à 20 K [R19]. Une tonne d'O₂ liquide
  coûte 700 à 800 kWh [R20].
- *Écart* : le plein des mods est instantané. Nos 59,8 t d'O₂ : 45 MWh, six mois à 10 kW (calcul) : il faut une vraie petite usine.
- *Verdict* : **reprendre** : aucune magie, et la meilleure heure de jeu de toute la liste.
- *Chez nous* : tuyaux, vannes, pompes, panache (`Jet`, `propergol.rs`). Manquent l'O₂ liquide qui bout et le bras motorisé (RN43, RN44).
- *À l'atelier* : dalle de béton 10 × 10 × 1 m (240 t), tranchée de brique réfractaire, quatre pinces d'acier, tour de 20 m, cuve de 50 m³ d'eau,
  citernes à double paroi sous vide, colonne à air liquide.

#### Aller

<a id="m11"></a>

#### M11. Passer dans l'espace et y rester

— tous

- **Dans notre plan** : [MO66](08-espace.md#mo66), [MO71](08-espace.md#mo71).
- *Le mod* : une frontière en hauteur, puis un autre monde : 450 m (Space Reloaded), 600 (Ad Astra), 1 000 (Advanced Rocketry), 1 200 (SpaceCraft),
  10 000 (Astronautics), 20 000 (Cosmonautics). Vraies orbites : Cosmonautics (`CC/content/orbit/universe/DeepSpacePosition.java:74-157`),
  Apoapsis, Northstar Redux ; VS Orbit additionne l'attraction de tous les astres (`vs_orbit/…/core/AstronomicalGravitation.java`).
- *En vrai* : v = √(GM/r) : 7,67 km/s à 400 km. Libération : 11,19 km/s (Terre), 5,03 (Mars), 2,4 (Lune) [R9].
- *Écart* : SpaceCraft plafonne à 100 m/s, 77 fois trop peu : on y flotte, on n'y tourne pas. Apoapsis : planète de 64 km de rayon, 790 m/s.
  Cosmonautics : planète de 3 000 km, 5,7 km/s : la plus proche du vrai.
- *Verdict* : **écarter les frontières** ; refaire selon la loi, ce qui est fait.
- *Chez nous* : existe (`GM`, `OMEGA`, `passer_les_bords`, `server/src/engins.rs`). Manquent le renflement de la Terre, l'attraction de la Lune,
  et la trajectoire à venir dessinée à l'écran. À copier d'Apoapsis : terrain préparé 30 s avant l'arrivée
  (`AP/src/main/java/dev/apoapsis/flight/Transitions.java`), mouvement lissé chez le joueur (`…/ship/ShipPlayback.java`).
- *À l'atelier* : rien : c'est une vitesse, pas un objet.

<a id="m12"></a>

#### M12. Aller vers la Lune et les planètes, et le temps que cela prend

— Space Reloaded, NTM Space, Orbitalis, Galaxia, Apoapsis

- **Dans notre plan** : [MO66](08-espace.md#mo66), [MO71](08-espace.md#mo71), [MO73](08-espace.md#mo73).
- *Le mod* : Space Reloaded place les planètes d'après le JPL, résout le problème de Lambert et montre les dates de départ
  (`SR/orbit/Ephemeris.java`, `Lambert.java`) ; un jour de jeu y vaut 130 jours du ciel (`GameCalendar.java:10`). NTM Space compte pertes,
  transfert et freinage dans l'air (`NT/dim/SolarSystem.java:821-1013`). Apoapsis accélère le temps de ×1 à ×1 000, **seulement** en orbite,
  moteurs éteints, pilote seul, au-dessus de 10 km (`AP/src/main/java/dev/apoapsis/flight/FlightWarp.java`).
- *En vrai* : chemin le plus économe : 5 jours vers la Lune, 259 vers Mars (calcul, demi-ellipse) ; départs vers Mars tous les 26 mois,
  croisière d'environ 200 jours [R21].
- *Écart* : les mods comptent en minutes. Notre accélérateur ×1440 ferait la Lune en 5 minutes et Mars en 4 h 20.
- *Verdict* : **reprendre** les dates de départ et la règle d'Apoapsis.
- *Chez nous* : en partie : `planetes`, `lune_equatorial` (`shared/src/planete/astres.rs`), accélérateur pour tout le serveur. Manquent
  l'accélérateur d'un seul engin (à lier à RT33), le calcul du trajet sur nos machines à calculer, un sol sur la Lune.
- *À l'atelier* : table de route : sextant (RP52), horloge, carte du ciel ; puis le programme du joueur.

<a id="m13"></a>

#### M13. Rendez-vous et accostage

— SpaceCraft, Astral assistant, Space Reloaded, Orbitalis, Apoapsis

- **Dans notre plan** : [MO69](08-espace.md#mo69), [MO30](04-lever-creuser-batir.md#mo30).
- *Le mod* : connecteur de SpaceCraft : prise à 0,5 m, 15° et 1 m/s. L'extension Astral approche à min(plafond ; 0,55·d ; √(1,6·d)) et ne prend que
  sous 0,10 m/s et 1,3°. Orbitalis : à la main, aux petits jets, prise à 0,45 m (`OR/phase2/flight/CapsuleEntity.java:105-331`).
- *En vrai* : cahier des charges NASA de 1973 : 0,05 à 0,3 m/s, ±0,3 m, ±7° [R22]. Port international : passage de 0,8 m, trois pétales,
  six jambes qui amortissent, douze paires de crochets [R23].
- *Écart* : SpaceCraft admet 3,3 fois trop vite et 2 fois trop de travers ; l'extension est juste.
- *Verdict* : **refaire selon la loi**, avec la règle d'approche d'Astral donnée au programme du joueur.
- *Chez nous* : manque : le choc entre deux engins, le loquet qui s'enclenche, le joint. Une fois pris, faire **un seul corps** des deux, masse et
  inertie recomposées (idée de `SC/ship/dock/ClusterBody.java`), et un seul volume d'air (Astronautics le fait).
- *À l'atelier* : anneau d'acier de 1,2 m, trois pétales, six amortisseurs à ressort, douze crochets à vis, deux joints de caoutchouc :
  ≈ 200 kg par côté. Une fois sous pression, la trappe de 0,8 m subit 51 kN.

<a id="m14"></a>

#### M14. Rentrer et se poser : bouclier, parachute, jambes

— Cosmonautics, Astronautics, Space Reloaded, Northstar Redux, Orbitalis, Apoapsis

- **Dans notre plan** : [MO67](08-espace.md#mo67).
- *Le mod* : Cosmonautics chauffe entre 1 000 et 2 500 m dès 60 m/s (`CC/content/physics/GlobalSpacePhysicsHandler.java:57-59`). Space Reloaded
  brûle sans capsule quand √ρ·v³ passe 6 millions (`SR/rocketry/Aerothermal.java`). Astronautics cherche les faces exposées, 128 points, et colle
  un bouclier dessus (`AS/space/ReentrySurfaceGeometry.java`).
- *En vrai* : chaleur reçue au nez q = 1,74·10⁻⁴·√(ρ/R)·v³ [R24]. Retour de la Lune : 11 km/s, plus de 750 W/cm² ; bouclier d'Orion : 2 760 °C
  devant, 93 °C derrière, pour 2,5 à 7,6 cm de matière qui se consume [R25].
- *Écart* : à 60 m/s l'air ne chauffe rien : c'est 130 fois trop lent. Chez nous, 2 t, nez de 2 m de rayon, 7 km/s à 60 km de haut :
  73 W/cm² et 1 700 °C (calcul).
- *Verdict* : **refaire selon la loi**, face par face comme Astronautics.
- *Chez nous* : air jusqu'à 100 km (`planete/atmosphere.rs`), traînée (`flot.rs`), chaleur dans les pièces (`machine.rs`), toile (`coque.rs`).
  Manquent la chaleur du choc, la matière qui se consume (bakélite et fibre : RD15 ouvre la porte), la toile qui se déploie en vol.
- *À l'atelier* : calotte de 2 m, 5 cm de résine et de fibre sur tôle d'acier, ≈ 250 kg ; parachute de 23,6 m (436 m²), 25 kg de soie et seize
  suspentes : 7 m/s au sol pour 2 t ; quatre pieds à écraser (M2).

<a id="m15"></a>

#### M15. Satellites, sondes, télescopes, radar

— Advanced Rocketry, Practical Space Fireworks, Orbitalis, Cosmonautics, sc-radar, Planet Progression

- **Dans notre plan** : [MO70](08-espace.md#mo70), [RP52](../plan-realisme-astral/08-savoir-et-progression.md),
  [RN54](../plan-realisme-astral/04-machines.md).
- *Le mod* : Practical Space Fireworks : on bâtit le satellite bloc par bloc, il fait ce que portent ses modules. Space Reloaded : netteté selon le
  miroir (`SR/orbit/OrbitalImaging.java`), carte des roches à 2 µm, radar de sol (`SR/survey/GroundRadar.java`). Planet Progression et Galactic
  Research : il faut avoir observé un astre avant d'y aller. sc-radar : portée 250 + 50·√(taille de la cible), de 300 à 2 000 m.
- *En vrai* : plus petit détail = 1,22·λ·d/D : un miroir de 10 cm à 400 km voit 2,7 m (calcul). Un radar doit être 16 fois plus puissant pour
  porter deux fois plus loin. Un satellite peut peser 3 kg [R10].
- *Écart* : les « satellites » d'Advanced Rocketry révèlent minerais et biomes sans regarder ; ceux de Space Reloaded sont justes.
- *Verdict* : **refaire selon la loi** ; reprendre « d'abord voir, puis envoyer une machine, puis aller ».
- *Chez nous* : radio et processeur existent. Manquent la lunette (RP52), l'œil électronique (RN54), l'écho radar.
- *À l'atelier* : satellite de 3 kg : boîte d'alu de 20 cm, quatre plaques solaires, pile, émetteur, antenne fil de 50 cm.

<a id="m16"></a>

#### M16. Parler de loin

— Space Reloaded, Galaxia, SpaceCraft, Orbitalis

- **Dans notre plan** : [MO70](08-espace.md#mo70), [RC34](../plan-realisme-astral/05-parole-et-societe.md).
- *Le mod* : Space Reloaded fait le vrai bilan : 8,4 GHz, parabole de 34 m, bruit de 30 K (`SR/comms/LinkBudget.java:9-15`). Galaxia relie les
  satellites en réseau, avec débit et mémoire. SpaceCraft : 2 km pour 13,6 kW.
- *En vrai* : puissance reçue = P·G·G'·(λ/4πd)². Une sonde martienne envoie 0,5 à 4 Mbit/s [R26]. Mars : jusqu'à 22 minutes de délai, et trois
  semaines de silence quand le Soleil passe devant [R27].
- *Écart* : un seul watt porte à 400 km : 4,6·10⁻¹³ W reçus, dix mille fois le bruit sur 10 kHz (calcul, 145 MHz). Avec 13,6 kW, la même
  qualité irait à 46 000 km, pas à 2.
- *Verdict* : **refaire selon la loi**.
- *Chez nous* : ondes et postes existent (`science/src/electronique/ondes.rs`, `machine/radio.rs`), la voix vient avec RC36. Manquent l'antenne
  dirigée, la Terre qui cache le satellite, le délai.
- *À l'atelier* : parabole de 3 m en grillage d'alu sur deux axes, ≈ 40 kg ; récepteur à faible bruit.

<a id="m17"></a>

#### M17. Faire ses ergols sur place : glace, roche, air

— SpaceCraft, Space Reloaded, Orbitalis, Galacticraft

- **Dans notre plan** : [MO72](08-espace.md#mo72), [RN56](../plan-realisme-astral/04-machines.md).
- *Le mod* : SpaceCraft : une glace par seconde et 120 kW donnent 200 L d'H₂ et 100 L d'O₂. Space Reloaded : 15 kg de sol lunaire donnent 3 kg d'O₂
  à 21 kWh/kg (`SR/industry/RegolithYield.java`), réaction de Sabatier limitée par l'hydrogène (`SR/eclss/EclssBalance.java`).
- *En vrai* : électrolyse : 55 kWh par kg d'H₂ [R28]. Sol lunaire : 40 à 45 % d'oxygène [R29], 24,3 ± 5,8 kWh/kg [R30]. Fond d'un cratère noir :
  5,6 ± 2,9 % d'eau [R31]. Air de Mars : MOXIE a fait 12 g d'O₂ par heure [R32].
- *Écart* : SpaceCraft dépense 17,6 fois moins que le minimum permis ; brûler son gaz rend 500 kW : **un mouvement perpétuel**.
  Un vrai mètre cube de glace donne 103 kg d'H₂ et demande 5 640 kWh.
- *Verdict* : **refaire selon la loi**.
- *Chez nous* : électrolyse juste (`fluides/cuves.rs`, 53 kWh/kg à 2 V) ; CO₂, H₂, CH₄ et eau sont dans `substances.rs`, et `chimie.rs` sait déjà dans
  quel sens va la réaction. Manquent la liquéfaction (RN56) et un sol lunaire.
- *À l'atelier* : 1 kg d'H₂ par heure : 55 kW, vingt cuves de nickel en série, deux cloches séparées ; four de Sabatier : tube d'acier à 300 °C garni
  de nickel ; ≈ 400 kg.

<a id="m18"></a>

#### M18. Lancer depuis la Lune sans fusée

— Space Reloaded, VSIE, Advanced Rocketry

- **Dans notre plan** : [MO72](08-espace.md#mo72), [RN51](../plan-realisme-astral/04-machines.md).
- *Le mod* : Space Reloaded : rail de 323 sections, 1 000 g, 2 515 m/s, rendement 0,85, et un filet à l'arrivée
  (`SR/industry/MassDriverBallistics.java`, `RailLayout.java`, `CatcherOdds.java`).
- *En vrai* : L = v²/(2a) : 289 m à 1 000 g, 96 km à 3 g ; 0,79 kWh par kilo lancé (calcul, avec 2,38 km/s).
- *Écart* : presque nul : c'est le mécanisme le mieux fondé de tous les mods lus. Pour des caisses, jamais pour des gens.
- *Verdict* : **reprendre**, tout à la fin.
- *Chez nous* : bobines et aimants existent ; la bobine qui tire du fer vient avec RN51. Manque le moteur étalé en ligne droite.
- *À l'atelier* : 300 m de rail, une bobine de cuivre par mètre, condensateurs, chariot d'acier aimanté, ≈ 100 kg par mètre.

#### Vivre

<a id="m19"></a>

#### M19. La pièce étanche et la fuite

— SpaceCraft, Space Reloaded, Astronautics, NeroSpace, Warp Drive, Galacticraft, Ad Astra, Orbitalis

- **Dans notre plan** : [MO68](08-espace.md#mo68), [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md).
- *Le mod* : SpaceCraft : § 2.B, 6. Space Reloaded : débit sonique ṁ = 0,6847·p·A/√(R·T), recherche dans 26 directions
  (`SR/lifesupport/CabinAtmosphere.java:10-26`, `sealing/GasFloodFill.java`). Astronautics : chaque gaz compté en moles et fuyant à sa vitesse
  (`AS/content/misc/ShipAtmosphereSystem.java:45-56`). NeroSpace : l'oxygène se répand de case en case, 22 % de l'écart à chaque pas.
- *En vrai* : même formule. Un trou d'un millimètre perd 16 kg d'air par jour (calcul). La station en perdait environ 0,9 kg en juin 2026 [R33].
  Paroi : contrainte = p·r/épaisseur.
- *Écart* : SpaceCraft vide 75 m³ en un quart de seconde, quel que soit le trou. Par un trou de 1 cm², il faut 63 minutes.
- *Verdict* : **refaire selon la loi** ; reprendre de SpaceCraft les bornes de calcul et le partage de l'air quand une cloison se ferme.
- *Chez nous* : en partie : la fuite sonique existe pour les machines (`science/src/fluides.rs`) ; le lieu clos vient avec RS24, ses gaz avec RN46.
  Manquent le même calcul à bord d'un engin et le joint écrasé entre deux pièces.
- *À l'atelier* : module de 4,2 × 8 m : 133 m² de tôle d'alu de 4,8 mm, 1,73 t ; 1,5 mm suffirait à la pression (calcul à 145 MPa), le reste sert
  contre les débris (M26). Cerceaux tous les 60 cm, hublot de silice de 3 cm.

<a id="m20"></a>

#### M20. L'oxygène et le gaz carbonique

— Space Reloaded, Astronautics, SpaceCraft, Galacticraft, Ad Astra, Advanced Rocketry, Orbitalis

- **Dans notre plan** : [MO68](08-espace.md#mo68), [RN46](../plan-realisme-astral/04-machines.md).
- *Le mod* : Space Reloaded : 0,84 kg d'O₂ et 1,01 kg de CO₂ par jour (`SR/lifesupport/Metabolism.java:10-11`). Astronautics : 3,3·10⁻⁴ mol/s
  (`AS/content/misc/OxygenStorage.java:17`). SpaceCraft : 100 L pour dix minutes, sans CO₂. Galacticraft 5 : chaque bête respire selon sa taille.
- *En vrai* : 0,82 kg d'O₂, 1,04 kg de CO₂ par jour ; CO₂ sous 3 mmHg, 400 Pa [R34]. Hydroxyde de lithium : 0,92 kg de CO₂ par kilo au mieux ;
  Apollo changeait une cartouche par jour pour 1,54 kg [R35]. Station : 5,4 à 9,25 kg d'O₂ par jour, 3,57 kW en marche [R36].
- *Écart* : SpaceCraft : ×25, et personne n'y étouffe de CO₂. Space Reloaded et Astronautics : justes.
- *Verdict* : **refaire selon la loi** : c'est le CO₂ qui tue d'abord.
- *Chez nous* : en partie : le corps brûle sa nourriture (`vivant/corps.rs`). Manquent ce que le CO₂ lui fait (RN46) et l'hydroxyde de lithium ;
  le lithium et son chlorure existent (`substances.rs:208-209`).
- *À l'atelier*, pour trois : 2,5 kg d'O₂ par jour, 16,5 kWh d'électrolyse ; 4,2 kg d'hydroxyde de lithium par jour, ou deux tamis de zéolithe qu'on
  chauffe à tour de rôle ; un ventilateur, car sans poids l'air ne bouge pas seul.

<a id="m21"></a>

#### M21. Le sas et ses portes

— Space Reloaded, Orbitalis, SpaceCraft, Galacticraft

- **Dans notre plan** : [MO68](08-espace.md#mo68).
- *Le mod* : Space Reloaded : p = p₀·e^(−St/V), pompe de 0,05 m³/s arrêtée à 14 kPa, trappe sous 1 kPa d'écart, une seule porte ouverte à la fois
  (`SR/station/AirlockCycle.java:14-19`). Orbitalis : 40 tics, verrou à 6 blocs.
- *En vrai* : même loi. Sas de 5 m³ : 3 min 18 s, 0,83 kg d'air perdu (calcul). Une porte de 1 × 2 m sous pression subit 203 kN, vingt tonnes.
- *Écart* : Orbitalis : deux secondes, 100 fois trop vite. Les portes coulissantes de SpaceCraft s'ouvrent sous n'importe quelle pression.
- *Verdict* : **reprendre** Space Reloaded tel quel.
- *Chez nous* : pompes et soupapes existent (`fluides.rs`), vanne à fermer avec RN45. Manquent la porte à joint et l'effort qui la retient.
- *À l'atelier* : cylindre de 1,6 × 2,5 m en alu de 4 mm, deux trappes rondes de 80 cm qui s'ouvrent **vers l'intérieur** (la pression les ferme),
  joints de caoutchouc, pompe à palettes de 180 m³/h, deux manomètres, verrou à relais : ≈ 350 kg.

<a id="m22"></a>

#### M22. Le scaphandre

— SpaceCraft, Orbitalis, Ad Astra, Galacticraft, Advanced Rocketry, Beyond Oxygen

- **Dans notre plan** : [MO68](08-espace.md#mo68), [MO71](08-espace.md#mo71).
- *Le mod* : dix minutes (SpaceCraft), dix à quinze (`OR/phase2/survival/SpaceSuits.java:32-37`), trente (Advanced Rocketry, Northstar Redux).
- *En vrai* : O₂ pur à 29,6 kPa, 8 h et 30 min de secours ; 55 kg d'habit, 145 kg avec le sac [R37]. Sans lui, on s'évanouit en 9 à 15 secondes
  [R38]. Avant de sortir, respirer de l'O₂ pur pendant des heures pour chasser l'azote du sang.
- *Écart* : 48 fois trop court chez SpaceCraft ; sa mort en dix secondes, elle, est presque juste.
- *Verdict* : **refaire selon la loi**.
- *Chez nous* : manque tout ce qui touche au vide. RV51 donnera la porte par où passent les protections portées. **La limite de 60 kg doit devenir
  une force** (589 N) : l'habit de 145 kg n'en pèse que 235 sur la Lune ; sur Terre, on l'enfile accroché à son portant.
- *À l'atelier* : sous-vêtement à tuyaux d'eau, vessie de caoutchouc, toile qui la retient, sept feuilles d'alu sur soie, casque de verre à deux
  coques, gants à soufflets ; sac : 0,6 kg d'O₂, 1 kg d'hydroxyde de lithium, 3 kg d'eau à sublimer (300 W pendant 8 h), pile, ventilateur.

<a id="m23"></a>

#### M23. Se déplacer dehors

— SpaceCraft, Player Real Zero Gravity, Astronautics, Starlance, Galaxia

- **Dans notre plan** : [MO68](08-espace.md#mo68), [MO69](08-espace.md#mo69).
- *Le mod* : sac à jets de SpaceCraft : 48 m/s² pour 0,8 L/s d'H₂. Astronautics : qui s'appuie pousse aussi le vaisseau (`AS/space/CrewPushes.java`).
  Starlance : semelles aimantées (`VH/config/VSCHServerConfig.java:123-202`). Galaxia : longe. Player Real Zero Gravity : on tourne en tous sens.
- *En vrai* : SAFER : 24 jets, 1,4 kg d'azote, 3 m/s **en tout** [R17] : il ramène, il ne promène pas.
- *Écart* : SpaceCraft éjecterait son gaz à 53 000 km/s.
- *Verdict* : **écarter** le sac à jets ; **reprendre** la longe, la main courante, la poussée des jambes et la rotation libre.
- *Chez nous* : la force des bras et des jambes existe (`EPAULE` 400 N, `server/src/engins.rs`). Manquent le joueur sans haut ni bas et la prise
  des mains.
- *À l'atelier* : barres d'alu de 35 mm vissées tous les mètres, longe de 25 m à deux mousquetons, petit sac d'azote à 200 bars de 38 kg.

<a id="m24"></a>

#### M24. L'eau, la nourriture, la serre

— Space Reloaded, Orbitalis, Galacticraft 5, Astronautics

- **Dans notre plan** : [MO72](08-espace.md#mo72), [MO68](08-espace.md#mo68).
- *Le mod* : Space Reloaded : eau rendue à 93,5 % pour 0,1 kWh/kg, blé, pommes de terre, laitue d'après les tables de la NASA
  (`SR/eclss/EclssBalance.java:25-27`, `SR/lifesupport/CropModel.java:13-47`). Orbitalis : un bac planté soulage d'autant la machine à air.
- *En vrai* : au moins 2,5 L d'eau et 12,7 MJ par jour [R39] ; la station rend 98 % de l'eau [R40] ; il faut 20 à 25 m² de cultures pour l'O₂ d'une
  personne, 50 m² pour la nourrir [R41].
- *Écart* : un bac d'un mètre carré fait au mieux 1/20 de l'O₂ d'une personne. Sous lampe, le blé demande 800 W/m², la pomme de terre 195 (calcul).
- *Verdict* : **refaire selon la loi** ; commencer par des conserves.
- *Chez nous* : 34 cultures, conserves, soif : existent. Manquent la lampe qui nourrit la plante, la culture à bord, la distillation de l'urine.
- *À l'atelier* : trois étages de bacs, 50 m² au sol réduits à 17, 10 kW de lampes pour des pommes de terre ; alambic à vide de 20 L.

<a id="m25"></a>

#### M25. Garder une température

— Northstar Redux, Space Reloaded, Advanced Rocketry

- **Dans notre plan** : [MO68](08-espace.md#mo68), [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md).
- *Le mod* : Space Reloaded rayonne en σT⁴ avec 0,9 (`SR/nuclear/ReactorThermal.java:12-13`). Advanced Rocketry tire la température d'une planète de
  son étoile et de son air (`AR/util/AstronomicalBodyHelper.java`) ; la formule rend bien 255 K pour la Terre nue et 287 K avec son air.
- *En vrai* : dans le vide, on ne perd sa chaleur qu'en rayonnant. La station rejette jusqu'à 70 kW [R42]. Deux faces à 280 K : 627 W/m² (calcul).
- *Écart* : SpaceCraft n'a aucune chaleur : son moteur de 500 kW en rejetterait 1,7 MW et demanderait 2 650 m² de radiateurs.
- *Verdict* : **refaire selon la loi** : c'est elle qui borne la puissance d'une base.
- *Chez nous* : en partie : chaleur dans les pièces (`machine.rs`), lieux avec RS25, soleil reçu avec RN47, froid avec RN56. Manquent le
  rayonnement vers le noir et l'air qui ne monte plus sans poids.
- *À l'atelier*, pour 5 kW : 8 m² de tôle d'alu d'un millimètre peinte en blanc, tuyaux soudés dessous, pompe, eau dedans et ammoniac dehors : 40 kg.

<a id="m26"></a>

#### M26. Les rayons et les débris

— Orbitalis, Galaxia, NeroSpace (rayons) ; Space Reloaded, NeroSpace, Galacticraft (météorites)

- **Dans notre plan** : [MO68](08-espace.md#mo68), [MO72](08-espace.md#mo72), [RV51](../plan-realisme-astral/06-vivant.md).
- *Le mod* : Orbitalis : sur Europe, 1,5 point de vie par seconde hors d'un abri (`OR/phase2/survival/SpaceRules.java:141, 276-279`). Galaxia : un
  seuil, et rien dans une station fermée (`galaxia/…/registry/hazards/HazardRadiation.java`). NeroSpace : degré 0 à 3 selon le lieu, un de plus
  pendant une éruption solaire, dégâts dès 2 (`nerospace/…/world/planet/RadiationRules.java`). Space Reloaded : sur un astre sans air, une météorite
  de 800 kg à 55 m/s toutes les 83 s en moyenne par joueur (`spacereloaded/mod/…/impact/MeteorManager.java`). Aucun ne simule les petits débris en
  orbite : le réglage « Kessler » d'Orbitalis n'est lu nulle part (`OR/core/config/ServerConfig.java:42`).
- *En vrai* : 1,84 mSv par jour en route vers Mars, 0,64 au sol, 0,4 à 1,0 sur la station [R43]. Bouclier à deux parois : 2 mm d'alu, six couches de
  tissu de céramique, six de Kevlar, 4,8 mm d'alu, 11,4 cm en tout : arrête une bille de 1,3 cm à 7 km/s [R44].
- *Écart* : les mods tuent en secondes ; les vrais rayons s'additionnent : en route vers Mars, un an et demi pour 1 Sv (calcul).
- *Verdict* : **refaire selon la loi** : une dose qui s'ajoute jour après jour, un choc rare tiré au hasard, qui perce selon l'épaisseur.
- *Chez nous* : la casse par pièce existe ; l'exposition viendra avec RV51. Manquent la dose et les tissus techniques (RD15, RD16).
- *À l'atelier* : seconde peau d'alu de 2 mm à 11 cm de la coque (≈ 780 kg pour le module), toiles au milieu ; sur la Lune, deux mètres de
  sol par-dessus.

<a id="m27"></a>

#### M27. La pesanteur par rotation, et le corps qui s'en passe

— Galacticraft, Space Reloaded, Advanced Rocketry

- **Dans notre plan** : [MO69](08-espace.md#mo69).
- *Le mod* : Galacticraft calcule masse, centre et inertie de la station, puis couple / inertie (`GC/core/dimension/SpinManager.java:400-472`).
  Space Reloaded ajoute la force de Coriolis, le balourd et le lancement par deux moteurs de jante (`SR/station/SpinGravity.java`).
- *En vrai* : g = ω²·r. Pour 1 g : 224 m à 2 tr/min, 56 m à 4, 25 m à 6 ; deux tours ne gênent personne, six demandent des jours
  d'habitude [R45]. Sans poids, l'os perd 1 à 1,5 % par mois malgré deux heures de sport par jour [R46].
- *Écart* : Orbitalis : 1 g dans un anneau de 5 m de rayon, soit 13,4 tr/min : insupportable. SpaceCraft et Ad Astra : un bloc « générateur ».
- *Verdict* : **refaire selon la loi** ; **écarter** le générateur.
- *Chez nous* : les repères qui tournent existent (`corps.rs`). Manquent le joueur pesé par ω²r à bord, Coriolis sur ce qu'il lance, l'os qui
  s'use.
- *À l'atelier* : deux modules de 10 t et un câble d'acier de 112 m et 2 cm² (172 kg), tendu à 98 kN, 4 tr/min ; 42 m suffisent pour
  la pesanteur de Mars.

#### Énergie et commandes

<a id="m28"></a>

#### M28. Le soleil, l'ombre, les batteries

— SpaceCraft, Orbitalis, Cosmonautics, Advanced Rocketry

- **Dans notre plan** : [RN54](../plan-realisme-astral/04-machines.md), [RN52](../plan-realisme-astral/04-machines.md), [MO70](08-espace.md#mo70).
- *Le mod* : SpaceCraft : 20 kW pour 8 m², angle vrai et ombres portées calculées par 128 rayons par tic (`SC/space/solar/SolarExposure.java`,
  `SolarBudget.java:15`). Orbitalis : la station passe 36 % de chaque tour dans l'ombre (`OR/phase2/station/StationPower.java:33-35`).
- *En vrai* : 1 361 W/m² [R47], dont 30 % au mieux en courant : 408. Station : 240 kW au soleil, 84 à 120 en moyenne [R48]. À 400 km, l'ombre dure
  au plus 36 minutes sur 92 (calcul : 39 %).
- *Écart* : SpaceCraft : ×6, panneau avancé ×12. Ses batteries (40 et 120 Wh/kg) sont justes. Orbitalis : juste.
- *Verdict* : **refaire selon la loi** ; reprendre le calcul d'ombre à petit budget.
- *Chez nous* : le soleil d'un engin est suivi (`soleil_d_engin`, `server/src/engins.rs`). Manquent la cellule que l'on bâtit (RN54) et la pile
  qu'on recharge (RN52).
- *À l'atelier*, 5 kW en continu : 20 m² de cellules sur cadre d'alu, axe motorisé, 7,5 kWh de batteries (≈ 65 kg), ≈ 150 kg en tout.

<a id="m29"></a>

#### M29. Le réacteur nucléaire

— SpaceCraft, Space Reloaded, NTM Space, Advanced Rocketry

- **Dans notre plan** : [MO55](06-grande-industrie.md#mo55), [RV51](../plan-realisme-astral/06-vivant.md).
- *Le mod* : SpaceCraft : 1 MW pour 2,5 t ; un lingot dure cinq minutes. Space Reloaded copie un vrai petit réacteur : 735 W de chaleur, 250 W de
  courant, fusion du cœur à 1 420 K (`SR/nuclear/ReactorThermal.java:12-17`, `PointKinetics.java`, `Enrichment.java`).
- *En vrai* : Kilopower : 1 kW pour 134 kg et 28 kg d'uranium 235 ; 10 kW pour 1 500 kg [R49]. Essai de 2018 : 28 heures à 800 °C, 4 kW
  de chaleur [R50].
- *Écart* : SpaceCraft : 400 W/kg contre 6,7 : ×60.
- *Verdict* : **refaire selon la loi**, bien plus tard : il faut enrichir l'uranium, et un réacteur sans écran tue.
- *Chez nous* : l'uranium existe (`substances.rs`, `matieres.rs`). Manquent les neutrons, l'enrichissement, la dose (M26).
- *À l'atelier* : rien avant la dose et les radiateurs.

<a id="m30"></a>

#### M30. Le réseau de bord : câbles, priorités, écrans, caméras, télécommande

— SpaceCraft, Cosmonautics, Astronautics

- **Dans notre plan** : [RN49](../plan-realisme-astral/04-machines.md), [MO25](03-deplacer-trier-commander.md#mo25).
- *Le mod* : SpaceCraft : pas de câble ; quatre rangs de priorité, et ce qui manque est partagé (`SC/grid/power/PowerNetwork.java`). Caméras,
  écrans, drones commandés à 2 km. Cosmonautics envoie sa télémétrie à un autre ordinateur.
- *En vrai* : P = R·I² : 10 kW sous 120 V dans 20 m de cuivre de 25 mm² perdent 190 W (calcul).
- *Écart* : la grande batterie de SpaceCraft rend 16 MW sans un fil : sous 120 V, ce serait 133 000 ampères (calcul).
- *Verdict* : **écarter** l'énergie sans câble et le contenu sans masse ; **reprendre** le délestage et la télémétrie.
- *Chez nous* : vrai courant, relais, processeur, écran : existent ; clavier et écran ne marchent pas encore sur un engin, et l'œil électronique
  manque (RN54).
- *À l'atelier* : armoire de 60 cm : barres de cuivre, six disjoncteurs, trois relais de délestage, voltmètre, ampèremètre : ≈ 30 kg.

<a id="m31"></a>

#### M31. Ce qui viole nos règles, et son vrai remplaçant
- **Dans notre plan** : rien, voir le verdict.

| magie | mods | ce qui la remplace pour de vrai |
|---|---|---|
| générateur de gravité, « normaliseur » | SpaceCraft, Ad Astra, Stellaris, Deep Air | faire tourner la station (M27) |
| bouclier, champ de force | SpaceCraft, VSIE, Advanced Rocketry, Warp Drive | double paroi (M26), porte à joint (M21) |
| rayon tracteur | spacetractor | bras (M3), câble et treuil (RN44), filet |
| saut, distorsion, téléporteur | Warp Drive, Advanced Rocketry | accélérer le temps en orbite (M12) |
| énergie et objets sans câble ni conduit | SpaceCraft, spacestorage | câbles, tuyaux, bande, chariot |
| camouflage | spaceshield, joshs-utilities, Warp Drive | peinture sombre ; on voit toujours la chaleur |
| terraformation en quelques minutes | Galacticraft, Advanced Rocketry, NeroSpace | dôme et serre (M24) |
| ascenseur spatial | Advanced Rocketry, GTNH | rien : un câble d'acier casse sous son poids à 6,5 km (calcul σ/ρg, 500 MPa) |
| air sain dans tout un volume dès qu'on pose un bloc | Ad Astra, Beyond Earth, Galacticraft | bouteilles, électrolyse, épurateur (M20) |
| fusée achetée par « niveau », atterrisseur inclus | Galacticraft, Ad Astra, Stellaris | une fusée qui a la vitesse qu'il faut, ou pas (M4) |
| station qui apparaît en orbite contre des matériaux | Galacticraft, Ad Astra | la monter module par module (M13) |
| laser qui fore depuis l'orbite | Advanced Rocketry | une foreuse posée sur place |

## 3. Mods écartés

Recensements lus en entier : Modrinth (841 lignes), CurseForge (2 969 projets). Téléchargements CurseForge quand `C`.

| mod ou groupe | pourquoi |
|---|---|
| Ad Astra Extra (C 1,19 M), Distant Horizons, Planets+, Per Spatium, Varkin, More Planets (C 5,2 M), Zollern Galaxy | planètes ou lieux de plus |
| Ad Astra: Rocketed (C 1,09 M), Cargo Rockets, Planetary Swapper | trois « niveaux » de plus ; fusée de fret automatique ; objet qui change d'astre |
| Enhanced Celestials (C 45,6 M), Nyx, Chaos Moon et les autres lunes | lune rouge, événements magiques ; rien de spatial |
| textures et shaders de lune, de soleil, de ciel, Ad Astra 3D | images ; notre ciel est calculé |
| « Orbital railgun », frappes depuis l'orbite (1,9 M et des dizaines d'autres) | arme tombée du ciel, sans satellite ni calcul |
| Cosmonautics: Warp Drive, NVL's WarpDrive Extensions, Space War Aeronautics | distorsion ou combat |
| Beyond Earth: Giselle Addon (C 2,1 M) | meilleur équipement du même monde à niveaux |
| Immersive Space | un espace où l'on vole au lieu du menu des planètes d'Ad Astra ; idée déjà couverte par Apoapsis |
| élytres-fusées, sacs à jets, Rocket Boots, feux d'artifice | vol sans masse de gaz ; voir M23 |
| mods de serveur « Oxygen: … », mods de stockage « space » | le mot seulement |
| Star Wars, X-Wing, Rick et Morty, héros | modèles sous licence d'autrui |
| packs Galacticraft, « SpaceCraft » d'autres auteurs (§ 5) | aucun code trouvé |
| GregTech: New Horizons (le pack) | part des fusées à niveaux de Galacticraft ; lu : son module Intergalactic (drones, ascenseur, essaim) |
| espaces liminaux, « lunar » (client, viseurs) | hors sujet |

## 4. Idées rares à ne pas perdre

Celles que les mécanismes M1 à M30 citent déjà ne sont pas répétées ici.

| idée | mod d'origine |
|---|---|
| un étage vidé en orbite devient une pièce habitable (reste d'ergol sous 5 %) | Space Reloaded |
| qualité d'un moteur mesurée par ses tolérances d'usinage | Space Reloaded |
| enregistreur de vol, que l'on relit après le tir | Creating Space, Galacticraft (télémétrie) |
| tour de table avant le tir : chaque poste répond « prêt » ou « pas prêt » | Orbitalis |
| déluge d'eau au pied de la fusée, à essayer avant le tir ; alarme et bras s'essaient aussi | Orbitalis |
| tour de sauvetage qui arrache la capsule | Orbitalis |
| drone à hélices : vole loin sur Titan, peu sur Mars, pas du tout sur la Lune | Orbitalis |
| sonde qui fond la glace d'Europe pour descendre, vingt kilomètres | Orbitalis |
| observatoire : un astre ne se découvre que dans sa fenêtre (Lune près du plein, Mars à l'opposition) | Orbitalis |
| allonge de tuyère : meilleure dans le vide, pire au sol | Starflight |
| le vide « tire » depuis un côté, le générateur « pousse » depuis l'autre : la pression a un sens | Warp Drive |
| satellites en réseau, chacun avec son débit et sa mémoire | Galaxia |
| la carte du ciel dans une seconde fenêtre du PC | Galaxia |
| rail électromagnétique qui lance tout un vaisseau | VSIE |
| la coque s'use : six, dix-huit ou trente-six voyages | Astromine |
| météorites annoncées trente secondes avant leur chute | NeroSpace |
| grotte de lave sur la Lune comme premier abri | Space Reloaded (`worldgen/LavaTubeLayout.java`) |
| manger et boire masqué : impossible ; conserverie pour la route | Galacticraft 5 |
| le perroquet consomme une dose d'air, le loup trois | Galacticraft 5 |
| sous-marin et station : la même loi, pression dehors ou dedans | Beyond Oxygen |
| carte en relief du sol, construite passage après passage | HBs Satellites |
| visière teintée, voyants du scaphandre vus par les autres joueurs | spacecraft-suit |
| fusée à eau : le premier tir d'un enfant, et notre essai le moins cher | Pet Bottle Rocket |
| télescope et astrophotographie, 455 objets à trouver | Exposure: Space (fiche seulement) |
| réservoir d'urine de la station, en direct, sur un écran du jeu | ISS on screen display (fiche seulement) |
| station bâtie par des drones | Forgewright (fiche seulement) |
| la gravité de la Lune et du Soleil en plus de celle de la Terre | Celestial Cubism (fiche seulement) |
| pluies d'étoiles filantes aux vraies dates, venues de leur vrai point du ciel : les Perséides vers le 13 août, soixante par heure ou plus ([Perséides](https://en.wikipedia.org/wiki/Perseids)) ; notre ciel a déjà ses vraies étoiles (`shared/src/planete/etoiles.rs`) | Astrocraft (fiche seulement) |

## 5. Ce que je n'ai pas pu lire ou vérifier

- **SpaceCraft** : lignes 1575-1859 et 2267-2520 de son `README.md`, la fin de son `CHANGELOG.md` et l'essentiel de `docs/CONTENT.md` ; ses
  documents de conception ne sont pas publiés. La consigne annonçait la version 0.4.1 : le dépôt dit 0.4.0 (27/12/2026). Masse du kit de survie
  non trouvée. Nombre de téléchargements non trouvé.
- **Rien n'a été lancé** : tous les comportements viennent du code, aucun n'a été vu en jeu.
- **Lecture partielle** : 18 mods « en partie » et 21 « réglages » (§ 1), sur 47 ; un mécanisme a pu m'y échapper.
- **GalaxySpace**, lu en dernier : bulle de gravité de 8 à 16 m, bouclier qui fait éclater les météorites, bulle sans rayons, eau changée en un
  volume d'oxygène pour deux d'hydrogène, serre à trois étages (dix minutes par récolte, moins avec de l'engrais), éolienne selon l'altitude,
  panneau qui suit le soleil, moteur « ionique » deux fois plus vif que l'ordinaire. Aucun mécanisme neuf : M19, M20, M24, M26, M27 et M31 les
  couvrent.
- **Sans code public** : The Space Age (C 501 118), SpaceCraftX (C 850 513), Cosmopolis (C 302 558), Valkyrien Space War (M 296 016), `space`,
  Futurepack, Future of Humanity, CC Satellites, Interstellaris, Forgewright, Marsward, Cosmic Additions, Exposure: Space, Heliosphere.
- **`msp`** (1 056 téléchargements) : fiche seulement. Elle annonce orbites, traînée, rentrée et science ; réservoirs, moteurs et amarrage « prévus ».
- **Autres « SpaceCraft »** : une dizaine de projets CurseForge (The Ultimate Space Project 1 845, by CapCreeperGR 815, by TMOliil 247…) :
  aucun code. Sur Modrinth, `spacecraft` (46 632) est un pack Galacticraft sans rapport.
- **Non trouvés sur Modrinth** : Space Reloaded, Orbitalis, Apoapsis, Galaxia, Create: Rocketnautics.
- **Licences** : aucune trouvée à la racine de Warp Drive, Planet Progression et Stellar Sky ; Stellaris et HBs Satellites en affichent deux.
- **Textes qui s'adressent à un agent** : `AGENTS.md` et `CLAUDE.md` chez NeroSpace, dossier `_llm_agent` chez Marvin. Ni suivis, ni lus. NeroSpace
  envoie aussi des statistiques par défaut.
- **Vraies valeurs fragiles** : tolérances d'accostage tirées d'une étude NASA de **1973**, car la norme actuelle (IDSS) ne s'est pas ouverte ; couple
  des gyroscopes de la station non trouvé, seul leur moment l'est ; 70 kW de radiateurs lus sur Wikipédia ; énergie de l'O₂ liquide tirée d'un
  document ancien ; tables de la NASA sur la vie à bord (BVAD) connues seulement par le code de Space Reloaded qui les cite.
- **Mes calculs** (« calcul ») et mes masses « à l'atelier » sont des ordres de grandeur, à refaire au moment de programmer.

## 6. Sources des vraies valeurs

- [R1] Falcon 9, guide de SpaceX (05/2025) : https://www.spacex.com/assets/media/falcon-users-guide-2025-05-09.pdf
- [R2] Merlin : https://en.wikipedia.org/wiki/SpaceX_Merlin
- [R3] RL10, L3Harris : https://www.l3harris.com/sites/default/files/2024-01/AJRD-LHX_RL10_SpecSheet_CMYK_APPROVED_011024.pdf
- [R4] NEXT, NASA : https://ntrs.nasa.gov/citations/20080012739
- [R6] Propulseur à poudre de la navette : https://en.wikipedia.org/wiki/Space_Shuttle_Solid_Rocket_Booster
- [R7] Raptor : https://en.wikipedia.org/wiki/SpaceX_Raptor
- [R8] Budget de vitesses : https://en.wikipedia.org/wiki/Delta-v_budget
- [R9] Fiches des planètes, NASA : https://nssdc.gsfc.nasa.gov/planetary/factsheet/
- [R10] SS-520-5, JAXA : https://global.jaxa.jp/press/2017/11/20171113_ss-520-5.html
- [R11] Mercury-Redstone : https://www.nasa.gov/history/mercury-redstone-launch-vehicle/ ; https://en.wikipedia.org/wiki/Mercury-Redstone_3
- [R12] Atlas LV-3B : https://en.wikipedia.org/wiki/Atlas_LV-3B
- [R13] Canadarm2, Agence spatiale canadienne : https://www.asc-csa.gc.ca/eng/iss/canadarm2/c1-c2.asp et …/data-sheet.asp
- [R14] Rutherford : https://en.wikipedia.org/wiki/Rutherford_(rocket_engine)
- [R15] Mi-26 : https://en.wikipedia.org/wiki/Mil_Mi-26
- [R16] Gyroscopes de la station, NASA : https://ntrs.nasa.gov/citations/20100021932
- [R17] SAFER : https://en.wikipedia.org/wiki/Simplified_Aid_For_EVA_Rescue ; https://ntrs.nasa.gov/citations/19960022260
- [R18] Moteur de descente du module lunaire : https://en.wikipedia.org/wiki/Descent_propulsion_system
- [R19] Ergols froids, NASA : https://ntrs.nasa.gov/citations/20160000337
- [R20] Énergie de l'O₂ liquide, université de l'Utah : https://collections.lib.utah.edu/details?id=3059
- [R21] Départs vers Mars, croisière : https://science.nasa.gov/?p=353704 ; https://mars.nasa.gov/insight/spacecraft/launch-vehicle/summary
- [R22] Accostage, étude NASA de 1973 : https://ntrs.nasa.gov/citations/19730010144
- [R23] Norme internationale d'amarrage : https://en.wikipedia.org/wiki/International_Docking_System_Standard
- [R24] Sutton et Graves, NASA TR R-376 : https://ntrs.nasa.gov/citations/19720003329
- [R25] Bouclier d'Orion : https://www.nasa.gov/humans-in-space/after-15-years-1000-tests-orions-heat-shield-ready-to-take-the-heat/ ;
  flux de retour lunaire : https://ntrs.nasa.gov/citations/20160014537
- [R26] Débit d'une sonde martienne : https://webarchive.library.unt.edu/web/20130308105753/http://mars.jpl.nasa.gov/mro/mission/communications
- [R27] Délai et silences vers Mars, NASA : https://www.nasa.gov/wp-content/uploads/2024/01/mars-communications-disruption-and-delay.pdf
- [R28] Électrolyse, ministère américain de l'Énergie :
  https://www.energy.gov/eere/fuelcells/technical-targets-proton-exchange-membrane-electrolysis
- [R29] Oxygène du sol lunaire, ESA : https://www.esa.int/media/oxygen-and-metal-from-lunar-regolith
- [R30] Énergie pour l'extraire, KIT : https://publikationen.bibliothek.kit.edu/1000180152/157902327
- [R31] Glace de la Lune (LCROSS) : https://www.aaas.org/news/science-lcross-impact-ejects-minerals-and-frozen-water-crater-moon
- [R32] MOXIE : https://www.nasa.gov/missions/mars-2020-perseverance/nasas-oxygen-generating-experiment-moxie-completes-mars-mission/
- [R33] Fuite de la station : https://www.nasa.gov/blogs/spacestation/2026/06/05/nasa-provides-update-on-space-station-leak/
- [R34] CO₂, NASA OCHMO-TB-004 : https://nasa.gov/wp-content/uploads/2023/03/co2-technical-brief-ochmo.pdf
- [R35] Cartouches d'Apollo, NASA SP-368 : https://www.nasa.gov/wp-content/uploads/static/history/SP-368/s6ch5.htm
- [R36] Oxygène de la station : https://ntrs.nasa.gov/citations/20080036243 ; https://ntrs.nasa.gov/citations/20230008013
- [R37] Scaphandre : https://nasa.gov/wp-content/uploads/2023/03/gernhardt-eva-ops-chp-5.4-2013.pdf ;
  https://en.wikipedia.org/wiki/Extravehicular_Mobility_Unit
- [R38] Corps dans le vide : https://en.wikipedia.org/wiki/Space_exposure ; https://ntrs.nasa.gov/citations/19670015829
- [R39] Air, eau, nourriture, NASA OCHMO-TB-002 : https://www.nasa.gov/wp-content/uploads/2023/12/ochmo-tb-002-eclss.pdf
- [R40] Eau rendue à 98 % : https://www.nasa.gov/humans-in-space/nasa-achieves-water-recovery-milestone-on-international-space-station/
- [R41] Cultures par personne, NASA : https://ntrs.nasa.gov/citations/20140017323 ; https://ntrs.nasa.gov/citations/20170011105
- [R42] Radiateurs de la station : https://en.wikipedia.org/wiki/External_Active_Thermal_Control_System
- [R43] Rayons, robot Curiosity : https://science.nasa.gov/resource/radiation-measurements-on-mars
- [R44] Boucliers contre les débris, NASA : https://ntrs.nasa.gov/citations/20060026214 ; https://ntrs.nasa.gov/citations/20090010053
- [R45] Rotation supportable : https://space.nss.org/wp-content/uploads/Space-Settlement-Population-Rotation-Tolerance-Globus.pdf
- [R46] Os : https://www.nasa.gov/reference/risk-of-spaceflight-induced-bone-changes/
- [R47] Soleil, SORCE : https://lasp.colorado.edu/sorce/instruments/tim/science/
- [R48] Courant de la station : https://en.wikipedia.org/wiki/Electrical_system_of_the_International_Space_Station
- [R49] Kilopower : https://en.wikipedia.org/wiki/Kilopower
- [R50] Essai KRUSTY : https://www.osti.gov/servlets/purl/1648084
