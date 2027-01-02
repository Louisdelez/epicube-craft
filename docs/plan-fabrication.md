# Tout se fabrique à l'atelier

Demande de Louis (31/12/2026) : plus une seule recette de l'ancien système. Une épée, une pioche, un four, un coffre, une montre : tout se
bâtit morceau par morceau, en vraies matières et sous une vraie physique. Les anciennes recettes deviennent des schémas ; celles qui n'avaient
pas de sens changent. L'objet fini, lui, garde l'allure qu'il a toujours eue : on n'y voit ni cube, ni joint, ni quadrillage.

## 1. Ce que fait le joueur

1. Il ouvre un atelier : ses **mains** (partout, sans rien poser), l'**établi**, la **forge**, la **taille de pierre**, le **métier à tisser**, ou l'une des
   dix machines de [plan-ateliers.md](plan-ateliers.md).
2. Il choisit la taille du morceau, puis pose ses morceaux un par un, comme des blocs. Il a trente-quatre formes : cube, demi-dalle, planche,
   escalier, pente, coin, cylindre, pointe... ; **F** change de forme, **X** la tourne, **L** montre l'objet fini.
3. Ou bien il prend un schéma dans la bibliothèque. Le schéma ne donne rien : il montre en transparence ce qu'il faut poser, étape par étape,
   comme la notice d'un Lego.
4. Il fabrique. Chaque matière se paie au kilo, prise dans le sac : d'abord les restes, puis les objets entiers. Ce qui reste d'un objet
   entamé revient en **chute**, qui ressert.

## 2. Ce que l'atelier en fait

| Ce que l'on a bâti | Ce que l'on reçoit |
|---|---|
| Un schéma du jeu, à l'identique | l'objet du jeu |
| Un outil ou une arme de son invention | un outil qui marche, avec son propre dessin en main |
| Un ouvrage de blocs | des blocs du monde, câblés et reliés |
| Autre chose | l'ouvrage lui-même, à sa vraie taille |

