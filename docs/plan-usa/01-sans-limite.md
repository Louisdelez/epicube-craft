# 01. Aucune limite (lots L)

> La règle : autant de mondes, de blocs, d'objets, de créatures et de textures qu'on veut. Cette fiche dit d'où viennent les limites d'aujourd'hui et comment on les enlève, une fois pour tous les pays.
>
> **Programmé en décembre 2026** (lots L1 à L11). Les limites ci-dessous sont celles d'avant ; les numéros et les fichiers d'aujourd'hui sont décrits dans [architecture.md](../architecture.md#numéros-des-blocs-et-des-objets).

## Pourquoi il y avait des limites

Chaque chose du jeu porte un numéro. La taille de ce numéro a été choisie quand il n'y avait qu'un Japon à remplir. Rien d'autre ne l'impose.

| Chose | Limite d'avant | Où |
|---|---|---|
| Mondes | 3, écrits en dur : la liste des mondes, la boucle `0..3u8`, le compteur `[0; 3]` | `server/src/lib.rs:1220`, `:7277` |
| Le monde d'une boussole aimantée | 4 (2 bits) | `shared/src/hoiban.rs:30` |
| Passage d'un portail | entre 2 mondes seulement : `1 - from` | `server/src/realms.rs:208` |
| Créatures | 256 numéros (8 bits), déjà entamés jusqu'à 116 et de 200 à 217 | `shared/src/mobs.rs`, `shared/src/kakeru.rs` |
| Blocs ajoutés au jeu | 14 336 numéros, de 2048 à 16383 | `shared/src/blocks.rs:10` |
| Objets qui ne sont pas des blocs | 744 numéros, de 256 à 999 | `docs/architecture.md` |
| Blocs des mods | 96 par monde, de 160 à 255 | `shared/src/mods.rs:36` |
| Textures | 6 pages de 1 024 tuiles, toutes chargées d'un coup | `client/src/atlas.rs:16` |

## Ce qui change

1. **Des numéros sur 32 bits** pour les blocs, les objets, les créatures, les textures, les sons, les biomes et les mondes. Cela fait 4 294 967 296 places pour chaque sorte.
2. **Un nom écrit pour chaque chose**, comme `usa:brique_rouge`. Le nom est la vraie identité. Le numéro n'est qu'un raccourci, et chaque sauvegarde garde sa table « nom → numéro ». On peut donc ajouter, ranger ou retirer des choses sans abîmer un monde.
3. **Les numéros d'aujourd'hui ne bougent pas.** Un bloc japonais garde le sien.
4. **On ne charge que ce qui sert.** Les textures, modèles, sons et musiques d'un pays se chargent quand on y entre, ou quand un de ses objets apparaît à l'écran. Un monde où personne n'est allé n'occupe rien.
5. **Les mods profitent de la même chose**, y compris pour ajouter leurs propres mondes.

### Ce que cela coûte

- **Mémoire des blocs : presque rien.** Le jeu range déjà une tranche de 4 096 blocs sous forme de palette (`shared/src/tranches.rs`) : la liste des blocs présents, puis un petit rang par case. Élargir le numéro n'agrandit que la liste. Seule une tranche de plus de 256 blocs différents se garde entière, et passe de 8 à 16 Ko.
- **Carte graphique.** Une page de textures pèse environ 22 Mo avec ses réductions (2048 × 2048 × 4 octets, plus un tiers). On garde en mémoire les pages utiles et on libère les autres. La limite devient ce qu'on voit en même temps, pas ce que le jeu contient.
- **États d'un bloc.** Ils restent 256 par bloc (sens, âge, ouvert ou fermé). Il n'y a pas lieu d'élargir : un bloc de plus ne coûte plus rien.

### Ce qui reste une vraie limite

La place sur le disque, la mémoire de l'ordinateur, le débit du réseau, et surtout le temps de dessiner et d'écrire le contenu. Aucune n'est un nombre fixé dans le jeu.

## Les lots

| Lot | Ce qu'on fait | Fichiers surtout touchés | Dépend de | C'est fini quand |
|---|---|---|---|---|
| **L1** | Le registre : nom écrit ↔ numéro, une table par sorte, enregistrée avec le monde | `shared/src/registre.rs` (neuf), `server/src/world.rs` | rien | chaque bloc et objet d'aujourd'hui a un nom unique, et un essai refuse les doublons |
| **L2** | Blocs et objets sur 32 bits : types `B` et `Id`, chunks, piles, recettes, messages | `shared/src/{blocks,items,chunk,tranches,craft,proto}.rs` | L1 | tous les essais passent ; un bloc numéro 1 000 000 se pose, se sauve et se relit |
| **L3** | Créatures et projectiles sur 32 bits ; le modèle n'est plus déduit du numéro | `shared/src/mobs.rs`, `server/src/mobs.rs`, `client/src/models.rs` | L1 | une créature numéro 100 000 naît, s'affiche, se sauve |
| **L4** | Une liste de mondes ouverte : dictionnaire au lieu de trois cases, ouverture à la première visite, fermeture quand ils sont vides | `server/src/lib.rs`, `server/src/world.rs` | L1 | 1 000 mondes déclarés, un seul en mémoire si un seul est visité |
| **L5** | Remplacer les tests « est-ce le monde 0, 1 ou 2 ? » par des questions : a-t-il un ciel, une nuit, une météo, des lits qui marchent ? 132 lignes dans 40 fichiers | `shared/src/terre.rs` (neuf), serveur et client | L4 | plus aucun numéro de monde écrit en dur hors de `terre.rs` ; un essai le vérifie |
| **L6** | Textures par pages chargées à la demande | `client/src/{atlas,gfx,mesh,texres}.rs` | L2 | le jeu du Japon est identique à l'image près ; changer de pays charge et libère les pages |
| **L7** | Modèles, sons, musiques et noms traduits chargés par pays | `client/src/{assets,audio,namae,sonotheque}.rs` | L3, L6 | le démarrage ne ralentit pas quand on ajoute un pays |
| **L8** | Conversion des sauvegardes et du protocole | `server/src/world.rs`, `server/src/lib.rs`, `shared/src/proto.rs` | L2, L3, L4 | une copie du monde de Louis s'ouvre : mêmes blocs, coffres, créatures et sac, comparés un à un |
| **L9** | Recettes, recherche et inventaire créatif rangés par index et par pays | `shared/src/craft.rs`, `client/src/lib.rs` | L2 | chercher une recette parmi 100 000 ne fait pas sauter une image |
| **L10** | Les mods sans limite, avec leurs mondes | `shared/src/mods.rs`, `modkit`, `kit-go` | L2 à L6 | les mods d'exemple marchent sans changement ; un mod ajoute un monde |
| **L11** | L'essai géant : un faux pays de 100 000 blocs, 100 000 objets, 10 000 créatures et 1 000 mondes | `server/src/geant.rs`, `client/src/pages.rs` | L2 à L9 | il se charge, se joue, se sauve et se relit |

**Le point délicat est L8.** On travaille sur des copies rangées sur `/Volumes/Dev`, jamais sur `saves/monde`. La conversion garde l'ancien monde à côté du neuf.

**Les joueurs.** L2 change le protocole : l'ancien jeu ne pourra plus rejoindre un serveur neuf. Ces lots se publient donc ensemble, dans une version que Louis décide.
