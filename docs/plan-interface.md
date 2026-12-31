# L'interface

Demande de Louis (31/12/2026) : une interface moderne, simple, épurée, sans information inutile, avec une barre latérale à droite comme dans
Fortnite ; un thème qui parle de la Terre et de tous les pays, plus seulement du Japon ; les extensions éteintes au départ, la mini-carte dans le jeu
et la grande carte sur **M**.

## Les règles

- **Une seule couleur d'action.** Le jaune ne sert qu'au bouton principal, un par écran. Le bleu dit où l'on est. Tout le reste est nuit, gris et blanc
  (`client/src/theme.rs`).
- **La barre de droite** mène partout : jouer, amis, sauvegardes, captures, relectures, réglages, extensions (`client/src/accueil.rs`). Elle est la même
  à l'écran titre et en pause.
- **Le fond de l'écran titre est la Terre**, vue de l'espace, qui tourne.
- **Une ligne, un réglage** : son nom à gauche, sa commande à droite, une recherche en haut (`client/src/parametres.rs`).
- **Rien qui n'aide à décider.** Un compte ne paraît que s'il attend quelque chose ; la pause ne montre que le mode, la difficulté, l'allure du temps et
  l'enregistrement.
- Le texte est en Inter ([sa licence](../client/src/police/LISEZMOI.md)), le japonais en Misaki.

## Les postes et l'inventaire

Le four, l'enclume, les coffres, le marchand, l'inventaire : plus aucune fenêtre à cases. Chacun est une application où l'on voit la vraie chose et où
l'on agit de la main ([plan-postes.md](plan-postes.md)).

## La carte

- La **mini-carte** est dans le jeu (`client/src/minimap.rs`) : en haut à droite, le nord marqué, la position dessous (latitude et longitude sur la Terre).
  Réglages → Jeu : l'éteindre, changer sa portée, cacher les coordonnées.
- **M** ouvre la grande carte de tout ce que l'on a exploré ; on la tire à la souris, la molette zoome. **B** pose un repère.
- Ce que l'on a exploré se garde dans le dossier `cartes`, à côté du jeu, monde par monde.
- La carte du monde entier et le globe s'ouvrent depuis la grande carte.

## Les extensions

Toutes sont éteintes et rangées dans le magasin. On les allume une à une ([extensions.md](extensions.md)). *Mini-carte*, *Carte du monde* et *Artisanat
rapide* ont disparu : les deux premières sont dans le jeu, la troisième servait l'ancienne grille.
