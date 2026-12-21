# 03. La recette (lots D)

> La « seed Terre » : les données réelles, choisies, téléchargées une fois, converties dans un format à nous et figées à une version. Ce travail se fait à côté du moteur, et peut avancer en même temps que [les chunks cubiques](02-chunks-cubiques.md).
>
> Sources vérifiées le 21 décembre 2026 sur leurs pages officielles, sans rien télécharger. Les tailles marquées « estimée » ne sont publiées nulle part. **Rien ne se télécharge sans le feu vert de Louis** (lot D3).

## 1. Les sources choisies

Données **standard** uniquement : pas de lidar.

| Calque | Source | Précision | Taille | Licence | Jeu vendu ? |
|---|---|---|---|---|---|
| **Relief nu des terres** | GEDTM30 v1.2 (OpenGeoHub, 2026) : arbres et bâtiments retirés | 30 m, de 65° S à 85° N | **432 Go** (mesurée, section 6), un seul fichier | CC BY 4.0 | oui |
| Relief de l'Antarctique | Copernicus DEM GLO-30 (version 2021, celle du seau public ; section 6) : un modèle de surface, mais il n'y a ni forêt ni ville sur la glace | 30 m | 59 Go pour le sud de 60° S (mesurée) | licence Copernicus libre | oui, avec mention |
| **Fonds marins** | GEBCO 2026 | 15″ (environ 450 m) | 4 Go (7 Go décompressés) | domaine public, avec conditions | oui |
| Roche sous les glaces | BedMachine Antarctica v4, BedMachine Greenland v7 | 500 m / 150 m | 1 à 4 Go et environ 2,5 Go (estimées) | NASA, citation | oui |
| **Niveau de la mer** | Géoïde EGM2008, grille 2,5′ (version 16 bits de GeographicLib) | environ 4,6 km, interpolation au mm | 75 Mo | gouvernement des USA | oui |
| **Couverture du sol** | ESA WorldCover 2021 v200, 11 classes | 10 m | **124 Go** (mesurée), le plus gros calque après le relief | CC BY 4.0 | oui |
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

**Plus lourd qu'estimé.** Mesuré le 21 décembre 2026 ([section 6](#6-linventaire)) : le brut requis fait **625 Go**, dont 432 Go pour le seul fichier de GEDTM30, écrit en nombres à virgule de 4 octets. **Il ne tient pas sur le SSD** avec la recette : Louis choisit où le mettre avant D3.

| Dossier | Contenu | Taille |
|---|---|---|
| `/Volumes/Gdisk 500to/planete/brut/` | les fichiers téléchargés, rangés par source et par version | **625 Go, mesurés** (150 à 200 Go estimés avant) |
| `/Volumes/Gdisk 500to/planete/recette/v1/` | la recette convertie, que le jeu lit | **80 à 150 Go** (estimée) |
| `/Volumes/Gdisk 500to/planete/horizon/v1/` | les niveaux grossiers de l'horizon | quelques Go (estimée) |
| `/Volumes/Gdisk 500to/planete/travail/` | fichiers provisoires de conversion | vidé après chaque étape |
| `/Volumes/Dev/PlaneteArchive/brut/` | une copie de sécurité du brut | 625 Go ; 2,70 To libres sur Dev |
| **Total sur le SSD** (500 Go, soit 466 Gio) | | **705 à 775 Go : ne tient pas** |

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
| **D1** (fait le 21 décembre 2026) | Les dossiers du SSD et de l'archive, la variable `EPICUBE_PLANETE`, le programme `outils/planete-prep` vide | — | `planete-prep verifie` dit ce qui manque, sans rien écrire hors de ses dossiers |
| **D2** (fait le 21 décembre 2026 ; courriers prêts, pas envoyés) | L'inventaire exact : la liste de chaque fichier, sa taille et sa somme de contrôle, lue sur les serveurs **sans rien télécharger** ; écrire aux auteurs de Köppen-Geiger et de CRUST1.0 pour la licence | D1 | le total exact est écrit dans cette fiche ; Louis a de quoi dire oui ou non |
| **D3** | **Après le feu vert de Louis** : le téléchargement, qu'on peut reprendre, vérifié, puis copié dans l'archive ; les lecteurs (GeoTIFF, shapefile, GDAL pour le reste) | D2 | chaque fichier a la bonne somme de contrôle ; un téléchargement coupé reprend où il s'était arrêté |
| **D4** | Le masque terre-mer de toute la planète | D3 | une image du monde où les côtes sont justes, comparée à une carte connue |
| **D5** | Le géoïde : le niveau de la mer à toute latitude et longitude | D3 | 10 points connus à quelques centimètres près |
| **D6** | Le relief fusionné : GEDTM30, Copernicus pour l'Antarctique, GEBCO pour les mers, roche et épaisseur de glace de BedMachine, raccords | D4, D5 | aucune falaise de plus de 20 m dans les bandes de raccord ; tuiles écrites et compressées |
| **D7** | La couverture du sol en tuiles ; les champs et le bâti marqués pour être remplacés par la nature ([fiche 05](05-surface.md)) | D3 | la surface de chaque classe est la même avant et après conversion, à 0,1 % près |
| **D8** | Lacs et rivières : grille des lacs, niveaux, sorte (lac ou retenue), rivières avec leur débit | D6 | le Léman est à 372 m, la mer Morte à −430 m ; le Rhône, le Nil et l'Amazone sont continus de la source à la mer |
| **D9** | Les petits calques (climats, roches, croûte, PREM, sommets), le manifeste et les crédits : **la recette v1 est complète** | D6, D7, D8 | le manifeste vérifie tous les fichiers ; la recette est en lecture seule |
| **D10** | Les points de contrôle : cent lieux connus (sommets, lacs, côtes, mer Morte, fosse des Mariannes, pôles) ; des cartes du monde en images | D9 | chaque point est dans sa tolérance (sommets : exacts une fois épinglés ; relief : ±15 m ; fonds marins : ±200 m) |
| **D11** | La pyramide de l'horizon : les niveaux grossiers du quadtree, calculés d'avance | D9, S1 | une photo de la Terre entière depuis l'espace, faite à partir de ces seules tuiles |

