# 02 — L'eau sous pression, la vapeur, le vent (étape S3)

## Où c'est

| Quoi | Fichier |
|---|---|
| L'eau et sa vapeur : tables IAPWS de 0 à 374 °C, l'état d'un creux d'après ce qu'il contient | `science/src/eau.rs` |
| Les creux des pièces, les tuyaux, ce qui coulisse, les fuites, l'éclatement | `science/src/fluides.rs` |
| Ce qui flotte : enfoncement, stabilité | `science/src/flotte.rs` |
| Les flammes sous une chaudière, la poussée sur les pales | `science/src/machine.rs` |
| Les plans tout faits et deux montages | `science/src/exemples.rs` |
| L'eau du monde autour des pièces, le seau, la sauvegarde (`fluides.bin`), la vitrine | `server/src/science.rs` |
| L'eau et les coulisseaux à l'écran | `client/src/pieces.rs` |

## Les lois

- **Un creux est un volume.** Le noyau trouve tout seul les vides d'une pièce et ceux que plusieurs pièces forment ensemble. Chacun
  garde sa masse d'air, sa masse d'eau et son énergie ; la pression et la température en découlent, vapeur comprise.
- **Ce qui coule** va de la plus forte pression à la plus faible, avec son poids, son élan, le frottement des parois (Haaland,
  Darcy), les pertes des coudes et des élargissements (Borda-Carnot, Idelchik). Un gaz ne dépasse pas la vitesse du son.
- **Ce qui coulisse** : une matière de forme « Glisse » se déplace le long d'un axe, dans le jeu qu'on lui donne. La pression la
  pousse, son poids la retient, et l'eau ou la vapeur fuient par le jeu, comme le cube de sa largeur.
- **Une came** pousse ce qu'elle touche : la course se lit dans la forme des deux pièces, sans rien déclarer.
- **La chaleur** passe des parois à l'eau, l'eau bout, la vapeur se condense sur ce qui est froid. Un feu chauffe la pièce du
  dessus et celles d'à côté.
- **L'éclatement** : quand la poussée sur une coupe dépasse ce que la matière supporte, la pièce éclate. Le métal chaud tient
  moins bien.

Rien dans le code ne sait ce qu'est une machine à vapeur, une pompe, un robinet ou un clapet.

## Comparé à la réalité (`science/tests/fluides.rs`)

| Essai | Le noyau | La réalité |
|---|---|---|
| La pression au fond de dix mètres d'eau | 97 843 Pa | 97 886 Pa (ρgh) |
| Une cuve qui se vide par un trou de 2 cm | 987 s | 957 à 1 089 s (Torricelli, trou réel) |
| L'eau qui se balance dans un tube en U | 1,74 s la demi-période | 1,738 s |
| Le débit d'un long tuyau | 541 kg/s | 536 kg/s (Darcy) |
| L'air d'une pompe à vélo | 144 371 Pa, 324 K | compression adiabatique |
| Une chaudière jusqu'à 10 bars | suit la courbe de saturation ; 231,9 MJ donnés, 231,1 gardés | tables de la vapeur |
| Un cube de moitié moins dense que l'eau | enfoncé de la moitié | Archimède |
| Une presse hydraulique | le petit piston lève le grand | Pascal |
| Un clapet | 479 kg/s dans un sens, 0,03 dans l'autre | pareil |
| Un robinet sous une cuve de 480 kg | fermé, il tient ; ouvert, il laisse 58 kg/s | pareil |
| Une machine à vapeur à 3 bars | tourne entre 72 et 81 tours par minute ; arrêtée au point mort, il faut la lancer à la main | une vraie machine à un cylindre aussi |
| Une pompe à piston | 43,0 kg par tour ; l'arbre donne 1,8 fois le poids levé | 43,9 kg de cylindrée |
| Un moulin de quatre ailes, vent de 8 m/s | 11 % de ce qui passe | moins de 59 % (Betz) ; un vieux moulin, 10 à 25 % |
| Une turbine sous cinq mètres de chute | 11,7 kW | 45 kW au plus pour une roue parfaite à cette vitesse (Euler) |
| Une barge de tôle de 22 tonnes | enfoncée de 1,49 m, se tient droite ; percée, elle coule | Archimède, Bouguer |
| Un ballon de verre chauffé | éclate à 48 bars | 50 bars (paroi mince) |
| Un feu de charbon sous 144 kg d'eau | elle bout au bout de douze minutes | l'ordre de grandeur d'un vrai foyer |

## En jeu

1. **Atelier** : deux formes de plus, « Glisse » et « Percé » (un trou rond, au micromètre). De l'**eau douce** dessinée dans une
   pièce la remplit quand on la pose. L'atelier dit si la pièce flotte, et de combien elle s'enfonce.
2. **Dix-neuf plans de plus** : tuyaux, cuves, robinet, clapet, foyer, chaudière, cylindre, tiroir, came, volant, arbre, palier,
   moyeu, voile de moulin, roue de turbine.
3. **Le seau** se verse dans une pièce ouverte en haut ou sur le côté ; une pièce fermée n'en prend pas.
4. **La main** pousse ce qui coulisse dans le sens du regard ; accroupi, on le tire.
5. **La torche** allume le foyer.
6. **Le multimètre** lit aussi les bars, les degrés, les litres, le débit et la course d'un piston.
7. Une pièce plongée dans une rivière ou la mer reçoit leur vraie pression, plus forte en profondeur. Ce qu'une pièce déverse dans
   l'air fait des éclaboussures, puis un bloc d'eau à chaque mètre cube.

`EPICUBE_VITRINE=16 EPICUBE_VITRINE_EAU=1` bâtit devant le joueur une machine à vapeur sous pression, une pompe sur son bassin, une
cuve et son robinet.

## Approximations, dites franchement

- **Tout se joue à la case près (6,25 cm).** Une lumière de tiroir s'ouvre case par case. Des pales épaisses de deux cases ne
  couvrent que les deux tiers du tuyau, et leurs bords freinent : une turbine reste loin des 80 % des vraies.
- Un creux a une seule température et une seule pression. L'air des tuyaux ne pèse rien : pas de tirage dans une cheminée.
- Une ouverture de plus de 25 cases sur l'air libre compte comme « dehors ».
- L'eau est un peu plus élastique que la vraie, pour que le calcul tienne : les coups de bélier sont adoucis.
- L'eau douce seulement : elle ne gèle pas, ne se mélange pas ; l'eau salée et les acides restent des bains de pile.
- Le courant électrique ne suit pas une pièce qui coulisse. Deux coulisseaux du même axe qui se touchent n'en font qu'un.
- Un arbre ne traverse pas un palier : le palier le tient par un bout.
- L'eau du monde ne baisse pas quand on y pompe. Une pièce cassée perd l'eau qu'elle tenait. Une pièce posée dans une rivière
  prend la place du bloc d'eau : on voit un creux autour d'un tuyau mince.
- Une voile est une planche : elle ne se gonfle pas et ne se déchire pas.
- La flottaison se calcule à l'atelier ; un bateau de pièces ne bouge pas encore (étape S7).

## Ce qui manque encore

Les membranes souples, les cheminées, les autres liquides et les gaz qui brûlent (étape S4), les coques qui naviguent (étape S7).
