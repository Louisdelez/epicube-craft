# Les postes : des interfaces réelles

Demande de Louis (31/12/2026) : plus une seule fenêtre à cases comme dans Minecraft. Un four, une enclume, un coffre, un marchand s'ouvrent comme
l'atelier ou l'éditeur de code : une vraie application, où l'on voit la chose elle-même et où l'on agit dessus de la main.

## 1. La règle

- **On voit la vraie chose**, en volume, dans l'état où elle est : la porte ouverte ou fermée, les braises qui rougissent, ce qui est posé dedans.
- **On fait le vrai geste.** On tire la porte, on tourne la manivelle, on lève le marteau et on le lâche au bon endroit, on passe la navette. Aucun bouton
  ne fait le travail à notre place.
- **Ce que l'on prend, on le porte.** Une chose se tire du sac et se lâche là où elle va. Un clic simple l'envoie à la place qui lui convient.
- **Chaque chose garde sa taille et son poids.** Un rangement a un volume et une charge ; une unité y prend la place d'une unité. Rien ne rétrécit, rien
  ne s'empile en un seul point, aucun chiffre ne remplace ce que l'on voit (§ 4).
- **Les nombres sont ceux de la simulation** : degrés, kilos, watts, pascals. Rien n'est montré que le serveur ne calcule.
- **Une phrase dit la chose à faire**, une seule, en bas. Le jaune ne sert qu'au geste principal.

## 2. Ce qu'il y a

