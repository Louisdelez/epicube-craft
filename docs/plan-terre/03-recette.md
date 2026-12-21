# 03. La recette (lots D)

> La « seed Terre » : les données réelles, choisies, téléchargées une fois, converties dans un format à nous et figées à une version. Ce travail se fait à côté du moteur, et peut avancer en même temps que [les chunks cubiques](02-chunks-cubiques.md).
>
> Sources vérifiées le 21 décembre 2026 sur leurs pages officielles, sans rien télécharger. Les tailles marquées « estimée » ne sont publiées nulle part. **Rien ne se télécharge sans le feu vert de Louis** (lot D3).

## 1. Les sources choisies

Données **standard** uniquement : pas de lidar.

| Calque | Source | Précision | Taille | Licence | Jeu vendu ? |
|---|---|---|---|---|---|
| **Relief nu des terres** | GEDTM30 v1.2 (OpenGeoHub, 2026) : arbres et bâtiments retirés | 30 m, de 65° S à 85° N | 15 à 40 Go (estimée), un seul fichier | CC BY 4.0 | oui |
| Relief de l'Antarctique | Copernicus DEM GLO-30 (2024_1) : un modèle de surface, mais il n'y a ni forêt ni ville sur la glace | 30 m | une partie des 100 à 400 Go du total (estimée) | licence Copernicus libre | oui, avec mention |
| **Fonds marins** | GEBCO 2026 | 15″ (environ 450 m) | 4 Go (7 Go décompressés) | domaine public, avec conditions | oui |
| Roche sous les glaces | BedMachine Antarctica v4, BedMachine Greenland v7 | 500 m / 150 m | 1 à 4 Go et environ 2,5 Go (estimées) | NASA, citation | oui |
| **Niveau de la mer** | Géoïde EGM2008, grille 2,5′ (version 16 bits de GeographicLib) | environ 4,6 km, interpolation au mm | 75 Mo | gouvernement des USA | oui |
| **Couverture du sol** | ESA WorldCover 2021 v200, 11 classes | 10 m | **117 Go**, le plus gros calque | CC BY 4.0 | oui |
| Lacs | HydroLAKES v1.0, 1,4 million de lacs | vectoriel | 820 Mo | CC BY 4.0 | oui |
| Rivières | HydroRIVERS v1 | vectoriel | 544 Mo | licence HydroSHEDS : seulement **dans** un produit, jamais seule | oui, intégrée au jeu |
| Climats | Köppen-Geiger V3 (Beck et al.) | 1 km | 131 Mo | **incertaine** (CC BY ou BY-NC selon la page) | à confirmer |
| Roches de surface | GLiM v1.0, version grille | 0,5° | 38 Ko | CC BY 3.0 | oui |
| Croûte terrestre | CRUST1.0 | 1° | quelques Mo | **non précisée** | à confirmer |
| Manteau et noyau | PREM (1981), une table | 1D | quelques Ko | table scientifique publiée | oui |
| Sommets | Wikidata (coordonnées et altitudes) | points | petit | CC0 | oui |

**Rejetées :**

| Source | Raison |
|---|---|
| FABDEM, FathomDEM | non commerciales sans licence payante de Fathom |
| SRTM, NASADEM, Copernicus seul | modèles de surface : toits et cimes des arbres compris |
| MERIT DEM | 90 m, et partage obligatoire de nos données sous ODbL |
| Polygones d'OpenStreetMap | partage obligatoire sous ODbL ; les côtes viennent du relief et de WorldCover |

**Ce que GEDTM30 a de moins bien** : sa page Zenodo dit encore « première version, pour essai », et sa précision mesurée sur des stations GPS est d'environ 10 m (erreur quadratique). Les lots D6 et D10 vérifient qu'il tient la route sur des points connus. S'il déçoit, la [décision 1](../plan-terre.md#les-décisions-à-prendre) dit quoi faire.

## 2. Combien ça pèse, et où

**Moins lourd qu'annoncé dans la discussion** (on parlait de 300 Go) : le relief nu tient en un seul fichier compact.

| Dossier | Contenu | Taille estimée |
|---|---|---|
| `/Volumes/Gdisk 500to/planete/brut/` | les fichiers téléchargés, rangés par source et par version | **150 à 200 Go** |
| `/Volumes/Gdisk 500to/planete/recette/v1/` | la recette convertie, que le jeu lit | **80 à 150 Go** |
| `/Volumes/Gdisk 500to/planete/horizon/v1/` | les niveaux grossiers de l'horizon | quelques Go |
| `/Volumes/Gdisk 500to/planete/travail/` | fichiers provisoires de conversion | vidé après chaque étape |
| `/Volumes/Dev/PlaneteArchive/brut/` | une copie de sécurité du brut | 150 à 200 Go |
| **Total sur le SSD** (466 Go) | | **environ 250 à 350 Go** |

