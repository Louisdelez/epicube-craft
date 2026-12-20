# 01. Le socle (lots F)

> Les USA ont payé les grandes fondations. Mais beaucoup de code dit encore « les USA » là où il devrait dire « un pays ». Le troisième pays est le bon moment pour le corriger : le quatrième en profitera aussi.

> **Les lots F1 à F6 sont programmés** (20 décembre 2026). Les constats de la partie 2 sont ceux d'avant les travaux ; le code d'aujourd'hui est décrit dans [architecture.md](../architecture.md#mondes).

## 1. Ce qui est déjà prêt

| Déjà fait | Où |
|---|---|
| Les numéros sans limite : blocs, objets, créatures, mondes | `shared/src/registre.rs` |
| La liste des pays : ajouter un pays, c'est ajouter une ligne | `NATIONS`, dans `shared/src/terre.rs` |
| Le portail, sa paire, le voyage avec sac, monture et bêtes | `shared/src/portail.rs`, `server/src/portail.rs` |
| Le tirage du pays de départ : il lit la liste tout seul | `terre::naissance` |
| Le relief branché par des fonctions | `terre::Sol` |
| Les contrées de plusieurs pays, rangées par numéro | `shared/src/pays.rs` |
| Les tables de blocs et d'objets de pays, qui s'allongent par la fin | `shared/src/apport.rs` |

## 2. Ce qui ne l'est pas

Relevé dans le code, essais mis à part :

| Constat | Conséquence pour la Suisse |
|---|---|
| **Aucun essai ne fige le relief des USA.** Seuls le Japon, Yomi et Takamagahara ont leur empreinte | On pourrait abîmer l'Amérique sans le voir |
| **21 endroits, dans dix fichiers du serveur, demandent « est-on aux USA ? »** : `commune`, `contes`, `fetes`, `gens`, `horaires`, `naissance`, `peche`, `verger`, `mobs/climat`, `mobs/legendes` | Sans changement, la Suisse n'aurait ni réunion, ni fêtes, ni trains, ni créatures rares |
| **Les créatures de pays sont une seule table**, `usa::betes::BETES`, où le rang donne le numéro | Les bêtes suisses doivent s'y ajouter à la fin, ou la table doit être partagée |
| **Métiers, monnaie et noms de niveaux** : « métier de pays » veut dire « métier américain » (`shared/src/trade.rs`) | Un fromager serait payé en dollars |
| **Le carnet, les villages, les donjons, les coffres et le ciel** s'appellent directement `usa::…` | Il faut passer par la fiche du pays |
| **Les climats** : la température d'une culture se lit par contrée (`usa::cultures::reponse`) | Elle suffit, car l'altitude choisira la contrée (voir [02](02-terre.md)) |

## 3. Comment on s'y prend

**La fiche du pays grandit.** `terre::Nation` gagne ce que les pays ont en commun : bêtes, métiers, monnaie, villages, donjons, fêtes, carnet, ciel, règles de naissance. Le code commun demande à la fiche, jamais au nom du pays.

**Les numéros ne bougent pas.** Ceux des USA sont figés : des mondes les contiennent. La Suisse prend la suite :

| Sorte | Place |
|---|---|
| Monde | 5 (3 reste réservé à l'Astral) |
| Contrées | à la suite des 48 américaines |
| Créatures | à la suite de la table actuelle |
| Essences, pierres, blocs, objets | à la fin de chaque table de `apport.rs`, avec `pays: "suisse"` |
| Voile et sceau | à la suite de ceux des USA. Les images se décalent : sans danger, aucune n'est enregistrée |

**Un dossier à part.** Tout ce qui est suisse vit dans `shared/src/suisse/`, comme `shared/src/usa/`. Ce qui sert aux deux (poser un village, tracer une voie, donner une fête) sort du dossier `usa` pour devenir commun.

**On ne réécrit pas tout.** Un morceau ne sort de `usa` que si la Suisse s'en sert vraiment.

## 4. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **F1** | Figer les USA : empreinte de mille chunks, d'un village de chaque sorte et d'un donjon de chaque sorte | — | l'essai échoue si l'on change un seul bloc exprès |
| **F2** | Les tables par pays : créatures, métiers, villages, donjons, coffres, carnet, recettes | F1 | aucun numéro n'a bougé ; empreintes identiques ; un vieux monde s'ouvre |
| **F3** | Les 21 questions « est-on aux USA ? » deviennent des questions à la fiche du pays | F2 | un essai refuse tout nom de pays écrit en dur dans le code commun du serveur |
| **F4** | Monnaie, niveaux de métier et change pour autant de pays qu'on veut | F2 | l'essai des échanges cherche une boucle qui rapporte, entre trois monnaies, et n'en trouve pas |
| **F5** | Le ciel par pays : chaque pays donne son temps, ses tempêtes et ses couleurs | F3 | tornades, blizzards et aurores inchangés aux USA |
| **F6** | La Suisse provisoire : monde 5, sceau, voile, décalage d'heure, un relief nu, en chantier | F2, F5 | on y va depuis le Japon **et** depuis les USA, et on revient au bon portail ; elle ne sort pas au tirage |

**À la fin de F6**, les essais existants passent tous, et le joueur du Japon ou des USA ne voit aucune différence.

**Les choix faits en programmant :**

- Les créatures et les métiers d'un pays sont des **tranches** de numéros. Celles des USA partent de 65 536, comme avant ; un pays peut en ouvrir une autre plus loin, et le jeu refuse de démarrer si deux se croisent.
- Ce qui n'a pas d'état est dans `terre::Nation` ; ce qui fait agir le serveur est dans `server/src/pays.rs`.
- Dans la mémoire des pays (`gens_usa.json`), les villages et les pages de carnet des USA gardent leur nom. Ceux des autres pays portent le mot du pays devant (`Nation::retenu`).
- Le carnet s'ouvre à la page du pays où l'on est. S'il n'en a pas, il montre celui du premier pays qui en a un.
- Le sceau suisse se fait d'un hōi-ban, de quatre lingots d'akagane et de quatre fils.
- La Suisse provisoire n'a qu'une contrée, les collines cultivées : la première des 38, au numéro qu'elle gardera.
- Les donjons n'ont pas de table commune : seuls les villages savent les poser. Elle viendra avec ceux de la Suisse (étape 5).
