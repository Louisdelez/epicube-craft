# Audit des optimisations : Epicube Craft face à Horizon (13 décembre 2026)

Toutes les optimisations de vitesse et de mémoire trouvées dans Horizon (réécriture de Minecraft Java en Rust,
licence LGPL : on reprend des idées, jamais du code), comparées une à une à notre code. Le code d'Horizon a été lu
en entier sur trois axes (rendu ; monde, lumière, maillage et fils ; serveur et réseau), puis chaque point a été
vérifié dans notre code, avec le fichier et la ligne.

Légende : ✅ fait · 🟡 en partie · ❌ à faire · ➖ ne nous concerne pas (raison donnée).

## En bref

- **142 points** comparés : **28 faits**, **21 en partie**, **91 à faire**, **2 qui ne nous concernent pas** (plus les
  sujets propres à Minecraft Java, listés à la fin).
- **Un bug trouvé en chemin** (n° 118) : un monde vide (Yomi, Takamagahara) peut tourner pour toujours.
- **Ce qui nous coûte le plus aujourd'hui**, d'après les mesures :
  1. la lumière recalculée de zéro sur 48 × 384 × 48 blocs à chaque maillage, et le maillage d'une colonne
     entière au lieu d'une tranche (n° 85, 90) ;
  2. tout ce qui est refait sur le processeur à chaque image : ciel, étoiles, nuages, pluie (≈ 23 000 sommets),
     créatures, coffres, panneaux (n° 41 à 44, 55 à 61) ;
  3. l'envoi à la carte graphique dans le fil principal (4,7 ms par image sous MoltenVK) (n° 34, 35) ;
  4. aucun ordre de priorité entre les fils, et des fils de travail sur les cœurs lents des Mac Apple (n° 100 à 103).
- **Ce qui se verrait le plus à l'écran** : le terrain lointain (n° 47 à 54) et le bloc posé visible dans la même
  image (n° 93).

