# Porter pour de vrai

Demande de Louis (31/12/2026) : « Oui, sac réel », et les gros blocs « par morceaux, comme dans la vraie vie ». Ce que l'on a sur soi a une place et un
poids ; ce qu'aucun corps ne porte se déplace en plusieurs voyages, ou sur des roues.

## 1. Le corps

| Où | Ce qui y va |
|---|---|
| **La ceinture** (neuf passants) | une sacoche (26 × 26 × 18 cm, 10 kg) ou une chose pendue : un outil, une épée, un arc (12 kg, 2,30 m) |
| **Le sac à dos** | 45 × 60 × 30 cm, 81 litres, 35 kg ; chaque chose y garde sa taille |
| **Les bras** | une seule charge à la fois, 2,50 m de long au plus : jusqu'à 50 kg et 450 litres (un sac de blé) ; 550 litres si cela pèse moins de 30 kg (une porte, une brouette vide) ; un mètre cube sous 15 kg (un fauteuil, un ballot de laine) |
| **L'épaule ou la tête** | ce qui est long, étroit et léger (4 m, 30 kg) : un canoë d'écorce (23 kg), un cor des Alpes ; les bras sont pris |
| **La main gauche** | ce que l'on y tient |
| **En tout** | 60 kg, le plus que l'on puisse encore marcher avec |

- **La charge pèse sur les jambes** : on marche à pleine allure jusqu'à 10 kg, aux deux tiers à 60 kg.
- **Rien ne s'empile** : trente lingots pèsent trente lingots et prennent leur place. Un nombre sur une image dit combien il y en a, jamais une réduction.
- **Ce qui est trop** ne disparaît pas : on ne le ramasse pas, il reste par terre, et le jeu dit pourquoi.
- **Un sac d'avant** (un ancien monde) garde tout ce qu'il a, même des montagnes : on peut s'en servir et le vider ; rien n'y entre tant qu'il déborde.
- **En créatif**, le corps ne compte pas ; dans un mini-jeu (un mode dont le monde ne se garde pas), non plus.
- **La règle `vrai_sac`** l'éteint pour un monde : tout tient alors dans la poche, comme avant.

## 2. Les tas

Un bloc de pierre d'un mètre pèse 2 650 kg. Cassé, il ne devient pas un petit cube que l'on met dans sa poche : il laisse **un tas**.

| Geste | Ce qu'il fait |
|---|---|
| **Clic gauche** sur le tas | on en prend à pleins bras, ce que l'on peut porter |
| **Clic droit** contre un bloc, la charge en main | on la verse là |
| **Clic droit** sur un tas de la même matière | on y ajoute la sienne |
| **Clic droit** sur un tas complet | on le redresse : le bloc se forme, sur place |

- **Le bloc se forme de lui-même** quand tout son poids est versé au même endroit.
- Un tas a la hauteur de ce qu'il pèse. Il ne disparaît jamais, il est gardé avec le monde ; il tombe si son sol s'en va, s'écarte si l'on bâtit dessus,
  et la lave le mange (sauf ce qui ne brûle pas).
- Une case ne tient qu'une matière ; ce qui n'y entre pas coule à côté.
- **Ce que l'on reconnaît se voit entier** : une barque, une enclume, un meuble posés là sont une barque, une enclume, un meuble, à leur taille, et non un monticule.
- Un coffre, un chariot prennent les morceaux au kilo ; deux charges de la même matière s'y rejoignent.
- Un meuble, une machine trop lourds se portent de même en pièces : leur contenu, leur dessin et leur nom ne se perdent pas.

Combien de voyages, pour un bloc plein :

| Bloc | Poids | À bras (50 kg) | À la brouette (120 kg) | À la charrette (500 kg) |
|---|---|---|---|---|
| Pierre | 2 650 kg | 45 à 53 | 23 | 6 |
| Terre | 1 600 kg | 32 à 35 | 14 | 4 |

## 3. La brouette et la charrette à bras

Elles se bâtissent à l'atelier, comme le reste : la bibliothèque en a les schémas.

| | Brouette | Charrette à bras |
|---|---|---|
| Elle pèse | 26 kg | 88 kg |
| Sa caisse | 80 × 56 × 42 cm | 160 × 90 × 62 cm |
| Elle porte | 120 kg | 500 kg |
| On la mène | devant soi | derrière soi ; elle tourne sur son essieu, comme une remorque |

- **Clic droit** sur elle : on prend les brancards. **S'accroupir** : on les lâche.
- Les brancards en main, **clic gauche** sur un tas : une pelletée (25 kg) passe dans la caisse. **Clic droit** : on verse tout là où l'on vise.
- Les bras chargés, **clic droit** sur elle : la charge y va.
- **Accroupi, clic droit** : on l'ouvre, et l'on y voit chaque chose à sa taille, comme dans un coffre.
- À cheval, ou sur toute bête que l'on monte, la charrette suit la bête.
- On va moins vite chargé : un peu plus de la moitié de son pas avec 120 kg dans la brouette, la moitié avec une demi-tonne derrière soi.
- Un mur la retient ; si l'on s'éloigne trop, on la lâche. Brisée, elle rend ce qu'elle portait, et elle-même en morceaux.

## 4. L'atelier

On n'a plus besoin de tout avoir sur soi pour bâtir. **L'atelier prend la matière à cinq mètres à la ronde** : ce que l'on porte d'abord, puis les tas,
les coffres et les charrettes. Ce qu'il fait de trop lourd se pose par terre, en tas, et se dresse d'un clic droit.

Il en va de même partout où l'on donne de la matière :

- **Un marchand** se paie de ce que l'on a sur soi, puis de ce que l'on a versé devant son étal ou amené en charrette, au kilo. Il ne demande jamais
  plus d'une charretée (500 kg) à la fois. Ce qu'il vend de trop lourd se pose par terre.
- **Un chantier de village, un âne à qui l'on met une malle** : un morceau en main suffit si le reste attend à côté.

## 5. Où c'est écrit

| Quoi | Où |
|---|---|
| Ce qu'un corps porte, les morceaux, la forme d'un tas, la place d'une charrette tenue | `shared/src/portage.rs` |
| Les tas : prendre, verser, dresser, tomber ; la matière autour d'un atelier, d'un marchand, d'un chantier | `server/src/tas.rs` |
| La brouette et la charrette | `server/src/brancards.rs`, `client/src/vehicules_bras.rs` |
| Les tas à l'écran, les gestes, ce que l'on lit sous le viseur | `client/src/tas.rs` |
| Le sac à dos ouvert | `client/src/postes/besace.rs`, `client/src/postes/coffre.rs` |
| Les fichiers | `tas.bin` (un par dimension), `facons.bin` (les choses à leur façon dont on porte des morceaux) |

## 6. Ce qui est simplifié, et dit comme tel

- Un bloc cassé se reforme entier : la pierre ne perd rien, et l'on ne maçonne pas ses éclats.
- La charge ne fatigue que par la faim et l'allure ; ni chute, ni dos blessé.
- La charrette monte une marche d'un bloc, comme le chariot bâché : le monde est fait de marches.
- La bête attelée ne sent pas le poids de la charrette.
- Une machine à redstone d'autrefois (trémie, distributeur) ne prend pas les morceaux d'un tas.
