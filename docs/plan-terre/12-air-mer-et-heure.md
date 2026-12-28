# 12. L'air, la mer et l'heure

Demande de Louis (28/12/2026) : les courants, les vents, l'air, le chaud, le froid, les températures, la météo, les
courants marins et les vrais fuseaux horaires.

## Les lots

| Lot | Quoi | État |
|---|---|---|
| A1 | L'heure légale de chaque lieu, heure d'été comprise | fait |
| A2 | Les températures mesurées de chaque lieu et de chaque mois ; le ressenti ; le froid, la canicule, l'eau glacée et l'air rare | fait |
| A3 | Les vents, la pression, l'humidité, la pluie et les nuages mesurés ; les vrais cyclones | fait |
| A4 | Les courants marins, qui emportent nageurs, barques et objets | fait |
| A5 | F3, et neuf couches sur la carte et sur le globe | fait |

## D'où viennent les données

| Quoi | Source | Licence |
|---|---|---|
| Température, écart du jour et de la nuit, humidité, vent (au sol, à 3 000 m et à 10 000 m), pression, nuages, pluie, mer, banquise | ERA5, moyennes de 1990 à 2019 (Copernicus, par WeatherBench 2), 1,5 degré, douze mois | produits Copernicus : vente permise, crédit exigé |
| Courants de surface | bouées dérivantes du Global Drifter Program (NOAA, Laurindo et al. 2017), 0,25 degré | CC BY 4.0 |
| 4 103 cyclones, de 1980 à 2025 | IBTrACS v04r01 (NOAA) | domaine public |
| Règles des fuseaux | IANA tzdb 2026f | domaine public |
| Quel lieu suit quel fuseau | les villes de GeoNames, les limites officielles du BTS aux États-Unis | CC BY 4.0, domaine public |

Le jeu porte quatre petits fichiers (`shared/donnees/air.bin`, `courants.bin`, `cyclones.bin`, `fuseaux.bin` : 2,5 Mo en
tout). Ils sont faits par `/Volumes/Dev/atelier-epicube/air/prep` à partir de `/Volumes/Dev/PlaneteArchive/brut/`. Les
crédits sont dans « Données de la Terre » (`client/carte/sources-air.json`).

## Comment le temps se fait

- `planete::air::normales` donne l'ordinaire d'un lieu et d'un jour de l'année. `planete::climat` y ajoute ce qui change
  d'heure en heure : des perturbations qui dérivent vers l'est, le jour et la nuit, l'altitude, les masses d'air.
- Le vent tourne autour des creux, dans un sens au nord, dans l'autre au sud. Sa force moyenne est celle des mesures, à
  un cinquième près (essai `le_vent_suit_la_pression`).
- Rien n'est gardé ni envoyé : le serveur et les joueurs calculent la même chose du lieu et de l'instant.
- Les cyclones sont les vrais, rejoués 46 ans plus tard : ceux de 1980 passent en 2026, Katrina revient fin août 2051.
- `/meteo` force toujours la pluie ou le beau temps, partout à la fois.

## Ce que l'air fait au joueur

Rien en mode créatif ni en Paisible. Un message prévient bien avant les dégâts.

| Quoi | Quand | Ce qui protège |
|---|---|---|
| Le froid | ressenti sous -8 °C sans habit chaud | chaque pièce chaude (jusqu'à -62 °C avec quatre), un feu, un toit (pas un arbre), une grotte |
| L'eau froide | mer sous 15 °C ; une minute dans l'eau à 0 °C | en sortir |
| La canicule | ressenti au-dessus de 47 °C, soleil compris | l'ombre, l'eau, un chapeau, boire |
| L'air rare | fatigue dès 3 500 m ; dégâts au-dessus de 7 200 m environ, après cinq minutes au sommet de l'Everest | redescendre |

La banquise ne prend que là où elle prend vraiment, le mois où elle prend. Une barque vide ne dérive pas : elle est comme
à l'amarre. Le ballon suit le vrai vent de son altitude (16 m/s au plus, pour que le monde ait le temps de se charger).

## Ce qui n'est pas vrai, ou manque

- Le temps d'un jour précis est inventé : seules les moyennes, les saisons et les cyclones sont réels. Il n'y a pas de
  météo en direct.
- Une mesure couvre 1,5 degré (environ 160 km) : une vallée abritée ou un vent local (mistral, foehn) n'y sont pas. Seule
  l'altitude est corrigée au mètre.
- Les nuages d'un cyclone ne dessinent pas sa spirale dans le ciel ; sa pluie et son vent, eux, tournent.
- Les courants sont ceux de la surface ; dessous, ils faiblissent selon une règle simple. Ni marées ni courants des
  rivières.
- Un fuseau change là où la ville la plus proche change : à quelques kilomètres près, sauf aux frontières des pays et aux
  États-Unis, où la limite est la vraie.
- Un pays froid est vert tant qu'il n'a pas neigé pendant que quelqu'un y est : la neige se pose et fond en jeu, le terrain
  tout neuf ne la porte pas encore. À Iakoutsk en janvier, on arrive donc par -32 °C sur de l'herbe.
- Les créatures ne sentent ni le froid, ni la canicule, ni le courant marin.
