# 03 — Survie et mécaniques du joueur : Minecraft 26.3 face à Epicube Craft

Inventaire fait le 1er décembre 2026, en relisant les deux codes : Minecraft Java 26.3 décompilé
(`sources/client-26.3`, chemins `net/minecraft/…` et `data/minecraft/…`) et Epicube Craft
(ce dépôt, chemins relatifs à sa racine). Aucun code n'est recopié : seules les règles et les
chiffres sont repris. Les notes `notes/04-physique-et-combat.md` (déplacements, combat, faim) et
`notes/08-contenu-par-donnees.md` (recettes, échanges, progrès) sont la base ; ce qui y est déjà détaillé n'est que rappelé.

**Légende de la colonne « État »**
- `identique` : même rôle et mêmes chiffres (à l'arrondi près), même si le nom ou le thème diffèrent.
- `différent` : la chose existe mais la règle ou les chiffres changent (l'écart est donné). Pour les règles de jeu :
  le comportement par défaut existe mais ne se règle pas.
- `absent` : rien qui joue ce rôle dans Epicube.
- « à vérifier » : je n'ai pas pu trancher en lisant le code.

Unités : 20 ticks = 1 seconde ; « PV » = points de vie (2 par cœur).

---

## Résumé chiffré

**501 éléments** passés en revue dans 23 tableaux : **127 identiques (25 %)**, **107 différents (21 %)**,
**267 absents (53 %)**.

| Catégorie | Éléments | Identiques | Différents | Absents |
|---|---|---|---|---|
| 1. Vie, faim, saturation, régénération | 21 | 11 | 8 | 2 |
| 2. Blessures de l'environnement | 9 | 1 | 4 | 4 |
| 3. Mort et réapparition | 11 | 7 | 2 | 2 |
| 4. Expérience | 15 | 6 | 4 | 5 |
| 5. Lit et sommeil | 9 | 8 | 0 | 1 |
| 6. Combat (reste après la note 04) | 28 | 11 | 10 | 7 |
| 7.1 Enchantements (les 43) | 43 | 14 | 1 | 28 |
| 7.2 Table, livres, enclume, meule | 18 | 9 | 4 | 5 |
| 8. Effets de statut (40 effets + socle) | 43 | 0 | 5 | 38 |
| 9. Alambic et potions | 28 | 0 | 0 | 28 |
| 10. Nourriture | 33 | 12 | 5 | 16 |
| 11. Inventaire | 20 | 10 | 1 | 9 |
| 12. Fabrication et livre de recettes | 10 | 4 | 4 | 2 |
| 13. Fours et combustibles | 11 | 5 | 3 | 3 |
| 14. Postes de travail | 8 | 1 | 1 | 6 |
| 15. Cartes, boussoles, horloges | 9 | 1 | 0 | 8 |
| 16. Progrès et statistiques | 6 | 4 | 1 | 1 |
| 17. Modes de jeu | 8 | 5 | 3 | 0 |
| 18. Difficultés | 6 | 3 | 1 | 2 |
| 19. Règles de jeu (59) | 59 | 3 | 23 | 33 |
| 20. Commandes (≈ 90, regroupées) | 73 | 8 | 17 | 48 |
| 21. Villageois et commerce | 24 | 3 | 8 | 13 |
| 22. Raids et présages | 9 | 7 | 2 | 0 |
| **Total** | **501** | **129** | **106** | **266** |

Ce qui est déjà très proche de Minecraft : la faim et la saturation, la courbe d'expérience, la table d'enchantement
(prix des offres, poids, niveaux max, incompatibilités des 15 enchantements présents), la charge d'attaque, le
bouclier, les combustibles, les modes de jeu et les difficultés. Les chiffres d'Epicube ont visiblement été calés sur
Minecraft (le paysan achète 20 blés pour un koban comme le fermier pour une émeraude, la soupe miso vaut le ragoût de
champignons, le nabe le ragoût de lapin). Ce qui manque est surtout **ce qui repose sur un système absent** : effets de
statut, main secondaire, livres, orbes, progrès.

## Les 15 manques les plus importants, classés

1. **Un vrai système d'effets de statut** (durée, niveau, icône, cumul, lait) : Epicube n'a que trois minuteurs codés
   en dur (nausée, poison, thé, `server/src/lib.rs:276-279`). Tout le reste en dépend : potions, pommes d'or, balises,
   totem, Aura de feu, flèches à effet, commande `/effet`. 33 effets sur 40 manquent.
2. **Alambic et potions** (20 familles, versions longues/fortes, jetables, persistantes, flèches à effet) : rien.
3. **Main secondaire** : pas de deuxième main, donc ni bouclier + arme, ni torche à gauche, ni totem, ni carte en main.
4. **Livres enchantés et enclume complète** : pas de livre, l'enclume ne fusionne que deux objets identiques, coût
   simplifié, ni renommage, ni réparation par matériau, ni pénalité de travail, ni limite « trop cher » ; pas de meule.
5. **28 enchantements sur 43 manquent** (Châtiment, Fléau des arthropodes, Aura de feu, Flamme, Frappe, les trois
   protections spécialisées, Agilité aquatique, Semelles givrantes, malédictions…).
6. **État « en feu » et dégâts de l'environnement** : pas de brûlure (lave sans feu, pas de feu, cactus, suffocation,
   magma) ; l'invulnérabilité et la Protection ne s'appliquent qu'à une partie des blessures.
7. **Expérience complète** : pas d'orbes, pas d'XP de cuisson, d'élevage, de pêche ni de commerce ; à la mort tout est
   perdu au lieu de lâcher 7 × niveau (100 au plus).
8. **Règles de jeu et commandes** : 3 règles réglables sur 59 (et seulement par script de mode), 17 commandes sur
   environ 90 ; manquent surtout `/gamerule`, `/effect`, `/weather`, `/execute`, `/title`, `/scoreboard`, sélecteurs `@p`.
9. **Commerce villageois** : 5 métiers sur 13, 6 offres fixes, ni niveaux, ni stock, ni réassort, ni prix variables,
   ni réputation, ni marchand ambulant.
10. **Sommeil multijoueur** : un seul dormeur fait passer la nuit à l'instant ; ni attente de 5 s, ni pourcentage,
    ni monstres qui empêchent de dormir ; le makura-gaeshi (le fantôme) vient après 3 nuits blanches depuis D10k.
11. **Objets de survie à effet** : pomme d'or, pomme dorée enchantée, totem d'immortalité, lait, miel, gâteau.
12. **Postes de travail** : tailleur de pierre, table de forge (l'amélioration tamahagane perd enchantements et usure),
    haut fourneau, métier à tisser, table de cartographie.
13. **Orientation** : cartes, boussoles, magnétite, boussole de récupération, horloge, longue-vue, barre de repérage.
14. **Progrès et statistiques** : aucun des 121 progrès, aucun compteur.
15. **Raids et présages** : faits depuis D11k (fiole du mauvais présage, présage de raid, vagues, bonshō, Héros du village) ; le présage d'épreuve aussi (E7d).

---

## 1. Vie, faim, saturation, épuisement, régénération

Sources Minecraft : `world/food/FoodData.java`, `FoodConstants.java`, `Foods.java`, `server/level/ServerPlayer.java`
(`tickRegeneration`), `world/entity/player/Player.java`. Sources Epicube : `server/src/lib.rs` (`tick_survival`, ligne
2667), `server/src/farm.rs` (`eat`, ligne 258), `shared/src/items.rs` (`meal`, ligne 349).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Vie de 20 PV | réserve de vie | `hp: 20.0` (`server/src/lib.rs:644`) | `identique` | — |
| Faim de 0 à 20 | jauge de nourriture | `hunger` (`server/src/lib.rs:645`) | `identique` | — |
| Saturation : départ 5, jamais au-dessus de la faim | réserve cachée qui se vide d'abord | `saturation: 5.0` (`server/src/lib.rs:666`), plafond (`server/src/farm.rs:270`) | `identique` | — |
| Saturation d'un aliment = nutrition × facteur × 2 | valeur réelle d'un repas | table `meal` (`shared/src/items.rs:349`) | `identique` | — |
| Épuisement : à 4, −1 saturation sinon −1 faim | consommation | `server/src/lib.rs:2713-2722` | `identique` | — (Minecraft plafonne l'épuisement à 40, sans effet en pratique) |
| Marcher : 0 d'épuisement ; s'accroupir : 0 | marcher ne coûte rien | 0,01 par bloc (`server/src/lib.rs:2682`) | `différent` | passer à 0 |
| Sprinter : 0,1 par bloc | courir coûte | déduit d'une vitesse > 5 blocs/s (`server/src/lib.rs:2682`) : un recul ou une glissade comptent comme sprint | `différent` | compter d'après l'état « sprint » |
| Nager : 0,01 par bloc (3 axes) | nager coûte un peu | compté comme la marche, à l'horizontale seulement | `différent` | tarif propre, vertical compris |
| Saut 0,05 ; saut en sprint 0,2 | sauter coûte | rien | `absent` | même règle |
| Coup porté 0,1 | se battre coûte | `server/src/lib.rs:1035`, `server/src/mobs.rs:826` | `identique` | — |
| Bloc cassé 0,005 | miner coûte | `server/src/lib.rs:1954` | `identique` | — |
| Dégât reçu : épuisement du type de dégât (0,1 pour presque tous, 0 chute/faim) | encaisser fatigue | rien (`server/src/mobs.rs:679` `strike`) | `absent` | même règle |
| Soin rapide : faim 20 et saturation > 0, toutes les 10 ticks, soigne min(saturation, 6)/6 PV | bien nourri on guérit vite | +1 PV toutes les 0,5 s pour 6 d'épuisement, même si la saturation est < 6 (`server/src/lib.rs:2726-2732`) | `différent` | soin fractionnaire comme Minecraft |
| Soin lent : faim ≥ 18, +1 PV toutes les 80 ticks, +6 d'épuisement | régénération normale | `server/src/lib.rs:2733-2738` | `identique` | — |
| Famine : faim 0, 1 dégât toutes les 80 ticks, plancher 10 PV (Facile) / 1 PV (Normal) / mort (Difficile) | punir le jeûne | `server/src/lib.rs:2739-2742`, `shared/src/rules.rs:63` | `identique` | — |
| Courir interdit si faim ≤ 6 | faim et mobilité | `client/src/lib.rs:1966-1970` | `identique` | — |
| Paisible : +1 PV et +1 saturation par seconde, +1 faim toutes les 10 ticks | Paisible sans souci | +1 PV et +1 faim par seconde, épuisement remis à 0 (`server/src/lib.rs:2744-2751`) | `différent` | faim +1 toutes les 0,5 s, saturation +1/s |
| Manger dure 1,6 s (0,8 s pour l'algue séchée), en avançant à 20 % de vitesse | manger expose | instantané, puis 0,9 s d'attente (`server/src/farm.rs:266`, `:285`) | `différent` | geste de 1,6 s (baguettes portées à la bouche), interrompu si on lâche |
| On ne mange pas le ventre plein, sauf aliments « toujours comestibles » | gérer ses vivres | thé seul accepté le ventre plein (`server/src/farm.rs:264-267`) | `identique` | — |
| Interface : barre de faim qui tremble à saturation 0, cœurs verts (poison), noirs (wither), gelés, dorés (absorption) | lire son état | cœurs verts au poison (`client/src/hud.rs:728`) ; pas de tremblement ni autres cœurs | `différent` | cœurs teintés par effet, ventre qui gargouille |
| Souffle : 300 ticks (15 s), puis 2 dégâts par seconde ; recharge 4 fois plus vite | noyade | 10 s, puis 2 dégâts/s ; recharge ×4 (`server/src/lib.rs:2753-2767`) | `différent` | passer à 15 s |

## 2. Blessures de l'environnement

Sources Minecraft : `data/minecraft/damage_type/*.json` (51 types), `Entity.java` (`lavaHurt`, `lavaIgnite`),
`LivingEntity.java`. La chute est détaillée dans la note 04 (§ 2.8 et § 5).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Chute : distance cumulée, 3 blocs sûrs, Protection et Chute amortie, blocs amortisseurs (foin ×0,2, slime 0) | danger du relief | `fall_hurt` (`server/src/lib.rs:1610`) : sommet − sol, Protection + 3 × Chute amortie, aucun bloc amortisseur | `différent` | natte de paille / bloc de mochi qui amortit |
| Lave : 4 dégâts (armure comprise) et feu 15 s | danger majeur | 4 dégâts toutes les 0,5 s, armure comprise, **pas de feu ensuite** (`server/src/lib.rs:2771-2777`) | `différent` | brûler encore 15 s après |
| État « en feu » : 1 dégât/s, éteint par l'eau, Résistance au feu | brûlure | rien | `absent` | « Moyasu » : flammes sur le corps, 1 dégât/s |
| Bloc de feu, feu de camp, magma (1 dégât), baies sucrées, cactus (1 dégât) | blocs qui blessent | feu et onibi (1 et 2), cactus (1), buisson de kokemomo (1 à qui y bouge, D6g) | `différent` (feu de camp et magma : voir leurs lots) | — |
| Suffocation dans un bloc : 1 dégât / 0,5 s | ne pas rester dans un mur | rien | `absent` | « Oshitsubushi » (écrasé) |
| Vide : 4 dégâts toutes les 10 ticks sous le monde | sortie du monde | 4 dégâts / 0,5 s sous y = −20, sans armure (`server/src/lib.rs:2772-2776`) | `identique` | — (seul le seuil d'altitude diffère) |
| Gel (poudreuse) : dégâts après 7 s | danger du froid | rien | `absent` | « Yuki-onna no iki » (souffle glacé) |
| Toutes les blessures passent par le même chemin (invulnérabilité 0,5 s, Protection, « genre » de dégât) | cohérence | seuls les coups et la chute ; lave, noyade, faim, vide retirent la vie directement | `différent` | un seul `blesser(genre)` (idée 3 de la note 04) |
| Messages de mort selon la cause (51 genres, « tué par X avec Y ») | récit de la mort | « X est mort » (`server/src/lib.rs:2810`) | `différent` | messages façon haïku (« X a rejoint ses ancêtres sous la lave ») |

## 3. Mort et réapparition

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| L'inventaire et l'armure tombent, dispersés | prix de la mort | `kill` (`server/src/lib.rs:2803-2809`) | `identique` | — |
| L'expérience : min(7 × niveau, 100) points lâchés en orbes, le reste perdu | récupérer une partie | tout est mis à 0, rien n'est lâché (`server/src/lib.rs:2801`) | `différent` | lâcher des « hitodama » d'expérience |
| Objets au sol : disparaissent après 5 min | course pour récupérer | 300 s (`server/src/lib.rs:1838`) | `identique` | — |
| Réapparition : 20 PV, faim 20, saturation 5, effets effacés | repartir neuf | `respawn` (`server/src/lib.rs:2838-2845`) | `identique` | — |
| Lit = point de réapparition ; lit détruit ou bouché → point du monde (avec message) | base sûre | `respawn_point` (`server/src/sommeil.rs`) : on se relève à côté du futon s'il a encore ses deux moitiés et de la place autour ; sinon le point est perdu, avec son message (C10, D5g) | `identique` | — |
| Rayon de réapparition autour du point du monde (règle, 10 blocs) | éparpiller les nouveaux | `spawn_spot` (`server/src/sommeil.rs`), règle `rayon_apparition` (C10) | `identique` | — |
| Ancre de réapparition (Nether, chargée à la pierre lumineuse, explose ailleurs) | réapparaître hors surface | rien : mourir dans l'Abîme ramène à la surface (`server/src/lib.rs:2851-2857`) | `absent` | « Tōrō de rappel » : lanterne de pierre de l'Abîme chargée de cristal de braise |
| Mort dans une autre dimension : retour au point de réapparition | — | `server/src/lib.rs:2851-2857` | `identique` | — |
| Écran de mort : « Réapparaître » / « Écran titre » et score (XP totale) | — | `Entrée` pour réapparaître (`docs/jouer.md:35`) ; score : à vérifier | `différent` | afficher le score sur un ema |
| Extrême : spectateur après la mort | une seule vie | `server/src/lib.rs:2829-2836` | `identique` | — |
| Totem d'immortalité (en main : survit à 1 PV, Régénération II 45 s, Absorption II 5 s, Résistance au feu 40 s) | seconde chance | `items::OMAMORI`, `Server::omamori_saves` (D11i) | `identique` | « Migawari » : poupée de paille qui meurt à ta place (omamori de substitution) |

## 4. Expérience

Sources Minecraft : `Player.java` (`getXpNeededForNextLevel`, `giveExperiencePoints`, `getBaseExperienceReward`),
`ExperienceOrb.java`, recettes de cuisson (`experience`), `Villager.java` (`rewardTradeXp`).
Epicube : `shared/src/ench.rs:163-184`, `server/src/lib.rs:1659-1686`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Points pour le niveau suivant : 2n+7 (n < 16), 5n−38 (16-30), 9n−158 (> 30) | courbe de progression | `to_next` (`shared/src/ench.rs:163`) | `identique` | — |
| Barre verte et niveau au-dessus de la barre rapide | lire son XP | `client/src/hud.rs:683-693` | `identique` | — |
| Orbes d'expérience (entités, attirées à 8 blocs, fusionnent, ramassées une par tick) | aller chercher son XP | remise directe au joueur (`give_xp`, `server/src/lib.rs:1659`) | `différent` | orbes « hitodama » vertes qui volent vers le joueur |
| Monstre : 5 points (+1 à 3 par pièce d'équipement) ; animal : 1 à 3 | récompense du combat | 5 / 1-3 (`server/src/mobs.rs:506-509`) ; les monstres d'Epicube n'ont pas d'équipement | `identique` | — |
| Boss : dragon 12 000 points la 1re fois, 500 ensuite ; wither 50 | récompense du boss | le ryūjin donne 5 points comme un monstre (`server/src/mobs.rs:508`) | `différent` | ryūjin : 12 000 puis 500 |
| Minerais : charbon 0-2, diamant/émeraude 3-7, lapis 2-5, redstone 1-5, quartz 2-5, or du Nether 0-1 ; générateur 15-43 | récompense du minage | charbon 0-2, reiseki 1-5, diamant 3-7, gunjō (lapis) 2-5, or de Yomi 0-1, générateur 15-43 (`shared/src/items.rs`, `block_xp`) | `identique` (D5d ; ni émeraude ni quartz) | — |
| Toucher de soie : pas d'XP de minerai | choix soie / XP | `server/src/lib.rs:1970` | `identique` | — |
| Élevage : 1 à 7 points | récompense de l'éleveur | rien (l'élevage existe) | `absent` | même règle |
| Pêche : 1 à 6 points | récompense du pêcheur | rien (`server/src/farm.rs:184`) | `absent` | même règle |
| Commerce : 3 à 6 points (+5 si le villageois monte de niveau) | récompense du marchand | rien | `absent` | même règle |
| Cuisson : XP par recette (fer 0,7 ; or 1 ; nourriture 0,35 ; verre 0,1…), rendue en sortant le résultat | récompense du four | rien | `absent` | même règle |
| Fiole d'expérience : 3 à 11 points | XP en réserve | rien | `absent` | « Fiole de ki » |
| Raccommodage : 2 points d'usure réparés par point d'XP, sur un objet équipé au hasard | réparer en jouant | objet en main puis armure, dans l'ordre (`server/src/lib.rs:1662-1671`) | `identique` | — (Minecraft tire l'objet au hasard, main secondaire comprise) |
| Payer des niveaux (table, enclume) : on garde la part du niveau en cours | coût en niveaux | `pay_levels` (`server/src/lib.rs:1679`) | `identique` | — |
| Son de montée tous les 5 niveaux | fêter le palier | un son à chaque gain (`server/src/lib.rs:1675`) | `différent` | gong de temple tous les 5 niveaux |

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

Le détail (formules, lignes) est dans `notes/04-physique-et-combat.md` § 2.11-2.12 et § 5. Lignes actuelles d'Epicube :
`hit_player` (`server/src/lib.rs:999`), `strike` (`server/src/mobs.rs:679`), bouclier (`server/src/combat.rs:66`), arc
(`server/src/combat.rs:13`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Charge d'attaque : dégâts × (0,2 + 0,8 t²) | rythme du combat | `charge` (`shared/src/items.rs:323`) | `identique` | — |
| Bonus d'enchantement × t (linéaire) | Tranchant et charge | bonus multiplié par 0,2 + 0,8 t² comme la base (`server/src/lib.rs:1027`) | `différent` | — |
| Critique ×1,5 en retombant, sans sprint | coup sauté | `server/src/lib.rs:1023-1025` | `identique` | — |
| Balayage : 1 + dégâts × n/(n+1) aux voisins | Fauchage | `swept` (`server/src/lib.rs:777`) | `identique` | — |
| Coup de recul en sprint | repousser | `server/src/lib.rs:1042` | `identique` | — |
| Après un coup en sprint : attaquant ralenti ×0,6 et sprint coupé | contrepartie | rien | `absent` | même règle |
| Recul additif côté client (½ vitesse + recul) | enchaînements | la vitesse est remplacée (`client/src/lib.rs:1366`, note 04) | `différent` | — |
| Résistance au recul (netherite 0,1 par pièce) | armure lourde | tamahagane 0,1 par pièce (`shared/src/items.rs:208`) | `identique` | — |
| La difficulté ne change que les dégâts des créatures | JcJ égal | elle s'applique aussi aux coups entre joueurs (`server/src/mobs.rs:682`) | `différent` | n'appliquer qu'aux créatures |
| Invulnérabilité 0,5 s, un coup plus fort passe pour la différence | rythme | `server/src/mobs.rs:686-696` | `identique` | — |
| Bouclier : actif après 0,25 s | timing de parade | `server/src/combat.rs:68` | `identique` | — |
| Bouclier : pare tout ce qui vient dans ±90° | angle | ±78° environ (`server/src/combat.rs:74`) | `différent` | — |
| Bouclier : une hache le baisse 5 s | contre-jeu | `server/src/combat.rs:87-93` | `identique` | — |
| Bouclier : usure 1 + ⌊dégâts⌋ si le coup fait ≥ 3, rien sinon | durée du bouclier | ⌈dégâts⌉, au moins 1 (`server/src/combat.rs:78`) | `différent` | — |
| Bouclier décoré d'une bannière | se distinguer | `shared::nobori::decorate` (D5i) : un bouclier tate sans motifs et une bannière ; il prend le fond et les motifs, garde usure et enchantements, se nomme d'après sa couleur ; l'étoffe se voit sur le pavois | `identique` | — |
| Arc : tension (t² + 2t)/3, tir refusé sous 0,1 | maîtrise de l'arc | `draw_power` (`shared/src/items.rs:329`), `server/src/combat.rs:28` | `identique` | — |
| Arc : flèche à 3 blocs/tick (60 blocs/s) | portée | 42 blocs/s (`server/src/combat.rs:9`) | `différent` | 60 blocs/s |
| Arc : dégâts ⌈vitesse × 2⌉ (6 à fond) + critique aléatoire jusqu'à +5 à pleine tension | puissance | 2 + 7 × tension, +2 une fois sur 4 à fond (`server/src/combat.rs:40-41`) | `différent` | — |
| Flèche spectrale (Surbrillance 10 s) | repérer | rien | `absent` | « Ya de hotaru » : flèche-luciole |
| Arbalète (9 dégâts, charge 1,25 s, Tir multiple, Perforation, fusées) | arme lourde à distance | rien | `absent` | « Dōkyū » (arbalète à répétition) |
| Trident : lancer 8, mêlée 9, 250 d'usure | arme marine | yari : lancer 8, mêlée 7, 250 (`shared/src/items.rs:144`, `server/src/combat.rs:44-48`, `:315`) | `différent` | mêlée 9 |
| Lances de 26.3 (7 matières, estoc chargé, enchantement Élan) | allonge | un seul yari | `différent` | yari en bois, pierre, fer… |
| Masse : +4/bloc jusqu'à 3, +2 jusqu'à 8, +1 au-delà, dès 1,5 bloc ; annule la chute | coup plongeant | tetsubo : +3/bloc au-delà de 1,5, plafond +18 (`server/src/lib.rs:1028-1031`) | `différent` | courbe 4/2/1 sans plafond |
| Perle de l'Ender lancée (téléporte, 5 dégâts) | déplacement | la perle sert à fabriquer ; seule la pêche céleste téléporte (`server/src/realms.rs:212`) | `absent` | lancer la perle de yūrei |
| Boule de neige, œuf (lancés) | gêner, faire naître des poussins | rien ; le kunai (4 dégâts) est l'arme de jet maison | `absent` | œuf de grue lancé |
| Charge de vent (rafale, saut propulsé) | mobilité | rien | `absent` | « Fūjin-dama » |
| Élytres : 432 d'usure, 1 par seconde de vol | planer | robe hagoromo (`server/src/hagoromo.rs`, D13m : portée sur le torse, Solidité, un cran restant, choc contre les murs `fly_into_wall`) | `identique` | — |
| Fusée d'artifice pour accélérer en vol | propulsion | rien | `absent` | « Hanabi » de propulsion |

## 7. Enchantements

Sources Minecraft : `data/minecraft/enchantment/*.json` (43 fichiers), `tags/enchantment/*`, `EnchantmentHelper`,
`EnchantmentMenu`, `AnvilMenu`, `GrindstoneMenu`. Epicube : `shared/src/ench.rs` (table `DEFS` ligne 56),
`server/src/lib.rs:1688-1766`. Les poids de tirage, niveaux max et incompatibilités des 15 enchantements présents sont
**identiques** à Minecraft (vérifiés un par un).

### 7.1 La liste

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Tranchant I-V (+0,5 × niv + 0,5) | dégâts | `SHARPNESS`, `sharp` (`server/src/lib.rs:769`) | `identique` | — |
| Châtiment I-V (+2,5/niv contre morts-vivants) | anti-morts-vivants | rien | `absent` | « Harai » (purification) : contre oni, squelettes, yūrei |
| Fléau des arthropodes I-V (+2,5/niv, Lenteur IV) | anti-insectes | rien | `absent` | « Mushi-barai » : contre araignées et lanternes bombyx |
| Recul I-II | repousser | `KNOCKBACK` (`server/src/lib.rs:1042`) | `identique` | — |
| Aura de feu I-II (enflamme 4 s/niv) | brûler la cible | rien | `absent` | « Kagutsuchi » (dieu du feu) |
| Butin I-III (+1 objet max/niv) | butin des créatures | `LOOTING` (`server/src/mobs.rs:521`) | `identique` | — (le +1 % d'objet rare par niveau manque) |
| Fauchage I-III (ratio n/(n+1)) | balayage | `SWEEPING` (`server/src/lib.rs:777`) | `identique` | — |
| Efficacité I-V (+niv² + 1 de vitesse) | miner vite | `break_time_with` (`shared/src/items.rs:599-601`) | `identique` | — |
| Fortune I-III | plus de minerai | `drops_with` (`shared/src/items.rs:622`) | `identique` | — |
| Toucher de soie | bloc intact | `shared/src/items.rs:616-618` | `identique` | — |
| Solidité I-III (outils 1/(n+1) ; armure 60 % + 40 %/(n+1)) | durer | `Client::wear`, `absorb` (`server/src/lib.rs:307`, `:329`) | `identique` | — |
| Raccommodage (trésor) | réparer par l'XP | `MENDING` (`server/src/lib.rs:1659`) | `identique` | — |
| Protection I-IV (1 point/niv, 80 % max) | défense | `absorb` (`server/src/lib.rs:318`) | `identique` | — |
| Protection contre le feu I-IV (2/niv, brûlure raccourcie) | défense feu | rien | `absent` | « Hi-yoke » (charme anti-feu) |
| Protection contre les explosions I-IV (2/niv, recul réduit) | défense explosions | rien | `absent` | « Baku-yoke » |
| Protection contre les projectiles I-IV (2/niv) | défense flèches | rien | `absent` | « Ya-yoke » (vrai omamori contre les flèches) |
| Chute amortie I-IV (3 points/niv) | défense chute | `fall_hurt` (`server/src/lib.rs:1616`) | `identique` | — |
| Épines I-III (15 %/niv par pièce, 1 à 5 dégâts, +2 d'usure) | renvoyer | 15 % × somme des niveaux portés, 1 à 4 dégâts, pas d'usure (`server/src/lib.rs:1060-1065`) ; cuirasse seule | `différent` | tirage par pièce, 1-5, usure +2 |
| Apnée I-III | souffle | `server/src/lib.rs:2759` | `identique` | — |
| Agilité aquatique (minage ×5 sous l'eau) | miner sous l'eau | rien (il n'y a d'ailleurs pas de malus sous l'eau) | `absent` | « Kappa no te » |
| Agilité aquatique « Depth Strider » I-III | nager vite | rien | `absent` | « Mizugumo » (chaussures ninja pour marcher sur l'eau) |
| Semelles givrantes I-II (trésor) | marcher sur l'eau gelée | rien | `absent` | « Yuki-onna no ashi » |
| Vitesse des âmes I-III (trésor) | vite sur sable des âmes | rien | `absent` | « Tamashii-bashiri » |
| Furtivité I-III (trésor, accroupi plus rapide) | discrétion | rien | `absent` | « Shinobi-ashi » |
| Puissance I-V | flèches fortes | `POWER` (`server/src/combat.rs:34-37`) | `identique` | — |
| Frappe I-II (recul des flèches) | repousser à distance | rien | `absent` | « Oshi-ya » |
| Flamme (flèches en feu 5 s) | brûler à distance | rien | `absent` | « Hi-ya » |
| Infinité | flèches gratuites | `INFINITY` (`server/src/combat.rs:30-33`) | `identique` | — |
| Chance de la mer I-III | pêche | rien | `absent` | « Ebisu no megumi » (dieu des pêcheurs) |
| Appât I-III | pêche plus rapide | rien | `absent` | « Esa » |
| Loyauté I-III | trident qui revient | rien | `absent` | « Chūgi » : le yari revient à la main |
| Impulsion I-III | se propulser dans l'eau | rien | `absent` | « Uzushio » (tourbillon) |
| Canalisation | foudre | rien | `absent` | « Raijin » |
| Empalement I-V (+2,5/niv contre créatures aquatiques) | arme marine | rien | `absent` | « Mori » (harpon) |
| Tir multiple | 3 carreaux | rien | `absent` | « Sanbon-ya » (les trois flèches) |
| Perforation I-IV | traverser | rien | `absent` | « Tsuranuki » |
| Charge rapide I-III | recharger vite | rien | `absent` | « Hayagake » |
| Densité I-V (masse) | coup plongeant plus fort | rien | `absent` | « Omoshi » (poids) pour le tetsubo |
| Brèche I-IV (masse, ignore 15 %/niv d'armure) | percer l'armure | rien | `absent` | « Kudaki » pour le tetsubo |
| Rafale de vent I-III (trésor, masse) | rebondir après le coup | rien | `absent` | « Fūjin no ibuki » |
| Élan I-III (lances, 26.3) | bond en avant | rien | `absent` | « Tsuki » (estoc) pour le yari |
| Malédiction du lien | on ne peut plus l'ôter | rien | `absent` | « Noroi no kizuna » |
| Malédiction de disparition | disparaît à la mort | rien | `absent` | « Kamikakushi » (enlevé par les dieux) |

### 7.2 Table d'enchantement, livres, enclume, meule

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Table d'enchantement (livre, 2 diamants, 4 obsidiennes) | poste d'enchantement | autel, avec le livre depuis D5d (`shared/src/craft.rs`) | `identique` | — |
| Bibliothèques : 15 au plus, anneau à 2 blocs, 2 hauteurs, **air entre la table et l'étagère** | puissance de la table | `shelves` (`server/src/lib.rs:1688-1702`) sans test de l'espace libre | `différent` | — |
| Prix des 3 offres : base = 1-8 + ⌊b/2⌋ + 0..b ; max(base/3, 1), base×2/3+1, max(base, 2b) | coût affiché | `offers` (`shared/src/ench.rs:208-209`) | `identique` | — |
| Paiement : 1/2/3 lapis et 1/2/3 niveaux, niveau requis = prix affiché | payer | gunjō (D5d), dans une case qui ne prend que lui ; un seul objet à enchanter (`server/src/lib.rs`, `enchant` et `click`) | `identique` | — |
| Un enchantement montré par offre | indice | `shown` (`shared/src/ench.rs:240`) | `identique` | — |
| Choix : enchantabilité de la matière (bois 15, pierre 5, fer 14, or 22, diamant 10, netherite 15, cuir 15…), ±15 %, fenêtres coût min/max par niveau, bonus (niv + 1)/50 puis ÷2 | qualité des tirages | même tirage en chaîne (chance (coût+1)/50 puis ÷2) mais niveau proportionnel au prix, sans enchantabilité (`shared/src/ench.rs:218-246`) | `différent` | reprendre enchantabilité et fenêtres |
| Graine d'enchantement changée après chaque enchantement | pas de relance gratuite | `xp_seed` (`server/src/lib.rs:1733`) | `identique` | — |
| Livre et livre enchanté (table, coffres, bibliothécaire) | stocker un enchantement | rien | `absent` | « Makimono » : rouleau enchanté |
| Brillance des objets enchantés, infobulle | reconnaître | `docs/jouer.md:131`, `client/src/hud.rs:306` | `identique` | — |
| Enclume : objet + objet identique **ou** objet + livre | combiner | deux objets identiques seulement (`shared/src/ench.rs:259-267`) | `différent` | accepter les makimono |
| Enclume : coût = Σ (coût d'enclume × niveau) + pénalité 2ⁿ−1 + réparation (+1 par incompatible) | prix croissant | 1 + somme des niveaux obtenus (`shared/src/ench.rs:254`) | `différent` | reprendre la formule |
| Enclume : « Trop cher ! » à 40 niveaux (survie) | plafond | rien | `absent` | « Trop cher ! » |
| Enclume : renommer (1 niveau, 50 caractères) | nommer son arme | rien | `absent` | « Nom calligraphié au pinceau » |
| Enclume : réparer avec le matériau (25 % par unité) | réparer sans sacrifier | rien | `absent` | même règle (lingot, tamahagane, bambou…) |
| Enclume : réparer par sacrifice (+12 % de bonus) | réparer | `forged` (`shared/src/ench.rs:265`) | `identique` | — |
| Enclume abîmée : 12 % de chance par usage (3 états puis casse) | coût caché | rien | `absent` | même règle |
| Meule : retire les enchantements (sauf malédictions), rend de l'XP, répare deux objets (+5 %) | désenchanter | meule toishi `TOISHI` (C8) : ôte tout sauf les malédictions, rend l'expérience en hitodama, réunit deux objets pareils (+5 %), efface les passages à l'enclume ; un makimono vidé redevient un livre | `identique` | — |
| Réparation à l'établi : deux objets usés, +5 %, enchantements perdus | réparer simple | `result` (`shared/src/craft.rs:222-229`) | `identique` | — |

## 8. Effets de statut

Sources Minecraft : `world/effect/MobEffects.java` (40 effets), `*MobEffect.java`. Epicube n'a pas de système d'effets :
trois minuteurs dans `Client` (`queasy_t`, `poison_t`, `tea_t`, `server/src/lib.rs:276-279`) battent toutes les 1,25 s
(`server/src/lib.rs:2684-2712`) ; le client reçoit un octet de drapeaux (`shared/src/proto.rs:232`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Système d'effets (durée, niveau, icône, particules, « le plus fort l'emporte ») | socle | 3 minuteurs sans niveau | `différent` | `effets: Vec<(genre, niveau, secondes)>` |
| Lait : efface tous les effets | remède | seau de lait (D9e) : tous les effets ; le thé vert reste un soin doux | `identique` | — |
| Vitesse (+20 %/niv) | courir | rien | `absent` | « Kaze no ashi » (pieds du vent) |
| Lenteur (−15 %/niv) | entraver | rien | `absent` | « Namari » (plomb) |
| Célérité (+10 %/niv d'attaque, +20 %/niv de minage) | travailler vite | rien | `absent` | « Kiai » |
| Fatigue de minage (×0,3^niv) | gêner le minage | rien | `absent` | « Darui » (lassitude) |
| Force (+3 dégâts/niv) | frapper fort | rien | `absent` | « Oni-chikara » |
| Soin instantané (4 × 2^niv PV) | soigner | rien | `absent` | « Iyashi » |
| Dégâts instantanés (6 × 2^niv) | blesser | rien | `absent` | « Tatari » (malédiction) |
| Saut amélioré (+0,1 saut, +1 bloc de chute sûre /niv) | sauter haut | rien | `absent` | « Tengu no hane » |
| Nausée (écran qui ondule) | désorienter | le mot « nausée » d'Epicube désigne en fait l'effet Faim ; pas d'ondulation | `absent` | « Memai » (vertige) |
| Régénération (1 PV toutes les 50 >> niv ticks) | se soigner | thé vert : 0,5 PV / 1,25 s pendant 10 s, soit 1 PV / 2,5 s = Régénération I (`server/src/lib.rs:2704-2710`) | `différent` | — (pas de niveaux, durée fixe) |
| Résistance (−20 %/niv) | encaisser | rien | `absent` | « Kongō » (adamantin) |
| Résistance au feu | lave, feu | rien | `absent` | « Hi-yoke » |
| Respiration aquatique | souffle illimité | rien (Apnée seulement) | `absent` | « Kappa no kokyū » |
| Invisibilité | se cacher | rien (spectateur seulement) | `absent` | « Kakure-mino » (manteau d'invisibilité du folklore) |
| Cécité | aveugler | rien | `absent` | « Yami-me » |
| Vision nocturne | voir la nuit | rien | `absent` | « Neko-me » (yeux de chat) |
| Faim (+0,005 × (niv+1) d'épuisement par tick = 0,1/s au niv I) | affamer | « nausée » : +0,3/s (`server/src/lib.rs:2692-2695`) | `différent` | 0,1/s par niveau |
| Faiblesse (−4 dégâts) | affaiblir | rien | `absent` | « Nukegara » (mue vide) |
| Poison (1 PV / 25 >> niv ticks, ne tue pas) | empoisonner | 1 PV / 1,25 s sans tuer (`server/src/lib.rs:2698-2703`) = Poison I ; pas de niveaux | `différent` | niveaux (le fugu donne Poison II) |
| Wither (1 PV / 40 >> niv ticks, peut tuer) | dessécher | rien | `absent` | « Kare » (flétrissure) |
| Bonus de vie (+4 PV max/niv) | vie en plus | rien | `absent` | « Inochi no tama » |
| Absorption (+4 PV dorés/niv) | bouclier de vie | rien | `absent` | « Kintsugi » : cœurs dorés |
| Saturation (+niv+1 faim et saturation par tick) | rassasier | rien | `absent` | « Hara-hachi » |
| Surbrillance | voir à travers les murs | rien | `absent` | « Hotaru » (luciole) |
| Lévitation (monte de 0,05 × (niv+1)) | soulever | rien | `absent` | « Fuyū » (flotter) |
| Chance (+1) / Malchance (−1) | qualité du butin | rien | `absent` | « Maneki » / « Butsumetsu » (jour néfaste) |
| Chute lente (gravité plafonnée à 0,01, pas de dégâts de chute) | planer | rien | `absent` | « Hane-ochi » (chute de plume) |
| Force du conduit | respirer, voir et miner sous l'eau | rien | `absent` | « Ryūgū no kago » (faveur du palais du dragon) |
| Grâce du dauphin | nager vite | `shared::effects::DOLPHINS_GRACE`, frottement de l'eau 0,96 (`client/src/lib.rs`) | fait (D9r) | « Iruka no megumi » |
| Mauvais présage | déclenche un raid | `shared::effects::BAD_OMEN` → Présage de raid au village (`server/src/mobs/raid.rs`) | fait (D11k) | « Daikyō » (grande malchance de l'omikuji) |
| Héros du village (−30 % −6,25 %/niv sur les prix) | récompense du raid | `HERO_OF_THE_VILLAGE` 48 000 ticks à la victoire, prix (`trade::Offer::price`), présents | fait (D11k) | « Eiyū no mamori » |
| Obscurité (pulsations) | angoisse | rien | `absent` | « Kurayami » |
| Présage d'épreuve | chambres d'épreuve plus dures | rien | `absent` | « Shiren no kizashi » |
| Présage de raid (30 s avant le raid) | compte à rebours | `RAID_OMEN` 600 ticks, le raid à son terme | fait (D11k) | « Ikusa no kizashi » |
| Chargé de vent (rafale à la mort) | effet de potion | rien | `absent` | « Fūjin no ibuki » |
| Tissage (toiles à la mort) | effet de potion | rien | `absent` | « Jorōgumo no ito » (fil de l'araignée-yōkai) |
| Suintement (2 slimes à la mort) | effet de potion | rien | `absent` | « Nuppeppō » (blob yōkai) |
| Infesté (poissons d'argent 10 %) | effet de potion | Mushi-tsuki : 1 ou 2 ishi-mushi, une blessure sur dix (D10j) ; joueurs seulement | `proche` | « Mushi-tsuki » |
| Souffle du nautile (26.3) | respirer en montant un nautile | effet `BREATH` « Souffle de l'ōmugai » donné au cavalier de l'ōmugai (D9t) | `identique` | « Umigame no iki » (souffle de tortue de mer) |
| Balise : 6 effets autour d'une pyramide (Vitesse, Célérité, Résistance, Saut, Force, Régénération) | effets de base | rien | `absent` | « Ishidōrō des kami » sur pyramide de métal |
| Conduit (Force du conduit en mer) | base sous-marine | rien | `absent` | « Perle de Ryūgū » |

## 9. Alambic et potions

Sources Minecraft : `world/item/alchemy/Potions.java` (48 entrées), `data/minecraft/recipe/brewing/` (279 recettes),
`BrewingStandBlockEntity` (20 s, poudre de blaze = 20 usages). Rien dans Epicube (`docs/monde.md:156` le dit encore).
Durées : 3 min / 8 min (longue) / 1 min 30 (forte) sauf mention.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Alambic : 3 fioles, 20 s par infusion, carburant poudre de blaze (20 infusions) | fabriquer les potions | rien | `absent` | « Yakuen » (fourneau d'apothicaire) chauffé au cristal de braise (`shared/src/items.rs:89`) |
| Fiole d'eau (remplie à l'eau, au chaudron) | base | rien | `absent` | « Tokkuri » (flacon à saké) |
| Base « maladroite » (verrue du Nether) | point de départ | rien | `absent` | « Infusion de reishi » (champignon d'immortalité) |
| Potions banale / épaisse (ratées) | impasse | rien | `absent` | « Eau trouble » |
| Prolonger (poudre de redstone, ×8/3) | durée | rien | `absent` | poudre de reiseki (`shared/src/items.rs:74`) |
| Renforcer (pierre lumineuse, niveau II, durée ÷2) | puissance | rien | `absent` | « poudre de hitodama » |
| Inverser (œil d'araignée fermenté) | corrompre | rien | `absent` | « œil de tsuchigumo fermenté » |
| Potion jetable (poudre à canon) | toucher les autres | rien | `absent` | « Fiole éclatante » aux spores (`shared/src/items.rs:87`) |
| Potion persistante (souffle du dragon, nuage) | zone | rien | `absent` | « Souffle de Ryūjin » (lâché par le wyrm) |
| Flèches à effet (potion persistante + 8 flèches, durée ÷8) | tir à effet | rien | `absent` | « Ya enduites » |
| Vision nocturne (carotte dorée) 3/8 min | voir la nuit | rien | `absent` | « Neko-me » à la carotte dorée |
| Invisibilité (vision nocturne + œil fermenté) 3/8 min | se cacher | rien | `absent` | « Kakure-mino » |
| Saut (patte de lapin) 3/8 min, II 1 min 30 | sauter | remède de saut, patte d'usagi (C9, D9d) | `identique` | — |
| Résistance au feu (crème de magma) 3/8 min | lave | rien | `absent` | « crème de braise » |
| Rapidité (sucre) 3/8 min, II 1 min 30 | vitesse | rien | `absent` | sucre noir « kuromitsu » |
| Lenteur (saut/rapidité + œil fermenté) 1 min 30/4 min, IV 20 s | entraver | rien | `absent` | — (inversion) |
| Maître tortue (carapace) Lenteur IV + Résistance III 20 s | forteresse | rien | `absent` | « Kappa » à la carapace de kappa |
| Respiration aquatique (poisson-globe) 3/8 min | sous l'eau | rien | `absent` | fugu (`shared/src/items.rs:114`) |
| Soin (pastèque scintillante) 4 PV, II 8 PV | soigner | rien | `absent` | « Iyashi » à la kabocha dorée |
| Dégâts (soin/poison + œil fermenté) 6, II 12 | blesser | rien | `absent` | « Tatari » |
| Poison (œil d'araignée) 45 s/1 min 30, II 21,6 s | empoisonner | rien | `absent` | œil d'araignée |
| Régénération (larme de ghast) 45 s/1 min 30, II 22,5 s | soin lent | rien | `absent` | larme d'ōkubi |
| Force (poudre de blaze) 3/8 min, II 1 min 30 | frapper | rien | `absent` | « Oni-chikara » à la poudre de braise |
| Faiblesse (œil fermenté seul) 1 min 30/4 min | affaiblir | rien | `absent` | — |
| Chance (créatif seulement) 5 min | butin | rien | `absent` | « Maneki » |
| Chute lente (membrane de fantôme) 1 min 30/4 min | planer | remède du voile (voile de makura-gaeshi) | `identique` | membrane d'ittan-momen |
| Chargé de vent, Tissage, Suintement, Infesté (tige de breeze, toile, bloc de slime, pierre) 3 min | effets à la mort | rien | `absent` | tige de Fūjin, toile (`COBWEB`), mochi, pierre |
| Bouteille sinistre (Mauvais présage I-V, 100 min) | lancer un raid | fiole du mauvais présage (`items::OMINOUS_BOTTLE`, force dans `art`), laissée par le chef hors raid | `identique` | tokkuri laqué au masque d'oni |

## 10. Nourriture

Sources Minecraft : `world/food/Foods.java`, `world/item/component/Consumables.java`. Epicube : `meal` et `risk`
(`shared/src/items.rs:349-400`). Les aliments propres à Epicube (edamame 5/6, tofu 4/4,8, sushi 5/6, tamagoyaki
4/4,8, bento 12/14,4, kabocha rôtie 5/6, riz cuit 3/3,6, thé vert 1/1,2) tiennent les rôles d'aliments Minecraft
absents ; ils sont rappelés dans la dernière colonne quand ils conviennent.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Pomme 4 / 2,4 | nourriture de départ | pomme (`shared/src/items.rs:354`) | `identique` | — |
| Pain 5 / 6 | aliment de base | onigiri (`BREAD`) | `identique` | — |
| Carotte 3 / 3,6 | légume | carotte | `identique` | — |
| Bœuf cru 3 / 1,8 ; cuit 8 / 12,8 | viande | viande crue / cuite (`RAW_MEAT`, `COOKED_MEAT`) | `identique` | — |
| Côtelette crue 3 / 1,8 ; cuite 8 / 12,8 | viande | même viande (sanglier) | `identique` | — |
| Poulet cru 2 / 1,2 (Faim 30 s, 30 %) ; cuit 6 / 7,2 | volaille | grue crue (nausée 30 s, 30 %) / yakitori | `identique` | — |
| Mouton cru 2 / 1,2 ; cuit 6 / 9,6 | viande | rien | `absent` | venaison de cerf |
| Lapin cru 3 / 1,8 ; cuit 5 / 6 | viande | Usagi cru 3 / 1,8, grillé 5 / 6 (D9d) | `identique` | — |
| Morue crue 2 / 0,4 ; cuite 5 / 6 | poisson | saba cru 2 / 0,4 ; saba grillé 5 / 6 (D9b) | `identique` | — |
| Saumon cru 2 / 0,4 ; cuit 6 / 9,6 | poisson | sake cru / sake grillé (D9b) | `identique` | — |
| Poisson tropical 1 / 0,2 | pêche | Nettaigyo `NETTAIGYO` 1 / 0,2 (D9c) | `identique` | — |
| Poisson-globe 1 / 0,2 : Poison II 60 s, Faim III 15 s, Nausée 15 s | piège | fugu : poison 60 s sans niveau + « nausée » 15 s (`shared/src/items.rs:393-399`, `server/src/farm.rs:273-275`) | `différent` | niveaux d'effet |
| Chair putréfiée 4 / 0,8 (Faim 30 s, 80 %) | dernier recours | chair putréfiée, même chance et durée (`shared/src/items.rs:395`) | `identique` | — (la force de l'effet diffère, § 8) |
| Œil d'araignée 2 / 3,2 (Poison 5 s) | ingrédient | rien | `absent` | œil d'araignée |
| Ragoût de champignons 6 / 7,2 (bol rendu) | soupe | soupe miso 6 / 7,2, bol rendu (`shared/src/items.rs:402`) | `identique` | — |
| Ragoût de lapin 10 / 12 | gros repas | nabe 10 / 12 | `identique` | — |
| Soupe de betterave 6 / 7,2 | soupe | kabu-jiru 6 / 7,2, bol rendu (D6g) | `identique` | — |
| Ragoût suspect (effet selon la fleur) | effet choisi | rien | `absent` | « Yakuzen » (soupe médicinale selon la fleur) |
| Betterave 1 / 1,2 | légume | kabu 1 / 1,2 (D6g) | `identique` | — |
| Pomme de terre 1 / 0,6 ; cuite 5 / 6 ; empoisonnée 2 / 1,2 (Poison 60 %) | légume | soja 1 / 0,6, edamame 5 / 6, soja noirci 2 / 1,2 (Poison I 5 s, 60 %, D6g) | `identique` | — |
| Carotte dorée 6 / 14,4 | meilleure saturation | rien | `absent` | carotte dorée |
| Tranche de pastèque 2 / 1,2 | fruit | tranche de suika 2 / 1,2 (D6g) | `identique` | — |
| Tarte à la citrouille 8 / 4,8 | gâteau | tarte au kabocha 8 / 4,8 (D6g) | `identique` | — |
| Gâteau (bloc, 7 parts de 2 / 0,4) | repas partagé | rien | `absent` | « Kagami-mochi » à 7 parts |
| Cookie 2 / 0,4 | en-cas | rien | `absent` | « Senbei » |
| Algue séchée 1 / 0,6 (mangée en 0,8 s) | en-cas rapide | nori (ingrédient, ne se mange pas) | `absent` | nori grignotée |
| Baies sucrées 2 / 0,4 ; baies lumineuses 2 / 0,4 | cueillette | baies de kokemomo 2 / 0,4 (D6g), fruit de hozuki 2 / 0,4 (D6f) | `identique` | — |
| Fruit de chorus 4 / 2,4, toujours comestible, téléporte (8 blocs, 16 essais) | fuite | pêche céleste 4 / 2,4, mangeable le ventre plein (`items::always_edible`), `blink` 16 essais ±8 (`server/src/realms.rs`) | `identique` | — |
| Pomme dorée 4 / 9,6 : Régénération II 5 s, Absorption I 2 min | soin de combat | rien | `identique` (D10l : kin-ringo `KIN_RINGO`) | « Kinmomo » (pêche d'or) |
| Pomme dorée enchantée : Régénération II 20 s, Absorption IV 2 min, Résistance et Résistance au feu 5 min | trésor | rien | `identique` (D10l : kin-ringo bénie `KIN_RINGO_KAMI`, tombeaux et temples) | « Pêche de Seiōbo » (immortalité) |
| Fiole de miel 6 / 1,2, retire le Poison | soin du poison | thé vert 1 / 1,2 retire le poison (`server/src/farm.rs:279-284`) | `différent` | « Mizuame » 6 / 1,2 |
| Seau de lait (efface les effets) | remède | seau de lait (D9e) | `identique` | — |
| Aliments des animaux (blé, graines, carottes…) pour l'élevage | élever | élevage présent (`server/src/lib.rs:3652`) | `identique` | — (détail dans la note créatures) |

## 11. Inventaire

Sources Minecraft : `world/entity/player/Inventory.java`, `world/inventory/AbstractContainerMenu.java` (clics,
glisser, double-clic). Epicube : `Client.inv`/`armor` (`server/src/lib.rs:630-631`), `click` (`server/src/lib.rs:2485`),
`slot_click` (`server/src/lib.rs:840`), `client/src/hud.rs`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| 36 cases : 27 de sac + 9 de barre rapide | porter | `inv: [None; 36]` | `identique` | — |
| 4 cases d'armure + personnage affiché | s'équiper | `armor: [None; 4]`, `draw_doll` (`client/src/hud.rs:220`) | `identique` | — |
| Main secondaire (bouclier, torche, totem, carte, nourriture) | deux objets en main | rien | `absent` | « Hidari-te » (main gauche) |
| Échanger les mains (touche F) | jongler | rien | `absent` | même touche |
| Piles de 64 | stockage | `max_stack` (`shared/src/items.rs:334`) | `identique` | — |
| Piles de 16 (œufs, perles, boules de neige, seau vide, panneaux, bannières, miel) | objets encombrants | kunai, œuf, perle, boule de neige, seau vide, miel hachimitsu, natte goza, bannières nobori, kanban et ema à 16 (`shared/src/items.rs`, `max_stack`) | `identique` | — |
| Piles de 1 (outils, armes, armures, soupes, seaux pleins, lit) | — | `shared/src/items.rs:340-341` | `identique` | — |
| Clic gauche/droit, moitié de pile, poser un seul objet | manipuler | `slot_click` | `identique` | — |
| Maj + clic : vers l'autre zone (et vers four/coffre) | ranger vite | `server/src/lib.rs:2560-2577` | `identique` | — |
| Glisser en maintenant (répartir également / un par case) | répartir | rien | `absent` | même geste |
| Double-clic : regrouper toutes les piles semblables | regrouper | rien | `absent` | même geste |
| Touches 1-9 sur une case : échange avec la barre rapide | ranger vite | non trouvé dans `client/src/hud.rs` | `absent` | même geste |
| Clic molette : choisir le bloc visé (créatif / survie) | construire vite | rien | `absent` | même geste |
| Jeter (Q, Ctrl+Q pour la pile) | jeter | `A`, `Ctrl+A` (`docs/jouer.md:27`, `server/src/lib.rs:1817`) | `identique` | — |
| Ramassage automatique, délai de 2 s pour ce qu'on jette | récolter | `tick_drops` (`server/src/lib.rs:1831`) ; délai de 1,5 s à la mort | `identique` | — |
| Fusion des objets au sol proches | moins d'entités | non trouvé dans `tick_drops` | `absent` | même règle |
| Sac (bundle, 64 « poids ») | trier en voyage | rien | `absent` | « Furoshiki » (baluchon de tissu) |
| Coffre de l'Ender (27 cases personnelles partagées) | stockage portable | rien | `absent` | « Kura des esprits » |
| Inventaire créatif (onglets, recherche, barres sauvegardées) | créer | palette de tous les objets (`client/src/hud.rs:61`) ; onglets et recherche : à vérifier | `différent` | — |
| Infobulles (nom, enchantements, armure) | lire | `client/src/hud.rs:306` | `identique` | — |

Remarque : Minecraft n'a **pas** de tri automatique de l'inventaire ; il n'y a rien à reproduire.

## 12. Fabrication et livre de recettes

Sources Minecraft : `data/minecraft/recipe/*.json` (1 764 recettes : 827 avec forme, 375 sans forme, 33
transmutations, 18 spéciales…), `RecipeBookMenu`. Epicube : `shared/src/craft.rs` (environ 137 recettes avec forme).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Grille 2×2 dans l'inventaire | fabriquer partout | `server/src/lib.rs:2592`, `client/src/hud.rs:52` | `identique` | — |
| Grille 3×3 à l'établi | fabriquer tout | `Win::Table` | `identique` | — |
| Recettes avec forme, n'importe où dans la grille, miroir | logique de fabrication | `match_grid` (`shared/src/craft.rs:189`) | `identique` | — |
| Recettes sans forme (375 : teintures, livres, soupes…) | ingrédients en vrac | rien (les recettes à une case jouent ce rôle) | `différent` | type « sans forme » |
| Ingrédients par groupe (« n'importe quelle planche ») | souplesse | un numéro précis par case | `absent` | groupes `#bois`, `#laine` |
| Recettes spéciales (teinture d'armure, feux d'artifice, copie de livre et de carte, bannières, bouclier décoré, flèches à effet) | personnaliser | la réparation, la copie d'une bannière à motifs sur une bannière nue (`shared::nobori::duplicate`, D5h) et le bouclier paré d'une bannière (`shared::nobori::decorate`, D5i) ; pas les autres | `différent` | teinture « aizome » du cuir |
| Maj + clic sur le résultat : fabriquer le plus possible | série | `server/src/lib.rs:2500-2523` | `identique` | — |
| Livre de recettes : recettes débloquées par progrès, filtre « fabricable », clic qui **remplit la grille** | apprendre | liste de toutes les recettes, vertes si fabricables ; un clic fabrique directement depuis l'inventaire (`client/src/hud.rs:46`, `server/src/lib.rs:2589`) | `différent` | « Recueil de recettes » qui se remplit à la découverte |
| Règle « fabrication limitée » (seulement les recettes connues) | progression | rien | `absent` | règle `fabrication_limitee` |
| Nombre de recettes : 1 764 | richesse | environ 137 | `différent` | (contenu : voir la note sur le contenu) |

## 13. Fours et combustibles

Sources Minecraft : `AbstractFurnaceBlockEntity` (200 ticks), recettes `smelting` (73), `blasting` (25), `smoking` (9),
`campfire_cooking` (9), `data/minecraft/context_int_provider/cooking/*.json` (durées des combustibles, divisées par 2
dans les fours rapides). Epicube : `tick_furnaces` (`server/src/lib.rs:2606`), `smelt`/`fuel`/`COOK_TIME`
(`shared/src/craft.rs:251-295`), irori (`server/src/farm.rs:228`).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Four : 10 s par objet | cuire, fondre | 8 s (`shared/src/craft.rs:295`) | `différent` | 10 s |
| Combustibles courants : charbon/charbon de bois 80 s, seau de lave 1 000 s, bois et planches 15 s, bâton/pousse/bol 5 s, bambou 2,5 s | durée de chauffe | `fuel` (`shared/src/craft.rs:280-292`) | `identique` | — |
| Autres combustibles : bloc de charbon 800 s, bâton de blaze 120 s, bateau 60 s, dalles en bois 7,5 s, laine 5 s, tapis 3,35 s, racines 15 s, bloc d'algues 200 s | variété | bloc de charbon 800 s, barque 60 s, bloc de nori 200 s, fourrure 5 s et mōsen 3,35 s (D5e) ; ni bâton de blaze, ni dalles, ni racines (`shared/src/craft.rs`, `fuel`) | `différent` | cristal de braise 120 s |
| Seau de lave : rend un seau vide | — | `server/src/lib.rs:2627-2628` | `identique` | — |
| Bois → charbon de bois | combustible renouvelable | tronc ou bois des dix essences, écorcé ou non (`#logs_that_burn`) → charbon de bois, 0,15 d'expérience (`smelt` de `shared/src/craft.rs`, D6b) | `identique` | — |
| Recettes de cuisson : 73 | — | 15 (`shared/src/craft.rs:255-271`) | `différent` | (contenu) |
| Fumoir : nourriture seulement, 2× plus vite, combustible brûlé 2× plus vite | cuisine rapide | gril shichirin (`server/src/lib.rs:2608-2612`) : même règle, donc 4 s au lieu de 5 s | `identique` | — (suit le four) |
| Haut fourneau : minerais et objets en métal, 2× plus vite | métallurgie rapide | rien | `absent` | « Tatara » (four à sable de fer, va avec le satetsu) |
| Feu de camp : 4 aliments, 30 s, sans combustible ; s'allume et s'éteint (eau, pelle), brûle (1 dégât), fumée signal | cuisine de camp | irori : 4 aliments, 30 s, sans combustible (`server/src/farm.rs:14`, `:103-108`) ; ni extinction, ni brûlure, ni fumée | `différent` | braises qui brûlent, s'éteignent à l'eau |
| Feu de camp des âmes | lumière bleue | rien | `absent` | irori à « onibi » bleu |
| Barre de flamme et flèche de progression | lire la cuisson | `progress` (`shared/src/proto.rs:228-229`) | `identique` | — |

## 14. Postes de travail

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Tailleur de pierre (351 recettes, un bloc → une variante, sans perte) | tailler la pierre | ishikiri-dai (D8c, `shared::ishikiri`) : toutes les familles de pierre de la maçonnerie et l'akagane ouvragé, sans perte | `identique` (pour les pierres qui existent) | ishikiri-dai |
| Table de forge : amélioration netherite (gabarit + lingot), **garde enchantements et usure** | dernier palier | tamahagane posé sur l'objet de diamant à l'établi (`shared/src/craft.rs:79-81`, `:122-124`) : l'objet sort neuf et **sans enchantement** (`shared/src/items.rs:23-24`) | `différent` | « Kajiba » (forge) qui garde tout |
| Gabarit d'amélioration (trouvé, copié avec 7 diamants) | rareté du palier | rien | `absent` | « Kata » (gabarit) des Abîmes |
| Garnitures d'armure (18 motifs × 10 matières) | personnaliser l'armure | rien | `absent` | « Kamon » gravés |
| Métier à tisser (bannières, motifs) | blasons | métier hataori `LOOM` (D5h, `server/src/banniere.rs`, `shared/src/nobori.rs`) : bannière, teinture, pochoir facultatif ; 32 motifs libres et 10 à pochoir ; six motifs au plus ; une bannière et une teinture par tissage, le pochoir reste | `identique` | — |
| Table de cartographie (agrandir, copier, verrouiller une carte) | cartes | ezu-dai : agrandir, copier, figer — `shared/src/ezu.rs` (`table`), `server/src/lib.rs` (D14c) | `identique` | « Ezu-dai » |
| Table d'archerie (sans interface : poste du flécheur) | poste de métier | rien | `absent` | « Établi du yumishi » |
| Pupitre (lire un livre à plusieurs, poste du bibliothécaire) | poste de métier | rien | `absent` | « Kendai » (lutrin) |

## 15. Cartes, boussoles, horloges

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Carte (5 échelles, s'agrandit, marqueurs de bannière, cadre) | s'orienter | ezu vierge et dessiné, 5 échelles, copie, agrandissement, marques des porteurs et des bannières — `shared/src/ezu.rs`, `server/src/ezu.rs` (D14b, D14c) | `partiel` : le cadre viendra avec la décoration (D16) | « Ezu » (carte peinte) |
| Cartes d'exploration (vendues par le cartographe) | chasse au trésor | rien | `absent` | « Ezu du trésor » |
| Boussole (vers le point du monde) | retrouver le départ | rien | `absent` | « Hōi-ban » (cadran des directions) |
| Magnétite (la boussole pointe vers elle) | balise personnelle | rien | `absent` | « Jiseki » |
| Boussole de récupération (lieu de la dernière mort) | retrouver ses affaires | rien | `absent` | « Hōi-ban des âmes » |
| Horloge (heure du jour, utile sous terre) | savoir l'heure | rien (le cadran solaire est un capteur de lumière, `shared/src/blocks.rs:72`) | `absent` | « Wadokei » (horloge japonaise) |
| Longue-vue | voir loin | rien | `absent` | « Tōmegane » |
| Barre de repérage des joueurs et points de passage (`/waypoint`) | trouver ses amis | rien | `absent` | lanternes de couleur dans la barre |
| Coordonnées (F3) | se repérer | `F3` (`docs/jouer.md:31`) | `identique` | — |

## 16. Progrès et statistiques

Sources Minecraft : `data/minecraft/advancement/` (121 progrès + 5 racines : histoire 15, aventure 46, Nether 22,
End 8, élevage 30 ; 1 740 déblocages de recettes), `advancements/triggers/CriteriaTriggers.java` (58 déclencheurs),
`stats/Stats.java` (9 genres, 78 compteurs).

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Progrès : arbre en 5 onglets, objectifs et défis | guider le joueur | emaki des exploits (F5b, `shared/src/emaki.rs`, `shared/src/emaki/list.rs`, `server/src/emaki.rs`) : 120 exploits aux clés de Minecraft en 5 rouleaux (histoire 16, Yomi 22, Takamagahara 9, aventure 45, élevage 28), ouvrage / but / épreuve, critères « un de » et « tous » (créatures, nourritures, contrées, effets, robes, maki-e) ; `emaki/<compte>.json` | `identique` | « Emaki des exploits » ; manquent les 5 qui portent sur ce que le jeu n'a pas (obsidienne pleureuse, ancre, lumières de grenouille, ghast séché) ; 11 attendent encore leur déclencheur (tōmegane ×3, kesaran ×2, foudre ×2, kazedama ×2, karakuri, haniwa de tessons, mimi-goke, osanshōuo) |
| Récompenses de progrès (XP, recettes, butin) | motiver | l'expérience des épreuves (50 à 1 000) | `différent` | le butin et les recettes ne sont pas donnés |
| Annonce des progrès dans le chat | partage | « X a accompli l'exploit [..] », « a atteint le but », « a relevé l'épreuve » ; rouleau qui glisse et son de koto | `identique` | — |
| Déblocage des recettes par progrès | apprendre | rien | `absent` | voir § 12 |
| Statistiques (distances, blocs minés, objets fabriqués, créatures tuées, morts, temps de jeu…) | mémoire du joueur | carnet du pèlerin (F5a, `shared/src/kiroku.rs`, `server/src/kiroku.rs`) : 50 compteurs généraux (temps, 15 façons d'avancer en cm, sauts, coups donnés, reçus et parés, morts, coffres, 10 ateliers, échanges, nuits, pêche, élevage, taiko, rekōdo, bonshō), 6 colonnes par objet, tuées et « nous ont tués » par créature ; `kiroku/<compte>.json` ; écran à 3 onglets depuis la pause | `identique` | « Carnet du pèlerin » |
| Statistique « temps depuis le repos » (fantômes) | nuits blanches | `Client.rest`, sauvegardé (D10k) | `identique` | voir § 5 |

## 17. Modes de jeu

Sources Minecraft : `world/level/GameType.java`, `Abilities`. Epicube : `shared/src/rules.rs:8-49`, `docs/jouer.md:140-150`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Survie | jeu normal | `SURVIVAL` | `identique` | — |
| Créatif : tout à volonté, casse instantanée, vol, invulnérable, **rien ne se consomme** | construire | `CREATIVE` ; nourriture, seaux et graines se consomment encore (`docs/jouer.md:226`) | `différent` | rien ne se consomme |
| Aventure : casse/pose seulement avec les outils autorisés (`can_break`, `can_place_on`) | cartes d'aventure | `ADVENTURE` : rien ne se casse ni ne se pose (`shared/src/rules.rs:32-34`) | `différent` | outils « autorisés » par les modes |
| Spectateur : traverse, invisible, voit par les yeux d'une créature, regarde les coffres | observer | `SPECTATOR` ; pas de vue « dans » une créature | `différent` | « Yūrei » qui possède une créature |
| Extrême : Difficile verrouillé, une vie, cœurs spéciaux | défi | `hardcore` (`shared/src/rules.rs:79`, `:100-104`) | `identique` | — |
| Mode par défaut des nouveaux joueurs | serveur | `Rules.mode` (`shared/src/rules.rs:76`) | `identique` | — |
| Changement rapide de mode (F3 + F4) | confort | `F4` (`docs/jouer.md:32`) | `identique` | — |
| « Autoriser la triche » | commandes | `cheats` (`shared/src/rules.rs:81`) | `identique` | — |

## 18. Difficultés

Sources Minecraft : `Player.java:688-698`, `FoodData.java`, `DifficultyInstance` (difficulté régionale), créatures.
Epicube : `shared/src/rules.rs:17-70`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Paisible / Facile / Normal / Difficile | niveau de défi | `shared/src/rules.rs:18-21` | `identique` | — |
| Dégâts des créatures : 0 / min(d/2+1, d) / d / ×1,5 | danger | `scale_damage` (`shared/src/rules.rs:53-60`) | `identique` | — (appliqué aussi au JcJ, § 6) |
| Paisible : aucun monstre (les présents disparaissent) | calme | pas d'apparition de monstres (`server/src/mobs.rs:130`) | `identique` | — |
| Verrouiller la difficulté | engagement | seulement en extrême | `différent` | bouton « sceller » |
| Difficulté régionale (temps passé dans la zone, phase de lune) : équipement et enchantements des monstres | danger qui monte | rien | `absent` | « Kegare » (souillure) qui s'accumule là où l'on vit |
| Effets propres au Difficile (zombies qui cassent les portes, renforts, araignées à effets, durées d'effets plus longues) | défi | rien (seul Paisible change les créatures) | `absent` | oni qui enfoncent les shōji |

## 19. Règles de jeu (les 59 règles de 26.3)

Source : `world/level/gamerules/GameRules.java:24-92`. Epicube n'a pas de commande `/gamerule` : trois règles se règlent
par script de mode (`rules.set`, `server/src/mods.rs:534`, `:1468-1474`) et quatre réglages de monde vivent dans
`regles.txt` (`shared/src/rules.rs:109-128`). Ici `différent` = comportement par défaut présent mais non réglable. La
proposition est le nom français de la règle.

| Élément Minecraft (défaut) | Rôle de jeu | Équivalent Epicube | État | Proposition |
|---|---|---|---|---|
| `advance_time` (oui) | le temps passe | toujours (`server/src/lib.rs:2864`) | `différent` | `cycle_du_jour` |
| `advance_weather` (oui) | la météo change | pas de météo | `absent` | `cycle_meteo` |
| `allow_entering_nether_using_portals` (oui) | autoriser le Nether | portails toujours actifs | `différent` | `portails_abime` |
| `block_drops` (oui) | blocs lâchent leur objet | toujours | `différent` | `butin_blocs` |
| `block_explosion_drop_decay` (oui) | explosions détruisent une part du butin | à vérifier | `absent` | `perte_explosion_blocs` |
| `command_blocks_work` (oui) | blocs de commande | pas de bloc de commande | `absent` | `blocs_commande` |
| `command_block_output` (oui) | messages des blocs de commande | — | `absent` | `sortie_blocs_commande` |
| `drowning_damage` (oui) | noyade | toujours | `différent` | `degats_noyade` |
| `elytra_movement_check` (oui) | anti-triche en vol | pas de contrôle | `absent` | `controle_vol` |
| `ender_pearls_vanish_on_death` (oui) | perles lancées disparaissent | pas de perle lancée | `absent` | `perles_perdues_a_la_mort` |
| `entity_drops` (oui) | butin des entités non vivantes | toujours | `différent` | `butin_entites` |
| `fall_damage` (oui) | dégâts de chute | toujours | `différent` | `degats_chute` |
| `fire_damage` (oui) | dégâts du feu | pas de feu | `absent` | `degats_feu` |
| `fire_spread_radius_around_player` (128) | portée de propagation du feu | pas de propagation | `absent` | `rayon_feu` |
| `forgive_dead_players` (oui) | créatures neutres pardonnent | — | `absent` | `pardon_des_morts` |
| `freeze_damage` (oui) | gel | pas de gel | `absent` | `degats_gel` |
| `global_sound_events` (oui) | sons de boss entendus partout | à vérifier | `absent` | `sons_globaux` |
| `immediate_respawn` (non) | sauter l'écran de mort | écran toujours | `différent` | `reapparition_immediate` |
| `keep_inventory` (non) | garder ses objets | jamais | `différent` | `garder_inventaire` |
| `lava_source_conversion` (non) | lave infinie | non (comme le défaut) | `différent` | `lave_infinie` |
| `limited_crafting` (non) | seulement les recettes connues | — | `absent` | `fabrication_limitee` |
| `locator_bar` (oui) | barre de repérage | pas de barre | `absent` | `barre_reperage` |
| `log_admin_commands` (oui) | journaliser les commandes | à vérifier | `absent` | `journal_commandes` |
| `max_block_modifications` (32 768) | limite de `/fill`, `/clone` | pas de commande | `absent` | `max_blocs_modifies` |
| `max_command_forks` (65 536) | limite de `/execute` | pas de commande | `absent` | `max_branches` |
| `max_command_sequence_length` (65 536) | limite des fonctions | pas de fonction | `absent` | `max_sequence` |
| `max_entity_cramming` (24) | étouffement par entassement | pas d'entassement | `absent` | `max_entassement` |
| `max_minecart_speed` (8, expérimental) | vitesse des chariots | vitesse fixe (`server/src/rails.rs`) | `différent` | `vitesse_daihachi` |
| `max_snow_accumulation_height` (1) | neige qui s'empile | pas de météo | `absent` | `hauteur_neige` |
| `mob_drops` (oui) | butin des créatures | toujours | `différent` | `butin_creatures` |
| `mob_explosion_drop_decay` (oui) | butin des explosions de créatures | à vérifier | `absent` | `perte_explosion_creatures` |
| `mob_griefing` (oui) | créatures modifient le monde | à vérifier | `absent` | `degats_creatures_monde` |
| `natural_health_regeneration` (oui) | vie qui remonte | `regen` par script de mode (`server/src/mods.rs:1472`) | `identique` | — |
| `player_movement_check` (oui) | anti-triche du mouvement | presque rien (note 04 § 5) | `absent` | `controle_mouvement` |
| `players_nether_portal_creative_delay` (0) | délai du portail en créatif | portail au clic | `différent` | `delai_portail_creatif` |
| `players_nether_portal_default_delay` (80 ticks) | délai du portail | portail au clic | `différent` | `delai_portail` |
| `players_sleeping_percentage` (100) | dormeurs nécessaires | un seul suffit | `différent` | `pourcentage_sommeil` |
| `projectiles_can_break_blocks` (oui) | projectiles cassent (pots, citrouilles) | non | `absent` | `projectiles_cassent` |
| `pvp` (oui) | combat entre joueurs | `pvp` par script (`server/src/mods.rs:1471`) | `identique` | — |
| `raids` (oui) | raids | `shared::gamerules::RAIDS` (`raid_omen_ends`) | `identique` | `raids` |
| `random_tick_speed` (3) | vitesse de pousse | cycle fixe (`server/src/lib.rs:385`) | `différent` | `vitesse_pousse` |
| `reduced_debug_info` (non) | cacher F3 | toujours complet | `différent` | `infos_reduites` |
| `respawn_radius` (10) | dispersion à l'apparition | 0 | `différent` | `rayon_apparition` |
| `send_command_feedback` (oui) | retour des commandes | toujours | `différent` | `retour_commandes` |
| `show_advancement_messages` (oui) | annonces de progrès | `messages_de_progres` annonce les exploits (F5b) | `identique` | — |
| `show_death_messages` (oui) | messages de mort | toujours (`server/src/lib.rs:2810`) | `différent` | `messages_mort` |
| `spawner_blocks_work` (oui) | générateurs actifs | toujours | `différent` | `generateurs_actifs` |
| `spawn_mobs` (oui) | apparition des créatures | règle « mobs » par script (`server/src/mods.rs:1473`) | `identique` | — |
| `spawn_monsters` (oui) | apparition des monstres seuls | confondue avec la précédente | `différent` | `apparition_monstres` |
| `spawn_patrols` (oui) | patrouilles de pillards | `apparition_des_patrouilles` : les bandes de nobushi (D11h) | identique | `apparition_des_patrouilles` |
| `spawn_phantoms` (oui) | fantômes | `apparition_des_fantomes` : le makura-gaeshi (D10k) | `identique` | `ittan_momen` |
| `spawn_wandering_traders` (oui) | marchand ambulant | `apparition_des_marchands` : le gyōshōnin vient (D11g) | identique | `apparition_des_marchands` |
| `spawn_wardens` (oui) | gardien des profondeurs | la règle coupe l'appel de Kuraoni par le sakebi-goke (D13j) | `fait` | `gardien_profondeurs` |
| `spectators_generate_chunks` (oui) | spectateurs chargent le monde | à vérifier | `absent` | `spectateurs_generent` |
| `spread_vines` (oui) | lianes qui poussent | la liane tsuta s'étend au tick aléatoire tant que la règle est vraie (`server/src/croissance.rs`, D6f) | `identique` | `pousse_lianes` |
| `tnt_explodes` (oui) | TNT active | explosif toujours actif | `différent` | `explosifs_actifs` |
| `tnt_explosion_drop_decay` (non) | butin des explosions de TNT | à vérifier | `absent` | `perte_explosion_explosifs` |
| `universal_anger` (non) | colère contre tous | — | `absent` | `colere_universelle` |
| `water_source_conversion` (oui) | eau infinie | oui (`server/src/lib.rs:3579`) | `différent` | `eau_infinie` |

Les règles d'Epicube qui n'existent pas dans Minecraft (`triche`, `extreme`, `mode`, `difficulte` dans `regles.txt`) sont
des réglages de monde que Minecraft range dans `level.dat` : rien à changer.

## 20. Commandes

Source : `commands/Commands.java:152-306` et `server/commands/*.java`. Les commandes de développement
(`raid`, `debugpath`, `debugmobspawning`, `warden_spawn_tracker`, `spawn_armor_trims`, `serverpack`, `debugconfig`,
`chase`) ne sont pas comptées. Epicube : table `COMMANDS` (`shared/src/commands.rs:38-56`), exécution `chat`
(`server/src/chat.rs:63`). Les noms anglais sont déjà acceptés comme alias.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition |
|---|---|---|---|---|
| Sélecteurs `@p @a @r @s @e` et arguments | viser | rien (`docs/jouer.md:227`) | `absent` | `@proche`, `@tous`… |
| `/help` | aide | `/aide` | `identique` | — |
| `/gamemode` | mode | `/mode` | `identique` | — |
| `/defaultgamemode` | mode des nouveaux | seulement à la création du monde | `différent` | `/mode_defaut` |
| `/difficulty` | difficulté | `/difficulte` | `identique` | — |
| `/time set/add/query` (ticks, day/night/noon/midnight) | heure | `/heure` : régler seulement (`server/src/chat.rs:143`) | `différent` | `/heure ajouter`, `/heure lire` |
| `/weather` | météo | pas de météo | `absent` | `/meteo` |
| `/teleport`, `/tp` (rotation, entité vers entité, `facing`) | déplacer | `/tp` coordonnées ou joueur (`server/src/chat.rs:151`) | `différent` | — |
| `/give <cible> <objet>[composants] [n]` | donner | `/donner <objet> [n] [joueur]` (`server/src/chat.rs:181`) | `différent` | — |
| `/clear [cible] [objet] [n]` | vider | `/vider [joueur]` sans filtre (`server/src/chat.rs:224`) | `différent` | filtre par objet |
| `/enchant <cible> <ench> [niv]` (respecte max et incompatibilités) | enchanter | `/enchanter` sur l'objet tenu (`server/src/chat.rs:198`) | `différent` | vérifier les incompatibilités |
| `/experience`, `/xp` add/set/query, points ou niveaux | expérience | `/xp <niveaux> [joueur]`, ajout de 1 à 100 niveaux (`server/src/chat.rs:216`) | `différent` | points, retrait, lecture |
| `/kill [cibles]` | tuer | `/tuer [joueur]` (joueurs seulement) | `différent` | créatures aussi |
| `/summon <entité> [pos] [nbt]` | invoquer | `/invoquer` : 12 créatures devant soi (`shared/src/commands.rs:63-76`) | `différent` | position |
| `/spawnpoint [cibles] [pos]` | point de réapparition | `/apparition` (ici, soi) (`server/src/chat.rs:247`) | `différent` | — |
| `/setworldspawn` | point du monde | rien | `absent` | `/apparition_monde` |
| `/seed` | graine | `/graine` | `identique` | — |
| `/list` | joueurs | `/liste` | `identique` | — |
| `/say` | annoncer | `/dire` | `identique` | — |
| `/me` | action | `/moi` | `identique` | — |
| `/msg`, `/tell`, `/w` | message privé | `/msg` (`/tell`) | `identique` | — |
| `/teammsg`, `/tm` | message d'équipe | rien (les modes ont leurs équipes) | `absent` | `/equipe_msg` |
| `/effect give/clear` | effets | rien | `absent` | `/effet` |
| `/gamerule` | règles | rien (script de mode seulement) | `absent` | `/regle` |
| `/advancement` | progrès | `/exploit donner|retirer <cible> tout|<rouleau>|<clé>` (F5b) | `identique` | `from`/`through`/`until` remplacés par le rouleau entier |
| `/recipe give/take` | recettes | rien | `absent` | `/recette` |
| `/attribute` | attributs | pas d'attributs | `absent` | `/attribut` |
| `/damage` | blesser | rien | `absent` | `/blesser` |
| `/item` (modifier un emplacement) | objets | rien | `absent` | `/objet` |
| `/loot` | butin d'une table | rien | `absent` | `/butin` |
| `/data` | lire/écrire les données | rien | `absent` | `/donnees` |
| `/execute` | composer des commandes | rien | `absent` | `/executer` |
| `/function`, `/schedule`, `/return` | fonctions | les modes ont des scripts Lua à la place | `différent` | — |
| `/scoreboard`, `/trigger` | scores | rien (les modes gèrent leurs scores) | `absent` | `/tableau` |
| `/team` | équipes | rien | `absent` | `/equipe` |
| `/tag` | étiquettes d'entités | rien | `absent` | `/etiquette` |
| `/bossbar` | barre de boss | barre du ryūjin seulement (`client/src/hud.rs:771`) | `différent` | `/barre` |
| `/title` | gros titres | rien | `absent` | `/titre` |
| `/tellraw` | texte riche | rien | `absent` | `/texte` |
| `/dialog` (26.3) | boîtes de dialogue | rien | `absent` | `/dialogue` |
| `/particle` | particules | `/particule` : nom, lieu, écart, vitesse, nombre, `force` (512 blocs) (F4) | `différent` : 23 genres | `/particule` |
| `/playsound`, `/stopsound` | sons | rien | `absent` | `/son` |
| `/posteffect` | effet d'écran | rien | `absent` | `/filtre` |
| `/fill`, `/fillbiome`, `/setblock`, `/clone` | construire en masse | rien | `absent` | `/remplir`, `/poser`, `/cloner` |
| `/place` (structure, arbre, gabarit) | poser une structure | rien | `absent` | `/batir` |
| `/locate` (structure, biome) | trouver | rien | `absent` | `/sagasu` (chercher) |
| `/forceload` | garder des chunks chargés | rien | `absent` | `/garder_charge` |
| `/worldborder` | bordure du monde | bordure fixe | `différent` | `/bordure` |
| `/spreadplayers` | disperser | rien (les modes le font) | `absent` | `/disperser` |
| `/spectate` | voir par les yeux | rien | `absent` | `/posseder` |
| `/ride` | monter / descendre | rien (chariot au clic) | `absent` | `/monter` |
| `/rotate` | tourner une entité | rien | `absent` | `/tourner` |
| `/swing` (26.3) | geste du bras | rien | `absent` | `/geste` |
| `/random` | tirage | rien | `absent` | `/omikuji` |
| `/stopwatch` (26.3) | chronomètre | rien | `absent` | `/chrono` |
| `/tick` (geler, accélérer) | contrôle du temps serveur | rien | `absent` | `/rythme` |
| `/waypoint` | points de passage | rien | `absent` | `/repere` |
| `/compute` (26.3) | calcul | rien | `absent` | `/calcul` |
| `/fetchprofile` (26.3) | profil d'un joueur | rien | `absent` | — |
| `/reload` | recharger les données | rien | `absent` | `/recharger` |
| `/datapack` | packs de données | les mods se choisissent avant la partie | `différent` | — |
| `/debug`, `/perf`, `/jfr` | mesures | F3 seulement | `absent` | `/mesure` |
| `/version` | version | rien | `absent` | `/version` |
| `/test` | tests de jeu | rien | `absent` | — |
| `/kick` | expulser | rien en commande (les scripts peuvent) | `absent` | `/expulser` |
| `/ban`, `/ban-ip`, `/banlist`, `/pardon`, `/pardon-ip` | bannir | rien | `absent` | `/bannir`, `/gracier` |
| `/op`, `/deop` | droits | « triche » par monde seulement | `absent` | `/op` |
| `/whitelist` | liste blanche | parties privées « amis » (`server/src/lib.rs:402`) | `différent` | — |
| `/save-all`, `/save-on`, `/save-off` | sauvegarde | automatique toutes les 30 s (`server/src/lib.rs:2889`) | `différent` | `/sauver` |
| `/stop` | arrêter le serveur | rien en commande | `absent` | `/arreter` |
| `/setidletimeout` | expulser les inactifs | rien | `absent` | `/inactivite` |
| `/transfer` | envoyer vers un autre serveur | rien | `absent` | `/transferer` |
| `/publish`, `/unpublish` | ouvrir au réseau local | partie publique/privée depuis le menu | `différent` | — |

## 21. Villageois et commerce

Sources Minecraft : `world/entity/npc/villager/` (`VillagerData`: niveaux 1-5, seuils 0/10/70/150/250),
`Villager.java` (réassort, Héros, XP), `data/minecraft/villager_trade/` et `trade_set/` (2 offres tirées par niveau).
Epicube : `shared/src/trade.rs`, `server/src/village.rs`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Monnaie : l'émeraude | économie | koban (`shared/src/items.rs:164`) | `identique` | — |
| Fenêtre d'échange (offres, flèche, prix barré) | commercer | `Trades` (`server/src/village.rs:25-31`) | `identique` | — |
| Fermier (blé 20, carotte 22, citrouille 6 → 1 ; 1 → 6 pains…) | métier | paysan : les mêmes prix pour ces offres (`shared/src/trade.rs:33-40`) | `différent` | — (6 offres fixes, pas de niveaux) |
| Pêcheur | métier | pêcheur (`shared/src/trade.rs:41-48`) | `différent` | — (idem) |
| Clerc | métier | prêtre kannushi (`shared/src/trade.rs:57-64`) | `différent` | — (idem) |
| Flécheur (bâtons 32, plumes 24 → 1 ; flèches, arc) | métier | marchand : mêmes quantités (`shared/src/trade.rs:65-72`) | `différent` | renommer « Yumishi » (fabricant d'arcs) |
| Armurier | métier | fondu dans le forgeron (`shared/src/trade.rs:49-56`) | `différent` | « Katchūshi » (armurier) |
| Forgeron d'armes | métier | fondu dans le forgeron | `différent` | « Tōshō » (forgeron de sabres) |
| Forgeron d'outils | métier | forgeron (pioche, katana, bouclier) | `différent` | « Kajiya » |
| Boucher | métier | rien | `absent` | « Nikuya » (viandes, yakitori) |
| Cartographe | métier | rien | `absent` | « Ezu-shi » vendeur d'ezu au trésor |
| Tanneur | métier | rien | `absent` | « Kawaya » (cuir, armures teintes) |
| Bibliothécaire (livres enchantés) | métier | rien | `absent` | « Shoshi » vendeur de makimono |
| Maçon | métier | rien | `absent` | « Ishiku » (tuiles, pierre taillée) |
| Berger (laine, teintures, bannières) | métier | rien | `absent` | « Aizome-ya » (teinturier à l'indigo) |
| Sans emploi / idiot du village | villageois sans offre | rien | `absent` | « Rōnin » sans emploi, « Namakemono » |
| Poste de travail : le bloc pris donne le métier (13 blocs) | choisir ses marchands | métier tiré du hasard de la maison (`server/src/village.rs:19`) | `différent` | composteur → paysan, irori → nikuya, enclume → kajiya… |
| Niveaux novice → maître (10/70/150/250 XP), 2 offres de plus par niveau, tirées au hasard | progression du marchand | 6 offres fixes (`shared/src/trade.rs:30`) | `absent` | rangs « minarai → shokunin → meijin » |
| Utilisations max par offre (16, 12, 3…) et réassort 2 fois par jour au poste | rareté | échanges illimités | `absent` | même règle |
| Prix variables (demande, multiplicateur 0,05 ou 0,2) | économie vivante | prix fixes | `absent` | même règle |
| Réputation (ragots), rabais après guérison d'un zombie | relation | rien | `absent` | guérir un oni-villageois au thé |
| Héros du village : −30 % puis −6,25 %/niveau | récompense du raid | `trade::Offer::price(rep, hero)` | `identique` | voir § 22 |
| Marchand ambulant (+ 2 lamas, 40-60 min) | offres rares | rien | `absent` | « Gyōshōnin » (colporteur) et ses chevaux de bât |
| Échange interrompu si l'on s'éloigne | — | 8 blocs (`server/src/village.rs:11`) | `identique` | — (seuil Minecraft à vérifier) |

## 22. Raids et présages

Sources Minecraft : `world/entity/raid/Raid.java` (vagues 3/5/7, 48 000 ticks max, Héros 48 000 ticks),
`effect/BadOmenMobEffect.java`, `RaidOmenMobEffect.java`, `Consumables.OMINOUS_BOTTLE`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Mauvais présage (bouteille sinistre, niveaux I-V, 100 min) | provoquer un raid | fiole du mauvais présage, `BAD_OMEN` 120 000 ticks (D11k) | `identique` | fiole du mauvais présage |
| Présage de raid : 30 s en entrant au village, puis le raid | compte à rebours | `raid_omens` : village = lieu tenu à une section près ; centre = moyenne des lieux à 64 blocs ; absorption à 96 | `identique` | présage de raid |
| Raid : 3 / 5 / 7 vagues (Facile / Normal / Difficile), +1 vague bonus si présage > I | défendre le village | `tick_raid`, `spawn_wave` (tables de Minecraft, répit 300, conque, barre `RaidBar`, victoire, défaite, fête 600) | `identique` | « Raid des nobushi » |
| Pillards (pillard, vindicateur, évocateur, ravageur, sorcière, vex) | assaillants | nobushi, sanzoku, onmyōji, ushi-oni (et ses cavaliers), yamauba, shikigami ; les yamauba ne soignent pas les leurs | `différent` | nobushi, sanzoku, onmyōji, ushi-oni |
| Patrouilles de pillards (capitaine porteur de bannière) | menace errante | bandes de nobushi et leur chef à la hata (D11h) | `identique` | bandes de nobushi |
| Cloche du village (alerte, fait luire les pillards) | défense | bonshō : résonne, `MobGlow` 60 ticks à 48 blocs ; les villageois ne courent pas la sonner entre deux vagues | `différent` | bonshō |
| Héros du village (40 min, rabais, cadeaux des villageois) | récompense | `HERO_OF_THE_VILLAGE`, prix, `gift_to_hero` (sans carte : il n'y en a pas) | `identique` | Héros du village |
| Fin du raid après 40 min sans victoire | limite | `MAX_TICKS` 48 000 | `identique` | même règle |
| Présage d'épreuve (chambres d'épreuve) | défi optionnel | `TRIAL_OMEN` (E7d, `server/src/shiren.rs`) : un autel des épreuves qui voit un joueur au mauvais présage le change en présage de l'épreuve, 15 minutes par niveau (sans raccourcir un présage plus long) ; l'autel qui voit ce présage devient maudit | `identique` | « Shiren no kizashi » |

---

## Ordre de travail proposé

Les lots sont rangés pour que chacun s'appuie sur les précédents.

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
