# Étape 11. Le monde dehors

> **But.** Rendre leurs lois au bois, au sol, à l'air, à la mer et au son. **Fini quand** un port à marée abrite une scierie dont les arbres
> tombent où l'on veut, dont la fumée suit le vent, et dont on entend la cloche à son heure.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO89](#mo89) Abattre un arbre, et le voir grandir | gros | Coucher un arbre là où on l'a voulu, et le voir pousser branche après branche. | [MO11](02-travailler-la-matiere.md#mo11), [MO30](04-lever-creuser-batir.md#mo30), [RP34](../plan-realisme-astral/08-savoir-et-progression.md) |
| [MO90](#mo90) Le son du lieu | petit | Savoir à combien est l'orage, et entendre qu'on entre dans une église. | [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO91](#mo91) Fumées, suie et pluie acide | gros | Une usine salit ce qui est sous son vent, et l'on peut y remédier. | [RN46](../plan-realisme-astral/04-machines.md), [MO61](07-vehicules.md#mo61) |
| [MO92](#mo92) La terre qui glisse, l'eau qui creuse | gros | Tenir une pente, et craindre une digue mal faite. | [RM33](../plan-realisme-astral/07-monde.md), [RM38](../plan-realisme-astral/07-monde.md), [RN45](../plan-realisme-astral/04-machines.md) |
| [MO93](#mo93) La terre tremble | petit | Vivre dans un pays où le sol bouge, aux vraies dates. | [MO92](11-monde-dehors.md#mo92) |
| [MO94](#mo94) Les marées | gros | La mer monte et descend, et le port vit avec elle. | [RM33](../plan-realisme-astral/07-monde.md), [MO59](07-vehicules.md#mo59) |

<a id="mo89"></a>

### MO89. Abattre un arbre, et le voir grandir

*Gros.* Dépend de : [MO11](02-travailler-la-matiere.md#mo11), [MO30](04-lever-creuser-batir.md#mo30),
[RP34](../plan-realisme-astral/08-savoir-et-progression.md).

**But.** Coucher un arbre là où on l'a voulu, et le voir pousser branche après branche.

**La loi.** L'entaille s'ouvre d'au moins 70° ([OSHA](https://www.osha.gov/etools/logging/manual-operations/felling/cuts/hinge)). La
charnière garde 80 % du diamètre en largeur et 10 % en épaisseur
([Northern Woodlands](https://northernwoodlands.org/articles/article/hinge_hints)) : 32 cm sur 4 pour un tronc de 40 cm. La cime d'un arbre
de 20 m touche le sol à 24 m/s. La section d'une branche vaut la somme de celles qu'elle porte, règle de Léonard de Vinci que l'on mesure
encore ([Eloy](https://arxiv.org/abs/1105.2591)).

**Ce qu'on fait.** Aujourd'hui, l'arbre se couche loin du bûcheron, sans entaille ni pivot, et il pousse d'un coup à l'âge voulu. On taille
maintenant l'entaille, puis le trait d'abattage : le bois tourne sur sa charnière, et part du côté qu'elle choisit. Penché, pourri ou en
plein vent, il se trompe ; la charnière trop mince casse tôt, et l'arbre peut rester accroché à son voisin. On l'ébranche, on le coupe en
grumes, et on les traîne : presque une tonne pour un pin vert de vingt mètres. À l'inverse, un arbre qui pousse épaissit son tronc à mesure
qu'il porte des branches ; une branche coupée manque à son poids, à son ombre et à ses fruits. Il y faut des années, que l'accélérateur du
temps raccourcit, et jamais un engrais magique. À la scierie, la grume s'écorce, se débite en plateaux, et sèche à l'air, empilée : trop
vite, elle se fend.

**D'où vient l'idée.** TreeChop, Panda's Falling Trees, Dynamic Trees, FallingTree. Étudié dans : les transports et le monde
([I1](audit-transports-monde.md#i1), [I2](audit-transports-monde.md#i2)).

**Fichiers.** `server/src/mobs/gestes.rs`, `server/src/croissance.rs`, `server/src/arbres.rs`, `science/src/arbre.rs` (neuf),
`client/src/mesh.rs`.

**Fini quand** ces essais passent :

- `l_arbre_tombe_du_cote_de_l_entaille` : à cinq degrés près par temps calme, et le vent le dévie.
- `sans_charniere_il_part_ou_il_veut` : et le bois craque avant de partir.
- `la_section_se_partage` : les branches et le tronc ont la même section, à 15 % près, à tout âge.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Passe-partout à deux | Forge | 1 700 × 200 × 40 | acier 0,3 L, chêne 0,6 L | 3,1 kg |
| Coin d'abattage en fer | Forge | 150 × 60 × 30 | fer 0,1 L | 1,1 kg |
| Tourne-bille | Forge | 1 400 × 120 × 60 | chêne 2,1 L, acier 0,1 L | 2,2 kg |
| Serpe d'élagage | Forge | 420 × 140 × 35 | acier 60 mL, chêne 0,1 L | 576 g |
| Chaîne à grumes de cinq mètres | Forge | 300 × 200 × 80 | acier 0,9 L | 6,9 kg |
| Chevalet de sciage | Établi | 1 100 × 800 × 900 | chêne 12 L | 8,4 kg |
| Échelle double de quatre mètres | Établi | 4 000 × 600 × 200 | pin 22 L, acier 0,3 L | 13 kg |
| Triqueballe à deux roues | Atelier de montage | 4 500 × 1 900 × 1 800 | chêne 248 L, acier 9,2 L | 245 kg |

<a id="mo90"></a>

### MO90. Le son du lieu

*Petit.* Dépend de : [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Savoir à combien est l'orage, et entendre qu'on entre dans une église.

**La loi.** Le son fait 343 mètres par seconde, soit trois secondes par kilomètre ([tonnerre](https://en.wikipedia.org/wiki/Thunder)), et
perd 6 décibels chaque fois que la distance double. L'écho dure 0,161·V ÷ (S·a) ([Sabine](https://en.wikipedia.org/wiki/Reverberation)) :
6,7 s dans une salle de pierre de 10 × 10 × 5 m, 1,4 s si l'on y pend cent mètres carrés de laine. Un mur ôte 20·log(m·f) − 48 décibels
([digest canadien](https://web.mit.edu/parmstr/Public/NRCan/CanBldgDigests/cbd239_e.html)) : à 500 hertz, 32 pour une porte de pin de 4 cm,
51 pour une cloison de brique.

**Ce qu'on fait.** Le jeu ne règle que le volume et le côté, et le tonnerre part avec l'éclair. On retarde ce qui est loin : orage, hache,
cloche, explosion. Le lieu clos de [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md) donne un volume, une surface et des matières :
il en sort un seul temps d'écho par pièce, calculé une fois. Un son derrière un mur passe par la porte ou la fenêtre la plus proche, et
s'étouffe selon le poids du mur. Un moteur se tait avec un silencieux, une pièce avec des tentures. La voix des joueurs suit la même règle
([RC22](../plan-realisme-astral/05-parole-et-societe.md)), et [RP54](../plan-realisme-astral/08-savoir-et-progression.md) s'en sert dans
l'eau. Ce qui passe vite change de note ([Doppler](https://en.wikipedia.org/wiki/Doppler_effect)) : à 30 m/s, une sirène s'entend 10 % plus
haut en venant, 8 % plus bas en partant. Sirène à disque percé, corne et klaxon sont des pièces de l'atelier.

**D'où vient l'idée.** Sound Physics Remastered, ImmersiveThunder, AmbientSounds. Étudié dans : les transports et le monde
([O1](audit-transports-monde.md#o1), [O2](audit-transports-monde.md#o2)).

**Fichiers.** `client/src/audio.rs`, `client/src/lib.rs`, `shared/src/son.rs` (neuf), `shared/src/blocks.rs`.

**Fini quand** ces essais passent :

- `le_tonnerre_arrive_apres` : un éclair à trois kilomètres s'entend 8,7 s plus tard.
- `l_eglise_resonne` : la salle de pierre garde l'écho 6,7 s, à 10 % près, et la laine l'éteint.
- `la_porte_etouffe` : fermée, elle ôte au moins 25 décibels ; entrouverte, presque rien.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Tenture de laine de trois mètres | Métier à tisser | 3 000 × 300 × 300 | laine 69 L | 9,0 kg |
| Porte double garnie de feutre | Atelier de montage | 1 000 × 150 × 2 100 | chêne 136 L, laine 58 L, acier 0,6 L | 110 kg |
| Panneau de laine et de lattes | Établi | 1 200 × 100 × 600 | pin 8,0 L, laine 40 L | 9,2 kg |
| Silencieux d'échappement | Centre d'usinage | 700 × 160 × 160 | acier 0,6 L | 5,0 kg |
| Porte-voix de tôle | Forge | 700 × 300 × 300 | laiton 0,2 L | 1,5 kg |

<a id="mo91"></a>

### MO91. Fumées, suie et pluie acide

*Gros.* Dépend de : [RN46](../plan-realisme-astral/04-machines.md), [MO61](07-vehicules.md#mo61).

**But.** Une usine salit ce qui est sous son vent, et l'on peut y remédier.

**La loi.** Un kilo de charbon à 1 % de soufre donne 20 g de dioxyde de soufre. Le lavage au calcaire en retient plus de 90 %
([désulfuration](https://en.wikipedia.org/wiki/Flue-gas_desulfurization)), et change un kilo de ce gaz en 2,7 kg de gypse. L'air reste sain
sous 15 µg de poussière fine, 40 µg de dioxyde de soufre et 4 mg de monoxyde de carbone par mètre cube, en moyenne d'un jour
([OMS](https://en.wikipedia.org/wiki/Air_quality_guideline)). Un panache s'élargit en s'éloignant
([dispersion](https://en.wikipedia.org/wiki/Atmospheric_dispersion_modeling)) : une cheminée deux fois plus haute laisse au plus quatre fois
moins au sol.

**Ce qu'on fait.** Le noyau pèse déjà la fumée d'un feu, mais dehors elle n'est qu'un dessin. Elle devient une masse, par grandes cases
d'air : suie, dioxyde de soufre, monoxyde, oxydes d'azote. Le vent la porte, la pluie la lave. La suie noircit la neige, les murs et le
linge ; l'acide abaisse le pH du sol, mange le fer plus vite et tue les lichens. On tousse avant d'être malade. Les remèdes sont ceux des
vraies usines : cheminée haute, cyclone, manches de feutre, lavage à la chaux dont on vend le gypse. Sans personne autour, ces cases se
comptent une fois par heure. Les ordures se brûlent très chaud, derrière les mêmes filtres, et leur chaleur sert.

**D'où vient l'idée.** GT New Horizons, HBM's Nuclear Tech, Pollution of the Realms, Create: Air Quality. Étudié dans : les transports et le
monde ([N3](audit-transports-monde.md#n3)) ; les mods d'industrie ([O1](audit-industrie.md#o1)).

**Fichiers.** `shared/src/planete/air.rs`, `science/src/chimie.rs`, `server/src/fumees.rs` (neuf), `server/src/gaz.rs` (neuf, avec
[RN46](../plan-realisme-astral/04-machines.md)), `client/src/scene.rs`.

**Fini quand** ces essais passent :

- `chaque_gramme_de_fumee_se_retrouve` : en l'air, au sol ou dans le filtre, à 1 % près.
- `la_cheminee_haute_dilue` : deux fois plus haute, au moins trois fois moins de suie au sol.
- `la_chaux_rend_du_gypse` : un kilo de dioxyde de soufre donne 2,7 kg de gypse, et il en sort dix fois moins.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Cheminée d'usine de quinze mètres | Sur le terrain | 1 800 × 1 800 × 15 000 | brique 14,7 m³, acier 20 L | 28 t |
| Filtre à manches de feutre | Atelier de montage | 1 600 × 1 200 × 3 000 | acier 42 L, laine 60 L | 335 kg |
| Tour de lavage à la chaux | Atelier de montage | 1 200 × 1 200 × 4 000 | acier 56 L, pin 120 L | 500 kg |
| Préleveur d'air à filtre | Centre d'usinage | 300 × 200 × 250 | laiton 0,3 L, acier 0,4 L, papier 10 mL | 5,7 kg |

<a id="mo92"></a>

### MO92. La terre qui glisse, l'eau qui creuse

*Gros.* Dépend de : [RM33](../plan-realisme-astral/07-monde.md), [RM38](../plan-realisme-astral/07-monde.md),
[RN45](../plan-realisme-astral/04-machines.md).

**But.** Tenir une pente, et craindre une digue mal faite.

**La loi.** Chaque matière a son angle : sable sec 34°, mouillé 45°, noyé 15 à 30°, gravier 25 à 30°, pierre cassée 45°
([angles de repos](https://en.wikipedia.org/wiki/Angle_of_repose)). L'eau emporte un grain de taille D quand ρ·g·h·S dépasse 0,047·(ρs −
ρ)·g·D ([transport](https://en.wikipedia.org/wiki/Sediment_transport)) : un mètre d'eau sur une pente de 1 % roule des pierres de 13 cm.

**Ce qu'on fait.** Les tas du jeu ont déjà leur talus ; le terrain, non : une tranchée de cinq mètres dans le sable tient toute seule. Là où
un joueur a creusé, rempli ou ouvert une digue, la pente prend son angle, et l'eau le change. L'eau qui passe par une brèche l'élargit,
emporte le sable, et le pose où elle ralentit. Le vrai relief n'est jamais touché, et un mur bâti ne tombe pas tout seul : c'est la règle
proposée pour [RM38](../plan-realisme-astral/07-monde.md). On retient la terre par un muret, des gabions, des pieux, un drain ; la berge,
par de gros blocs ou du saule tressé.

**D'où vient l'idée.** TerraFirmaCraft, EnviroMine, Water Erosion, Flash Flood. Étudié dans : les transports et le monde
([J2](audit-transports-monde.md#j2), [L4](audit-transports-monde.md#l4)).

**Fichiers.** `science/src/engin/sol.rs`, `server/src/chute.rs`, `server/src/tas.rs`, `shared/src/portage.rs`, `server/src/world.rs`.

**Fini quand** ces essais passent :

- `la_tranchee_s_eboule` : dans le sable sec, elle se couche à 34°, à trois degrés près.
- `la_breche_grandit` : et d'autant plus vite que l'eau est haute.
- `la_berge_enrochee_tient` : des blocs de 300 kg tiennent sous deux mètres d'eau à 2 % ; des galets de 10 cm partent.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Gabion d'un mètre cube | Sur le terrain | 1 000 × 1 000 × 1 000 | acier 1,2 L, granite 620 L | 1,7 t |
| Mur de pierres sèches, un mètre de long | Sur le terrain | 1 000 × 800 × 2 000 | granite 960 L | 2,5 t |
| Seuil de chêne en travers du lit | Atelier de montage | 4 000 × 600 × 900 | chêne 520 L | 365 kg |
| Fascine de saule de deux mètres | Mains nues | 2 000 × 300 × 300 | feuillage 28 L | 5,6 kg |
| Bloc d'enrochement de trois cents kilos | Taille de pierre | 650 × 550 × 450 | granite 113 L | 300 kg |
| Drain de dix tuyaux de terre cuite | Établi | 1 000 × 350 × 250 | brique 13 L | 26 kg |
| Pieu de chêne ferré de trois mètres | Atelier de montage | 3 000 × 200 × 200 | chêne 91 L, acier 0,6 L | 68 kg |

<a id="mo93"></a>

### MO93. La terre tremble

*Petit.* Dépend de : [MO92](11-monde-dehors.md#mo92).

**But.** Vivre dans un pays où le sol bouge, aux vraies dates.

**La loi.** Le catalogue américain compte 14 566 secousses de magnitude 6 ou plus depuis 1900, dont 1 622 de 7 ou plus
([USGS](https://earthquake.usgs.gov/fdsnws/event/1/), données du domaine public). Un bâtiment souffre peu sous 0,2 g, beaucoup au-delà de
0,75 g ([échelle](https://en.wikipedia.org/wiki/Peak_ground_acceleration)). L'effet de la distance est dans
[Joyner et Boore](https://pubs.usgs.gov/publication/70047764) ; l'article n'a pas pu être ouvert, et ses nombres sont à y relire.

**Ce qu'on fait.** Comme nos cyclones : de vrais lieux, de vraies dates, de vraies forces. Le sol secoue la vue selon la distance, les
lampes se balancent, ce qui est mal rangé tombe des étagères, et une pente mal tenue glisse ([MO92](11-monde-dehors.md#mo92)). Rien de ce
qui est bâti ne tombe tout seul, sauf si la partie le demande. Un sismographe inscrit la secousse avant qu'on la sente : les ondes rapides
arrivent les premières, et l'écart donne la distance, environ huit kilomètres par seconde de retard (calcul : 6 et 3,5 km/s). Trois postes
retrouvent le lieu. Le même appareil écoute un choc que l'on donne soi-même : l'écho dessine les couches du sol, et aide à prospecter
([RM36](../plan-realisme-astral/07-monde.md)).

**D'où vient l'idée.** EnviroMine, The Trembling Earth, Natural Cataclysm. Étudié dans : les transports et le monde
([J4](audit-transports-monde.md#j4)).

**Fichiers.** `shared/src/planete/seismes.rs` (neuf), `server/src/tempete.rs`, `server/src/chute.rs`, `client/src/lib.rs`.

**Fini quand** ces essais passent :

- `la_secousse_suit_la_distance` : à magnitude égale, au moins huit fois moins forte à cent kilomètres qu'à dix.
- `trois_postes_trouvent_le_lieu` : à 10 % de la distance près.
- `rien_de_bati_ne_tombe` : dans une partie ordinaire, même sous la plus forte.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Sismographe à papier fumé | Atelier de montage | 1 200 × 600 × 1 400 | plomb 0,9 L, laiton 0,8 L, chêne 30 L, papier 0,1 L | 38 kg |
| Tirant de mur et ses deux ancres | Forge | 3 000 × 400 × 60 | acier 3,1 L | 24 kg |
| Appui glissant de gomme et d'acier | Presse à pneus | 450 × 450 × 160 | acier 13 L, caoutchouc 13 L | 115 kg |

<a id="mo94"></a>

### MO94. Les marées

*Gros.* Dépend de : [RM33](../plan-realisme-astral/07-monde.md), [MO59](07-vehicules.md#mo59).

**But.** La mer monte et descend, et le port vit avec elle.

**La loi.** La marée de la Lune revient toutes les 12 h 25 min ; elle ne ferait que 54 cm au large, et atteint 16 m dans la baie de Fundy
([marée](https://en.wikipedia.org/wiki/Tide)). L'atlas [EOT20](https://www.seanoe.org/data/00683/79489/) donne dix-sept ondes sur toute la
mer, par cases d'un huitième de degré, sous licence CC BY 4.0.

**Ce qu'on fait.** La Lune et le Soleil du jeu sont déjà à leur vraie place. Chaque côte additionne les ondes de l'atlas à l'heure du monde.
La mer couvre et découvre la grève, et fait un courant dans les passes. On pêche à pied, on échoue un bateau pour gratter sa coque, on entre
au port à l'heure. Une digue et une porte à clapet gardent la haute mer, qui moud le grain en redescendant : un hectare et quatre mètres de
chute donnent 218 kWh. Le niveau ne change que près des joueurs, pas à pas. Ce lot attend la fin du chantier en cours sur l'eau
(`docs/plan-realisme.md`).

**D'où vient l'idée.** Real Ocean Tides, Dynamic Waters. Étudié dans : les transports et le monde ([L5](audit-transports-monde.md#l5)).

**Fichiers.** `shared/src/planete/marees.rs` (neuf), `shared/src/planete/astres.rs`, `shared/src/planete/mod.rs`, `server/src/planete.rs`,
`client/src/lib.rs`.

**Fini quand** ces essais passent :

- `la_mer_revient_en_douze_heures_vingt_cinq` : à cinq minutes près sur une semaine, sur une côte de l'Atlantique.
- `les_grandes_marees_suivent_la_lune` : à la nouvelle et à la pleine lune, à deux jours près.
- `le_moulin_tourne_a_la_descente` : et ne rend jamais plus que l'énergie de son bassin.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Échelle de marée de quatre mètres | Établi | 4 000 × 200 × 50 | chêne 33 L | 23 kg |
| Marégraphe à flotteur | Atelier de montage | 600 × 500 × 1 400 | laiton 1,2 L, chêne 30 L, papier 0,2 L | 31 kg |
| Porte à clapet de moulin à marée | Atelier de montage | 2 500 × 250 × 2 500 | chêne 350 L, acier 10 L | 325 kg |
| Roue de moulin à marée de cinq mètres | Atelier de montage | 5 000 × 2 000 × 5 000 | chêne 2,2 m³, acier 30 L | 1,8 t |
| Paire de béquilles d'échouage | Établi | 2 500 × 250 × 250 | chêne 50 L, acier 0,6 L | 40 kg |
| Râteau à coquillages | Forge | 1 500 × 350 × 120 | chêne 1,6 L, acier 0,1 L | 2,1 kg |
