# Audit de la suite Create : véhicules et physique

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Étude du 1er janvier 2027. Les nombres viennent du code des mods, avec leur fichier et leur ligne. Le dépôt du jeu a été lu sans rien y toucher.

**En cinq phrases.**
- Notre noyau calcule déjà mieux que tous ces mods la masse, l'aile, l'hélice, la coque et la casse. Il lui manque surtout des **liens**.
- Chez nous, aucun engin n'en touche un autre, ne s'y accroche, ne s'y suspend, ne s'y amarre. C'est le premier chantier : contact, puis liaisons.
- Chaque liaison est une ligne de plus dans `Corps::resoudre`. Beaucoup de mods ajoutent des forces à côté du solveur : ils tremblent.
- Les meilleurs professeurs sont peu connus : **Bits 'n' Tracks** (chenille, sol), **Kuruma** (pneu), **Deep Seas** (eau à bord).
- Trois pièges reviennent : forces **linéaires** en vitesse, effets **gratuits** (redressement, ancre, quille), facteurs ×960 ou ×3000.

**Chemins courts** (les autres partent de `sources/`) :
- `S/` = `sable/common/src/main/java/dev/ryanhcode/sable/` ; `R/` = `sable/sable_rapier/src/main/rust/rapier/src/` ;
- `SIM/` = `simulated-project/simulated/common/src/main/java/dev/simulated_team/simulated/` ;
- `OFF/` = `simulated-project/offroad/common/src/main/java/dev/ryanhcode/offroad/` ;
- `AERO/` = `simulated-project/aeronautics/common/src/main/java/dev/eriksonn/aeronautics/` ;
- `BT/` = `bits-n-tracks-ce/src/main/java/dev/qwxon/bitsntracks/` ;
- `VS/` = `valkyrien-skies-2/common/src/main/kotlin/org/valkyrienskies/mod/common/` ;
- `EU/` = `eureka/common/src/main/kotlin/org/valkyrienskies/eureka/` ;
- `CW/` = `clockwork/common/src/main/kotlin/org/valkyrienskies/clockwork/` ; `TW/` = `trackwork/src/main/java/edn/stratodonut/trackwork/` ;
- `DS/` = `create-deep-seas/src/main/java/com/maxenonyme/` ; `GG/` = `gadgets-and-gizmos/src/main/java/com/rieno/gadgetsandgizmos/content/` ;
- `PS/` = `create-propulsion-simulated/src/main/java/dev/propulsionteam/propulsionsimulated/content/` ;
- `KU/` = `kuruma/core/src/main/java/com/jdmmc/kurumamod/physics/` ; `MO/` = `create-motorsport/src/main/java/com/createmotorsport/` ;
- `AK/` = `absolute-kinematics/src/main/java/com/rcx/absolutekinematics/blockentity/` ;
- `PT/` = `createpowertrain/src/main/java/com/mikoalopex/createpowertrain/`.

`[S1]`… renvoie aux sources du réel, en fin de note. Un tic = 0,05 s. « Chez nous » : `engin.rs` est dans `science/src/` ;
`corps.rs`, `sol.rs`, `flot.rs`, `coque.rs` et `casse.rs` sont dans `science/src/engin/`. Notes sœurs : `transports-monde.md`
(rail A1–A13, route B1–B8, câbles C1–C8) et `create-mecanique.md` (M1–M59). Ce qui y est traité n'est pas refait ici.

### Ce que nos engins savent déjà faire

| Savoir | Où chez nous | Face aux mods |
|---|---|---|
| Masse, centre, inertie, case par case | `engin.rs` `peser`, `corps.rs` `placer` | mieux : vraies densités, cases de 6,25 cm au lieu de 1 m |
| Pivots, arbres, engrenages, courroies, freins | `corps.rs` `Membre`, `engin.rs` `petit_pas` | mieux : effort borné et réaction exacte |
| Roue, adhérence par sol, roulement, pneu souple | `sol.rs` `prise`, `appuis` | mieux qu'Offroad et Trackwork, moins bien que Kuruma (D2) |
| Aile, voile, empennage | `flot.rs` `Filet::tendre` | bien mieux : eux posent une force par bloc |
| Hélice avec son souffle | `flot.rs` `helice`, `Helice::tourner` | mieux : même Clockwork oublie le souffle aspiré (E3) |
| Coque ouverte, creux sec, eau par-dessus bord, vagues, courant | `coque.rs` `lire`, `vivre`, `porter` | mieux : cases de 6,25 cm |
| Ballon à air chaud : panache, fuite, toile qui se gonfle | `coque.rs` `vivre` | mieux que tous (E4) |
| Effet gyroscopique vrai (toupie, volant) | `corps.rs` `accelere` | égal à Sable ; les autres trichent (E7) |
| Casse sous l'effort, morceaux qui gardent leur élan | `casse.rs` `ceder`, `trier` | mieux : seul Deep Seas calcule un effort, celui de l'eau (F3) |
| Marcher sur un pont qui bouge | `client/src/engins.rs` `porter` | presque égal : ni cap ni élan rendus, rien pour les bêtes (B2) |
| Poids des gens à leur vraie place | `server/src/engins.rs` `avancer_engin` (80 kg) | mieux : Sable Beyond le rapproche du centre |
| Un arrêt brutal blesse ceux qu'il porte | `avancer_engin` (au-dessus de 6 m/s d'écart) | rare chez eux : Ragdolls seulement |
| Soufflerie, vent mesuré bloc par bloc | `engin.rs` `soufflerie_par_bloc` | les nombres y sont, pas encore les flèches (G6) |
| Dormir quand rien ne bouge ; reprendre après un nombre perdu | `avancer_engin` | égal |

### Ce qui leur manque, et qui l'a le mieux résolu

| Manque | Le meilleur maître | Ici | Lot déjà prévu |
|---|---|---|---|
| Deux engins qui se heurtent ou se posent l'un sur l'autre | Sable | B1 | **aucun** |
| Une liaison entre deux engins : attelage, remorque, quai, pince | Motorsport, Gadgets & Gizmos | C5, C8, C9 | RN55 (attelage seul) |
| La corde à longueur, le treuil, l'ancre, la crosse, la caténaire | Sable, Clockwork | C10 à C12 | RN44 |
| Le ressort, l'amortisseur, la suspension | Bits 'n' Tracks, Kuruma | C4, D1 | RN41 (ressort seul) |
| Dans le châssis : rotule, glissière, verrou d'une charnière | Absolute Kinematics, Clockwork | C1 à C3 | **aucun** |
| Le pneu qui glisse un peu avant de lâcher | Kuruma | D2 | **aucun** |
| La chenille et son virage | Bits 'n' Tracks | D3, D4 | **aucun** |
| Bielles et parallélogrammes (boucles de pivots), pattes | aucun lisible | D5, C2 | **aucun** |
| L'arbre qui joint deux engins (cardan) | personne ne le fait bien | C7 | **aucun** |
| Le gaz léger enfermé (hydrogène, hélium) | Clockwork | E5 | **aucun** |
| La brèche sous l'eau, l'air pris au piège, le ballast | Deep Seas | F2, F4 | **aucun** |
| La coque écrasée par la profondeur | Deep Seas | F3 | **aucun** |
| L'explosion qui pousse un engin | Valkyrien Skies, Explosion Physics | B5 | **aucun** |
| Le vent en rafales, l'abri d'une colline | AeroWeather, Deep Seas | E9 | **aucun** |
| Bêtes et objets à bord ; coffres et machines qui marchent à bord | Valkyrien Skies, Sable | A6, B2 | RN40 (coffre seul) |
| Recoller deux engins | Simulated | A4 | **aucun** |
| Instruments de bord, pilote automatique, route enregistrée | Avionics, Gadgets & Gizmos | G2 à G5 | RP51 (baromètre), RP54 (sonar) |
| Le câblage gardé avec le plan | Drive-By-Sable | G1, G7 | **aucun** |
| À l'atelier : pont élévateur, schéma des forces | Lift n' Load, Simulated | C13, G6 | **aucun** |
| Plus de 1 200 blocs ; un engin loin de tous | Sable, Valkyrien Skies | A1, H1, H3 | RT33, RT35 |

**Par où commencer.** Cinq lignes de plus dans le solveur ouvrent une vingtaine de mécanismes :
1. « ces deux points restent ensemble » : rotule, bielles, parallélogramme, attelage, cardan (C2, C5, C7, D5) ;
2. « cette longueur ne dépasse pas L » : corde, treuil, palan, amarre, ancre, parachute (C9 à C12, E8) ;
3. une ligne molle entre deux parties : ressort, amortisseur, suspension, gyroscope de bord (C4, D1, E7) ;
4. le contact entre deux engins, et le calcul par îles qui va avec (B1, H1) : heurter, se poser, pincer, rouler sur un pont ;
5. la glissière : vérin, pont élévateur, pont roulant (C3, C13).

Puis, hors du solveur : la brèche et l'air pris au piège (F2 à F4), le gaz léger (E5), le cap et l'élan des gens à bord (B2).

## 1. Mods lus

Téléchargements : Modrinth, le 01/01/2027 (« CF » = CurseForge). « oui » = classes principales lues ; « réglages » = configuration et données seules.

| Mod | Dépôt ou version | Licence | Téléch. | Ce qu'il apporte | Lu ? |
|---|---|---|---|---|---|
| Sable | `ryanhcode/sable` 3.0.0-alpha.1 | PolyForm Shield | 7,4 M | le moteur : corps de blocs, contacts, corde | oui |
| Aeronautics, Simulated, Offroad | `Simulated-Project` 1.3.3 | à eux | 10,5 M | ballon, hélice, joints, quai, roue | oui |
| Valkyrien Skies 2 | `Valkyrien-Skies-2` 2.4.12 | LGPL-3 | 6,4 M | vraies densités, gens à bord | oui ; **noyau fermé** |
| Eureka | Minecraft 1.20.1 | Apache-2 | 3,0 M | navire à barre (contre-exemple) | oui |
| Clockwork | 0.5.7 | Apache-2 | 2,3 M | pales, gaz, roulements, glissière | oui |
| Trackwork | 1.2.4 | MIT | 703 k | chenille, roue, jambe de train | oui |
| Bits 'n' Tracks CE | 3.2.1 | GPL-3 | 50 k | **la meilleure chenille** | oui |
| Kuruma | 2.4.1 | GPL-3 | 8 k | **le meilleur pneu** | oui |
| Create: Motorsport | 1.0.1 | GPL-3 | 0,8 k | remorque, moto, pneu de course | oui |
| Deep Seas et High Seas | 3.4.9 | tous droits réservés | 758 k | **l'eau dans la coque**, la pression | oui |
| Gadgets & Gizmos | 2.2.3 | tous droits réservés | 343 k | répartiteur de poussée, attelage | oui, pilote en partie |
| Propulsion: Simulated | 2.2 | GPL-3, images NC | 1,3 M | traînée des blocs, Mach, g | oui |
| Create: Propulsion | 0.4.1 | MIT | 218 k | hélice, ballon, capteur de choc | oui |
| Control Craft | 2.25.6 | tous droits réservés | 465 k | servos, circuits de commande | oui |
| Create: Avionics | 0.8.3 | MIT | 137 k | instruments en vraies unités | oui |
| Drive-By-Sable | r2.1.5 | MIT | 95 k | câbles de commande | oui |
| Lift n' Load | 1.1.prev.b | MIT (code) | 72 k | pont élévateur, vérin | oui |
| Physics Gantry | 1.2.1 | MIT | 294 k | pont roulant | oui |
| Absolute Kinematics | 1.0.1 | MIT | 273 k (CF) | charnière, rotule | oui |
| Transmission & Linkage | 0.2.9 | CC-BY-NC | 616 k | bielle-vérin, cardan | oui |
| Create: Powertrain | 0.3.2 | tous droits réservés | 57 | **poulie où la corde glisse**, vérin | oui |
| Create: Towed | 1.3.0 | MIT | 58 k | la bête sent le poids | oui |
| Climbable Ropes | 2.2.3 | MIT | 426 k | grimper à une corde | oui |
| Throwable Rope Connector | 0.5.1 | MIT | 219 k | lancer une amarre | oui |
| CBC: Equally Opposite | 0.1.3 | MIT | 89 k | recul en kg·m/s | oui |
| Valkyrien Sails | 0.3.2 | LGPL-3 | 263 k | voile, quille | oui |
| Sable Beyond | 0.5.0 | MIT | 705 k | courant, poids des gens | oui |
| SableImpact | — | MIT | 0,9 k | le choc creuse le sol | oui |
| Parachute | 1.1.5 | MIT | 33 k | parachute | oui |
| Loconautics, Train Physics Reloaded | 0.1.6, 0.2.0 | MIT, GPL-2 | 109 k, 3 k | rail, déraillement | réglages, oui |
| Escalated, Hypertubes | 1.3.2, 0.6.1 | MIT, Apache-2 | 1,2 M, 1,4 M | escalier mécanique, tube | oui |
| Jetpack, Ornithopter Glider | —, 1.2.1 | à lui, MIT | 4,5 M, 85 k | vol personnel | réglages, oui |
| Big Cannons | 5.11.7 | à lui | 8,8 M | matières et rupture du tube | réglages |
| Radars, Missiles | 5.0, 1.0.3 | sources visibles, GPL-3 | 2,0 M, 253 k | balayage ; courbe tracée | oui, en partie |
| Wind Tunnel, AeroWeather | 1.2.0, 1.6.4 | MIT | 59 k, 4 k | soufflerie, vent | réglages |
| Automated Logistics | 0.7.0 | MIT | 135 k | route enregistrée | réglages |
| Schematic Compute, Tweaked Controllers | 1.3.0, — | MIT | 251 k, 1,5 M | calcul, manette | réglages |
| Sable Cleanup, Weighted, Copycats | 0.4.0, —, 1.3.2 | MIT, libre, GPL-3 | 128 k, 68 k, 102 k | nettoyage, poids | réglages, oui |
| Create Springs, Ropeways | 1.1.2, 1.1.0 | MIT | 72 k, 0,2 k | ressort remonté, télécabine | réglages |
| Stabilized, VSplit | 1.0.2, 0.4.0 | réservés, GPL-3 | 37 k, 11 k | nacelle de niveau, débris | en partie |