**Les choix faits en programmant (D1 et D2) :**

- `outils/planete-prep` a son propre `[workspace]` : le dépôt ne le compile pas, et le `Cargo.toml` de la racine ne change pas. Trois bibliothèques seulement : `ureq`, `serde_json`, `libc`.
- Deux variables : `EPICUBE_PLANETE` (par défaut `/Volumes/Gdisk 500to/planete`) et `EPICUBE_PLANETE_ARCHIVE` (par défaut `/Volumes/Dev/PlaneteArchive`).
- `planete-prep verifie` n'écrit rien. `planete-prep inventaire` n'écrit que `inventaire-v1.json` et `inventaire-v1.txt` à la racine, en passant par `travail/`.
- Le programme refuse de lire une page de plus de 16 Mo : il ne peut pas télécharger un jeu de données par erreur.
- Le brut se range par source et par version : `brut/gedtm30/v1.2/`, `brut/worldcover/v200-2021/`, etc. Le dossier de chaque jeu est écrit dans l'inventaire.
- Les rangées S60 à S65 de Copernicus s'ajoutent à l'Antarctique : la bande de raccord se fait au nord de 65° S, et la péninsule Antarctique monte jusqu'à 63° S.

## 6. L'inventaire

> Mesuré le 21 décembre 2026 par `planete-prep inventaire`, **sans rien télécharger** : requêtes HEAD, listes des seaux S3, API publiques. La liste complète, fichier par fichier, avec taille, ETag et somme MD5 quand le serveur la donne, est dans `/Volumes/Gdisk 500to/planete/inventaire-v1.json` (résumé : `inventaire-v1.txt`). 1 Go = 10⁹ octets. Ces chiffres remplacent les estimations de la section 1.

### Le total

| | Octets | Go |
|---|---|---|
| **Requis** | **625 474 811 026** | **625,47** |
| dont GEDTM30 seul | 432 407 644 715 | 432,41 |
| dont tout le reste | 193 067 166 311 | 193,07 |
| Facultatifs, en plus | 599 252 267 407 | 599,25 |

Plus les sommets de Wikidata : une requête, pas un fichier ; quelques Mo. À 100 Mbit/s, le requis se télécharge en environ 14 heures.

### Jeu par jeu

