# 08. Les richesses et la vie

> Demandé par Louis le 27 décembre 2026 : retrouver le maximum de ce qui est connu et public sur les biomes, la végétation, le pétrole, le gaz, les terres rares, l'or, les minéraux et les animaux de toute la planète, et le faire correspondre dans le jeu.

## 1. Ce qui est dans le jeu

| Quoi | Combien | D'où | Dans le code |
|---|---|---|---|
| Écorégions | 847, réparties en 14 biomes et une grille d'environ 4 km | RESOLVE Ecoregions 2017 | `shared/src/planete/ecoregions.rs`, `ecoregions.bin`, `ecoregions.txt` |
| Arbres | les genres vraiment observés dans 763 écorégions, avec leur abondance ; 15 essences nouvelles (araucaria, cèdre, teck, kauri, dragonnier…) | EcoregionsTreeFinder (48 129 espèces) | `arbres.txt`, `shared/src/usa/arbres.rs` |
| Plantes | celles de 827 écorégions ; 53 plantes nouvelles (coquelicot, edelweiss, protée, welwitschia…) | GBIF | `flore.txt`, `plantes.txt` |
| Animaux | 219 espèces, chacune dans les écorégions et les mers où on l'a observée à l'état sauvage | GBIF, et des cadres écrits à la main contre les bêtes échappées ou de zoo | `betes.txt`, `faune.txt`, `shared/src/planete/faune.rs` |
| Gisements | 149 419, dont 12 587 avec leur nom ; 58 matières | voir la section 3 | `gisements.bin`, `gisements.txt`, `shared/src/planete/gisements.rs` |
| Minerais, métaux et pierres | 75 blocs et 61 objets, avec leurs fontes et leurs recettes | | `shared/src/planete/richesses.rs`, `client/src/pixel_terre.rs` |

## 2. Comment un gisement devient des blocs

Les bases donnent un lieu, des matières, un type et souvent une taille. **Presque aucune ne donne la profondeur ni la forme** : le jeu les déduit du type.

| Forme | Pour | Exemple |
|---|---|---|
| filon | or, argent, étain, tungstène | Potosí |
| porphyre | cuivre, molybdène | Chuquicamata |
| couche | charbon, potasse, phosphate, fer, manganèse | la Ruhr |
| placer | or et pierres des rivières | le Klondike |
| nappe | bauxite et nickel des sols tropicaux | la Nouvelle-Calédonie |
| pipe | diamant dans la kimberlite | Kimberley |
| salar | lithium, borax, sel | Uyuni |
| amas | les autres métaux | Norilsk |
| poche | pétrole et gaz, avec un suintement près de la surface | Ghawar |

- Autour des gisements connus (60 km), la roche ordinaire porte un peu plus de leurs matières. Ailleurs, les minerais rares le sont vraiment.
- La règle ne vaut que pour l'**édition 2** du terrain. Ce qui a déjà été visité ou construit garde l'ancien sous-sol (`editions::REGLES`).

## 3. Les sources des gisements

Seules les données dont la licence permet de vendre le jeu sont prises. Les crédits complets sont dans **Paramètres → Données de la Terre** (`client/carte/sources-richesses.json`).

- **USGS** (domaine public) : MRDS, les grands gisements du monde, terres rares, porphyres, pegmatites, uranium, cuivre sédimentaire, potasse, phosphate, nickel, chrome et platine, latérites, carbonatites, or sédimentaire, salars, compilations d'Afrique, d'Asie, de Chine, du Pacifique et d'Amérique latine, bassins de charbon, hydrates de gaz.
- **CC BY 4.0** : Geoscience Australia (zinc et plomb), kimberlites de Gernon et al., production minière de Jasansky et al., Global Energy Monitor (pétrole, gaz, charbon), OGIM 3.1.
- **Autres** : manganèse (MIT), Norvège (NLOD), Wikidata (CC0).

**Laissées de côté**, faute d'une licence claire ou qui permette la vente : les services géologiques du Brésil et de la Colombie, GEMDATA, UDEPO, l'ANP, Robertson, Horn, Mindat, le Global Volcanism Program, l'Earth Impact Database, et quatre sources d'OGIM (198, 181, 166 et 22).

## 4. Pour le joueur

- **F3** : l'écorégion et son biome, puis le gisement connu le plus proche (30 km au plus), son nom, ses matières, sa distance et sa direction.
- **`/carte`**, bouton **« Sous-sol »** : pétrole et gaz, charbon, or et argent, métaux, terres rares, pierres fines, sels et roches, sur la carte et sur le globe. La souris sur un point donne son nom.

## 5. Refaire les fichiers

Les scripts sont dans `/Volumes/Dev/atelier-epicube/richesses/` et les données brutes dans `/Volumes/Dev/PlaneteArchive/brut/` (`sous-sol`, `energie`, `vivant`, `wikidata`). `gisements.py`, `faune.py`, `flore.py` et `arbres.py` réécrivent chacun leur fichier de `shared/donnees/`.

## 6. Les limites connues

- **Les données sont inégales.** Les États-Unis sont décrits mine par mine, la Russie, le Brésil ou la Colombie bien moins : un vide sur la carte veut souvent dire « pas publié », pas « rien ici ».
- **Un lieu peut être faux de quelques kilomètres**, parfois de dizaines pour les vieux relevés.
- **La profondeur et la forme sont inventées**, de façon plausible, à portée du joueur : un vrai champ de pétrole est à 2 ou 3 km sous terre.
- **Les observations suivent les observateurs** : une bête rare d'une région peu visitée peut manquer.
- 219 espèces ne sont pas toute la faune du monde : chaque région a ses grandes bêtes connues, pas ses insectes ni ses petits rongeurs.