Ouverts aussi, pour un seul point chacun : Sable Floaters, Big Tires, Sticky Wheels, Valkyrien Icebreakers, Ragdolls, Wear & Tear, Kontraption,
VStuff, Clockwork Additions (noms de classes seulement), Pipes 'n' Physics.

**Code fermé : seule la description publique a été lue.** Aucun nombre de ces mods n'est vérifié.

| Mod | Téléch. | Ce que dit sa page |
|---|---|---|
| Interactive | 1,1 M | les machines de Create deviennent des corps ; on construit dessus ; un train qui déraille garde son élan |
| Aeroworks | 956 k | un volant gyroscopique redresse l'engin selon son régime ; manche à balai |
| Big Cannons: Advanced Technologies | 860 k | frein de bouche, évacuateur de fumée |
| Coasters Simulated | 591 k | montagnes russes : chariots libres sur rail, sauts, « rivets » entre corps |
| Drive-By-Wire (Sable, et VS2) | 496 k, 48 k | des câbles à la place de la radio |
| Tracks+ | 337 k | chenille à grand débattement, tirée de Create: Tracks |
| AeroEngine | 294 k | réacteur en modules : soufflante, compresseur, foyer, tuyère ; écran de casque |
| Portable Engine Liquid Fuel | 272 k | carburants liquides décrits en données |
| Flight Control | 268 k | ordinateur de vol qui répartit la poussée ; image de l'engin en relief |
| Lift Patch | 220 k | portance et traînée en v² à la place du linéaire de Sable |
| Synaxis | 215 k | circuits de commande au rythme du moteur physique, Lua |
| Gyroscope Stabilizers | 200 k | gyroscope contre le roulis, selon le régime |
| Hangars | 143 k | hangars trouvés dans le monde : hors sujet |
| Linear Bearing | 128 k | glissière ; rotation transmise « par aimant » |

**Seulement sur CurseForge, page non lisible par un programme** (liste `suite_curse_reste.tsv`, 524 mods au-dessus de 10 000, lus par leur résumé) :
Little Contraptions 14,2 M (machine sur une barque), Mopeds 1,5 M, **Let it Walk** 419 k (pattes), Simulated Jet Engines 391 k, Simulated Missiles
326 k, Octo Arms 164 k, Compact Gearbox 139 k, **Cardan Shafts** 102 k, Aerodynamics for Blocks 72 k, **Explosion Physics** 62 k, Spring Loaded 46 k,
Turbolifts 30 k, VS Rotanator 30 k, High Skies 28 k (hydrogène par électrolyse), Aeronautic Aviation 27 k (cadrans), Crush Depth 20 k, Petropower
19 k (plein par tuyau), **Sable Waves** 18 k (houle), **Engine Engineer** 16 k (moteur pièce par pièce), **Sable Trees** 16 k, Landing Legs 13 k,
Screw It 12 k (vis et clous). Creating Space (1,7 M) est dans la note `espace.md`.

## 2. Mécanismes

Sans ligne « À construire », il n'y a rien à bâtir. Sans ligne « Écart », le mod n'a pas de nombre à comparer. « Aucun lot » : rien n'est prévu chez
nous.

### A. Du tas de blocs au corps

<a id="a1"></a>

#### A1. Assembler : des blocs posés deviennent un engin

— Simulated et Sable, Valkyrien Skies, Interactive, Powertrain.

- **Dans notre plan** : [MO02](01-mecanique.md#mo02), [RT35](../plan-realisme-astral/02-socle.md).
- Le mod : on part d'un bloc et on suit les voisins par les faces et les arêtes, pas par les coins (`S/api/SubLevelAssemblyHelper.java:191-277`),
  jusqu'à 128 000 blocs (`SIM/config/server/blocks/SimAssembly.java:7`) ; 32 768 pour Eureka (`EU/EurekaConfig.kt:201`). Les blocs sont recopiés dans
  une parcelle réservée, loin dans le même monde ; le corps n'est qu'une pose au-dessus (`SubLevelAssemblyHelper.java:327`).
- Le bon ordre (`VS/assembly/ShipAssembler.kt:243-340`) : figer l'affichage chez les joueurs, boucher la place, copier, puis libérer quand tout est
  prêt. Sans cela on voit un trou, et l'eau s'y engouffre.
- Réalité : un engin tient par ses soudures, ses boulons, ses chevilles ; ce qui n'est pas lié reste par terre.
- Écart : chez nous 1 200 blocs au plus (`GRAND`). Une coque de 30 m sur 8 m sur 4 m, en cases de 1 m, en prend déjà près de 800.
- Verdict : **reprendre** l'ordre des opérations ; garder notre règle (ce qui est lié part, pas ce qui est « collé »).
- Chez nous : existe, `server/src/engins.rs` `detacher`. À faire : relever le plafond quand RT35 aura donné sa part de calcul aux engins.

<a id="a2"></a>

#### A2. Peser : masse, centre, inertie

— tous ; Simulated Copycats et Sable: Weighted règlent le poids à la main.

- **Dans notre plan** : rien, voir le verdict.
- Le mod : Sable donne **1 à tout bloc**, ou 0,25, 0,5, 2, 4 par étiquette. Somme par axes parallèles, corrigée en une opération à chaque bloc posé ou
  ôté (`S/api/physics/mass/MassTracker.java:98-243`). Valkyrien Skies a 1 456 vraies densités : pierre 2 500, fer 7 850, planches 500 kg/m³
  (`data/valkyrienskies/vs_mass/`), avec deux fautes : netherite 89 680, laine 500.
- Réalité : m = Σρ·V ; I = Σ(Iᵢ + mᵢ·d²). Entre les planches et l'or, le rapport est de 39.
- Écart : chez Sable, le rapport est de 16 au plus, et presque tout vaut 1. Un bloc y flotte sous 0,95 (`R/buoyancy.rs:189`) : la pierre coule à
  peine.
- Verdict : **écarter** les poids choisis ; **reprendre** la correction en une opération au lieu de tout repeser.
- Chez nous : existe en mieux, `engin.rs` `peser` et `refaire` (qui repèse tout à chaque changement).

<a id="a3"></a>

#### A3. Se couper en deux sans perdre son élan

— Sable, Valkyrien Skies (option), VSplit.

- **Dans notre plan** : rien, voir le verdict.
- Le mod : Sable tient à jour la distance de chaque bloc à une racine ; un bloc ôté efface les distances derrière lui, puis on les refait ; ce qui ne
  se refait pas devient un corps neuf (`S/sublevel/plot/heat/SubLevelHeatMapManager.java:38-245`), 200 pas par tic (`S/SableConfig.java:32`). Le plus
  gros morceau garde l'identité. Le neuf reçoit v + ω×r (`SubLevelAssemblyHelper.java:158-179`) et un passé fabriqué pour l'affichage (H2).
- L'erreur : Valkyrien Skies ne donne au morceau que la vitesse du **centre** (`VS/assembly/ShipAssembler.kt:162-171`).
- Réalité : la quantité de mouvement et le moment cinétique se gardent.
- Écart : à 10 m du centre d'un navire qui tourne à 0,5 rad/s, l'erreur est de 5 m/s.
- Verdict : **reprendre** la distance à la racine, qui évite de tout reparcourir ; VSplit laisse un bois sans attache pourrir par étapes.
- Chez nous : existe, `casse.rs` `lots` et `trier` : le plus lourd garde l'identité, chaque lot garde place, élan et rotors. À ajouter : le passé
  fabriqué à l'écran.

<a id="a4"></a>

#### A4. Recoller : deux engins n'en font plus qu'un

— Simulated (colle de fusion), Coasters (« rivets », code fermé).

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [MO09](01-mecanique.md#mo09).
- Le mod : deux points de colle à moins de 4 m (`SimAssembly.java:9`). Une liaison fixe glisse en 10 tics de la pose réelle vers le quart de tour le
  plus proche, puis le plus léger est versé dans le plus lourd (`SIM/content/blocks/merging_glue/MergingGlueBlockEntity.java:36-37`, `:68-98`,
  `:128-180`).
- Réalité : on présente, on bride, on soude ou on boulonne ; l'élan total se partage : v = (m₁v₁ + m₂v₂)/(m₁ + m₂).
- Écart : la colle agit à 4 m sans rien toucher.
- Verdict : **refaire selon la loi** : il faut amener les deux pièces au contact (pince, treuil, C8 et C10), puis souder ou boulonner.
- Chez nous : manque. `trier` sait couper ; l'inverse n'existe pas.
- À construire : deux brides d'acier 200 × 200 × 20 mm (6,3 kg chacune) et quatre boulons M20 de 80 mm (0,35 kg pièce).

<a id="a5"></a>

#### A5. Reposer l'engin dans la grille du monde

— Simulated.

- **Dans notre plan** : rien, voir le verdict.
- Le mod : un servo tire l'engin vers le quart de tour le plus proche et le centre de case le plus proche ; prêt quand l'écart reste sous 0,2 m plus
  de 5 tics (`SIM/content/blocks/physics_assembler/PhysicsAssemblerBlockEntity.java:145-351`). Refus : plus de 4°, 5 m/s ou en plein vol
  (`SimAssembly.java:11-14`).
- Réalité : rien ne tire un engin en place ; on le cale.
- Écart : chez nous, moins de 0,5 m/s, 0,3 rad/s, et 0,35 rad (20°) de penche : il saute donc de 20° d'un coup.
- Verdict : **reprendre** le glissement en douceur (5 à 10 tics) pour l'écran, **écarter** la force.
- Chez nous : existe, `server/src/engins.rs` `reposer`.
- À construire : quatre cales de sapin 300 × 100 × 100 mm (1,5 kg chacune).

<a id="a6"></a>

#### A6. Coffres et machines qui continuent de marcher à bord

— Sable, Valkyrien Skies (tout bloc vit dans la parcelle) ; Automated Logistics, Little

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [RN40](../plan-realisme-astral/04-machines.md).
Contraptions.
- Le mod : les blocs restent de vrais blocs du monde, à une autre adresse : coffre, four et tapis marchent sans code neuf ; seul ce qui regarde autour
  de soi (vent, pluie, lumière) passe par la pose. Prix payé : des milliers de morceaux de monde ouverts ; Sable range l'engin sans joueur (H3).
- Réalité : une marchandise arrimée pèse et déplace le centre ; mal arrimée, elle glisse.
- Écart : le contenu d'un coffre ne pèse nulle part. Seul Sable Beyond pèse l'eau des cuves, 1 par seau, et en option
  (`config/DynamicMassConfig.java:9-12`).
- Verdict : **refaire selon la loi** : le contenu compte en kilos, à sa place.
- Chez nous : en partie. `embarque` ne laisse partir que batterie, panneau, levier et bouton. Lot **RN40** pour le coffre pesé.
- À construire : taquets et sangles : anneau d'acier de 12 mm (0,2 kg) ; sangle de chanvre de 5 m (1 kg).

### B. Se toucher

<a id="b1"></a>

#### B1. Un engin contre le sol, et un engin contre un autre

C'est le premier manque. — Sable (code lisible) ; Valkyrien Skies (noyau fermé).

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30).
- Le mod : un seul algorithme pour les deux (`R/algo.rs:17-146`). Le corps est un arbre de cubes qui se divise en huit. On descend étage par étage ;
  chaque nœud est une boule (moitié de la taille × √3) que l'on teste contre l'arbre de l'autre. Le **plus petit** corps est parcouru contre le plus
  gros (`R/dispatcher.rs:204-219`). En bas, on garde les seules paires **coin contre tout** et **arête contre arête** (`:733-742`).
- Le détail qui change tout : un contact dont la normale entre dans un bloc voisin plein est jeté (`:753-802`). Sinon les joints entre deux blocs d'un
  même mur accrochent l'engin qui glisse. Chaque bloc sait donc s'il est dedans, en face, en arête ou en coin
  (`S/physics/chunk/VoxelNeighborhoodState.java:91-140`).
- Solveur : 18 tours, 2 sous-pas par tic, ressort de contact à 40 Hz (`S/physics/config/PhysicsConfigData.java`).
- Réalité : action = réaction ; l'impulsion arrête l'approche, puis le frottement ≤ µN. Deux barques de 500 kg qui se rencontrent, 2 m/s chacune :
  1 kJ à dissiper par barque ; en 5 cm de bois écrasé, cela fait 20 kN.
- Écart : chez nous, elles se traversent.
- Verdict : **reprendre** l'algorithme avec notre solveur.
- Chez nous : manque. Nos contacts sont les **coins** de l'engin dans les boîtes du monde (`sol.rs` `appuis`, `Alentour::boites`), droites et
  immobiles. Il faut : coins de A dans les pièces de B, coins de B dans celles de A, puis arête contre arête ; et une ligne de contact qui porte les
  **deux** engins, résolus ensemble, sinon ils tremblent. Aucun lot prévu.
- À construire : rien ; puis des défenses : un tube de caoutchouc de 200 mm, paroi de 50 mm, long de 600 mm (16 kg).

<a id="b2"></a>

#### B2. Marcher, sauter et tenir debout à bord

— Sable (le client décide), Valkyrien Skies (gens **et** bêtes).

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30).
- Le mod : la personne est déplacée de la pose d'avant à la pose d'après ; son cap tourne avec le pont (`VS/util/EntityDragger.kt:72-104`) ; en
  quittant le bord, elle garde l'élan du pont (`:164-169`) ; sa place est envoyée **dans le repère du navire** (`:179-245`), ce qui ôte tout
  tremblement ; un joueur qui se reconnecte revient à bord. Sable : 8 sous-pas chez le joueur, sol si < 40°
  (`S/sublevel/entity_collision/SubLevelEntityCollision.java:118-283`).
