# 03 — Survie et mécaniques du joueur : Minecraft 26.3 face à Epicube Craft

**Recompté le 5 décembre 2026**, ligne par ligne, d'après le code issu des phases A à F (voir le Suivi de
`docs/parite-minecraft.md`). Inventaire d'origine fait le 1er décembre 2026, en relisant les deux codes : Minecraft Java
26.3 décompilé (`sources/client-26.3`, chemins `net/minecraft/…` et `data/minecraft/…`) et Epicube Craft (ce dépôt, chemins
relatifs à sa racine). Aucun code n'est recopié : seules les règles et les chiffres sont repris. Les notes
`notes/04-physique-et-combat.md` (déplacements, combat, faim) et `notes/08-contenu-par-donnees.md` (recettes, échanges,
progrès) sont la base ; ce qui y est déjà détaillé n'est que rappelé.

**Légende de la colonne « État »**
- `identique` : même rôle et mêmes chiffres (à l'arrondi près), même si le nom ou le thème diffèrent.
- `différent` : la chose existe mais la règle ou les chiffres changent (l'écart est donné). Pour les règles de jeu :
  la règle se règle mais n'agit pas, ou seulement en partie.
- `absent` : rien qui joue ce rôle dans Epicube.

La colonne « Équivalent Epicube » nomme le fichier et la fonction (plus de numéros de ligne, qui périment) et, entre
parenthèses, le lot du Suivi qui l'a apporté.

Unités : 20 ticks = 1 seconde ; « PV » = points de vie (2 par cœur).

---

## Résumé chiffré

**501 éléments** passés en revue dans 23 tableaux : **501 identiques (100 %)**, **0 différent**,
**0 absent** (bilan après G103, recompté ligne par ligne). (Le 1er décembre : 127 identiques, 107 différents, 267 absents.)

| Catégorie | Éléments | Identiques | Différents | Absents | Ce qui reste |
|---|---|---|---|---|---|
| 1. Vie, faim, saturation, régénération | 21 | 21 | 0 | 0 | — (G16) |
| 2. Blessures de l'environnement | 9 | 9 | 0 | 0 | — (G24) |
| 3. Mort et réapparition | 11 | 11 | 0 | 0 | — |
| 4. Expérience | 15 | 15 | 0 | 0 | — (G22) |
| 5. Lit et sommeil | 9 | 9 | 0 | 0 | — |
| 6. Combat (reste après la note 04) | 28 | 28 | 0 | 0 | — |
| 7.1 Enchantements (les 43) | 43 | 43 | 0 | 0 | — |
| 7.2 Table, livres, enclume, meule | 18 | 18 | 0 | 0 | — (G22) |
| 8. Effets de statut (40 effets + socle) | 43 | 43 | 0 | 0 | — |
| 9. Alambic et potions | 28 | 28 | 0 | 0 | — |
| 10. Nourriture | 33 | 33 | 0 | 0 | — |
| 11. Inventaire | 20 | 20 | 0 | 0 | — (G24) |
| 12. Fabrication et livre de recettes | 10 | 10 | 0 | 0 | — (G103) |
| 13. Fours et combustibles | 11 | 11 | 0 | 0 | — (G13) |
| 14. Postes de travail | 8 | 8 | 0 | 0 | — |
| 15. Cartes, boussoles, horloges | 9 | 9 | 0 | 0 | — (G24) |
| 16. Progrès et statistiques | 6 | 6 | 0 | 0 | — (G13) |
| 17. Modes de jeu | 8 | 8 | 0 | 0 | — (G11) |
| 18. Difficultés | 6 | 6 | 0 | 0 | — (G24) |
| 19. Règles de jeu (59) | 59 | 59 | 0 | 0 | — (G20) |
| 20. Commandes (≈ 90, regroupées) | 73 | 73 | 0 | 0 | — (G101) |
| 21. Villageois et commerce | 24 | 24 | 0 | 0 | — (G22) |
| 22. Raids et présages | 9 | 9 | 0 | 0 | — (G9) |
| **Total** | **501** | **501** | **0** | **0** | |

Ce qui est fidèle : faim, saturation, soin et Paisible ; blessures par genre avec invulnérabilité et Protection ; feu,
lave et gel ; mort, réapparition, sommeil et fantômes ; expérience en orbes ; combat, bouclier, arcs, arbalète, lances
et massue ; les 43 enchantements, la table, l'enclume et la meule ; les 40 effets ; l'alambic et les potions ; la
nourriture ; la main secondaire et l'inventaire ; les postes de travail ; l'orientation ; progrès et statistiques ;
raids ; les commandes, administration comprise (G12). Ce qui manque est surtout **en bordure** : quelques règles inertes,
et une série de petits écarts chiffrés.

## Les manques les plus importants, classés

1. **Commandes** : 39 absentes (`/execute`, `/data`, `/item`, `/loot`, `/team`, `/tag`, `/bossbar`, `/tellraw`,
   `/playsound`, `/locate`, `/place`, `/forceload`, `/spreadplayers`, `/tick`, `/random`, `/kick`, `/ban`, `/op`,
   `/stop`…) et 22 incomplètes (sélecteurs sans arguments entre crochets, `@e` limité aux joueurs, `/heure` sans
   `ajouter`/`lire`, `/donner` sans composants, `/vider` sans filtre, `/enchanter` sans contrôle des incompatibilités,
   `/tuer` et `/invoquer` limités, durées de `/meteo` et `/bordure` en secondes au lieu de ticks).
2. ~~**Règles de jeu inertes**~~ : branchées en G11 ; restent les six qui attendent ce qu'elles règlent (blocs de
   commande, `/execute` et fonctions, fabrication limitée, barre de repérage).
3. **Blessures** : messages de mort sans l'arme (l'irori allumé brûle depuis G4). (Effets sur les créatures, effets à la
   mort, cadence sous Célérité et Fatigue, Malchance, Chute lente, vide, suffocation et fatigue des blessures : faits en
   G2.)
4. **Villageois** : écarts dans les tables d'offres (18 kukki au lieu de 3, lanterne par 4, bannière du cartographe à 3,
   multiplicateurs des objets enchantés, usages du katana, offres manquantes du boucher, du maçon, du berger…), cartes
   d'exploration non vendues, échange coupé à 8 blocs au lieu de 7.
5. ~~**Livre de recettes et fabrication**~~ : faits en G13 (recueil qui s'apprend, grille qui se remplit, recette
   fantôme, `fabrication_limitee`, `/recette`, les 73 recettes de cuisson) ; G103 : le nombre de recettes recompté.
6. **Inventaire** : pas de sac (bundle) ; le créatif a ses onglets et sa recherche (G13), pas ses barres sauvegardées.
7. **Modes et difficultés** : faits en G11 (créatif qui ne dépense rien, droits d'aventure, spectateur qui entre dans
   une créature et regarde dans les coffres, verrou de difficulté) ; reste la difficulté régionale, qui ne compte pas
   le temps passé dans le chunk.
8. ~~**Combat**~~ : fait en G3 (contrecoup du coup en course, recul additif, hotaru-ya, Empalement).
9. **Combustible** : le bâton de braise brûle 120 s (G47) ; l'irori brûle, s'éteint et fume, et celui d'onibi
   existe, depuis G4.
10. **Petits chiffres** : air entre l'autel et les étagères non testé, son de palier tous les 5 niveaux, barre de faim qui
    tremble.
11. **Contenu isolé** : renommage à l'enclume, mouton, ragoût suspect, carotte dorée comestible,
    œil d'araignée comestible, barre de repérage, ezu exposé dans le tokonoma.

---

## 1. Vie, faim, saturation, épuisement, régénération