**Un outil inventé** se reconnaît à sa forme (`shared/src/outils.rs`) : le manche, la tête, de quel côté elle dépasse, si elle est large, pointue ou
longue. Sa matière dit ce qu'il mine, par sa dureté Vickers : cuivre 40, fer 80, bronze 220, acier trempé 900, granite 850, quartz 1 200
([Föll, université de Kiel](https://www.tf.uni-kiel.de/matwis/amat/iss/kap_3/backbone/r3_3_2.html)). La pierre est dure mais elle casse : elle
passe après le fer. Il faut pouvoir le tenir : de vingt centimètres à deux mètres et demi, moins de huit kilos, d'un seul tenant.

**Le poids** de tout objet est celui de ses morceaux. Une pioche a une tête d'environ deux kilos sur un manche de quatre-vingt-dix centimètres
([Screwfix](https://www.screwfix.com/p/roughneck-mattock-pick-twin-pack/36434),
[Canadian Tire](https://www.canadiantire.ca/en/pdp/yw-pick-mttck-5lb-0594831p.0594831.html)) ; un katana pèse un peu plus d'un kilo, huit millimètres au
dos et quatre à la pointe ([Katana](https://www.wikipedia.org/wiki/Katana), [katana-sword.com](https://katana-sword.com/blogs/katana-blog/how-long-is-a-katana)).

## 3. Qui fait quoi

| Où | Le plus fin | Le plus grand | Ce qu'on y travaille |
|---|---|---|---|
| Mains nues | 5 mm | 3 m | fendre, casser, lier, pétrir, empiler ; pas de métal ni de verre ; six kilos au plus en petits morceaux |
| Établi | 1 mm | 4 m | le bois, la tôle jusqu'à trois millimètres, le petit métal à froid |
| Forge | 1 mm | 4 m | le fer et l'acier, au feu ; deux cents kilos de métal au plus |
| Taille de pierre | 5 mm | 4 m | la pierre, la brique, la tuile, le verre |
| Métier à tisser | 1 mm | 4 m | les étoffes, le cuir, la corde |

**La forge veut un vrai feu.** Le fer se bat de 900 à 1 250 °C : il faut à trois blocs un foyer qui y monte. Un acier à un demi pour cent de carbone se
forge vers 1 230 °C, le cuivre vers 900 °C ([Forging temperature](https://en.wikipedia.com/wiki/Forging_temperature),
[Forge](https://en.wikipedia.com/wiki/Forge), [TWI](https://twi-global.com/technical-knowledge/faqs/what-is-forge-welding)). Le cuivre et l'or se travaillent aussi à froid.

## 4. Le four

Un four n'est plus un bloc qui cuit : c'est un **creux bâti en brique ou en pierre**, où l'on fait du feu.

- Sa chaleur est calculée (`science::fluides`) : la masse de charbon, l'air qui entre par la gueule, la hauteur et la section de la cheminée,
  l'épaisseur des murs et ce qu'ils laissent fuir. Une cheminée plus haute tire mieux ([woodheat.org](https://woodheat.org/how-chimneys-work.html)).
- Celui du schéma a son cendrier, sa grille, son foyer, son guichet et sa cheminée. **Sans grille, le feu s'étouffe.** Garni de charbon de bois :

  | Le même four | L'air | Les braises |
  |---|---|---|
  | en pierre | 700 à 800 °C | 850 à 940 °C |
  | en pierre, un étage de cheminée en plus | 900 °C et plus | 890 à 930 °C |
  | en brique, qui garde la chaleur | 950 °C et plus | 1 050 °C et plus |

  Un fer se plante dans les braises : c'est leur chaleur que regarde la forge ; une brique cuit dans l'air du four.
- Un repas y noircirait : il se fait sur le **gril**, un bac de braises ouvert, où il fait 250 à 300 °C à hauteur de grille, ou dans un four dont
  le feu est tombé, comme le pain.
- Ce qui est trop gros s'y met **au kilo** : une boule d'argile (425 kg) laisse dans la main ce qui n'entre pas, et la terre cuite se reprend au poids.
- Une **trémie** au-dessus l'enfourne, une trémie sur le côté remet du charbon quand le foyer se vide, une trémie dessous en tire ce qui est cuit.
- Les fourneaux et les grils d'avant (ceux des villages, des vieux mondes) deviennent de vrais fours dès qu'on y touche, et rendent ce qu'ils tenaient.
- On l'ouvre d'un clic droit et on y travaille de la main : la porte, la prise d'air, la clé, le foyer, la sole ([plan-postes.md](plan-postes.md)).
- **Chaque chose a sa chaleur** (`shared/src/cuisson.rs`). La viande est cuite à 60 °C à cœur, la croûte brunit vers 150 °C et noircit au-delà de 180 °C en
  surface ([Cooking for Geeks](https://oreilly.com/library/view/cooking-for-geeks/9781449389543/ch04.html),
  [Maillard](https://www.wikipedia.org/wiki/Maillard_reaction)) ; une brique veut 875 à 900 °C ([FAO](https://www.fao.org/4/S1250E/S1250E07.htm)). Trop froid, rien ne
  se passe ; trop chaud, c'est brûlé.
- On peut en bâtir un de n'importe quelle forme : le jeu ne reconnaît pas « un four », il calcule la chaleur du creux.
- Les fours d'avant, dans les mondes existants, rendent ce qu'ils tenaient et deviennent le four du schéma.

## 5. Les schémas du jeu

- `shared/data/schemas.bin` : 2 492 schémas, un par objet qui se fabriquait, plus ceux qui n'avaient pas de recette. Chacun dit ses morceaux, ses
  étapes, ses matières au gramme près, la plus simple des machines qui sait le faire et son poids.
- Ils sont écrits par `shared/examples/fabrique` (à relancer quand on change un objet ou un poids, jusqu'à ce que rien ne bouge : voir l'en-tête de `main.rs`) : à la main
  pour les outils, les armes, les armures, les machines (`auteurs.rs`), les véhicules (`vehicules.rs`), le mobilier et les objets que l'image ne disait pas (`maison.rs`) ;
  d'après la forme du bloc ou l'image de l'objet pour les autres.
- `outils/fabrique/vrais.txt` dit de quoi une chose est **vraiment** faite, au kilo, quand l'ancienne recette ne le disait pas : tant de cuir et de bourre dans une selle, tant de
  lait dans un fromage.
- Les essais vérifient que les prix écrits sont ceux que l'on recalcule, que rien ne pèse plus que ce qu'il a coûté, qu'aucun
  marchand ne se laisse vider par une boucle, et que tout s'obtient en partant de ses mains.

## 6. Rien ne montre les cubes

- Un objet du jeu garde son image et son modèle.
- Un ouvrage du joueur reçoit une **peau** continue (`client/src/lisse.rs`, `peau.rs`) : les morceaux d'une même matière se fondent, les arêtes se
  lissent, la matière a sa vraie texture. En main, dans le sac, en icône, dans le monde et dans la bibliothèque.
- Les morceaux ne se voient que pendant que l'on construit.

## 7. Ce qui est simplifié, et dit comme tel

- La physique compte le vrai volume de chaque forme et la vraie surface par où deux morceaux se touchent ; mais un corps se cogne avec sa case entière.
- La colle et le séchage ne se jouent pas : ils sont écrits dans les étapes. La trempe se joue au bac.
- À l'atelier, le feu de la forge doit être près et assez chaud ; on n'y porte pas la pièce soi-même. À l'enclume et au bac, si.
- Une couche de teinture, de laque ou de cire se compte au mètre carré.
- Une teinture est un petit tas de pigment. Toute chose de la bonne couleur en donne (fleur, encre, betterave, safran, os, charbon...), et deux pigments
  se mêlent moitié-moitié : rouge et jaune font de l'orange. Les couleurs se mêlent comme dans le jeu d'origine, sans vraie chimie des pigments.
- Aucun marchand n'achète plus de teinture noire : un sac de charbon broyé en donne plus de cent pots.
- Le papier se vaut, de mûrier ou de chiffon ; une fibre à filer aussi, de coton ou de lin ; la viande cuite, de bœuf, de porc ou de gibier.
- On ne fabrique pas à l'enclume, à la meule, au bac de trempe ni à l'alambic : on y répare, durcit, affûte et infuse ([plan-postes.md](plan-postes.md)).
- La bibliothèque en ligne refuse encore les schémas à formes ou à plus de 96 matières, tant que le service n'a pas été mis à jour.