| Jeu | Fichiers | Taille exacte (octets) | Source | Remarque |
|---|---|---|---|---|
| GEDTM30 v1.2, relief nu | 1 | 432 407 644 715 | [s3.opengeohub.org](https://s3.opengeohub.org/global/dtm/v1.2/gedtm_rf_m_30m_s_20060101_20151231_go_epsg.4326.3855_v1.2.tif) | COG en `Float32` ; ETag en plusieurs parties, aucune MD5 publiée ; fichier daté du 23 septembre 2026 |
| Copernicus GLO-30, S66 à S90 | 6 996 | 58 972 231 785 | seau public [`copernicus-dem-30m`](https://registry.opendata.aws/copernicus-dem/) | version **2021** ; une MD5 par tuile |
| Copernicus GLO-30, S60 à S65 | 48 | 124 614 902 | même seau | bande de raccord et péninsule ; une MD5 par tuile |
| GEBCO 2026, surface des glaces | 1 | 4 241 629 269 | [dap.ceda.ac.uk](https://dap.ceda.ac.uk/bodc/gebco/global/gebco_2026/ice_surface_elevation/geotiff/gebco_2026_geotiff.zip?download=1) | MD5 publiée par le CEDA |
| BedMachine Antarctica v4 | 1 | 1 198 815 840 | [NSIDC](https://nsidc.org/data/nsidc-0756/versions/4) | **compte NASA Earthdata** ; fichier V04.1 en netCDF-4 ; taille lue au catalogue public CMR, sans MD5 |
| BedMachine Greenland v7 | 1 | 2 970 513 773 | [NSIDC](https://nsidc.org/data/idbmg4/versions/7) | **compte NASA Earthdata** ; netCDF-4, tous les calques ; sans MD5 |
| Géoïde EGM2008, 2,5′ | 1 | 34 927 299 | [SourceForge](https://sourceforge.net/projects/geographiclib/files/geoids-distrib/egm2008-2_5.tar.bz2/download) | MD5 du fil RSS ; 75 Mo une fois décompressé |
| ESA WorldCover 2021 v200 | 2 651 | 124 027 923 380 | seau public `esa-worldcover`, `v200/2021/map/` | MD5 pour 675 tuiles, ETag en plusieurs parties pour les autres ; 124 Go et non 117 |
| HydroLAKES v1.0 | 1 | 820 295 132 | [data.hydrosheds.org](https://data.hydrosheds.org/file/hydrolakes/HydroLAKES_polys_v10_shp.zip) | aucune somme publiée |
| HydroRIVERS v1.0 | 1 | 544 388 154 | [data.hydrosheds.org](https://data.hydrosheds.org/file/HydroRIVERS/HydroRIVERS_v10_shp.zip) | aucune somme publiée |
| Köppen-Geiger V3 | 1 | 130 618 411 | [figshare](https://ndownloader.figshare.com/files/61012822) | `koppen_geiger_tif.zip`, version corrigée de janvier 2026 ; MD5 |
| GLiM v1.0, 0,5° | 1 | 38 670 | [epic.awi.de](https://epic.awi.de/31092/1/hartmann-moosdorf_2012.zip), lien de PANGAEA | ETag seule |
| CRUST1.0 | 1 | 1 155 392 | [igppweb.ucsd.edu](https://igppweb.ucsd.edu/~gabi/crust1/crust1.0.tar.gz) | ETag seule |
| PREM, table à 1 s | 1 | 14 304 | [data.earthscope.org](https://data.earthscope.org/archive/seismology/products/emc/data/PREM/PREM_1s.csv) | `PREM_1s.csv` |
| Sommets | — | inconnue avant la requête | [query.wikidata.org](https://query.wikidata.org/) | une requête, voir plus bas |
| **Total requis** | **9 706** | **625 474 811 026** | | |

**Les facultatifs**, hors total : utiles peut-être, pas indispensables.

| Jeu | Taille exacte (octets) | À quoi il servirait |
|---|---|---|
| GEDTM30, écart type | 566 076 302 917 | l'incertitude du relief : inutile au jeu |
| GEDTM30, masque | 27 838 034 916 | la classe 2 marque l'eau libre |
| GEBCO 2026, roche sous les glaces | 4 394 854 287 | BedMachine fait mieux |
| BedMachine Greenland, roche en GeoTIFF | 846 911 424 | déjà dans le netCDF |
| GEBCO 2026, grille des sources (TID) | 96 150 976 | quelles cases sont mesurées |
| CRUST1.0, types de croûte | 12 887 | le type de chaque case |

**Les sommets.** La requête SPARQL, écrite dans `outils/planete-prep/src/jeux.rs` :

```sparql
SELECT ?s ?nom ?coord ?alt WHERE {
  VALUES ?classe { wd:Q8502 wd:Q207326 wd:Q8072 }   # montagne, sommet, volcan
  ?s wdt:P31 ?classe ; wdt:P625 ?coord ; p:P2044/psv:P2044 ?v .
  ?v wikibase:quantityAmount ?alt ; wikibase:quantityUnit wd:Q11573 .   # altitude en mètres
  OPTIONAL { ?s rdfs:label ?nom . FILTER(LANG(?nom) = "fr") }
}
```

- 94 126 montagnes (`Q8502`) ont des coordonnées et une altitude : un comptage, seul essai lancé.
- Le service public coupe à 60 secondes. La recherche par sous-classes (`wdt:P279*`) n'y tient pas, et un comptage de plusieurs classes ensemble non plus. Au lot D3, on lance une classe à la fois.

### Ce qui change depuis la section 1

| Sujet | Ce qu'on croyait | Ce qu'on a lu |
|---|---|---|
| **GEDTM30** | 15 à 40 Go | **432 Go** : la v1.2 est en nombres à virgule de 4 octets (la v1.1 faisait 333 Go en entiers au décimètre). La page Zenodo dit toujours « première version, pour essai » |
| Copernicus | version 2024_1 | le seau public porte la version **2021**. La 2024_1 n'est que sur le Copernicus Data Space, **avec un compte**. Selon la table de l'ESA, les versions suivantes ne touchent que la Norvège, les Pyrénées, l'Espagne, l'Arménie, l'Azerbaïdjan et la Moldavie : rien en Antarctique |
| La péninsule Antarctique | couverte par GEDTM30 | GEDTM30 dit ne pas couvrir l'Antarctique et s'arrête à 65° S. Les rangées S60 à S65 de Copernicus sont ajoutées : 124 Mo |
| GEBCO | domaine public, avec conditions | le CEDA, qui sert les fichiers, le met sous Open Government Licence v3, citation obligatoire. L'usage commercial reste permis |
| **Köppen-Geiger** | licence incertaine | la page GloH2O dit maintenant **CC BY 4.0, usage commercial compris**. Le champ licence de figshare est vide. Courrier prêt pour le confirmer |
| CRUST1.0 | licence non précisée | toujours rien sur la page. Courrier prêt |
| PREM | IRIS | IRIS est devenu EarthScope ; l'ancienne adresse répond 403 |
| WorldCover | 117 Go | 124,03 Go |
| BedMachine | 1 à 4 Go et 2,5 Go | 1,20 Go et 2,97 Go. Le téléchargement demande un compte NASA Earthdata gratuit ; la taille se lit sans compte |

Les deux courriers sont dans [courriers-licences.md](courriers-licences.md). **Ils ne sont pas envoyés.**

### Ce que Louis tranche avant D3

**Le brut ne tient pas sur le SSD.** 625 Go de brut, plus 80 à 150 Go de recette, pour un SSD de 500 Go. Trois façons de faire :

| Choix | Ce qu'on fait | Ce qu'on perd |
|---|---|---|
| **1. Le brut sur Dev** | le brut va une seule fois dans `/Volumes/Dev/PlaneteArchive/brut/` (2,70 To libres) ; il sert d'archive et de source ; le SSD ne garde que la recette et l'horizon | une seule copie du brut au lieu de deux |
| 2. GEDTM30 lu à distance | le fichier est un COG : le convertisseur n'en lit que les morceaux utiles, par requêtes de plage, et écrit la recette directement ; le reste du brut (193 Go) tient sur le SSD | sans copie de GEDTM30, refaire la recette v1 dépend du serveur d'OpenGeoHub |
| 3. Un SSD plus grand | 2 To : tout tient, comme prévu | l'achat |

**Conseil : le choix 1.** Le but de l'archive est de garder des sources qui disparaissent ; une seule copie sur Dev le remplit. La recette, seule à être lue par le jeu, reste sur le SSD rapide.

**Tranché le 21 décembre 2026 : le choix 1.** Louis laisse les deux disques à la répartition du projet. Le disque Dev a 2,5 Tio libres, le SSD 466 Gio.

| Disque | Ce qu'il garde | Taille |
|---|---|---|
| Dev, `/Volumes/Dev/PlaneteArchive/brut/` | le brut, une seule copie : archive et source de la conversion | 625 Go |
| SSD, `/Volumes/Gdisk 500to/planete/recette/v1/` | la recette convertie, la seule que lit le jeu | 80 à 150 Go |
| SSD, `/Volumes/Gdisk 500to/planete/horizon/v1/` | l'horizon grossier | quelques Go |
| SSD, `/Volumes/Gdisk 500to/planete/travail/` | les fichiers intermédiaires de la conversion, effacés à la fin | jusqu'à 200 Go |

Le dossier `/Volumes/Gdisk 500to/planete/brut/` reste vide. Le téléchargement (D3) attend toujours le feu vert de Louis sur le chiffre : 625,47 Go.
