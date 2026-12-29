# 04 — L'audit : tout le jeu passe au vrai système

Demande de Louis (29/12/2026) : retirer les recettes de métal des anciens fours, puis « un audit complet », remplacer ou enlever
l'ancien système, et faire le tour de tous les objets et de tous les blocs pour qu'ils suivent la même logique.

## Une seule table des poids

`shared/src/pesee.rs` dit ce que pèse chaque objet et chaque bloc, et de quoi il est fait : 10 300 lignes, déduites de ses recettes.
Les fours, l'atelier, les poussoirs, les feux, l'analyseur et les infobulles la lisent tous.

| Chose | Avant | Maintenant |
|---|---|---|
| Un lingot de fer | 875 kg, un neuvième de mètre cube | 984 g, un cube de cinq centimètres |
| Un bloc de fer | sept tonnes | ses neuf lingots, battus en tôle |
| Un fer brut | autant qu'un lingot | 493 kg d'hématite triée, dont 300 de fer : ce que tient un mètre cube d'un riche filon |
| Une houille, un charbon de bois | un neuvième de mètre cube | 150 kg de houille par bloc de filon ; 44 kg de charbon de bois pour un tronc de 600 kg |
| Ce qui se fabrique | rien | tous ses métaux, au gramme près ; de son bois et de sa pierre, ce que la forme en garde |

Trois essais tiennent la table : tout objet se pèse ; aucune recette ne crée de matière ; aucun métal ne se perd en route.
L'infobulle dit le poids de ce qu'on tient, celui de la pile, et la composition des minerais et des métaux.

## Le métal ne sort plus que d'un vrai four

- **Le kamado** cuit, sèche, émaille, fend la maçonnerie et charbonne le bois. Il ne fond plus ni minerai, ni métal, ni verre.
- **Le tatara** n'a plus de recette. Touché, celui d'un vieux monde rend ce qu'il tenait et devient un « Bas de four à tuyère », une vraie
  pièce. Il n'est plus dans l'inventaire créatif. L'armurier travaille à l'enclume.
- **Une pierre se lisse à la tailleuse**, pas au feu ; quatre moellons se dressent au burin en trois pierres.
- **Un combustible vaut ses kilos** : houille 33 MJ/kg, bois sec 15,5, pétrole 43. Un bâton tient moins d'une demi-seconde, un tronc neuf
  minutes. Un seau de lave n'a que sa chaleur à donner.
- **Les huit métaux qui restaient magiques** (molybdène, vanadium, niobium, tantale, antimoine, lithium, uranium, néodyme) ont leurs
  minerais, leurs oxydes et leur chimie : 106 substances.

**Du minerai à la première pioche**, sans un gramme de métal au départ : moellons et planches → établi → atelier ; argile → kamado → briques ;
onze blocs de briques → un four de six étages ; charbon de bois, torche, 25 kg de fer brut → en une minute et quart, 15 kg de fer ; le marteau
(le lot, seul dans la grille) → 15 lingots ; trois lingots et deux bâtons → la pioche. Un essai du serveur suit tout ce chemin.

## Les recettes

Un métal n'apparaît plus en trop : deux grilles pour six lingots (seize avant), une porte (trois avant), deux rails (seize avant), 24 mètres
de fil de 10 mm² pour deux lingots de cuivre (64 avant). Ce qui n'avait pas de sens a changé de matière :

| Objet | Avant | Maintenant |
|---|---|---|
| Batterie | cuivre et poudre de zinc | six plaques de plomb, de l'eau, du soufre brûlé |
| Lampe | verre, fil, lingot de fer | verre, fil, filament de bambou |
| Ampoule de cuivre | bâton de braise et poudre | verre et fil |
| Boussole | poudre de volt | verre, aiguille de fer, fond de cuivre |
| Horloge, piano, baignoire, lustre, télescope, planétaire… | or | laiton, fonte ou fer |
| Rail électrique | or et poudre | fer, traverse, troisième rail de cuivre |
| Tamahagane | acier **et or** | quatre éclats d'acier soudés |
| Chromage | du fer changé en chrome | un lingot de chrome |

L'essai de l'équilibre vérifie toujours que tout s'obtient en survie.

## Les machines

- **Les poussoirs** ont un moteur et un poids à pousser. Une planche monte en une seconde et demie, une pierre de 2,7 tonnes en 27 secondes,
  douze pierres en cinq minutes. Courant coupé, la poussée s'arrête.
- **Le rail électrique** ne marche qu'au vrai courant : le chariot de 150 kg accélère de ce que donnent les watts, dans la limite de
  l'adhérence des roues. Deux cent soixante-dix watts le lancent à moins de deux mètres par seconde.
- **Presse à pommes, moulin à maïs, machine à coudre, baratte…** ne tournent plus toutes seules : un bras (75 W, tant que leur fenêtre
  est ouverte) ou un vrai courant.
- **Le séchoir** s'arrête sous la pluie et va moitié moins vite la nuit.
- **La blende** rend du minerai de zinc, qu'il faut griller et réduire ; plus de poudre toute faite.

## Un défaut trouvé en route

Un four trop chargé s'étouffait ; son dernier milligramme de fer se rouillait et laissait son carbone dissous dans rien. Le calcul de la
fusion donnait alors « 0 × ∞ » et arrêtait le jeu. Ce carbone redevient du charbon, et un essai le garde
(`du_carbone_sans_fer`).

## Ce qui reste une convention, dit franchement

- On porte des tonnes dans son sac ; des blocs tiennent en l'air ; une source d'eau ne tarit pas ; une torche ne s'use pas.
- Le marteau est dans la grille : pas encore d'enclume, de chaude ni de geste pour forger.
- Un levier, un bouton ou une dalle qui **touche** une porte ou un poussoir le fait jouer : c'est une tringle, et un contrepoids d'un
  kilowatt pour les poussoirs. Le poussoir gluant ramène son bloc par un ressort dont l'effort n'est pas compté.
- Le frein d'un rail électrique éteint est celui d'avant.
- Les capteurs (cible, plateau de pesée, oreille de sculk) gardent une force de 0 à 15 en mémoire ; pour un circuit, ils sont ouverts ou
  fermés. Le daruma guetteur n'est plus qu'un décor.
- « Néodyme » vaut pour toutes les terres rares, et le lithium ne vient que des saumures. Les carbures de niobium et de tantale manquent.
- Des outils entiers en diamant, et la nourriture dorée, restent des objets de conte.
- Les vieux coffres peuvent encore contenir des lingots : quelqu'un d'autre les a fondus.
