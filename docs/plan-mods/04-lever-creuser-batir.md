# Étape 4. Lever, creuser, bâtir

> **But.** Mettre de grandes machines au travail sur le terrain. **Fini quand** une grue, un ascenseur et une pelle bâtissent un immeuble de
> trois étages.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO30](#mo30) Deux engins se touchent | gros | Un camion porte une voiture, deux wagons se cognent, une grue attrape sa charge. | [MO09](01-mecanique.md#mo09) |
| [MO31](#mo31) Câbles porteurs et remorques | gros | Tendre une corde entre deux choses qui bougent, et s'y fier. | [RN44](../plan-realisme-astral/04-machines.md), [MO30](04-lever-creuser-batir.md#mo30) |
| [MO32](#mo32) Vérins : huile, air et vis | gros | Pousser très fort, sur une petite course, et tenir. | [MO03](01-mecanique.md#mo03), [RN44](../plan-realisme-astral/04-machines.md) |
| [MO33](#mo33) Ressorts et lanceurs | petit | Jeter une balle de foin en haut du tas, ou une amarre sur l'autre rive. | [RN41](../plan-realisme-astral/04-machines.md), [MO19](02-travailler-la-matiere.md#mo19) |
| [MO34](#mo34) Ascenseurs et monte-charges | moyen | Monter dix étages sans échelle, et sans peur. | [RN44](../plan-realisme-astral/04-machines.md), [MO09](01-mecanique.md#mo09), [MO05](01-mecanique.md#mo05) |
| [MO35](#mo35) Creuser, faucher, abattre à la machine | gros | Un engin mord la roche, le champ ou la forêt, et en paie l'effort. | [MO09](01-mecanique.md#mo09), [MO22](03-deplacer-trier-commander.md#mo22), [MO11](02-travailler-la-matiere.md#mo11), [RN43](../plan-realisme-astral/04-machines.md), [RM38](../plan-realisme-astral/07-monde.md) |
| [MO36](#mo36) Le robot bâtisseur | gros | Refaire dans le monde un schéma que l'on a déjà monté de ses mains. | [MO26](03-deplacer-trier-commander.md#mo26), [MO27](03-deplacer-trier-commander.md#mo27) |

<a id="mo30"></a>

### MO30. Deux engins se touchent

*Gros.* Dépend de : [MO09](01-mecanique.md#mo09).

**But.** Un camion porte une voiture, deux wagons se cognent, une grue attrape sa charge.

**La loi.** Un choc garde la quantité de mouvement. Le frottement suit la loi de Coulomb, et l'énergie perdue plie ou casse.

**Ce qu'on fait.** Deux engins se traversent aujourd'hui. On ajoute leur contact : ils se poussent, se portent, se cognent et se cassent. Un
crochet, une barre, un boulon ou une amarre les lie et les délie. Un quai retient l'engin : une trémie s'ouvre au-dessus, un tuyau s'y
branche par un verrou, et il repart quand c'est fini. Un arbre à cardans passe l'effort de l'un à l'autre. Les bêtes, les objets, les
coffres et les machines restent à bord et y servent. Un boulon ou un cordon de soudure réunit deux engins en un. Les paires proches sont
trouvées par grille, et seules celles-là se calculent. Les engins qui se touchent ou se tiennent forment une île. Aujourd'hui, tous avancent
l'un après l'autre sur un seul fil ; deux îles pourront se calculer en même temps.

**D'où vient l'idée.** Create: Aeronautics, Valkyrien Skies, SpaceCraft (collisions, fusion), Trackwork. Étudié dans : la mécanique de
Create ([M48](audit-create-mecanique.md#m48), [M49](audit-create-mecanique.md#m49), [M50](audit-create-mecanique.md#m50)) ; les transports
et le monde ([B6](audit-transports-monde.md#b6)) ; SpaceCraft et l'espace ([M2](audit-spacecraft-et-espace.md#m2),
[M13](audit-spacecraft-et-espace.md#m13)) ; les véhicules de la suite Create ([A4](audit-suite-vehicules.md#a4),
[A6](audit-suite-vehicules.md#a6), [B1](audit-suite-vehicules.md#b1), [B2](audit-suite-vehicules.md#b2), [B4](audit-suite-vehicules.md#b4),
[B5](audit-suite-vehicules.md#b5), [C5](audit-suite-vehicules.md#c5), [C7](audit-suite-vehicules.md#c7), [C8](audit-suite-vehicules.md#c8),
[C9](audit-suite-vehicules.md#c9), [H1](audit-suite-vehicules.md#h1), [H2](audit-suite-vehicules.md#h2), [H3](audit-suite-vehicules.md#h3)).

**Fichiers.** `science/src/engin.rs`, `science/src/engin/corps.rs`, `science/src/engin/casse.rs`, `server/src/engins.rs`,
`server/src/engins_essais.rs`.

**Fini quand** ces essais passent :

- `deux_wagons_se_tamponnent` : la quantité de mouvement est la même avant et après, au millième.
- `un_engin_pose_sur_un_autre_y_reste` : sous la pente de frottement il ne glisse pas, au-delà il glisse.
- `une_remorque_suit` : attelée elle suit, dételée elle s'arrête.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Crochet de remorque et son anneau | Forge | 400 × 150 × 150 | acier 0,6 L | 4,7 kg |
| Barre d'attelage à ressort | Forge | 1 500 × 120 × 120 | acier 3,2 L | 25 kg |
| Quai à trémie et raccord à verrou | Atelier de montage | 2 500 × 1 500 × 3 500 | acier 50 L, bronze 1,2 L, cuir 0,2 L | 405 kg |
| Verrou tournant de conteneur | Centre d'usinage | 160 × 110 × 110 | acier 0,5 L | 3,9 kg |

<a id="mo31"></a>

### MO31. Câbles porteurs et remorques

*Gros.* Dépend de : [RN44](../plan-realisme-astral/04-machines.md), [MO30](04-lever-creuser-batir.md#mo30).

**But.** Tendre une corde entre deux choses qui bougent, et s'y fier.

**La loi.** Un câble pend de f = p·L² ÷ (8·T). Plus on le tend droit, plus il tire.

**Ce qu'on fait.** La corde d'un tambour est prévue ([RN44](../plan-realisme-astral/04-machines.md)). Ici, elle se tend entre deux points
libres : remorque, hauban, amarre, pont de corde, tyrolienne (on ne va jamais plus vite que la chute : 9,9 m/s pour cinq mètres),
téléphérique que l'on bâtit. Elle pend de son poids, s'use, et fouette quand elle casse. On y grimpe. Les télésièges du jeu tournent tout
seuls : ils reçoivent un moteur, un contrepoids et un câble qui a une tension.

**D'où vient l'idée.** Ropeways, Create: Aeronautics (cordes), Clockwork (treuils), Valkyrien Sails, Climbable Ropes, Ziplines. Étudié
dans : la mécanique de Create ([M11](audit-create-mecanique.md#m11)) ; les transports et le monde ([C1](audit-transports-monde.md#c1),
[C2](audit-transports-monde.md#c2), [C3](audit-transports-monde.md#c3), [C4](audit-transports-monde.md#c4),
[C8](audit-transports-monde.md#c8)) ; les véhicules de la suite Create ([C10](audit-suite-vehicules.md#c10),
[C11](audit-suite-vehicules.md#c11), [C12](audit-suite-vehicules.md#c12), [E8](audit-suite-vehicules.md#e8)).

**Fichiers.** `science/src/engin.rs`, `science/src/engin/corps.rs`, `server/src/engins.rs`, `server/src/telesieges.rs`,
`shared/src/cables.rs`, `science/src/exemples/levage.rs` (neuf, avec [RN44](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `un_cable_pend_de_son_poids` : la flèche mesurée est celle de la formule à 2 % près.
- `un_telepherique_paie_sa_montee` : le moteur prend le poids levé, moins celui qui descend.
- `une_amarre_casse_au_coup_de_vent` : trop courte ou trop mince, à la force que tient sa matière.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Échelle de corde de six mètres, roulée | Mains nues | 600 × 420 × 320 | chanvre 2,4 L, chêne 4,4 L | 5,3 kg |
| Grappin et vingt mètres de corde | Forge | 350 × 350 × 400 | acier 0,3 L, chanvre 2,3 L | 4,4 kg |
| Chariot de tyrolienne | Centre d'usinage | 250 × 120 × 300 | aluminium 0,3 L, acier 0,3 L | 3,2 kg |
| Poulie de renvoi de soixante centimètres | Fonderie | 600 × 600 × 150 | fonte 11 L, caoutchouc 0,8 L | 80 kg |
| Cabine à quatre places | Atelier de montage | 1 500 × 1 300 × 2 100 | aluminium 30 L, verre 20 L, acier 6,0 L | 180 kg |
| Pince de câble débrayable | Centre d'usinage | 500 × 250 × 250 | acier 2,5 L | 20 kg |
| Pylône de dix mètres | Sur le terrain | 2 500 × 2 500 × 10 000 | acier 140 L | 1,1 t |
| Passerelle suspendue de vingt mètres | Sur le terrain | 20 000 × 1 250 × 1 500 | chanvre 80 L, chêne 500 L | 420 kg |

<a id="mo32"></a>

### MO32. Vérins : huile, air et vis

*Gros.* Dépend de : [MO03](01-mecanique.md#mo03), [RN44](../plan-realisme-astral/04-machines.md).

**But.** Pousser très fort, sur une petite course, et tenir.

**La loi.** Une tige trop longue se plie avant de pousser : F = π²·E·I ÷ L². F = p·S : un piston de 10 cm sous 200 bars pousse 157 kN. Lever
dix tonnes à 10 cm par seconde prend 9,8 kW.

**Ce qu'on fait.** L'huile ne se comprime pas et tient la charge ; l'air se comprime et fait ressort. Il faut une pompe à engrenages ou à
pistons, un distributeur à tiroir, un clapet, un réservoir, des flexibles qui peuvent crever. La vis et son écrou marchent sans fluide. Ce
lot retire les derniers poussoirs de l'ancien jeu, qui reçoivent leur force de rien.

**D'où vient l'idée.** Create (pistons), Create: Hydraulics, PneumaticCraft, SpaceCraft (piston), Immersive Engineering (presse). Étudié
dans : la mécanique de Create ([M26](audit-create-mecanique.md#m26), [M44](audit-create-mecanique.md#m44)) ; l'industrie de la suite Create
([28](audit-suite-industrie.md#28)) ; les mods d'industrie ([J1](audit-industrie.md#j1)).

**Fichiers.** `science/src/fluides.rs`, `science/src/machine.rs`, `science/src/exemples/verins.rs` (neuf), `server/src/signal.rs`,
`shared/src/signal.rs`, `science/tests/fluides.rs`.

**Fini quand** ces essais passent :

- `deux_pistons_font_levier` : une section dix fois plus grande pousse dix fois plus fort et avance dix fois moins.
- `un_verin_tient_sans_pompe` : clapet fermé, la charge ne redescend pas ; flexible crevé, elle tombe.
- `l_air_fait_ressort` : la même charge sur de l'air s'enfonce, selon la loi des gaz.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Cric à vis de cinq tonnes | Forge | 200 × 200 × 400 | acier 1,5 L | 12 kg |
| Vérin à huile, 100 mm sur 50 cm de course | Centre d'usinage | 800 × 140 × 140 | acier 5,0 L | 39 kg |
| Vérin à air, 50 mm sur 20 cm de course | Centre d'usinage | 380 × 65 × 65 | aluminium 0,4 L, acier 0,2 L | 2,7 kg |
| Pompe à engrenages | Centre d'usinage | 200 × 140 × 140 | fonte 1,6 L, acier 0,4 L | 15 kg |
| Pompe à main à deux vitesses | Forge | 700 × 160 × 200 | acier 1,8 L | 14 kg |
| Distributeur à tiroir | Centre d'usinage | 250 × 120 × 110 | fonte 1,4 L, acier 0,3 L | 12 kg |
| Flexible tressé de deux mètres | Presse à pneus | 2 000 × 30 × 30 | caoutchouc 0,6 L, acier 0,2 L | 2,1 kg |
| Groupe de pression de vingt litres | Atelier de montage | 700 × 450 × 650 | acier 6,0 L, fonte 3,0 L, cuivre 1,0 L, huile 20 L | 96 kg |

<a id="mo33"></a>

### MO33. Ressorts et lanceurs

*Petit.* Dépend de : [RN41](../plan-realisme-astral/04-machines.md), [MO19](02-travailler-la-matiere.md#mo19).

**But.** Jeter une balle de foin en haut du tas, ou une amarre sur l'autre rive.

**La loi.** Lancer à 32 m demande 17,7 m/s, soit 157 J par kilo, et seize fois le poids si la poussée ne dure qu'un mètre : bon pour un sac,
pas pour quelqu'un.

**Ce qu'on fait.** Ressort, contrepoids, rouleaux rapides ou air comprimé donnent l'élan. La charge quitte le bras ou le tube, et vole selon
son poids et l'air. Le lanceur du jeu se sert seul de ce qu'on lui met, sans ressort ni énergie : il reçoit les siens. Personne ne se fait
lancer.

**D'où vient l'idée.** Create (éjecteur, lance-patates, déployeur). Étudié dans : la mécanique de Create
([M35](audit-create-mecanique.md#m35)) ; la logistique et les trains de Create ([A6](audit-create-logistique-trains.md#a6)).

**Fichiers.** `server/src/lanceur.rs`, `science/src/machine.rs`, `science/src/engin/flot.rs`, `science/src/exemples/levage.rs` (neuf, avec
[RN44](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `un_contrepoids_lance_sa_charge` : cinq cents kilos qui tombent de deux mètres envoient vingt kilos à cinquante mètres, à 20 % près.
- `sans_ressort_arme_rien_ne_part` : et le ressort rend ce qu'on lui a donné, moins ses pertes.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Bascule à contrepoids | Atelier de montage | 4 000 × 1 500 × 3 000 | chêne 250 L, granite 190 L, acier 2,0 L | 695 kg |
| Lanceur à deux rouleaux | Atelier de montage | 900 × 700 × 800 | acier 6,0 L, caoutchouc 4,0 L, cuivre 1,2 L | 62 kg |
| Lance-amarre à air | Centre d'usinage | 1 200 × 200 × 200 | acier 1,1 L, laiton 0,1 L | 9,5 kg |

<a id="mo34"></a>

### MO34. Ascenseurs et monte-charges

*Moyen.* Dépend de : [RN44](../plan-realisme-astral/04-machines.md), [MO09](01-mecanique.md#mo09), [MO05](01-mecanique.md#mo05).

**But.** Monter dix étages sans échelle, et sans peur.

**La loi.** Le contrepoids pèse la cabine plus la moitié de la charge : une tonne de charge dans une cabine d'une tonne, à 1 m/s, prend
alors 5,4 kW au lieu de 19,6.

**Ce qu'on fait.** Cabine, guides, contrepoids, câble sur poulie à gorge, frein qui se ferme quand le courant manque, parachute dont les
mâchoires serrent les guides si la cabine s'emballe, portes qui se verrouillent, boutons et relais. La cabine du jeu, qui saute d'un étage à
l'autre (`prendre_l_ascenseur`), disparaît.

**D'où vient l'idée.** Create (ascenseur), Create: Escalated, Elevator mods. Étudié dans : la mécanique de Create
([M46](audit-create-mecanique.md#m46)) ; la logistique et les trains de Create ([A12](audit-create-logistique-trains.md#a12)) ; les
transports et le monde ([C6](audit-transports-monde.md#c6)).

**Fichiers.** `science/src/exemples/levage.rs` (neuf, avec [RN44](../plan-realisme-astral/04-machines.md)), `server/src/gens.rs`,
`server/src/engins.rs`, `client/src/engins.rs`.

**Fini quand** ces essais passent :

- `le_contrepoids_allege_le_moteur` : la puissance mesurée est celle du calcul à 10 % près.
- `cable_coupe_la_cabine_s_arrete` : en moins d'un mètre, et personne n'est blessé.
- `la_porte_ne_s_ouvre_pas_sur_le_vide` : sans cabine derrière, elle reste fermée.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Cabine pour huit personnes | Atelier de montage | 1 100 × 1 400 × 2 200 | acier 40 L, chêne 50 L, caoutchouc 5,0 L | 355 kg |
| Contrepoids à gueuses | Atelier de montage | 900 × 250 × 2 500 | fonte 100 L, acier 8,0 L | 785 kg |
| Parachute à coins | Centre d'usinage | 400 × 250 × 250 | acier 3,0 L | 24 kg |
| Treuil à poulie de traction | Atelier de montage | 1 200 × 700 × 900 | fonte 50 L, acier 20 L, cuivre 6,0 L | 570 kg |
| Porte palière à verrou | Atelier de montage | 900 × 60 × 2 100 | acier 5,0 L | 39 kg |
| Guide de quatre mètres | Atelier de montage | 4 000 × 70 × 65 | acier 4,1 L | 32 kg |

<a id="mo35"></a>

### MO35. Creuser, faucher, abattre à la machine

*Gros.* Dépend de : [MO09](01-mecanique.md#mo09), [MO22](03-deplacer-trier-commander.md#mo22), [MO11](02-travailler-la-matiere.md#mo11),
[RN43](../plan-realisme-astral/04-machines.md), [RM38](../plan-realisme-astral/07-monde.md).

**But.** Un engin mord la roche, le champ ou la forêt, et en paie l'effort.

**La loi.** Creuser la roche à la grande machine coûte de 15 à 130 MJ par mètre cube, selon la roche et l'étude
([Brenner](https://cris.unibo.it/retrieve/5bb899e1-c0ab-435d-a9f3-2a049c4388b8/BBT_Deniz_Paper.pdf)). Un tunnel de trois mètres qui avance
de deux mètres par heure à 50 MJ/m³ prend 200 kW.

**Ce qu'on fait.** Un outil porté par un engin mord ce qu'il touche. L'effort renvoie l'engin : trop léger, il recule. Godet, drague,
roue-pelle, fraise, tunnelier, marteau, barre de coupe, soc, scie d'abattage, rouleau. Les déblais sortent en vrais kilos, dans un godet ou
sur une bande, et prennent une fois et demie la place du trou. Le rouleau tasse : la route roule mieux, la terre boit moins. Rien ne
disparaît, et la voûte se soutient ([RM38](../plan-realisme-astral/07-monde.md)). Un mouton de fonte bat les pieux d'un pont. Le tunnelier
pose son anneau de béton derrière lui.

**D'où vient l'idée.** Create (foreuse, scie, moissonneuse, charrue, rouleau), SpaceCraft (foreuse), Ore Excavation, Immersive Petroleum,
MineColonies. Étudié dans : la mécanique de Create ([M24](audit-create-mecanique.md#m24), [M25](audit-create-mecanique.md#m25),
[M51](audit-create-mecanique.md#m51), [M52](audit-create-mecanique.md#m52), [M54](audit-create-mecanique.md#m54)) ; l'industrie de la suite
Create ([30](audit-suite-industrie.md#30)) ; les transports et le monde ([A14](audit-transports-monde.md#a14),
[E3](audit-transports-monde.md#e3)) ; les mods d'industrie ([A2](audit-industrie.md#a2)).

**Fichiers.** `science/src/broyage.rs` (neuf, avec [MO12](02-travailler-la-matiere.md#mo12)), `science/src/engin/sol.rs`,
`server/src/engins.rs`, `server/src/tas.rs`, `server/src/farm.rs`, `server/src/arbres.rs`.

**Fini quand** ces essais passent :

- `creuser_coute_sa_roche` : l'énergie par mètre cube suit la dureté, du sable au granite.
- `trop_leger_l_engin_recule` : la même tête sur un châssis deux fois plus lourd avance.
- `les_deblais_pesent_le_trou` : un mètre cube en place donne un mètre cube et demi de tas, à la même masse.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Tarière de trente centimètres | Forge | 2 000 × 300 × 300 | acier 5,0 L | 39 kg |
| Marteau-piqueur à air | Centre d'usinage | 700 × 250 × 150 | acier 3,2 L | 25 kg |
| Godet de cinq cents litres | Atelier de montage | 1 000 × 900 × 900 | acier 22 L | 175 kg |
| Barre de coupe de deux mètres | Forge | 2 000 × 150 × 80 | acier 6,0 L | 47 kg |
| Roue-pelle à huit godets | Atelier de montage | 2 000 × 2 000 × 600 | acier 80 L | 630 kg |
| Rouleau compacteur | Atelier de montage | 1 500 × 1 200 × 1 200 | acier 143 L | 1,1 t |
| Griffe à grumes | Atelier de montage | 1 200 × 700 × 1 100 | acier 20 L | 155 kg |
| Tête de tunnelier de trois mètres | Sur le terrain | 3 000 × 3 000 × 800 | acier 900 L, tungstene 3,0 L | 7,1 t |

<a id="mo36"></a>

### MO36. Le robot bâtisseur

*Gros.* Dépend de : [MO26](03-deplacer-trier-commander.md#mo26), [MO27](03-deplacer-trier-commander.md#mo27).

**But.** Refaire dans le monde un schéma que l'on a déjà monté de ses mains.

**La loi.** Chaque bloc posé paie son levage : 26 kJ pour monter un bloc de pierre d'un mètre, soit 26 secondes à un kilowatt.

**Ce qu'on fait.** L'ombre du schéma se montre aussi sur le terrain, étape par étape, comme à l'atelier. Un portique, une grue ou un bras
sur chenilles pose alors les blocs un par un : vraies matières prises dans ses caisses, vraie portée, vraie vitesse. Ce n'est pas un « tout
construire » : sans matière, sans courant ou hors de portée, rien ne se pose. À décider par Louis (décision 2).

**D'où vient l'idée.** Create (canon à plans), Create: Construction Robots, Pattern Schematics, Litematica, SpaceCraft (projecteur,
Spacebuild, robot-printer). Étudié dans : la mécanique de Create ([M47](audit-create-mecanique.md#m47),
[M55](audit-create-mecanique.md#m55)) ; la logistique et les trains de Create ([E2](audit-create-logistique-trains.md#e2)) ; les mods
d'industrie ([N2](audit-industrie.md#n2)) ; SpaceCraft et l'espace ([M3](audit-spacecraft-et-espace.md#m3)).

**Fichiers.** `server/src/batisseurs.rs` (neuf), `server/src/ateliers.rs`, `client/src/batir.rs`, `client/src/postes/batisse.rs`,
`science/src/exemples/bras.rs` (neuf, avec [MO26](03-deplacer-trier-commander.md#mo26)).

**Fini quand** ces essais passent :

- `le_portique_pose_un_mur` : bloc par bloc, dans l'ordre des étapes, à l'heure que donne son moteur.
- `sans_matiere_rien_ne_se_pose` : il attend et dit ce qui manque.
- `le_robot_attend_la_premiere_main` : un schéma jamais monté par son propriétaire est refusé.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Portique bâtisseur de huit mètres | Atelier de montage | 8 000 × 8 000 × 6 000 | acier 600 L, cuivre 20 L | 4,9 t |
| Pince à blocs, trois tonnes | Atelier de montage | 1 400 × 1 200 × 900 | acier 20 L, caoutchouc 2,0 L | 160 kg |
| Magasin à blocs roulant | Atelier de montage | 2 500 × 1 500 × 1 500 | acier 50 L, chêne 200 L | 530 kg |
| Tête à mortier | Atelier de montage | 700 × 500 × 900 | acier 4,0 L, caoutchouc 2,0 L | 33 kg |