- L'erreur avouée (`:113-114`) : le déplacement porté ne regarde pas les murs, et pousse les gens dans un bloc.
- Réalité : on garde sa vitesse en quittant le pont (Galilée) ; on tient sur un pont penché tant que tan(pente) ≤ µ : µ = 0,4 donne 22°.
- Écart : chez nous, qui saute sur un pont à 5 m/s retombe 2,5 m en arrière, une demi-seconde plus tard.
- Verdict : **reprendre** les quatre points : cap, élan rendu, place dans le repère de l'engin, bêtes et objets portés.
- Chez nous : en partie. `client/src/engins.rs` `porter` et `marcher_sur_les_engins` tiennent debout et montent une marche ; la vitesse et le cap ne
  sont pas touchés ; `server/src/mobs.rs` ignore les engins. Aucun lot.
- À construire : garde-corps (tube d'acier 40 × 3 mm, 2,7 kg/m, à 1,1 m de haut).

<a id="b3"></a>

#### B3. Le poids des gens

— Sable Beyond.

- **Dans notre plan** : rien, voir le verdict.
- Le mod : le poids est posé aux pieds, puis ramené de 15 à 65 % vers le centre, d'autant plus que l'on est près du bord
  (`…/event/EntityMassOnSublevelListener.java:28-106`) ; éteint d'origine.
- Réalité : 80 kg à 0,5 m de l'axe d'une barque font un couple de 390 N·m, toujours dans le même sens.
- Verdict : **écarter** la triche. Chez nous : existe et juste, `avancer_engin` (80 kg, à la vraie place, debout ou assis).
- Écart : 0 chez nous. Reste à compter le **sac** (35 kg) et les bêtes.

<a id="b4"></a>

#### B4. Le choc qui casse et qui creuse

— Sable (blocs fragiles), SableImpact, Create: Propulsion (capteur de choc).

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [RM38](../plan-realisme-astral/07-monde.md).
- Le mod : un bloc fragile casse au-dessus de 4 m/s (`S/physics/callback/FragileBlockCallback.java:23`). SableImpact : chaque bloc coûte 500 J par
  point de résistance, pris sur ½mv² ; un seul élan par engin et par tic, 30 éclats au plus (`sableimpact/…/KineticImpactCallback.java:66-183`).
- Réalité : l'énergie va d'abord dans ce qui cède : ½mv² = énergie d'écrasement × masse écrasée. 4 m/s, c'est une chute de 0,8 m.
- Écart : SableImpact compte juste l'énergie, avec des résistances de jeu.
- Verdict : **reprendre** les bornes (un élan par tic, éclats comptés) ; la loi est déjà la nôtre.
- Chez nous : existe pour l'engin (`casse.rs` `ecrasement`, `ceder`) ; manque pour ce qu'il heurte : un mur de torchis ne cède pas.

<a id="b5"></a>

#### B5. L'explosion qui pousse

— Valkyrien Skies, Explosion Physics (code fermé), Trackwork (chenille arrachée, en option).

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30).
- Le mod : Valkyrien Skies lance un rayon du centre vers chaque case alentour (729 pour une TNT) ; chaque rayon qui touche l'engin pousse ce bloc-là
  de 500 000 N, le long du rayon (`…/mixin/feature/explosions/MixinExplosion.java:66-118`). Un mur protège donc, et une grande face reçoit plus.
- Réalité : la poussée est une pression × surface vue × durée, qui dépend de la distance divisée par la racine cubique de l'énergie : huit fois plus
  d'énergie porte deux fois plus loin. Un kilo de TNT vaut par convention 4,18 MJ [S1].
