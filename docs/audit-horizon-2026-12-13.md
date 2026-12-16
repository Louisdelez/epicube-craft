# Audit des optimisations : Epicube Craft face à Horizon (13 décembre 2026)

Toutes les optimisations de vitesse et de mémoire trouvées dans Horizon (réécriture de Minecraft Java en Rust,
licence LGPL : on reprend des idées, jamais du code), comparées une à une à notre code. Le code d'Horizon a été lu
en entier sur trois axes (rendu ; monde, lumière, maillage et fils ; serveur et réseau), puis chaque point a été
vérifié dans notre code, avec le fichier et la ligne.

Légende : ✅ fait · 🟡 en partie · ❌ à faire · ➖ ne nous concerne pas (raison donnée).

## En bref

- **142 points** comparés. Le 13/12, au départ : 28 faits, 21 en partie, 91 à faire. **Le 17/12 : 116 faits, 16 en
  partie, 7 pas faits, 3 qui ne nous concernent pas** (plus les sujets propres à Minecraft Java, listés à la fin).
  Chaque point en partie ou pas fait dit pourquoi : mesuré sans gain sur nos machines (n° 7, 8, 15, 17, 18, 34, 35,
  52, 54, 59, 60, 67, 113, 122, 139), contraire au pixel art net (n° 28, 71), propre à une autre carte ou un autre
  système (n° 20), ou un chantier à part (n° 73, 89, 112, 114, 115). Le tick du serveur va de 377 à 12 ms dans notre monde, et la
  boucle des créatures se partage entre plusieurs fils comme chez Horizon (n° 120).
- **Un bug trouvé en chemin** (n° 118) : un monde vide (Yomi, Takamagahara) peut tourner pour toujours.
- **Ce qui nous coûte le plus aujourd'hui** (16/12, copie de notre monde, vue de 24 chunks, mode mesure
  `EPICUBE_BENCH` avec le chrono de chaque passe de la carte) :
  1. la carte graphique, sur le terrain proche : 5,6 à 8,3 ms par image pour 1,58 million de faces, limitée par ses
     sommets et non par ses pixels (n° 7) ; l'image attend la carte ou l'écran, pas le processeur ;
  2. les extensions écrites en Go, sur le fil de l'image : la mini-carte 0,8 à 1,5 ms par image, la boussole 0,2 à
     0,4 ms ;
  3. le tick du serveur quand des milliers de créatures vivent autour du joueur (45 ms par tick à 5 000).
- **Ce qui se voyait le plus à l'écran** au départ, le terrain lointain (n° 47 à 54) et le bloc posé visible dans la
  même image (n° 93), est fait.

