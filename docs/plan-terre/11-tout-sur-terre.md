# 11. Tout ce que l'on trouve sur Terre

Demande de Louis (28/12/2026) : que l'on trouve, dans le jeu et sur la carte, tout ce qui existe sur Terre : tous les
minéraux, la végétation, les animaux, les éléments et le tableau périodique.

## Les lots

| Lot | Quoi | État |
|---|---|---|
| T1 | Les 118 éléments : un objet chacun, le tableau périodique à l'écran, le laboratoire qui les tire des choses | fait |
| T2 | Les 6 196 minéraux et variétés connus : un objet chacun, leur formule, leur forme, leur couleur, et là où on les trouve | fait |
| T3 | L'encyclopédie : éléments, minéraux et espèces, avec une recherche | fait |
| T4 | Les espèces vues dans chaque écorégion et chaque mer | fait |
| T5 | De nouveaux corps d'animaux, chacun au nom de l'espèce du lieu | fait |
| T6 | La carte : minéraux et espèces | fait |

## Les éléments

- `shared/donnees/elements.txt` (PubChem, domaine public ; noms japonais de Wikidata, CC0 ; noms français et abondances
  usuelles écrits à la main), lu par `shared/src/planete/elements.rs`.
- Le laboratoire (verre, cuivre, bol, fer) : on y passe une chose, il en sort un objet par élément de sa formule. L'eau
  donne l'hydrogène et l'oxygène, un bol vide les gaz de l'air, le gaz naturel l'hélium.
- Les éléments que la nature n'a pas (américium et au-delà) ne se trouvent pas ; ils sont dans l'inventaire créatif, et
  leur fiche le dit.

## Les minéraux

- `shared/donnees/mineraux.txt` et `mineraux-lieux.txt` (Wikidata, CC0). Les minéraux discrédités, hypothétiques ou sans
  nom sont écartés ; 545 n'ont pas de formule dans les données, leur fiche le dit. S'y ajoutent une trentaine de variétés
  célèbres (rubis, saphir, agate, ambre…), écrites à la main. **Une ligne ne change jamais de place** : son rang est le numéro de l'objet.
- Où on les trouve : 3 426 ont leur vrai lieu de découverte, et la roche en porte à 4 km autour. Les autres sont près des
  gisements dont ils partagent un élément, ou dans la roche qu'ils font (granite, basalte, calcaire, grès, schiste, sel).
- Ce qui est déduit, faute de donnée libre : la couleur de la plupart (d'après leur chimie ; la fiche le dit), et
  l'endroit de ceux qui n'ont pas de lieu connu.
- Dans le monde : des poches de cristaux de huit couleurs dans la roche (règles 5 du terrain), et parfois un minéral en
  cassant la roche ou un minerai.

## Les espèces

- `shared/donnees/vivant.bin` : les espèces vues dans chaque écorégion et dans chaque carré de mer de dix degrés, les plus
  vues d'abord (GBIF, observations CC0 et CC BY ; noms français, anglais et japonais de GBIF et de Wikidata). 363 000 espèces dans 1 377
  lieux, en vingt groupes. Les espèces éteintes ou connues seulement comme fossiles sont retirées. Lu par `shared/src/planete/vivant.rs`.
- Les bêtes des zoos et des musées sont écartées : une espèce quitte les continents où elle n'est qu'anecdotique parmi ce
  que l'on y voit. Un carré de mer ne garde que ce qui vit en mer, pas les bêtes de la côte voisine.
- L'atlas garde les plus vues de chaque endroit (quatre cents par groupe au plus), pas les millions d'espèces décrites : il
  n'y a pas de donnée libre et située pour toutes.
- Les animaux de l'atlas naissent dans le jeu, là où on les voit vraiment : `shared/src/planete/especes.rs`. Chacun a son
  numéro (sa clé GBIF, qui ne change pas), son nom, et le corps de sa famille : une trentaine de formes nouvelles
  (`client/src/betes_vivant.rs`), ou le corps d'une bête que le jeu a déjà.
- Les couleurs des plus connues sont les vraies ; les autres sont supposées d'après la famille. Coraux, éponges, ascidies,
  plantes et champignons ne deviennent pas des bêtes : ils sont dans l'encyclopédie.
- Les plantes et les arbres du jeu prennent le nom d'une vraie espèce d'ici de leur genre (`shared/donnees/genres.txt`).
- La longue-vue en main, le nom de ce que l'on regarde s'affiche, de loin aussi ; il est dans F3, et la touche de
  l'encyclopédie (J) ouvre sa fiche.
- `/invoquer passer_domesticus` : une espèce s'appelle par son nom savant.

## Refaire les données

Les scripts sont dans `/Volumes/Dev/atelier-epicube/tout/` : `elements.py`, `mineraux.py`, `gbif2.py` puis `gbif5.py` (la
collecte, quelques heures : le service limite le nombre de demandes), `vivantes.py`, `vivantes2.py` et `vivantes3.py` (ce qui vit encore), puis `vivant.py 400` et `genres.py`.