- **Le code reste dans le dépôt**, sur le disque Dev. **Aucune donnée n'entre dans git.**
- **Pourquoi une copie du brut sur Dev** : les sources changent de version et les anciennes disparaissent. Sans elle, on ne pourrait plus refaire la recette v1 à l'identique.
- **Le jeu trouve la recette** grâce à une variable, `EPICUBE_PLANETE`, qui vaut par défaut `/Volumes/Gdisk 500to/planete`. Le nom du SSD contient une espace : tous les outils mettent les chemins entre guillemets.

## 3. Le format de la recette

**On ne rééchantillonne pas.** Les sources sont des grilles en latitude et longitude, et on les garde ainsi. Le service Terre lit le point voulu directement dans la grille d'origine : une seule interpolation, la plus exacte possible. Seul l'horizon a sa propre grille, en quadtree par face.

| Calque | Encodage |
|---|---|
| Relief | tuiles de 1° × 1°, hauteur en `i16` au demi-mètre (de −16 384 à +16 383 m), codée par différence avec le voisin puis compressée (zstd) |
| Couverture du sol | tuiles de 3° × 3°, une classe par octet, compressée (de grandes zones identiques : elle se compresse très bien) |
| Lacs | grille à 10 m alignée sur la couverture : numéro de lac ; plus une table numéro → altitude de la surface et sorte (lac ou retenue) |
| Rivières | lignes simplifiées avec leur débit, rangées par tuile |
| Petits calques | une grille chacun, sans découpage |
| Manifeste | version, empreinte (somme de contrôle) de chaque fichier, source, version et licence de chaque calque, textes de crédit à afficher |

**Les raccords.** Là où deux sources se touchent, comme la côte entre le relief des terres et GEBCO, ou l'Antarctique et GEDTM30 à 65° S, on mélange les deux sur une bande de quelques kilomètres. On évite ainsi une falaise artificielle.

## 4. Les outils de préparation

- **Un programme Rust à part**, dans `outils/planete-prep/`, hors du jeu : télécharger, vérifier, convertir, contrôler.
- **GDAL en ligne de commande**, installé avec Homebrew, **pour la préparation seulement**, jamais dans le jeu. Il sert à lire le netCDF-4 de BedMachine et à reprojeter ses grilles polaires. Voir la [décision 12](../plan-terre.md#les-décisions-à-prendre).
- **Les crédits.** Les licences demandent de citer les sources : Copernicus, ESA WorldCover, GEBCO, HydroSHEDS et les autres. Le manifeste garde leurs textes exacts, et le jeu les affiche dans un écran « Données de la Terre ».

## 5. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **D1** | Les dossiers du SSD et de l'archive, la variable `EPICUBE_PLANETE`, le programme `outils/planete-prep` vide | — | `planete-prep verifie` dit ce qui manque, sans rien écrire hors de ses dossiers |
| **D2** | L'inventaire exact : la liste de chaque fichier, sa taille et sa somme de contrôle, lue sur les serveurs **sans rien télécharger** ; écrire aux auteurs de Köppen-Geiger et de CRUST1.0 pour la licence | D1 | le total exact est écrit dans cette fiche ; Louis a de quoi dire oui ou non |
| **D3** | **Après le feu vert de Louis** : le téléchargement, qu'on peut reprendre, vérifié, puis copié dans l'archive ; les lecteurs (GeoTIFF, shapefile, GDAL pour le reste) | D2 | chaque fichier a la bonne somme de contrôle ; un téléchargement coupé reprend où il s'était arrêté |
| **D4** | Le masque terre-mer de toute la planète | D3 | une image du monde où les côtes sont justes, comparée à une carte connue |
| **D5** | Le géoïde : le niveau de la mer à toute latitude et longitude | D3 | 10 points connus à quelques centimètres près |
| **D6** | Le relief fusionné : GEDTM30, Copernicus pour l'Antarctique, GEBCO pour les mers, roche et épaisseur de glace de BedMachine, raccords | D4, D5 | aucune falaise de plus de 20 m dans les bandes de raccord ; tuiles écrites et compressées |
| **D7** | La couverture du sol en tuiles ; les champs et le bâti marqués pour être remplacés par la nature ([fiche 05](05-surface.md)) | D3 | la surface de chaque classe est la même avant et après conversion, à 0,1 % près |
| **D8** | Lacs et rivières : grille des lacs, niveaux, sorte (lac ou retenue), rivières avec leur débit | D6 | le Léman est à 372 m, la mer Morte à −430 m ; le Rhône, le Nil et l'Amazone sont continus de la source à la mer |
| **D9** | Les petits calques (climats, roches, croûte, PREM, sommets), le manifeste et les crédits : **la recette v1 est complète** | D6, D7, D8 | le manifeste vérifie tous les fichiers ; la recette est en lecture seule |
| **D10** | Les points de contrôle : cent lieux connus (sommets, lacs, côtes, mer Morte, fosse des Mariannes, pôles) ; des cartes du monde en images | D9 | chaque point est dans sa tolérance (sommets : exacts une fois épinglés ; relief : ±15 m ; fonds marins : ±200 m) |
| **D11** | La pyramide de l'horizon : les niveaux grossiers du quadtree, calculés d'avance | D9, S1 | une photo de la Terre entière depuis l'espace, faite à partir de ces seules tuiles |