| Le poste | Ce que l'on y fait |
|---|---|
| **Four, gril** | On le voit en coupe. On charge le foyer, on allume, on règle la porte, la prise d'air et la clé de la cheminée en les tirant ; on pose le pain sur la sole. La courbe donne la chaleur de l'air et des braises, avec les repères : l'eau bout, le pain, la terre cuite, le cuivre fond, le fer se forge |
| **Les machines** : presse, moulin, broyeur, conche, machine à coudre, derrick, presse à fromage, séchoir, friteuse, évaporateur, fumoir, chaudron, torréfacteur, poêle | Chacune a son corps et sa commande : une manivelle que l'on tourne en rond, un poids sur un levier, un feu à tenir dans la bonne chaleur, du soleil et du vent |
| **Alambic** | La cucurbite, le col de cygne, le serpentin ; ce qui infuse va dedans, les fioles sous les becs |
| **Enclume** | La pièce chauffe au feu voisin, on la sort au jaune, on frappe là où il manque du métal. Le métal rendu vient d'un vrai morceau. On y grave un nom, on y incruste un motif |
| **Meule** | On choisit l'angle et l'appui, on tourne ; l'eau empêche l'acier de bleuir. Chaque affûtage mange un peu de lame |
| **Bac de trempe** (il remplace l'autel d'enchantement) | Trois bains : l'eau, la saumure, l'huile. L'acier rouge cerise y durcit, puis revient au-dessus des braises : jaune il tranche, bleu il tient. Trop vif, il se fend |
| **Coffre, tonneau, malle laquée, chariot, trémie, distributeur, boîte à musique** | Le meuble est coupé du côté où l'on regarde, gradué tous les dix centimètres ; chaque unité y est couchée à sa vraie taille. Celle que l'on apporte montre d'avance où elle ira, ou pourquoi elle n'entre pas. À côté : la charge, la place, la liste, une recherche, « Ranger ce qu'il a déjà » |
| **Atelier automatique** | Le modèle sur son pied, la matière entassée dans son bâti ; il dit ce qui lui manque au kilo près |
| **Monture** | L'animal, sa selle, son armure, et ses paniers posés devant lui, à leur vraie taille |
| **Marchand** | Son étal : ce qu'il vend et ce qu'il achète sont posés sur le comptoir |
| **Métier à tisser** | On tend l'étoffe, on choisit le carton, on passe la navette |
| **Table des cartes** | On dessine pour agrandir, on recopie, on glisse un verre pour figer |
| **Phare** | On choisit les verres de la lanterne, on pose l'offrande, on allume |
| **Mes affaires** (l'inventaire) | On se voit, habillé de ce que l'on porte. Le sac à dos est ouvert à sa vraie taille, chaque chose dedans à la sienne, et pesé ([porter pour de vrai](plan-portage.md)). La ceinture a neuf passants, un par touche. À côté, ce que l'on a de quoi construire ; en créatif, le catalogue |

## 3. La trempe à la place des enchantements

Une lame bien trempée gagne des qualités qui existent déjà dans le jeu, calculées d'après l'acier (`shared/src/forge.rs`) :

- la **dureté** (échelle Rockwell C) donne le tranchant, l'efficacité ou la protection ;
- la **ténacité** donne la solidité ;
- un acier trop chauffé a le **grain grossi** : il devient cassant ;
- repasser la pièce au rouge efface tout.

Les makimono trouvés dans les coffres se posent encore à l'enclume. La Terre n'a rien d'enchanté.

## 4. Ranger pour de vrai

Demande de Louis (31/12/2026) : « pas de rétrécissement […] que ça conserve la taille, le poids réels », « pas de stack non plus : une unité prend la
place d'une unité, comme dans la vraie vie ».

**La taille** de chaque objet (`shared/src/taille.rs`) est celle de son schéma, de son dessin ou de sa masse et de sa densité ; l'infobulle la dit.
**Le rangement** (`shared/src/rangement.rs`) couche chaque unité où elle tient, du plus grand au plus petit, sur ce qui est déjà là : elle peut tourner,
jamais rapetisser. Le serveur et l'écran font le même calcul.

| Rangement | Dedans | Charge |
|---|---|---|
| Coffre, malle jumelle, coffre du Shinbitsu | 82 × 82 × 76 cm | 500 kg |
| Coffre double | 180 × 82 × 76 cm | 1 000 kg |
| Tonneau | 86 cm de large, rond, 90 cm de haut | 450 kg |
| Jūbako | 92 × 92 × 88 cm | 250 kg |
| Trémie | 72 × 72 × 34 cm | 200 kg |
| Distributeur, éjecteur | 84 × 84 × 40 cm | 250 kg |
| Atelier automatique (bâti ouvert) | 100 × 100 × 80 cm | 500 kg |
| Chariot de marchandises | 300 × 115 × 110 cm | 2 500 kg |
| Charrette à bras | 160 × 90 × 62 cm | 500 kg |
| Brouette | 80 × 56 × 42 cm | 120 kg |
| Diligence postale | 140 × 90 × 80 cm | 700 kg |
| Paniers d'un âne, d'un mulet | deux paniers | 60 kg, 90 kg |
| Bourse kinchaku | 26 × 22 × 20 cm | 12 kg |
| Sac à dos (celui que l'on porte), sac de guide | 45 × 60 × 30 cm | 35 kg |

Ce que cela change :

- **Un bloc d'un mètre de pierre pèse 2,65 t** : il n'entre entier dans aucun coffre, ni dans un chariot. Il s'y range et se porte par morceaux, au kilo
  ([porter pour de vrai](plan-portage.md)).
- Un outil a la longueur de son schéma : une pioche de 90 cm ou un katana de 99 cm se couche en travers du coffre, d'un coin à l'autre ; une houe de
  1,10 m demande un coffre double.
- Un tapis se plie en deux et se roule.
- Un sac rangé pèse ce qu'il contient, dans ce qui le range aussi.
- Une trémie refuse ce qu'elle ne pourrait pas tenir : les fermes automatiques passent des grains, des lingots, des outils, plus des blocs entiers.
- Un coffre d'un ancien monde trop plein **ne perd rien** : ce qui déborde se voit dans la liste, se prend, et rien n'y entre plus avant.
- Un comparateur lit la part prise, du volume ou de la charge, la plus grande des deux.

## 5. Où c'est écrit

| Quoi | Où |
|---|---|
| Ce que le poste dit, les gestes que l'on demande | `shared/src/postes.rs` |
| La forge : chaleur, coups, bains, revenu, angle | `shared/src/forge.rs`, `server/src/forge.rs` |
| Le four et les machines, côté serveur | `server/src/postes.rs`, `server/src/fours.rs` |
| La taille de chaque chose, ce que tient un rangement | `shared/src/taille.rs`, `shared/src/rangement.rs`, `server/src/rangement.rs` |
| Porter d'une place à l'autre | `ClientMsg::Porter`, `server/src/mains.rs` |
| Les écrans | `client/src/postes.rs` et `client/src/postes/` |
| Les phrases, en trois langues | `shared/src/dits_postes.rs` |

Pour juger une fenêtre sans lancer le jeu : `EPICUBE_FENETRES=<dossier> cargo test -p client fenetres_en_image` les dessine toutes.

## 6. Ce qui est simplifié, et dit comme tel

- La chaleur de la pièce à la forge suit une seule température pour toute la pièce ; la dureté vient d'une loi simple, pas d'un vrai diagramme
  de transformation.
- La porte d'un four, une clé de tirage, un registre glissent dans leur plan : l'air passe autour de leurs chants, et seule une main les mène.
- On range en boîtes : une chose creuse ou tordue prend la place de la boîte qui l'entoure, et l'eau d'un seau ne coule pas quand on le couche.
- Le phare garde ses pouvoirs : c'est une chose de l'Astral.