Sources Minecraft : `world/food/FoodData.java`, `FoodConstants.java`, `Foods.java`, `server/level/ServerPlayer.java`
(`tickRegeneration`), `world/entity/player/Player.java`. Sources Epicube : `server/src/lib.rs` (`tick_survival`, le
`Client` et `respawn`), `server/src/farm.rs` (`eat`), `shared/src/items.rs` (`meal`, `eat_time`, `always_edible`),
`shared/src/rules.rs` (`starve_floor`) ; fatigue, soin, Paisible et souffle recalés au lot B1, repas au lot B2.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Vie de 20 PV | réserve de vie | `hp` du `Client` (20 à la naissance et dans `respawn`, `server/src/lib.rs`), plafond `Effects::max_hp` (`shared/src/effects.rs`) | `identique` | — |
| Faim de 0 à 20 | jauge de nourriture | `hunger` du `Client` (`server/src/lib.rs`) | `identique` | — |
| Saturation : départ 5, jamais au-dessus de la faim | réserve cachée qui se vide d'abord | `saturation: 5.0` (`PlayerSave`, `respawn`, `server/src/lib.rs`), plafonnée à la faim dans `eat` (`server/src/farm.rs`) | `identique` | — |
| Saturation d'un aliment = nutrition × facteur × 2 | valeur réelle d'un repas | table `meal` (`shared/src/items.rs`), saturation déjà calculée (pomme 4 / 2,4) | `identique` | — |
| Épuisement : à 4, −1 saturation sinon −1 faim | consommation | `tick_survival` (`server/src/lib.rs`) : au-delà de 4, −1 saturation, sinon −1 faim (sauf en Paisible) ; borné à 40 au chargement (B1) | `identique` | — |
| Marcher : 0 d'épuisement ; s'accroupir : 0 | marcher ne coûte rien | `tick_survival` : marcher et s'accroupir ne coûtent rien (B1) | `identique` | — |
| Sprinter : 0,1 par bloc | courir coûte | `tick_survival` : 0,1 × distance à plat, au sol avec l'état `sprinting` (B1) | `identique` | — |
| Nager : 0,01 par bloc (3 axes) | nager coûte un peu | `tick_survival` : 0,01 par bloc en trois axes la tête sous l'eau, à plat les pieds dans l'eau (B1) | `identique` | — |
| Saut 0,05 ; saut en sprint 0,2 | sauter coûte | `ClientMsg::Jump` dans `on_msg` (`server/src/lib.rs`) : 0,05, 0,2 en courant (B1) | `identique` | — |
| Coup porté 0,1 | se battre coûte | `hit_player` (`server/src/lib.rs`), `attack_with` (`server/src/mobs.rs`), estoc du hoko (`server/src/mobs/hoko.rs`) | `identique` | — |
| Bloc cassé 0,005 | miner coûte | `dig` (`server/src/lib.rs`) | `identique` | — |
| Dégât reçu : épuisement du type de dégât (0,1 pour presque tous, 0 chute/faim) | encaisser fatigue | `hurt` (`server/src/blessure.rs`) : `Dmg::exhaustion`, 0,1 par blessure encaissée, 0 pour chute, faim, noyade, magie, malédiction, feu sur soi, gel, vide, mur (G2) | `identique` | — |
| Soin rapide : faim 20 et saturation > 0, toutes les 10 ticks, soigne min(saturation, 6)/6 PV | bien nourri on guérit vite | `tick_survival` : toutes les 0,5 s, min(saturation, 6)/6 PV pour autant de fatigue (B1) | `identique` | — |
| Soin lent : faim ≥ 18, +1 PV toutes les 80 ticks, +6 d'épuisement | régénération normale | `tick_survival` : +1 PV toutes les 4 s, +6 de fatigue | `identique` | — |
| Famine : faim 0, 1 dégât toutes les 80 ticks, plancher 10 PV (Facile) / 1 PV (Normal) / mort (Difficile) | punir le jeûne | `tick_survival`, genre `Dmg::Starve`, plancher `starve_floor` (`shared/src/rules.rs`) : 10 / 1 / 0 | `identique` | — |
| Courir interdit si faim ≤ 6 | faim et mobilité | client (`hunger > 6.0` pour courir, `client/src/lib.rs`) et serveur (`ClientMsg::Sprint`, B1) | `identique` | — |
| Paisible : +1 PV et +1 saturation par seconde, +1 faim toutes les 10 ticks | Paisible sans souci | `tick_survival` : +1 PV et +1 saturation par seconde, +1 faim par demi-seconde (B1) | `identique` | — |
| Manger dure 1,6 s (0,8 s pour l'algue séchée), en avançant à 20 % de vitesse | manger expose | clic droit tenu `eat_t` (`client/src/lib.rs`), au ralenti ; `items::eat_time` : 1,6 s, nori 0,8 s ; le serveur refuse plus vite (`next_eat`, `eat`) (B2) | `identique` | — |
| On ne mange pas le ventre plein, sauf aliments « toujours comestibles » | gérer ses vivres | `eat` (`server/src/farm.rs`) et `items::always_edible` : thé, pêche céleste, lait, kin-ringo, fiole du mauvais présage ; tout en créatif | `identique` | — |
| Interface : barre de faim qui tremble à saturation 0, cœurs verts (poison), noirs (wither), gelés, dorés (absorption) | lire son état | `client/src/hud.rs` : cœurs verts (poison), noirs (malédiction), de givre, dorés, sombres en extrême, tremblants sous 4 PV ; sans saturation, les onigiris tremblent (G16, `sat_empty`, tickCount % (faim × 3 + 1)) | `identique` | — |
| Souffle : 300 ticks (15 s), puis 2 dégâts par seconde ; recharge 4 fois plus vite | noyade | `tick_survival` : `AIR_PER_SECOND` (10 bulles en 15 s), puis 2 points par seconde (`Dmg::Drown`) ; recharge ×4 (B1) | `identique` | — |

## 2. Blessures de l'environnement

Sources Minecraft : `data/minecraft/damage_type/*.json` (51 types), `Entity.java` (`lavaHurt`, `lavaIgnite`),
`LivingEntity.java`. La chute est détaillée dans la note 04 (§ 2.8 et § 5). Sources Epicube : `Server::hurt` et le
genre `Dmg` (`server/src/blessure.rs`, chemin unique du lot A3), `tick_survival` (`server/src/lib.rs`), `on_pos` (chute),
`server/src/feu.rs` (C3), `shared/src/kori.rs` (neige poudreuse, E2e), `death_message` (`server/src/sommeil.rs`, C10).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Chute : distance cumulée, 3 blocs sûrs, Protection et Chute amortie, blocs amortisseurs (foin ×0,2, slime 0) | danger du relief | `on_pos` et `fall_hurt` (`server/src/lib.rs`) : point le plus haut − sol, 3 blocs sûrs, arrondi par défaut ; Protection et 3 × Chute amortie (`hurt`) ; botte de wara et mizuame ×0,2, mochi 0 (sauf accroupi), futon moitié | `identique` | — |
| Lave : 4 dégâts (armure comprise) et feu 15 s | danger majeur | `tick_survival` : 4 points (`Dmg::Lava`, armure comprise) et `set_fire(300)` (A3) | `identique` | — |
| État « en feu » : 1 dégât/s, éteint par l'eau, Résistance au feu | brûlure | `fire` du `Client`, `tick_survival` : 1 point toutes les 20 ticks (`Dmg::OnFire`), éteint par l'eau, la pluie et la neige poudreuse ; Résistance au feu dans `hurt` (A3, C3) | `identique` | — |
| Bloc de feu, feu de camp, magma (1 dégât), baies sucrées, cactus (1 dégât) | blocs qui blessent | `tick_survival` : feu 1 et onibi 2 (et 8 s en feu, C3), roche ardente 1 (`Dmg::HotFloor`), cactus 1, kokemomo 1 à qui y bouge (D6g) ; l'irori allumé (feu de camp) : 1 point, 2 celui d'onibi, sans mettre le feu (G4) | `identique` | irori allumé : 1 point (2 pour celui des âmes) à qui s'y tient |
| Suffocation dans un bloc : 1 dégât / 0,5 s | ne pas rester dans un mur | `tick_survival` : les yeux (1,62, 1,27 accroupi, 0,4 en vol plané) dans un bloc plein et opaque, aux quatre coins de ±0,24 : 1 point (`Dmg::InWall`, sans armure), au rythme de l'invulnérabilité de 0,5 s ; « X étouffe dans un mur » (G2) | `identique` | « Oshitsubushi » (écrasé) |
| Vide : 4 dégâts toutes les 10 ticks sous le monde | sortie du monde | `tick_survival` : 4 points sous y = −64 (64 blocs sous le fond), sans armure, même en créatif, au rythme de l'invulnérabilité de 0,5 s (G2) | `identique` | — |
| Gel (poudreuse) : dégâts après 7 s | danger du froid | `shared::kori` (konayuki) : gelé après 140 ticks, 1 point toutes les 40 ticks (`Dmg::Freeze`), le cuir protège (E2e) | `identique` | — |
| Toutes les blessures passent par le même chemin (invulnérabilité 0,5 s, Protection, « genre » de dégât) | cohérence | `Server::hurt` (`server/src/blessure.rs`) avec le genre `Dmg` : invulnérabilité, bouclier, armure, résistance, Protection, absorption (A3) | `identique` | — |
| Messages de mort selon la cause (51 genres, « tué par X avec Y ») | récit de la mort | G24 : le suivi des combats (`sommeil::Combat`, CombatTracker) : blessures oubliées après 5 s (15 en combat), qui a droit à la mort (un joueur avant une créature, 5 s) ; les 106 messages de Minecraft (`death_line`) : chaque genre et sa variante « en fuyant / en combattant X », l'arme nommée « avec [Y] », trident, boule de feu, dard, tetsubo, hanabi, enclume, futon (« Conception volontaire du jeu »), /tuer ; les chutes : d'une échelle, de lianes, d'un échafaudage, en grimpant, condamné à la chute par X, achevé par X | `identique` | — |

## 3. Mort et réapparition

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| L'inventaire et l'armure tombent, dispersés | prix de la mort | `kill` (`server/src/lib.rs`) : sac, armure et main gauche, sauf Malédiction de disparition et règle `garder_inventaire` | `identique` | — |
| L'expérience : min(7 × niveau, 100) points lâchés en orbes, le reste perdu | récupérer une partie | `kill` : min(7 × niveau, 100) points en orbes hitodama (`xp_due`, `server/src/orbes.rs`), le reste perdu (C7) | `identique` | — |
| Objets au sol : disparaissent après 5 min | course pour récupérer | 300 s (`age` des objets au sol, `server/src/lib.rs`) | `identique` | — |
| Réapparition : 20 PV, faim 20, saturation 5, effets effacés | repartir neuf | `respawn` (`server/src/lib.rs`) : 20 / 20 / 5, effets, feu et absorption effacés | `identique` | — |
| Lit = point de réapparition ; lit détruit ou bouché → point du monde (avec message) | base sûre | `respawn_point` (`server/src/sommeil.rs`) : on se relève à côté du futon s'il a encore ses deux moitiés et de la place autour ; sinon le point est perdu, avec son message (C10, D5g) | `identique` | — |
| Rayon de réapparition autour du point du monde (règle, 10 blocs) | éparpiller les nouveaux | `spawn_spot` (`server/src/sommeil.rs`), règle `rayon_apparition` (C10) | `identique` | — |
| Ancre de réapparition (Nether, chargée à la pierre lumineuse, explose ailleurs) | réapparaître hors surface | tōrō de rappel `tamashii::ANCHOR` (G4, `server/src/tamashii.rs`) : un bloc de braise par charge (4 au plus) ; chargé, il garde le point à Yomi (`home_dim`, sauvé depuis VX71) et y ramène à la mort, une charge par retour, à côté de lui ; vide ou disparu, on revient à la surface et le point est oublié ; ailleurs qu'à Yomi, il explose (puissance 5, feu) | `identique` | « Tōrō de rappel » : lanterne de pierre de l'Abîme chargée de cristal de braise |
| Mort dans une autre dimension : retour au point de réapparition | — | `respawn` (`server/src/lib.rs`) : `move_to_dim` vers la surface, au `respawn_point` | `identique` | — |
| Écran de mort : « Réapparaître » / « Écran titre » et score (XP totale) | — | `ServerMsg::Died { message, score }` (`kill`) et écran de `client/src/hud.rs` : cause, « Score », « Réapparaître » et « Écran titre » à confirmer (C10) | `identique` | — |
| Extrême : spectateur après la mort | une seule vie | `respawn` (`server/src/lib.rs`) : `set_mode` spectateur là où l'on est tombé | `identique` | — |
| Totem d'immortalité (en main : survit à 1 PV, Régénération II 45 s, Absorption II 5 s, Résistance au feu 40 s) | seconde chance | `items::OMAMORI`, `Server::omamori_saves` (D11i) | `identique` | « Migawari » : poupée de paille qui meurt à ta place (omamori de substitution) |

## 4. Expérience

Sources Minecraft : `Player.java` (`getXpNeededForNextLevel`, `giveExperiencePoints`, `getBaseExperienceReward`),
`ExperienceOrb.java`, recettes de cuisson (`experience`), `Villager.java` (`rewardTradeXp`).
Epicube : `to_next`, `level_of`, `points_for` (`shared/src/ench.rs`), `give_xp` et `pay_levels` (`server/src/lib.rs`),
orbes hitodama `server/src/orbes.rs` et `shared/src/orb.rs` (C7).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Points pour le niveau suivant : 2n+7 (n < 16), 5n−38 (16-30), 9n−158 (> 30) | courbe de progression | `to_next` (`shared/src/ench.rs`) | `identique` | — |
| Barre verte et niveau au-dessus de la barre rapide | lire son XP | `xp_level`, `xp_progress` (`client/src/hud.rs`) | `identique` | — |
| Orbes d'expérience (entités, attirées à 8 blocs, fusionnent, ramassées une par tick) | aller chercher son XP | `spawn_xp`, `tick_orbs` (`server/src/orbes.rs`) : tailles 2477 à 1, attirées à 8 blocs, fusion, une orbe tous les 2 ticks, 6 000 ticks de vie (C7) | `identique` | « hitodama » vertes |
| Monstre : 5 points (+1 à 3 par pièce d'équipement) ; animal : 1 à 3 | récompense du combat | table de la mort des créatures (`server/src/mobs.rs`) : 5, +1 à 3 par pièce d'équipement de naissance ; animal 1 à 3, petit 0 | `identique` | — |
| Boss : dragon 12 000 points la 1re fois, 500 ensuite ; wither 50 | récompense du boss | `wyrm_dying` (`server/src/mobs/ryujin.rs`) : 12 000 puis 500 (B2) ; Orochi (le wither) 50 | `identique` | — |
| Minerais : charbon 0-2, diamant/émeraude 3-7, lapis 2-5, redstone 1-5, quartz 2-5, or du Nether 0-1 ; générateur 15-43 | récompense du minage | `block_xp` (`shared/src/items.rs`) : charbon 0-2, maizōkin (émeraude) et diamant 3-7, gunjō 2-5 (D5d), reiseki 1-5, sekiei (quartz) 2-5, or de Yomi 0-1, générateur 15-43 | `identique` | — |
| Toucher de soie : pas d'XP de minerai | choix soie / XP | `dig` (`server/src/lib.rs`) : pas de `block_xp` avec Toucher de soie | `identique` | — |
| Élevage : 1 à 7 points | récompense de l'éleveur | naissances (`server/src/mobs.rs`) : 1 à 7 points, aussi pour les œufs et le frai (C7) | `identique` | — |
| Pêche : 1 à 6 points | récompense du pêcheur | `server/src/peche.rs` : 1 à 6 points à chaque prise (C7) | `identique` | — |
| Commerce : 3 à 6 points (+5 si le villageois monte de niveau) | récompense du marchand | `server/src/village.rs` : 3 à 6, +5 à la montée de niveau (C7) | `identique` | — |
| Cuisson : XP par recette (fer 0,7 ; or 1 ; nourriture 0,35 ; verre 0,1…), rendue en sortant le résultat | récompense du four | `pop_furnace_xp` (`server/src/orbes.rs`) : valeurs des recettes, rendues en retirant la sortie ou en cassant le four (C7) | `identique` | — |
| Fiole d'expérience : 3 à 11 points | XP en réserve | projectile 9 dans `tick_projs` (`server/src/mobs.rs`) : 3 + 0..4 + 0..4 points ; fiole chez le prêtre (D2) | `identique` | — |
| Raccommodage : 2 points d'usure réparés par point d'XP, sur un objet équipé au hasard | réparer en jouant | `mend` (`server/src/orbes.rs`) : 2 par point, tiré au hasard parmi les objets abîmés tenus, en main gauche ou portés (C7) | `identique` | — |
| Payer des niveaux (table, enclume) : on garde la part du niveau en cours | coût en niveaux | `pay_levels` (`server/src/lib.rs`) | `identique` | — |
| Son de montée tous les 5 niveaux | fêter le palier | `give_xp` (`server/src/lib.rs`) : au passage d'un niveau multiple de 5, un gong de temple dont le volume monte jusqu'au niveau 30 (×0,75), pas plus d'une fois par 5 secondes (G22) | `identique` | — |

## 5. Lit et sommeil

Sources Minecraft : `ServerPlayer.startSleepInBed`, `Player.java` (`SLEEP_DURATION` = 100),
`GameRules.PLAYERS_SLEEPING_PERCENTAGE`, `world/attribute/EnvironmentAttributes.java` (`bed_rule`).
Epicube : `server/src/sommeil.rs` (C10, D5g), futons `dyes::futon` et natte goza `GOZA` (`shared/src/blocks.rs`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Lit : clic droit fixe le point de réapparition, même de jour | base | futon (`lie_down`) ; pas la natte goza, comme le lit de paille | `identique` | — |
| Dormir seulement quand il fait sombre (nuit ou orage) | passer la nuit | de 12 542 à 23 459 ticks, ou pendant l'orage (`sleep_time`) | `identique` | — |
| Pas de sommeil si un monstre est à moins de 8 blocs (5 en hauteur) | sécuriser sa chambre | `monsters_near`, sauf en créatif | `identique` | — |
| Rester couché 100 ticks (5 s) avant que la nuit passe | moment de repos | `SLEEP_TICKS` = 100 (`tick_sleep`) | `identique` | — |
| Pourcentage de joueurs couchés (règle, 100 %) | accord en multijoueur | règle `pourcentage_dormeurs` (`tick_sleep`) | `identique` | — |
| Réveil au lever du jour | — | l'aube du lendemain, et l'averse passe (`tick_sleep`) ; on se relève à côté du futon (`stand_up_spot`) | `identique` | — |
| Lit hors du monde normal : explosion de puissance 5 **avec feu** | piège des autres dimensions | explosion de 5 avec le feu (`sleep`, `server/src/lib.rs`) ; la natte goza s'y défait seulement | `identique` | — |
| Lit trop loin (> 3 blocs), occupé, obstrué | règles de couchage | trois blocs (deux en hauteur) de l'une des deux moitiés, futon occupé, bloc plein au-dessus, chacun avec son message (`lie_down`) | `identique` | — |
| Fantômes : après 3 nuits sans dormir (statistique « temps depuis le repos ») | punir les nuits blanches | makura-gaeshi (D10k, `server/src/mobs/makura.rs`) | `identique` | « Ittan-momen » : drap volant qui fond sur les insomniaques |

## 6. Combat : ce qui reste après la note 04

Le détail (formules, lignes) est dans `notes/04-physique-et-combat.md` § 2.11-2.12 et § 5. Sources Epicube :
`hit_player`, `smash`, `sharp`, `swept` (`server/src/lib.rs`), `attack_with` et `strike` (`server/src/mobs.rs`), `hurt`
(`server/src/blessure.rs`, A3), `shoot`, `throw_held` et `shield_blocks` (`server/src/combat.rs`), dégâts des flèches
dans `tick_projs` (`server/src/mobs.rs`) ; recalés aux lots B1 (bouclier, difficulté) et B2 (flèches, yari, tetsubō).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Charge d'attaque : dégâts × (0,2 + 0,8 t²) | rythme du combat | `charge` (`shared/src/items.rs`) | `identique` | — |
| Bonus d'enchantement × t (linéaire) | Tranchant et charge | `hit_player` : `sharp(ench) × t`, t = racine de la part de charge, donc linéaire (A3) | `identique` | — |
| Critique ×1,5 en retombant, sans sprint | coup sauté | `hit_player` : `crit` (en l'air, en descente, charge > 0,85, sans sprint) | `identique` | — |
| Balayage : 1 + dégâts × n/(n+1) aux voisins | Fauchage | `swept` (`server/src/lib.rs`) | `identique` | — |
| Coup de recul en sprint | repousser | `hit_player` : recul 12,5 au lieu de 7 en courant, + 6 par niveau de Recul | `identique` | — |
| Après un coup en sprint : attaquant ralenti ×0,6 et sprint coupé | contrepartie | le client, au moment d'envoyer `ClientMsg::Hit` ou `ClientMsg::Attack` avec une charge au-dessus de 0,9 : vitesse horizontale × 0,6 et course coupée (`client/src/lib.rs`) (G3) | `identique` | — |
| Recul additif (½ vitesse + recul) | enchaînements | `hurt` (`server/src/blessure.rs`) : vitesse ÷ 2 à l'horizontale plus le recul, la hauteur du recul au sol seulement ; l'explosion s'ajoute à la vitesse entière (G3) | `identique` | — |
| Résistance au recul (netherite 0,1 par pièce) | armure lourde | `armor_steady` (`shared/src/items.rs`) : tamahagane 0,1 par pièce, appliquée dans `hurt` | `identique` | — |
| La difficulté ne change que les dégâts des créatures | JcJ égal | `scale_damage` (`shared/src/rules.rs`) appelée pour les créatures, leurs tirs et explosions (`hurt_player_as`), pas dans `hit_player` (B1) | `identique` | — |
| Invulnérabilité 0,5 s, un coup plus fort passe pour la différence | rythme | `hurt` (`server/src/blessure.rs`) : `inv_t` 0,5 s, `last_dmg` (A3) | `identique` | — |
| Bouclier : actif après 0,25 s | timing de parade | `shield_blocks` (`server/src/combat.rs`) : `block_since` ≥ 0,25 s | `identique` | — |
| Bouclier : pare tout ce qui vient dans ±90° | angle | `shield_blocks` : tout ce qui pousse à moins de 90° du regard (B1) | `identique` | — |
| Bouclier : une hache le baisse 5 s | contre-jeu | `shield_blocks` : `shield_off` 5 s, `ServerMsg::ShieldDown` | `identique` | — |
| Bouclier : usure 1 + ⌊dégâts⌋ si le coup fait ≥ 3, rien sinon | durée du bouclier | `shield_blocks` : ⌊1 + dégâts⌋ dès 3, rien sous 3 (B1) | `identique` | — |
| Bouclier décoré d'une bannière | se distinguer | `shared::nobori::decorate` (D5i) : un bouclier tate sans motifs et une bannière ; il prend le fond et les motifs, garde usure et enchantements, se nomme d'après sa couleur ; l'étoffe se voit sur le pavois | `identique` | — |
| Arc : tension (t² + 2t)/3, tir refusé sous 0,1 | maîtrise de l'arc | `draw_power` (`shared/src/items.rs`), `shoot` (`server/src/combat.rs`) | `identique` | — |
| Arc : flèche à 3 blocs/tick (60 blocs/s) | portée | `ARROW_SPEED` = 60 blocs/s × tension (`server/src/combat.rs`, B2) | `identique` | — |
| Arc : dégâts ⌈vitesse × 2⌉ (6 à fond) + critique aléatoire jusqu'à +5 à pleine tension | puissance | `tick_projs` (`server/src/mobs.rs`) : ⌈vitesse en blocs/tick × 2⌉, critique à pleine tension 0 à ⌊d/2⌋ + 1 en plus comme `nextInt(d/2 + 2)` ; Puissance +0,5/niveau + 0,5 (B2) | `identique` | — |
| Flèche spectrale (Surbrillance 10 s) | repérer | hotaru-ya `items::HOTARU_YA` : quatre cristaux de braise et une ya en font deux ; tirée à l'arc, au dōkyū ou au lanceur, elle fait luire ce qu'elle touche 200 ticks (`HOTARU_TIP`, `server/src/mobs.rs`) (G3) | `identique` | « Hotaru-ya » |
| Arbalète (9 dégâts, charge 1,25 s, Tir multiple, Perforation, fusées) | arme lourde à distance | dōkyū `items::DOKYU`, `shoot` (`server/src/combat.rs`) : 25 ticks à bander, trait à 3,15 blocs/tick toujours critique, Tir multiple, Perforation (D11h), fusées hanabi (D13o) | `identique` | « Dōkyū » |
| Trident : lancer 8, mêlée 9, 250 d'usure | arme marine | yari : mêlée 9 (`items::weapon`), lancer 8 (`shoot`), 250 d'usure (B2) | `identique` | — |
| Lances de 26.3 (7 matières, estoc chargé, enchantement Élan) | allonge | hoko `HOKO_BASE` à `HOKO_GOLD` (`shared/src/items.rs`) : bois, pierre, akagane, fer, or, diamant, tamahagane ; estoc, charge (`server/src/mobs/hoko.rs`), Élan `ench::LUNGE` (D3f) | `identique` | — |
| Masse : +4/bloc jusqu'à 3, +2 jusqu'à 8, +1 au-delà, dès 1,5 bloc ; annule la chute | coup plongeant | tetsubō : `smash_bonus` (`shared/src/items.rs`) 4/2/1 dès 1,5 bloc, sans plafond, Densité (`smash`) ; `hit_player` remet la chute à zéro (B2) | `identique` | — |
| Perle de l'Ender lancée (téléporte, 5 dégâts) | déplacement | `throw_held` (`server/src/combat.rs`) : perle à 1,5 bloc/tick, téléportation et 5 points de choc, 1 s entre deux (D2) | `identique` | — |
| Boule de neige, œuf (lancés) | gêner, faire naître des poussins | `throw_held` : boule de neige et œuf à 1,5 bloc/tick, recul sans dégâts (3 au wanyūdō), un petit sur 8, quatre une fois sur 32 (D2) | `identique` | — |
| Charge de vent (rafale, saut propulsé) | mobilité | kazedama `items::KAZEDAMA` (`throw_held`), rafale `wind_burst`, chute comptée sous la rafale (`wind_floor`) (D10p) | `identique` | « Fūjin-dama » |
| Élytres : 432 d'usure, 1 par seconde de vol | planer | robe hagoromo (`server/src/hagoromo.rs`, 432 d'usure, D13m : portée sur le torse, Solidité, un cran restant, choc contre les murs `fly_into_wall`) | `identique` | — |
| Fusée d'artifice pour accélérer en vol | propulsion | hanabi tenue en vol (`server/src/hanabi.rs`) : s'attache à la robe et la pousse (D13n) | `identique` | « Hanabi » |

## 7. Enchantements

Sources Minecraft : `data/minecraft/enchantment/*.json` (43 fichiers), `tags/enchantment/*`, `EnchantmentHelper`,
`EnchantmentMenu`, `AnvilMenu`, `GrindstoneMenu`. Epicube : `shared/src/ench.rs` (les 43 dans `DEFS`, tirage `select` et
`offers`, `anvil`, `grind`), l'autel et l'enclume dans `server/src/lib.rs` (`shelves`, `altar_offers`, `forge`), les effets
dans `server/src/blessure.rs`, `server/src/combat.rs`, `server/src/mobs.rs` (C8a, C8b ; arbalète en D11h). Les poids de
tirage, niveaux max, prix et incompatibilités des 43 enchantements sont ceux de Minecraft.

### 7.1 La liste

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Tranchant I-V (+0,5 × niv + 0,5) | dégâts | `SHARPNESS`, `sharp` (`server/src/lib.rs`) | `identique` | — |
| Châtiment I-V (+2,5/niv contre morts-vivants) | anti-morts-vivants | `SMITE`, `bonus_vs` avec `undead` (`server/src/lib.rs`), 2,5 par niveau (C8b) | `identique` | « Harai » (purification) |
| Fléau des arthropodes I-V (+2,5/niv, Lenteur IV) | anti-insectes | `BANE_OF_ARTHROPODS`, `bonus_vs` et `arthropod` (`server/src/lib.rs`), lenteur IV de 1,5 à 1 + 0,5 × niv s, effet durable de la créature (`server/src/mobs.rs`, `server/src/mobs/kusuri.rs`) (C8b, G2) | `identique` | « Mushi-barai » |
| Recul I-II | repousser | `KNOCKBACK`, +6 blocs/s par niveau (`server/src/lib.rs`, `server/src/mobs.rs`) | `identique` | — |
| Aura de feu I-II (enflamme 4 s/niv) | brûler la cible | `FIRE_ASPECT`, `set_fire(80 × niv)` pour les joueurs, `m.fire` pour les créatures (C8b) | `identique` | « Kagutsuchi » (dieu du feu) |
| Butin I-III (+1 objet max/niv) | butin des créatures | `LOOTING` via `m.slayer` (`server/src/mobs.rs`), +0 à niv par objet et +1 % de rare par niveau (ex. `gaki::loot`) | `identique` | — |
| Fauchage I-III (ratio n/(n+1)) | balayage | `SWEEPING`, `swept` (`server/src/lib.rs`) | `identique` | — |
| Efficacité I-V (+niv² + 1 de vitesse) | miner vite | `break_time_at` (`shared/src/items.rs`) | `identique` | — |
| Fortune I-III | plus de minerai | `drops_with` (`shared/src/items.rs`) | `identique` | — |
| Toucher de soie | bloc intact | `drops_with`, liste `silky` (`shared/src/items.rs`) | `identique` | — |
| Solidité I-III (outils 1/(n+1) ; armure 60 % + 40 %/(n+1)) | durer | `Client::wear` (`server/src/lib.rs`), usure d'armure dans `server/src/blessure.rs` | `identique` | — |
| Raccommodage (trésor) | réparer par l'XP | `MENDING` (`server/src/orbes.rs`) | `identique` | — |
| Protection I-IV (1 point/niv, 80 % max) | défense | `hurt` (`server/src/blessure.rs`), 4 % par point, 20 points au plus | `identique` | — |
| Protection contre le feu I-IV (2/niv, brûlure raccourcie) | défense feu | `FIRE_PROTECTION` : 2 points/niv (`server/src/blessure.rs`), brûlure −15 %/niv (`Client::set_fire`) (C8b) | `identique` | « Hi-yoke » |
| Protection contre les explosions I-IV (2/niv, recul réduit) | défense explosions | `BLAST_PROTECTION` : 2 points/niv, recul d'explosion −15 %/niv (`server/src/mobs.rs`) (C8b) | `identique` | « Baku-yoke » |
| Protection contre les projectiles I-IV (2/niv) | défense flèches | `PROJECTILE_PROTECTION` : 2 points/niv contre `Dmg::Projectile` (`server/src/blessure.rs`) (C8b) | `identique` | « Ya-yoke » |
| Chute amortie I-IV (3 points/niv) | défense chute | `FEATHER_FALLING`, 3 points/niv (`server/src/blessure.rs`) | `identique` | — |
| Épines I-III (15 %/niv par pièce, 1 à 5 dégâts, +2 d'usure) | renvoyer | `thorns_reply` (`server/src/blessure.rs`) : tirage par pièce, 1 à 5, usure +2 | `identique` | — |
| Apnée I-III | souffle | `RESPIRATION`, souffle usé ÷ (1 + niv) (`server/src/lib.rs`) | `identique` | — |
| Agilité aquatique (minage ×5 sous l'eau) | miner sous l'eau | `AQUA_AFFINITY` annule le ×0,2 de `dig_factor` (`shared/src/items.rs`, `server/src/lib.rs`) (C8b) | `identique` | « Kappa no te » |
| Agilité aquatique « Depth Strider » I-III | nager vite | `DEPTH_STRIDER` : frottement et poussée vers ceux du sol, ⅓ par niveau, moitié hors du fond (`client/src/lib.rs`) (C8b) | `identique` | « Mizugumo » |
| Semelles givrantes I-II (trésor) | marcher sur l'eau gelée | `frost_walk` (`server/src/meteo.rs`), rayon 2 + niv, glace givrée ; pas de dégâts de roche ardente (C8b) | `identique` | « Yuki-onna no ashi » |
| Vitesse des âmes I-III (trésor) | vite sur sable des âmes | `SOUL_SPEED` (`client/src/lib.rs`) : vitesse × (1,3 + 0,105 × niv), usure 4 %/tick (`server/src/lib.rs`) (C8b, G3) | `identique` | « Tamashii-bashiri » |
| Furtivité I-III (trésor, accroupi plus rapide) | discrétion | `SWIFT_SNEAK`, 0,3 + 0,15 × niv (`client/src/lib.rs`) (C8b) | `identique` | « Shinobi-ashi » |
| Puissance I-V | flèches fortes | `POWER`, 2 + 0,5 × niv + 0,5 (`server/src/combat.rs`) | `identique` | — |
| Frappe I-II (recul des flèches) | repousser à distance | `PUNCH`, 0,6 bloc/tick par niveau (`server/src/mobs.rs`) (C8b) | `identique` | « Oshi-ya » |
| Flamme (flèches en feu 5 s) | brûler à distance | `FLAME`, 100 ticks de feu, allume le bloc touché (`server/src/mobs.rs`) (C8b) | `identique` | « Hi-ya » |
| Infinité | flèches gratuites | `INFINITY` (`server/src/combat.rs`) | `identique` | — |
| Chance de la mer I-III | pêche | `LUCK_OF_THE_SEA` (`server/src/peche.rs`) : poissons 85 − n, objets 10 − 2n, trésors 5 + 2n (C8b) | `identique` | « Ebisu no megumi » |
| Appât I-III | pêche plus rapide | `LURE`, −100 ticks par niveau sur l'attente (`server/src/peche.rs`) (C8b) | `identique` | « Esa » |
| Loyauté I-III | trident qui revient | `LOYALTY` : le yari revient à son lanceur (`server/src/mobs.rs`) (C8b) | `identique` | « Chūgi » |
| Impulsion I-III | se propulser dans l'eau | `RIPTIDE`, 3 × (1 + niv) / 4 blocs/tick, mouillé ou sous la pluie (`server/src/combat.rs`) (C8b) | `identique` | « Uzushio » |
| Canalisation | foudre | `CHANNELING`, foudre sur la cible pendant l'orage (`server/src/mobs.rs`) (C8b) | `identique` | « Raijin » |
| Empalement I-V (+2,5/niv contre créatures aquatiques) | arme marine | `bonus_vs` (`server/src/lib.rs`) : +2,5 par niveau contre les créatures de l'eau, l'umigame et les shachi, en mêlée comme pour le yari lancé (G3) | `identique` | « Mori » (harpon) |
| Tir multiple | 3 carreaux | `MULTISHOT`, trois traits à ±10°, trois d'usure (`server/src/combat.rs`) (D11h) | `identique` | « Sanbon-ya » |
| Perforation I-IV | traverser | `PIERCING`, `Proj::pierce` (`server/src/combat.rs`, `server/src/mobs.rs`) (D11h) | `identique` | « Tsuranuki » |
| Charge rapide I-III | recharger vite | `dokyu_charge` : 25 − 5 × niv ticks (`shared/src/items.rs`) (D11h) | `identique` | « Hayagake » |
| Densité I-V (masse) | coup plongeant plus fort | `smash` : +0,5 × niv par bloc de chute (`server/src/lib.rs`) (C8b) | `identique` | « Omoshi » |
| Brèche I-IV (masse, ignore 15 %/niv d'armure) | percer l'armure | `breach`, l'armure retient 15 %/niv de moins (`server/src/blessure.rs`) (C8b) | `identique` | « Kudaki » |
| Rafale de vent I-III (trésor, masse) | rebondir après le coup | `after_blow` (`server/src/mains.rs`) : explosion de vent `wind_blast` de rayon 3,5 au point d'impact, recul 1,2/1,75/2,2, sans casser de blocs ; l'élan du porteur repart de là (C8b, G3) | `identique` | « Fūjin no ibuki » |
| Élan I-III (lances, 26.3) | bond en avant | `lunge` (`server/src/mobs/hoko.rs`) : 0,458 × niv bloc/tick, 4 × niv d'épuisement, faim ≥ 7, 1 d'usure | `identique` | « Tsuki » (estoc) |
| Malédiction du lien | on ne peut plus l'ôter | `BINDING_CURSE`, `bound` (`server/src/mains.rs`) et `slot_key` (`server/src/lib.rs`), sauf en créatif | `identique` | « Noroi no kizuna » |
| Malédiction de disparition | disparaît à la mort | `VANISHING_CURSE`, filtré du butin de mort (`server/src/lib.rs`) | `identique` | « Kamikakushi » |

### 7.2 Table d'enchantement, livres, enclume, meule

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Table d'enchantement (livre, 2 diamants, 4 obsidiennes) | poste d'enchantement | autel, avec le livre depuis D5d (`shared/src/craft.rs`) | `identique` | — |
| Bibliothèques : 15 au plus, anneau à 2 blocs, 2 hauteurs, **air entre la table et l'étagère** | puissance de la table | `shelves` (`server/src/lib.rs`) compte l'anneau sur 2 hauteurs (15 au plus) et exige un bloc remplaçable (air, herbe…) entre l'autel et l'étagère (G22) | `identique` | — |
| Prix des 3 offres : base = 1-8 + ⌊b/2⌋ + 0..b ; max(base/3, 1), base×2/3+1, max(base, 2b) | coût affiché | `offers` (`shared/src/ench.rs`) | `identique` | — |
| Paiement : 1/2/3 lapis et 1/2/3 niveaux, niveau requis = prix affiché | payer | gunjō (D5d), dans une case qui ne prend que lui ; un seul objet à enchanter (`server/src/lib.rs`, `enchant` et `click`) | `identique` | — |
| Un enchantement montré par offre | indice | `Offer::shown` (`shared/src/ench.rs`) | `identique` | — |
| Choix : enchantabilité de la matière (bois 15, pierre 5, fer 14, or 22, diamant 10, netherite 15, cuir 15…), ±15 %, fenêtres coût min/max par niveau, bonus (niv + 1)/50 puis ÷2 | qualité des tirages | `select` et `enchantability` (`shared/src/ench.rs`) : enchantabilité, ±15 %, fenêtres `min_cost`/`max_cost`, suivants tant que 50 tire sous le niveau, ÷2 ; un de moins sur un livre (C8a) | `identique` | — |
| Graine d'enchantement changée après chaque enchantement | pas de relance gratuite | `xp_seed` (`server/src/lib.rs`) | `identique` | — |
| Livre et livre enchanté (table, coffres, bibliothécaire) | stocker un enchantement | livre (`BOOK`) à l'autel, makimono (`MAKIMONO`) ; `random_any` (coffres), `with_levels` (pêche), `tradeable_book` (shoshi) (`shared/src/ench.rs`) (C8a) | `identique` | « Makimono » : rouleau enchanté |
| Brillance des objets enchantés, infobulle | reconnaître | reflet des cases et liste des enchantements dans l'infobulle (`client/src/hud.rs`) | `identique` | — |
| Enclume : objet + objet identique **ou** objet + livre | combiner | `anvil` (`shared/src/ench.rs`) : objet pareil ou makimono (C8a) | `identique` | — |
| Enclume : coût = Σ (coût d'enclume × niveau) + pénalité 2ⁿ−1 + réparation (+1 par incompatible) | prix croissant | `anvil` : `DEFS[..].anvil` × niveau (÷2 depuis un makimono), `repair_cost` 2ⁿ−1 des deux côtés, +2 de réparation, +1 par incompatible (C8a) | `identique` | — |
| Enclume : « Trop cher ! » à 40 niveaux (survie) | plafond | `anvil` refuse à 40 et plus hors créatif ; « Trop cher ! » affiché (`client/src/hud.rs`) (C8a) | `identique` | — |
| Enclume : renommer (1 niveau, 50 caractères) | nommer son arme | `Stack::name` et `server/src/nafuda.rs` (G7) : 50 caractères, effacé par un nom vide, le nom de l'arme dans les messages de mort | `identique` | « Nom calligraphié au pinceau » |
| Enclume : réparer avec le matériau (25 % par unité) | réparer sans sacrifier | `anvil` : un quart de l'usure max par unité, 1 niveau par unité (`repair_item`) (C8a) | `identique` | même règle (lingot, tamahagane, bambou…) |
| Enclume : réparer par sacrifice (+12 % de bonus) | réparer | `anvil` (`shared/src/ench.rs`), usures additionnées + 12 % | `identique` | — |
| Enclume abîmée : 12 % de chance par usage (3 états puis casse) | coût caché | `forge` (`server/src/lib.rs`) : 12 %, meta 0 → 1 → 2 puis casse (C8a) | `identique` | — |
| Meule : retire les enchantements (sauf malédictions), rend de l'XP, répare deux objets (+5 %) | désenchanter | meule toishi `grind`, `grind_xp` (`shared/src/ench.rs`) : ôte tout sauf les malédictions, rend l'expérience en hitodama, réunit deux objets pareils (+5 %), efface les passages à l'enclume ; un makimono vidé redevient un livre (C8) | `identique` | — |
| Réparation à l'établi : deux objets usés, +5 %, enchantements perdus | réparer simple | `result` (`shared/src/craft.rs`) | `identique` | — |

## 8. Effets de statut

Sources Minecraft : `world/effect/MobEffects.java` (40 effets), `*MobEffect.java`. Epicube : `shared/src/effects.rs` (les 40
effets avec niveau, durée et effet caché dessous, `Effects::add` selon la règle de Minecraft ; facteurs `speed_factor`,
`dig_factor`, `melee_bonus`, `resistance_keep`, `max_hp`…), leur action par tick dans `server/src/lib.rs`, `give_effect`
et `clear_effects` dans `server/src/blessure.rs`, les remèdes dans `server/src/remedes.rs` (A3, C9, C16). Les créatures
portent leurs effets durables (`server/src/mobs/kusuri.rs`, G2).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Système d'effets (durée, niveau, icône, particules, « le plus fort l'emporte ») | socle | `Effects`, `Effect::update` avec l'effet caché dessous (`shared/src/effects.rs`), icônes et noms (`client/src/hud.rs`) (A3) | `identique` | — |
| Lait : efface tous les effets | remède | seau de lait (D9e), `clear_effects(id, None)` (`server/src/blessure.rs`) | `identique` | — |
| Vitesse (+20 %/niv) | courir | `speed_factor` (`shared/src/effects.rs`), appliqué au pas (`client/src/lib.rs`) | `identique` | « Kaze no ashi » |
| Lenteur (−15 %/niv) | entraver | `speed_factor` | `identique` | « Namari » |
| Célérité (+10 %/niv d'attaque, +20 %/niv de minage) | travailler vite | `dig_factor` : minage +20 %/niv ; `attack_speed` : cadence +10 %/niv (`items::charge`, serveur et viseur du client) (G2) | `identique` | — |
| Fatigue de minage (×0,3^niv) | gêner le minage | `dig_factor` : ×0,3^(niv) ; `attack_speed` : cadence −10 %/niv (G2) | `identique` | — |
| Force (+3 dégâts/niv) | frapper fort | `melee_bonus` (`shared/src/effects.rs`) | `identique` | « Oni-chikara » |
| Soin instantané (4 × 2^niv PV) | soigner | `give_effect`, `apply_effect` (`server/src/blessure.rs`, `server/src/remedes.rs`), inversé pour les morts-vivants | `identique` | « Iyashi » |
| Dégâts instantanés (6 × 2^niv) | blesser | `give_effect`, `apply_effect`, `mob_effect` | `identique` | « Tatari » |
| Saut amélioré (+0,1 saut, +1 bloc de chute sûre /niv) | sauter haut | `jump_bonus` (`client/src/lib.rs`), `safe_fall_bonus` (`server/src/lib.rs`) | `identique` | « Tengu no hane » |
| Nausée (écran qui ondule) | désorienter | `NAUSEA` : image tordue et tournante, montée en 7,5 s (`client/src/lib.rs`) ; fugu, kanketsu (C16) | `identique` | « Memai » |
| Régénération (1 PV toutes les 50 >> niv ticks) | se soigner | `acts_now` 50 >> niv (`shared/src/effects.rs`), +1 PV (`server/src/lib.rs`) | `identique` | — |
| Résistance (−20 %/niv) | encaisser | `resistance_keep` (`server/src/blessure.rs`) | `identique` | « Kongō » |
| Résistance au feu | lave, feu | `FIRE_RESISTANCE` : aucune blessure de feu (`server/src/blessure.rs`) | `identique` | « Hi-yoke » |
| Respiration aquatique | souffle illimité | `breathes_water` (`shared/src/effects.rs`) ; carapace de kappa | `identique` | « Kappa no kokyū » |
| Invisibilité | se cacher | `INVISIBILITY` annoncée aux autres (`act::VEIL`), repérage à 0,7 × armure (`server/src/mobs.rs`) (C16) | `identique` | « Kakure-mino » |
| Cécité | aveugler | `BLINDNESS`, brouillard (`client/src/lib.rs`, `client/src/hud.rs`) | `identique` | « Yami-me » |
| Vision nocturne | voir la nuit | `NIGHT_VISION` (`client/src/lib.rs`) | `identique` | « Neko-me » |
| Faim (+0,005 × (niv+1) d'épuisement par tick = 0,1/s au niv I) | affamer | `HUNGER`, 0,005 × (niv + 1) par tick (`server/src/lib.rs`) | `identique` | — |
| Faiblesse (−4 dégâts) | affaiblir | `melee_bonus` | `identique` | « Nukegara » |
| Poison (1 PV / 25 >> niv ticks, ne tue pas) | empoisonner | `acts_now` 25 >> niv, s'arrête à 1 PV (`server/src/lib.rs`) ; fugu Poison II | `identique` | — |
| Wither (1 PV / 40 >> niv ticks, peut tuer) | dessécher | `WITHER` 40 >> niv, `Dmg::Wither` (`server/src/lib.rs`) | `identique` | « Kare » |
| Bonus de vie (+4 PV max/niv) | vie en plus | `max_hp`, retour au plafond à la fin (`server/src/lib.rs`) (C16) | `identique` | « Inochi no tama » |
| Absorption (+4 PV dorés/niv) | bouclier de vie | `give_effect` : `absorb` = 4 × (niv + 1) (`server/src/blessure.rs`) | `identique` | « Kintsugi » |
| Saturation (+niv+1 faim et saturation par tick) | rassasier | `SATURATION` : +n faim, +2n saturation par tick (`server/src/lib.rs`) | `identique` | « Hara-hachi » |
| Surbrillance | voir à travers les murs | `GLOWING`, silhouette à travers les murs (`act::GLOW`) (C16) | `identique` | « Hotaru » |
| Lévitation (monte de 0,05 × (niv+1)) | soulever | `LEVITATION`, 1 bloc/s par niveau, approche ×0,8 (`client/src/lib.rs`) ; empêche le vol à la robe | `identique` | « Fuyū » |
| Chance (+1) / Malchance (−1) | qualité du butin | chance à la pêche = Chance − Malchance + Chance de la mer (`server/src/peche.rs`, `fishing_loot`), poids bornés à 0 (G2) | `identique` | — |
| Chute lente (gravité plafonnée à 0,01, pas de dégâts de chute) | planer | `SLOW_FALLING` : pesanteur 0,01 en descente (`client/src/lib.rs`, `kusuri::fall` pour les créatures), `fall_peak` remis à chaque pas (`on_pos`) : aucun dégât de chute (G2) | `identique` | — |
| Force du conduit | respirer, voir et miner sous l'eau | `CONDUIT_POWER` : souffle (`breathes_water`), minage comme la célérité (`dig_factor`), vision claire (`client/src/lib.rs`), donné par le kanju (D15d) | `identique` | « Ryūgū no kago » |
| Grâce du dauphin | nager vite | `DOLPHINS_GRACE`, frottement de l'eau 0,96 (`client/src/lib.rs`) (D9r) | `identique` | « Iruka no megumi » |
| Mauvais présage | déclenche un raid | `BAD_OMEN` → Présage de raid au village (`server/src/mobs/raid.rs`) (D11k) | `identique` | « Daikyō » |
| Héros du village (−30 % −6,25 %/niv sur les prix) | récompense du raid | `HERO_OF_THE_VILLAGE` 48 000 ticks à la victoire, prix (`trade::Offer::price`), présents (D11k) | `identique` | « Eiyū no mamori » |
| Obscurité (pulsations) | angoisse | `DARKNESS` 260 ticks, `darkness_around` (`server/src/sasayaki.rs`), assombrissement pulsé (`client/src/lib.rs`) | `identique` | « Kurayami » |
| Présage d'épreuve | chambres d'épreuve plus dures | `TRIAL_OMEN` (`server/src/shiren.rs`) | `identique` | « Shiren no kizashi » |
| Présage de raid (30 s avant le raid) | compte à rebours | `RAID_OMEN` 600 ticks, le raid à son terme (D11k) | `identique` | « Ikusa no kizashi » |
| Chargé de vent (rafale à la mort) | effet de potion | `WIND_CHARGED` (« Souffle de Fujin ») : à la mort, rafale de 3 à 5 à mi-hauteur, recul de kazedama (`death_fx`, `wind_blast`) (G2) | `identique` | « Fūjin no ibuki » |
| Tissage (toiles à la mort) | effet de potion | `WEAVING` (« Fil de jorogumo ») : à la mort, 2 ou 3 toiles en 15 essais dans le cube de 3 autour, sur un dessus plein ; pas sans `mobGriefing` sauf pour un joueur (`death_fx`) (G2) | `identique` | « Jorōgumo no ito » |
| Suintement (2 slimes à la mort) | effet de potion | `OOZING` (remède nuppeppō) : à la mort, 2 nuppeppō moyens, moins s'il y en a trop à 2 blocs (`maxEntityCramming`) ; le nuppeppō ne le prend pas (`death_fx`) (G2) | `identique` | « Nuppeppō » |
| Infesté (poissons d'argent 10 %) | effet de potion | Mushi-tsuki : 1 ou 2 ishi-mushi, une blessure sur dix, joueurs (`server/src/mobs/mushi.rs`, D10j) et créatures sauf l'ishi-mushi (`kusuri_hurt`, G2) | `identique` | « Mushi-tsuki » |
| Souffle du nautile (26.3) | respirer en montant un nautile | effet `BREATH` « Souffle de l'ōmugai » donné au cavalier de l'ōmugai (D9t) | `identique` | « Umigame no iki » |
| Balise : 6 effets autour d'une pyramide (Vitesse, Célérité, Résistance, Saut, Force, Régénération) | effets de base | phare tōrō (`shared/src/toro.rs`, `server/src/toro.rs`) : pyramide de 4 étages, portée 10 × niv + 10, toutes les 80 ticks pour 9 + 2 × niv s, second pouvoir au niveau 4, paiement fer, or, koban, diamant, tamahagane | `identique` | « Tōrō » |
| Conduit (Force du conduit en mer) | base sous-marine | kanju (`shared/src/kanju.rs`, `server/src/kanju.rs`) : cadre de 42 places, 16 blocs par 7 pierres, 260 ticks, 4 dégâts au monstre mouillé à 8 blocs (D15d) | `identique` | « Kanju » |
## 9. Alambic et potions

Sources Minecraft : `world/item/alchemy/Potions.java` (48 entrées), `data/minecraft/recipe/brewing/` (279 recettes),
`BrewingStandBlockEntity` (20 s, poudre de blaze = 20 usages). Epicube (C9) : les 46 remèdes et leurs recettes
dans `shared/src/potion.rs` (`DEFS`, `mix`, `brew`, `splashed`, `divided`), l'alambic yakuen, les fioles
éclatantes, la brume et les ya enduites dans `server/src/remedes.rs` (`tick_brewers`, `tick_clouds`). Les créatures
gardent les effets reçus (`mob_effect`, `server/src/mobs/kusuri.rs`, G2).
Durées : 3 min / 8 min (longue) / 1 min 30 (forte) sauf mention.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Alambic : 3 fioles, 20 s par infusion, carburant poudre de blaze (20 infusions) | fabriquer les potions | alambic yakuen, `tick_brewers` (`server/src/remedes.rs`) : 3 fioles, `BREW_TICKS` 400, poudre de braise = `FUEL_USES` 20 (G47), l'infusion ne part que si elle change une fiole (C9) | `identique` | « Yakuen » |
| Fiole d'eau (remplie à l'eau, au chaudron) | base | tokkuri rempli à l'eau (`fill_tokkuri`) et au chaudron (`server/src/chaudron.rs`) (C9) | `identique` | « Tokkuri » |
| Base « maladroite » (verrue du Nether) | point de départ | infusion de reishi, `mix(REISHI, WATER)` (`shared/src/potion.rs`) (C9) | `identique` | « Infusion de reishi » |
| Potions banale / épaisse (ratées) | impasse | eau trouble et eau trouble épaisse (`MUNDANE`, `THICK`) | `identique` | « Eau trouble » |
| Prolonger (poudre de redstone, ×8/3) | durée | poudre volt (`ing::EXTEND`), 3 600 → 9 600 ticks | `identique` | poudre de reiseki |
| Renforcer (pierre lumineuse, niveau II, durée ÷2) | puissance | mousse lumineuse (`ing::AMPLIFY`), niveau II, 1 800 ticks | `identique` | — |
| Inverser (œil d'araignée fermenté) | corrompre | œil de tsuchigumo fermenté (`ing::CORRUPT`), mêmes inversions | `identique` | « œil de tsuchigumo fermenté » |
| Potion jetable (poudre à canon) | toucher les autres | fiole éclatante aux spores (`ing::SPLASH`, `splashed`) : 0,5 bloc/tick, 4 blocs, intensité 1 − d/4, l'eau éteint ; les créatures gardent l'effet (`mob_effect`, G2) | `identique` | — |
| Potion persistante (souffle du dragon, nuage) | zone | fiole de brume au souffle de Ryūjin (`ing::LINGER`, `tick_clouds`) : rayon 3, 30 s, ¼ de la durée, −0,5 par usage ; les créatures gardent l'effet (G2) | `identique` | — |
| Flèches à effet (potion persistante + 8 flèches, durée ÷8) | tir à effet | ya enduites (8 ya autour d'une fiole de brume, `divided(…, 8)`), sur les joueurs et les créatures (G2) | `identique` | — |
| Vision nocturne (carotte dorée) 3/8 min | voir la nuit | remède neko-me au daikon doré, 3 600 / 9 600 ticks | `identique` | « Neko-me » |
| Invisibilité (vision nocturne + œil fermenté) 3/8 min | se cacher | remède kakure-mino, 3 600 / 9 600 ticks | `identique` | « Kakure-mino » |
| Saut (patte de lapin) 3/8 min, II 1 min 30 | sauter | remède du tanuki, patte d'usagi (C9, D9d) | `identique` | — |
| Résistance au feu (crème de magma) 3/8 min | lave | remède de braise à la crème de braise, 3 600 / 9 600 ticks | `identique` | « crème de braise » |
| Rapidité (sucre) 3/8 min, II 1 min 30 | vitesse | remède kuromitsu, 3 600 / 9 600, II 1 800 ticks | `identique` | sucre noir « kuromitsu » |
| Lenteur (saut/rapidité + œil fermenté) 1 min 30/4 min, IV 20 s | entraver | remède de lenteur, 1 800 / 4 800, IV 400 ticks | `identique` | — (inversion) |
| Maître tortue (carapace) Lenteur IV + Résistance III 20 s | forteresse | remède du kappa à la carapace de kappa : Lenteur IV + Résistance III 400 ticks, long 800, fort VI + IV | `identique` | « Kappa » |
| Respiration aquatique (poisson-globe) 3/8 min | sous l'eau | remède du fugu, 3 600 / 9 600 ticks | `identique` | — |
| Soin (pastèque scintillante) 4 PV, II 8 PV | soigner | remède iyashi à la kabocha dorée (`INSTANT_HEALTH`, 4 × 2^niveau) | `identique` | « Iyashi » |
| Dégâts (soin/poison + œil fermenté) 6, II 12 | blesser | remède tatari (`INSTANT_DAMAGE`, 6 × 2^niveau) | `identique` | « Tatari » |
| Poison (œil d'araignée) 45 s/1 min 30, II 21,6 s | empoisonner | poison de tsuchigumo, 900 / 1 800, II 432 ticks | `identique` | — |
| Régénération (larme de ghast) 45 s/1 min 30, II 22,5 s | soin lent | remède des larmes (larme de yūrei), 900 / 1 800, II 450 ticks | `identique` | — |
| Force (poudre de blaze) 3/8 min, II 1 min 30 | frapper | remède oni-chikara à la poudre de braise (G47), 3 600 / 9 600, II 1 800 ticks | `identique` | « Oni-chikara » |
| Faiblesse (œil fermenté seul) 1 min 30/4 min | affaiblir | remède de faiblesse, 1 800 / 4 800 ticks | `identique` | — |
| Chance (créatif seulement) 5 min | butin | remède maneki, 6 000 ticks, hors des recettes | `identique` | « Maneki » |
| Chute lente (membrane de fantôme) 1 min 30/4 min | planer | remède du voile (voile de makura-gaeshi, D10k), 1 800 / 4 800 ticks | `identique` | — |
| Chargé de vent, Tissage, Suintement, Infesté (tige de breeze, toile, bloc de slime, pierre) 3 min | effets à la mort | les quatre remèdes (3 600 ticks) : manche de kama `KAMA_E`, toile, bloc de mochi, pierre ; rafale, toiles, nuppeppō et ishi-mushi (`server/src/mobs/kusuri.rs`, `server/src/mobs/mushi.rs`) (G2) | `identique` | — |
| Bouteille sinistre (Mauvais présage I-V, 100 min) | lancer un raid | fiole du mauvais présage (`items::OMINOUS_BOTTLE`, force dans `art`), laissée par le chef hors raid | `identique` | tokkuri laqué au masque d'oni |

## 10. Nourriture

Sources Minecraft : `world/food/Foods.java`, `world/item/component/Consumables.java`. Epicube : `meal`,
`food_effects`, `always_edible`, `eat_time` et `leftover` (`shared/src/items.rs`), `eat` (`server/src/farm.rs`). Les aliments propres à Epicube (edamame 5/6, tofu 4/4,8, sushi 5/6, tamagoyaki
4/4,8, bento 12/14,4, kabocha rôtie 5/6, riz cuit 3/3,6, thé vert 1/1,2) tiennent les rôles d'aliments Minecraft
absents ; ils sont rappelés dans la dernière colonne quand ils conviennent.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Pomme 4 / 2,4 | nourriture de départ | pomme, `meal` (`shared/src/items.rs`) | `identique` | — |
| Pain 5 / 6 | aliment de base | onigiri (`BREAD`) | `identique` | — |
| Carotte 3 / 3,6 | légume | carotte | `identique` | — |
| Bœuf cru 3 / 1,8 ; cuit 8 / 12,8 | viande | viande crue / cuite (`RAW_MEAT`, `COOKED_MEAT`) | `identique` | — |
| Côtelette crue 3 / 1,8 ; cuite 8 / 12,8 | viande | même viande (sanglier) | `identique` | — |
| Poulet cru 2 / 1,2 (Faim 30 s, 30 %) ; cuit 6 / 7,2 | volaille | grue crue 2 / 1,2 (Faim 30 s, 30 %, `food_effects`) / yakitori 6 / 7,2 | `identique` | — |
| Mouton cru 2 / 1,2 ; cuit 6 / 9,6 | viande | mouton cru et grillé du tanuki (`RAW_MUTTON`, `COOKED_MUTTON`, G8) | `identique` | — |
| Lapin cru 3 / 1,8 ; cuit 5 / 6 | viande | Usagi cru 3 / 1,8, grillé 5 / 6 (D9d) | `identique` | — |
| Morue crue 2 / 0,4 ; cuite 5 / 6 | poisson | saba cru 2 / 0,4 ; saba grillé 5 / 6 (D9b) | `identique` | — |
| Saumon cru 2 / 0,4 ; cuit 6 / 9,6 | poisson | sake cru / sake grillé (D9b) | `identique` | — |
| Poisson tropical 1 / 0,2 | pêche | Nettaigyo `NETTAIGYO` 1 / 0,2 (D9c) | `identique` | — |
| Poisson-globe 1 / 0,2 : Poison II 60 s, Faim III 15 s, Nausée 15 s | piège | fugu 1 / 0,2 : Poison II 60 s, Faim III 15 s, Nausée 15 s à coup sûr (`food_effects`) | `identique` | — |
| Chair putréfiée 4 / 0,8 (Faim 30 s, 80 %) | dernier recours | chair putréfiée 4 / 0,8, Faim I 30 s à 80 % (`food_effects`) | `identique` | — |
| Œil d'araignée 2 / 3,2 (Poison 5 s) | ingrédient | œil de tsuchigumo (`SPIDER_EYE`) : se mange, 2 / 3,2 et Poison 5 s (G7) | `identique` | — |
| Ragoût de champignons 6 / 7,2 (bol rendu) | soupe | soupe miso et kinoko-jiru 6 / 7,2, bol rendu (`leftover`) | `identique` | — |
| Ragoût de lapin 10 / 12 | gros repas | nabe 10 / 12 | `identique` | — |
| Soupe de betterave 6 / 7,2 | soupe | kabu-jiru 6 / 7,2, bol rendu (D6g) | `identique` | — |
| Ragoût suspect (effet selon la fleur) | effet choisi | ayashii-jiru (`shared/src/ayashi.rs`, G7) : l'effet de sa fleur | `identique` | — |
| Betterave 1 / 1,2 | légume | kabu 1 / 1,2 (D6g) | `identique` | — |
| Pomme de terre 1 / 0,6 ; cuite 5 / 6 ; empoisonnée 2 / 1,2 (Poison 60 %) | légume | soja 1 / 0,6, edamame 5 / 6, soja noirci 2 / 1,2 (Poison I 5 s, 60 %, D6g) | `identique` | — |
| Carotte dorée 6 / 14,4 | meilleure saturation | daikon doré (`GOLDEN_DAIKON`) : se mange 6 / 14,4 (G7), et sert à la vision nocturne | `identique` | daikon doré comestible 6 / 14,4 |
| Tranche de pastèque 2 / 1,2 | fruit | tranche de suika 2 / 1,2 (D6g) | `identique` | — |
| Tarte à la citrouille 8 / 4,8 | gâteau | tarte au kabocha 8 / 4,8 (D6g) | `identique` | — |
| Gâteau (bloc, 7 parts de 2 / 0,4) | repas partagé | kagami-mochi (`shared/src/kagami.rs`, D16k) : bloc de 7 parts de 2 / 0,4, bougie, seaux vides rendus | `identique` | « Kagami-mochi » |
| Cookie 2 / 0,4 | en-cas | biscuit au kakao `KUKKI` 2 / 0,4 (`meal`) | `identique` | — |
| Algue séchée 1 / 0,6 (mangée en 0,8 s) | en-cas rapide | nori 1 / 0,6, mangée en 0,8 s (`meal`, `eat_time`) | `identique` | — |
| Baies sucrées 2 / 0,4 ; baies lumineuses 2 / 0,4 | cueillette | baies de kokemomo 2 / 0,4 (D6g), fruit de hozuki 2 / 0,4 (D6f) | `identique` | — |
| Fruit de chorus 4 / 2,4, toujours comestible, téléporte (8 blocs, 16 essais) | fuite | pêche céleste 4 / 2,4, mangeable le ventre plein (`items::always_edible`), `blink` 16 essais ±8 (`server/src/realms.rs`) | `identique` | — |
| Pomme dorée 4 / 9,6 : Régénération II 5 s, Absorption I 2 min | soin de combat | kin-ringo `KIN_RINGO` 4 / 9,6 : Régénération II 5 s, Absorption I 2 min, mangeable le ventre plein (`food_effects`, D10l) | `identique` | — |
| Pomme dorée enchantée : Régénération II 20 s, Absorption IV 2 min, Résistance et Résistance au feu 5 min | trésor | kin-ringo bénie `KIN_RINGO_KAMI` : Régénération II 20 s, Absorption IV 2 min, Résistance et Résistance au feu 5 min (`food_effects`, D10l), tombeaux et temples | `identique` | — |
| Fiole de miel 6 / 1,2, retire le Poison | soin du poison | hachimitsu 6 / 1,2, bu en 2 s, retire le Poison, rend le tokkuri, pile de 16 (`eat` dans `server/src/farm.rs`, `leftover`) | `identique` | — |
| Seau de lait (efface les effets) | remède | seau de lait (D9e) | `identique` | — |
| Aliments des animaux (blé, graines, carottes…) pour l'élevage | élever | aliments par espèce `mobs::food` et `tempts` (`shared/src/mobs.rs`), `breed_cycle` (`server/src/mobs.rs`) | `identique` | — (détail dans la note créatures) |

## 11. Inventaire

Sources Minecraft : `world/entity/player/Inventory.java`, `world/inventory/AbstractContainerMenu.java` (clics,
glisser, double-clic). Epicube : `Client.inv`/`armor`/`offhand`, `click`, `slot_click`, `drop_selected`, `tick_drops`
(`server/src/lib.rs`), messages `SlotKey`, `Collect`, `Spread`, `CloneSlot`, `PickItem` (`shared/src/proto.rs`),
`client/src/hud.rs` (C6, F6).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| 36 cases : 27 de sac + 9 de barre rapide | porter | `inv: [None; 36]` | `identique` | — |
| 4 cases d'armure + personnage affiché | s'équiper | `armor: [None; 4]`, `draw_doll` (`client/src/hud.rs`) | `identique` | — |
| Main secondaire (bouclier, torche, totem, carte, nourriture) | deux objets en main | main gauche `Client.offhand` (`server/src/lib.rs`) : sauvegardée, perdue à la mort, vue des autres ; clic droit de la droite puis de la gauche (pose, repas, bouclier, arc, armure), flèches de la gauche d'abord (C6) | `identique` | « Hidari-te » |
| Échanger les mains (touche F) | jongler | `ClientMsg::SwapHands` à la touche `F` (C6) | `identique` | — |
| Piles de 64 | stockage | `max_stack` (`shared/src/items.rs`) | `identique` | — |
| Piles de 16 (œufs, perles, boules de neige, seau vide, panneaux, bannières, miel) | objets encombrants | kunai, œuf, perle, boule de neige, seau vide, miel hachimitsu, natte goza, bannières nobori, kanban et ema à 16 (`shared/src/items.rs`, `max_stack`) | `identique` | — |
| Piles de 1 (outils, armes, armures, soupes, seaux pleins, lit) | — | `max_stack` (`shared/src/items.rs`) : outils, armes, armures (usure), soupes, seaux pleins, futons, fioles | `identique` | — |
| Clic gauche/droit, moitié de pile, poser un seul objet | manipuler | `slot_click` | `identique` | — |
| Maj + clic : vers l'autre zone (et vers four/coffre) | ranger vite | `click` avec `shift` (`server/src/lib.rs`), vers les fours, coffres et ateliers | `identique` | — |
| Glisser en maintenant (répartir également / un par case) | répartir | `ClientMsg::Spread` (partage égal, un par case, pile pleine en créatif), `ui_drag` (`client/src/hud.rs`) (C6) | `identique` | — |
| Double-clic : regrouper toutes les piles semblables | regrouper | `ClientMsg::Collect`, piles entamées d'abord (C6) | `identique` | — |
| Touches 1-9 sur une case : échange avec la barre rapide | ranger vite | `ClientMsg::SlotKey` (1 à 9, et `F` pour la main gauche) (C6) | `identique` | — |
| Clic molette : choisir le bloc visé (créatif / survie) | construire vite | pipette `items::pick`, `pick_item` (`server/src/lib.rs`), `ClientMsg::PickItem` ; `CloneSlot` en créatif dans les fenêtres (C6, F6) | `identique` | — |
| Jeter (Q, Ctrl+Q pour la pile) | jeter | touche `jeter` (Q physique, réglable, `client/src/controls.rs`), Ctrl pour la pile, `drop_selected` ; `ThrowSlot` dans les fenêtres (C6) | `identique` | — |
| Ramassage automatique, délai de 2 s pour ce qu'on jette | récolter | `tick_drops` (`server/src/lib.rs`) : pris quand la boîte du joueur, élargie d'un bloc (½ en hauteur), touche l'objet ; l'objet jeté (`drop_selected`) attend 2 s, celui d'un bloc cassé ½ s (G3) | `identique` | — |
| Fusion des objets au sol proches | moins d'entités | `tick_drops` (`server/src/lib.rs`) : tous les 2 ticks, deux piles pareilles à moins d'un demi-bloc de côté se réunissent, la petite dans la grande, âge le plus jeune et délai le plus long ; le feu (1 par tick) et la lave (4) consument un objet de 5 PV, sauf le tamahagane (G3) | `identique` | — |
| Sac (bundle, 64 « poids ») | trier en voyage | kinchaku et ses 16 couleurs (`shared/src/kinchaku.rs`, 64 parts de poids, G7) | `identique` | — |
| Coffre de l'Ender (27 cases personnelles partagées) | stockage portable | shinbitsu (`shared/src/shinbitsu.rs`) : 27 cases à chaque joueur, les mêmes dans tous les shinbitsu et tous les mondes, huit obsidiennes autour d'une perle | `identique` | « Shinbitsu » |
| Inventaire créatif (onglets, recherche, barres sauvegardées) | créer | palette (`App::palette`, `client/src/hud.rs`) en treize onglets (G13, G24, `shared/src/creatif.rs` : construction, blocs colorés, nature, blocs utiles, karakuri, outils, combat, cuisine et remèdes, ingrédients, recherche, ema d'invocation, barres sauvegardées, objets d'opérateur), l'inventaire toujours à côté ; recherche par mots dans le nom, sans accents ; barres gardées (C / X + chiffre, G16) et leur onglet, d'où l'on prend la pile telle quelle (`CreativeCursor`) | `identique` | — |
| Infobulles (nom, enchantements, armure) | lire | `draw_window` (`client/src/hud.rs`) : nom, enchantements, maki-e, motifs, armure et robustesse | `identique` | — |

Remarque : Minecraft n'a **pas** de tri automatique de l'inventaire ; il n'y a rien à reproduire.

## 12. Fabrication et livre de recettes

Sources Minecraft : `data/minecraft/recipe/*.json` (1 764 recettes : 827 avec forme, 375 sans forme, 33
transmutations, 18 spéciales…), `RecipeBookMenu`. Epicube : `shared/src/craft.rs` (`builtin`, `match_grid`, `result`,
familles d'ingrédients `ANY_*`/`LOGS_OF`), liste des recettes `recipe_list` (`client/src/hud.rs`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Grille 2×2 dans l'inventaire | fabriquer partout | cases 0, 1, 3, 4 de la grille en `Win::Inventory` (`server/src/lib.rs`), `client/src/hud.rs` | `identique` | — |
| Grille 3×3 à l'établi | fabriquer tout | `Win::Table` | `identique` | — |
| Recettes avec forme, n'importe où dans la grille, miroir | logique de fabrication | `match_grid` (`shared/src/craft.rs`) : cadrage sur les cases pleines, essai en miroir | `identique` | — |
| Recettes sans forme (375 : teintures, livres, soupes…) | ingrédients en vrac | `Recipe.shapeless`, `add_any` et `add_variant`, comparées par `same_set` (`shared/src/craft.rs`) | `identique` | — |
| Ingrédients par groupe (« n'importe quelle planche ») | souplesse | 16 familles (`ANY_PLANKS`, `ANY_LOG`, `ANY_WOOD_SLAB`, `ANY_STONE`, `LOGS_OF` + essence), mêlables, par `fits` | `identique` | — |
| Recettes spéciales (teinture d'armure, feux d'artifice, copie de livre et de carte, bannières, bouclier décoré, flèches à effet) | personnaliser | `result` : réparation, copie de bannière (D5h), bouclier paré (D5i), copie du soshi (D8f), copie et agrandissement de l'ezu (D14b), jarre haniwa, hanabi, ya enduites, jūbako reteint, teinture du cuir et de l'armure d'ōkami au mélange des teintures (G7, `somekawa::craft`) | `identique` | teinture « aizome » du cuir |
| Maj + clic sur le résultat : fabriquer le plus possible | série | `click` avec `shift` sur `SlotRef::CraftOut` (`server/src/lib.rs`) | `identique` | — |
| Livre de recettes : recettes débloquées par progrès, filtre « fabricable », clic qui **remplit la grille** | apprendre | recueil de recettes (G13, `shared/src/recueil.rs`, `server/src/recueil.rs`) : on apprend une recette en tenant l'un de ses ingrédients ou en la fabriquant, `recueil/<compte>.json` ; cinq onglets (toutes, équipement, construction, divers, karakuri), filtre « fabricables », molette ; un clic rend la grille à l'inventaire puis la remplit d'un jeu de plus, Maj d'autant de jeux que possible (`ClientMsg::FillGrid`) ; sans de quoi la faire, la recette se dessine en filigrane dans la grille vide ; bannière « Nouvelles recettes » | `identique` | « Recueil de recettes » |
| Règle « fabrication limitée » (seulement les recettes connues) | progression | règle `fabrication_limitee` (`LIMITED_CRAFTING`) : la grille ne donne rien d'une recette absente du recueil (les recettes spéciales, réparer ou copier, restent permises, comme dans Minecraft) (G13) | `identique` | — |
| Nombre de recettes : 1 764 | richesse | recompté le 7 décembre 2026 (G103) : 3 425 entrées d'atelier (951 en forme ; les variantes d'essence, de teinte et de pierre dépliées une à une), 155 cuissons au four, 48 au tatara (blasting), 14 au shichirin (smoking) et autant au feu de camp, 298 coupes au tailleur, 18 gabarits de forge, plus les recettes spéciales (fusées, étoiles, livres, bannières, cartes, teintures d'armure) ; chaque objet de la fiche 01 (1 812 identiques) garde les recettes de Minecraft, au thème près ; les deux comptes ne se comparent pas fichier à fichier (Minecraft range une recette par fichier, Epicube une entrée par variante) | `identique` | — |

## 13. Fours et combustibles

Sources Minecraft : `AbstractFurnaceBlockEntity` (200 ticks), recettes `smelting` (73), `blasting` (25), `smoking` (9),
`campfire_cooking` (9), `data/minecraft/context_int_provider/cooking/*.json` (durées des combustibles, divisées par 2
dans les fours rapides). Epicube : `tick_furnaces` (`server/src/lib.rs`), `smelt`/`fuel`/`COOK_TIME`
(`shared/src/craft.rs`), kamado, shichirin et tatara (`shared/src/ro.rs`, B1, D8b), irori (`tick_irori`, `server/src/farm.rs`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Four : 10 s par objet | cuire, fondre | kamado, `COOK_TIME` 10 s (`shared/src/craft.rs`) (B1) | `identique` | — |
| Combustibles courants : charbon/charbon de bois 80 s, seau de lave 1 000 s, bois et planches 15 s, bâton/pousse/bol 5 s, bambou 2,5 s | durée de chauffe | `fuel` (`shared/src/craft.rs`) : charbon 80, seau de lave 1 000, troncs et planches 15, bâton, bol et pousses 5, bambou 2,5 | `identique` | — |
| Autres combustibles : bloc de charbon 800 s, bâton de blaze 120 s, bateau 60 s, dalles en bois 7,5 s, laine 5 s, tapis 3,35 s, racines 15 s, bloc d'algues 200 s | variété | `fuel` : bloc de charbon 800, barque 60, demi-planchers 7,5, fourrure 5, mōsen 3,35 (D5e), racines du hirugi 15, bloc de nori 200,05 ; le bâton de braise du wanyūdō, 120 (G13, G47) | `identique` | bâton de braise |
| Seau de lave : rend un seau vide | — | `tick_furnaces` (`server/src/lib.rs`) | `identique` | — |
| Bois → charbon de bois | combustible renouvelable | tronc ou bois des dix essences, écorcé ou non (`#logs_that_burn`) → charbon de bois, 0,15 d'expérience (`smelt` de `shared/src/craft.rs`, D6b) | `identique` | — |
| Recettes de cuisson : 73 | — | `smelt` (`shared/src/craft.rs`) : chacune des 73 a son équivalent, souvent par famille (minerais et leurs formes d'ardoise, métaux bruts, pépites des objets de métal, 16 carreaux d'Arita, troncs, maçonnerie fendue ou lissée de `ishi::smelt`, cuisine, éponge, varech, chorus, cactus) ; l'umi-hotaru → teinture vert clair depuis G13 | `identique` | — |
| Fumoir : nourriture seulement, 2× plus vite, combustible brûlé 2× plus vite | cuisine rapide | gril shichirin : cuisine seulement, `ro::speed` 2 (5 s, combustible brûlé d'autant) | `identique` | — |
| Haut fourneau : minerais et objets en métal, 2× plus vite | métallurgie rapide | tatara (`ro::blasts`, `ro::speed` 2) : minerais, métaux bruts, objets de fer, d'or et d'akagane (D8b) | `identique` | « Tatara » |
| Feu de camp : 4 aliments, 30 s, sans combustible ; s'allume et s'éteint (eau, pelle), brûle (1 dégât), fumée signal | cuisine de camp | irori : 4 aliments, le vrai temps de leur cuisson (`temps::cuisson`), sans combustible (`tick_irori`) ; posé allumé, il cuit tant qu'il brûle ; la pelle ou l'eau jetée l'éteignent (les aliments tombent), le briquet, le hidama ou une flèche enflammée le rallument (`server/src/tamashii.rs`) ; 1 point à qui s'y tient ; fumée-signal sur une botte de wara ; allumé à 5 blocs sous une ruche il l'enfume (`smoked`, `server/src/mobs/abeilles.rs`) (G4) | `identique` | braises qui brûlent, s'éteignent à l'eau |
| Feu de camp des âmes | lumière bleue | irori d'onibi `tamashii::IRORI` (G4) : lumière 10, 2 points, braises bleues, terre des âmes à la casse | `identique` | irori à « onibi » bleu |
| Barre de flamme et flèche de progression | lire la cuisson | `ServerMsg::Container.progress` (flamme, cuisson) (`shared/src/proto.rs`) | `identique` | — |

## 14. Postes de travail

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Tailleur de pierre (351 recettes, un bloc → une variante, sans perte) | tailler la pierre | ishikiri-dai (`shared/src/ishikiri.rs`, D8c) : une case, toutes les coupes sans perte de chaque famille de pierre de la maçonnerie et de celles qui en descendent, akagane ouvragé ; choix gardé, Maj-clic qui taille tout (pour les pierres qui existent) | `identique` | ishikiri-dai |
| Table de forge : amélioration netherite (gabarit + lingot), **garde enchantements et usure** | dernier palier | kajiba (`shared/src/kajiba.rs`, `upgrade`, `result`, D8d) : gabarit + pièce de diamant + lingot de tamahagane ; la pièce garde enchantements, parure et usure ; l'établi ne forge plus le tamahagane | `identique` | « Kajiba » |
| Gabarit d'amélioration (trouvé, copié avec 7 diamants) | rareté du palier | gabarit du tamahagane `TAMA_GABARIT` : coffres des forteresses de Yomi, recopié avec 7 diamants et de la roche de Yomi (D8d) | `identique` | — |
| Garnitures d'armure (18 motifs × 11 matières) | personnaliser l'armure | garnitures maki-e (`shared/src/makie.rs`, `makie::smith` à la kajiba) : 18 motifs (`PATTERNS`), 11 matières de 26.3 (`MATERIALS`), gabarits recopiés avec 7 diamants, trouvés dans les coffres | `identique` | « Maki-e » |
| Métier à tisser (bannières, motifs) | blasons | métier hataori `LOOM` (D5h, `server/src/banniere.rs`, `shared/src/nobori.rs`) : bannière, teinture, pochoir facultatif ; 32 motifs libres et 10 à pochoir ; six motifs au plus ; une bannière et une teinture par tissage, le pochoir reste | `identique` | — |
| Table de cartographie (agrandir, copier, verrouiller une carte) | cartes | ezu-dai : agrandir, copier, figer — `shared/src/ezu.rs` (`table`), `server/src/lib.rs` (D14c) | `identique` | « Ezu-dai » |
| Table d'archerie (sans interface : poste du flécheur) | poste de métier | table du yumi-shi `YUMISHI` (sans fenêtre, D8e), dans les maisons des villages (`shared/src/structures.rs`) | `identique` | « Yumishi » |
| Pupitre (lire un livre à plusieurs, poste du bibliothécaire) | poste de métier | kendai (`shared/src/kendai.rs`, `server/src/kendai.rs`, D8g) : livre posé, lu par tous, page gardée, balance sur la page | `identique` | « Kendai » |

## 15. Cartes, boussoles, horloges

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Carte (5 échelles, s'agrandit, marqueurs de bannière, cadre) | s'orienter | ezu vierge et dessiné, 5 échelles, copie, agrandissement, marques des porteurs et des bannières — `shared/src/ezu.rs`, `server/src/ezu.rs` (D14b, D14c) ; G24 : l'ezu exposé dans la tokonoma montre sa carte de tout le cadre, tournée par quarts, avec ses marques de bannière ; ceux qui sont autour la reçoivent sans la porter (`framed_maps`), et la carte marque la tokonoma d'une pointe verte (`ezu::FRAME`) | `identique` | — |
| Cartes d'exploration (vendues par le cartographe) | chasse au trésor | seize ezu d'explorateur (G7, `ezu::explorer`, `draw_treasure_maps` dans `server/src/ezu.rs`), chacun vers l'ouvrage de son genre, vendus par l'ezushi et trouvés dans les coffres | `identique` | ezu des sanctuaires et des manoirs chez l'ezushi |
| Boussole (vers le point du monde) | retrouver le départ | hōi-ban (`shared/src/hoiban.rs`, `server/src/hoiban.rs`, D14a) : point d'apparition, à la surface seulement, folle ailleurs | `identique` | « Hōi-ban » |
| Magnétite (la boussole pointe vers elle) | balise personnelle | jishaku-ishi `hoiban::JISHAKU` : le hōi-ban s'y aimante (un seul d'une pile), affolé si la pierre disparaît (D14a) | `identique` | « Jishaku-ishi » |
| Boussole de récupération (lieu de la dernière mort) | retrouver ses affaires | boussole des âmes : lieu de la dernière mort, dans le monde de la mort, sauvegardé (D14a) | `identique` | « Hōi-ban des âmes » |
| Horloge (heure du jour, utile sous terre) | savoir l'heure | wadokei : une aiguille, midi en haut, à la surface seulement, folle ailleurs (D14a) | `identique` | « Wadokei » |
| Longue-vue | voir loin | tōmegane `TOMEGANE` : ×10, voile noir, regard ×0,125, pas à 20 % (D14a) | `identique` | « Tōmegane » |
| Barre de repérage des joueurs et points de passage (`/waypoint`) | trouver ses amis | la barre de repérage prend la place de l'expérience (sauf 5 s après un gain) : chaque joueur de la dimension, à moins de min(émission, réception), à angle × 173 / 120 pixels du milieu sur ±60° ; couleur de `/repere`, sinon de l'équipe, sinon tirée du nom à 90 % de clarté ; rond en quatre tailles (128 à 332 blocs) ou nœud ; flèche au-dessus ou au-dessous ; accroupi, invisible ou masqué, on n'émet plus ; le spectateur reçoit tout (`shared/src/repere.rs`, `server/src/repere.rs`, G20) | `identique` | points ronds ou en ruban de fête |
| Coordonnées (F3) | se repérer | touche `informations` `F3` (`client/src/controls.rs`) | `identique` | — |

## 16. Progrès et statistiques

Sources Minecraft : `data/minecraft/advancement/` (121 progrès + 5 racines : histoire 15, aventure 46, Nether 22,
End 8, élevage 30 ; 1 740 déblocages de recettes), `advancements/triggers/CriteriaTriggers.java` (58 déclencheurs),
`stats/Stats.java` (9 genres, 78 compteurs).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Progrès : arbre en 5 onglets, objectifs et défis | guider le joueur | emaki des exploits (F5b, `shared/src/emaki.rs`, `shared/src/emaki/list.rs`, `server/src/emaki.rs`) : 124 exploits aux clés de Minecraft en 5 rouleaux (histoire 16, Yomi 24, Takamagahara 9, aventure 45, élevage 30), ouvrage / but / épreuve, critères « un de » et « tous » (créatures, nourritures, contrées, effets, robes, maki-e) ; `emaki/<compte>.json` | `identique` | « Emaki des exploits » ; les lumières de grenouille (`husbandry/froglights`) et le ghast séché mis à l'eau (`husbandry/place_dried_ghast_in_water`) ont les leurs depuis G10 ; reste celui du petit ghast heureux ; l'obsidienne en larmes et le tōrō de rappel chargé ont les leurs depuis G4 ; tous les autres ont leur déclencheur, dont les derniers branchés le 5 décembre : tōmegane (mejiro, ōkubi, Ryūjin), kesaran (objet rapporté, kagami-mochi au taiko), foudre (hiraishin sans feu, villageois au yari), kazedama (envol de 7 blocs, rafale renvoyée), artisan qui fait un artisan, haniwa de quatre tessons, pas accroupi près d'un mimi-goke ou de Kuraoni, victoire avec l'ōsanshōuo |
| Récompenses de progrès (XP, recettes, butin) | motiver | `Exploit.xp` (`shared/src/emaki.rs`), donnée par `server/src/emaki.rs` : l'expérience des 23 épreuves (50 à 1 000), comme les `rewards` des progrès visibles de Minecraft, qui ne donnent ni butin ni recette (F5b) | `identique` | — |
| Annonce des progrès dans le chat | partage | « X a accompli l'exploit [..] », « a atteint le but », « a relevé l'épreuve », selon la règle `messages_de_progres` ; rouleau qui glisse et son de koto (`server/src/emaki.rs`, F5b) | `identique` | — |
| Déblocage des recettes par progrès | apprendre | recueil de recettes (G13) : tenir un ingrédient ou fabriquer inscrit la recette, comme les progrès `recipes/*` ; `/recette` | `identique` | voir § 12 |
| Statistiques (distances, blocs minés, objets fabriqués, créatures tuées, morts, temps de jeu…) | mémoire du joueur | carnet du pèlerin (F5a, `shared/src/kiroku.rs`, `server/src/kiroku.rs`) : 50 compteurs généraux (temps, 15 façons d'avancer en cm, sauts, coups donnés, reçus et parés, morts, coffres, 10 ateliers, échanges, nuits, pêche, élevage, taiko, rekōdo, bonshō), 6 colonnes par objet, tuées et « nous ont tués » par créature ; `kiroku/<compte>.json` ; écran à 3 onglets depuis la pause | `identique` | « Carnet du pèlerin » |
| Statistique « temps depuis le repos » (fantômes) | nuits blanches | `Client.rest` (`server/src/lib.rs`), remis à zéro au sommeil (`server/src/sommeil.rs`), sauvegardé (D10k) | `identique` | voir § 5 |

## 17. Modes de jeu

Sources Minecraft : `world/level/GameType.java`, `Abilities`. Epicube : `shared/src/rules.rs` (modes, `builds`, `touches`, `invulnerable`, `flies`, `Rules`), `set_mode` (`server/src/lib.rs`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Survie | jeu normal | `SURVIVAL` | `identique` | — |
| Créatif : tout à volonté, casse instantanée, vol, invulnérable, **rien ne se consomme** | construire | `CREATIVE` : repas, blocs posés, fioles ne se consomment pas (B2) ; l'irori ne prend plus rien (G4) ; l'engrais, les déchets du composteur et la braise de l'ancre non plus (`consume_held`, `server/src/farm.rs`, G11) | `identique` | — |
| Aventure : casse/pose seulement avec les outils autorisés (`can_break`, `can_place_on`) | cartes d'aventure | `ADVENTURE` : rien ne se casse ni ne se pose, sauf ce que permettent les droits de l'objet tenu (`Stack::rights`, `shared/src/aventure.rs`, G11) : `/donner pioche_de_fer[casser=pierre;poser_sur=herbe]` ; le client creuse au même rythme qu'en survie et l'objet tenu dit ses droits | `identique` | — |
| Spectateur : traverse, invisible, voit par les yeux d'une créature, regarde les coffres | observer | `SPECTATOR` : vol à travers les murs, invisible aux autres, rien ne touche au monde (`touches`) ; d'un clic gauche il entre dans une créature et voit par ses yeux (Maj pour sortir) ; d'un clic droit il regarde dans les rangements, fours et alambics sans rien y prendre, sans bruit ni couvercle (`spectator_peek`, G11) | `identique` | — |
| Extrême : Difficile verrouillé, une vie, cœurs spéciaux | défi | `Rules.hardcore` (`shared/src/rules.rs`) : difficulté forcée à Difficile par `checked`, spectateur après la mort (`server/src/lib.rs`) | `identique` | — |
| Mode par défaut des nouveaux joueurs | serveur | `Rules.mode` (`shared/src/rules.rs`) | `identique` | — |
| Changement rapide de mode (F3 + F4) | confort | touche `mode` `F4` (`client/src/controls.rs`) | `identique` | — |
| « Autoriser la triche » | commandes | `Rules.cheats` (`shared/src/rules.rs`) | `identique` | — |

## 18. Difficultés

Sources Minecraft : `Player.java:688-698`, `FoodData.java`, `DifficultyInstance` (difficulté régionale), créatures.
Epicube : `shared/src/rules.rs` (`scale_damage`, `starve_floor`), `local_difficulty` (`server/src/meteo.rs`), créatures (D10).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Paisible / Facile / Normal / Difficile | niveau de défi | `PEACEFUL`, `EASY`, `NORMAL`, `HARD` (`shared/src/rules.rs`) ; faim qui tue jusqu'à 10 / 1 / 0 PV (`starve_floor`) | `identique` | — |
| Dégâts des créatures : 0 / min(d/2+1, d) / d / ×1,5 | danger | `scale_damage` (`shared/src/rules.rs`), appliqué aux coups et tirs des créatures seulement (B1) | `identique` | — |
| Paisible : aucun monstre (les présents disparaissent) | calme | aucune naissance de créature hostile (`spawn_skin`, `server/src/mobs.rs`), les monstres présents disparaissent | `identique` | — |
| Verrouiller la difficulté | engagement | `/difficulte verrouiller` : le cadenas se garde dans `regles.txt` (`Rules.locked`), plus rien ne change la difficulté, ni le menu ni la commande (G11) ; l'extrême la verrouille d'office | `identique` | — |
| Difficulté régionale (temps passé dans la zone, phase de lune) : équipement et enchantements des monstres | danger qui monte | `local_difficulty_at` (`server/src/meteo.rs`) : difficulté × (0,75 + âge du monde + kegare du lieu + lune), moitié en facile ; G24 : la kegare compte le temps passé dans chaque chunk qui vit (`World::inhabited`, jusqu'à 50 heures, gardé avec le monde), entière en difficile, aux trois quarts sinon ; règle l'équipement, les enchantements et le ramassage des monstres (D10a), les renforts, à la place de chaque créature | `identique` | — |
| Effets propres au Difficile (zombies qui cassent les portes, renforts, araignées à effets, durées d'effets plus longues) | défi | oni qui enfoncent les portes et renforts en difficile (D10b, D10c), poison du jorōgumo 15 s (D10g), tsukimono à coup sûr (D10l), raids à 7 vagues ; G9 : araignées nées sous un effet sans fin (vitesse, force, régénération, invisibilité ; `kumo::spider_effect`) | `identique` | — |

## 19. Règles de jeu (les 59 règles de 26.3)

Source : `world/level/gamerules/GameRules.java:24-92`. Epicube a la commande `/regle` (`/gamerule`, `cmd_rule` dans
`server/src/commandes.rs`) et la table `DEFS` (`shared/src/gamerules.rs`) : les 59 règles de 26.3 avec leur nom français,
leur nom anglais (et l'ancien nom en chameau) et leur valeur d'origine, plus `spawn_chunk_radius` (retirée de 26.3, sans
effet) ; elles se gardent dans `regles_du_jeu.txt` (C11). On les lit sans triche, on ne les change qu'avec la triche. Les
scripts de mode gardent `rules.set("pvp"|"regen"|"mobs")` (`server/src/mods.rs`). Ici `différent` = la règle se règle mais
n'agit pas (ou seulement en partie). La proposition est le nom français de la règle.

| Élément Minecraft (défaut) | Rôle de jeu | Équivalent Epicube | État | Proposition |
|---|---|---|---|---|
| `advance_time` (oui) | le temps passe | `cycle_du_jour` arrête le soleil dans `tick` (`server/src/lib.rs`) (C11) | `identique` | — |
| `advance_weather` (oui) | la météo change | `cycle_meteo` dans `rules_weather_cycle` (`server/src/meteo.rs`) (C5, C11) | `identique` | — |
| `allow_entering_nether_using_portals` (oui) | autoriser le Nether | `entree_dans_yomi` ferme les torii vers Yomi (`travel`, `server/src/lib.rs`) (C11) | `identique` | — |
| `block_drops` (oui) | blocs lâchent leur objet | `butin_des_blocs` : casse (`server/src/lib.rs`), cultures (`croissance.rs`), jubako, kaimen, kagami (C11) | `identique` | — |
| `block_explosion_drop_decay` (oui) | explosions détruisent une part du butin | `perte_explosion_blocs` selon le genre de l'explosion (`self.blast`, `server/src/mobs.rs`) (C4, C11) | `identique` | — |
| `command_blocks_work` (oui) | blocs de commande | `blocs_de_commande_actifs` arrête les meirei-ban et le meirei-guruma (`server/src/meirei.rs`, G17) | `identique` | — |
| `command_block_output` (oui) | messages des blocs de commande | `sortie_blocs_de_commande` : les opérateurs voient « [@ : …] » (`meirei_feedback`, G17) | `identique` | — |
| `drowning_damage` (oui) | noyade | `degats_de_noyade` dans la blessure du joueur (`server/src/blessure.rs`) (A3, C11) | `identique` | — |
| `elytra_movement_check` (oui) | anti-triche en vol | `controle_du_vol_plane` : coupée, la garde (`server/src/garde.rs`) ne limite plus la vitesse en vol plané (G11) | `identique` | — |
| `ender_pearls_vanish_on_death` (oui) | perles lancées disparaissent | `perles_perdues_a_la_mort` : les perles d'esprit lancées par un joueur disparaissent à sa mort (`neutrals_see_death`, `server/src/mobs/neutres.rs`, G11) | `identique` | — |
| `entity_drops` (oui) | butin des entités non vivantes | `butin_des_entites` : fune, chariots, kakejiku, tokonoma, laisse (`server/src/bateau.rs`, `mobs/laisse.rs`…) (C11) | `identique` | — |
| `fall_damage` (oui) | dégâts de chute | `degats_de_chute` (chute et stalagmite, `server/src/blessure.rs`) (C11) | `identique` | — |
| `fire_damage` (oui) | dégâts du feu | `degats_du_feu` (feu, lave, sol brûlant, `server/src/blessure.rs`) (C3, C11) | `identique` | — |
| `fire_spread_radius_around_player` (128) | portée de propagation du feu | `rayon_du_feu` (128, −1 partout) dans `server/src/feu.rs` (C3, C11) | `identique` | — |
| `forgive_dead_players` (oui) | créatures neutres pardonnent | `pardon_des_morts` : un mort est pardonné de toutes les neutres (mitsubachi, okami, higuma, niō, yūrei, gaki) ; coupée, elles gardent leur rancune et le reprennent à son retour (`server/src/mobs/neutres.rs`, G11) | `identique` | — |
| `freeze_damage` (oui) | gel | `degats_du_gel` (`server/src/blessure.rs`) (C11) | `identique` | — |
| `global_sound_events` (oui) | sons de boss entendus partout | `sons_pour_tous` : le cri de l'éveil d'Orochi et l'ouverture de la porte de lune s'entendent de partout, venus de leur direction (`global_sound`, G11) ; coupée, ce sont des sons ordinaires | `identique` | — |
| `immediate_respawn` (non) | sauter l'écran de mort | `reapparition_immediate` à la mort (`server/src/lib.rs`) (C10, C11) | `identique` | — |
| `keep_inventory` (non) | garder ses objets | `garder_inventaire` : objets et expérience gardés (`server/src/lib.rs`) (C11) | `identique` | — |
| `lava_source_conversion` (non) | lave infinie | `sources_de_lave` (`server/src/sim.rs`) (C11) | `identique` | — |
| `limited_crafting` (non) | seulement les recettes connues | `fabrication_limitee` : la grille refuse les recettes absentes du recueil (G13) | `identique` | `fabrication_limitee` |
| `locator_bar` (oui) | barre de repérage | `barre_de_reperage` : fausse, plus aucun point de passage n'est envoyé et l'expérience reprend sa place (G20) | `identique` | `barre_de_reperage` |
| `log_admin_commands` (oui) | journaliser les commandes | `journal_des_commandes` : ce qu'une commande de triche a fait s'écrit au journal du serveur entre crochets ; les autres joueurs le lisent si `retour_des_commandes` est vraie (`chat`, G11) | `identique` | — |
| `max_block_modifications` (32 768) | limite de `/fill`, `/clone` | `blocs_par_commande` borne `/remplir` et `/cloner` (`cmd_fill`, `cmd_clone`, `server/src/commandes.rs`) (C11) | `identique` | — |
| `max_command_forks` (65 536) | limite de `/execute` | `embranchements_max` : borne les sources de `/executer` (`cmd_execute`, `server/src/executer.rs`) (G12) | `identique` | — |
| `max_command_sequence_length` (65 536) | limite des fonctions | `longueur_max_commandes` : borne les commandes que lance un `/executer` (`run_all`) ; les modes ont leurs scripts à la place des fonctions (G12) | `identique` | — |
| `max_entity_cramming` (24) | étouffement par entassement | `entassement_max` : un corps que chevauchent au moins autant d'autres prend 6 points une fois sur quatre par tick, passagers mis à part, 0 l'arrête (`cram`, `server/src/mobs/neutres.rs`, G11) | `identique` | — |
| `max_minecart_speed` (8, expérimental) | vitesse des chariots | `vitesse_max_chariot` : la vitesse de pointe des daihachi sur rail (`cart_tick`, `server/src/wagons.rs`, G11) | `identique` | — |
| `max_snow_accumulation_height` (1) | neige qui s'empile | `hauteur_max_neige` dans la neige qui tombe (`server/src/chaudron.rs`) (C5) | `identique` | — |
| `mob_drops` (oui) | butin des créatures | `butin_des_creatures` (`server/src/mobs.rs`, ryujin, tsukimono) (C11) | `identique` | — |
| `mob_explosion_drop_decay` (oui) | butin des explosions de créatures | `perte_explosion_creatures` (`server/src/mobs.rs`) (C4, C11) | `identique` | — |
| `mob_griefing` (oui) | créatures modifient le monde | `degats_des_creatures` : explosions, ramassage des villageois (`server/src/nouka.rs`), yuki-daruma, ushi-oni… (C11, D11) | `identique` | — |
| `natural_health_regeneration` (oui) | vie qui remonte | `regeneration_naturelle` (`server/src/lib.rs`), et `regen` des scripts de mode (C11) | `identique` | — |
| `player_movement_check` (oui) | anti-triche du mouvement | `controle_des_deplacements` coupe la garde (`garde`, `server/src/garde.rs`) (C11) | `identique` | — |
| `players_nether_portal_creative_delay` (0) | délai du portail en créatif | `delai_torii_creatif` (`server/src/realms.rs`) (C11) | `identique` | — |
| `players_nether_portal_default_delay` (80 ticks) | délai du portail | `delai_torii` 80 ticks (`server/src/realms.rs`) (C11) | `identique` | — |
| `players_sleeping_percentage` (100) | dormeurs nécessaires | `pourcentage_dormeurs`, au moins un (`server/src/sommeil.rs`) (C10) | `identique` | — |
| `projectiles_can_break_blocks` (oui) | projectiles cassent (pots, citrouilles) | `projectiles_casseurs` : coupée, la flèche ne brise plus la jarre haniwa ni le bouton de glycine (Projectile.mayBreak, G11) | `identique` | — |
| `pvp` (oui) | combat entre joueurs | `combat_entre_joueurs` et `pvp` des scripts (`server/src/lib.rs`, `mobs/hoko.rs`, `mobs/compagnons.rs`) (C11) | `identique` | — |
| `raids` (oui) | raids | `raids` empêche le raid dans `raid_omen_ends` et arrête les raids en cours (`tick_raids`, `server/src/mobs/raid.rs`, G11) | `identique` | — |
| `random_tick_speed` (3) | vitesse de pousse | `vitesse_des_ticks_au_hasard`, blocs par section et par tick (`server/src/sim.rs`) (C11) | `identique` | — |
| `reduced_debug_info` (non) | cacher F3 | `informations_reduites` : l'écran F3 cache le lieu, la contrée, la graine et le bloc visé (`ServerMsg::DebugInfo`, `client/src/hud.rs`, G11) | `identique` | — |
| `respawn_radius` (10) | dispersion à l'apparition | `rayon_apparition` dans `spawn_spot` (`server/src/sommeil.rs`) (C10) | `identique` | — |
| `send_command_feedback` (oui) | retour des commandes | `retour_des_commandes` tait les réponses, pas les erreurs (`chat`, `server/src/chat.rs`) (C11) | `identique` | — |
| `show_advancement_messages` (oui) | annonces de progrès | `messages_de_progres` (`emaki_grant`, `server/src/emaki.rs`) (F5b) | `identique` | — |
| `show_death_messages` (oui) | messages de mort | `messages_de_mort` (`server/src/lib.rs`) (C10, C11) | `identique` | — |
| `spawner_blocks_work` (oui) | générateurs actifs | `steles_actives` coupe les stèles (`spawn_from_steles`) et l'autel des épreuves (`tick_spawner`, `server/src/shiren.rs`, G11) | `identique` | — |
| `spawn_mobs` (oui) | apparition des créatures | `apparition_des_creatures` (`server/src/naissance.rs`, `mobs.rs`, gaki, tamamushi…) (C11) | `identique` | — |
| `spawn_monsters` (oui) | apparition des monstres seuls | `apparition_des_monstres` (`server/src/naissance.rs`, kodama) (C11) | `identique` | — |
| `spawn_patrols` (oui) | patrouilles de pillards | `apparition_des_patrouilles` : les bandes de nobushi (`server/src/mobs/nobushi.rs`) (D11h) | `identique` | — |
| `spawn_phantoms` (oui) | fantômes | `apparition_des_fantomes` : le makura-gaeshi (`server/src/mobs/makura.rs`) (D10k) | `identique` | — |
| `spawn_wandering_traders` (oui) | marchand ambulant | `apparition_des_marchands` : le gyōshōnin (`server/src/mobs/gyoshonin.rs`) (D11g) | `identique` | — |
| `spawn_wardens` (oui) | gardien des profondeurs | `apparition_des_gardiens` coupe l'appel de Kuraoni par le sakebi-goke (`server/src/sasayaki.rs`) (D13j) | `identique` | — |
| `spectators_generate_chunks` (oui) | spectateurs chargent le monde | `spectateurs_explorent` : coupée, un spectateur ne reçoit que les chunks déjà en mémoire, sans en charger ni en créer (G11) | `identique` | — |
| `spread_vines` (oui) | lianes qui poussent | `pousse_lianes` : la liane tsuta s'étend au tick aléatoire (`server/src/croissance.rs`) (D6f) | `identique` | — |
| `tnt_explodes` (oui) | TNT active | `explosifs_actifs` dans `prime` (`server/src/sim.rs`) (C11) | `identique` | — |
| `tnt_explosion_drop_decay` (non) | butin des explosions de TNT | `perte_explosion_explosifs` (`server/src/mobs.rs`) (C11) | `identique` | — |
| `universal_anger` (non) | colère contre tous | `colere_universelle` : une neutre provoquée s'en prend au joueur le plus proche, tant que dure sa colère (20 à 39 s sans cible) (`server/src/mobs/neutres.rs`, G11) | `identique` | — |
| `water_source_conversion` (oui) | eau infinie | `sources_d_eau` (`server/src/sim.rs`) (C11) | `identique` | — |

Les règles d'Epicube qui n'existent pas dans Minecraft (`triche`, `extreme`, `mode`, `difficulte` dans `regles.txt`) sont
des réglages de monde que Minecraft range dans `level.dat` : rien à changer.

## 20. Commandes

Source : `commands/Commands.java:152-306` et `server/commands/*.java`. Les commandes de développement
(`raid`, `debugpath`, `debugmobspawning`, `warden_spawn_tracker`, `spawn_armor_trims`, `serverpack`, `debugconfig`,
`chase`) ne sont pas comptées. Epicube : table `COMMANDS` (`shared/src/commands.rs`, 82 commandes, la plupart réservées
aux mondes avec triche ou aux opérateurs), exécution `command` (`server/src/chat.rs`) ; sélecteurs, `/executer`, données,
tableau, équipes, outils et administration de G12 dans `server/src/ordres.rs`, `executer.rs`, `donnees.rs`, `tableau.rs`,
`equipes.rs`, `outils.rs` et `admin.rs` ; une commande inconnue peut être celle d'un mod (`mod_command`). Les noms
anglais sont acceptés comme alias, et les mots entre crochets, accolades ou guillemets restent d'un seul tenant.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition |
|---|---|---|---|---|
| Sélecteurs `@p @a @r @s @e` et arguments | viser | `@p @a @r @s @e @n` sur les joueurs, les créatures et les objets au sol, arguments `type`, `name`, `distance`, `x y z dx dy dz`, `limit`, `sort`, `tag`, `team`, `gamemode`, `level`, `scores`, `x_rotation`, `y_rotation` et leurs négations (`selecteur.rs`, `entities`) (G12) | `identique` | — |
| `/help` | aide | `/aide` | `identique` | — |
| `/gamemode` | mode | `/mode <mode> [joueur]` | `identique` | — |
| `/defaultgamemode` | mode des nouveaux | `/mode_defaut` (G12) | `identique` | — |
| `/difficulty` | difficulté | `/difficulte` | `identique` | — |
| `/time set/add/query` (ticks, day/night/noon/midnight) | heure | `/heure fixer|ajouter|lire`, ticks, `5s`, `2d`, moments (jour, midi, nuit, minuit), et une heure `12h` (G12) | `identique` | — |
| `/weather` | météo | `/meteo clair/pluie/orage [durée]` : des ticks, ou `300s`, `1d` ; sans durée, celles du cycle (C5, G12) | `identique` | — |
| `/teleport`, `/tp` (rotation, entité vers entité, `facing`) | déplacer | `/tp` : lieu, entité, cibles vers lieu ou entité, lacet et tangage, `facing` un point ou une entité, créatures et objets, autre monde (G12) | `identique` | — |
| `/give <cible> <objet>[composants] [n]` | donner | `/donner <cibles> <objet>[nom, enchantements, usure, casser, poser_sur] [n]` (et l'ancien ordre) (G12) | `identique` | — |
| `/clear [cible] [objet] [n]` | vider | `/vider [cibles] [objet] [n]`, 0 pour compter sans retirer (G12) | `identique` | — |
| `/enchant <cible> <ench> [niv]` (respecte max et incompatibilités) | enchanter | `/enchanter [cibles] <ench> [niveau]` : objet, niveau maximal et incompatibilités vérifiés (G12) | `identique` | — |
| `/experience`, `/xp` add/set/query, points ou niveaux | expérience | `/xp ajouter/fixer/voir <cibles> <n> [points/niveaux]`, et `/xp <n>` (C11) | `identique` | — |
| `/kill [cibles]` | tuer | `/tuer [cibles]` : joueurs, créatures et objets au sol (G12) | `identique` | — |
| `/summon <entité> [pos] [nbt]` | invoquer | `/invoquer <créature> [x y z] [données]` : nom, vie, étiquettes, élan, regard, âge, feu (G12) | `identique` | — |
| `/spawnpoint [cibles] [pos]` | point de réapparition | `/apparition [cibles] [x y z] [angle]`, dans tous les mondes, oublié quand un futon ou une ancre le remplace (G12) | `identique` | — |
| `/setworldspawn` | point du monde | `/pointmonde [x y z] [lacet [tangage]]` (C11, G12) | `identique` | — |
| `/seed` | graine | `/graine` | `identique` | — |
| `/list` | joueurs | `/liste` | `identique` | — |
| `/say` | annoncer | `/dire` | `identique` | — |
| `/me` | action | `/moi` | `identique` | — |
| `/msg`, `/tell`, `/w` | message privé | `/msg` (`/tell`) | `identique` | — |
| `/teammsg`, `/tm` | message d'équipe | `/equipe_msg` (G12) | `identique` | — |
| `/effect give/clear` | effets | `/effet donner <cibles> <effet> [s|infini] [niveau] [cacher]`, `/effet retirer`, aussi sur les créatures (A3, G12) | `identique` | — |
| `/gamerule` | règles | `/regle [nom] [valeur]` (`cmd_rule`, `server/src/commandes.rs`) (C11) | `identique` | — |
| `/advancement` | progrès | `/exploit donner/retirer <cible> tout/<rouleau>/<clé>` (F5b) | `identique` | `from`/`through`/`until` remplacés par le rouleau entier |
| `/recipe give/take` | recettes | `/recette donner|retirer <cibles> <*|objet>` (G13, `cmd_recipe`) | `identique` | `/recette` |
| `/attribute` | attributs | `/attribut <cible> <attribut> lire [échelle] | base lire|definir|reinit | modificateur ajouter|retirer|valeur lire` : les 40 attributs de 26.3 (noms de Minecraft ou français), trois opérations, la formule et les bornes de Minecraft ; gardés dans les sauvegardes (joueur mort : les bases seulement) (`shared/src/zokusei.rs`, G20). Prennent effet : vie max, armure, robustesse, dégâts, vitesse, accroupi, saut, pesanteur, marche, portées d'interaction, chute sans mal et multiplicateur, portée de suivi, taille des créatures, portées des points de passage ; et depuis G22 : recul des coups et résistance au recul et au souffle, vitesse d'attaque, balayage, vitesse et efficacité de minage, minage sous l'eau, durée du feu, souffle, chance (pêche), portée d'appât, renforts, vitesse de vol, aisance de marche et dans l'eau, frottement, frein de l'air, rebond, distance de caméra, distances du nom et sous le nom, absorption max. ; depuis G27, la taille (`scale`, de 1/16 à 16) grandit aussi le joueur : son corps et sa boîte (chocs, poudreuse, cactus, plaques, flèches, explosions), ses yeux (regard, portée, tête dans un mur, sous l'eau), son ombre et la caméra à la troisième personne. | `identique` | `/attribut` |
| `/damage` | blesser | `/blesser <cible> <dégâts> [genre] [by <entité>]` (`outils.rs`) (G12) | `identique` | — |
| `/item` (modifier un emplacement) | objets | `/objet remplacer … avec|depuis`, `/objet modifier` avec `set_count`, `set_damage`, `set_name`, `set_enchantments` (`donnees.rs`) (G12) ; G28 : les nombres tirés de Minecraft (`constant`, `uniform`, `binomial`), une liste ou `sequence`, `filtered` (objets et nombre, `on_pass`/`on_fail`), `discard`, `limit_count`, `set_count`/`set_damage`/`set_enchantments` avec `add`, `enchant_randomly` et `enchant_with_levels` (un livre devient makimono), `set_item`, `furnace_smelt`, `copy_name`, `set_potion`/`set_random_potion` (noms de Minecraft), `set_ominous_bottle_amplifier`, `set_instrument` (airs du horagai, étiquettes des cors), `set_random_dyes`, `set_stew_effect`, `set_components` (usure, enchantements, nom, remède, teinte, air), `explosion_decay` et `enchanted_count_increase` sans effet comme dans Minecraft ; G99 : les composants libres `lore`, `custom_data`, `attribute_modifiers`, `tooltip_display`, `custom_model_data` et `container_loot` (`fiche.rs`, `aventure.rs`) : `set_lore` et `set_custom_model_data` avec les opérations de liste (`replace_all`, `replace_section`, `insert`, `append`, 256 lignes), `set_custom_data` (fusion), `copy_custom_data` (« this » ou un stockage ; `replace`, `append`, `merge`), `set_attributes` (montant tiré, place au hasard parmi une liste, `replace`, même id remplacé), `toggle_tooltips`, `set_loot_table` ; `set_components` les donne ou les retire (`!`) ; `/donnees` les lit et les écrit (`components`) ; les modificateurs portés comptent tant que l'objet est à sa place et remplacent dégâts, cadence et armure de l'objet ; un coffre posé se remplit de sa table ; l'info-bulle montre le lore, les modificateurs par place (ceux de l'objet en vert) et cache ce que l'on cache ; `copy_state` et `copy_components` refusés faute de bloc, comme dans Minecraft ; G100 : `fill_player_head`, `set_banner_pattern` (noms de Minecraft et d'Epicube, banniere et bouclier), `set_fireworks` et `set_firework_explosion` (formes, couleurs ramenees a la teinture la plus proche), `set_book_cover`, `set_written_book_pages` et `set_writable_book_pages`, `set_contents` et `modify_contents` (jūbako, bourse, dokyu ; entrées `item`, `loot_table`, `empty`, `alternatives`, `group`, `sequence` et conditions `random_chance`, `inverted`, `all_of`, `any_of`, `value_check`), `exploration_map` (étiquettes `on_…_maps`, emblèmes, échelle, rayon) (`contenu.rs`) ; un objet qui ne porte pas le composant reste tel quel, comme dans Minecraft | `identique` | — |
| `/loot` | butin d'une table | `/butin donner|poser|inserer|remplacer … tuer|miner|peche|table` (`donnees.rs`) (G12) | `identique` | — |
| `/data` | lire/écrire les données | `/donnees lire|fusionner|modifier|retirer` sur une entité, un bloc à contenu ou un stockage, chemins et SNBT (`snbt.rs`, `donnees.rs`) (G12) ; une créature n'expose que ses clés utiles | `identique` | — |
| `/execute` | composer des commandes | `/executer` : as, at, positioned, rotated, facing, align, anchored, in, summon, on, if/unless (block, blocks, entity, score, dimension, loaded, biome, data, items), store (score, bossbar, storage, entity, block), run (`executer.rs`) (G12) | `identique` | — |
| `/function`, `/schedule`, `/return` | fonctions | G26 (`server/src/fonctions.rs`) : `/fonction <nom|#étiquette> [{arguments}|avec bloc|entite|stockage …]` lance un fichier de commandes du monde (`fonctions/<espace>/<chemin>.mcfunction` : notes `#`, lignes continuées `\`, lignes à arguments `$` et `$(clé)`), « minecraft: » par défaut, étiquettes `tags/*.json` imbriquées ; la règle longueur_max_commandes borne l'appel ; rend la valeur de `/retour <valeur>|echec|run <commande>`, sinon le nombre de commandes ; `/planifier fonction <nom> <temps>[t|s|d] [ajouter|remplacer]` et `effacer`, gardés avec le monde ; `#minecraft:load` au chargement, `#minecraft:tick` à chaque tick (les modes gardent leurs scripts Lua en plus) | `identique` | — |
| `/scoreboard`, `/trigger` | scores | `/tableau` : objectifs à critères (morts, victimes, statistiques, vie, faim, niveau…), nom affiché, côté, liste, sous le nom, opérations, effacer, permettre ; `/declencher` (`tableau.rs`) (C11, G12) | `identique` | — |
| `/team` | équipes | `/equipe` : couleur, nom, préfixe, suffixe, tir ami, invisibles, noms, messages de mort, collisions (`equipes.rs`) (G12) | `identique` | — |
| `/tag` | étiquettes d'entités | `/etiquette` (G12) | `identique` | — |
| `/bossbar` | barre de boss | `/barre` : nom riche, couleur, style à crans, valeur, maximum, visible, joueurs (G12) | `identique` | — |
| `/title` | gros titres | `/titre` : titre, sous-titre, barre d'action, effacer, réinitialiser, délais (`cmd_title`) (F1, C11) | `identique` | — |
| `/tellraw` | texte riche | `/texte` : composants JSON, couleurs, sélecteurs, scores (`texte.rs`) (G12) ; G97 : les actions au clic (`run_command`, `suggest_command`, `copy_to_clipboard`, `open_url`) et au survol (`show_text`, `show_item`, `show_entity`), qui suivent le texte d'une ligne à l'autre du chat ; les coordonnées de `/sagasu` se cliquent, la graine se copie | `identique` | — |
| `/dialog` (26.3) | boîtes de dialogue | `/dialogue montrer|effacer` : titre, lignes, boutons qui lancent une commande (G12) | `identique` | — |
| `/particle` | particules | `/particule` : nom, lieu, écart, vitesse, nombre, `force` (512 blocs) ou `normal`, joueurs qui la voient ; échoue si personne ne la voit (`cmd_particle`) (F4) ; G25 : les 128 genres de 26.3 (`particle::MC`), par notre nom ou le sien, et leurs options en SNBT comme Minecraft : couleur et taille (poussière, effet coloré, feuille teintée, effet instantané), d'une couleur à l'autre, bloc et état (bloc, marque, poussière qui tombe, pilier, effritement), objet, vibration et traînée qui filent vers leur but, attente du cri (`ServerMsg::ParticlesWith`, `tsubu::MORE`) | `identique` | — |
| `/playsound`, `/stopsound` | sons | `/son` (catégorie, volume, hauteur, volume minimal, portée) et `/arreter_son` (G12) | `identique` | — |
| `/posteffect` | effet d'écran | `/filtre` : inverser, kappa, jorogumo, flou (passe finale du rendu) (G12) | `identique` | — |
| `/fill`, `/fillbiome`, `/setblock`, `/clone` | construire en masse | `/remplir`, `/poser`, `/cloner` (C11) et `/remplir_biome` par cases de 4 x 4 colonnes, gardé avec le monde et envoyé aux clients (G12) ; G25 : les états de bloc (`block_arg` : `bloc[sens=nord,moitie=haut]`, ouvert, alimenté, charnière, âge, type, et la méta brute `etat=N` de l'écran F3), aussi dans `/executer si bloc` où seuls les états donnés comptent ; `/remplir … remplacer <filtre>` et `strict`, ne comptant que les blocs qui changent ; `/poser` refuse un bloc déjà là ; `/cloner [depuis <monde>] … [vers <monde>] … [remplacer|masque|filtre <bloc>] [normal|force|deplacer]`, avec le contenu des coffres, refusé si les deux zones se chevauchent sans `force` | `identique` | — |
| `/place` (structure, arbre, gabarit) | poser une structure | `/batir arbre <genre>` (G12) ; G25 : `/batir gabarit <nom> [x y z] [rotation] [miroir] [intégrité] [graine]` pose un modèle de hinagata avec ses créatures, `/batir kumiki <réserve> <cible> <niveaux> [x y z]` fait pousser un assemblage (`kumiki_grow`) ; G73 : `/batir structure <nom> [x y z]` dresse une structure du monde depuis le chunk du point, hors de ses pays et de sa place (`forced_layout`, `place_layout`), ses coffres garnis et ses habitants, refusée sur des chunks non chargés | `identique` | — |
| `/locate` (structure, biome) | trouver | `/sagasu structure|biome`, dans les trois mondes, avec la distance (G12) | `identique` | — |
| `/forceload` | garder des chunks chargés | `/garder_charge ajouter|retirer|lire` : chargés et vivants sans joueur, gardés avec le monde (G12) | `identique` | — |
| `/worldborder` | bordure du monde | `/bordure voir/fixer/ajouter/centre/degats/marge/alerte` (`cmd_border`, `server/src/kyokai.rs`) (E10), durées en ticks (G12) | `identique` | — |
| `/spreadplayers` | disperser | `/disperser` : écart, portée, équipes ensemble, `sous` (G12) | `identique` | — |
| `/spectate` | voir par les yeux | `/posseder [cible] [joueur]` : une créature ou un joueur (G11, G12) | `identique` | — |
| `/ride` | monter / descendre | `/monter <cible> monter <véhicule>|descendre`, sans boucle (G12) | `identique` | — |
| `/rotate` | tourner une entité | `/tourner` : angles, `facing` un point ou une entité (G12) | `identique` | — |
| `/swing` (26.3) | geste du bras | `/geste` : les joueurs (les créatures n'ont pas de geste à part) (G12) | `identique` | — |
| `/random` | tirage | `/omikuji valeur|lancer|reinit`, suites de tirages gardées avec le monde (G12) | `identique` | — |
| `/stopwatch` (26.3) | chronomètre | `/chrono creer|interroger|redemarrer|retirer` (G12) | `identique` | — |
| `/tick` (geler, accélérer) | contrôle du temps serveur | `/rythme lire|rythme|geler|reprendre|pas|sprint` : le monde gèle, les joueurs bougent encore (G12) | `identique` | — |
| `/waypoint` | points de passage | `/repere liste` (les points visibles par dimension), `/repere modifier <cible> couleur <nom>|hex <RRGGBB>|reinit` et `style definir <rond|noeud>|reinit` (G20) | `identique` | `/repere` |
| `/compute` (26.3) | calcul | `/calcul` : opérations, parenthèses, fonctions, scores ; le résultat se stocke (G12) | `identique` | — |
| `/fetchprofile` (26.3) | profil d'un joueur | `/profil nom|id|entite …` (G97, `cmd_fetchprofile`) : le profil d'un joueur connecté, d'un nom hors ligne ou d'une entité qui en porte un (wara-ningyō), et ses offres au clic de Minecraft : copier le composant, donner la tête, faire naître un wara-ningyō, copier la tête | `identique` | — |
| `/reload` | recharger les données | `/recharger` : équipes, barres, stockage, bannis, liste blanche, tableau (G12) | `identique` | — |
| `/datapack` | packs de données | `/paquet` (G101, `paquets.rs`) : des paquets dans `paquets/<nom>/` du monde (`paquet.json`, fonctions et étiquettes), nommés `paquet/<nom>` ; `epicube` (le jeu, requis, toujours le premier) et `monde` (le dossier `fonctions/`) ; `liste [disponibles|actifs]` avec la description au survol, `activer` (`premier`, `dernier`, `avant`, `apres`), `desactiver`, `creer <nom> <description>` ; nouveaux paquets activés, ordre et désactivés gardés ; une fonction vient du paquet le plus prioritaire, les étiquettes réunissent tous les paquets (`replace`) ; activer, désactiver ou `/recharger` relit tout et relance `#minecraft:load` ; les mods (blocs, objets, scripts) se choisissent toujours avant la partie | `identique` | — |
| `/debug`, `/perf`, `/jfr` | mesures | `/mesure [demarrer|arreter]` (G12) | `identique` | — |
| `/version` | version | `/version` (G12) | `identique` | — |
| `/test` | tests de jeu | `/epreuve` (G98, `epreuve.rs`) sur les shiken et les kensa : `lancer` (motifs `*` et `?`, fois, jusqu'à l'échec, rotation, par rangée), `lancer_plusieurs`, `lancer_ici` / `lancer_proche` / `lancer_vise` (250 et 15 blocs, le regard), `relancer_echecs`, `verifier` (quatre rotations, cent copies, lots vidés, arrêt au premier échec), `trouver`, `remettre_*`, `effacer_*` (`effacer_tout` : 250 blocs ou le rayon, jusqu'à 1024), `arreter`, `pos` (copier la position relative), `creer` (5 blocs, 48 au plus, sol de roche mère) ; grille de Minecraft (huit par rangée, 5 et 6 blocs d'écart, lots de 50) et bilan (requises, facultatives) ; les épreuves connues sont les modèles gardés | `identique` | `export` : réservé au développement dans Minecraft |
| `/kick` | expulser | `/expulser` (G12) | `identique` | — |
| `/ban`, `/ban-ip`, `/banlist`, `/pardon`, `/pardon-ip` | bannir | `/bannir`, `/bannir_ip`, `/bannis`, `/gracier`, `/gracier_ip`, vérifiés à l'entrée (`admin.rs`) (G12) | `identique` | — |
| `/op`, `/deop` | droits | `/operateur` (`/op`), `/destituer` (`/deop`) : un opérateur lance la triche même sans triche ; l'hôte, l'administration (G12) | `identique` | — |
| `/whitelist` | liste blanche | `/liste_blanche` (et les parties privées « amis ») (G12) | `identique` | — |
| `/save-all`, `/save-on`, `/save-off` | sauvegarde | `/sauver [tout|activer|desactiver]`, et la sauvegarde toutes les 30 s (G12) | `identique` | — |
| `/stop` | arrêter le serveur | `/arreter` : sauve, met chacun dehors, s'arrête (G12) | `identique` | — |
| `/setidletimeout` | expulser les inactifs | `/inactivite <minutes>` (G12) | `identique` | — |
| `/transfer` | envoyer vers un autre serveur | `/transferer <hôte> [port] [cibles]` : le client s'y reconnecte (G12) | `identique` | — |
| `/publish`, `/unpublish` | ouvrir au réseau local | aucune commande : toute partie créée est déjà en ligne, publique ou privée (l'interrupteur de l'écran Jouer), par le relais d'Epicube Craft, sans port à ouvrir ; les commandes des invités se donnent dans les réglages de la partie (« Commandes pour tous ») | `différent` | écart voulu (11 décembre) : pas de réseau local ni de port, comme dans les jeux en ligne d'aujourd'hui |

## 21. Villageois et commerce

Sources Minecraft : `world/entity/npc/villager/` (`VillagerData`: niveaux 1-5, seuils 0/10/70/150/250),
`Villager.java` (réassort, Héros, XP), `data/minecraft/villager_trade/` et `trade_set/` (2 offres tirées par niveau).
Epicube : `shared/src/trade.rs` (13 métiers, mushoku et bonkura, postes, niveaux, tables `deals` reprises de
`villager_trade`, prix `Offer::price`, D11a), `server/src/village.rs` (`Folk`, prise de poste, réassort, ragots,
emploi du temps, D11a-c), `server/src/mobs/gyoshonin.rs` (marchand ambulant, D11g). Les articles qui n'existent pas
(carte, horloge, gâteau, quartz, tableau, cadre…) sont laissés de côté.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Monnaie : l'émeraude | économie | koban (`items::KOBAN`) | `identique` | — |
| Fenêtre d'échange (offres, flèche, prix barré) | commercer | fenêtre à dix offres, second article, prix barré, offre épuisée, barre d'expérience (`open_trade`, `send_trades`, `server/src/village.rs`) (D11a) | `identique` | — |
| Fermier (blé 20, carotte 22, citrouille 6 → 1 ; 1 → 6 pains…) | métier | hyakushō (`deals`, `shared/src/trade.rs`) : mêmes prix, usages et XP ; kukki 18 pour 3 koban, kagami-mochi 3 koban (gâteau), ayashi-jiru à effet tiré parmi 6 (ragoût suspect), kabocha dorée 4 → 3 (G22) | `identique` | — |
| Pêcheur | métier | ryōshi : mêmes prix, usages et XP ; un seul genre de fune au niveau 5 | `identique` | — |
| Clerc | métier | kannushi : mêmes prix, usages et XP (poussière volt, gunjō, onibi, perle d'esprit…) | `identique` | — |
| Flécheur (bâtons 32, plumes 24 → 1 ; flèches, arc) | métier | yumishi : mêmes prix (dōkyū compris, D11h), arc et dōkyū enchantés au multiplicateur 0,05 (G22) | `identique` | — |
| Armurier | métier | katchūshi : armures de fer 5/9/7/4, kusari, bouclier 5, diamant enchanté 14/8/8/16, bonshō 36 | `identique` | — |
| Forgeron d'armes | métier | tōshō : mêmes prix, katana de fer enchanté à 12 usages (G22) | `identique` | — |
| Forgeron d'outils | métier | kajiya : outils de pierre 1, fer enchanté 1/2/3, houe de diamant 4, diamant enchanté 12/5/13 | `identique` | — |
| Boucher | métier | hōchōnin : poulet 14, lapin 4, porc 7, nabe 1 (ragoût de lapin), charbon 15, viandes cuites 5 et 8, mouton 7, bœuf 10, nori 10, kokemomo 10 (G22) | `identique` | — |
| Cartographe | métier | ezushi : papier 24, ezu vierge 7, vitre 11, hoiban 1, ezu d'explorateur (G7) ; tokonoma 7, katagami du globe 8 (G8) ; bannières à 2 koban dans les couleurs du pays du marchand (G22) | `identique` | — |
| Tanneur | métier | kawashi : mêmes prix, pièces teintes au hasard comme Minecraft, multiplicateur 0,2 (G22) | `identique` | — |
| Bibliothécaire (livres enchantés) | métier | shoshi : makimono enchantés (`Book`), papier 24, étagère 9, livre 4, encre 5, verre 4, lanterne à l'unité ; wadokei 5 (horloge), hoiban 4 (boussole), bougies jaune et rouge 3 (G22) | `identique` | — |
| Maçon | métier | ishiku : argile 10, tuiles 10, pierre 20, pierres 16, polies 4, shōnyū ×4 (pierre de goutte), sekiei 12 → 1 (quartz), terres cuites ; niveau 5 : pilier et bloc de sekiei (G22) | `identique` | — |
| Berger (laine, teintures, bannières) | métier | hitsujikai : laine 18, cisailles 2, teintures 12, laine et tapis, futon 3, bannière 3, kakejiku 2 → 3 au niveau 5 (tableau) (G22) | `identique` | — |
| Sans emploi / idiot du village | villageois sans offre | mushoku (prend un poste) et bonkura (une maison sur douze, ne travaille jamais) (`settle_villagers`) (D11a) | `identique` | — |
| Poste de travail : le bloc pris donne le métier (13 blocs) | choisir ses marchands | `job_site`, `profession_of_site` (tatara, fumoir, yakuen, composteur, taru, yumishi, kama, kendai, ishikiri, métier à tisser, kajiba, toishi, ezudai) ; poste libre à 48 blocs, perte du métier (D11a) | `identique` | — |
| Niveaux novice → maître (10/70/150/250 XP), 2 offres de plus par niveau, tirées au hasard | progression du marchand | `LEVEL_XP`, minarai → oyakata, deux offres tirées par niveau, montée 40 ticks après (D11a) | `identique` | — |
| Utilisations max par offre (16, 12, 3…) et réassort 2 fois par jour au poste | rareté | usages par offre, réassort au poste deux fois par jour au plus et rattrapage de la demande (`Offer::restock`) (D11a) | `identique` | — |
| Prix variables (demande, multiplicateur 0,05 ou 0,2) | économie vivante | `Offer::price` : base + demande − réputation − Héros (D11a) | `identique` | — |
| Réputation (ragots), rabais après guérison d'un zombie | relation | ragots (GossipContainer) à cinq sortes, bavardage, oubli (D11b) ; guérison du tsukimono (`tsuki_cure`, `server/src/mobs/tsukimono.rs`) +20/+25 | `identique` | — |
| Héros du village : −30 % puis −6,25 %/niveau | récompense du raid | `trade::Offer::price(rep, hero)` | `identique` | voir § 22 |
| Marchand ambulant (+ 2 lamas, 40-60 min) | offres rares | gyōshōnin et deux kamoshika (`server/src/mobs/gyoshonin.rs`) : 24 000 ticks, chance 25/50/75 %, séjour 48 000 ticks, 9 offres (`trader_offers`) (D11g) | `identique` | — |
| Échange interrompu si l'on s'éloigne | — | `TRADE_REACH` 7 blocs des yeux à la boîte du marchand (G8, `trade_partner`, `server/src/village.rs`) | `identique` | 7 blocs |

## 22. Raids et présages

Sources Minecraft : `world/entity/raid/Raid.java` (vagues 3/5/7, 48 000 ticks max, Héros 48 000 ticks),
`effect/BadOmenMobEffect.java`, `RaidOmenMobEffect.java`, `Consumables.OMINOUS_BOTTLE`. Epicube :
`server/src/mobs/raid.rs` (D11k), les assaillants dans `server/src/mobs/` (D11h-j), le bonshō dans
`server/src/village.rs` et `server/src/bonsho.rs` (D11c, D16f).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Mauvais présage (bouteille sinistre, niveaux I-V, 100 min) | provoquer un raid | fiole du mauvais présage, `BAD_OMEN` niveaux I-V, `BOTTLE_TICKS` 120 000 (`server/src/farm.rs`, `mobs/raid.rs`) (D11k) | `identique` | fiole du mauvais présage |
| Présage de raid : 30 s en entrant au village, puis le raid | compte à rebours | `raid_omens`, `OMEN_TICKS` 600 : village = lieu tenu à une section près ; centre = moyenne des lieux à 64 blocs ; absorption à 96 (D11k) | `identique` | présage de raid |
| Raid : 3 / 5 / 7 vagues (Facile / Normal / Difficile), +1 vague bonus si présage > I | défendre le village | `tick_raid`, `spawn_wave` (tables `PER_WAVE` de Minecraft, répit 300, conque, barre `RaidBar`, victoire, défaite, fête 600) (D11k) | `identique` | « Raid des nobushi » |
| Pillards (pillard, vindicateur, évocateur, ravageur, sorcière, vex) | assaillants | nobushi, sanzoku, onmyōji, ushi-oni (et ses cavaliers), yamauba, shikigami (D11h-j) ; la yamauba soigne l'assaillant blessé le plus proche pendant le raid (G9, `yama_heal`) | `identique` | — |
| Patrouilles de pillards (capitaine porteur de bannière) | menace errante | bandes de nobushi et leur chef à la hata (`patrol_spawner`, `server/src/mobs/nobushi.rs`) (D11h) | `identique` | bandes de nobushi |
| Cloche du village (alerte, fait luire les pillards) | défense | bonshō à quatre accroches (D16f) : résonne 45 ticks après le coup si des assaillants sont à 32 blocs, `MobGlow` 60 ticks à 48 blocs (`bell_rung`, `ring_out`) ; G9 : entre deux vagues, les villageois courent au bonshō de leur rassemblement et le sonnent (RingBell, une chance sur vingt par tick à 3 blocs) | `identique` | — |
| Héros du village (40 min, rabais, cadeaux des villageois) | récompense | `HERO_OF_THE_VILLAGE`, `HERO_TICKS` 48 000, prix, `gift_to_hero` (sans carte : il n'y en a pas) (D11k) | `identique` | Héros du village |
| Fin du raid après 40 min sans victoire | limite | `MAX_TICKS` 48 000 (`server/src/mobs/raid.rs`) | `identique` | même règle |
| Présage d'épreuve (chambres d'épreuve) | défi optionnel | `TRIAL_OMEN` (E7d, `server/src/shiren.rs`) : un autel des épreuves qui voit un joueur au mauvais présage le change en présage de l'épreuve, 15 minutes par niveau (sans raccourcir un présage plus long) ; l'autel qui voit ce présage devient maudit | `identique` | « Shiren no kizashi » |

---

## Ordre de travail proposé

Ordre proposé le 1er décembre 2026, rangé pour que chaque lot s'appuie sur les précédents. Ces quinze lots ont été
réalisés par les phases A à F (voir le Suivi de `docs/parite-minecraft.md`) ; ce qui reste est listé plus haut,
dans « Les manques les plus importants ».

| Lot | Contenu | Dépend de | Effort |
|---|---|---|---|
| 1. Socle : effets et blessures | Système d'effets (genre, niveau, durée, icône, cumul) remplaçant les trois minuteurs ; un seul chemin `blesser(genre)` (feu, lave, noyade, faim, vide, chute) avec invulnérabilité, Protection et fatigue du dégât ; état « en feu » ; lait/amazake. | — | gros |
| 2. Réglages fins de survie | Marche gratuite, sauts 0,05/0,2, nage, soin fractionnaire, Paisible exact, souffle 15 s, faim 0,1/s, manger en 1,6 s, piles de 16, four à 10 s, difficulté hors JcJ, lave qui enflamme, cactus/suffocation. | 1 | petit |
| 3. Expérience complète | Orbes hitodama, 7 × niveau à la mort, XP de cuisson, d'élevage, de pêche, de commerce ; cristal 2-5 ; ryūjin 12 000/500 ; fiole de ki. | — | moyen |
| 4. Main secondaire | Case de main gauche, touche d'échange, bouclier + arme, nourriture et torche à gauche ; glisser/répartir, double-clic, touches 1-9, clic molette. | — | moyen |
| 5. Objets de survie à effet | Kinmomo, pêche de Seiōbo, migawari (totem), mizuame, kagami-mochi, carotte dorée, aliments manquants. | 1, 4 | petit |
| 6. Enchantements complets | Makimono (livres), 28 enchantements manquants (en commençant par Harai, Mushi-barai, Kagutsuchi, protections, Hi-ya, Oshi-ya, Mizugumo, malédictions), enchantabilité et fenêtres de coût, enclume complète (livres, coût, pénalité, 40, renommage, matériau, usure de l'enclume), toishi (meule). | 1, 3 | gros |
| 7. Alambic et potions | Yakuen, tokkuri, base reishi, 20 familles, prolonger/renforcer/inverser, fioles éclatantes et persistantes, ya enduites. | 1, 6 (livres/flèches) | gros |
| 8. Sommeil, mort, réapparition | Futon : 5 s, pourcentage, yōkai proches, futon cassé = point perdu, lit qui enflamme ; rayon d'apparition ; tōrō de rappel ; messages de mort ; ittan-momen (fantômes). | 1 | moyen |
| 9. Règles et commandes | `/regle` avec les règles utiles (garder_inventaire, reapparition_immediate, pourcentage_sommeil, cycle_du_jour…), `/effet`, `/heure` complet, `/xp` complet, sélecteurs `@`, `/titre`, `/tableau`, `/equipe`, `/remplir`/`/poser`, `/sagasu`. | 1, 3, 8 | moyen |
| 10. Postes de travail | Kajiba (amélioration qui garde tout, kata), établi d'ishiku, tatara (haut fourneau), irori qui brûle et s'éteint, hata et nobori, kamon. | 6 | moyen |
| 11. Orientation | Hōi-ban, jiseki, hōi-ban des âmes, wadokei, tōmegane, ezu et table d'Inō, barre de repérage. | 10 (table d'Inō) | moyen |
| 12. Villageois complets | 13 métiers liés à leur poste, niveaux et tirages, stocks et réassort, prix variables, réputation, gyōshōnin. | 3, 6 (makimono), 10, 11 | gros |
| 13. Raids et présages | Daikyō, nobushi et leurs vagues, tsurigane, Héros du village, patrouilles. | 1, 12 | gros |
| 14. Armes restantes | Dōkyū (arbalète) et ses enchantements, yari complet (loyauté, impulsion, mêlée 9, lances par matière), tetsubo (courbe 4/2/1, Omoshi, Kudaki), perle lancée, flèche-luciole, contreparties du coup en sprint, recul additif. | 1, 6 | moyen |
| 15. Progrès et statistiques | Carnet du pèlerin (compteurs), emaki des exploits (arbre, déclencheurs, annonces, récompenses), recueil de recettes à débloquer et règle `fabrication_limitee`. | tout le reste (les déclencheurs portent sur tout) | moyen |
