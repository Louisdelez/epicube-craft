# Étape 2. Travailler la matière

> **But.** Changer la taille, la forme et le mélange d'une matière, à son vrai prix d'énergie. **Fini quand** du minerai à la tôle, et de la
> laine au manteau : broyer, laver, fondre, laminer, filer, coudre, sans un gramme créé.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO11](#mo11) Le prix du travail | gros | Creuser, scier, percer et moudre coûtent la même énergie à la main et à la machine. | — |
| [MO12](#mo12) Broyer et cribler | gros | Une matière a la taille de ses grains, et la réduire se paie. | [MO11](02-travailler-la-matiere.md#mo11), [RN43](../plan-realisme-astral/04-machines.md), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO13](#mo13) Laver et enrichir le minerai | gros | Tirer plus de métal du même minerai, sans en créer. | [MO12](02-travailler-la-matiere.md#mo12), [RM34](../plan-realisme-astral/07-monde.md) |
| [MO14](#mo14) Couler au moule | gros | Verser du métal dans un creux qu'on a dessiné, et en sortir la pièce. | [RD14](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO15](#mo15) Forger, laminer, étirer, emboutir | gros | Changer la forme du métal sans changer sa masse. | [RN43](../plan-realisme-astral/04-machines.md), [RD14](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO16](#mo16) Tourner, percer, fraiser | moyen | Faire une pièce juste au dixième de millimètre, avec une machine que l'on a bâtie. | [MO11](02-travailler-la-matiere.md#mo11), [MO04](01-mecanique.md#mo04), [MO10](01-mecanique.md#mo10), [RN43](../plan-realisme-astral/04-machines.md) |
| [MO17](#mo17) Mélanger et pétrir | moyen | Faire du mortier, de la peinture, de la pâte ou un alliage, aux bonnes proportions. | [RN43](../plan-realisme-astral/04-machines.md), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO18](#mo18) Presser, filtrer, essorer, polir | moyen | Séparer un jus de sa pulpe, l'eau du linge, la crème du lait. | [MO17](02-travailler-la-matiere.md#mo17) |
| [MO19](#mo19) Souffler et aspirer | moyen | Sécher, attiser, refroidir, dépoussiérer et vanner avec de l'air. | [RN43](../plan-realisme-astral/04-machines.md), [RN46](../plan-realisme-astral/04-machines.md) |
| [MO20](#mo20) Filer, tisser et coudre à la machine | moyen | Vêtir un village sans y passer l'hiver. | [RV46](../plan-realisme-astral/06-vivant.md), [RN43](../plan-realisme-astral/04-machines.md), [MO07](01-mecanique.md#mo07), [MO03](01-mecanique.md#mo03) |

<a id="mo11"></a>

### MO11. Le prix du travail

*Gros.* Dépend de : rien.

**But.** Creuser, scier, percer et moudre coûtent la même énergie à la main et à la machine.

**La loi.** Forer la roche prend environ 400 MJ par mètre cube en frappant, 160 en tournant, 130 à la grande machine
([revue de Zhang et Ouchterlony](https://doi.org/10.1007/s00603-021-02687-6), qui imprime des J/m³ : seul le MJ/m³ a un sens). Scier : 0,9
MJ par mètre carré de trait. Moudre du blé : 74 kJ par kilo. Un bras donne 75 W sur une journée, 220 W pendant cinq minutes
([FAO](https://www.fao.org/4/ah810e/ah810e08.htm)).

**Ce qu'on fait.** Aujourd'hui, une pioche de fer ôte un mètre cube de pierre en 0,4 seconde : c'est encore la formule de Minecraft
(`break_time_attr`). Tant qu'elle reste, aucune foreuse ni scie honnête ne sert à rien. Chaque matière reçoit ce qui lui manque : dureté,
module, résistance à l'écrasement et au cisaillement, frottement, énergie de coupe. Chaque geste paie alors son travail. On ne réduit pas un
bloc en poudre : on perce une ligne de trous, on y chasse des coins tous les 15 à 20 cm, et il se fend entier. La fatigue suit la durée. Ce
lot donne à [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md), [RN43](../plan-realisme-astral/04-machines.md),
[RM41](../plan-realisme-astral/07-monde.md) et [RV45](../plan-realisme-astral/06-vivant.md) les nombres qu'ils cherchent. À décider par
Louis (décision 1).

**D'où vient l'idée.** Create (foreuse, scie, meule), TerraFirmaCraft, No Tree Punching, tous les mods de minage. Étudié dans : la mécanique
de Create ([M24](audit-create-mecanique.md#m24), [M25](audit-create-mecanique.md#m25)) ; les mods d'industrie ([B1](audit-industrie.md#b1)).

**Fichiers.** `science/src/travail.rs` (neuf), `science/src/matieres.rs`, `shared/src/items.rs`, `shared/src/outils.rs`,
`server/src/lib.rs`, `client/src/lib.rs`.

**Fini quand** ces essais passent :

- `la_main_et_la_machine_paient_pareil` : le même trou coûte les mêmes joules au bras et à la foreuse.
- `dix_trous_et_des_coins_fendent_le_bloc` : 250 kJ, une heure d'un bras, au lieu de 400 MJ pour le mettre en poudre.
- `un_tronc_se_scie_en_vingt_cinq_minutes` : quarante centimètres de chêne à 75 W, et deux fois moins à deux.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Fleuret d'un mètre et masse de trois kilos | Forge | 1 000 × 160 × 80 | acier 1,2 L, chêne 0,4 L | 9,6 kg |
| Dix coins et leurs vingt aiguilles | Forge | 220 × 200 × 40 | acier 0,8 L | 6,4 kg |
| Scie à cadre menée par l'eau | Atelier de montage | 2 000 × 1 200 × 2 600 | acier 1,2 L, chêne 120 L | 93 kg |
| Perceuse à colonne à manivelle | Moule de sable | 500 × 350 × 1 600 | fonte 6,0 L, acier 3,0 L | 67 kg |

<a id="mo12"></a>

### MO12. Broyer et cribler

*Gros.* Dépend de : [MO11](02-travailler-la-matiere.md#mo11), [RN43](../plan-realisme-astral/04-machines.md),
[RS22](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Une matière a la taille de ses grains, et la réduire se paie.

**La loi.** Loi de Bond : W = 10·Wi·(1/√P − 1/√F), en kWh par tonne et en micromètres. De 30 cm à 1 cm, 1 kWh par tonne ; jusqu'au dixième
de millimètre, 13 à 16 : Wi vaut 13,5 pour un minerai de fer, 14,0 pour le cuivre, 16,5 pour l'or
([indices](https://www.911metallurgist.com/blog/table-of-bond-work-index-by-minerals)).

**Ce qu'on fait.** Un tas porte la taille de ses grains. Masse, pilon, mâchoires, rouleaux, boulets et meule la font baisser. Le crible
sépare deux tailles. La poussière se craint : elle blesse les poumons, et celle de farine explose dans un lieu clos. Le minerai concassé
n'est plus un objet à part : c'est le même, en plus petit.

**D'où vient l'idée.** Create (meule, roues de broyage), Create Sifter, Ore Excavation, Immersive Engineering, Mekanism, GregTech, Pyrotech.
Étudié dans : la mécanique de Create ([M28](audit-create-mecanique.md#m28), [M29](audit-create-mecanique.md#m29)) ; l'industrie de la suite
Create ([15](audit-suite-industrie.md#15)) ; la cuisine et le vivant ([A8](audit-vivant.md#a8)) ; les mods d'industrie
([B1](audit-industrie.md#b1)).

**Fichiers.** `science/src/broyage.rs` (neuf), `science/src/matieres.rs`, `shared/src/lots.rs`, `server/src/tas.rs`, `server/src/fours.rs`,
`shared/src/usa/machines.rs`.

**Fini quand** ces essais passent :

- `broyer_coute_ce_que_dit_bond` : une tonne de minerai de fer passée de 30 cm à 0,1 mm prend 13,3 kWh, à 5 % près.
- `un_crible_ne_perd_rien` : la masse est la même avant et après, et aucun grain trop gros ne passe.
- `la_meule_va_a_la_force_de_l_eau` : le débit de farine suit la puissance de la roue.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Meule à bras | Taille de pierre | 600 × 600 × 400 | granite 47 L, chêne 20 L | 140 kg |
| Bocard à trois pilons | Atelier de montage | 1 600 × 900 × 3 200 | chêne 420 L, fonte 25 L, acier 4,0 L | 505 kg |
| Paire de meules de moulin | Taille de pierre | 1 300 × 1 300 × 620 | granite 743 L, acier 4,0 L | 2,0 t |
| Concasseur à mâchoires | Fonderie | 1 200 × 800 × 1 100 | acier 100 L | 785 kg |
| Broyeur à boulets d'un mètre | Atelier de montage | 1 600 × 1 300 × 1 400 | acier 259 L | 2,0 t |
| Tamis à secousses | Établi | 1 500 × 700 × 900 | chêne 60 L, acier 2,0 L | 58 kg |
| Crible tournant | Atelier de montage | 3 000 × 900 × 1 300 | acier 30 L, chêne 100 L | 305 kg |

<a id="mo13"></a>

### MO13. Laver et enrichir le minerai

*Gros.* Dépend de : [MO12](02-travailler-la-matiere.md#mo12), [RM34](../plan-realisme-astral/07-monde.md).

**But.** Tirer plus de métal du même minerai, sans en créer.

**La loi.** Un grain tombe dans l'eau à v = Δρ·g·d² ÷ 18μ (Stokes) : au dixième de millimètre, 9 mm/s pour le quartz et 36 pour la galène.
Deux grains se trient bien si (Δρ lourd ÷ Δρ léger) passe 2,5, et pas du tout sous 1,25 ; l'or est à 10,3
([université d'Alaska](https://millops.community.uaf.edu/?p=1355)). La mousse reprend 78 à 86 % du cuivre en une étape
([essais](https://link.springer.com/article/10.1007/s40090-014-0025-5)). Teneurs vraies : le fer de 30 à 65 %, le cuivre autour de 0,6 %,
l'or quelques grammes par tonne.

**Ce qu'on fait.** Un minerai broyé est un mélange de minéral utile et de gangue. On le trie par le poids (batée, rampe de lavage, table à
secousses), par l'aimant, ou par des bulles qui n'accrochent que le minéral. Plus le grain est fin, mieux il se sépare, et plus on en perd
dans l'eau. Aucun procédé ne double le métal : mieux trier, c'est perdre moins. Les boues se gardent derrière une digue ou salissent la
rivière. Une pièce sale se lave de même : bain chaud, soude et brosse, ou ultrasons pour les plus fines.

**D'où vient l'idée.** Create (lavage au ventilateur, concassés), Mekanism (×2 à ×5), GregTech, Immersive Engineering, Rockhounding. Étudié
dans : l'industrie de la suite Create ([33](audit-suite-industrie.md#33)) ; les mods d'industrie ([B2](audit-industrie.md#b2),
[B3](audit-industrie.md#b3), [B4](audit-industrie.md#b4), [B6](audit-industrie.md#b6)).

**Fichiers.** `science/src/separation.rs` (neuf), `shared/src/lots.rs`, `shared/src/planete/gisements.rs`, `server/src/science.rs`,
`server/src/tas.rs`.

**Fini quand** ces essais passent :

- `le_metal_ne_double_jamais` : quel que soit l'ordre des machines, le métal sorti reste sous le métal entré.
- `la_batee_garde_l_or` : au lavage d'un sable aurifère, l'or reste au fond et le quartz part.
- `deux_passages_recuperent_plus` : le second passage rend du métal, toujours moins que le premier.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Batée | Établi | 400 × 400 × 80 | acier 0,2 L | 1,4 kg |
| Rampe de lavage à tasseaux | Établi | 3 000 × 350 × 300 | pin 50 L, laine 3,0 L | 25 kg |
| Table à secousses | Atelier de montage | 2 400 × 1 200 × 900 | chêne 140 L, caoutchouc 10 L, acier 10 L | 185 kg |
| Tambour à aimants | Atelier de montage | 900 × 600 × 700 | acier 12 L, ferrite 6,0 L, caoutchouc 2,0 L | 125 kg |
| Cellule à bulles de cinq cents litres | Atelier de montage | 1 000 × 1 000 × 1 500 | acier 30 L, caoutchouc 4,0 L | 240 kg |
| Bassin de décantation | Sur le terrain | 4 000 × 4 000 × 2 000 | béton 3,5 m³ | 8,1 t |

<a id="mo14"></a>

### MO14. Couler au moule

*Gros.* Dépend de : [RD14](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Verser du métal dans un creux qu'on a dessiné, et en sortir la pièce.

**La loi.** Une pièce fige en t = B·(volume ÷ surface)² : un cube d'acier de 10 cm dans du sable, neuf minutes avec B = 2 s/mm²
([règle de Chvorinov](https://en.wikipedia.org/wiki/Chvorinov%27s_rule)). En refroidissant, la fonte perd 1 % de longueur, l'acier 2 %,
l'aluminium et le laiton 1,3 à 1,7 % ([retraits](https://web.mit.edu/2.008/www/lectures/2.008_13Casting_05S_print.pdf)).

**Ce qu'on fait.** Un moule est un volume en creux, bâti à l'atelier : sable tassé, argile cuite, fonte, cire perdue. Le métal liquide y
coule de la poche, se fige du bord vers le cœur et se retire. Une partie épaisse loin de la masselotte garde un trou ; une paroi trop fine
se fige avant d'être pleine ; un moule humide éclate. Le verre, la barbotine, le chocolat et la glace se moulent par la même voie. Un moule
qui tourne (coulée centrifuge) donne un tuyau ou une bague sans trou.

**D'où vient l'idée.** Create: Metallurgy, The Factory Must Grow, Create Big Cannons (coulée), Molten Metals, Tradeworks, Tinkers'
Construct. Étudié dans : la mécanique de Create ([M40](audit-create-mecanique.md#m40)) ; l'industrie de la suite Create
([12](audit-suite-industrie.md#12)) ; les mods d'industrie ([D4](audit-industrie.md#d4), [D5](audit-industrie.md#d5)).

**Fichiers.** `science/src/fonderie.rs` (neuf), `science/src/fluides.rs`, `science/src/ouvrage.rs`, `server/src/forge.rs`,
`shared/src/forge.rs`, `client/src/postes/forge.rs`.

**Fini quand** ces essais passent :

- `un_cube_d_acier_met_neuf_minutes` : à 20 % près, et un cube deux fois plus gros met quatre fois plus longtemps.
- `la_piece_est_plus_petite_que_son_moule` : un mètre de fonte perd un centimètre.
- `une_paroi_trop_fine_ne_se_remplit_pas` : l'atelier l'annonce avant la coulée.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Châssis de moulage et son sable | Établi | 600 × 500 × 300 | pin 12 L, sable 70 L | 120 kg |
| Modèle en bois et sa masselotte | Établi | 300 × 300 × 80 | pin 2,0 L | 1,0 kg |
| Poche de coulée à main, dix kilos | Forge | 1 200 × 180 × 160 | acier 0,8 L, argile 1,0 L | 8,1 kg |
| Poche à bascule, deux cents kilos | Atelier de montage | 900 × 700 × 900 | acier 12 L, argile 20 L | 130 kg |
| Lingotière à cinq empreintes | Moule de sable | 450 × 250 × 90 | fonte 6,0 L | 43 kg |
| Cubilot de soixante centimètres | Atelier de montage | 900 × 900 × 3 200 | acier 30 L, brique 450 L | 1,1 t |

<a id="mo15"></a>

### MO15. Forger, laminer, étirer, emboutir

*Gros.* Dépend de : [RN43](../plan-realisme-astral/04-machines.md), [RD14](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Changer la forme du métal sans changer sa masse.

**La loi.** Le travail vaut σ·ln(S₀/S₁) par volume. De 20 à 2 mm d'épaisseur, à chaud (environ 100 MPa), un kilo d'acier prend 29 kJ ; à
froid, trois à cinq fois plus. L'acier se forge vers 1 230 °C ([températures](https://en.wikipedia.org/wiki/Forging_temperature)), et deux
pièces se soudent au marteau entre 50 et 90 % de leur température de fusion
([TWI](https://www.twi-global.com/technical-knowledge/faqs/what-is-forge-welding)).

**Ce qu'on fait.** [RN43](../plan-realisme-astral/04-machines.md) donne le mouvement du martinet, de la presse, du laminoir et du banc à
tirer ; ce lot dit ce que devient le métal. Au rouge clair, il est tendre. À l'enclume, chaque coup déplace des cases de métal chaud :
étirer pousse vers les bouts, refouler épaissit, plier tourne sur l'arête, percer enlève. À froid, le métal durcit, puis se fend : on le
recuit. De là viennent tôle, fil, tube roulé, profilé, rivet, clou, douille. L'arc et la brasure joignent deux pièces, et leur cordon a sa
propre résistance.

**D'où vient l'idée.** Create (presse), Crafts & Additions (laminoir), Vintage Improvements, TFMG, Immersive Engineering, SpaceCraft
(soudeuse). Étudié dans : la mécanique de Create ([M26](audit-create-mecanique.md#m26)) ; l'industrie de la suite Create
([13](audit-suite-industrie.md#13), [14](audit-suite-industrie.md#14), [16](audit-suite-industrie.md#16)) ; les mods d'industrie
([C3](audit-industrie.md#c3), [D1](audit-industrie.md#d1), [D2](audit-industrie.md#d2), [D3](audit-industrie.md#d3),
[D6](audit-industrie.md#d6), [K2](audit-industrie.md#k2)).

**Fichiers.** `science/src/deformation.rs` (neuf), `server/src/forge.rs`, `shared/src/forge.rs`, `shared/src/ateliers.rs`,
`server/src/ateliers.rs`, `client/src/postes/forge.rs`.

**Fini quand** ces essais passent :

- `laminer_garde_la_masse` : l'épaisseur divisée par dix, la surface multipliée par dix, au gramme près.
- `l_acier_froid_se_fend` : au-delà de sa limite, la tôle se fend ; recuite, elle repart.
- `un_cordon_tient_ce_qu_il_vaut` : une éprouvette soudée casse au cordon s'il est trop mince, à côté sinon.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Étampe et contre-étampe | Forge | 200 × 200 × 160 | acier 4,0 L | 31 kg |
| Filière à dix trous | Forge | 300 × 100 × 40 | acier 1,1 L | 8,6 kg |
| Paire de cylindres de laminoir | Centre d'usinage | 560 × 150 × 300 | acier 14 L | 105 kg |
| Presse à friction | Fonderie | 900 × 700 × 1 900 | fonte 90 L, acier 20 L, bronze 2,0 L | 825 kg |
| Cintreuse à trois rouleaux | Forge | 900 × 400 × 600 | acier 13 L | 100 kg |
| Poste à souder à l'arc | Atelier de montage | 500 × 350 × 400 | acier 4,8 L, cuivre 1,5 L | 51 kg |
| Chalumeau et ses deux bouteilles | Atelier de montage | 700 × 450 × 1 500 | acier 11 L, laiton 0,3 L, caoutchouc 1,2 L | 90 kg |

<a id="mo16"></a>

### MO16. Tourner, percer, fraiser

*Moyen.* Dépend de : [MO11](02-travailler-la-matiere.md#mo11), [MO04](01-mecanique.md#mo04), [MO10](01-mecanique.md#mo10),
[RN43](../plan-realisme-astral/04-machines.md).

**But.** Faire une pièce juste au dixième de millimètre, avec une machine que l'on a bâtie.

**La loi.** Ôter un centimètre cube d'acier doux coûte 2,3 à 3,6 kJ, et de fonte grise 1,3 à 2,1
([efforts de coupe](https://www.keyence.com/ss/products/measure-sys/machining/formula/cutting.jsp)) : un kilo de copeaux d'acier prend donc
320 kJ, soit une heure et demie de pédale ou six minutes et demie à un kilowatt. Avec un outil d'acier rapide, le bronze se coupe à 24 à 45
mètres par minute, l'aluminium à 120 à 300 ([vitesses de coupe](https://en.wikipedia.org/wiki/Speeds_and_feeds)).

**Ce qu'on fait.** Le centre d'usinage taille déjà au millimètre, mais rien ne dit ce qu'il dépense. Ici, chaque machine se bâtit et se mène
par un arbre ([RN43](../plan-realisme-astral/04-machines.md)) : tour à perche, tour à métaux, perceuse, étau-limeur, fraiseuse, rectifieuse,
affûteuse. Le copeau se pèse et se refond. La pièce chauffe, l'arête s'émousse, et s'émousse bien plus vite si l'on force l'allure ; on
arrose, on affûte. Une vis mère donne le pas d'un filet, un plateau diviseur les dents d'un pignon. Le tour à copier suit un gabarit : c'est
la première pièce faite en série, et sa précision est celle du modèle. Le jeu d'une machine usée se retrouve dans la pièce.

**D'où vient l'idée.** Create: Vintage Improvements, Create: Dreams & Desires, Create: Sandpapers, Electrodynamics, RotaryCraft, GregTech.
Étudié dans : l'industrie de la suite Create ([14](audit-suite-industrie.md#14)) ; les mods d'industrie ([K2](audit-industrie.md#k2)).

**Fichiers.** `science/src/usinage.rs` (neuf), `science/src/matieres.rs`, `server/src/ateliers.rs`, `shared/src/ateliers.rs`,
`client/src/atelier.rs`.

**Fini quand** ces essais passent :

- `le_copeau_a_son_prix` : un kilo d'acier tourné demande 320 kJ, à 20 % près, et la pièce perd ce kilo.
- `le_filet_suit_la_vis_mere` : au pas demandé, à 1 % près, sur dix centimètres.
- `la_copie_vaut_son_gabarit` : dix manches de pioche sortent pareils, à un demi-millimètre près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Tour à perche | Établi | 1 800 × 700 × 1 300 | chêne 70 L, acier 0,3 L | 51 kg |
| Tour à métaux, un mètre entre pointes | Atelier de montage | 1 900 × 800 × 1 300 | fonte 75 L, acier 12 L, bronze 0,8 L | 640 kg |
| Perceuse à colonne | Atelier de montage | 600 × 400 × 1 700 | fonte 22 L, acier 6,0 L | 205 kg |
| Étau-limeur à bielle | Atelier de montage | 1 600 × 700 × 1 300 | fonte 90 L, acier 20 L | 805 kg |
| Fraiseuse à genouillère | Atelier de montage | 1 500 × 1 500 × 1 700 | fonte 110 L, acier 20 L, bronze 1,0 L | 960 kg |
| Meule à affûter et son auge | Atelier de montage | 900 × 600 × 900 | grès 28 L, chêne 30 L, acier 0,9 L | 93 kg |
| Mandrin à trois mors de vingt centimètres | Centre d'usinage | 200 × 200 × 90 | acier 1,8 L | 14 kg |
| Plateau diviseur à trois rangs de trous | Centre d'usinage | 260 × 200 × 240 | fonte 2,2 L, acier 0,6 L, bronze 0,3 L | 23 kg |
| Gabarit et palpeur de tour à copier | Atelier de montage | 1 200 × 400 × 300 | fonte 4,0 L, acier 3,0 L | 52 kg |
| Jeu de dix filières à étirer | Centre d'usinage | 300 × 60 × 25 | acier 0,4 L | 3,2 kg |

<a id="mo17"></a>

### MO17. Mélanger et pétrir

*Moyen.* Dépend de : [RN43](../plan-realisme-astral/04-machines.md), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Faire du mortier, de la peinture, de la pâte ou un alliage, aux bonnes proportions.

**La loi.** Une pale en eau agitée prend P = Np·ρ·N³·D⁵, avec Np ≈ 5 pour une turbine
([nombre de puissance](https://dx.doi.org/10.1615/AtoZ.a.agitation_devices)) : un mètre cube, 33 cm, trois tours par seconde, 530 W. Deux
fois plus vite, huit fois plus cher.

**Ce qu'on fait.** Une pale dans une cuve mélange ce qu'elle remue. Une pâte épaisse freine davantage. Le mélange garde la masse et la
composition de ce qu'on y a mis ; trop court, il reste inégal, et cela se voit à la pièce finie. Ce qui se dissout suit sa solubilité et sa
chaleur. Aucune liste de recettes : le résultat dépend des proportions.

**D'où vient l'idée.** Create (mélangeur et bassine), Create: Metallurgy, Immersive Engineering (mélangeur, béton), Ratatouille. Étudié
dans : la mécanique de Create ([M27](audit-create-mecanique.md#m27)).

**Fichiers.** `science/src/melange.rs` (neuf), `science/src/fluides.rs`, `science/src/substances.rs`, `science/src/chimie.rs`,
`server/src/science.rs`.

**Fini quand** ces essais passent :

- `deux_fois_plus_vite_huit_fois_plus_cher` : la puissance lue sur l'arbre suit le cube de la vitesse à 10 % près.
- `le_melange_garde_ses_masses` : ce qui sort a la composition de ce qui est entré.
- `un_mortier_mal_gache_tient_mal` : sable et chaux mal mélangés donnent une éprouvette inégale.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Fouet à manivelle | Établi | 300 × 100 × 120 | acier 0,1 L, laiton 30 mL | 1,2 kg |
| Cuve à pales de deux cents litres | Atelier de montage | 800 × 800 × 1 400 | acier 4,8 L | 38 kg |
| Bétonnière de cent vingt litres | Atelier de montage | 1 200 × 800 × 1 400 | acier 8,0 L, fonte 2,0 L | 77 kg |
| Malaxeur à argile | Atelier de montage | 1 500 × 500 × 600 | acier 20 L, chêne 50 L | 190 kg |
| Pétrin à spirale | Atelier de montage | 900 × 600 × 1 200 | acier 12 L, fonte 10 L, cuivre 0,8 L | 175 kg |
| Agitateur magnétique | Centre d'usinage | 160 × 160 × 90 | acier 0,4 L, alnico 20 mL, cuivre 80 mL | 4,0 kg |

<a id="mo18"></a>

### MO18. Presser, filtrer, essorer, polir

*Moyen.* Dépend de : [MO17](02-travailler-la-matiere.md#mo17).

**But.** Séparer un jus de sa pulpe, l'eau du linge, la crème du lait.

**La loi.** L'eau traverse un filtre selon la pression et la finesse (loi de Darcy). Une essoreuse de 50 cm à 1 200 tours par minute tire
400 fois plus fort que le poids.

**Ce qu'on fait.** Pressoir à vis, presse à huile, filtre de toile, décanteur, essoreuse, écrémeuse. Ce qui sort dépend de la pression, du
temps et de ce qu'il restait à prendre. Le même lot use une surface : un grain dur raye plus tendre que lui, du grès au papier de verre et à
la pâte à polir.

**D'où vient l'idée.** Create (papier de verre, lavage), Create: Garnished, Croptopia, Productive Farming, Create: Mechanical Extruder.
Étudié dans : l'industrie de la suite Create ([15](audit-suite-industrie.md#15)) ; les transports et le monde
([B5](audit-transports-monde.md#b5)) ; la cuisine et le vivant ([A9](audit-vivant.md#a9)).

**Fichiers.** `science/src/separation.rs` (neuf, avec [MO13](02-travailler-la-matiere.md#mo13)), `science/src/fluides.rs`,
`server/src/science.rs`, `shared/src/lots.rs`.

**Fini quand** ces essais passent :

- `le_pressoir_rend_son_jus` : cent kilos de raisin rendent 60 à 75 L, et jamais plus que leur eau.
- `l_essoreuse_vide_la_toile` : la toile garde de moins en moins d'eau quand la vitesse monte.
- `on_ne_polit_pas_plus_dur_que_soi` : le grès use le calcaire, pas l'acier trempé.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Pressoir à vis de cent litres | Établi | 1 100 × 1 100 × 2 000 | chêne 320 L, acier 12 L | 320 kg |
| Presse à coins pour l'huile | Établi | 2 500 × 700 × 1 000 | chêne 900 L | 630 kg |
| Filtre-presse à dix plateaux | Fonderie | 1 200 × 500 × 900 | fonte 50 L, acier 10 L, coton 2,0 L | 440 kg |
| Essoreuse à panier | Atelier de montage | 800 × 800 × 1 000 | acier 14 L, fonte 10 L | 180 kg |
| Écrémeuse à manivelle | Centre d'usinage | 400 × 400 × 700 | acier 3,0 L, fonte 3,0 L | 45 kg |
| Touret à polir | Centre d'usinage | 500 × 250 × 250 | acier 2,6 L, coton 1,2 L, cuivre 0,4 L | 25 kg |
| Feuille de papier de verre | Mains nues | 280 × 230 × 5 | papier 30 mL, quartz 10 mL | 50 g |

<a id="mo19"></a>

### MO19. Souffler et aspirer

*Moyen.* Dépend de : [RN43](../plan-realisme-astral/04-machines.md), [RN46](../plan-realisme-astral/04-machines.md).

**But.** Sécher, attiser, refroidir, dépoussiérer et vanner avec de l'air.

**La loi.** Puissance = débit × pression ÷ rendement. Sécher un kilo d'eau demande 2,45 MJ. Un grain de blé tombe à 8 m/s dans l'air, sa
balle à moins de 3.

**Ce qu'on fait.** Une hélice dans une gaine donne du débit ; un soufflet, un ventilateur à roue ou un compresseur donnent de la pression.
L'air sèche ce qu'il touche, attise, refroidit, porte la poussière et l'odeur. Un cyclone la sépare, un tarare vanne. Un ventilateur ne lave
pas et ne cuit pas : il porte la chaleur d'un feu, rien d'autre.

**D'où vient l'idée.** Create (ventilateur), Create: Dragons Plus, Create: Dreams & Desires, Pyrotech, Cold Sweat. Étudié dans : la
mécanique de Create ([M20](audit-create-mecanique.md#m20), [M23](audit-create-mecanique.md#m23)) ; l'industrie de la suite Create
([28](audit-suite-industrie.md#28)) ; les mods d'industrie ([A6](audit-industrie.md#a6), [J1](audit-industrie.md#j1)).

**Fichiers.** `science/src/fluides.rs`, `science/src/engin/flot.rs`, `science/src/exemples/air.rs` (neuf), `server/src/science.rs`,
`server/src/gaz.rs` (neuf, avec [RN46](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `le_ventilateur_paie_son_souffle` : la puissance prise à l'arbre est débit × pression ÷ rendement, à 10 % près.
- `le_tarare_separe_la_balle` : le grain tombe, la balle s'envole, et trop de vent emporte tout.
- `le_foin_seche_plus_vite` : l'air sec en mouvement sèche plus vite que l'air calme, à énergie comptée.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Ventilateur de forge à manivelle | Atelier de montage | 900 × 700 × 1 000 | acier 6,0 L, fonte 3,0 L | 69 kg |
| Ventilateur de mine en bois, deux mètres | Atelier de montage | 2 500 × 1 000 × 2 300 | chêne 350 L, acier 6,0 L | 290 kg |
| Compresseur à piston et sa cuve | Atelier de montage | 1 200 × 450 × 900 | acier 12 L, fonte 5,0 L | 130 kg |
| Cyclone à poussière | Établi | 600 × 600 × 1 800 | acier 4,5 L | 35 kg |
| Tarare à grain | Établi | 1 600 × 700 × 1 400 | pin 100 L, acier 4,0 L | 81 kg |
| Gaine de tôle de trente centimètres | Établi | 2 000 × 300 × 300 | acier 1,5 L | 12 kg |

<a id="mo20"></a>

### MO20. Filer, tisser et coudre à la machine

*Moyen.* Dépend de : [RV46](../plan-realisme-astral/06-vivant.md), [RN43](../plan-realisme-astral/04-machines.md),
[MO07](01-mecanique.md#mo07), [MO03](01-mecanique.md#mo03).

**But.** Vêtir un village sans y passer l'hiver.

**La loi.** Un métier à navette bat 150 à 200 coups par minute, le métier du Lancashire 220 à 260
([métier mécanique](https://en.wikipedia.org/wiki/Power_loom)) : à vingt fils par centimètre, 7 à 13 cm de toile par minute. Un métier
Jacquard lit une carte par coup ; le portrait de son inventeur en a demandé 24 000
([Jacquard](https://en.wikipedia.org/wiki/Jacquard_machine)).

**Ce qu'on fait.** [RV46](../plan-realisme-astral/06-vivant.md) file et tisse à la main. Ici, la même étoffe sort d'une machine que mène un
arbre : carde, banc à broches, métier dont les cames lèvent les fils, lancent la navette et tassent la trame. Un fil casse, et le métier
doit s'arrêter seul. Le motif est une suite de cartes percées que l'on perce soi-même, et que l'on prête. La tricoteuse à aiguilles fait les
bas, la machine à coudre noue deux fils à chaque point, la cuve teint avec la garance, l'indigo ou la gaude, fixés à l'alun. La poussière de
coton fait tousser, et brûle. Rideau, auvent, voile, parapluie et bâche viennent de là.

**D'où vient l'idée.** Create: Cotton, Create: Textile Works, Create: Forever Content Mod (machine à coudre), Create: Apparel.

**Fichiers.** `science/src/toile.rs` (neuf), `science/src/machine.rs`, `server/src/ateliers.rs`, `server/src/coutures.rs`,
`shared/src/ateliers.rs`.

**Fini quand** ces essais passent :

- `la_toile_pese_son_fil` : l'étoffe pèse le fil qu'elle a pris, à 1 % près.
- `la_carte_fait_le_motif` : les mêmes cartes refont le même dessin, au fil près.
- `le_fil_casse_arrete_le_metier` : en moins de trois coups, et rien ne se tisse de travers.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Rouet à pédale | Établi | 900 × 500 × 1 000 | chêne 12 L, acier 0,1 L | 9,2 kg |
| Carde à rouleau | Atelier de montage | 1 400 × 1 000 × 1 200 | chêne 110 L, fonte 20 L, cuir 6,0 L, acier 3,0 L | 250 kg |
| Banc à filer de cinquante broches | Atelier de montage | 3 000 × 900 × 1 700 | fonte 60 L, acier 20 L, pin 30 L, cuir 2,0 L | 605 kg |
| Métier mécanique d'un mètre de large | Atelier de montage | 1 800 × 1 500 × 1 500 | fonte 70 L, acier 15 L, chêne 50 L | 655 kg |
| Mécanique Jacquard de cent crochets | Atelier de montage | 900 × 600 × 900 | chêne 35 L, acier 3,0 L, laiton 1,0 L | 57 kg |
| Chaîne de deux cents cartes percées | Établi | 400 × 300 × 250 | papier 4,3 L, chanvre 0,3 L | 3,7 kg |
| Tricoteuse à cent vingt aiguilles | Centre d'usinage | 900 × 250 × 150 | acier 1,5 L, laiton 0,3 L | 14 kg |
| Machine à coudre à manivelle | Centre d'usinage | 420 × 200 × 300 | fonte 1,2 L, acier 0,3 L | 11 kg |
| Cuve à teindre de deux cents litres | Forge | 700 × 700 × 700 | cuivre 4,9 L | 44 kg |
