# Étape 8. L'espace

> **But.** Quitter la Terre, y vivre, et en revenir. **Fini quand** un équipage de deux va sur la Lune, y passe trois jours, et rentre
> vivant.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO65](#mo65) Le moteur-fusée à liquides | gros | Allumer, régler, couper et rallumer un moteur de fusée. | [MO52](06-grande-industrie.md#mo52), [MO44](06-grande-industrie.md#mo44), [MO46](06-grande-industrie.md#mo46) |
| [MO66](#mo66) Guider une fusée | gros | Aller où l'on veut, et pas seulement en haut. | [MO62](07-vehicules.md#mo62), [MO65](08-espace.md#mo65) |
| [MO67](#mo67) Rentrer et se poser | gros | Revenir vivant. | [MO66](08-espace.md#mo66), [RV46](../plan-realisme-astral/06-vivant.md) |
| [MO68](#mo68) Vivre dans le vide | gros | Respirer, ne pas geler, ne pas cuire, et sortir par un sas. | [RN46](../plan-realisme-astral/04-machines.md), [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md), [RV51](../plan-realisme-astral/06-vivant.md) |
| [MO69](#mo69) S'amarrer et bâtir en orbite | gros | Monter une station morceau par morceau. | [MO30](04-lever-creuser-batir.md#mo30), [MO66](08-espace.md#mo66), [MO68](08-espace.md#mo68) |
| [MO70](#mo70) Satellites | moyen | Parler, voir et se repérer de très haut. | [MO66](08-espace.md#mo66), [RC34](../plan-realisme-astral/05-parole-et-societe.md), [RN54](../plan-realisme-astral/04-machines.md), [MO02](01-mecanique.md#mo02) |
| [MO71](#mo71) La Lune | gros | Y aller en trois jours, y marcher, et en revenir. | [MO67](08-espace.md#mo67), [MO68](08-espace.md#mo68) |
| [MO72](#mo72) Produire hors de la Terre | gros | Rester, au lieu de seulement passer. | [MO71](08-espace.md#mo71), [MO49](06-grande-industrie.md#mo49), [MO53](06-grande-industrie.md#mo53) |
| [MO73](#mo73) Mars et les astéroïdes | gros | Le grand voyage. | [MO72](08-espace.md#mo72), [MO66](08-espace.md#mo66) |

<a id="mo65"></a>

### MO65. Le moteur-fusée à liquides

*Gros.* Dépend de : [MO52](06-grande-industrie.md#mo52), [MO44](06-grande-industrie.md#mo44), [MO46](06-grande-industrie.md#mo46).

**But.** Allumer, régler, couper et rallumer un moteur de fusée.

**La loi.** Le jet sort à 3 000 ou 3 300 m/s avec du kérosène, à 4 400 avec de l'hydrogène
([450 secondes](https://fti.neep.wisc.edu/fti.neep.wisc.edu/_jfs/neep602.lecture29.chemRkt.96.html)). Pour l'orbite, il faut partir 21,8
fois plus lourd qu'on n'arrive au kérosène, 8,4 fois à l'hydrogène ; en deux étages égaux, 4,7 et 2,9 fois chacun.

**Ce qu'on fait.** Le noyau a le propergol solide. On ajoute les réservoirs sous pression, la turbopompe ou le gaz qui pousse, l'injecteur,
la chambre refroidie par son propre carburant, la tuyère réglée pour l'altitude, l'allumage et la coupure. Un mélange mal réglé fond la
chambre ; un réservoir vide qui avale du gaz fait caler la pompe. Étage, jupe, boulons qui lâchent et réservoir souple suivent. Le premier
est petit : 25 kN, 90 kg, deux pompes électriques et leurs batteries, comme sur une vraie petite fusée
([Rutherford](https://en.wikipedia.org/wiki/Rutherford_(rocket_engine))). Le départ se joue à la main, sur un vrai pas de tir : vannes,
pression, mise en froid, bras écartés, eau au pied, allumage, lâcher. L'atelier donne avant le tir la vitesse que rendra chaque étage.

**D'où vient l'idée.** Create: Propulsion, RocketNautics, Advanced Rocketry, Northstar, Ad Astra, SpaceCraft (propulseurs à hydrogène).
Étudié dans : SpaceCraft et l'espace ([M1](audit-spacecraft-et-espace.md#m1), [M4](audit-spacecraft-et-espace.md#m4),
[M5](audit-spacecraft-et-espace.md#m5), [M10](audit-spacecraft-et-espace.md#m10)) ; les véhicules de la suite Create
([E6](audit-suite-vehicules.md#e6)).

**Fichiers.** `science/src/machine/propergol.rs`, `science/src/fluides.rs`, `science/src/machine.rs`, `science/src/exemples/fusees.rs`
(neuf), `science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `un_moteur_a_liquides_pousse_son_debit` : poussée = débit × vitesse du jet + pression, à 5 % près.
- `il_se_coupe_et_se_rallume` : trois fois dans le vide, et le calage arrive si le réservoir flotte.
- `le_rapport_dit_la_vitesse` : avant le tir, étage par étage, à 2 % de ce que le vol donne.
- `deux_etages_vont_en_orbite` : là où un seul retombe, à masse égale.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Moteur à kérosène de vingt kilonewtons | Centre d'usinage | 1 100 × 600 × 600 | acier 3,0 L, cuivre 2,5 L, nickel 0,5 L | 50 kg |
| Pompe à turbine | Centre d'usinage | 450 × 300 × 300 | acier 1,4 L, aluminium 1,5 L, titane 0,3 L | 16 kg |
| Réservoir de trois mètres cubes | Atelier de montage | 3 200 × 1 200 × 1 200 | aluminium 36 L | 97 kg |
| Sphère de gaz à deux cents bars | Centre d'usinage | 520 × 520 × 520 | titane 5,3 L | 24 kg |
| Jupe d'étage à boulons fragiles | Atelier de montage | 1 200 × 1 200 × 600 | aluminium 10 L, acier 0,5 L | 31 kg |
| Pas de tir à bras | Sur le terrain | 8 000 × 8 000 × 12 000 | béton 20,0 m³, acier 1,2 m³ | 55 t |

<a id="mo66"></a>

### MO66. Guider une fusée

*Gros.* Dépend de : [MO62](07-vehicules.md#mo62), [MO65](08-espace.md#mo65).

**But.** Aller où l'on veut, et pas seulement en haut.

**La loi.** Un mètre par seconde de trop en orbite basse déplace l'autre côté de l'orbite de 3,5 km. Avec 450 kW, un moteur ionique pousse
environ 18 N (calcul : jet à 30 km/s, rendement de 60 %) ; celui de SpaceCraft, 600 000 N.

**Ce qu'on fait.** Tuyère qui s'oriente, petits jets, roues à réaction qui se remplissent et qu'il faut vider, gyroscopes qui dérivent,
viseur d'étoiles qui les recale. L'automate suit un programme de montée puis ferme l'orbite. Un écran montre la trajectoire, l'apogée et la
prochaine poussée, calculés, pas devinés. L'attraction de la Lune et le renflement de la Terre entrent dans le calcul. Le temps peut
s'accélérer pour un seul engin, en orbite, moteurs coupés et pilote seul : c'est la règle d'Apoapsis. Le moteur ionique sert ici, pour les
longs voyages seulement.

**D'où vient l'idée.** SpaceCraft (gyroscope, ionique, autopilote), Create: Avionics, Cosmonautics, Starlance, Orbitalis. Étudié dans :
SpaceCraft et l'espace ([M7](audit-spacecraft-et-espace.md#m7), [M8](audit-spacecraft-et-espace.md#m8),
[M9](audit-spacecraft-et-espace.md#m9), [M11](audit-spacecraft-et-espace.md#m11), [M12](audit-spacecraft-et-espace.md#m12)) ; les véhicules
de la suite Create ([E6](audit-suite-vehicules.md#e6), [E7](audit-suite-vehicules.md#e7)).

**Fichiers.** `science/src/engin.rs`, `science/src/informatique/plume.rs`, `science/src/exemples/fusees.rs` (neuf, avec
[MO65](08-espace.md#mo65)), `server/src/engins.rs`, `client/src/engins.rs`, `shared/src/planete/astres.rs`.

**Fini quand** ces essais passent :

- `le_programme_met_en_orbite` : 200 km ronds, à 5 km près, sans pilote.
- `la_roue_a_reaction_se_sature` : puis ne tourne plus le vaisseau tant qu'un jet ne la vide pas.
- `la_trajectoire_montree_est_la_vraie` : une heure plus tard, moins d'un kilomètre d'écart.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Cardan de tuyère et ses deux vérins | Centre d'usinage | 500 × 400 × 400 | acier 1,8 L, aluminium 0,6 L | 16 kg |
| Roue à réaction | Centre d'usinage | 320 × 320 × 140 | acier 1,8 L, aluminium 0,8 L, cuivre 0,3 L | 19 kg |
| Grappe de quatre petits jets | Centre d'usinage | 300 × 300 × 200 | niobium 0,2 L, acier 0,3 L | 4,1 kg |
| Viseur d'étoiles | Tour d'horloger | 95 × 95 × 90 | aluminium 0,2 L, verre 0,1 L | 790 g |
| Moteur ionique de trente centimètres | Centre d'usinage | 400 × 350 × 350 | aluminium 1,2 L, acier 0,6 L, molybdène 60 mL, cuivre 0,3 L | 11 kg |

<a id="mo67"></a>

### MO67. Rentrer et se poser

*Gros.* Dépend de : [MO66](08-espace.md#mo66), [RV46](../plan-realisme-astral/06-vivant.md).

**But.** Revenir vivant.

**La loi.** Un kilo en orbite porte 30 MJ : de quoi le vaporiser plusieurs fois. La chaleur reçue suit √(ρ ÷ rayon du nez) × v³ (Sutton et
Graves) : un nez rond chauffe moins qu'une pointe.

**Ce qu'on fait.** L'air comprimé devant l'engin chauffe sa peau ; un bouclier qui se consume ou une tuile l'arrête. L'angle compte : trop
raide, on est écrasé, trop plat, on rebondit. Parachutes, amerrissage, jambes à amortisseur, retour sur le moteur. La foudre, le vent et le
lieu d'arrivée font le reste.

**D'où vient l'idée.** Advanced Rocketry, RocketNautics, Create: Parachutes, Deep Air, Northstar, SpaceCraft (train). Étudié dans : les
transports et le monde ([G5](audit-transports-monde.md#g5)) ; SpaceCraft et l'espace ([M14](audit-spacecraft-et-espace.md#m14)) ; les
véhicules de la suite Create ([E8](audit-suite-vehicules.md#e8)).

**Fichiers.** `science/src/engin/flot.rs`, `science/src/engin/coque.rs`, `science/src/engin/casse.rs`, `science/src/exemples/fusees.rs`
(neuf, avec [MO65](08-espace.md#mo65)), `science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `un_nez_rond_chauffe_moins` : à même vitesse, deux fois plus de rayon, 29 % de chaleur en moins.
- `sans_bouclier_la_cabine_brule` : avec lui, l'intérieur reste sous 40 °C.
- `un_parachute_pose_la_capsule` : entre 6 et 9 m/s sous ses voiles.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Bouclier de deux mètres vingt | Atelier de montage | 2 200 × 2 200 × 350 | laque 120 L, verre 30 L | 220 kg |
| Capsule à trois places | Atelier de montage | 2 200 × 2 200 × 2 100 | titane 50 L, aluminium 120 L, verre 6,0 L, laine 300 L | 605 kg |
| Parachute de vingt-cinq mètres | Métier à tisser | 900 × 600 × 600 | coton 44 L, chanvre 20 L | 40 kg |
| Jambe à amortisseur | Centre d'usinage | 1 800 × 250 × 250 | aluminium 6,0 L, acier 1,0 L | 24 kg |

<a id="mo68"></a>

### MO68. Vivre dans le vide

*Gros.* Dépend de : [RN46](../plan-realisme-astral/04-machines.md), [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md),
[RV51](../plan-realisme-astral/06-vivant.md).

**But.** Respirer, ne pas geler, ne pas cuire, et sortir par un sas.

**La loi.** Une personne prend 0,84 kg d'oxygène par jour, soit 0,94 kg d'eau et 4,2 kWh d'électrolyse. Un trou d'un centimètre carré vide
une cabine de 100 m³ aux deux tiers en 80 minutes. Une porte de 2 m² retient vingt tonnes.

**Ce qu'on fait.** [RN46](../plan-realisme-astral/04-machines.md) tient le bilan de l'air. On y joint la pression : fuite, sas,
décompression qui pousse vers le trou selon sa taille, épuration du gaz carbonique, eau recyclée, chaleur qui ne part que par rayonnement.
Le scaphandre est un petit vaisseau : pression d'un tiers de bar, réserve, eau qui refroidit, gants raides. Une seconde peau mince, à onze
centimètres de la première, casse les débris avant la coque. Les champs de force n'existent pas.

**D'où vient l'idée.** SpaceCraft (pressurisation, combinaison), Ad Astra, Galacticraft, Create: Cosmonautics, Deep Air, Creating Space.
Étudié dans : SpaceCraft et l'espace ([M19](audit-spacecraft-et-espace.md#m19), [M20](audit-spacecraft-et-espace.md#m20),
[M21](audit-spacecraft-et-espace.md#m21), [M22](audit-spacecraft-et-espace.md#m22), [M23](audit-spacecraft-et-espace.md#m23),
[M24](audit-spacecraft-et-espace.md#m24), [M25](audit-spacecraft-et-espace.md#m25), [M26](audit-spacecraft-et-espace.md#m26)).

**Fichiers.** `server/src/gaz.rs` (neuf, avec [RN46](../plan-realisme-astral/04-machines.md)), `server/src/organisme.rs`,
`science/src/vivant/corps.rs`, `science/src/fluides/cuves.rs`, `science/src/exemples/vaisseau.rs` (neuf).

**Fini quand** ces essais passent :

- `un_petit_trou_laisse_le_temps` : la pression baisse selon la taille du trou, et l'alarme sonne avant.
- `le_bilan_d_une_cabine_tient_un_mois` : air, eau et chaleur se retrouvent, avec ce qu'il faut emporter.
- `le_scaphandre_fuit_s_il_est_troue` : une pièce collée arrête la fuite.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Scaphandre | Métier à tisser | 700 × 500 × 1 850 | coton 22 L, aluminium 6,0 L, caoutchouc 7,0 L, verre 1,5 L, acier 1,2 L | 47 kg |
| Sas à deux portes | Atelier de montage | 2 200 × 1 600 × 2 300 | aluminium 120 L, caoutchouc 3,0 L, acier 10 L | 405 kg |
| Hublot rond de trente centimètres | Centre d'usinage | 420 × 420 × 90 | aluminium 4,0 L, verre 1,9 L, caoutchouc 0,1 L | 16 kg |
| Épurateur d'air à cartouches de chaux | Atelier de montage | 600 × 400 × 700 | acier 3,0 L, calcaire 6,0 L, cuivre 0,5 L | 44 kg |
| Radiateur de huit mètres carrés | Atelier de montage | 4 000 × 2 000 × 50 | aluminium 18 L | 49 kg |
| Alarme de pression | Tour d'horloger | 90 × 90 × 50 | laiton 50 mL, cuivre 10 mL | 515 g |

<a id="mo69"></a>

### MO69. S'amarrer et bâtir en orbite

*Gros.* Dépend de : [MO30](04-lever-creuser-batir.md#mo30), [MO66](08-espace.md#mo66), [MO68](08-espace.md#mo68).

**But.** Monter une station morceau par morceau.

**La loi.** On s'accoste à quelques centimètres par seconde. Une station qui tourne à deux tours par minute donne le poids de la Terre à 224
m de son axe.

**Ce qu'on fait.** Rendez-vous, approche, sonde et cône, crochets, joint que l'on met en pression, raccords d'air, d'eau et de courant, bras
qui attrape un module. Deux engins liés n'en font plus qu'un pour le calcul. La roue habitée remplace le générateur de gravité, ou deux
modules aux deux bouts d'un câble de 112 m, à quatre tours par minute : il n'y a pas d'autre moyen.

**D'où vient l'idée.** SpaceCraft (connecteur, bloc de fusion, générateur de gravité), Astronautics, Starlance, VSIE. Étudié dans :
SpaceCraft et l'espace ([M13](audit-spacecraft-et-espace.md#m13), [M23](audit-spacecraft-et-espace.md#m23),
[M27](audit-spacecraft-et-espace.md#m27)).

**Fichiers.** `science/src/engin.rs`, `science/src/engin/corps.rs`, `server/src/engins.rs`, `science/src/exemples/vaisseau.rs` (neuf, avec
[MO68](08-espace.md#mo68)).

**Fini quand** ces essais passent :

- `un_accostage_trop_vif_rebondit` : au-delà de 30 cm/s, rien ne se ferme, et la sonde plie.
- `deux_modules_partagent_leur_air` : les pressions s'égalisent au rythme de l'ouverture.
- `la_roue_donne_son_poids` : mesuré à la balance, à 2 % près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Port à sonde et cône | Centre d'usinage | 1 300 × 1 300 × 600 | aluminium 40 L, titane 8,0 L, caoutchouc 1,0 L | 145 kg |
| Module habitable de six mètres | Atelier de montage | 6 000 × 3 000 × 3 000 | aluminium 367 L, laine 900 L, acier 30 L | 1,3 t |
| Bras de station de huit mètres | Atelier de montage | 8 000 × 400 × 400 | aluminium 30 L, titane 6,0 L, cuivre 3,0 L | 135 kg |
| Câble de deux cents mètres entre deux modules | Sur le terrain | 1 250 × 1 250 × 1 000 | acier 63 L, aluminium 30 L | 575 kg |

<a id="mo70"></a>

### MO70. Satellites

*Moyen.* Dépend de : [MO66](08-espace.md#mo66), [RC34](../plan-realisme-astral/05-parole-et-societe.md),
[RN54](../plan-realisme-astral/04-machines.md), [MO02](01-mecanique.md#mo02).

**But.** Parler, voir et se repérer de très haut.

**La loi.** À 35 786 km, un satellite reste au-dessus du même point, et la voix met un quart de seconde à faire l'aller-retour.

**Ce qu'on fait.** Un satellite est un petit engin sans personne : panneau, batterie, antenne, appareil photo, automate. Il relaie la voix
([RC34](../plan-realisme-astral/05-parole-et-societe.md)), photographie le sol, suit les nuages, sert de repère. Hors de vue, on ne lui
parle plus. Quatre horloges en vue donnent une position. Loin des joueurs, sa fiche ([MO02](01-mecanique.md#mo02)) et son orbite suffisent.

**D'où vient l'idée.** Advanced Rocketry, Create: Radars, Galacticraft, Ad Astra, mods de GPS. Étudié dans : SpaceCraft et l'espace
([M15](audit-spacecraft-et-espace.md#m15), [M16](audit-spacecraft-et-espace.md#m16), [M28](audit-spacecraft-et-espace.md#m28)).

**Fichiers.** `server/src/engins.rs`, `server/src/radio.rs`, `science/src/electronique/ondes.rs`, `client/src/carte.rs`,
`science/src/exemples/vaisseau.rs` (neuf, avec [MO68](08-espace.md#mo68)).

**Fini quand** ces essais passent :

- `un_relais_porte_la_voix_derriere_l_horizon` : et se tait quand il passe de l'autre côté.
- `quatre_satellites_donnent_la_place` : à cent mètres près, et trois ne suffisent pas.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Petit satellite relais | Graveuse de cartes | 600 × 600 × 600 | aluminium 6,0 L, cuivre 1,0 L, quartz 0,6 L, lithium 0,6 L, graphite 1,0 L | 29 kg |
| Antenne creuse d'un mètre vingt | Établi | 1 200 × 1 200 × 300 | aluminium 3,5 L | 9,5 kg |
| Station au sol de trois mètres | Atelier de montage | 3 000 × 3 000 × 4 000 | acier 50 L, aluminium 30 L, cuivre 4,0 L | 510 kg |

<a id="mo71"></a>

### MO71. La Lune

*Gros.* Dépend de : [MO67](08-espace.md#mo67), [MO68](08-espace.md#mo68).

**But.** Y aller en trois jours, y marcher, et en revenir.

**La loi.** 1,62 m/s² au sol, pas d'air, 120 °C à midi et −170 °C la nuit, qui dure quatorze jours. Relief vrai au pas de 118 m, libre de
droits, 8 Go ([NASA, LOLA](https://astrogeology.usgs.gov/search/map/moon_lro_lola_dem_118m)).

**Ce qu'on fait.** Un second astre rond, avec le même moteur de terrain que la Terre. Le trajet est un vrai vol : partir, attendre, freiner,
descendre. Sol gris qui colle, ombres noires, horizon proche, Terre dans le ciel. Ce que le corps porte se comptera en force, non plus en
kilos : un scaphandre de 145 kg n'y pèse que 235 N. Les roches sont celles des missions. Le temps s'accélère jusqu'à ×1440 si l'hôte le
veut ; rien ne saute d'un monde à l'autre.

**D'où vient l'idée.** SpaceCraft, Ad Astra, Galacticraft, Advanced Rocketry, Northstar, Stellaris, Cosmic Horizons. Étudié dans :
SpaceCraft et l'espace ([M11](audit-spacecraft-et-espace.md#m11), [M12](audit-spacecraft-et-espace.md#m12),
[M22](audit-spacecraft-et-espace.md#m22)).

**Fichiers.** `shared/src/planete/globe.rs`, `shared/src/planete/source.rs`, `shared/src/planete/astres.rs`, `shared/src/planete/lune.rs`
(neuf), `server/src/planete.rs`, `client/src/horizon.rs`.

**Fini quand** ces essais passent :

- `la_lune_a_son_relief` : douze sommets et cratères connus tombent à leur place, à 200 m près.
- `on_y_saute_six_fois_plus_haut` : avec les mêmes jambes.
- `l_aller_prend_trois_jours` : et le carburant compté au départ suffit tout juste.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Atterrisseur à deux étages | Atelier de montage | 4 300 × 4 300 × 5 500 | aluminium 550 L, titane 120 L, acier 50 L, laine 400 L, verre 10 L | 2,5 t |
| Voiture lunaire pliante | Atelier de montage | 3 100 × 2 000 × 1 200 | aluminium 45 L, titane 8,0 L, acier 4,0 L, cuivre 2,0 L | 205 kg |
| Pince, pelle et sacs à roches | Établi | 900 × 200 × 150 | aluminium 0,6 L, coton 0,6 L | 1,9 kg |

<a id="mo72"></a>

### MO72. Produire hors de la Terre

*Gros.* Dépend de : [MO71](08-espace.md#mo71), [MO49](06-grande-industrie.md#mo49), [MO53](06-grande-industrie.md#mo53).

**But.** Rester, au lieu de seulement passer.

**La loi.** Le sol de la Lune contient 40 à 45 % de son poids en oxygène, pris dans la roche ; un bain de sel à 950 °C en tire les trois
quarts en quinze heures
([ESA](https://www.esa.int/Enabling_Support/Space_Engineering_Technology/ESA_opens_oxygen_plant_making_air_out_of_moondust)). Aux pôles, il
y a de la glace dans des trous sans soleil.

**Ce qu'on fait.** Chauffer ou électrolyser la roche pour en tirer oxygène et métal, fondre la glace, cuire des briques de poussière,
s'enterrer contre le rayonnement, passer la nuit sur batteries ou sur la pile. Serre sous lampes : il faut 50 m² de cultures par personne.
Un rail électrique de trois cents mètres peut lancer des caisses sans carburant, jamais des gens. Tout est lourd à apporter : chaque kilo
sur la Lune en coûte des centaines au départ.

**D'où vient l'idée.** SpaceCraft (générateur d'oxygène, raffinerie), Advanced Rocketry, Galacticraft, Create: Cosmonautics, Genesis. Étudié
dans : l'industrie de la suite Create ([26](audit-suite-industrie.md#26)) ; SpaceCraft et l'espace
([M17](audit-spacecraft-et-espace.md#m17), [M18](audit-spacecraft-et-espace.md#m18), [M24](audit-spacecraft-et-espace.md#m24),
[M26](audit-spacecraft-et-espace.md#m26)).

**Fichiers.** `science/src/chimie.rs`, `shared/src/planete/lune.rs` (neuf, avec [MO71](08-espace.md#mo71)),
`science/src/exemples/vaisseau.rs` (neuf, avec [MO68](08-espace.md#mo68)), `server/src/science.rs`, `science/src/vivant/cultures.rs`.

**Fini quand** ces essais passent :

- `la_roche_rend_son_oxygene` : au gramme de sa composition, et au prix de son énergie.
- `une_base_passe_la_nuit` : quatorze jours sans soleil, air et chaleur tenus.
- `le_rayonnement_baisse_sous_la_terre` : deux mètres de sol suffisent.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Four solaire à miroir de trois mètres | Atelier de montage | 3 200 × 3 000 × 3 400 | aluminium 30 L, acier 20 L, verre 20 L | 290 kg |
| Cellule à roche fondue | Atelier de montage | 900 × 900 × 900 | brique 250 L, graphite 20 L, molybdène 5,0 L, acier 15 L | 690 kg |
| Presse à briques de poussière | Atelier de montage | 1 200 × 900 × 1 700 | acier 50 L | 390 kg |
| Pelle à remblayer la base | Atelier de montage | 3 000 × 1 600 × 1 700 | aluminium 120 L, acier 50 L, cuivre 6,0 L | 770 kg |

<a id="mo73"></a>

### MO73. Mars et les astéroïdes

*Gros.* Dépend de : [MO72](08-espace.md#mo72), [MO66](08-espace.md#mo66).

**But.** Le grand voyage.

**La loi.** Sept à neuf mois de trajet, et un départ possible tous les 26 mois. 3,71 m/s², un air de gaz carbonique 160 fois plus mince que
le nôtre.

**Ce qu'on fait.** Mars reçoit son vrai relief (MOLA, NASA), ses saisons, ses poussières, ses tempêtes. L'air mince freine un peu et porte
mal. On y fait de l'oxygène et du méthane avec le gaz carbonique et l'eau. Les astéroïdes sont petits : on s'y accroche, on n'y marche pas.
Les lunes de Jupiter et le reste attendent une demande de Louis.

**D'où vient l'idée.** SpaceCraft (astéroïdes), Ad Astra, Galacticraft, Northstar, Stellaris, Space Reloaded. Étudié dans : SpaceCraft et
l'espace ([M12](audit-spacecraft-et-espace.md#m12)).

**Fichiers.** `shared/src/planete/mars.rs` (neuf), `shared/src/planete/source.rs`, `shared/src/planete/astres.rs`,
`science/src/engin/flot.rs`, `server/src/planete.rs`.

**Fini quand** ces essais passent :

- `la_fenetre_s_ouvre_tous_les_26_mois` : partir hors de la fenêtre coûte deux fois plus de carburant.
- `un_parachute_seul_ne_suffit_pas` : il faut finir au moteur.
- `on_s_accroche_a_l_asteroide` : un coup de pied suffit à s'en aller.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Réacteur à méthane | Centre d'usinage | 1 200 × 300 × 300 | acier 10 L, nickel 1,0 L | 87 kg |
| Grappin d'astéroïde | Centre d'usinage | 900 × 900 × 700 | titane 6,0 L, acier 2,0 L | 43 kg |
| Serre pressurisée de quatre mètres | Atelier de montage | 4 000 × 4 000 × 3 000 | aluminium 120 L, verre 100 L, caoutchouc 20 L | 595 kg |