## A. Rendu du terrain

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 1 | Sommets de terrain de 24 octets | Fait le 13/12 (`gfx.rs`, `TVtx`) | ✅ |
| 2 | Une face de cube entière en **un seul** enregistrement de 24 octets, déployé par le shader (4 × moins que 4 sommets), gardé seulement s'il redonne les sommets à l'identique | 4 sommets par face | ❌ |
| 3 | Un seul grand tampon pour tout le terrain | Fait le 13/12 (`terrain.rs`) | ✅ |
| 4 | Ce tampon grandit de 1,5 × (plafonné), se compacte (32 Mo par image au plus), libère ses pages sur un autre fil 4 images plus tard | Il double, ne se compacte pas, libère dans le fil principal | 🟡 |
| 5 | Un tableau d'indices partagé par tous les carrés | Fait le 13/12 | ✅ |
| 6 | Un seul appel de dessin par sorte de terrain (`multi_draw_indexed_indirect`) | Fait le 13/12 | ✅ |
| 7 | **Faces rangées par orientation** (6 directions + « autres ») : les faces tournées dos à la caméra ne sont pas dessinées (≈ la moitié du terrain), ordre en Z (Morton) dans chaque plan | Toutes dessinées | ❌ |
| 8 | Paquets de 64 carrés (« meshlets ») avec leur petite boîte, pour un tri plus fin | Non | ❌ |
| 9 | Passe des blocs pleins sans `discard` (garde le test de profondeur anticipé, surtout sur les puces Apple) | `fs_solid` pour toutes les cartes | ✅ |
| 10 | Feuilles : faces intérieures retirées, ou feuilles intérieures rendues pleines (plusieurs modes) | Faces retirées entre feuilles de la même espèce seulement ; le mode « rapide » ne change pas la géométrie | 🟡 |
| 11 | Glace opaque en option (moins de translucide) | Non | ❌ |
| 12 | Grottes invisibles : recherche des tranches visibles de proche en proche | Fait le 12/12 | ✅ |
| 13 | Cette recherche tourne **sur un fil à part**, sur des tableaux denses ; l'image n'attend jamais | Dans le fil principal, avec des tables de hachage, refaite à chaque maillage reçu (`gfx.rs:344`) | ❌ |
| 14 | Champ de vision testé par tranche | Fait | ✅ |
| 15 | Colonnes rangées en tableau dense (une colonne hors champ rejette ses 24 tranches d'un coup), tri par seaux | Table de hachage, tri comparatif | ❌ |
| 16 | **Profondeur inversée** (Z inversé) : meilleure précision au loin, nécessaire au n° 17 | Profondeur classique (`LessEqual`, `gfx.rs:1361`) | ❌ |
| 17 | **Occlusion par la carte graphique** en deux passes (pyramide de profondeur Hi-Z) : ce qui est caché derrière une colline n'est pas dessiné ; + 8 à 48 % d'images à 32 chunks sur un Mac M4 Pro | Non | ❌ |
| 18 | Tri des tranches **entièrement par la carte** (calcul + `multi_draw_indexed_indirect_count`) | Non (Vulkan seulement, donc Windows et Linux) | ❌ |
| 19 | Réglage automatique du n° 18 : essayé, gardé seulement s'il fait gagner | Non | ❌ |
| 20 | Quand la carte ne sait pas enchaîner les appels (Metal), un petit calcul recopie tous les indices et dessine **en un seul appel** (− 0,5 à 1,3 ms de processeur sur Mac) | Sur Metal, un appel par tranche (émulé) | ❌ |
| 21 | Validation des appels indirects de wgpu coupée en version publiée (un dixième du rendu sur Metal) | Cette validation n'existe pas encore dans notre wgpu 22 | ➖ |
| 22 | Fondu d'apparition des chunks sans données en plus | Fait (grille des fondus) | ✅ |
| 23 | **Ciel dessiné après le terrain**, au plan lointain : la carte saute tous les pixels de ciel cachés | Fait le 13/12 : ciel dessiné après tout l'opaque, au plan le plus lointain (`vs_sky`) | ✅ |
| 24 | Peu de valeurs passées du shader de sommets au shader de pixels (5 emplacements ; 12 coûtaient 2 × plus) | 7 sorties, 18 nombres (`shader.wgsl:43`) | 🟡 |
| 25 | Pipelines créés une seule fois | Fait (`gfx.rs:1295`) | ✅ |

## B. Transparence (eau, verre)

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 26 | Les carrés translucides de chaque tranche **retriés quand la caméra bouge** (indices seulement, tri par base, centres compacts, seulement au changement de point de vue) | Seuls les chunks sont rangés ; l'eau d'un même chunk reste dans l'ordre du maillage (`gfx.rs:2131`) : défauts possibles à travers deux vitres ou deux eaux | ❌ |
| 27 | Surfaces d'eau planes jamais retriées (0 octet de centres) | Non | ❌ |
| 28 | Transparence indépendante de l'ordre (« OIT » à ondelettes, celle de Minecraft 26.3) | Notre « transparence améliorée » dessine seulement nuages, pluie, bordure et fissures avant l'eau ; ni OIT, ni particules | ❌ |

## C. Envoi à la carte graphique

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 29 | Ceinture de transfert réutilisée pour les envois de chaque image | Fait le 13/12 : ceinture de transfert pour tous les envois de l'image | ✅ |
| 30 | Budget d'envoi des maillages = un quart du temps d'image (0,25 à 2 ms, 6 ms à l'arrivée dans un monde) | Fixe : 1,5 ms | 🟡 |
| 31 | Les plus proches envoyés d'abord | Fait | ✅ |
| 32 | Retrait en une passe de centaines de chunks (téléportation) | Un par un, dans le fil principal (`lib.rs:2831`) | ❌ |
| 33 | Mémoire vidéo pleine : les effets facultatifs sautent au lieu de planter | Non | ❌ |
| 34 | **Envoi (`submit`) sur un fil à part** | Écrit le 13/12 (fil d'envoi), mais éteint par défaut : sur Mac Intel, 1 % des images les plus lentes de 9,5 à 11,5 ms ; à mesurer sous Windows et Linux (`EPICUBE_ENVOI=fil`) | 🟡 |
| 35 | Fin d'encodage hors du fil de rendu | Écrit le 13/12 avec le n° 34 (même fil), éteint par défaut pour la même raison | 🟡 |
| 36 | Temps de la carte lu quelques images plus tard, sans attendre | Fait le 13/12 | ✅ |

## D. Textures

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 37 | Textures en couches (tableau de textures) | Fait (8 couches de 2048²) | ✅ |
| 38 | Budget de mémoire vidéo pour les textures (256 Mo, moins sur les petites machines) ; packs haute définition réduits automatiquement | 171 Mo en 16 px, ≈ 683 Mo en 128 px, sans plafond | ❌ |
| 39 | Mipmaps qui gardent la couverture des feuilles et grilles au loin, moyennes en lumière linéaire | Moyenne simple : feuillage qui s'amincit au loin | ❌ |
| 40 | Textures animées sans renvoi d'images | Fait (eau, lave, feu dans le shader) | ✅ |

## E. Ciel, nuages, météo

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 41 | Étoiles, ciel de l'End, éclairs : tampons gardés ; lever et coucher calculés une fois par image (10,2 → 1,8 ms sur une puce Intel) | Fait le 13/12 : ciel gardé sur la carte, refait seulement à la nouvelle phase de lune ; le shader tourne les astres, colore la voûte, fait scintiller les étoiles | ✅ |
| 42 | Nuages gardés, refaits seulement tous les 4 carreaux de déplacement (avant : 11 ms d'à-coup) | Fait le 13/12 : nuages gardés, refaits quand la caméra s'éloigne de plus de 3 cellules ; dérive et orientation dans le shader | ✅ |
| 43 | Nuages coupés en 16 secteurs : seuls ceux dans le champ sont dessinés (− 70 %) ; reconstruction partagée entre fils | Fait le 13/12 : 16 secteurs avec leur boîte, seuls ceux dans le champ sont dessinés | ✅ |
| 44 | Pluie et neige : répétition et animation dans le shader, petit cache des colonnes | Fait le 13/12 : gouttes et flocons gardés, refaits au changement de bloc ou de toits ; chute, balancement et force de l'averse dans le shader | ✅ |

## F. Terrain lointain

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 45 | Distance de vue jusqu'à 128 chunks (protocole : 127) | Plus courte | 🟡 |
| 46 | « Anneau lointain » côté serveur : chunks déjà sauvés envoyés au-delà de la vue, jamais simulés | Non | ❌ |
| 47 | **Terrain lointain** : tuiles simplifiées par niveaux (de 64 chunks au monde entier, 22 niveaux) | Non | ❌ |
| 48 | Tuiles en colonnes de matériaux, faces fusionnées, texture répétée | Non | ❌ |
| 49 | Pas de va-et-vient (hystérésis), plus de détail au zoom | Non | ❌ |
| 50 | Fondu croisé tramé, l'ancienne tuile gardée jusqu'à la nouvelle complète (jamais de trou) | Non | ❌ |
| 51 | Tuiles gardées en mémoire (512 Mo) et sur disque pour le retour | Non | ❌ |
| 52 | Fils d'échantillonnage et de maillage équilibrés ; un seul fil pendant l'arrivée dans le monde (les chunks proches arrivent 104 s plus tôt) ; 3 ms par image au plus | Non | ❌ |
| 53 | Détail « réduit » : un quart des carrés (− 2 à 4 ms sur puce intégrée) | Non | ❌ |
| 54 | Les tuiles lointaines dans le même tampon, la même passe et la même occlusion que le terrain | Non | ❌ |

## G. Créatures et entités de bloc

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 55 | Distance d'affichage par créature (réglage « distance des entités ») | Fait (`lib.rs:8182`) | ✅ |
| 56 | **Champ de vision** pour créatures et entités de bloc : ce qui est derrière soi n'est pas construit | Fait le 13/12 : champ de vision (boule englobante) pour créatures, joueurs, objets au sol, orbes, projectiles, entités de bloc ; marge de 6 blocs avec les ombres du soleil | ✅ |
| 57 | Occlusion des créatures sur un fil (192 cochons derrière un mur : 229 → 325 images/s) | Non | ❌ |
| 58 | **Créatures posées par la carte graphique** : le modèle envoyé une fois, seules les matrices par image (le processeur envoyait ≈ 280 sommets par créature et par image) | Tous les sommets refaits sur le processeur à chaque image, un seul appel (`lib.rs:7764`) | ❌ |
| 59 | Modèles préparés et instanciés (objets, copies identiques en un appel) | Non | ❌ |
| 60 | Coffres fermés, pots, cloches, bannières, statues immobiles gardés en tampons par tranche ; la caméra qui bouge ne renvoie rien | Panneaux et étagères gardés d'une image à l'autre côté processeur (refaits seulement si le bloc, l'objet, la lumière ou le côté vu changent) ; pas encore en tampons par tranche sur la carte | 🟡 |
| 61 | Texte des panneaux gardé tant qu'il ne change pas | Fait le 13/12 : le texte des panneaux gardé tant qu'il, sa lumière et la face vue ne changent pas | ✅ |
| 62 | Créatures regroupées par matériau dans un seul flux | Un seul flux | ✅ |

## H. Particules

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 63 | Plafond de 16 384 particules | Fait le 13/12 : 16 384 au plus, les plus anciennes partent | ✅ |
| 64 | Mise à jour sur plusieurs fils quand elles sont nombreuses | Fil principal | ❌ |
| 65 | Petit cache de lumière par bloc | Non | ❌ |
| 66 | Champ de vision (et, en option, occlusion et particules de moins d'un demi-pixel) | Champ de vision fait le 13/12 ; ni occlusion ni seuil d'un demi-pixel | 🟡 |
| 67 | Particules sans état calculées par la carte | Non | ❌ |

## I. Ombres, image, effets

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 68 | **Ombres gardées** tant que le soleil, la vue et la scène ne changent pas | Fait le 13/12 : le terrain de la carte des ombres gardé tant que le soleil (par pas d'un quart de degré), la place de la caméra et le terrain ne changent pas ; créatures ajoutées par-dessus | ✅ |
| 69 | Échelle de résolution | Fait (de 25 à 100 %) | ✅ |
| 70 | Résolution dynamique (vise un nombre d'images, par pas de 5 %) | Non | ❌ |
| 71 | Anticrénelage temporel (TAA), FXAA, mise à l'échelle 1,5 à 3 × | Non | ❌ |
| 72 | Anticrénelage MSAA 4 × du terrain seul | Non | ❌ |
| 73 | Génération d'images intercalées (portage de FSR 3.1), en option | Non | ❌ |
| 74 | Flou des menus réduit sur les cartes logicielles | Pas de cible logicielle pour nous | ➖ |

## J. Rythme des images

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 75 | 2 images d'avance au plus avec la synchro verticale | Fait (`gfx.rs:1067`) | ✅ |
| 76 | Limiteur « efficace » : dort toute l'attente, images calées sur une grille fixe | Dort, puis attend activement les 300 dernières µs (`lib.rs:11307`) | 🟡 |
| 77 | Mode batterie : 60 images/s (30 dans les menus), moitié des fils | Seulement 10 images/s caché ou inactif, 30 après une minute d'inactivité | 🟡 |
| 78 | Mesure de l'énergie sur un fil à part, une fois par seconde | Non | ❌ |

## K. Rangement du monde

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 79 | **Palette par tranche** : 0 bit (une seule sorte de bloc) à 4, puis 5 à 8 bits, puis 16 bits | Une valeur par tranche uniforme, sinon 16 bits + 8 bits de métadonnées par bloc (`tranches.rs`) | 🟡 |
| 80 | Tranches partagées en copie sur écriture (`Arc` par tranche) : les fils de maillage lisent pendant que le jeu modifie | `Arc` par chunk entier : poser un bloc pendant un maillage copie tout le chunk dans le fil principal (`lib.rs:3911`) | 🟡 |
| 81 | Une seule copie de chaque sorte de tranche uniforme | Fait (tranche uniforme = une valeur) | ✅ |
| 82 | **Lumière gardée par tranche**, dans la forme la plus petite (1 octet si uniforme, jusqu'à 4 Ko) | Lumière non gardée dans les chunks | ❌ |
| 83 | Beaucoup de chunks libérés d'un coup sur un fil à part (sinon 15 à 20 ms d'à-coup) | Libérés dans le fil principal | ❌ |
| 84 | En solo, le serveur et la fenêtre partagent les mêmes tranches en mémoire | Le serveur local envoie et le client décode une copie | ❌ |

## L. Lumière

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 85 | **Lumière calculée une fois, gardée, et mise à jour par modification** (rallumage incrémental, comme Minecraft) | **Recalculée de zéro sur 48 × 384 × 48 blocs à chaque maillage** (`mesh.rs:428`) | ❌ |
| 86 | Petites modifications (≤ 4 096 blocs) rallumées dans la même image | Non | ❌ |
| 87 | Seules les tranches dont la lumière a vraiment changé sont remaillées (27 classes par tranche) | Voisins remaillés quand la lumière **peut** changer | 🟡 |
| 88 | Remplissage par seaux de niveau (14 seaux), 2 octets par case, seulement jusqu'à la plus haute tranche non vide | File simple sur toute la hauteur | ❌ |
| 89 | Lumière sauvée ou reçue utilisée telle quelle, sans recalcul | Pas de lumière sauvée | ❌ |

## M. Maillage

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 90 | **Une tâche = une tranche de 16³** | Une tâche = une colonne de 16 × 384 × 16, avec copie des 9 colonnes voisines (`mesh.rs:400`) | ❌ |
| 91 | Tranche vide : rien ; tranche pleine entourée de pleines : rien ; eau entourée d'eau : rien | Air sauté bloc par bloc, aucun raccourci par tranche | ❌ |
| 92 | Mémoire de maillage réutilisée, bord de 2 blocs, voisins par simple décalage | Fait | ✅ |
| 93 | **Bloc posé ou cassé visible dans la même image** : jusqu'à 8 tranches maillées tout de suite dans le fil de rendu | Attend la réponse du serveur, puis un fil de maillage (en tête de file), puis l'envoi limité à 1,5 ms ; pas de prédiction | 🟡 |
| 94 | Tranches proches maillées tout de suite, dans un budget de 2 ms par image | Non | ❌ |
| 95 | Le plus proche d'abord | Fait (`lib.rs:6467`) | ✅ |
| 96 | Tâches en attente annulées quand elles sont périmées ; seules les plus proches sont confiées aux fils | Jetées seulement à l'arrivée | 🟡 |
| 97 | Chunks à refaire hors de portée mis de côté jusqu'au retour du joueur | Non | ❌ |
| 98 | Résultats repris sans canal qui peut faire attendre 10 à 30 ms | Canal `mpsc` | 🟡 |
| 99 | Table d'un octet par sorte de bloc (30 Ko, tient dans le cache du processeur) | Non vérifié en détail | 🟡 |

## N. Fils et cœurs

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 100 | **Une seule réserve de fils** pour génération, lumière, maillage, sauvegarde, avec trois urgences (urgent, proche, lointain) ; le lointain ne prend jamais tous les fils | Maillage, génération, disque et réseau séparés | ❌ |
| 101 | **Pas de fils de travail sur les cœurs d'efficacité** des puces Apple (pire image 20 → 7 ms sur un M4) ; cœurs rapides détectés aussi sous Linux | Fait le 13/12 (`shared/src/fils.rs`) : cœurs rapides seulement sous macOS (puces Apple) et Linux (Intel hybride, big.LITTLE) ; sous Windows, le planificateur range les fils de basse priorité | ✅ |
| 102 | **Fil de rendu et fil serveur en priorité haute** (macOS : QoS interactive ; Windows : au-dessus de la normale) : une image qui perd son cœur attendait 10 à 200 ms | Fait le 13/12 : fil de l'image et fil du serveur en priorité haute (macOS : QoS interactive ; Windows : au-dessus de la normale ; Linux : impossible sans droits) | ✅ |
| 103 | Fils d'aide en priorité basse (génération, maillage, écriture) | Fait le 13/12 : génération, maillage, écriture en priorité basse (macOS : QoS « initiée par l'utilisateur », qui reste sur les cœurs rapides) | ✅ |
| 104 | Fils d'aide du tick prêtés aux images quand le tick n'en a pas besoin | Non | ❌ |

## O. Mémoire

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 105 | mimalloc | Fait | ✅ |
| 106 | Réglages de mimalloc : pages rendues tout de suite, mémoire engagée à la demande (− 500 Mo inactif, même vitesse) | Aucun réglage | ❌ |
| 107 | Chaque fil rend sa mémoire libre après 5 s d'inactivité | Non | ❌ |
| 108 | Plafond de mémoire, comme `-Xmx` | Non | ❌ |
| 109 | Recensement de la mémoire par partie du jeu | Non | ❌ |

## P. Génération du monde

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 110 | Réserve de fils permanente | Fait le 12/12 | ✅ |
| 111 | Densité aux coins de cellules puis interpolée ; caches par colonne | Fait (`chikei.rs:262`) | ✅ |
| 112 | Interpolation vectorisée, 4 colonnes côte à côte (SIMD) | Non | ❌ |
| 113 | Bruit de Perlin 4 valeurs à la fois | Non | ❌ |
| 114 | Cellules prouvées entièrement pleines ou vides sautées (analyse d'intervalles) | Non | ❌ |
| 115 | Seules les hauteurs utiles calculées (masque de 64 bits par colonne) | Cavernes seulement dans la pierre | 🟡 |
| 116 | Caches partagés entre fils, en 64 éclats | Caches par fil, vidés à 16 000 entrées | 🟡 |

## Q. Serveur : le tick

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 117 | Un monde n'est simulé que s'il est occupé ; un monde vide se ferme après 300 ticks | Simulé s'il a un joueur **ou** des chunks, des mises à jour ou des ticks programmés en attente | 🟡 |
| 118 | — | Corrigé le 13/12 : le tick d'un chunk déchargé est mis de côté et rendu à son retour (`sim.rs`, `world.rs`), avec un essai | ✅ |
| 119 | Mémoire rendue 5 s et 30 s après le départ du dernier joueur | Non | ❌ |
| 120 | Tick partagé entre fils quand il dépasse 25 ms, gardé seulement s'il fait gagner | Un seul fil | ❌ |
| 121 | **IA ralentie au loin** : au-delà de 12 blocs, l'IA tourne tous les 1 à 20 ticks selon la distance | Gelée hors de la distance de simulation, sinon pleine | 🟡 |
| 122 | **Apparitions** : carré des candidats refait seulement quand un joueur change de chunk, partagé entre joueurs proches ; propositions en parallèle | 289 chunks par joueur rassemblés, recomptés et mélangés à chaque tick (`naissance.rs:450`) | ❌ |
| 123 | **Ticks aléatoires** : tranches où rien ne peut réagir sautées (masque gardé) | 24 × vitesse positions tirées sur toute la hauteur, tranches vides comprises (`sim.rs:679`) | ❌ |
| 124 | Ticks programmés rangés par échéance | Fait (`BTreeMap`) | ✅ |
| 125 | **Grilles spatiales** : plus proche joueur, objets au sol, obstacles, poussées, ramassage | Entassement en grille, fusion par balayage ; plus proche joueur et ramassage en parcours complet | 🟡 |
| 126 | Cache partagé des types de cases pour la recherche de chemin | Budget de recherches seulement | ❌ |
| 127 | Modifications en masse (remplissage, explosion) envoyées comme un chunk entier | Un message par bloc et par joueur (`lib.rs:7166`) | ❌ |

## R. Réseau

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 128 | **Chunk encodé une seule fois** pour tous les joueurs (cache là où leurs vues se recouvrent) : tick de 50 joueurs de 281 à 31 ms | Encodé pour chaque joueur, sur le fil du jeu (`lib.rs:7130`) | ❌ |
| 129 | Gros messages compressés une fois, partagés entre connexions | Compressés pour chaque joueur | ❌ |
| 130 | **Compresseur gardé par fil** (en créer un coûte plus que compresser un petit paquet) | Compresseur neuf à chaque chunk (`chunk.rs:329`) | ❌ |
| 131 | **Réserve fixe de fils réseau** (un pour deux cœurs) | 2 fils système par joueur | ❌ |
| 132 | Envois d'un tick remis en un seul geste par joueur | Fait le 12/12 | ✅ |
| 133 | Mises à jour d'une créature encodées une fois, partagées entre tous ceux qui la voient | Copiées et réencodées pour chaque joueur | ❌ |
| 134 | Créatures immobiles sautées | Fait (seuil de mouvement) | ✅ |
| 135 | Rythme d'envoi des chunks réglé par les accusés de réception du client | 12 chunks par tick et par joueur, fixe | 🟡 |
| 136 | Plafond de file par joueur | Fait (48 Mo) | ✅ |

## S. Sauvegarde et démarrage

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 137 | Sauvegarde : seulement ce qui a changé, écrite par un fil à part | Fait | ✅ |
| 138 | Encodage et compression des chunks sauvés en parallèle, hors du fil du jeu ; format qui n'écrit que les tranches changées | Encodage sur le fil du jeu, sans compression | ❌ |
| 139 | Textures décodées gardées sur disque entre deux lancements | Textures générées à chaque démarrage, dans le fil principal | ❌ |
| 140 | Préchargement du monde pendant les menus (− 140 ms à l'ouverture) | Le serveur local démarre au clic sur Jouer | ❌ |
| 141 | Windows : shaders compilés gardés sur disque (2,6 s par lancement) ; compilateur DXC sur les puces intégrées (Iris Xe : 44 → 65 images/s) | Non | ❌ |

## T. Construction et mesure

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 142 | Version publiée : ThinLTO **et une seule unité de compilation** | ThinLTO, 16 unités | 🟡 |
| — | Hachage rapide (FxHash) dans les tables chaudes | Seulement la table des chunks du serveur | 🟡 (compté au n° 15) |
| — | Banc d'essai serveur avec bots (marcher, explorer, construire, combattre) et comparaison à Paper et Vanilla | Aucun | ❌ (outil, pas une optimisation) |
| — | Profilage intégré et charges de référence suivies à chaque changement | `EPICUBE_BENCH` et le temps de la carte | 🟡 (outil) |

## Ce qui ne nous concerne pas

- La compatibilité avec Minecraft Java : palettes et formats de sauvegarde vanilla, NBT, protocole Java.
- Les packs de shaders, les cartes LabPBR, l'HDR10, les mods natifs et WebAssembly, la réalité virtuelle.
- Leurs essais non branchés : tampon de visibilité, mesh shaders, reprojection temporelle.
- Le cœur réservé au serveur dédié (machines de 6 cœurs SMT et plus).

## L'ordre conseillé, pour les PC (Windows, Mac, Linux)

1. **Le bug du monde vide** (n° 118) : quelques lignes.
2. **Fils** (n° 101 à 103) : priorités et cœurs rapides. Peu de code, à-coups en moins tout de suite.
3. **Arrêter de tout refaire à chaque image** (n° 41 à 44, 56, 60, 61, 63, 66, 68) : ciel, nuages, pluie, créatures
   hors champ, coffres, panneaux, particules, ombres.
4. **Envoi à la carte** (n° 29, 34, 20) : ceinture de transfert, envoi sur un fil, un seul appel sur Metal.
5. **Lumière gardée + maillage par tranche + bloc posé dans la même image** (n° 82, 85 à 91, 93) : le plus gros
   chantier de fond, et la base de tout le reste.
6. **Faces par orientation et eau triée** (n° 7, 26, 27).
7. **Serveur et réseau** (n° 122, 123, 128 à 131, 133, 121) : pour les parties à plusieurs.
8. **Occlusion par la carte** (n° 16 à 19).
9. **Terrain lointain** (n° 45 à 54) : le plus visible, le plus long.
10. **Le reste** : palette, mémoire, génération vectorisée, effets d'image, démarrage.

## Avancement

### 13/12, étape 1 à 4 : bug, fils, ce qui était refait à chaque image, envoi

Faits : n° 118, 101 à 103, 23, 41 à 44, 56, 61, 63, 68, 29 ; en partie : 60, 66, 34, 35 (voir les tableaux).

En chemin, deux choses qui n'étaient pas dans l'audit :

- **Le jeu plantait à la première image** depuis le passage des extensions en WebAssembly : le catalogue des
  extensions était emprunté deux fois (`extensions.rs`, `Runtime::sync`). Corrigé.
- **La mini-carte coûtait les deux tiers du temps de la scène** : le jeu réécrivait à chaque image ses 4 000 colonnes
  en texte, l'extension réencodait ses 4 096 couleurs, puis le jeu les relisait. Les trois sont maintenant gardés
  tant que la carte ne change pas (`extensions.rs`, `mods.rs`, `kit-go/client/client.go`).

Mesures (Mac Intel i9, Radeon Pro 5500M, Vulkan par MoltenVK, sous la pluie, 25 s) :

| | Avant | Après |
|---|---|---|
| Scène (processeur, par image) | 3,29 ms | 1,09 ms |
| Préparation de l'envoi | 0,58 ms | 0,31 ms |
| Carte graphique | 1,74 ms | 1,63 ms |
| Images par seconde | 120 (plafond de l'écran) | 120 |

Le fil d'envoi (n° 34, 35) a été écrit et mesuré : 120 images/s dans les deux cas, mais le 1 % des images les plus
lentes passe de 9,5 à 11,5 ms avec lui sur ce Mac. Il reste éteint par défaut (`EPICUBE_ENVOI=fil` pour l'essayer).
