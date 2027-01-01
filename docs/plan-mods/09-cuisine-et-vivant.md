# Étape 9. Cuisine et vivant

> **But.** Nourrir un village avec de vrais métiers. **Fini quand** du champ à l'assiette, une auberge sert vingt couverts dont chaque
> aliment a son histoire.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO74](#mo74) Pain, pâtes et four | moyen | Un pain levé, et toute la famille : galettes, pizzas, nouilles, biscuits. | [MO17](02-travailler-la-matiere.md#mo17), [RV38](../plan-realisme-astral/06-vivant.md), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO75](#mo75) Bière, vin, vinaigre et alambic | gros | Garder une récolte en bouteille, et laver une plaie. | [MO18](02-travailler-la-matiere.md#mo18), [RV39](../plan-realisme-astral/06-vivant.md) |
| [MO76](#mo76) Lait, huile, sucre, cacao, café et thé | moyen | Transformer ce que donnent la bête et la plante. | [MO18](02-travailler-la-matiere.md#mo18), [MO14](02-travailler-la-matiere.md#mo14), [RV39](../plan-realisme-astral/06-vivant.md) |
| [MO77](#mo77) La cuisine équipée et l'auberge | moyen | Nourrir vingt personnes, et en vivre. | [RV38](../plan-realisme-astral/06-vivant.md), [RV48](../plan-realisme-astral/06-vivant.md), [MO29](03-deplacer-trier-commander.md#mo29) |
| [MO78](#mo78) Vergers, greffe, serres et arrosage | gros | Des fruits toute l'année, et de l'eau seulement où il faut. | [RV40](../plan-realisme-astral/06-vivant.md), [RV41](../plan-realisme-astral/06-vivant.md), [RN45](../plan-realisme-astral/04-machines.md) |
| [MO79](#mo79) Abeilles, champignons et poissons | moyen | Miel, cire, champignons et truites, sans rien inventer. | [RV43](../plan-realisme-astral/06-vivant.md), [RV44](../plan-realisme-astral/06-vivant.md), [MO19](02-travailler-la-matiere.md#mo19) |
| [MO80](#mo80) La ferme à la machine | moyen | Cultiver dix hectares au lieu d'un potager. | [MO35](04-lever-creuser-batir.md#mo35), [MO57](07-vehicules.md#mo57), [RV43](../plan-realisme-astral/06-vivant.md), [RV45](../plan-realisme-astral/06-vivant.md) |

<a id="mo74"></a>

### MO74. Pain, pâtes et four

*Moyen.* Dépend de : [MO17](02-travailler-la-matiere.md#mo17), [RV38](../plan-realisme-astral/06-vivant.md),
[RS27](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Un pain levé, et toute la famille : galettes, pizzas, nouilles, biscuits.

**La loi.** Cent parts de farine, soixante-cinq d'eau, deux de sel. Le levain double en deux à quatre heures vers 25 °C. La mie finit à 96
ou 100 °C ([mesures](https://core.ac.uk/download/223000071.pdf)), la croûte brunit au-delà de 130, et le pain perd environ 10 % de son poids
([cuisson](https://www.chemistryviews.org/?p=40606)).

**Ce qu'on fait.** La pâte garde sa composition ([MO17](02-travailler-la-matiere.md#mo17)), son gaz et sa force. Le levain est vivant : on
le nourrit, il dort au froid. Trop levée, elle retombe. Four banal, four à pizza, plaque, vapeur. Les pâtes se laminent, se tréfilent et se
sèchent. Le seigle, le maïs et le riz ne lèvent pas comme le blé. Le tandoor est une jarre de terre enterrée : le pain colle à sa paroi.

**D'où vient l'idée.** Farmer's Delight, Create (pâte), Cuisine, Ratatouille, Croptopia, Bakery, TerraFirmaCraft. Étudié dans : la cuisine
et le vivant ([A7](audit-vivant.md#a7)).

**Fichiers.** `science/src/vivant/aliment.rs`, `science/src/vivant/conserve.rs`, `server/src/cuisson.rs`, `shared/src/cuisson.rs`,
`shared/src/aliments.rs`, `client/src/postes/four.rs`.

**Fini quand** ces essais passent :

- `la_pate_leve_selon_la_chaleur` : deux fois plus vite à 27 qu'à 20 °C, et s'effondre si on l'oublie.
- `le_pain_perd_son_eau` : un kilo de pâte donne environ 900 g de pain.
- `sans_sel_ni_levain_c_est_une_galette` : et cela nourrit quand même.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Maie à pétrir | Établi | 1 200 × 500 × 800 | chêne 60 L | 42 kg |
| Four à pain de briques | Sur le terrain | 2 250 × 2 250 × 1 625 | brique 3,2 m³, argile 600 L | 7,2 t |
| Pelle à enfourner | Établi | 1 800 × 300 × 20 | pin 2,2 L | 1,1 kg |
| Laminoir à pâtes | Centre d'usinage | 250 × 200 × 160 | acier 0,6 L | 4,7 kg |
| Pierre à cuire | Taille de pierre | 400 × 400 × 25 | grès 4,0 L | 9,2 kg |

<a id="mo75"></a>

### MO75. Bière, vin, vinaigre et alambic

*Gros.* Dépend de : [MO18](02-travailler-la-matiere.md#mo18), [RV39](../plan-realisme-astral/06-vivant.md).

**But.** Garder une récolte en bouteille, et laver une plaie.

**La loi.** Un gramme de sucre donne au mieux 0,51 g d'alcool ; 17 g de sucre par litre font un degré. L'alambic monte vers 78 °C et ne
dépasse pas 96 %.

**Ce qu'on fait.** Le noyau sait déjà fermenter, mais aucune cuve n'est posée dans le monde : [RV39](../plan-realisme-astral/06-vivant.md)
la pose, ce lot lui donne son métier. Maltage, brassage à 65 °C, houblon, levures, cuves, tonneaux, bouteilles. Le vin suit l'année et le
cépage. Le vinaigre naît au contact de l'air. L'alambic du jeu suit encore de vieilles règles : il passe au noyau, avec la tête toxique
qu'on jette. L'alcool sert aussi à soigner, à brûler et à dissoudre. Boire ralentit, rend malade et donne soif : aucun bonus.

**D'où vient l'idée.** Brewin' and Chewin', Vinery, Brewery, Growthcraft, Kaleidoscope Tavern, Create: Garnished. Étudié dans : la cuisine
et le vivant ([C1](audit-vivant.md#c1), [C2](audit-vivant.md#c2), [C3](audit-vivant.md#c3)).

**Fichiers.** `science/src/vivant/conserve.rs`, `science/src/substances.rs`, `science/src/fluides.rs`, `server/src/vivres.rs`,
`server/src/organisme.rs`, `shared/src/potion.rs`.

**Fini quand** ces essais passent :

- `le_sucre_devient_alcool_et_gaz` : à masse égale, et la cuve fermée monte en pression.
- `l_alambic_ne_depasse_pas_96` : même après dix passages.
- `le_vin_ouvert_tourne` : en vinaigre, en quelques semaines.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Cuve de brassage de cent litres | Établi | 600 × 600 × 700 | cuivre 3,5 L | 31 kg |
| Alambic de cinquante litres | Établi | 1 400 × 600 × 1 300 | cuivre 1,9 L, étain 0,1 L | 18 kg |
| Barrique de 225 litres | Établi | 950 × 700 × 700 | chêne 65 L, acier 0,6 L | 50 kg |
| Bouchonneuse à levier | Moule de sable | 400 × 300 × 900 | fonte 1,6 L, acier 0,8 L | 18 kg |
| Densimètre | Taille de pierre | 250 × 20 × 20 | verre 12 mL, plomb 1 mL | 41 g |

<a id="mo76"></a>

### MO76. Lait, huile, sucre, cacao, café et thé

*Moyen.* Dépend de : [MO18](02-travailler-la-matiere.md#mo18), [MO14](02-travailler-la-matiere.md#mo14),
[RV39](../plan-realisme-astral/06-vivant.md).

**But.** Transformer ce que donnent la bête et la plante.

**La loi.** Un kilo de beurre prend 20 à 25 L de lait. Cent kilos de lait donnent 10 à 28 kg de fromage selon la sorte, et le reste est du
petit-lait ([FAO](https://www.fao.org/4/t0251e/T0251E13.htm)). Le chocolat se tempère à 31 ou 32 °C. Le café se torréfie vers 200 à 230 °C.

**Ce qu'on fait.** Écrémer, baratter, cailler, affiner (le fromage existe) ; presser l'olive et le tournesol ; cuire le jus de canne et de
betterave, blanchir à la chaux ; fermenter, griller, broyer et mouler le cacao ; sécher et rouler le thé ; faire du savon avec la graisse
restante. Chaque geste est un lot déjà là : presser, broyer, chauffer, mouler. Le lait de soja caille en tofu. Le lait se concentre à feu
doux, ou sous vide.

**D'où vient l'idée.** Farm & Charm, Meadow, Create (chocolat, miel), Croptopia, Create: Central Kitchen, Herbal Brews. Étudié dans : la
cuisine et le vivant ([A10](audit-vivant.md#a10), [A11](audit-vivant.md#a11), [B1](audit-vivant.md#b1), [B2](audit-vivant.md#b2)).

**Fichiers.** `server/src/fromage.rs`, `science/src/vivant/aliment.rs`, `science/src/vivant/conserve.rs`, `shared/src/aliments.rs`,
`shared/src/cuisson.rs`.

**Fini quand** ces essais passent :

- `le_beurre_vient_de_la_creme` : et le petit-lait garde le reste, au gramme près.
- `un_chocolat_mal_tempere_blanchit` : et fond entre les doigts.
- `le_sucre_se_fait_de_son_jus` : 15 % du poids de la canne, pas plus.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Baratte à manivelle | Établi | 600 × 450 × 900 | chêne 20 L, acier 0,3 L | 16 kg |
| Presse à fromage à levier | Établi | 1 800 × 500 × 1 000 | chêne 50 L, granite 12 L | 67 kg |
| Meule à cacao | Taille de pierre | 700 × 700 × 900 | granite 30 L, acier 10 L | 160 kg |
| Torréfacteur de cinq kilos | Atelier de montage | 1 000 × 600 × 1 200 | acier 8,0 L, fonte 4,0 L | 92 kg |
| Moulin à canne à trois rouleaux | Fonderie | 1 200 × 900 × 1 300 | fonte 80 L, acier 15 L | 695 kg |
| Moule à tablettes | Établi | 300 × 200 × 20 | étain 0,2 L | 1,5 kg |
| Moulin à café | Établi | 180 × 150 × 250 | chêne 1,0 L, acier 0,2 L | 2,3 kg |

<a id="mo77"></a>

### MO77. La cuisine équipée et l'auberge

*Moyen.* Dépend de : [RV38](../plan-realisme-astral/06-vivant.md), [RV48](../plan-realisme-astral/06-vivant.md),
[MO29](03-deplacer-trier-commander.md#mo29).

**But.** Nourrir vingt personnes, et en vivre.

**La loi.** Un repas apporte 2,5 à 3,5 MJ ; une assiette chaude tombe sous 60 °C en dix minutes, et là les microbes reprennent.

**Ce qu'on fait.** Plan de travail, évier, hotte, friteuse, plancha, hachoir, batteur, chambre froide : tout est à monter et à brancher. Une
cuisine se mène à plusieurs, avec des bons et des plats qui attendent. Les habitants viennent, commandent, paient, et se souviennent d'une
intoxication. La cuisine automatique suit [MO29](03-deplacer-trier-commander.md#mo29) : trancher, doser, cuire, dresser, sans sauter une
minute de cuisson.

**D'où vient l'idée.** Create: Central Kitchen, Slice & Dice, Create: Cafe, Cooking for Blockheads, Bountiful Fares, Farmer's Delight.
Étudié dans : la cuisine et le vivant ([A2](audit-vivant.md#a2), [A4](audit-vivant.md#a4), [A6](audit-vivant.md#a6),
[L](audit-vivant.md#l)).

**Fichiers.** `server/src/gens.rs`, `server/src/cuisson.rs`, `server/src/vivres.rs`, `client/src/postes/four.rs`, `shared/src/cuisson.rs`,
`shared/src/usa/machines.rs`.

**Fini quand** ces essais passent :

- `un_plat_attend_et_refroidit` : servi trop tard, il revient.
- `une_intoxication_a_une_cause` : la viande laissée à 20 °C six heures, retrouvée dans le registre.
- `la_cuisine_suit_le_bon` : vingt couverts sans un plat oublié.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Hachoir à manivelle | Moule de sable | 250 × 200 × 300 | fonte 0,9 L | 6,5 kg |
| Plaque de cuisson en fonte | Moule de sable | 700 × 450 × 60 | fonte 6,0 L | 43 kg |
| Friteuse de dix litres | Établi | 450 × 300 × 350 | acier 1,2 L, cuivre 0,1 L | 10 kg |
| Tournebroche à poids | Forge | 1 200 × 400 × 900 | acier 1,6 L, plomb 0,7 L | 20 kg |
| Hotte et son conduit | Établi | 1 500 × 800 × 900 | acier 2,4 L | 19 kg |
| Monte-plat à contrepoids | Atelier de montage | 600 × 600 × 2 800 | pin 50 L, acier 4,0 L, fonte 3,0 L | 78 kg |

<a id="mo78"></a>

### MO78. Vergers, greffe, serres et arrosage

*Gros.* Dépend de : [RV40](../plan-realisme-astral/06-vivant.md), [RV41](../plan-realisme-astral/06-vivant.md),
[RN45](../plan-realisme-astral/04-machines.md).

**But.** Des fruits toute l'année, et de l'eau seulement où il faut.

**La loi.** Un pommier greffé donne au bout de trois à cinq ans. Une culture boit 3 à 6 mm d'eau par jour en été, soit 30 à 60 m³ à
l'hectare.

**Ce qu'on fait.** Greffe, taille, pollinisation, gel de printemps, calibre. La serre garde la chaleur du soleil selon ses vitres et ses
fuites ; on l'aère, on l'ombre, on la chauffe. Goutte à goutte, aspersion, programmateur, culture en pots et sur eau nourrie. Le croisement
suit `heredite` : deux parents, des chances, des années. Rien ne pousse en un clic.

**D'où vient l'idée.** Productive Trees, Forestry, AgriCraft, Farmer's Delight, Create: Integrated Farming, FirmaLife, Botany Pots. Étudié
dans : la cuisine et le vivant ([F1](audit-vivant.md#f1), [F3](audit-vivant.md#f3)).

**Fichiers.** `science/src/vivant/plante.rs`, `science/src/vivant/heredite.rs`, `science/src/vivant/sol.rs`, `server/src/verger.rs`,
`server/src/croissance.rs`, `server/src/farm.rs`.

**Fini quand** ces essais passent :

- `la_greffe_garde_la_variete` : un pépin donne autre chose, une greffe la même pomme.
- `la_serre_gagne_dix_degres` : au soleil d'hiver, et les perd la nuit si on l'ouvre.
- `le_goutte_a_goutte_economise` : moitié moins d'eau pour la même récolte.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Greffoir et ses liens | Forge | 180 × 25 × 15 | acier 10 mL, chêne 20 mL | 92 g |
| Échelle de cueillette | Établi | 3 500 × 500 × 80 | pin 12 L | 6,0 kg |
| Serre de douze mètres carrés | Sur le terrain | 4 000 × 3 000 × 2 500 | pin 350 L, verre 180 L | 625 kg |
| Arroseur tournant | Centre d'usinage | 250 × 250 × 200 | laiton 0,1 L | 1,3 kg |
| Ligne de goutteurs de vingt mètres | Presse à pneus | 500 × 500 × 100 | caoutchouc 1,6 L | 1,5 kg |
| Bac de culture sur eau | Établi | 2 000 × 1 000 × 250 | pin 30 L, caoutchouc 3,0 L | 18 kg |

<a id="mo79"></a>

### MO79. Abeilles, champignons et poissons

*Moyen.* Dépend de : [RV43](../plan-realisme-astral/06-vivant.md), [RV44](../plan-realisme-astral/06-vivant.md),
[MO19](02-travailler-la-matiere.md#mo19).

**But.** Miel, cire, champignons et truites, sans rien inventer.

**La loi.** Une ruche compte 15 000 à 60 000 abeilles et laisse en moyenne 16 kg de miel par an
([données mondiales](https://www.nature.com/articles/s41598-022-25290-3)). Le nectar passe de 80 à 18 % d'eau.

**Ce qu'on fait.** Ruche à cadres, essaimage, hiver, maladie, enfumoir, extracteur. Les vergers voisins donnent plus. Champignonnière sur
paille ou sur souche, dans le noir et l'humidité. Bassin : oxygène, chaleur, déchets, nourriture ; trop serré, tout meurt en une nuit. Une
abeille ne fait pas de diamant.

**D'où vient l'idée.** Productive Bees, Resourceful Bees, Forestry, Aquaculture, Create: Egg Production, Fungal mods. Étudié dans : la
cuisine et le vivant ([I1](audit-vivant.md#i1)).

**Fichiers.** `server/src/nouka.rs`, `server/src/etable.rs`, `science/src/vivant/bete.rs`, `science/src/vivant/plante.rs`,
`server/src/peche.rs`.

**Fini quand** ces essais passent :

- `la_ruche_suit_les_fleurs` : sans fleurs à deux kilomètres, elle dépérit ; sans 15 à 25 kg de réserves, elle ne passe pas l'hiver.
- `le_bassin_manque_d_air_la_nuit` : au-delà d'une charge, et l'aérateur le sauve.
- `la_paille_rend_ses_champignons` : un cinquième de son poids, puis plus rien.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Ruche à dix cadres | Établi | 500 × 450 × 500 | pin 28 L, cire 0,5 L, acier 0,1 L | 15 kg |
| Enfumoir | Établi | 250 × 150 × 280 | acier 0,1 L, cuir 0,3 L, pin 0,2 L | 1,3 kg |
| Extracteur à miel | Établi | 600 × 600 × 900 | acier 2,8 L | 22 kg |
| Bassin à truites de dix mètres cubes | Sur le terrain | 4 000 × 3 000 × 1 250 | béton 2,6 m³ | 6,0 t |
| Aérateur à palettes | Atelier de montage | 1 500 × 900 × 700 | acier 4,0 L, pin 20 L, cuivre 0,8 L | 49 kg |

<a id="mo80"></a>

### MO80. La ferme à la machine

*Moyen.* Dépend de : [MO35](04-lever-creuser-batir.md#mo35), [MO57](07-vehicules.md#mo57), [RV43](../plan-realisme-astral/06-vivant.md),
[RV45](../plan-realisme-astral/06-vivant.md).

**But.** Cultiver dix hectares au lieu d'un potager.

**La loi.** La terre résiste de 52 à 142 kPa ([mesures de Rothamsted](https://agris.fao.org/search/en/records/65df5fe44c5aef494fe225e9)) : à
25 cm de fond, 13 à 35 kN par mètre de large. Un tracteur de cent chevaux tire trois socs. Un cheval tient 12 à 14 % de son poids toute la
journée, un bœuf 10 à 12 % ([FAO](https://www.fao.org/4/w0613t/w0613T0g.htm)). Un œuf de poule éclôt en 21 jours à 37,7 °C.

**Ce qu'on fait.** Charrue, herse, semoir, épandeur, faucheuse, presse à balles, moissonneuse, remorque : des outils de
[MO35](04-lever-creuser-batir.md#mo35) attelés aux engins de [MO57](07-vehicules.md#mo57). Trayeuse à vide, couveuse, abreuvoir,
distributeur de grain, racleur, silo. Les roues tassent la terre, et la pluie arrête le chantier. La bête reste une bête : elle se soigne,
se repose et s'attache. Le cheval de trait se ferre : un fer forgé à chaud, cloué dans la corne, à refaire quand elle a poussé.

**D'où vient l'idée.** Create (moissonneuse), Create: Integrated Farming, Overhauled Livestock, Hatchery, Immersive Vehicles, AgriCraft.
Étudié dans : la mécanique de Create ([M52](audit-create-mecanique.md#m52), [M53](audit-create-mecanique.md#m53)) ; les transports et le
monde ([B6](audit-transports-monde.md#b6), [D3](audit-transports-monde.md#d3)).

**Fichiers.** `server/src/farm.rs`, `server/src/champs.rs`, `server/src/etable.rs`, `science/src/vivant/sol.rs`,
`science/src/exemples/agricoles.rs` (neuf), `server/src/engins.rs`.

**Fini quand** ces essais passent :

- `la_moissonneuse_perd_trois_pour_cent` : le reste est en trémie, au kilo près.
- `la_couveuse_donne_ses_poussins` : 21 jours, et une panne d'une nuit les perd.
- `trop_de_passages_tassent_la_terre` : la récolte suivante baisse.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Charrue à deux socs | Forge | 2 200 × 900 × 1 200 | acier 20 L | 155 kg |
| Semoir à dix rangs | Atelier de montage | 2 500 × 1 600 × 1 300 | acier 35 L, pin 80 L | 315 kg |
| Épandeur à deux disques | Atelier de montage | 1 400 × 1 200 × 1 100 | acier 20 L | 155 kg |
| Presse à balles | Atelier de montage | 5 000 × 2 300 × 1 700 | acier 180 L, fonte 20 L, caoutchouc 30 L | 1,6 t |
| Moissonneuse-batteuse de trois mètres | Atelier de montage | 7 000 × 3 000 × 3 200 | acier 550 L, fonte 90 L, caoutchouc 200 L, verre 20 L | 5,2 t |
| Couveuse de cent œufs | Établi | 700 × 600 × 500 | pin 20 L, verre 1,0 L, cuivre 0,1 L | 13 kg |
| Trayeuse à pot | Centre d'usinage | 500 × 400 × 600 | acier 1,8 L, caoutchouc 0,8 L | 15 kg |
| Abreuvoir à niveau constant | Moule de sable | 300 × 250 × 200 | fonte 1,2 L | 8,6 kg |