## A. Rendu du terrain

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 1 | Sommets de terrain de 24 octets | Fait le 13/12 (`gfx.rs`, `TVtx`) | ✅ |
| 2 | Une face de cube entière en **un seul** enregistrement de 24 octets, déployé par le shader (4 × moins que 4 sommets), gardé seulement s'il redonne les sommets à l'identique | Fait le 15/12 (`client/src/faces.rs`, `terrain_words` dans `shader.wgsl`) : deux sortes d'enregistrements, comme Horizon (faces sur la grille de 1/16 de bloc ; plantes en croix), chacun gardé seulement s'il redonne ses quatre sommets bit pour bit ; les autres faces (petites pièces de modèles) gardent leurs sommets, rangés après. Le coin du chunk et le début de ces sommets passent par le numéro d'instance. 97,7 % des faces de notre monde tiennent en un enregistrement : 44,7 Mo au lieu de 163,8 pour 349 chunks (3,7 ×), image identique au pixel. Pas sur OpenGL (sommets gardés) | ✅ |
| 3 | Un seul grand tampon pour tout le terrain | Fait le 13/12 (`terrain.rs`) | ✅ |
| 4 | Ce tampon grandit de 1,5 × (plafonné), se compacte (32 Mo par image au plus), libère ses pages sur un autre fil 4 images plus tard | Grandit de moitié, sans dépasser ce que la carte permet (13/12 ; avant, il doublait et dépassait les 256 Mo permis dès 24 chunks de vue : **tout le terrain disparaissait**). Le 15/12 : il se compacte, 32 Mo par image au plus, quand les trous laissés par les chunks partis font plus d'un huitième du tampon (les maillages qui suivent le premier trou y glissent, recopiés par la carte) ; l'ancien tampon, quand il grandit, est libéré par un autre fil. Essai : compactage forcé à chaque trou, image identique au bit près sur la terre | ✅ |
| 5 | Un tableau d'indices partagé par tous les carrés | Fait le 13/12 | ✅ |
| 6 | Un seul appel de dessin par sorte de terrain (`multi_draw_indexed_indirect`) | Fait le 13/12 | ✅ |
| 7 | **Faces rangées par orientation** (6 directions + « autres ») : les faces tournées dos à la caméra ne sont pas dessinées (≈ la moitié du terrain), ordre en Z (Morton) dans chaque plan | Fait le 13/12 : faces pleines et découpées rangées par orientation (6 + autres), tranche par tranche ; une orientation tournée dos à la caméra pour tout le chunk (ou toute la tranche, en hauteur) n'est pas envoyée. Pas d'ordre Morton. Mesuré le 16/12 avec le chrono par passe (`EPICUBE_BENCH`, « carte : terrain proche ») : 1,58 million de faces en 5,6 à 6,5 ms, et presque autant à un quart des pixels (6,0 ms). Le terrain est donc limité par ses sommets, pas par ses pixels. Or chaque face est un seul enregistrement de 20 octets dont le shader tire les quatre coins (comme les 24 octets d'Horizon) : l'ordre Morton, qui sert la mémoire cache des sommets et des pixels, n'a plus rien à ranger | 🟡 |
| 8 | Paquets de 64 carrés (« meshlets ») avec leur petite boîte, pour un tri plus fin | Pas fait (14/12) : dépend du n° 2 ; nos tranches de 16 × 16 × 16 sont déjà écartées une à une par la carte (n° 17). Chez Horizon, ces paquets ne servent qu'avec les « mesh shaders », que wgpu 22 n'offre ni sur Metal ni par MoltenVK | ❌ |
| 9 | Passe des blocs pleins sans `discard` (garde le test de profondeur anticipé, surtout sur les puces Apple) | `fs_solid` pour toutes les cartes | ✅ |
| 10 | Feuilles : faces intérieures retirées, ou feuilles intérieures rendues pleines (plusieurs modes) | Fait le 13/12 : sans « feuilles découpées », le feuillage est plein et les faces entre deux feuilles, de toutes espèces, ne sont pas faites. Avec elles, les faces entre deux feuilles de même espèce étaient déjà retirées (le mode « creux » d'Horizon). Le 16/12 : Paramètres > Performances > « Faces » propose aussi ses deux autres modes : « toutes » (le défaut d'Horizon, le feuillage « fancy » de Minecraft) et « cachées » (la couronne vue du dehors reste la même). Mesuré dans notre monde, vue de 24 chunks : 3,15 millions de triangles de terrain en creux, 3,23 en cachées, 3,38 avec toutes ; « creux » reste notre défaut. Les modes « pleins » d'Horizon (Solid), qui dessinent les feuilles intérieures sans transparence, ne retirent aucun sommet, et nos images sont limitées par les sommets | ✅ |
| 11 | Glace opaque en option (moins de translucide) | Déjà le cas : notre glace est un bloc plein et opaque, dessinée avec les blocs pleins (vérifié le 13/12) | ✅ |
| 12 | Grottes invisibles : recherche des tranches visibles de proche en proche | Fait le 12/12 | ✅ |
| 13 | Cette recherche tourne **sur un fil à part**, sur des tableaux denses ; l'image n'attend jamais | Fait le 13/12 : tableaux denses (une case par chunk) ; refaite sur un fil à part quand des maillages arrivent (l'image garde la précédente), tout de suite seulement quand la caméra change de tranche. À 24 chunks de vue : 17,5 ms → 0,03 ms par image | ✅ |
| 14 | Champ de vision testé par tranche | Fait | ✅ |
| 15 | Colonnes rangées en tableau dense (une colonne hors champ rejette ses 24 tranches d'un coup), tri par seaux | En partie : un chunk hors champ écarte toutes ses tranches d'un coup (test du chunk, puis des tranches) ; table de hachage et tri comparatif gardés : 0,15 ms par image à 24 chunks de vue, le gain possible est faible | 🟡 |
| 16 | **Profondeur inversée** (Z inversé) : meilleure précision au loin, nécessaire au n° 17 | Fait le 13/12 : profondeur inversée (1 tout près, 0 au loin), plan lointain repoussé à 4 096 blocs | ✅ |
| 17 | **Occlusion par la carte graphique** en deux passes (pyramide de profondeur Hi-Z) : ce qui est caché derrière une colline n'est pas dessiné ; + 8 à 48 % d'images à 32 chunks sur un Mac M4 Pro | Écrite le 13/12 (`occlusion.wgsl`) : pyramide de profondeur après le terrain, appels retirés par la carte à l'image suivante, boîtes grossies du chemin de la caméra ; une passe, pas deux. Allumée au-delà de 320 chunks visibles. Sur Mac Intel (Radeon Pro 5500M), pas de gain mesuré : la pyramide coûte ≈ 0,35 ms (la carte relit la profondeur au milieu de l'image) | 🟡 |
| 18 | Tri des tranches **entièrement par la carte** (calcul + `multi_draw_indexed_indirect_count`) | Pas fait (14/12) : mesuré, le tri des tranches et le choix des visibles coûtent 0,05 ms de processeur par image (107 chunks dessinés), l'occlusion est déjà faite par la carte (n° 17) : le gain serait sous 0,1 ms ici ; utile à très grande distance | ❌ |
| 19 | Réglage automatique du n° 18 : essayé, gardé seulement s'il fait gagner | Fait le 15/12 pour l'occlusion (n° 17), qui joue ici le rôle du n° 18 : au-delà de 320 chunks visibles, 90 images avec, 90 sans, et elle n'est gardée que si le temps de travail moyen d'une image gagne au moins 3 % ; l'essai est refait chaque minute. Sur notre Mac (24 chunks de vue) : 16,37 ms avec, 16,40 sans, éteinte | ✅ |
| 20 | Quand la carte ne sait pas enchaîner les appels (Metal), un petit calcul recopie tous les indices et dessine **en un seul appel** (− 0,5 à 1,3 ms de processeur sur Mac) | Pas fait (14/12) : sur Mac, le jeu prend Vulkan (MoltenVK), qui enchaîne les appels en un seul ; Metal n'est pris que sur demande (EPICUBE_BACKEND=metal), où les appels un par un coûtent 0,16 ms par image (107 chunks) | ❌ |
| 21 | Validation des appels indirects de wgpu coupée en version publiée (un dixième du rendu sur Metal) | Cette validation n'existe pas encore dans notre wgpu 22 | ➖ |
| 22 | Fondu d'apparition des chunks sans données en plus | Fait (grille des fondus) | ✅ |
| 23 | **Ciel dessiné après le terrain**, au plan lointain : la carte saute tous les pixels de ciel cachés | Fait le 13/12 : ciel dessiné après tout l'opaque, au plan le plus lointain (`vs_sky`) | ✅ |
| 24 | Peu de valeurs passées du shader de sommets au shader de pixels (5 emplacements ; 12 coûtaient 2 × plus) | Fait le 15/12 : les valeurs regroupées, au rendu identique : le terrain proche passe de 8 emplacements à 6 (la marque de la surface avec la lumière, la distance avec la place au centre du pixel), le terrain lointain de 8 à 5 (la distance avec la place dans la tuile ; tuile, marques, fondu et coin dans un seul mot de quatre entiers) | ✅ |
| 25 | Pipelines créés une seule fois | Fait (`gfx.rs:1295`) | ✅ |

## B. Transparence (eau, verre)

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 26 | Les carrés translucides de chaque tranche **retriés quand la caméra bouge** (indices seulement, tri par base, centres compacts, seulement au changement de point de vue) | Fait le 13/12 : les carrés translucides des chunks à moins de 48 blocs ont leurs indices à part, rangés du plus loin au plus proche quand la caméra change de case | ✅ |
| 27 | Surfaces d'eau planes jamais retriées (0 octet de centres) | Fait le 13/12 : un chunk dont tous les carrés translucides sont à plat dans un même plan n'est jamais rangé. Le 16/12, il ne garde plus qu'un centre, qui dit son plan (12 octets au lieu de 12 par carré) ; un bloc changé qui le rend inégal le fait refaire en entier (`gfx.rs`, `kept_centers`). Image identique | ✅ |
| 28 | Transparence indépendante de l'ordre (« OIT » à ondelettes, celle de Minecraft 26.3) | Pas fait (14/12) : nos blocs translucides sont triés (indices retriés quand la caméra bouge) ; l'OIT changerait l'aspect de l'eau, des vitres et des nuages, un chantier de rendu à part plutôt qu'un gain de vitesse | ❌ |

## C. Envoi à la carte graphique

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 29 | Ceinture de transfert réutilisée pour les envois de chaque image | Fait le 13/12 : ceinture de transfert pour tous les envois de l'image | ✅ |
| 30 | Budget d'envoi des maillages = un quart du temps d'image (0,25 à 2 ms, 6 ms à l'arrivée dans un monde) | Fait le 13/12 : un quart du temps de l'image (entre 0,25 et 2 ms), 6 ms quand plus de 64 chunks attendent | ✅ |
| 31 | Les plus proches envoyés d'abord | Fait | ✅ |
| 32 | Retrait en une passe de centaines de chunks (téléportation) | Fait le 15/12 : le serveur envoie en un message tous les chunks oubliés d'un tick (`UnloadMany`) ; le client les retire en une passe (une seule recherche dans la file du maillage au lieu d'une par chunk) et les confie ensemble au fil de libération (n° 83). Essai : téléportation à 3 000 blocs et retour, terrain revenu intact | ✅ |
| 33 | Mémoire vidéo pleine : les effets facultatifs sautent au lieu de planter | Fait le 13/12 : si la mémoire de la carte manque en refaisant les images de la scène, les effets lourds (halo, rayons, nuages en volume, eau profonde) sont coupés au lieu de planter | ✅ |
| 34 | **Envoi (`submit`) sur un fil à part** | Écrit le 13/12 (fil d'envoi), mais éteint par défaut : sur Mac Intel, 1 % des images les plus lentes de 9,5 à 11,5 ms ; à mesurer sous Windows et Linux (`EPICUBE_ENVOI=fil`) | 🟡 |
| 35 | Fin d'encodage hors du fil de rendu | Écrit le 13/12 avec le n° 34 (même fil), éteint par défaut pour la même raison | 🟡 |
| 36 | Temps de la carte lu quelques images plus tard, sans attendre | Fait le 13/12 | ✅ |

## D. Textures

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 37 | Textures en couches (tableau de textures) | Fait (8 couches de 2048²) | ✅ |
| 38 | Budget de mémoire vidéo pour les textures (256 Mo, moins sur les petites machines) ; packs haute définition réduits automatiquement | En partie le 13/12 : sur une puce graphique intégrée, l'atlas double du 128 × 128 n'est pas créé (≈ 700 Mo évités ; `EPICUBE_HD=oui` le force) ; Le 16/12, le budget est chiffré (`gfx::atlas_budget`) : 256 Mo sur une puce intégrée, comme Horizon, 1 Go sur une carte à elle ; l'atlas ordinaire en prend ≈ 180 Mo, le double ≈ 720 Mo, créé seulement s'il tient. Un pack plus fin que le 128 (256, 512… jusqu'à 4096) n'est plus refusé : il est réduit au 128 à sa lecture, chaque pixel pesé par son opacité (`assets::reduce`, test `un_pack_trop_fin_se_reduit_au_128`) | ✅ |
| 39 | Mipmaps qui gardent la couverture des feuilles et grilles au loin, moyennes en lumière linéaire | Fait le 13/12 : dans les tuiles découpées (feuilles, grilles, plantes), chaque niveau réduit garde la part de pixels opaques du niveau 0 ; moyennes faites en lumière linéaire | ✅ |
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
| 45 | Distance de vue jusqu'à 128 chunks (protocole : 127) | Le 14/12 : la distance de vue va jusqu'à 128 chunks (réglage, menu et serveur), le terrain lointain jusqu'au monde entier (4 194 304 chunks, chaque cran du réglage double la portée ; 64 par défaut, comme le préréglage Qualité d'Horizon). Nos chunks proches pèsent depuis le 15/12 24 octets par face, comme Horizon (n° 2), ≈ 180 Ko de carte chacun (570 avant) : le plafond de 1,5 Go (768 Mo sur puce intégrée) en tient environ 8 500, une vue d'une cinquantaine de chunks ; au-delà, le terrain lointain prend la place des chunks en trop. Le 14/12, la génération du serveur ne suivait pas (2 800 chunks en 2 min, 2,6 ticks/s) ; le 16/12, avec les chunks lus et générés hors du fil du jeu (n° 120), une téléportation dans une zone neuve avec une vue de 32 chunks : les 3 209 chunks sont là en moins de 30 s, le serveur tenant 7 à 10 ticks/s avec 4 700 créatures, sur un Mac chargé à plus de 40 | ✅ |
| 46 | « Anneau lointain » côté serveur : chunks déjà sauvés envoyés au-delà de la vue, jamais simulés | Fait le 15/12 (protocole 54, `ServerMsg::FarChunk`) : le serveur envoie, au-delà de la vue et jusqu'à 64 chunks, les chunks qu'il a sauvés (ceux que le monde a changés), lus tels quels du disque ou de la mémoire, jamais chargés ni simulés, les plus proches d'abord, 4 par tick quand les vrais chunks ne pressent pas ; de nouveau quand ils changent ou sortent de la vue. Le client les résume sur ses fils ; ils passent avant la graine dans les tuiles fines, qui sont refaites (`lointain.rs`, `Far::edited`). Le résumé garde aussi tout ce qui dépasse du sol le plus bas du chunk (une tour bâtie entière, pas seulement ses 48 blocs du haut). Vérifié en jeu : une tour d'or de 190 blocs bâtie à 300 blocs se voit avec une vue de 8 chunks ; tests `l_anneau_lointain_envoie_les_chunks_sauves`, `an_edited_chunk_remakes_its_tiles` | ✅ |
| 47 | **Terrain lointain** : tuiles simplifiées par niveaux (de 64 chunks au monde entier, 22 niveaux) | Fait le 14/12, comme Horizon (`lointain.rs`) : tuiles de 16 × 16 cases, 23 niveaux (une case de 1 à 4 194 304 blocs), arbre de quatre ; une tuile se coupe sous 8 fois sa taille (10 si elle l'était déjà), au-delà de 16 384 blocs sous 3 fois ; le monde entier tient en ≈ 8 000 tuiles | ✅ |
| 48 | Tuiles en colonnes de matériaux, faces fusionnées, texture répétée | Fait le 14/12 : chaque case est une pile de blocs (matière, bas, haut) ; jusqu'au niveau 2 elle vient des vrais chunks générés (la matière la plus présente, les troncs gardés sous les cimes), au-delà du relief, du sol des pays et d'arbres approchés ; faces visibles fusionnées, la texture du bloc répétée bloc par bloc (tournée comme de près), bordure d'herbe teintée, eau plus sombre selon sa profondeur ; à partir du niveau 6 (cases de 64 blocs), la surface seule, comme Horizon | ✅ |
| 49 | Pas de va-et-vient (hystérésis), plus de détail au zoom | Fait : les seuils d'Horizon (8 → 10 pour une tuile déjà coupée ; 20/19 au-delà de 16 384 blocs) | ✅ |
| 50 | Fondu croisé tramé, l'ancienne tuile gardée jusqu'à la nouvelle complète (jamais de trou) | Fait le 15/12 : une tuile qui apparaît se fond en 0,6 s, chunk par chunk, en trame 4 × 4 fixée au terrain (`far_faded`), un cheveu devant celles qu'elle remplace, qui restent entières dessous jusqu'au bout ; une tuile refaite des vrais chunks apparaît sur l'ancienne ; une tuile que rien ne remplace s'efface de même. Les vrais chunks aussi : ils apparaissent en trame sur le terrain lointain, qui reste dessous jusqu'à ce qu'ils soient entiers, et s'effacent de même quand ils sortent de la vue (sans terrain lointain, le fondu depuis le brouillard de Minecraft reste) | ✅ |
| 51 | Tuiles gardées en mémoire (512 Mo) et sur disque pour le retour | Fait le 15/12 : jusqu'à 6 000 tuiles gardées dans la carte graphique (place qui double au besoin, jusqu'à 12 millions de quads, 240 Mo ; 4 millions sur puce intégrée) ; et, comme Horizon, les résumés des chunks générés pour le terrain lointain gardés sur disque (`client/src/lointain_disque.rs`, `saves/.lointain`, un fichier par région de 32 × 32 chunks, vidé si la génération change) : un monde rouvert a son terrain lointain complet en 6,7 s au lieu de 24 (38 Mo pour notre monde, 8 graines gardées au plus) | ✅ |
| 52 | Fils d'échantillonnage et de maillage équilibrés ; un seul fil pendant l'arrivée dans le monde (les chunks proches arrivent 104 s plus tôt) ; 3 ms par image au plus | En partie : jusqu'à trois fils derrière le jeu, les tuiles les plus proches d'abord, douze envoyées par image au plus ; le travail lointain passe après le maillage et la génération dans la réserve commune (n° 100). Essayé le 16/12 : un seul fil au lointain tant que des chunks proches attendent. Mesuré trois fois en alternance, avec une vue de 24 chunks (`EPICUBE_DEMARRAGE`, « tous maillés ») : de « cent chunks » à « tous maillés », 13 à 14 s sans la limite, 14 à 16 s avec. Sans gain, elle n'est pas gardée | 🟡 |
| 53 | Détail « réduit » : un quart des carrés (− 2 à 4 ms sur puce intégrée) | Fait le 13/12 : sur une puce graphique intégrée, les tuiles lointaines se coupent deux fois plus près (un quart des carrés) | ✅ |
| 54 | Les tuiles lointaines dans le même tampon, la même passe et la même occlusion que le terrain | En partie le 14/12 : toutes les tuiles dans un seul tampon (un pour l'eau), lues par le shader (20 octets et 4 sommets par quad, plus d'instance par quad), dessinées en un appel indirect ; écartées hors du champ de la caméra, et dans chaque tuile, les directions tournées à l'opposé de la caméra ne sont pas envoyées (quads rangés par direction, comme Horizon) : 1,3 million de quads dessinés sur 4,3 pour le monde entier ; pas d'occlusion par la carte. Mesuré le 16/12 (chrono par passe) : le lointain prend 1,4 ms à pleine taille et 0,5 ms à un quart des pixels. Presque tout son coût vient donc des pixels qu'on voit vraiment. Ceux cachés par le terrain proche, dessiné avant lui, sont déjà écartés par le test de profondeur avant d'être coloriés, si bien que l'occlusion ne gagnerait qu'une partie des 0,5 ms des sommets | 🟡 |

## G. Créatures et entités de bloc

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 55 | Distance d'affichage par créature (réglage « distance des entités ») | Fait (`lib.rs:8182`) | ✅ |
| 56 | **Champ de vision** pour créatures et entités de bloc : ce qui est derrière soi n'est pas construit | Fait le 13/12 : champ de vision (boule englobante) pour créatures, joueurs, objets au sol, orbes, projectiles, entités de bloc ; marge de 6 blocs avec les ombres du soleil | ✅ |
| 57 | Occlusion des créatures sur un fil (192 cochons derrière un mur : 229 → 325 images/s) | Fait le 14/12 : une créature dans une tranche que la recherche des grottes (sur son fil) n'a pas vue n'est pas construite ; celle qui luit à travers les murs l'est toujours | ✅ |
| 58 | **Créatures posées par la carte graphique** : le modèle envoyé une fois, seules les matrices par image (le processeur envoyait ≈ 280 sommets par créature et par image) | Fait le 14/12 : chaque boîte d'une créature, d'un joueur ou d'un objet porté part en un seul enregistrement de 152 octets (centre, trois demi-axes, rectangles de l'atlas), déployé en 36 sommets par `vs_box`, au lieu de 36 sommets (1 152 octets) écrits par le processeur ; toutes en un appel, ombres comprises. 196 cerfs : 1,69 → 0,90 ms de processeur par image | ✅ |
| 59 | Modèles préparés et instanciés (objets, copies identiques en un appel) | En partie : les boîtes de tous les modèles (créatures, joueurs, objets tenus) sont instanciées et dessinées en un seul appel ; le modèle n'est pas gardé tout fait sur la carte (chaque boîte repart à chaque image, 7,5 × plus petite). Mesuré le 16/12 (`EPICUBE_BENCH`, étapes fines ; copie de notre monde, 5 000 créatures, vue de 24 chunks) : construire toutes les créatures visibles prend 0,3 à 0,4 ms par image. Le garder sur la carte gagnerait au plus cela, alors que l'image attend la carte graphique ou l'écran (`nextDrawable`) | 🟡 |
| 60 | Coffres fermés, pots, cloches, bannières, statues immobiles gardés en tampons par tranche ; la caméra qui bouge ne renvoie rien | Panneaux et étagères gardés d'une image à l'autre côté processeur (refaits seulement si le bloc, l'objet, la lumière ou le côté vu changent) ; pas encore en tampons par tranche sur la carte. Mesuré le 16/12 (`EPICUBE_BENCH`, étape « blocs animes ») : 0,4 à 0,6 ms par image pour tous les blocs animés, les panneaux, les objets posés et ceux au sol. C'est le gain possible au mieux, alors que l'image attend la carte graphique | 🟡 |
| 61 | Texte des panneaux gardé tant qu'il ne change pas | Fait le 13/12 : le texte des panneaux gardé tant qu'il, sa lumière et la face vue ne changent pas | ✅ |
| 62 | Créatures regroupées par matériau dans un seul flux | Un seul flux | ✅ |

## H. Particules

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 63 | Plafond de 16 384 particules | Fait le 13/12 : 16 384 au plus, les plus anciennes partent | ✅ |
| 64 | Mise à jour sur plusieurs fils quand elles sont nombreuses | Fait le 13/12 : au-delà de 4 096 particules, leur mouvement se calcule sur plusieurs fils | ✅ |
| 65 | Petit cache de lumière par bloc | Fait le 13/12 : la lumière de la dernière case lue est gardée pendant la construction des particules | ✅ |
| 66 | Champ de vision (et, en option, occlusion et particules de moins d'un demi-pixel) | Champ de vision fait le 13/12 ; le 15/12, une particule de moins d'un demi-pixel à l'écran n'est plus construite, ni celle d'une grotte que la caméra ne peut pas voir (la recherche des grottes de l'image d'avant, comme les créatures du n° 57). Toujours actifs, sans option : ils ne retirent que ce qui ne se verrait pas | ✅ |
| 67 | Particules sans état calculées par la carte | En partie le 14/12 : chaque particule part vers la carte en une instance de 64 octets que le shader déploie (`vs_quad`, avec son ombre), au lieu de 6 sommets (192 octets) construits par le processeur ; l'image est identique. Leur mouvement reste calculé par le processeur (sur plusieurs fils au-delà de 4 096) : leur aspect suit leur âge (flammes, fumées, teintes), pas encore porté dans le shader. Mesuré le 16/12 (`EPICUBE_BENCH`, étapes « particules ») : quelques microsecondes par image en jeu ordinaire | 🟡 |

## I. Ombres, image, effets

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 68 | **Ombres gardées** tant que le soleil, la vue et la scène ne changent pas | Fait le 13/12 : le terrain de la carte des ombres gardé tant que le soleil (par pas d'un quart de degré), la place de la caméra et le terrain ne changent pas ; créatures ajoutées par-dessus | ✅ |
| 69 | Échelle de résolution | Fait (de 25 à 100 %) | ✅ |
| 70 | Résolution dynamique (vise un nombre d'images, par pas de 5 %) | Fait le 13/12 : « Résolution : dynamique » ; chaque seconde, la scène perd 5 % de résolution (jusqu'à la moitié) si le travail d'une image dépasse 95 % du temps visé, et les reprend sous 70 % | ✅ |
| 71 | Anticrénelage temporel (TAA), FXAA, mise à l'échelle 1,5 à 3 × | FXAA en option (13/12, Textures > effets, non par défaut pour garder le pixel art net). La mise à l'échelle existe : la scène se calcule à une part de la résolution de la fenêtre (réglage de 0,25 à 1, soit jusqu'à 4 ×, et résolution dynamique du n° 70), puis le jeu l'agrandit sous l'interface restée nette. Pas de TAA : il mélange les images successives et adoucit les pixels des textures, à l'opposé du pixel art net du jeu | 🟡 |
| 72 | Anticrénelage MSAA 4 × du terrain seul | Fait le 14/12, en option (Réglages, « Arêtes lissées (MSAA 4×) », sur ordinateur) : toute la scène (terrain, créatures, ciel, nuages, eau, lueurs) à quatre échantillons, ramenée à un à la fin de chaque passe ; la profondeur suit (l'échantillon le plus proche) pour la pyramide d'occlusion, l'eau profonde, les effets et les contours. Les textures sont lues au centroïde (sans déborder sur la voisine de l'atlas) avec la taille du pixel prise au centre : les blocs restent nets, seules les arêtes s'adoucissent. Coût mesuré : 3,0 → 3,8 ms de carte par image (1280 × 720, Radeon Pro 5500M). Plus que le terrain seul : sinon un liseré clair bordait les blocs devant l'eau | ✅ |
| 73 | Génération d'images intercalées (portage de FSR 3.1), en option | Pas fait (14/12) : un portage de FSR 3.1 (flux optique, interpolation, cadence des images) dépasse de loin le reste ; sans intérêt tant que le jeu tient le plafond de l'écran (120 i/s mesurées) | ❌ |
| 74 | Flou des menus réduit sur les cartes logicielles | Pas de cible logicielle pour nous | ➖ |

## J. Rythme des images

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 75 | 2 images d'avance au plus avec la synchro verticale | Fait (`gfx.rs:1067`) | ✅ |
| 76 | Limiteur « efficace » : dort toute l'attente, images calées sur une grille fixe | Fait le 15/12 : réglage « Rythme » (Performances) : efficace par défaut, comme Horizon (on dort toute l'attente ; les images tombent sur une grille fixe, un réveil en retard ne décale pas la suivante, une image trop longue prend la case suivante de la grille) ; « précis » garde celui de Minecraft (on dort, puis on attend activement les 300 dernières µs) | ✅ |
| 77 | Mode batterie : 60 images/s (30 dans les menus), moitié des fils | Fait le 15/12 : réglage « Batterie » (Performances) : 60 images/s en partie au premier plan, 30 dans les menus ou au second plan (seulement une baisse de la limite choisie), et la moitié des fils de la réserve au travail (`shared::fils::batterie`) ; en plus, 10 images/s caché, 30 puis 10 sans rien toucher | ✅ |
| 78 | Mesure de l'énergie sur un fil à part, une fois par seconde | Ne nous concerne pas : le jeu ne mesure pas l'énergie consommée | ➖ |

## K. Rangement du monde

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 79 | **Palette par tranche** : 0 bit (une seule sorte de bloc) à 4, puis 5 à 8 bits, puis 16 bits | Fait le 15/12 (`tranches.rs`) : une tranche uniforme garde une valeur ; une tranche de 256 sortes au plus se garde en palette, 1, 2, 4 ou 8 bits par case, quand c'est plus petit que la tranche pleine (blocs sur 16 bits, métadonnées sur 8) ; écrire dans une tranche la déplie, `compact` (après la génération, à l'arrivée, à la sauvegarde) la remet en palette. Un chunk généré : 23 Ko au lieu de 90 (3,9 fois moins), génération et maillage aussi rapides (essais `en_palette`, et tous les essais du jeu) | ✅ |
| 80 | Tranches partagées en copie sur écriture (`Arc` par tranche) : les fils de maillage lisent pendant que le jeu modifie | Fait le 15/12 (`tranches.rs`) : chaque tranche pleine ou en palette est un `Arc` ; les copies d'un chunk (le jeu, les fils de maillage) se les partagent, et poser un bloc pendant un maillage ne recopie que sa tranche, plus tout le chunk (essai `copie_sur_ecriture`) | ✅ |
| 81 | Une seule copie de chaque sorte de tranche uniforme | Fait (tranche uniforme = une valeur) | ✅ |
| 82 | **Lumière gardée par tranche**, dans la forme la plus petite (1 octet si uniforme, jusqu'à 4 Ko) | Fait le 15/12 (`client/src/lumiere.rs`) : chaque chunk garde sa lumière tranche par tranche, un octet pour une tranche uniforme (l'air en plein jour, la roche dans le noir), 4 Ko sinon ; une tranche changée par un bloc se déplie. 15,9 Ko par chunk en moyenne au lieu de 98 (6 fois moins ; à 128 chunks de vue, de l'ordre de 0,8 Go au lieu de 5) ; image identique au pixel près | ✅ |
| 83 | Beaucoup de chunks libérés d'un coup sur un fil à part (sinon 15 à 20 ms d'à-coup) | Fait le 13/12 : chunks et lumières quittés (un à un, ou tous au changement de monde) libérés par un fil à part | ✅ |
| 84 | En solo, le serveur et la fenêtre partagent les mêmes tranches en mémoire | Fait : depuis le 14/12, la fenêtre se fait connaître du serveur local par un jeton tiré au lancement, et ses chunks passent par la mémoire au lieu d'être encodés, compressés, envoyés et décodés ; depuis le 15/12 (tranches partagées en copie sur écriture, n° 80), le chunk remis est une copie qui partage les tranches du serveur : une seule mémoire pour les deux, recopiée tranche par tranche seulement quand l'un écrit (test `le_solo_partage_les_tranches`) | ✅ |

## L. Lumière

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 85 | **Lumière calculée une fois, gardée, et mise à jour par modification** (rallumage incrémental, comme Minecraft) | Fait le 13/12 (`relight.rs`) : un bloc changé éteint puis rallume seulement ce qu'il touche, comme Minecraft ; les maillages suivants reprennent la lumière gardée (essai : même résultat que le calcul de zéro) | ✅ |
| 86 | Petites modifications (≤ 4 096 blocs) rallumées dans la même image | Fait le 13/12 : rallumées sur le fil de l'image, à l'arrivée du bloc | ✅ |
| 87 | Seules les tranches dont la lumière a vraiment changé sont remaillées (27 classes par tranche) | Fait le 13/12 : seules les tranches dont une case a vraiment changé de lumière (et leurs voisines au bord) sont remaillées | ✅ |
| 88 | Remplissage par seaux de niveau (14 seaux), 2 octets par case, seulement jusqu'à la plus haute tranche non vide | Fait le 15/12 : remplissage par seaux de niveau (chaque case propagée une fois) ; au-dessus de la plus haute couche non vide, le plein jour est rempli d'un coup et rien n'y est cherché ; l'opacité et « peut éclairer » se lisent dans une table au lieu des grandes fonctions. Maillage d'un chunk qui arrive (lumière comprise) : de 15,6 à 6,6 ms, identique au bit près (empreinte de 50 chunks). Deux tableaux d'un octet plutôt qu'un de deux : même place | ✅ |
| 89 | Lumière sauvée ou reçue utilisée telle quelle, sans recalcul | La lumière gardée sert aux remaillages (réglages, pays, bloc) sans recalcul ; elle n'est ni sauvée ni reçue du serveur. Mesuré le 16/12 : la calculer coûte 1,5 ms des 4,9 ms du premier maillage d'un chunk, sur un fil de maillage ; la recevoir demanderait au serveur de la calculer et de la garder (il ne la calcule aujourd'hui qu'à la demande, autour d'un point) et ajouterait ≈ 16 Ko par chunk envoyé | 🟡 |

## M. Maillage

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 90 | **Une tâche = une tranche de 16³** | Fait le 13/12 pour les blocs changés : seules leurs tranches de 16³ sont remaillées et remplacées sur la carte (le reste est recopié d'une place à l'autre par la carte) ; un chunk qui arrive est maillé en entier, d'un seul tenant. Le 16/12, les couches d'air au-dessus du plus haut bloc des neuf chunks ne sont plus recopiées ni lues (chacune des 16 tranches d'air coûtait 0,12 ms) : un chunk maillé avec sa lumière gardée passe de 5,2 à 3,5 ms, avec sa lumière calculée de 5,9 à 4,9 ms, résultat identique octet par octet (`sauter_les_tranches_cachees_ne_change_rien`). Mesuré (`vitesse_d_une_tranche`) : ses 24 tranches maillées une à une coûtent 3,9 ms au total, plus que le chunk entier ; trois fils maillent déjà trois chunks à la fois, découper celui qui arrive ralentirait l'ensemble | ✅ |
| 91 | Tranche vide : rien ; tranche pleine entourée de pleines : rien ; eau entourée d'eau : rien | Fait le 15/12 : une tranche toute d'air, pleine et entourée de plein, ou toute d'eau et entourée d'eau, est sautée en entier, au maillage identique (essai `sauter_les_tranches_cachees_ne_change_rien`, terres, mers et une mer toute d'eau) ; le bloc plein entouré de pleins ne montre rien (13/12). Gain faible ici (1 à 3 %) : la lumière coûtait plus que les tranches | ✅ |
| 92 | Mémoire de maillage réutilisée, bord de 2 blocs, voisins par simple décalage | Fait | ✅ |
| 93 | **Bloc posé ou cassé visible dans la même image** : jusqu'à 8 tranches maillées tout de suite dans le fil de rendu | Fait le 13/12 : les tranches touchées sont maillées sur le fil de l'image dans l'image où le bloc arrive du serveur. Le 15/12, un bloc cassé disparaît dans l'image même où le coup part, sans attendre le serveur (comme Minecraft) : le serveur renvoie toujours l'état de la case, qui rend le bloc si le coup est refusé (mode, protection, mod) ; sans réponse en 3 s, le client le remet. Le 16/12, un cube simple posé (pierre, terre, planches, verre… : plein, opaque, posé tel quel et sans usage au clic droit, `blocks::plain_cube`) apparaît aussi dans l'image même, comme dans Minecraft ; le serveur renvoie l'état de la case après chaque clic droit, qui le retire s'il refuse. Un test pose chacun de ces cubes sur le vrai serveur, sous quatre regards et deux faces, et vérifie qu'il le pose exactement comme le client l'a prédit (`les_cubes_simples_se_posent_comme_le_client_le_predit`). Un renvoi identique à ce qui est montré ne refait plus de maillage. Les blocs tournés, rangés par axe ou liés à leurs voisins attendent la réponse du serveur, qui les traite dès qu'elle arrive, hors du tick | ✅ |
| 94 | Tranches proches maillées tout de suite, dans un budget de 2 ms par image | Fait le 13/12 : 2 ms au plus par image, les plus proches d'abord ; au-delà de trois chunks, aux fils | ✅ |
| 95 | Le plus proche d'abord | Fait (`lib.rs:6467`) | ✅ |
| 96 | Tâches en attente annulées quand elles sont périmées ; seules les plus proches sont confiées aux fils | Fait le 13/12 : les travaux en file d'un chunk déchargé (ou d'un monde quitté) sont retirés avant qu'un fil ne les prenne | ✅ |
| 97 | Chunks à refaire hors de portée mis de côté jusqu'au retour du joueur | Fait le 13/12 : un chunk à refaire au-delà de la vue attend le retour du joueur | ✅ |
| 98 | Résultats repris sans canal qui peut faire attendre 10 à 30 ms | Vérifié le 13/12 : le canal `mpsc` de Rust est sans verrou depuis 1.67 ; `try_recv` ne fait jamais attendre | ✅ |
| 99 | Table d'un octet par sorte de bloc (30 Ko, tient dans le cache du processeur) | Vérifié le 15/12 : `blocks::fast` lit une fois, pour chaque sorte de bloc du jeu, sa forme et un octet (plein opaque, peut luire, opacité), au lieu de grands `match` ; le maillage et la lumière les lisent (n° 88, `light_table`). Les blocs des mods, qui vont et viennent, se lisent à chaque fois | ✅ |

## N. Fils et cœurs

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 100 | **Une seule réserve de fils** pour génération, lumière, maillage, sauvegarde, avec trois urgences (urgent, proche, lointain) ; le lointain ne prend jamais tous les fils | Fait le 14/12 : une seule réserve de fils (`shared::fils::confier`) pour la génération, le maillage, le terrain lointain et l'écriture des sauvegardes, avec trois urgences (urgent : maillage ; proche : génération et écriture ; lointain : terrain lointain, qui laisse toujours un fil libre) ; avant, 17 fils propres sur un processeur de 16 | ✅ |
| 101 | **Pas de fils de travail sur les cœurs d'efficacité** des puces Apple (pire image 20 → 7 ms sur un M4) ; cœurs rapides détectés aussi sous Linux | Fait le 13/12 (`shared/src/fils.rs`) : cœurs rapides seulement sous macOS (puces Apple) et Linux (Intel hybride, big.LITTLE) ; sous Windows, le planificateur range les fils de basse priorité | ✅ |
| 102 | **Fil de rendu et fil serveur en priorité haute** (macOS : QoS interactive ; Windows : au-dessus de la normale) : une image qui perd son cœur attendait 10 à 200 ms | Fait le 13/12 : fil de l'image et fil du serveur en priorité haute (macOS : QoS interactive ; Windows : au-dessus de la normale ; Linux : impossible sans droits) | ✅ |
| 103 | Fils d'aide en priorité basse (génération, maillage, écriture) | Fait le 13/12 : génération, maillage, écriture en priorité basse (macOS : QoS « initiée par l'utilisateur », qui reste sur les cœurs rapides) | ✅ |
| 104 | Fils d'aide du tick prêtés aux images quand le tick n'en a pas besoin | Fait le 14/12 : en solo, le serveur et la fenêtre partagent la même réserve : les fils que la génération n'occupe pas maillent, et inversement | ✅ |

## O. Mémoire

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 105 | mimalloc | Fait | ✅ |
| 106 | Réglages de mimalloc : pages rendues tout de suite, mémoire engagée à la demande (− 500 Mo inactif, même vitesse) | Fait le 13/12 : mimalloc rend la mémoire libérée tout de suite et ne l'engage qu'à l'usage (jeu et serveur) ; gain pas encore mesuré | ✅ |
| 107 | Chaque fil rend sa mémoire libre après 5 s d'inactivité | Fait le 15/12 : chaque fil de la réserve (génération, maillage, terrain lointain, écriture) qui a travaillé puis reste 5 s sans travail rend la mémoire libre qu'il garde (`mi_collect` de son seul tas, `shared::memoire::rendre_fil`) ; en plus de la mémoire rendue tout de suite (n° 106) et de toute la mémoire libre rendue au retour au menu | ✅ |
| 108 | Plafond de mémoire, comme `-Xmx` | Fait le 13/12 : `EPICUBE_MEMOIRE_MAX` (en Mo) plafonne la mémoire du jeu ou du serveur | ✅ |
| 109 | Recensement de la mémoire par partie du jeu | Fait le 13/12 : une ligne de F3 donne la mémoire du monde, de la lumière, du terrain et du terrain lointain dans la carte (`EPICUBE_F3=1` ouvre F3 au lancement) | ✅ |

## P. Génération du monde

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 110 | Réserve de fils permanente | Fait le 12/12 | ✅ |
| 111 | Densité aux coins de cellules puis interpolée ; caches par colonne | Fait (`chikei.rs:262`) | ✅ |
| 112 | Interpolation vectorisée, 4 colonnes côte à côte (SIMD) | Pas fait (14/12) : l'interpolation reste colonne par colonne. La génération a pourtant gagné 53 % autrement (45 → 21 ms par chunk sur notre Mac, test `chrono_generation`) : amas de roche et filons sans table hachée ni tri (grille de bits), caches de la génération au hachage rapide, voir n° 114 ; le monde produit est identique (test `empreinte_generation`). Profil du 16/12 (`chrono_generation`, 12 tours) : l'interpolation entre les coins (`levels`) ne fait que 11 % du temps de la génération. Le reste est le bruit : `noise_smeared` 22 %, les valeurs et leur hachage 12 % chacun, `noise3d` 10 %. La vectoriser gagnerait au plus quelques pour cent d'un travail fait sur les fils d'aide, hors du fil de l'image et du tick | ❌ |
| 113 | Bruit de Perlin 4 valeurs à la fois | Pas fait : essayé deux fois. Le 14/12, sans SIMD, les deux jeux d'octaves menés de front ; le 15/12, le bruit mélangé du relief en quatre hauteurs d'une même verticale (ce qui ne dépend que de x et z calculé une fois), au résultat identique au bit près : aucun gain mesurable (12,0 à 12,4 ms par chunk contre 12,0 à 12,1), retiré. Le profil l'explique : ce bruit ne pèse que 7 % de la génération (ses coins sont gardés), le reste du bruit se répartit entre grottes et climat ; le climat, lui, est maintenant gardé (n° 116) | ❌ |
| 114 | Cellules prouvées entièrement pleines ou vides sautées (analyse d'intervalles) | En partie le 14/12 : sautés sans être calculés, à résultat identique (test `empreinte_generation`, et tests bloc par bloc) : les cellules sûrement d'air quand on cherche le sol d'une colonne, les cases d'un amas ou d'un filon hors du chunk (et l'amas entier s'il ne peut l'atteindre), les rangées hors de chaque boule ; les colonnes autour du chunk ne sont lues qu'aux blocs demandés. Pas encore : le remplissage bloc par bloc des cellules pleines ou vides | 🟡 |
| 115 | Seules les hauteurs utiles calculées (masque de 64 bits par colonne) | Cavernes seulement dans la pierre | 🟡 |
| 116 | Caches partagés entre fils, en 64 éclats | Fait le 15/12 (`util::Eclats`) : le climat de chaque colonne (relu jusqu'ici pour chaque bloc de grotte) et les coins du relief sont gardés dans des caches partagés entre les fils de la génération, en 64 éclats chacun sous son verrou ; les chunks voisins, faits par d'autres fils, s'en servent. Avec 8 fils : 2,8 à 3,2 ms par chunk au lieu de 4,3 à 5,5 (−38 %) ; seul : 9,8 au lieu de 10. Monde identique (`empreinte_generation`). Les caches lus bloc par bloc (nappes, surface préliminaire, pays) restent par fil : partagés, leur verrou coûtait plus qu'il n'épargnait (3,6 ms) | ✅ |

## Q. Serveur : le tick

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 117 | Un monde n'est simulé que s'il est occupé ; un monde vide se ferme après 300 ticks | Fait le 15/12 : une dimension n'est simulée que si elle a un joueur, des chunks chargés (sans joueur, ils se déchargent en une seconde, sauf les chunks forcés) ou des mises à jour en attente ; et, comme Minecraft et Horizon, sans joueur depuis 300 ticks (des chunks forcés la gardent chargée), ses entités dorment, ses blocs continuent (fours, circuits, ticks programmés et aléatoires) ; essai `an_empty_world_sleeps_after_300_ticks` | ✅ |
| 118 | — | Corrigé le 13/12 : le tick d'un chunk déchargé est mis de côté et rendu à son retour (`sim.rs`, `world.rs`), avec un essai | ✅ |
| 119 | Mémoire rendue 5 s et 30 s après le départ du dernier joueur | Fait le 13/12 : serveur sans joueur : la mémoire libre est rendue 5 s puis 30 s après le départ du dernier | ✅ |
| 120 | Tick partagé entre fils quand il dépasse 25 ms, gardé seulement s'il fait gagner | Le 14/12, pas encore partagé : le tick touchait tout le serveur à la fois. Il a en revanche été rendu bien moins cher, à comportement identique (tests `lumiere_identique_a_l_ancienne` et des créatures) : la lumière calculée à la demande reprend sa grille au lieu d'en allouer une de 30 000 cases à chaque appel, garde le dernier chunk lu et ce qu'elle sait du ciel de chaque colonne ; le haut d'une colonne se trouve sans chercher le chunk à chaque bloc ; les kamoshika ne parcourent plus toutes les créatures quand aucune caravane ne les attend. En solo, monde ordinaire : le fil du serveur travaille 16 % du temps au lieu de 55 % Le 15/12, mesuré dans une copie de notre monde (vue de 24 chunks, 4 000 créatures) : 4,6 ticks/s, **377 ms par tick**, presque tout dans le chargement des chunks sauvés, fait dans le fil du jeu (lecture, décodage, puis plusieurs parcours de leurs 98 304 blocs). Comme Horizon, ce travail passe sur les fils de la réserve : un chunk sauvé y est lu, réparé et parcouru (`world.rs`, `prepare`), comme les chunks générés ; le fil du jeu n'examine plus que les cases retenues (une table de blocs, les tranches uniformes sautées d'un coup ; tests `les_cases_a_examiner_couvrent_l_ancien_parcours`, `un_chunk_lu_par_la_reserve_arrive_comme_lu_sur_place`). Résultat : **19 ticks/s, 43 ms par tick**, et 1 793 chunks chargés au même moment au lieu de 1 304. Les tables des joueurs et du monde rangées par chunk passent au hachage rapide. Puis, comme Minecraft (`LevelChunkSection.isRandomlyTicking`), les ticks au hasard sautent les tranches dont la palette ne tient aucun bloc qui réagisse (`sim.rs`, `ticks_randomly`, vérifiée bloc par bloc par `ticks_randomly_names_every_block_that_reacts`) : 0,30 ms par tick au lieu de 1,24 pour 225 chunks (`chrono_ticks_au_hasard`) ; le 16/12, l'herbe au soleil ne cherche plus la lumière des blocs quand le ciel suffit, et la colonne du ciel saute ses tranches d'air : 0,24 ms. Les créatures ne lisent plus le monde chacune à chaque tick pour la scène des compagnons (seule la petite umigame s'en sert). Le 16/12 encore : le kitsune ne cherche l'abri du ciel (la lumière autour de sa tête) qu'en dernier, s'il pourrait dormir, et pas quand le ciel tombe droit sur lui (c'était 80 % du temps des créatures avec 5 000 d'entre elles) ; et la sauvegarde du monde et des joueurs passe au fil d'écriture comme les chunks (`ecrire_en_gardant_plus_tard`) : copier l'ancienne version et forcer la nouvelle sur le disque prenait 200 ms d'un même tick à chaque sauvegarde. Reste dans le tick : les ticks aléatoires des blocs et les créatures, qui touchent tout le serveur à la fois ; les partager entre fils demanderait de découper le monde par régions. Le 16/12 encore, profil du tick dans la copie de notre monde : l'étiquette `#minecraft:tick`, absente, rouvrait ses fichiers dans chaque paquet à chaque tick (8 % du tick), et la grille de l'entassement hachait ses 5 000 corps en SipHash (16 %) : l'absence se garde jusqu'au rechargement des paquets, la grille passe au hachage rapide ; le kitsune ne calcule plus la lumière autour de sa tête, la colonne du ciel suffit (la lumière du ciel ne vaut 15 que tombée tout droit, test `le_ciel_plein_ne_tombe_que_tout_droit`) : les créatures passent de 42 à 38 % du tick. Chez Horizon, le partage n'est pas par régions : son réglage « Parallel Tick » (Off par défaut, Auto, On) fait tourner sur plusieurs fils des passes qui ne font que lire (la préparation de chaque créature, le mouvement des objets au sol, les propositions d'apparition), et des « îles » de créatures qui ne peuvent pas se toucher pendant le tick, avec un tirage au hasard propre à chaque créature. Chez nous, les passes qui ne font que lire pèsent 9 % du tick (contact des fleurs 5 %, scène des compagnons 3 %, entassement 1 %), soit au mieux 6 % gagnés sur 4 fils ; les îles demanderaient que le tour d'une créature ne touche plus le serveur entier (`tick_mobs` le lui prête en entier, avec ses sons, ses messages, son hasard et le monde), donc la réécriture de toute l'IA. Reste : les créatures (38 %), les ticks au hasard des blocs (17 %, dont la lecture du bloc tiré). Puis le chrono du tick par étape (`EPICUBE_CHRONO_SERVEUR=1`) a montré ce que le profileur cachait : **sur 7 536 créatures, 450 seulement vivent dans la distance de simulation**, et le tour de chacune coûte 0,4 à 2,5 µs, si bien que toute la boucle des créatures ne prend que 3 à 6 ms. La plus chère des étapes était l'entassement : 10 ms, une grille d'une case par bloc refaite pour les 7 500 corps. Comme dans Minecraft (`pushEntities` et `checkInsideBlocks` sont dans le tick de l'entité), seules les créatures qui vivent s'écrasent ou touchent les fleurs ; l'entassement range par carrés de 8 blocs les seuls corps des chunks qui vivent et de leurs voisins, compte les mêmes voisins qu'avant et s'arrête à la limite ; le contact d'un bloc rare saute les tranches dont la palette ne le tient pas (test `box_has_trouve_ce_que_trouve_chaque_case`) ; un tick au hasard sur un bloc qui ne réagit pas s'arrête tout de suite. Mesuré au calme : **12,8 ms par tick et 20 ticks/s** dans notre monde (43 ms le 15/12). Le 17/12, **la boucle des créatures se partage entre fils, comme les îles d'Horizon**. L'IA est réécrite pour que le tour d'une créature ne touche plus le serveur entier : il le lit (`tour.rs`, `Tour`), et ce qu'il changerait (un bloc, un son, un message, une naissance, un tas entamé, un coup) part dans une file appliquée après la boucle dans l'ordre de la liste. Son hasard vient d'un fil à elle, semé de son numéro et du passage de la boucle (`mob_turn_random` chez Horizon). Les créatures assez proches pour toucher la même chose pendant leur tour (un tas à terre, un coffre, une ruche, l'épaule d'un joueur, à moins de 8 blocs ; deux villageois qui pourraient prendre le même poste, à moins de 104) forment un îlot ; les îlots se rangent en 8 parts, et chaque part voit ce qu'ont fait celles d'avant elle (`Part`). À partir de 256 créatures vivantes (`MIN_TICKING` chez Horizon), le plan est le même sur un fil ou sur plusieurs : **le résultat ne dépend pas du nombre de fils** (test `le_tick_partage_donne_le_resultat_d_un_seul_fil`, 330 créatures de quinze espèces sur 100 ticks). Le réglage « Tick partagé » (non par défaut, auto, oui ; `EPICUBE_TICK_PARTAGE`) suit celui d'Horizon : une réserve de fils créée une fois, et en auto le partage s'essaie quand la médiane du tick dépasse 25 ms et ne reste que s'il fait gagner 5 % (`partage.rs`). Le nouveau hasard a révélé un défaut : le squelette bandait son arc pendant son repos et tirait toutes les 2 s au lieu de 3 (`RangedBowAttackGoal`). Mesuré dans notre monde (464 créatures vivantes) : **la boucle passe de 5,8 à 3,1 ms et le tick de 14,4 à 11,9 ms** sur 8 fils ; une part plus chargée que les autres (un village de 133 créatures) borne le gain | ✅ |
| 121 | **IA ralentie au loin** : au-delà de 12 blocs, l'IA tourne tous les 1 à 20 ticks selon la distance | Le 15/12 : chez Horizon, c'est une option du serveur (`dab`), **éteinte par défaut** (ce n'est pas le comportement de Minecraft). Chez nous, au-delà de 12 blocs d'un joueur, une créature ne cherche un chemin qu'un tick sur 1 à 20 selon la distance (le plus cher), et suit celui qu'elle a ; le reste de son IA, mêlé à son mouvement, tourne à chaque tick | ✅ |
| 122 | **Apparitions** : carré des candidats refait seulement quand un joueur change de chunk, partagé entre joueurs proches ; propositions en parallèle | En partie le 13/12 : la liste des chunks où l'on fait naître est gardée tant que les joueurs restent dans leur chunk et que les chunks chargés ne changent pas ; les propositions ne sont pas faites en parallèle. Mesuré le 16/12 (profil du serveur, 15 s, 5 000 créatures, vue de 24 chunks) : les naissances ne prennent aucun des 2 400 échantillons du tick, si bien que les répartir sur plusieurs fils ne gagnerait rien | 🟡 |
| 123 | **Ticks aléatoires** : tranches où rien ne peut réagir sautées (masque gardé) | Fait le 13/12 : les tranches toutes d'air ou toutes de pierre (où rien ne réagit) sont sautées | ✅ |
| 124 | Ticks programmés rangés par échéance | Fait (`BTreeMap`) | ✅ |
| 125 | **Grilles spatiales** : plus proche joueur, objets au sol, obstacles, poussées, ramassage | Fait le 15/12 : entassement en grille, fusion des objets par balayage ; le joueur le plus proche de chaque créature (deux fois par créature et par tick) et le ramassage passent par une grille des joueurs refaite à chaque tick (`server/src/grille.rs`, parcours simple sous 9 joueurs), au résultat identique (essai `la_grille_trouve_comme_un_parcours`) | ✅ |
| 126 | Cache partagé des types de cases pour la recherche de chemin | Fait le 13/12 : pendant un tick, les cases examinées par une recherche de chemin (où l'on tient debout, ce qu'elles coûtent) servent aux suivantes, par taille de créature ; oubliées à la fin du tick | ✅ |
| 127 | Modifications en masse (remplissage, explosion) envoyées comme un chunk entier | Fait le 13/12 : 256 blocs changés ou plus dans un chunk en un tick : le chunk part en entier, encodé une fois | ✅ |

## R. Réseau

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 128 | **Chunk encodé une seule fois** pour tous les joueurs (cache là où leurs vues se recouvrent) : tick de 50 joueurs de 281 à 31 ms | Fait le 13/12 : encodé une fois, gardé tant qu'il ne change pas, partagé entre joueurs et repris par la sauvegarde | ✅ |
| 129 | Gros messages compressés une fois, partagés entre connexions | Fait le 13/12 : un chunk compressé dans le fil d'un joueur sert aux autres (les 512 derniers, retrouvés à leur contenu) | ✅ |
| 130 | **Compresseur gardé par fil** (en créer un coûte plus que compresser un petit paquet) | Fait le 13/12 : un compresseur par fil, remis à zéro à chaque chunk | ✅ |
| 131 | **Réserve fixe de fils réseau** (un pour deux cœurs) | Fait le 14/12 : une réserve fixe de fils réseau (un pour deux cœurs) lit et écrit pour tous les joueurs (epoll, kqueue ou IOCP par `polling`), au lieu de deux fils par joueur ; la file d'envoi garde son poids, le joueur qui ne lit plus est toujours déconnecté | ✅ |
| 132 | Envois d'un tick remis en un seul geste par joueur | Fait le 12/12 | ✅ |
| 133 | Mises à jour d'une créature encodées une fois, partagées entre tous ceux qui la voient | Fait le 13/12 : un message pour plusieurs joueurs (positions des créatures…) est encodé une fois ; tous reçoivent les mêmes octets | ✅ |
| 134 | Créatures immobiles sautées | Fait (seuil de mouvement) | ✅ |
| 135 | Rythme d'envoi des chunks réglé par les accusés de réception du client | Fait le 13/12 par la file d'envoi (36 chunks par tick quand elle est vide, 12 sous 1 Mo, 4 sous 4 Mo, 1 au-delà) ; le 15/12, avec les accusés, comme les lots de Minecraft : chaque lot de chunks se termine par une marque (`ChunkBatch`), à laquelle le client répond, une fois ses chunks rangés, combien il peut en prendre par tick selon ce qui lui reste à mailler (`ChunkAck` : 36, 12, 4 ou 1) ; le serveur n'a jamais plus de deux lots sans réponse (protocole 53). Arrivée dans le monde : 14 lots, tout reçu en 2,7 s, image identique | ✅ |
| 136 | Plafond de file par joueur | Fait (48 Mo) | ✅ |

## S. Sauvegarde et démarrage

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 137 | Sauvegarde : seulement ce qui a changé, écrite par un fil à part | Fait | ✅ |
| 138 | Encodage et compression des chunks sauvés en parallèle, hors du fil du jeu ; format qui n'écrit que les tranches changées | En partie le 13/12 : chunks compressés dans le fil d'écriture ; l'encodage déjà fait pour le réseau resservi ; pas encore les seules tranches changées Le 15/12 : l'encodage aussi sort du fil du jeu : quand l'encodage du réseau n'est pas là, le fil d'écriture reçoit une copie du chunk (ses tranches partagées, presque gratuite) et l'encode lui-même (`disque.rs`, test `un_chunk_confie_en_copie_se_relit_pareil`). Mesuré (`shared/tests/chrono_sauvegarde.rs`) : 0,35 ms d'encodage et 0,19 ms de compression par chunk, 7 Ko sur le disque ; tout cela se fait désormais hors du fil du jeu. N'écrire que les tranches changées changerait le format des sauvegardes pour gagner sur 7 Ko écrits par un fil à part : pas fait | ✅ |
| 139 | Textures décodées gardées sur disque entre deux lancements | En partie : pas de copie sur disque (l'atlas pèse 100 Mo, et sa fabrication règle aussi la police et des palettes), mais le relief et les dessins par formules se font sur tous les cœurs (13/12 : 3,1 s → 0,5 s), et depuis le 15/12 les textures se font sur un fil à part pendant que le son s'ouvre (1,3 s chacun, l'un après l'autre jusqu'ici) : première image à 2,7 à 4,4 s au lieu de 5,9 s sur notre Mac, image identique. Le 16/12 : la fenêtre se crée pendant que les textures finissent au lieu de les attendre, et le moteur graphique démarre à 1,9 à 3,3 s au lieu de 3,7 à 6,6 s. Chrono des étapes (`chrono_textures`, machine calme) : 1,25 s en tout, dont 650 ms pour l'atlas et 260 ms pour les icônes. Une copie sur disque gagnerait au plus ce temps, qui se passe déjà pendant l'ouverture du son et de la fenêtre ; elle demanderait de garder aussi la police et les palettes que la fabrication règle en passant | 🟡 |
| 140 | Préchargement du monde pendant les menus (− 140 ms à l'ouverture) | Fait le 14/12 : le monde du solo se prépare pendant les menus : dès le lancement (celui de « --world », ou « monde ») et, à l'écran Jouer, la partie la plus récente ou celle que survole la souris. Son serveur est construit d'avance sur son fil (monde et dimensions lus, point d'apparition trouvé, créatures remises), sans tourner ; au clic, il part. Un fichier du monde changé depuis le fait reconstruire. Connexion → accueil : 50 à 110 ms au lieu de 110 à 1 060 ms sur notre Mac. Un monde avec des mods n'a que ses programmes compilés et ses fichiers lus d'avance | ✅ |
| 141 | Windows : shaders compilés gardés sur disque (2,6 s par lancement) ; compilateur DXC sur les puces intégrées (Iris Xe : 44 → 65 images/s) | Les shaders compilés sont gardés sur disque (13/12, `wgpu_pipeline_cache_*`, Vulkan : Windows, Linux, et le Mac par MoltenVK : 372 Ko). Le 15/12 : sous DirectX 12, le jeu prend DXC quand `dxcompiler.dll` et `dxil.dll` sont à côté de lui (FXC sinon). Elles sont livrées dans l'archive Windows : `scripts/empaqueter.ps1` prend `dxc_2026_11_26.zip` (DirectXShaderCompiler v1.10.2611 de Microsoft), vérifie son empreinte SHA-256, et met les deux bibliothèques et leurs licences à côté de l'exécutable. Pas encore essayé sur une machine Windows ; le jeu prend d'abord Vulkan, DirectX 12 seulement à défaut | ✅ |

## T. Construction et mesure

| # | Ce que fait Horizon | Chez nous | État |
|---|---|---|---|
| 142 | Version publiée : ThinLTO **et une seule unité de compilation** | Fait le 15/12 : version publiée en ThinLTO avec une seule unité de compilation par caisse, comme Horizon : 24 minutes de construction comme avec seize unités, programme de 46 Mo au lieu de 53 ; la vitesse en jeu n'a pas pu être départagée (machine trop chargée : 31 à 102 images/s pour le même programme) | ✅ |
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

### 13/12, étapes 5 à 8 : lumière gardée, tranches, faces par orientation, eau, serveur et réseau

Faits : n° 85 à 87, 94, 13, 16, 26, 96 à 98, 106, 108, 119, 123, 127 à 130, 133 ; en partie : 4, 7, 17, 19, 27, 82,
89 à 91, 93, 107, 121, 122, 135, 138 (voir les tableaux).

- **La lumière est gardée** par chunk et rallumée seulement autour d'un bloc changé (`relight.rs`, comme Minecraft) ;
  le bloc posé ou cassé est remaillé tranche par tranche dans l'image où il arrive, et seules ses tranches sont
  remplacées sur la carte graphique (le reste est recopié par la carte). Un essai compare chaque rallumage à un
  calcul complet.
- **Les propriétés des blocs** (forme, opacité) sont lues dans une table au lieu d'un grand `match` : un chunk se
  maille en 6,5 ms au lieu de 27 avec sa lumière gardée (13 au lieu de 38 sans) ; une tranche, en 0,1 à 0,9 ms.
- **Un bug sérieux trouvé en mesurant** : au-delà d'une vingtaine de chunks de vue, le tampon unique du terrain
  dépassait la taille permise par la carte (256 Mo) et **tout le terrain disparaissait**. Corrigé (n° 4).
- **La recherche des grottes** coûtait 17,5 ms par image à 24 chunks de vue (refaite à chaque maillage reçu) ; elle
  se fait maintenant sur un tableau dense et sur un fil à part (n° 13).

Mesures à 24 chunks de vue (1 605 chunks chargés, 487 dessinés, 2,3 millions de triangles), même Mac :

| | Avant | Après |
|---|---|---|
| Images par seconde | 0 (terrain disparu), puis 28 une fois le tampon corrigé | 119 (plafond de l'écran : 120) |
| Préparation du dessin (processeur) | 24,5 ms | 1,6 ms |
| Recherche des grottes | 17,5 ms | 0,03 ms |
| Carte graphique | 7,6 ms | 5,6 ms |

L'occlusion par la carte graphique (n° 17) est écrite mais ne fait rien gagner sur ce Mac : la pyramide de
profondeur coûte autant que ce qu'elle retire. Elle ne s'allume qu'au-delà de 320 chunks visibles ; à mesurer sur
d'autres cartes (`EPICUBE_OCCLUSION=non` la coupe).

### 13/12, étape 10 : le terrain lointain

Au-delà de la distance de vue, le relief est dessiné en tuiles simplifiées (`client/src/lointain.rs`), jusqu'à
64 chunks par défaut sur ordinateur (réglage « Terrain lointain » dans Performances, jusqu'à 128 ; 0 ou moins que la
vue : sans ; `EPICUBE_LOINTAIN=non` le coupe). Le client le calcule lui-même depuis la graine du monde, sur des fils
à part : hauteur du sol et pays de chaque colonne échantillonnée, l'eau, le sable des rives, la neige des sommets,
la cime des forêts à leur couleur. Le brouillard recule jusqu'à son bord. Sur le même Mac, à 8 chunks de vue et
64 de terrain lointain : toujours 120 images/s ; la carte graphique passe de 1,4 à 2,2 ms par image.

Pas encore : ce que les joueurs ont bâti au loin (le serveur n'envoie pas de terrain lointain), les colonnes de
matériaux et les textures, le fondu tramé, la sauvegarde des tuiles sur disque, l'occlusion des tuiles.

Aussi : feuilles « rapides » sans faces entre feuilles (n° 10), budget d'envoi des maillages qui suit la durée de
l'image (n° 30), chunks quittés libérés sur un fil à part (n° 83).

### 15/12, étape 22 : particules, blocs cassés, mémoire, tampon du terrain (n° 4, 66, 93, 99, 107)

- Les particules de moins d'un demi-pixel, ou dans une grotte que la caméra ne voit pas, ne sont plus construites.
- Un bloc cassé disparaît dans l'image même où le coup part ; le serveur renvoie toujours l'état de la case.
- Chaque fil de travail au repos depuis 5 s rend sa mémoire libre.
- Le tampon du terrain se compacte (32 Mo par image) et l'ancien est libéré sur un autre fil quand il grandit.
- La table d'un octet par sorte de bloc existait déjà (`blocks::fast`).

### 15/12, étape 21 : la génération, caches partagés entre les fils (n° 113, 116)

Un profil de la génération 2 montrait le climat d'une colonne recalculé pour chaque bloc de grotte (près de 10 %
du temps). Il est maintenant gardé, comme les coins du relief, dans des caches partagés entre les fils en 64 éclats :
les chunks voisins, faits par d'autres fils, s'en servent. Avec 8 fils, un chunk revient à 3 ms au lieu de 5 ;
monde identique au bit près. Le bruit en quatre valeurs à la fois, essayé, ne gagnait rien et a été retiré.

### 15/12, étape 20 : les blocs en palette, les tranches partagées (n° 79, 80)

Comme Minecraft et Horizon, une tranche de blocs qui n'est pas uniforme se garde en palette : la liste de ses
sortes de blocs, et pour chaque case son rang sur 1, 2, 4 ou 8 bits. Un chunk généré prend 23 Ko au lieu de 90 ;
la génération (6,5 ms par chunk) et le maillage (6,3 ms) ne ralentissent pas. Les tranches sont partagées entre
les copies d'un chunk : un bloc posé pendant un maillage ne recopie que sa tranche.

### 15/12, étape 19 : la lumière gardée par tranche (n° 82)

La lumière gardée de chaque chunk (pour remailler sans la recalculer) prenait 98 Ko, un octet par case. Comme
Horizon, elle se garde tranche par tranche : un octet pour une tranche uniforme, 4 Ko sinon. 15,9 Ko par chunk en
moyenne, six fois moins ; l'image est la même au pixel près (essais de rallumage et de maillage inchangés).

### 15/12, étape 18 : la lumière d'un chunk qui arrive, deux fois et demie plus vite (n° 88, 91, 142)

Un chunk qui arrive se maille avec sa lumière, calculée de zéro sur lui et ses huit voisins : les deux tiers du temps.
Au-dessus de la plus haute couche non vide, le plein jour est rempli d'un coup ; l'opacité et « peut éclairer »
se lisent dans une table (`shared::blocks::light_table`) au lieu des grandes fonctions appelées pour chaque case.
Maillage complet : de 15,6 à 6,6 ms par chunk, identique au bit près. Les tranches sans rien à montrer (air, plein
entouré de plein, eau entourée d'eau) sont sautées. La version publiée se compile en une unité par caisse, comme
Horizon.

### 15/12, étape 17 : le serveur, monde vide, IA au loin, grille des joueurs (n° 117, 121, 125)

Une dimension sans joueur depuis 300 ticks, que des chunks forcés gardent chargée, ne fait plus vivre ses entités
(créatures, objets, projectiles, véhicules) ; ses blocs continuent : fours, alambics, ruches, circuits, ticks
programmés et aléatoires. Le joueur le plus proche de chaque créature et le ramassage des objets passent par une
grille des joueurs (`server/src/grille.rs`) au lieu d'un parcours de tous, au résultat identique. L'IA ralentie au
loin, chez Horizon, est une option éteinte par défaut ; notre recherche de chemin espacée au loin la couvre.

### 15/12, étape 16 : rythme des images, mode batterie (n° 76, 77)

Réglages « Rythme » et « Batterie » de la page Performances. Le rythme efficace (le défaut) dort toute l'attente et
cale les images sur une grille fixe : 60 images/s tenues comme avec l'attente active de Minecraft (« précis »), sans
faire tourner un cœur pour rien. Le mode batterie plafonne à 60 images/s en partie, 30 dans les menus et au second
plan, et ne laisse travailler que la moitié des fils.

### 15/12, étape 15 : le terrain lointain gardé sur disque (n° 51)

Le détail du terrain lointain, jusqu'à 1 024 blocs, vient de vrais chunks générés à part, une vingtaine de
millisecondes chacun : à chaque ouverture d'un monde, des milliers étaient refaits. Comme Horizon, leurs résumés
(les colonnes de blocs) sont gardés sur disque (`client/src/lointain_disque.rs`) : un dossier par graine sous
`saves/.lointain`, un fichier par région de 32 × 32 chunks, où l'on ne fait qu'ajouter ; un enregistrement coupé
par un arrêt est oublié. La clé des fichiers (format, version du jeu, graine, empreinte d'un chunk généré) les vide si
la génération change ; au plus 8 graines sont gardées. Mesuré sur notre monde : terrain lointain complet en 6,7 s au
lieu de 24 à la réouverture, 38 Mo sur disque. Les colonnes relues sont les mêmes au bit près.

### 15/12, étape 14 : le fondu tramé, comme Horizon (n° 50)

Une tuile lointaine qui arrivait, ou qui se coupait en quatre, sautait d'un coup à l'écran ; un vrai chunk qui
arrivait remplaçait d'un coup le terrain lointain. Comme Horizon, tout se fond maintenant en trame :

- **Une tuile qui apparaît** (`lointain::Far::fade`, `far_faded` dans `shader.wgsl`) se fond en 0,6 s : chaque
  colonne de sa grille (un chunk, plus pour les grosses cases) commence à son tour sur la première moitié, puis se
  remplit sur la seconde, en trame de Bayer 4 × 4 dans le plan de la face, à l'échelle d'un pixel et demi : la trame
  reste collée au terrain quand la caméra bouge. Elle se dessine un cheveu devant celles qu'elle remplace, qui restent
  entières dessous jusqu'au bout : jamais de trou, jamais de pixel disputé.
- **Une tuile refaite des vrais chunks** apparaît de même sur l'ancienne, gardée le temps du fondu ; **une tuile que
  rien ne remplace** (hors de portée) s'efface de même.
- **Un vrai chunk qui arrive** apparaît en trame sur le terrain lointain, qui reste dessous tant qu'il n'est pas
  entier ; ses blocs pleins passent le temps du fondu par le pipeline des faces découpées. **Un chunk qui sort de la
  vue** s'efface de même, le terrain lointain revenant dessous tout de suite. Sans terrain lointain, le fondu de
  Minecraft (depuis la couleur du brouillard) reste. La durée est celle du réglage « fondu des chunks ».

Une fois les fondus finis, l'image est la même qu'avant au pixel près. Au chargement du monde, une tuile qui
apparaît sur le vide laisse voir un instant le fond de la mer par les trous de son eau, comme chez Horizon.

### 15/12, étape 13 : une face en 24 octets, comme Horizon (n° 2)

Chaque face d'un vrai chunk tenait en quatre sommets de 24 octets, 96 octets : à 32 chunks de vue, le terrain
proche butait sur son plafond de 1,5 Go et des chunks n'étaient pas dessinés. Comme Horizon, une face tient
maintenant en **un seul enregistrement de 24 octets**, que le shader redéploie en ses quatre sommets
(`client/src/faces.rs`, `terrain_words` dans `shader.wgsl`) :

- **Une face de bloc** : son coin sur la grille de 1/16 de bloc, l'axe auquel elle est perpendiculaire, son
  étendue, l'ordre de ses coins, sa tuile et le rectangle qu'elle en montre, son gris, sa teinte, la lumière du
  ciel et des blocs de chaque coin, l'ombre de chaque coin, son mouvement.
- **Une plante en croix** : ses deux pieds, ses deux hauteurs, une seule lumière.
- **Un enregistrement n'est gardé que s'il redonne les quatre sommets bit pour bit** (`expand`, le même calcul que
  le shader) : l'image ne peut pas changer. Les faces qu'aucun ne redonne (petites pièces de modèles, en 1/32 de
  bloc) gardent leurs sommets, rangés après les enregistrements de leur chunk.
- Les tranches refaites quand on pose ou casse un bloc se recomposent toujours dans la carte graphique, sans
  repasser par le processeur ; au bout de huit fois, le chunk repart en entier.
- Sur OpenGL (qui ne lit pas de tampon de stockage dans les sommets), les sommets restent ; `EPICUBE_COMPACT=non`
  les garde aussi, pour comparer.

Mesures (Mac Intel, Radeon Pro 5500M) : à 12 chunks de vue, 1,7 million de faces, 97,7 % en un enregistrement ;
44,7 Mo au lieu de 163,8 (3,7 fois moins). À 32 chunks de vue, l'ancien format butait sur 1,5 Go à 2 800 chunks
chargés ; le nouveau prend 179 Ko par chunk au lieu de 573. Les photos des deux formats sont identiques au pixel
près partout où rien ne bouge (l'eau, les nuages et les plantes bougent d'une photo à l'autre, quel que soit le
format). La carte graphique met le même temps par image dans les deux formats (6,8 ms, machine très chargée).

### 14/12, étape 12 : le terrain lointain en cubes, comme Horizon

Le terrain lointain du 13/12 était une surface lisse, une couleur par colonne : de loin, il ne ressemblait pas au
jeu. Il est refait sur le modèle d'Horizon (`client/src/lointain.rs`, `vs_far`/`fs_far` dans `shader.wgsl`) :

- **Des tuiles en arbre de quatre**, de 16 × 16 cases ; une case fait 1 bloc au niveau 0, 2 au niveau 1… jusqu'au
  monde entier (niveau 22). Plus une tuile est loin, plus elle est grosse ; elle se coupe en quatre sous 8 fois sa
  taille. Une tuile absente est remplacée par son ancêtre prêt : jamais de trou.
- **Des colonnes de blocs**, pas des hauteurs : chaque case est une pile (matière, bas, haut). Jusqu'au niveau 2,
  elle vient de vrais chunks générés ; au-delà, du relief et du sol des pays, avec des arbres approchés. Dès le
  niveau 6, seule la surface reste.
- **Des faces de blocs** : seules les faces visibles, fusionnées en grands rectangles, avec la texture du bloc
  répétée bloc par bloc : de loin, ce sont les mêmes cubes que de près.
- **La couture** : le terrain lointain commence au bord du disque vraiment dessiné et s'efface pixel par pixel
  là où un vrai chunk l'est (une grille des chunks dessinés).
- **La profondeur** : le plan lointain passe de 4 096 blocs à 100 millions (profondeur inversée en nombres à
  virgule), le ciel reste derrière tout.

Pour la vitesse : les quads sont lus par le shader dans un seul tampon (une instance par quad occupait mal la carte),
dessinés en un appel indirect ; les tuiles hors du champ et, dans chacune, les faces tournées à l'opposé de la caméra
ne sont pas envoyées ; ce qui se dessine n'est refait que quand les tuiles changent.

Mesures (Mac Intel, Radeon Pro 5500M, 1280 × 720, machine chargée) : à 12 chunks de vue et 64 de terrain
lointain (le défaut), 2 500 tuiles, 345 000 quads dessinés, 32 Mo ; 150 images/s, 3,9 ms de carte par image (2,3
sans terrain lointain), 0,8 ms de processeur. Le monde entier (4 194 304 chunks) : 8 000 tuiles, 1,3 million de
quads dessinés, 137 Mo ; 57 images/s, 9 à 13 ms de carte. Pas encore : l'occlusion des tuiles par la carte, le
fondu tramé (fait le 15/12, étape 14), les tuiles sur disque (étape 15), et les chunks proches en un enregistrement par face
(n° 2, fait le 15/12, étape 13), sans lequel 128 chunks de vue ne tiennent pas en mémoire.

### 13/12, étape 11 : le reste, au fil

- **Démarrage** : le relief des tuiles et les dessins par formules se font sur tous les cœurs ; la fenêtre s'ouvre
  à 2 s au lieu de 5,8, le premier rendu à 3,1 s au lieu de 8,5 (n° 139).
- **Shaders compilés gardés sur disque** (n° 141), **résolution dynamique** (n° 70), **FXAA** en option (n° 71),
  **mémoire par partie** dans F3 (n° 109), **mipmaps** qui gardent le feuillage (n° 39).
- **Mémoire graphique pleine** : les effets lourds sautent (n° 33) ; pas d'atlas 128 sur puce intégrée (n° 38).
- **Recherches de chemin** : les cases examinées servent à toutes les créatures du tick (n° 126).
- **Particules** : mouvement sur plusieurs fils au-delà de 4 096 (n° 64), lumière de la dernière case gardée (n° 65).