- Écart : sa baisse avec la distance, max(0,5 ; 1 − R/d), vaut **toujours** 0,5 dans la zone : on est poussé autant à 7 m qu'à 1 m.
- Verdict : **reprendre** les rayons (l'ombre des murs), **refaire** la force : impulsion × aire de chaque face vue ; la casse suit par `ceder`.
- Chez nous : manque. `server/src/mobs.rs` `explode` ne connaît pas les engins ; `tempete.rs` `souffler` non plus. Aucun lot.

### C. Les liaisons

**La règle commune, apprise des erreurs des mods.** Une liaison est une ligne de `Corps::resoudre`, pas une force ajoutée à côté. Un ressort est une
ligne **molle** : notre pneu l'emploie déjà (`petit_pas`, `mou = 1/(h(c + hk))`), et Bits 'n' Tracks a exactement la même formule. Une ligne peut
toucher deux engins : chacun reçoit l'impulsion opposée. Ce que les mods ont payé pour apprendre :
- raideur et amortissement se règlent sur la masse vue par la liaison, **tout le groupe accroché compris**
  (`CW/content/forces/contraption/BearingDriveSupport.kt:39-64`), sinon le servo est mou ou tremble ;
- une glissière ou une charnière à l'arrêt devient une liaison **fixe** (`CW/content/contraptions/phys/linear/PhysicalLinearBlockEntity.kt:179-194`,
  et Lift n' Load) : plus rien ne dérive ;
- le contact entre les deux corps d'une même charnière se coupe (`AK/HingeBlockEntity.java:306`), sauf pour une remorque (C5) ;
- la liaison retient les deux identifiants, charge les deux corps ensemble, et se refait après une sauvegarde (`AK/BaseJointBlockEntity.java:281-314`,
  `:544-552`) ;
- les points d'attache se recalculent quand le centre de masse bouge (`R/joints.rs:50-104`).

<a id="c1"></a>

#### C1. La charnière, et la charnière motorisée

— Simulated (roulement pivotant), Clockwork, Absolute Kinematics, Control Craft, Stabilized.

- **Dans notre plan** : [MO09](01-mecanique.md#mo09).
- Le mod : cinq mouvements bloqués, butées de ±90° (`AK/HingeBlockEntity.java:77`, `:406-411`). Servo : couple = inertie × (1 600 × écart −
  40 × vitesse), **sans plafond** (`:299-305`) ; Clockwork : 60 et 16, zone morte de 0,75°, plafond 100 000 N·m (`CW/ClockworkConfig.kt:146-164`).
  Control Craft laisse choisir si le porteur reçoit la réaction. Stabilized tient un plateau de niveau : il vise l'angle opposé au roulis du porteur.
- Réalité : une charnière ne tient pas d'angle. C'est un frein, un verrou, ou une vis sans fin et son moteur, qui tient, avec un couple borné.
- Écart : pour une flèche de 1 t (3 000 kg·m²) décalée de 0,1 rad, le mod donne 480 kN·m sans rien consommer.
- Verdict : **écarter** le servo gratuit ; **refaire selon la loi** : couple d'un moteur réel, réaction toujours rendue.
- Chez nous : existe. Un pivot porte autant de pièces qu'on veut, et ses butées se lisent **dans la forme** (`science/src/machine.rs` `course`), ce
  qu'aucun mod ne fait. Manque le verrou que l'on met à la main.
- À construire : deux charnons et un axe d'acier de 50 × 400 mm (6,2 kg), deux bagues de bronze, une goupille de 12 mm.

<a id="c2"></a>

#### C2. La rotule

— Absolute Kinematics, Powertrain, Motorsport.

- **Dans notre plan** : [MO09](01-mecanique.md#mo09).
- Le mod : trois translations bloquées, butées de ±90° (`AK/BallJointBlockEntity.java:75`, `:372-378`), frottement 0,3. Pour la bloquer on **ajoute**
  une liaison fixe prise sur l'angle du moment (`:176-196`). Le servo à trois axes est en commentaire : l'auteur y a renoncé.
- Réalité : une boule dans sa coupelle tourne dans tous les sens, mais sa tige bute vite sur la coupelle ; elle transmet la force, pas le couple.
- Écart : ±90° demanderait une boule sans tige.
- Verdict : **reprendre** les trois lignes de translation ; butées lues dans la forme, comme pour la charnière.
- Chez nous : manque. `Liaison` n'a que `Soudee`, `Pivot` et `Libre` ; un `Membre` ne tourne qu'autour d'un axe. Aucun lot.
- À construire : boule d'acier de 50 mm (0,5 kg) sur une tige de 22 mm, coupelle d'acier fermée par une bride (2 kg).

<a id="c3"></a>

#### C3. La glissière, le vérin, le pont roulant

— Clockwork, Lift n' Load (16 m), Physics Gantry, Transmission & Linkage (bielle de 2 à 15 m),

- **Dans notre plan** : [MO09](01-mecanique.md#mo09), [RN44](../plan-realisme-astral/04-machines.md).
Powertrain (vérin à tiroirs, 17 étages).
- Le mod : cinq mouvements bloqués, course bornée. Poussée = masse × (1 200 × écart − 50 × vitesse), plafonnée à 120 × masse
  (`PT/content/kinetics/hydraulic/HydraulicJoints.java`, `drive`). Le pont roulant n'a **aucun** plafond
  (`…/PhysicsGantryCarriageBlockEntity.java:875`). Il parcourt d'abord les liaisons pour savoir quel bout est tenu au sol : c'est l'autre qui bouge
  (`ConstraintGraph.java:38-64`).
- Réalité : F = p·A et v = Q/A. À 160 bar, un piston de 50 mm pousse 31 kN. Une tige de 30 mm longue de 1 m flambe à 81 kN.
- Écart : 120 × masse, c'est douze fois le poids de la charge, quelle qu'elle soit.
- Verdict : **refaire selon la loi** : le piston de nos fluides donne la force ; la glissière n'est qu'une liaison qui guide.
- Chez nous : en partie. `Coulisseau` (`science/src/fluides.rs`) fait glisser un piston **dans** une machine ; il ne relie pas deux parties du
  châssis. Une liaison « Glissière » dans `plan.rs` `Liaison` les ouvrirait toutes. RN44 (poussoir) en a besoin.
- À construire : tube d'acier de 60/50 mm long de 1 m (6,8 kg), tige de 30 mm (6,1 kg), piston de fonte (0,6 kg), deux têtes (3 kg), joints de cuir,
  2 L d'huile (1,7 kg) : 18 kg.

<a id="c4"></a>

#### C4. Le ressort et l'amortisseur

— Simulated (145 et 4,5), Clockwork, Lift n' Load (arbre-ressort), Create Springs (ressort que l'on remonte).

- **Dans notre plan** : [MO56](07-vehicules.md#mo56), [RN41](../plan-realisme-astral/04-machines.md).
- Le mod : force égale et opposée aux deux bouts ; l'amortissement est borné par une exponentielle, pour ne jamais inverser la vitesse
  (`SIM/content/blocks/spring/SpringBlockEntity.java:162-356`). Clockwork : raideur 87,5 × masse, rupture à 7 200 m/s²
  (`CW/content/curiosities/spring/SpringJoints.kt:16-61`), donc selon l'accélération et non la force. Create Springs range le travail donné et le
  rend.
- Réalité : pour un ressort à boudin, k = G·d⁴/(8·n·D³). Fil de 12 mm, diamètre 120 mm, 6 spires : 19,8 kN/m, 2,5 kg.
- Écart : chez les mods la raideur grandit avec la masse portée : le même ressort tient une brouette et un navire.
- Verdict : **refaire selon la loi** : raideur lue dans la forme et la matière, énergie rendue, rupture à la limite élastique.
- Chez nous : manque (le mot « ressort » n'a pas de loi). Lot **RN41**, à étendre : un ressort **entre deux parties** de l'engin, et pas seulement sur
  un arbre. Le solveur est prêt (`mou`).
- À construire : ressort ci-dessus ; ou trois lames d'acier de 60 × 6 mm, la maîtresse de 1 m (5,9 kg, 21 kN/m).

<a id="c5"></a>

#### C5. L'attelage et la remorque

— Motorsport (le meilleur), Gadgets & Gizmos, Powertrain, Loconautics ; voir `transports-monde.md` A5 et B6.

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [MO38](05-rails-et-trains.md#mo38), [RN55](../plan-realisme-astral/04-machines.md).
- Le mod : trois translations bloquées et trois **butées** de rotation : sellette 175° de lacet, 20° de tangage, 8° de roulis ; boule 120, 40, 35°
  (`MO/trailer/TrailerConfig.java:7-30`). On n'attelle qu'à moins de 0,28 m, 20° et 0,75 m/s ; on ne dételle qu'à moins de 0,3 m/s **et si la remorque
  tient sur ses béquilles**. Rupture à 500 kN et 250 kN·m, en option. Les deux corps se réveillent ensemble, leurs contacts restent
  (`MO/trailer/SableCoupling.java:67-97`).
- Réalité : pivot de 50,8 ou 88,9 mm ; sellette courante : 152 kN et 20 t posées dessus [S31]. Effort de calcul : D = 0,6·g·T·R/(T + R − U), soit
  90 kN pour un tracteur de 18 t, une remorque de 34 t et 12 t d'appui.
- Écart : la rupture du mod est trois fois au-dessus d'une sellette réelle, et éteinte d'origine.
- Verdict : **reprendre** le modèle entier, rupture allumée et calculée sur la section du pivot.
- Chez nous : manque. Lot **RN55** (attelage de train) ; rien pour la route.
- À construire : crochet et anneau d'acier de 30 mm (4 kg la paire) pour la charrette ; timon de frêne 80 × 80 × 2 500 mm (11 kg) ; béquille.

<a id="c6"></a>

#### C6. La bête attelée sent le poids

— Create: Towed.

- **Dans notre plan** : [RV45](../plan-realisme-astral/06-vivant.md), [RN42](../plan-realisme-astral/04-machines.md).
- Le mod : au bout de la corde, le pas de la bête est **coupé** ; ce qu'elle voulait faire de plus devient sa traction
  (`create-towed/…/tow/ServerTowRope.java:149-248`), bornée par sa force et par son adhérence (`TowEntityProfile.java:13-63`). États : mou, marche,
  traîne, soulevé, coincé. Deux cordes par bête.
- Réalité : un cheval tire d'ordinaire un dixième de son poids, un cinquième au plus [S17] : 490 N pour 500 kg, soit 735 W à 1,5 m/s.
- Écart : l'effort demandé suit √masse : passer de 100 à 400 de masse ne coûte que 3 fois plus.
- Verdict : **reprendre** le pas coupé, avec la vraie force de roulement de `prise`.
- Chez nous : manque. `server/src/attelage.rs` ne transmet rien à la bête (dit dans `docs/plan-portage.md`). Lot **RV45**, puis RN42 (manège).
- À construire : collier de bois et cuir (8 kg), deux traits de chanvre de 20 mm (2 m, 0,6 kg pièce), palonnier de frêne.

<a id="c7"></a>

#### C7. L'arbre entre deux corps : le cardan

— Clockwork (10 m), Transmission & Linkage (laiton 5 m, andésite 15 m), Lift n' Load ; Cardan Shafts

- **Dans notre plan** : [MO04](01-mecanique.md#mo04), [MO30](04-lever-creuser-batir.md#mo30).
(fermé).
- Le mod : la vitesse de rotation passe d'un corps à l'autre à distance ; l'angle et le couple sont ignorés ; l'arbre casse quand on l'étire
  (`CW/content/kinetics/universal_shaft/UniversalShaftBlockEntity.kt:107-131`).
- Réalité : ω₂/ω₁ = cos β/(1 − sin²β·cos²θ). À 25°, la sortie varie de −9 à +10 % à chaque tour ; deux cardans en opposition l'annulent. Limite 45°,
  et plutôt 20 à 25° en service [S18]. Le couple passe, et sa réaction aussi.
- Écart : un arbre de 15 m sans masse ni réaction.
- Verdict : **refaire selon la loi** : deux pivots croisés et une coulisse. Avec C2 et C3, aucune loi de plus.
- Chez nous : manque ; les pivots croisés sont possibles **dans** un engin (un `Membre` porte un autre `Membre`), pas entre deux.
- À construire : deux fourches et un croisillon d'acier à tourillons de 16 mm (4 kg la paire), coulisse carrée de 30 mm graissée.

<a id="c8"></a>

#### C8. La pince et le patin qui tiennent une charge

— Gadgets & Gizmos (griffe), Clockwork (patin, pince géante).

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [MO26](03-deplacer-trier-commander.md#mo26).
- Le mod : la griffe attire (effort 140 au plus), et quand l'écart est sous 1/16 m et l'angle sous 30°, pose une liaison fixe
  (`GG/…/ClawBlockEntity.java:106-124`). Le patin colle sous 0,08 m, lâche à 0,14 m (`CW/content/curiosities/grippad/GripPadPhysics.kt:7-26`). La
  grosse pince lâche après 45 tics au-dessus de 1,2 fois sa force (`…/clampotron/ClampotronPower.kt:6-9`).
- Réalité : une pince tient par frottement : charge ≤ 2·µ·N. Une vis de 4 mm de pas serrée à 20 N·m pousse 9,4 kN (rendement 0,3).
- Écart : aucune pince réelle n'attire.
- Verdict : **refaire selon la loi** : mâchoires, vis ou vérin, contact et frottement. **Reprendre** la marge : serrer et lâcher à deux seuils.
- Chez nous : manque ; viendra seul de B1 (contact entre engins) et de C3.
- À construire : deux mâchoires d'acier garnies de caoutchouc, vis de 20 mm : 5 kg.

<a id="c9"></a>

#### C9. S'amarrer, accoster, le quai et le ponton

— Simulated (connecteur de quai), Gadgets & Gizmos, Automated Logistics, Little Contraptions.

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [MO59](07-vehicules.md#mo59).
- Le mod : deux connecteurs s'attirent à moins de 4 m, en 1/(1 + d)⁴ ; à moins de 0,5 m et 20°, une liaison fixe **dont la cible glisse** jusqu'à la
  pose exacte, puis les cuves, le courant et les signaux passent (`SIM/content/blocks/docking_connector/DockingConnectorPair.java:91-195`,
  `DockingConnectorBlockEntity.java:211-246`, `:380-384`). Une seule paire agit, la plus proche. Sans courant, tout lâche.
- Réalité : on lance une amarre, on la tourne au taquet, des défenses amortissent. 10 t à 0,3 m/s, c'est 450 J, soit 4,5 kN sur 10 cm de défense. Un
  élément de pont flottant militaire : 6,92 m, 6 350 kg, courant jusqu'à 3,05 m/s [S23].
- Écart : l'attraction à distance est de la magie.
- Verdict : **refaire selon la loi** : amarres (C10), défenses, et pour l'air ou l'espace un verrou à crochets. **Reprendre** : la cible qui glisse,
  la paire la plus proche, et le fait que les fluides et le courant passent par une vraie prise que l'on branche.
- Chez nous : manque. Un **ponton** se construit déjà (il flotte, on marche dessus) ; il manque la corde qui le tient et le contact du bateau.
- À construire : ponton de 6 × 2,4 m : 12 fûts d'acier de 200 L (216 kg), 4 longerons de sapin 100 × 200 mm (216 kg), platelage de 50 mm (324 kg) :
  756 kg à vide, 1,6 t de charge ; quatre taquets de fonte (2 kg pièce).

<a id="c10"></a>

#### C10. La corde, le treuil, la poulie et le palan

Le deuxième manque. — Sable et Simulated, Clockwork, VStuff, Deep Seas (câble d'acier),

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [RN44](../plan-realisme-astral/04-machines.md).
Powertrain (poulie), Throwable Rope Connector, Climbable Ropes.
- Le mod : la corde est un chapelet de points de 0,35, liés à 1 m **au plus** (`R/rope.rs:20-21`, `:195-245`). Le treuil change la longueur du
  **premier** maillon, puis ajoute ou retire un point (`:322-402`) ; il cesse d'enrouler quand la corde est tendue de plus de 25 %, et s'arrête à 40 m
  (`SIM/…/rope_winch/RopeWinchBlockEntity.java:92-169`). Il n'a pas de charge de rupture.
- La poulie de Powertrain : deux brins se partagent **une longueur totale** ; la longueur passe du brin mou au brin tendu, avec un seuil de frottement
  (`PT/content/blocks/rope_latch/RopeSlideState.java`).
- Réalité : la tension est la même d'un bout à l'autre, au frottement près : T₂ ≤ T₁·e^(µθ). Un câble de 10 mm casse à 58 kN et pèse 0,36 kg/m ;
  16 mm : 150 kN et 0,92 kg/m [S3]. Un treuil de 5,4 t : 4,3 kW, 1,7 m/min en charge [S34].
- Écart : le treuil du mod enroule à 9,8 m/s, 350 fois plus vite, sous n'importe quelle charge.
- Verdict : **refaire selon la loi**, plus simplement : une corde tendue = **une seule ligne** : somme des brins ≤ longueur. Le même λ agit sur chaque
  brin, et le palan divise l'effort tout seul. Les points ne servent qu'à dessiner le mou. Rupture quand λ/h dépasse la charge.
- Chez nous : en partie. La corde d'une nacelle est une pièce **droite** qui casse si on la tire trop ; elle n'a ni mou, ni longueur qui change, ni
  poulie. `Mouvement::pousses` prévoit « une épaule, une corde », mais comme une force sans retour. Lot **RN44**.
- À construire : tambour d'acier de 200 × 300 mm (15 kg), deux joues (15 kg), arbre de 40 mm (5 kg), manivelle de 350 mm, roues 1:10, cliquet, 40 m de
  câble de 10 mm (14 kg) : 70 kg. À 200 N de main, il tire 5,7 kN, soit 580 kg.

<a id="c11"></a>

#### C11. L'ancre

— Deep Seas, Eureka, Control Craft.

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [MO59](07-vehicules.md#mo59).
- Le mod : la masse de l'ancre passe de 20 à 2 000 quand elle touche le fond (`DS/highseas/…/AnchorBlockEntity.java:77-184`) ; Eureka fige le navire
  (`EU/ship/EurekaShipControl.kt:225-233`).
- Réalité : une ancre tient par le fond. Champignon : deux fois son poids, dix une fois enfoui ; les modernes, jusqu'à 40. Il faut 5 à 10 fois la
  profondeur de câble, pour tirer à plat ; à 5 fois, 80 % de la tenue de 10 fois [S6].
- Écart : multiplier par 100, c'est mieux que toute ancre, sur la roche comme sur la vase.
- Verdict : **refaire selon la loi** : tenue = k(sol) × poids, tant que la ligne arrive à plat ; au-delà, elle laboure.
- Chez nous : manque ; demande C10. Les sols sont déjà connus (`sol.rs` `Sol`).
- À construire : verge de fer de 25 × 800 mm (3,1 kg), deux pattes de 250 × 180 × 8 mm (2,8 kg chacune), jas (1,7 kg), 10 m de chaîne de 8 mm (14 kg).

<a id="c12"></a>

#### C12. La crosse d'appontage

— Deep Seas.

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [MO63](07-vehicules.md#mo63).
- Le mod : la crosse attrape un câble à 2 m ; ressort 100 et frein 16 par unité de masse, 3 m de course (`DS/…/ArrestingHookBlockEntity.java:37-126`).
- Réalité : 23 t à 240 km/h arrêtées en 105 m et 2 s [S5] : 50 MJ, 21 m/s² (2,2 g), 490 kN en moyenne.
- Écart : arrêter 20 m/s en 3 m, c'est 6,8 g.
- Verdict : **refaire selon la loi** : deux tambours freinés (C10) qui laissent filer le câble à effort constant.
- Chez nous : manque. À construire : deux tambours de C10 avec frein à sabots de fonte, câble de 16 mm, crosse d'acier (20 kg).

<a id="c13"></a>

#### C13. Le pont élévateur d'atelier

— Lift n' Load.

- **Dans notre plan** : [MO01](01-mecanique.md#mo01), [MO57](07-vehicules.md#mo57).
- Le mod : tient l'engin par une liaison fixe au monde, montée de 2/16 m par tic jusqu'à 8 m, tournée par crans de 22,5° ; **tous les corps liés sont
  verrouillés entre eux** pendant la levée (`lift-n-load/…/contraption_lift/DockingLiftBE.java:52-53`, `:715-783`). « Posé » quand l'écart reste sous
  1/64 m pendant 3 tics.
- Réalité : 4 t à 1,9 m en 55 s avec 2,2 kW [S19], soit 62 % de rendement.
- Écart : 2,5 m/s, 72 fois trop vite, pour n'importe quel poids.
- Verdict : **refaire selon la loi** ; **reprendre** le verrouillage : travailler sur une machine articulée qui ne bouge plus.
- Chez nous : manque. Il manque à l'atelier un moyen de travailler **sous** un engin monté. Aucun lot.
- À construire : deux colonnes d'acier en I de 160 mm, 2,6 m (41 kg chacune), quatre bras (14 kg chacun), deux vérins de C3, une traverse : 200 kg.

### D. Rouler, ramper, marcher

<a id="d1"></a>

#### D1. La suspension

Le troisième manque. — Offroad, Trackwork, Bits 'n' Tracks, Kuruma.

- **Dans notre plan** : [MO56](07-vehicules.md#mo56).
- Le mod : la roue n'est pas un corps, c'est un rayon vers le bas. Offroad : 3 rayons, course de 0,65 m, raideur 400 × la plus petite des deux : masse
  vue par la roue, ou réglage de 5 à 180 (`OFF/content/blocks/wheel_mount/WheelMountBlockEntity.java:150-160`). Kuruma : course de 0,30 m, amortisseur
  à 0,45 du critique, butée, barre antiroulis, essieu rigide résolu **sans masse**, car avec sa masse il faudrait un pas de 1 ms
  (`KU/CarPhysics.java:2563-2688`).
- Les leçons : toutes les roues se calculent sur le **même** état puis s'appliquent ensemble, et se résolvent en même temps
  (`BT/physics/BntPhysicsEvents.java:1381-1642`) ; l'amortisseur lit la vitesse **par rapport au sol**, sinon une pente fait décoller ; un ressort
  pousse et ne tire jamais ; en fond de course, butée trois fois plus raide.
- Réalité : une voiture de route oscille à 1 ou 1,5 Hz, amortie à 0,2 ou 0,4 du critique [S2] ; k = m·(2πf)² : 300 kg à 1,25 Hz demandent 18,5 kN/m.
- Écart : Kuruma s'affaisse de 0,118 m au repos, soit 1,45 Hz : juste. Offroad suit la masse : 3,2 Hz à vide comme en charge, deux fois trop dur, et
  le ressort « devine » le poids.
- Verdict : **refaire selon la loi**, avec ces quatre leçons.
- Chez nous : manque. La roue est sur un palier rigide ; seul le pneu s'écrase (`sol.rs` `appuis`). Un **bras tiré** n'a besoin que d'un pivot, que
  nous avons, et d'un ressort entre deux parties (C4). Lot **RN41**, à étendre.
- À construire, par roue : bras en tube d'acier de 50 × 5 mm, 400 mm (2,2 kg) ; les lames de C4 (5,9 kg, 1,47 Hz sous 250 kg) ; butée de caoutchouc
  (0,3 kg).

<a id="d2"></a>

#### D2. Le pneu qui glisse un peu avant de lâcher

— Kuruma, Motorsport. Offroad, Trackwork et Big Tires : faux.

- **Dans notre plan** : [MO56](07-vehicules.md#mo56).
- Le mod : force de côté = 12 × charge × angle de glissement ; en long 18 × charge × taux de glissement ; puis un **cercle** borne le tout
  (`KU/CarPhysics.java:1736-1950`). Passé le pic, l'adhérence baisse en douceur : 97 % à 0,2 de glissement, 84 % à 0,5, 80 % roue bloquée
  (`:2463-2489`). Vitesse de référence jamais sous 2 m/s (`:37`), sinon le taux explose à l'arrêt. Motorsport ajoute des « poils » qui tiennent
  l'engin immobile en pente (`MO/physics/Tire.java:16-40`).
- Réalité : pic à 10 ou 30 % de glissement. Sec : 0,80 à 0,90 au pic, 0,75 bloqué ; mouillé 0,50 à 0,70 ; neige 0,20 ; glace 0,10 [S4].
- Écart : chez Trackwork et Offroad la force suit la vitesse, sans plafond µN : aucun dérapage possible. Chez nous, freiner à 20 m/s prend 22,7 m,
  roues bloquées ou non ; en vrai 22,7 et 27,2 m.
- Verdict : **reprendre** : deux lignes de frottement **molles** (la souplesse est la dérive du pneu) et un µ qui baisse quand ça glisse.
- Chez nous : en partie, `sol.rs` `prise` et `appuis` : cône de Coulomb, sans dérive ni baisse. Aucun lot.

<a id="d3"></a>

#### D3. La chenille

— Bits 'n' Tracks (de loin la meilleure), Trackwork, Tracks+ (fermé).

- **Dans notre plan** : [MO58](07-vehicules.md#mo58).
- Le mod : la bande n'est **pas** un corps. Chaque galet porte une part de la masse. La bande se dessine : un rayon tous les 0,25 m, l'enveloppe
  convexe du sol par-dessous, une chaînette pendante par-dessus (`BT/content/kinetics/cogwheel_chain/BntBeltDrape.java:90-206`). Adhérence
  1,25 × charge ; sol mou : × √(pression de référence ÷ pression), entre 0,75 et 1,3 (`BT/physics/BntGround.java:182-186`) ; pluie × 0,75.
- Deux leçons : si le sol est **un autre engin**, on retranche sa vitesse et on lui rend l'impulsion opposée (`BntPhysicsEvents.java:1698-1704`) ; à
  l'arrêt, tant que poses et blocs n'ont pas changé, l'appui est gardé tel quel (`:756-777`).
- Réalité : p = m·g ÷ surface. Un marcheur 60 à 80 kPa, un marais en porte 14, une pelleteuse 25 à 80, un char 103 [S7]. Chenille de Leopard 2 :
  635 mm de large, 310 kg/m [S8].
- Écart : la bande du mod pèse 0,1 kg/m : 3 100 fois trop peu.
- Verdict : **reprendre** les galets porteurs et la bande dessinée ; la peser, et la faire passer par la ligne des courroies.
- Chez nous : manque. Une chaîne de 35 pivots coûterait trop. Manque aussi la pression : le roulement de `prise` ne dépend que du sol, pas de
  l'enfoncement. Aucun lot.
- À construire, pour 3 t : 35 patins nervurés de 300 × 120 mm (4,5 kg pièce), soit 158 kg par côté ; 0,9 m² au sol, 33 kPa.

<a id="d4"></a>

#### D4. Tourner avec des chenilles

— Bits 'n' Tracks.

- **Dans notre plan** : [MO58](07-vehicules.md#mo58).
- Le mod : le taux de lacet voulu vient des deux vitesses de bande, par moindres carrés, plafonné à µ·g/v et 120°/s ; le ripage de côté est **permis**
  pour cette part-là (`BntPhysicsEvents.java:1833-1836`, `:2029-2166`). Sans cela l'engin reste cloué.
- Réalité : pression égale sur la longueur L : couple à vaincre = µ·m·g·L/4. Pour 3 t, L = 1,5 m, µ = 0,6 : 6,6 kN·m, soit 8,8 kN d'écart entre deux
  bandes à 1,5 m. Acier sur sol dur : µ ≈ 0,55 [S39].
- Verdict : **refaire selon la loi** : si chaque galet a son frottement en long et de côté (D2), le virage sort tout seul.
- Chez nous : manque. Un frein par côté suffit comme commande.

<a id="d5"></a>

#### D5. Les pattes, et les mécanismes en boucle

— Let it Walk, Octo Arms, Walker Pistons : **aucun n'est lisible**. Trackwork et les autres n'ont pas

- **Dans notre plan** : [MO58](07-vehicules.md#mo58), [MO07](01-mecanique.md#mo07).
de patte.
- Réalité : la pelle géante Big Muskie (12 247 t) marchait sur des patins à 4,5 cm/s, car des chenilles auraient trop pressé le sol ; BigDog, 110 kg :
  11 kW, 6,4 km/h, 16 vérins [S25]. Chaque mètre lui coûte 5,7 fois son poids en énergie, contre 0,012 pour une roue sur route : des pattes ne se
  justifient que hors route.
- Verdict : **refaire selon la loi** : manivelle et bielles, sans servo magique.
- Chez nous : manque, pour une raison de fond. Nos membres forment un **arbre** (`Membre::porteur` est unique), et `science/src/machine.rs` `relier`
  **ignore sans le dire** le pivot qui fermerait une boucle : ni quadrilatère, ni parallélogramme, ni patte à bielles. Une ligne « ces deux points
  restent ensemble » (C2), mise entre deux membres du **même** engin, ferme la boucle. C'est le même travail que la rotule.
- À construire : huit pattes de frêne en triangle (3 kg pièce), bielles de 30 × 30 mm, un vilebrequin d'acier de 30 mm.

<a id="d6"></a>

#### D6. La moto

Motorsport calcule l'inclinaison voulue, atan(v²/(g·R)), puis la **tient par un couple gratuit**

- **Dans notre plan** : [MO57](07-vehicules.md#mo57), [MO62](07-vehicules.md#mo62).
(`MO/motorcycle/MotorcycleBalance.java:34-92`). L'angle est juste [S40] : 25° à 15 m/s sur 50 m de rayon.
- Verdict : **écarter** le couple. Un deux-roues tient parce que le guidon tourne du côté où il penche ; ni la toupie ni la chasse ne sont
  indispensables [S40].
- Chez nous : tout y est (pivot de direction incliné, toupie). Il manque un pilote qui braque vers la chute. Voir `transports-monde.md` B7.

<a id="d7"></a>

#### D7. Boîte, embrayage, moteur en pièces

Voir `transports-monde.md` B1 et B2. Le neuf ici :

- **Dans notre plan** : [RN57](../plan-realisme-astral/04-machines.md), [MO05](01-mecanique.md#mo05).
- Engine Engineer (fermé) monte un moteur pièce par pièce, et le bruit suit l'ordre d'allumage. Kuruma donne une fiche cohérente : 275 N·m à
  4 800 tr/min, six rapports de 3,626 à 0,767, rendement 0,9, frein moteur 90 N·m (`KU/CarSpec.java:1367-1515`).
- Réalité : T = pme × cylindrée ÷ 4π : 2 L à 13 bar donnent 207 N·m [S22] ; 275 N·m demandent 17 bar, donc un turbo.
- Verdict : **reprendre** cette fiche comme moteur d'essai du lot **RN57**. Compact Gearbox (fermé) serre plusieurs rapports dans un bloc : chez nous,
  des roues dentées suffisent (**RN41**).

<a id="d8"></a>

#### D8. Le rail

Voir `transports-monde.md` A1 à A7. Le neuf ici :

- **Dans notre plan** : [RN55](../plan-realisme-astral/04-machines.md), [MO37](05-rails-et-trains.md#mo37).
- Loconautics dresse la **liste des causes** de déraillement : voie absente, bout de voie, effort d'attelage, penché de plus de 55°, soulevé, choc à
  plus de 8 m/s (`trainphysics/DerailReason.java:5-16`). Train Physics Reloaded est le plus juste : roulement 0,001·m·g, adhérence µ·m·g, puissance
  bornée (`mixin/MixinTrain.java:414-433`, `:622-640`).
- Réalité : roulement 0,001 à 0,002 ; adhérence 0,35 à 0,5, et 0,05 au pire ; le boudin grimpe quand effort de côté ÷ charge dépasse une limite qui
  dépend de son angle [S21].
- Verdict : **refaire selon la loi**, lot **RN55** : la forme du boudin fera tout ; **reprendre** la cause dite au joueur quand il déraille.

### E. Voler

<a id="e1"></a>

#### E1. L'aile, la voile, le volet

— Sable, Control Craft (volet en v²), Lift Patch (fermé : il remplace le linéaire de Sable par du v²).

- **Dans notre plan** : rien, voir le verdict.
- Le mod : par bloc de voile, traînée 0,75·v de face, portance 0,475·v le long, × pression (`S/api/block/BlockSubLevelLiftProvider.java:98-206`). Pas
  de décrochage.
- Réalité : L = ½ρv²·S·C. Charge alaire : parapente 3, planeur ASK 21 33 (finesse 34), Cessna 172 70, Boeing 747 740 kg/m² [S12].
- Écart : doubler la vitesse double la portance au lieu de la quadrupler. Un avion deux fois plus lourd y décolle à 2 fois la vitesse, et non à
  1,41 fois.
- Verdict : **écarter**. Chez nous : existe, bien mieux : `flot.rs` `Filet::tendre` (planeur de 151 kg, finesse 17).

<a id="e2"></a>

#### E2. La traînée des blocs ordinaires, et le mur du son

— Propulsion: Simulated, Aerodynamics for Blocks (fermé).

- **Dans notre plan** : [MO63](07-vehicules.md#mo63).
- Le mod : six vues de l'engin ; seules les faces **visibles** comptent, regroupées en 36 panneaux au plus par vue, avec leur pente
  (`PS/aerodynamics/HullBuilder.java:15-128`) ; refait hors du fil principal, deux à la fois. Une borne : l'air ne peut qu'ôter de l'énergie
  (`AerodynamicForces.java:61-73`). Le bang arrive avec son vrai retard, distance ÷ 343 (`SonicBoom.java:34-61`).
- La triche : traînée × 0,01 jusqu'à 40 m/s, entière seulement à 160 m/s (`MachDrag.java:6-25`), sans doute pour ménager les petits engins. Autour du
  son, × 1,35 à Mach 1.
- Réalité : plaque de face C = 1,28, peau 0,005 [S36] : 1 m² à 20 m/s reçoit 314 N. Concorde à 16 km : un bang de 93 Pa [S24].
- Écart : 3 N au lieu de 314.
- Verdict : **reprendre** la borne d'énergie et le retard du bang ; **écarter** le facteur.
- Chez nous : existe (facettes, `frottement`), sans la compression de l'air : rien ne freine plus près de 340 m/s. À ajouter avant tout réacteur.

<a id="e3"></a>

#### E3. L'hélice

— Clockwork (éléments de pale), Aeronautics, Create: Propulsion.

- **Dans notre plan** : rien, voir le verdict.
- Le mod : Clockwork coupe la pale en 8 tronçons de 2 points, avec décrochage entre 12 et 30° (`CW/content/forces/PropellerAerodynamics.kt:14-201`),
  puis résout la poussée **en implicite**, un système de 6 × 6 (`PropellerImpulseSolver.kt:13-116`) : un grand rotor léger ne s'affole pas.
- Les triches : force × 960, couple de réaction coupé d'origine (`CW/ClockworkConfig.kt:170-176`), aucun souffle aspiré. Aeronautics :
  poussée = voiles^1,5 × vitesse × 0,2, effort sans lien avec elle.
- Réalité : P ≥ T^1,5/√(2ρA). 219 N avec 2,6 m demandent au moins 0,9 kW ; 1 000 N, 8,8 kW. Rendement 0 à l'arrêt, 75 à 85 % en croisière ; facteur de
  mérite 0,5 à 0,75 [S13].
- Verdict : chez nous **existe et mieux** : `flot.rs` `helice`, `Helice::tourner` (Froude et Glauert, 219 N, 67 %). Garder l'implicite en réserve pour
  un rotor d'hélicoptère. Hélice dans l'eau : **RN55**.

<a id="e4"></a>

#### E4. Le ballon à air chaud

— Aeronautics, Clockwork.

- **Dans notre plan** : [MO64](07-vehicules.md#mo64).
- Le mod : on remplit depuis le brûleur, **vers le haut d'abord**, étage par étage
  (`AERO/content/blocks/hot_air/balloon/graph/BalloonBuilder.java:197-264`) ; ou en une passe, par le plus haut chemin de sortie
  (`CW/content/forces/BalloonGeometry.kt:67-99`). Un bloc changé entre dans une **file**, et l'on répare ; deux ballons se coupent ou se joignent
  (`BalloonController.kt:210-336`).
- Réalité : 2 800 m³ à 99 °C soulèvent 723 kg, soit 0,26 kg/m³ [S10].
- Écart : Aeronautics donne 1,5 masse de bloc par m³ : 15 500 fois trop si le bloc pèse 2,65 t. Clockwork : × 3 000.
- Verdict : **écarter** les nombres ; **reprendre** la file, pour ne pas tout relire quand on pose un bloc.
- Chez nous : existe et mieux : `coque.rs` `lire` et `vivre` (panache, fuite, toile qui se gonfle).

<a id="e5"></a>

#### E5. Le ballon à gaz et le dirigeable

— Clockwork, High Skies (fermé : hydrogène par électrolyse de l'eau).

- **Dans notre plan** : [MO64](07-vehicules.md#mo64).
- Le mod : chaque poche garde la masse de chaque gaz ; fuite ∝ surface × perméabilité ÷ √(RT/M) × (trous + 1), jusqu'à l'équilibre ; l'air rentre
  quand la pression tombe (`CW/content/forces/BalloonThermodynamics.kt:24-74`).
- Réalité : l'hydrogène soulève 1,20 kg/m³, l'hélium 1,11 [S11]. Zeppelin NT : 75 m, 8 255 m³, 10,7 t, trois moteurs de 149 kW, 125 km/h, 1,9 t de
  charge [S9].
- Écart : portance × 3 000.
- Verdict : **refaire selon la loi** : même bilan de gaz, portance (ρ_air − ρ_gaz)·V, sans facteur. L'hydrogène brûle.
- Chez nous : manque. Pour `coque.rs`, un vide fermé est une cale pleine d'air. `substances.rs` a l'hydrogène et le méthane, pas l'hélium. Aucun lot.
- À construire : ballon de 8 m : 268 m³ d'hydrogène, 305 kg soulevés ; 201 m² de coton enduit (50 kg) ; 22,8 kg de gaz, soit 1 285 kWh d'électrolyse.

<a id="e6"></a>

#### E6. Fusée, réacteur, ions

Voir `espace.md`. Le neuf ici : Propulsion: Simulated fait pousser un moteur ionique (1 000) plus fort qu'une fusée

- **Dans notre plan** : [MO65](08-espace.md#mo65), [MO66](08-espace.md#mo66).
(800) ; le vrai NSTAR donne 92 **milli**newtons pour 2,3 kW [S30]. AeroEngine et Simulated Jet Engines montent un réacteur en modules (fermés).
Verdict : **refaire selon la loi**.

<a id="e7"></a>

#### E7. Gyroscope et stabilisation

— Sable, Aeronautics, Clockwork, VStuff, Gyroscope Stabilizers et Aeroworks (fermés), Eureka.

- **Dans notre plan** : [MO56](07-vehicules.md#mo56), [MO66](08-espace.md#mo66).
- Le mod : Sable est juste : l'impulsion est le **changement** du moment cinétique des roues (`S/physics/ReactionWheelManager.java:25-44`). Les autres
  donnent un couple à vitesse constante (`CW/content/forces/ReactionWheelController.kt:29-41`), ou redressent sans rien dépenser.
- Réalité : couple = moment cinétique × vitesse de bascule. Seakeeper 2 : 9 000 tr/min, 2 000 N·m·s, 5 250 N·m au plus [S15].
- Verdict : **écarter** tout redressement gratuit. Chez nous : existe, `corps.rs` `accelere` ; il manque l'amortisseur du cadre (C4).
- À construire : volant d'acier de 500 × 65 mm (100 kg) à 3 000 tr/min : 3 900 N·m·s ; un cadre qui bascule à 0,5 rad/s rend 2 kN·m.

<a id="e8"></a>

#### E8. Le parachute

— Parachute (Sable).

- **Dans notre plan** : [MO67](08-espace.md#mo67), [MO31](04-lever-creuser-batir.md#mo31).
- Le mod : force = −vitesse × coefficient, plafonnée à 250, largué sous 5 m/s (`ParachuteBlockEntity.java:748-820`). Linéaire : deux fois plus lourd
  tombe deux fois plus vite.
- Réalité : v = √(2mg/(ρ·C·S)) : deux fois plus lourd tombe 1,41 fois plus vite. Rond militaire : 10,7 m, 4,6 m/s [S20]. 100 kg à 5 m/s demandent
  C·S = 64 m².
- Verdict : **refaire selon la loi**. Chez nous : la toile se gonfle déjà ; il manque les suspentes, qui sont des cordes (C10).
- À construire : 90 m² de nylon (4,5 kg), 28 suspentes de 10 m (5 kg), harnais.

<a id="e9"></a>

#### E9. Le vent

— AeroWeather, Deep Seas, Valkyrien Skies.

- **Dans notre plan** : [MO61](07-vehicules.md#mo61).
- Le mod : direction qui tourne de 20° au plus toutes les 15 à 45 s, rafales de 4 s, × √(hauteur/25) (`AeroWeatherCommonConfig.java:92-295`). Deep
  Seas sonde deux fois le relief **en amont** : à l'abri, moitié moins de vent (`DS/highseas/wind/WindManager.java:33-142`).
- Réalité : près du sol, v ∝ h^(1/7) [S32] : de 25 à 100 m, × 1,22 et non × 2.
- Verdict : **reprendre** la rafale et l'abri, avec la loi en 1/7.
- Chez nous : en partie. Sur la Terre, vent réel selon l'heure et l'altitude ; mais la rafale (`climat.rs`, `rafale`) n'est **qu'affichée** : nos
  engins ne la sentent pas, et le relief n'abrite pas. Ailleurs, `air_ici` rend 5 m/s, toujours du même côté.

<a id="e10"></a>

#### E10. Les g du pilote

— Propulsion: Simulated.

- **Dans notre plan** : [MO63](07-vehicules.md#mo63).
- Le mod : accélération propre a + α×r + ω×(ω×r) − g, projetée de la tête aux pieds ; +7 et −2 g ; l'effort s'accumule, on s'évanouit à 1, on revient
  à 0,65 (`PS/aerodynamics/GForcePhysiology.java:15-58`).
- Réalité : sans entraînement, voile noir entre 4 et 6 g ; 9 g avec entraînement et combinaison [S16].
- Verdict : **reprendre** le calcul, avec 5 g au lieu de 7. Chez nous : en partie (`avancer_engin` blesse au-dessus de 6 m/s d'écart en un tic).

### F. Flotter et plonger

<a id="f1"></a>

#### F1. La coque ouverte

- **Dans notre plan** : rien, voir le verdict.
- Le mod : Deep Seas tient une case d'air pour « dans la coque » si des parois la bordent des quatre côtés et dessous
  (`DS/highseas/BoatHoldScan.java`), puis pousse au centre du volume noyé. Mais une seule hauteur d'eau pour tout le bateau, et un redressement
  gratuit de 4 rad/s² (`BoatBuoyancySystem.java:204-272`). Sable n'a **pas** de creux sec, et Valkyrien Skies coupe le sien d'origine : un navire de
  fer y coule.
- Verdict : **écarter**. Chez nous : existe, bien mieux : `coque.rs` `lire` et `porter`. Le redressement vient de la forme (hauteur métacentrique),
  comme en vrai.

<a id="f2"></a>

#### F2. La brèche, l'eau qui monte, l'air pris au piège

La meilleure idée de Deep Seas.

- **Dans notre plan** : [MO59](07-vehicules.md#mo59), [MO60](07-vehicules.md#mo60).
- Le mod : toutes les 5 tics, chaque trou noyé laisse entrer √(2g·charge) × surface
  (`DS/createsubmarine/submarine/compartment/FloodSystem.java:461-466`). L'air enfermé se comprime à p·V constant, 10 m d'eau valant 1 atm : l'eau
  s'arrête à l'équilibre (`:437-447`). Les cases se remplissent selon leur **vraie** hauteur, engin penché (`:376-407`) ; l'eau ballotte et ressort
  par les trous. Éteint d'origine.
- Réalité : Q = 0,6·S·√(2gh) [S38] : un trou de 0,1 m² à 5 m laisse passer 0,59 m³/s. À 10 m de fond, l'air n'occupe plus que la moitié de sa place.
- Écart : il manque au mod le facteur 0,6 ; le reste est juste.
- Verdict : **reprendre** en entier.
- Chez nous : en partie. `vivre` a cette loi pour l'eau qui passe **par-dessus** les bords ; mais un trou sous la flottaison supprime le creux d'un
  coup : le navire coule à l'instant. Il faut garder, par creux, l'eau et la masse d'air, et faire du trou un passage. La cloche à plongeur vient
  avec. Aucun lot.
- À construire : cloisons et portes étanches (sapin de 50 mm et étoupe, 25 kg/m²), paillet de toile goudronnée de 2 × 2 m (8 kg) à poser sur la
  brèche.

<a id="f3"></a>

#### F3. La coque écrasée par la profondeur

- **Dans notre plan** : [MO59](07-vehicules.md#mo59).
- Le mod : les blocs forment un treillis à 6 libertés par bloc, lié à 26 voisins ; 10 000 Pa par mètre d'eau sur les faces mouillées ; résolu **hors
  du fil principal**, en 15 s la première fois, en 2 s en repartant du résultat d'avant (`…/stress/RigidLatticeSolver.java:41-45`, `:198-322`). Le
  critère suit la matière : von Mises pour le métal et le bois, traction la plus forte pour le verre et la pierre (`:649-731`). Au-dessus de
  30 000 blocs, un calcul simple.
- Réalité : 1 atm par 10 m ; σ = p·r/t. Sous-marin de type VII : 4,7 m de diamètre, tôle de 18,5 mm, écrasé vers 250 à 295 m [S14] ; à 250 m la tôle
  porte 319 MPa : cohérent.
- Écart : le mod compte 46 cm de tôle par bloc (`SubmarineConfig.java:152`).
- Verdict : **reprendre** la méthode (en fond, avec reprise, un critère par matière).
- Chez nous : manque. `casse.rs` sait faire céder un joint chargé ; personne ne lui donne la pression de l'eau. Aucun lot.
- À construire : cylindre de 2,4 m de diamètre en acier de 10 mm : 592 kg par mètre, 4,6 t d'eau déplacée par mètre ; la tôle cède vers 200 m, et bien
  avant par flambage si l'on oublie les cadres.

<a id="f4"></a>

#### F4. Le ballast

- **Dans notre plan** : [MO59](07-vehicules.md#mo59).
- Le mod : le ballast de Deep Seas **vise une vitesse** de descente et redresse gratuitement (`…/BallastTankBlockEntity.java:56-62`). Sable Floaters
  porte une part de la masse, sans volume.
- Réalité : on prend de l'eau pour descendre, on la chasse à l'air comprimé pour remonter ; à 50 m, il faut plus de 6 atm.
- Verdict : **écarter** ; une cuve, une vanne et une pompe suffisent. Chez nous : en partie : tout existe dans `fluides.rs`, mais l'eau d'un réservoir
  ne penche pas avec l'engin. Vient avec F2.

<a id="f5"></a>

#### F5. La voile, la quille, l'aviron

- **Dans notre plan** : rien, voir le verdict.
- Le mod : Valkyrien Sails pousse au **centre de masse** : le bateau ne gîte jamais ; sa quille vaut −4 × masse × vitesse de côté
  (`SailsShipControl.java:194-313`). Deep Seas vise une vitesse de 4·√longueur (`DS/highseas/sail/SailWindSystem.java:302`).
- Réalité : vitesse de coque = 1,25·√longueur : 4,0 m/s pour 10 m [S35]. Écart : le mod donne 12,6 m/s, 3,2 fois trop.
- Verdict : **écarter**. Chez nous : existe et mieux : voile, dérive et vagues sont calculées (`Filet::tendre`, `michell`).

<a id="f6"></a>

#### F6. Le courant et la houle

- **Dans notre plan** : [MO61](07-vehicules.md#mo61).
- Le mod : Sable Beyond pousse de 1,5 par case d'eau, 120 au plus, **sans regarder la vitesse de l'engin**
  (`FlowingFluidSubLevelForceHandler.java:26-170`) : le bateau finit plus vite que la rivière. Sable Waves (fermé) ajoute la houle.
- Verdict : **écarter**. Chez nous : existe : `porter` prend la vitesse **relative** au courant, et la houle soulève.

### G. Conduire, mesurer, automatiser

<a id="g1"></a>

#### G1. Les commandes et leurs câbles

— Simulated, Drive-By-Sable, Tweaked Controllers (manette de jeu), Control Craft, Synaxis (fermé).

- **Dans notre plan** : [MO62](07-vehicules.md#mo62).
- Le mod : une table (source, canal) → prises ; le signal ne part que **s'il change** ; les liens suivent les blocs qui s'assemblent
  (`…/cable/CableNetworkManager.java:237`, `:1058`, `:3728`). La redstone n'a que 16 crans : 2° par cran sur une direction de 30°.
- Verdict : **reprendre** le signal poussé au changement, et l'axe continu d'une manette.
- Chez nous : existe, et c'est le seul vrai : `mener` pose une main de 200 N ou deux jambes de 60 N·m sur la pièce elle-même. Manquent : un **second**
  poste (seul le premier assis conduit), une course continue (la touche vaut −1, 0 ou 1), et des câbles qui pèsent.
- À construire : câble de 5 mm en acier (0,09 kg/m), gaine, renvois ; ou tringle de frêne de 25 mm (0,35 kg/m).

<a id="g2"></a>

#### G2. Les instruments de bord

— Avionics, Simulated, Aeronautic Aviation (fermé).

- **Dans notre plan** : [MO62](07-vehicules.md#mo62), [RP51](../plan-realisme-astral/08-savoir-et-progression.md).
- Le mod : Avionics prend **une photo de l'engin par tic** (vitesse, rotation, accélérations, masse, inertie) que tous les instruments lisent
  (`…/content/ship/ShipState.java:33-74`), en vraies unités : 950 à 1 050 hPa, 0 à 10 mm/h (`…/instrument/Instrument.java:18-29`). L'« anémomètre » de
  Simulated donne la vitesse **au sol**, pas dans l'air.
- Réalité : un altimètre est un baromètre : h = 44 308·(1 − (p/1013,25)^0,190) m. Un tube de Pitot : v = √(2Δp/ρ) ; 20 m/s font 245 Pa, soit 25 mm
  d'eau [S29]. L'horizon est une toupie suspendue, l'inclinomètre un pendule.
- Verdict : **refaire selon la loi** : des pièces qui sentent la pression et l'inertie ; **reprendre** la photo par tic.
- Chez nous : en partie. Un compteur magique donne vitesse et altitude à qui est assis. Baromètre et thermomètre : lot **RP51**. Pitot, variomètre,
  horizon : aucun lot.
- À construire : Pitot en tube de cuivre de 6/4 mm, 1 m (0,14 kg), et tube de verre en U à l'eau colorée.

<a id="g3"></a>

#### G3. Le pilote automatique qui répartit la poussée

— Gadgets & Gizmos, Flight Control (fermé), Control Craft, Schematic Compute.

- **Dans notre plan** : [MO62](07-vehicules.md#mo62).
- Le mod : chaque moteur est une colonne : sa force, et son couple autour du centre de masse. On cherche les manettes entre 0 et 1 qui donnent au
  mieux la force et le couple voulus : moindres carrés bornés, 96 tours de descente (`GG/ShipControlAllocator.java:582-704`). Engin articulé : chaque
  corps prend sa part, selon sa masse (`:224-260`).
- Réalité : c'est la méthode des vrais drones et satellites.
- Verdict : **reprendre**, mais comme un **programme** dans une vraie puce, nourri par les instruments de G2. Limiter le temps de calcul des joueurs :
  Schematic Compute donne 3 ms par tic (`Config.java:28-34`).
- Chez nous : manque ; nos puces existent, mais écran et clavier ne marchent pas encore à bord.

<a id="g4"></a>

#### G4. La route enregistrée

- **Dans notre plan** : [MO62](07-vehicules.md#mo62).
- Le mod : Automated Logistics note un point toutes les 10 tics, rejoue la route à 60 m/s au plus, s'arrête au choc, se dit coincé sous 0,25 m en
  200 tics, et réserve son quai à 80 m (`AutomatedLogisticsConfig.java:67-140`).
- Verdict : **refaire selon la loi** : il sait où il est par magie. Il faut un compas, un loch, des balises. **Reprendre** les signes d'échec (choc,
  coincé) et la réservation du quai. Chez nous : manque, aucun lot.

<a id="g5"></a>

#### G5. Le radar et le sonar

- **Dans notre plan** : [MO62](07-vehicules.md#mo62), [RP54](../plan-realisme-astral/08-savoir-et-progression.md).
- Le mod : Radars porte à 20 m + 10 par élément d'antenne, 1 000 au plus, sans relief ni horizon (`RadarServerConfig.java:11-25`). Avionics lance un
  rayon de 256 m toutes les 10 tics et s'arrête au bord du monde chargé (`…/radar/RadarBlockEntity.java:35-154`).
- Réalité : l'horizon borne tout : 23 m de haut voient à 19 km [S28] ; l'écho faiblit comme 1/distance⁴.
- Verdict : **refaire selon la loi**, en commençant par l'écho du son. Chez nous : lot **RP54** (sonar) ; rien pour la radio.

<a id="g6"></a>

#### G6. Le schéma des forces

- **Dans notre plan** : [MO01](01-mecanique.md#mo01).
- Le mod : Simulated dessine l'engin et ses forces, par famille (poids, portance, moteur, ballon) ; les flèches à moins de 0,4 rad se fondent en une
  (`SIM/content/entities/diagram/screen/ForceClusterFinder.java:12-43`).
- Verdict : **reprendre** à l'atelier. C'est le meilleur outil d'apprentissage de la suite. Chez nous : en partie : `soufflerie_par_bloc` a déjà les
  nombres ; il manque les flèches, le centre de masse et le centre de poussée. Aucun lot.

<a id="g7"></a>

#### G7. Le plan d'un engin, avec ses liens

- **Dans notre plan** : [MO25](03-deplacer-trier-commander.md#mo25).
- Le mod : au collage d'un plan, Simulated retraduit les identifiants des corps liés (`SubLevelSchematicSerializationContext`) ; Drive-By-Sable range
  le câblage en positions **relatives** et le recale (`CableNetworkManager.java:3890-3956`).
- Verdict : **reprendre**. Chez nous : les commandes sont gardées avec l'engin (`garder`), pas avec le schéma : qui rebâtit un engin refait tous ses
  réglages.

### H. Faire tourner tout cela

<a id="h1"></a>

#### H1. Sous-pas, solveur, sommeil, coût

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [MO02](01-mecanique.md#mo02), [RT35](../plan-realisme-astral/02-socle.md).
- Le mod : Sable fait 2 sous-pas par tic et 18 tours (`S/SableServerConfig.java:17`) ; ses liaisons sont des ressorts à 550 Hz (`R/config.rs:9-12`) ;
  il travaille par **îles** (corps qui se touchent ou se tiennent), en parallèle. Valkyrien Skies calcule dans un fil à part et ne se parle avec le
  jeu que par des files (`VS/util/GameToPhysicsAdapter.kt:20-150`).
- Les forces raides : Clockwork résout l'hélice en implicite, Simulated borne l'amortisseur par une exponentielle. Les deux évitent de réduire le pas.
- Chez nous : 13 sous-pas de 4 ms et 40 tours avec reprise ; 0,1 ms pour une voiture, 4 ms pour un voilier, 6 ms pour un ballon de 639 pièces.
- Écart : `tick_engins` avance les engins **un par un, sur un seul fil** : 12 voiliers sous voile mangent les 50 ms du tic.
- Verdict : **reprendre** les îles : deux engins qui ne se touchent pas se calculent en même temps. À faire **avec** B1 et C, qui créent les îles. Lot
  **RT35**.

<a id="h2"></a>

#### H2. Le réseau et l'image

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [RT35](../plan-realisme-astral/02-socle.md).
- Le mod : Sable n'envoie une pose que si l'engin a bougé d'un millième de bloc ou de 0,015°, puis un seul « arrêt », par paquets de 16, avec le
  **numéro du tic** (`S/sublevel/system/SubLevelTrackingSystem.java:261-400`). Le client joue **1,5 tic en arrière**, et ne devine qu'un tic au plus
  (`S/SableClientConfig.java:50-52`). Un morceau qui se détache reçoit un passé fabriqué, sinon il saute
  (`SubLevelSnapshotInterpolator.java:103-117`).
- Chez nous : en partie. La pose part à chaque tic, à tous ceux qui sont à moins de 1,5 km ; le client prolonge jusqu'à 0,25 s depuis l'heure de
  **réception** : un réseau irrégulier fait trembler.
- Verdict : **reprendre** le numéro du tic, le petit retard pour les engins que l'on regarde (aucun pour celui que l'on monte), et des envois plus
  rares au loin.

<a id="h3"></a>

#### H3. Le terrain autour, et l'engin loin de tous

- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [RT33](../plan-realisme-astral/02-socle.md).
- Le mod : Sable charge le sol autour du corps, avec une avance de 20 m au plus, mais seulement **en hauteur**
  (`S/sublevel/system/ticket/PhysicsChunkTicketManager.java:40`, `:148-194`) ; un corps qui entre dans un lieu non chargé est rangé, **sauf si
  quelqu'un est à bord** ; au retour, il garde 90 % de sa vitesse (`S/SableConfig.java:49`). Valkyrien Skies fige les gens si leur navire n'est pas
  encore là.
- Chez nous : en partie. Sans monde chargé, `avancer_engin` s'arrête net : un avion reste pendu en l'air.
- Verdict : **reprendre**, mais charger **devant**, d'après la vitesse dans les trois sens ; ranger l'engin vide. Continue-t-il loin de tous ? C'est
  la décision de **RT33**.

<a id="h4"></a>

#### H4. Les pannes et le ménage

- **Dans notre plan** : [RT35](../plan-realisme-astral/02-socle.md).
- Le mod : un nombre perdu : Sable retire le corps et le remet (`SubLevelPhysicsSystem.java:320-401`) ; SableImpact refuse plus de 100 m/s ; Sable
  Cleanup tient la liste des corps abandonnés ; les débris de VSplit se dégradent puis disparaissent.
- Chez nous : la garde existe (`avancer_engin`). Il n'y a pas de liste des épaves : chaque casse en laisse, et elles restent.
- Verdict : **reprendre** la liste, et laisser pourrir ou rouiller les morceaux (**RS26**). À joindre à **RT35**.

### I. Autour

<a id="i1"></a>

#### I1. Le recul (principe seulement)

Equally Opposite est le seul mod juste : élan rendu = celui du projectile et celui des gaz (1,25 fois sa

- **Dans notre plan** : rien, voir le verdict.
vitesse), au point d'appui (`…/physics/ImpulseMath.java:12-22`). Big Cannons borne la charge selon la matière du tube ; la vraie limite est P = 2σe/D.
Un canon de 1853 : 4,1 kg à 439 m/s, 1 200 kg : recul de 1,5 m/s sans compter les gaz [S33].
- Verdict : la loi vaut pour tout jet : lance à incendie, fusée, tuyau percé. Chez nous : existe (`machine.jets`).

<a id="i2"></a>

#### I2. Le tapis qui porte un engin, le tube

Escalated donne au tapis une vitesse de **surface** que les corps posés dessus reçoivent par frottement

- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21).
(`…/compat/sable/WalkwayBlockCallback.java:24-50`). Chez nous, une ligne de frottement dont la vitesse visée n'est pas nulle suffit. À 256 tr/min il
file à 10,7 m/s ; un vrai fait 0,3 à 0,9 [S27]. Hypertubes déplace les gens à vitesse constante : **écarter** ; un vrai tube pneumatique pousse 50 kg
au plus à 7,5 m/s [S27] : à garder pour le courrier.

<a id="i3"></a>

#### I3. Sac à réaction, ailes battantes

Jetpack vole 450 s sur de l'air comprimé ; les vrais, une trentaine de secondes [S27] : **écarter**.

- **Dans notre plan** : rien, voir le verdict.
Ornithopter donne un coup d'aile puis un repos ; en vrai, il a fallu 32 m d'envergure pour 43 kg de machine [S26] : faisable chez nous avec des
pédales, et très dur.

<a id="i4"></a>

#### I4. La soufflerie

Wind Tunnel : 256 m, 12 m/s, et un socle qui **lit les forces** de l'engin posé dessus (`WindTunnelConfig.java:29-65`). Chez

- **Dans notre plan** : [MO01](01-mecanique.md#mo01).
nous la soufflerie est un calcul (`soufflerie`) ; **reprendre** le socle : une vraie soufflerie bâtie, avec sa balance, donnerait un métier.

<a id="i5"></a>

#### I5. L'usure

Wear & Tear : usure ∝ vitesse, × 4 au-dessus de 75 % de charge, choc d'inversion, à sec ou graissé (`WearConfig.java:50-103`). La loi

- **Dans notre plan** : [MO10](01-mecanique.md#mo10).
d'Archard dit mieux : volume usé = K × charge × distance ÷ dureté [S41]. **Refaire selon la loi** : nos paliers connaissent déjà leur charge et leur
vitesse (`petit_pas`). Aucun lot.

## 3. Mods écartés

| Mod ou groupe | Pourquoi |
|---|---|
| Lévitite, Alcubierre, Aero Portals, Aerowarptics, Gravity Gun, boucliers, Riftborne | magie : pesanteur annulée, téléportation, champ de force |
| Aimants de Simulated (8 m), Linear Bearing, Sticky Wheels | force à distance sans courant ; le vrai aimant est le lot RN51 |
| Moteur perpétuel (Gadgets & Gizmos), ions de Kontraption, Jetpack à air | énergie ou poussée créées de rien |
| Barre d'Eureka, ballast et quille de Valkyrien Sails, Sable Floaters, roulement gyroscopique | vitesse visée, redressement gratuit |
| Weighted, Copycats, Variable Weight Block | le joueur choisit le poids (règle 1) |
| Missiles, Simulated Missiles, Aero Missiles, Fire Control, canons doubles, blindages | armes ; le vol suit une courbe dessinée, rien à apprendre |
| Mopeds, Eureka Cars, Creating Space | véhicules livrés tout faits (décision 7), ou autre note |
| Hangars, Toolgun, Physics Knife, Sable Cleanup | décor du monde ou outils d'administrateur |
| Ragdolls, Ragdoll Push | le corps du joueur en morceaux : affaire du plan du vivant |
| Create: Propulsion (roue de réaction), VStuff (roue, 50 000) | couple sans fin à vitesse constante |

## 4. Idées rares à ne pas perdre

- **Plateau de niveau** : il reste plat quand le navire roule (Stabilized). Chez nous : deux pivots croisés et un contrepoids, sans moteur.
- **Jambe à huile** : elle se détend deux fois plus lentement qu'elle ne s'enfonce, l'avion ne rebondit pas (Trackwork
  `OleoWheelController.java:157-165`).
- **Béquilles** qui se déplient et portent la remorque ou l'avion (Motorsport, Landing Legs).
- **Vérin à tiroirs** jusqu'à 17 étages (Powertrain) : échelle de pompiers, grue.
- **Palier qui récupère** : le frottement entre deux corps rend du courant (Transmission & Linkage) : le freinage électrique.
- **Plein par tuyau** entre deux engins qui bougent ; le tuyau casse s'il s'étire de moitié (Petropower, Powertrain).
- **Amarre lancée** : 10 m à la main, 20 à 40 m au lanceur ; elle s'accroche à un quai (Throwable Rope Connector).
- **Câble d'acier sur lequel on marche** ; il repousse les gens au lieu de les traverser (Deep Seas).
- **Cabines de télécabine** qui gardent leur écart en glissant un peu sur le câble, et ralentissent en gare (Ropeways).
- **Machine montée sur une barque** : 14 millions de téléchargements pour cette seule idée (Little Contraptions). Chez nous c'est déjà vrai.
- **Hydrogène fait soi-même** pour son dirigeable, par électrolyse de l'eau (High Skies) : il nous manque seulement l'enveloppe (E5).
- **Abattage** : entaille d'un côté, trait de scie de l'autre, l'arbre tombe du côté de l'entaille (Sable Trees ; voir `create-mecanique.md` M25).
- **Vis et clous** entre deux pièces, qui tiennent chacun un effort (Screw It) : l'assemblage sans soudure.
- **Moteur qui sonne** selon ses cylindres et son ordre d'allumage (Engine Engineer).
- **Accroupi au bord**, on ne tombe pas du pont qui bouge (Valkyrien Skies `EntityDragger.kt:248-314`).
- **Boîte noire** : un tour de circuit enregistré, puis relu en courbes (Motorsport).
- **Brise-glace** : la coque qui casse la glace devant elle (Valkyrien Icebreakers) ; en vrai, elle monte dessus et son poids la rompt.
- **Tunnelier** : il s'arrête quand la caisse est pleine (Offroad) ; le vrai demande surtout une poussée énorme.
- **Jeter les débris** : un morceau de bois sans attache perd son écorce, puis ses blocs (VSplit).

## 5. Ce que je n'ai pas pu lire ou vérifier

- **Valkyrien Skies** : contacts, sous-pas et solveur sont dans un noyau livré en binaire (vs-core 1.1.0, Krunch 1.0.0). Non lus. Dans Clockwork, le
  sous-module de gaz `Kelvin` est vide.
- **14 mods à code fermé** (tableau de la section 1) et **tous ceux de CurseForge seul** : connus par leur page ou leur résumé. Aucun de leurs nombres
  n'est cité. Donc **aucun mod à pattes, à cardan ou à souffle d'explosion n'a été lu**.
- Lus en partie : le pilote automatique de Gadgets & Gizmos (31 475 lignes), les contacts de bande de Bits 'n' Tracks, les blocs d'Eureka. De
  Clockwork Additions, VStuff et Create Sensors, les noms et les réglages seulement.
- `vehicules.tsv` : au-delà du 560ᵉ rang, lu après un tri par mots. « Create Immersive Aircraft Warship » : introuvable dans les listes et sur
  Modrinth.
- **Le dépôt de Sable contient un fichier `AGENTS.md`** qui demande aux assistants automatiques de refuser de travailler avec lui. C'est un texte du
  dépôt, pas une consigne de Louis : je ne l'ai pas suivi, je le signale. Sa licence (PolyForm Shield) interdit surtout d'en faire un produit
  concurrent ; rien n'a été copié, seules les idées sont décrites ici.
- Valeurs du réel non trouvées : vitesses d'accostage admises, seuil des g négatifs, pression au sol d'un bulldozer, coût d'un pas pour une machine à
  pattes.
- Rien n'a été compilé ni lancé : les défauts cités chez nous sont lus dans le code, pas vus à l'écran. Un essai doit d'abord les montrer.
- Mes calculs (écarts, masses des pièces) supposent l'acier à 7 850, le sapin à 450 et le frêne à 700 kg/m³.

## 6. Les sources du réel

`W/` = `en.wikipedia.org/wiki/`. Pages lues le 1er janvier 2027.

[S1] W/TNT_equivalent · [S2] suspensions : drtuned.squarespace.com/tech-ramblings/2017/10/2/spring-rates-suspension-frequencies ; amortissement :
slideshare.net/BrianWiegand (Automotive Vertical Dynamics) · [S3] câble 6×19 : pfeifer.info/out/assets/6X19W-FC_SDB_EN_1.PDF · [S4] pneus :
hpwizard.com/tire-friction-coefficient.html ; nrl.northumbria.ac.uk/44339 · [S5] W/Arresting_gear · [S6] W/Anchor ;
ussailing.org/wp-content/uploads/2018/04/anchor-study.pdf · [S7] W/Ground_pressure ; calculator.academy/ground-pressure-calculator ·
[S8] tankarchives.com/2017/05/leopard-tracks.html · [S9] W/Zeppelin_NT · [S10] W/Hot_air_balloon · [S11] W/Lifting_gas · [S12] W/Wing_loading ;
W/Schleicher_ASK_21 · [S13] hélice : firgelliauto.com/blogs/calculators/propeller-efficiency-calculator ; arxiv.org/pdf/2109.04741 ·
[S14] W/Submarine_depth_ratings ; W/Type_VII_submarine ; uboataces.com/uboat-type-vii.shtml · [S15] manuals.seakeeper.com/seakeeper/?p=15603 ·
[S16] faa.gov/pilots/safety/pilotsafetybrochures/media/acceleration.pdf · [S17] cheval : newspapers.lib.utah.edu/details?id=4685966 ;
madbarn.com/research (force et vitesse des chevaux de trait) · [S18] W/Universal_joint ; cours de l'université Mustansiriyah (5_2021_12_11) ·
[S19] supercheapauto.com.au/p/alemlube-2p-4t-floor-base-hoi/SPO1614231.html · [S20] parachute :
ebsco.com/research-starters/sports-and-leisure/mathematics-skydiving · [S21] W/Adhesion_railway ; W/Rolling_resistance ; W/Derailment ·
[S22] W/Mean_effective_pressure · [S23] army-technology.com/projects/improved-ribbon-bridge-irb · [S24] W/Sonic_boom · [S25] W/Big_Muskie ; W/BigDog ·
[S26] W/UTIAS_Snowbird · [S27] W/Escalator ; W/Pneumatic_tube ; W/Jet_pack · [S28] W/Radar_horizon · [S29] W/Pressure_altitude ; W/Pitot_tube ·
[S30] W/NASA_Solar_Technology_Application_Readiness · [S31] safholland.com/in/en/products/holland-sk-s-3620 ; W/Fifth-wheel_coupling ; règlement UE
2018/862 (valeur D) · [S32] W/Wind_profile_power_law · [S33] W/Canon_obusier_de_12 ; W/Barlow%27s_formula ·
[S34] roundforge.com/winchfinder/winch/rough-country-12000-lb-steel-cable-winch-pro12000 · [S35] W/Hull_speed · [S36] W/Drag_coefficient ·
[S38] W/Torricelli%27s_law · [S39] spacecraft.ssl.umd.edu/academics/788XF24/788XF24L10.tracks.pdf (coefficient lu dans un extrait de recherche ; le
couple est mon calcul) · [S40] W/Bicycle_and_motorcycle_dynamics · [S41] W/Archard_equation
