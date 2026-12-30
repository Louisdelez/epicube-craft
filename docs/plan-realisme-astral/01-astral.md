# 01. Le monde Astral

> Cette fiche sert la demande d'un double vivant de la Terre, où l'on se bat sans rien bâtir, où vivent les seules légendes, où l'on entre par l'eau et où l'on renaît. État du jeu au commit 811a6e69.

## 1. Où en est le jeu

| Ce qui existe | Où | D'où cela vient |
|---|---|---|
| Un monde à part, figé : rien ne s'y pose ni ne s'y casse ; ni pluie, ni sommeil | `shared/src/terre.rs:284`, `shared/src/terre.rs:436` | plan de la Terre, fiche 9 |
| Il emprunte les cubes de la Terre, et tout changement fait sur la Terre s'y voit au tick suivant | `server/src/astral.rs:102`, `server/src/astral.rs:126` | plan de la Terre, fiche 9 |
| `/astral` passe d'un côté à l'autre à la même position ; refusé mort ou en plein combat | `server/src/astral.rs:143`, `shared/src/commands.rs:55` | plan de la Terre, fiche 9 |
| `/terre` ramène sur la Terre, depuis l'Astral aussi | `server/src/planete.rs:644`, `shared/src/commands.rs:54` | plan de la Terre |
| Casser, poser, écrire, prendre un livre et quelques autres gestes sont refusés ; tout ce qui n'est pas nommé passe | `server/src/astral.rs:167` | plan de la Terre, fiche 9 |
| Les commandes qui changent des blocs y sont refusées | `server/src/astral.rs:196` | plan de la Terre, fiche 9 |
| Au plus bas, le monde refuse toute écriture, sans le dire à celui qui la demande | `server/src/world.rs:1377`, `server/src/world.rs:1381` | plan de la Terre, fiche 9 |
| On s'y bat entre joueurs selon la règle `combat_entre_joueurs` de la partie, comme sur la Terre ; elle est vraie par défaut | `shared/src/gamerules.rs:146`, `server/src/lib.rs:2847` | le jeu d'avant l'Astral |
| Un être inventé ne naît que dans l'Astral, un être réel n'y naît pas | `shared/src/fictif.rs:32`, `server/src/mobs.rs:985` | plan de la Terre, fiche 9 |
| Les êtres communs, les êtres rares et les gardes de lieux naissent selon le pays, le jour et la nuit | `server/src/astral.rs:230`, `server/src/astral.rs:338`, `server/src/astral.rs:356` | plan de la Terre, fiche 9 |
| Six lieux inventés : la cité céleste, Onigashima, l'antre du dragon, le château du reître, la manufacture arrêtée, le Grand Hôtel fermé | `shared/src/planete/astral.rs:35` | plan de la Terre, fiche 9 |
| Les êtres communs du Yomi y naissent sous le Japon ; le Ryūjin et ses cristaux n'y ont pas de place, et un essai le garde | `server/src/astral.rs:44`, `server/src/astral.rs:374` | plan de la Terre, fiche 9 |
| Quatre grands monstres de ces pays, abattus, donnent à chacun leur objet de légende, une fois par joueur : le dragon de l'antre en est | `server/src/mobs/boss_usa.rs:376`, `server/src/mobs/boss_suisse.rs:403` | plans des États-Unis et de la Suisse |
| Les objets inventés quittent la main sur la Terre, sont gardés, et reviennent dans l'Astral | `server/src/reel.rs:29`, `server/src/reel.rs:65` | plan de la Terre, fiche 9 |
| Le vrai corps attend : ni faim ni soif dans l'Astral | `server/src/organisme.rs:165` | plan de la science, étape S8 |
| Une teinte mauve et une lueur propres | `client/src/lib.rs:5717`, `client/src/lib.rs:9727` | plan de la Terre, fiche 9 |
| Aucun portail sur la Terre, prouvé par un essai | `server/src/portail_essais.rs:798` | plan de la Terre, fiche 9 |
| Rien de l'Astral ne s'enregistre ; la Terre reste ouverte tant qu'il l'est | `server/src/lib.rs:4286`, `server/src/lib.rs:4306` | plan de la Terre, fiche 9 |

Il manque encore, d'après `docs/plan-terre/09-pays-et-astral.md` : le palais du Ryūgū-jō, la cité de Kurayami, le dōjō des épreuves, le galion des noyés et le cœur du glacier. Ils restent au plan de la Terre ; aucun lot d'ici ne les reprend.

## 2. Ce qui manque, et ce que le joueur vivra

**Point par point, la demande du 10 décembre :**

| Point demandé | Servi aujourd'hui | Reste à faire |
|---|---|---|
| P1. Une dimension nouvelle, le monde Astral | Oui, pour la Terre | Rien ; les anciens mondes par pays n'en ont pas (décision 4) |
| P2. La réplique vivante du monde normal, avec ce qui est bâti et cassé | Oui pour les blocs | Ce qui n'est pas un bloc : lot A35 ; le passage sans attente : lot A34 |
| P3. Rien ne s'y casse ni ne s'y pose : on s'y déplace et on s'y bat | Presque : quelques êtres et quelques gestes trichent | Lots A31, A33, A37, A42 ; le combat entre joueurs : décision 9 |
| P4. Les êtres qui n'existent pas en vrai, là et seulement là | Presque : ce qui n'est pas classé passe pour réel ; le Ryūjin et ses cristaux n'ont pas de place dans l'Astral | Lots A32, A38, A48 |
| P5. Les portails du Yomi et de Takamagahara, bâtis en bas, utilisés depuis l'Astral | Non : aucun portail sur la Terre ; de ces deux mondes, seules la cité céleste, Onigashima et les créatures communes sont dans l'Astral | Lot A48, si les mots du 27 décembre l'emportent (décision 3) ; lot A47 sinon |
| P6. Arriver exactement à la même position | Oui | Gardé par le lot A40 ; les boussoles et les cartes suivent au lot A36 |
| P7. Entrer par une grande vasque d'eau posée sur le sol | Non : une commande | Lots A39 et A40 |
| P8. Revenir en restant cinq secondes sous une eau profonde | Non : une commande | Lot A40, son décompte visible au lot A44 |
| P9. Mourir, renaître dans l'Astral et chercher l'eau | Non : on renaît sur la Terre | Lots A41 et A43 |

Les mots du 27 décembre ajoutent trois choses. Aucune créature inventée sur la Terre, aucun portail : le lot A32 achève et prouve. L'Astral est « le même monde » : c'est le sens des lots A34 à A36.

**Étape Prérequis.** Aucun lot ici ; la fiche attend la petite Terre d'essai (RT29) : aujourd'hui, l'essai qui montre que l'Astral suit la Terre s'arrête sans rien vérifier quand les données de la planète manquent (`server/src/astral.rs:394`).

**Étape Astral.** D'abord, le monde figé devient étanche. Un splintercat fend un tronc : le monde refuse d'ôter les bûches, mais les bâtons tombent quand même (`server/src/mobs/legendes.rs:797`, `server/src/mobs/legendes.rs:807`). Un yūrei fait pareil : il garde en main un bloc que le monde n'a pas lâché (`server/src/mobs/yurei.rs:86`), et le laisse tomber à sa mort. Dans l'autre sens, une chose peut se perdre : les blocs de fer d'un gardien niō bâti sur la Terre disparaissent avant que sa naissance ne soit refusée (`server/src/mobs/nio.rs:137`). Enfin, dès qu'un joueur est dans l'Astral, la boucle des sièges descend de leur monture les cavaliers restés sur la Terre (`server/src/bateau.rs:613`) : ce défaut-là est corrigé plus tôt, par le lot RT24 (fiche 02, étape Prérequis), et le lot A37 garde la règle générale.

Ensuite, on passe pour de bon. Le joueur bâtit une vasque de pierre, la remplit d'eau, prend son élan et saute. Le paysage reste, la lumière tourne au mauve, les étoiles paraissent en plein jour. Il retrouve sa maison, avec son enseigne et la barque au ponton ; il en pousse la porte sans la bouger, mais bute sur une porte de fer. Pour rentrer, il plonge : cinq perles s'allument, une par seconde, et il ressort sur la Terre, dans la même eau.

Mourir change de sens : on ouvre les yeux dans l'Astral au-dessus de son lit, parmi les légendes, sans rien de ce qu'on portait : seuls reviennent les objets inventés que la besace gardait. Il faut trouver l'eau, puis courir reprendre ce qu'on a laissé. Qui n'a aucune eau à portée peut se laisser dériver jusqu'à la plus proche ; il y laisse son sac.

L'au-delà, enfin, trouve sa place. Le Ryūjin tourne autour de la cité céleste, soigné par ses cristaux ; quelque part sous le Japon, un escalier descend du jour jusqu'à une forteresse du Yomi. On y va à pied, sans portail.

**Âges 1 à 10, puis Après.** Aucun lot dans les âges : chaque machine nouvelle paraît dans l'Astral par la règle du lot A35. Après, un seul lot, A47, qui n'existe que si le propriétaire garde P5 ; le lot A48 disparaît alors.

## 3. Lots

| Lot | Étape | But | On y fait | Fichiers | Fini quand | Dépend de |
|---|---|---|---|---|---|---|
| **A31** Rien ne s'écrit dans l'Astral, et on le prouve (moyen) | Astral | Le joueur ne peut ni abîmer la Terre depuis l'Astral, ni y tirer des objets de nulle part. | Relire toute légende qui ôte ou pose un bloc : le tronc de `fendre`, le filon de `filon`, l'éboulement et le pont du diable, la rose d'Orochi, et le bloc que le yūrei emporte (`yurei_blocks`), qu'il garde aujourd'hui même quand le monde refuse de l'ôter. Le butin d'un bloc ne tombe que si `World::set` a répondu oui ; la rose d'Orochi, qui est un butin, tombe en objet quand elle ne peut pas se poser. Le filon, l'éboulement et le pont, eux, ne donnent rien dans l'Astral, ni bloc ni objet, et l'être ne les annonce pas. Le butin propre à un être vaincu reste permis, pas un bloc qu'il aurait pris là. | `server/src/mobs/legendes.rs`, `server/src/mobs/amerique.rs`, `server/src/mobs/suisse_legendes.rs`, `server/src/mobs/boss_usa.rs`, `server/src/mobs/boss_suisse.rs`, `server/src/mobs/orochi.rs`, `server/src/mobs/yurei.rs`, `server/src/mobs.rs`, `server/src/astral.rs` | `aucune_legende_n_ecrit_dans_l_astral` fait agir chaque être inventé, chaque projectile et chaque mort sur la petite Terre : aucun cube ne change, et aucun objet tiré d'un bloc n'apparaît. | RT29 |
| **A32** Rien d'inventé sur la Terre, et on le prouve (moyen) | Astral | Sur la Terre, tout ce qu'on croise existe en vrai, et un gardien refusé ne coûte pas son fer. | Dans `fictif`, donner à chaque être, objet et bloc une réponse écrite, réel ou inventé, au lieu de tenir pour réel ce qui n'est pas listé ; une créature de mod déclare la sienne. `try_nio`, `try_daruma` et `try_karakuri` demandent `permis` avant de toucher au moindre bloc ; la statue de karakuri est déjà inerte sur la Terre (`sans_pouvoir`), et l'essai le garde. `spawn_xp` ne crée plus d'orbe sur la Terre, et `give_xp` y suit la décision 10 ; `fishing_loot` n'y donne plus rien d'enchanté, ni la perle. `/invoquer`, qui répond seulement « Elle n'a pas pu apparaître », dit pourquoi. | `shared/src/fictif.rs`, `server/src/mobs.rs`, `server/src/mobs/nio.rs`, `server/src/mobs/yukidaruma.rs`, `server/src/mobs/karakuri.rs`, `server/src/orbes.rs`, `server/src/farm.rs`, `server/src/peche.rs`, `server/src/ordres.rs`, `server/src/lib.rs` | `tout_est_reel_ou_invente` échoue en nommant le premier oubli ; `un_gardien_refuse_ne_coute_rien` compte les blocs avant et après ; mille prises de pêche sur la petite Terre ne sortent rien d'inventé ; miner, pêcher et mourir n'y laissent aucune orbe. | RT29 |
| **A33** Tous les gestes tranchés (moyen) | Astral | Le joueur sait toujours ce que ses mains peuvent faire dans l'Astral, et une machine de la Terre ne s'y règle pas. | Dans `verrou`, remplacer le cas par défaut par une réponse pour chacun des messages de `ClientMsg` : permis, refusé avec un mot, ou sans effet. `Atelier`, `Mesure`, `Touches` et `Engin` sont refusés ; se battre (décision 9), bouger, parler, manger et ranger son sac restent permis ; la règle `combat_entre_joueurs`, que les tirs ignorent, les arrête aussi. Une fenêtre ouverte sur un contenant ou un marchand de la Terre se ferme au passage. La canne ne pêche plus. Le geste d'enchanter suit la décision 11. | `server/src/astral.rs`, `server/src/lib.rs`, `server/src/peche.rs`, `server/src/science.rs`, `server/src/engins.rs`, `server/src/mobs.rs`, `shared/src/proto.rs` | Un message nouveau non tranché empêche le jeu de se construire ; `chaque_geste_dans_l_astral` envoie chaque message et vérifie que la Terre et ses machines n'ont pas bougé ; la règle du combat coupée, ni un coup ni une flèche de joueur ne blessent. | RT29 |
| **A34** Passer sans tout recharger (moyen) | Astral | Passer de l'autre côté est immédiat : le paysage ne disparaît pas. | Entre la Terre et l'Astral, `move_to_dim` garde la liste des cubes déjà envoyés et n'envoie que ce qui diffère : les lieux inventés, leurs toits, les êtres et les objets. À la réception de `ServerMsg::Dimension`, le client garde terrain et lumière pour ce couple de mondes et vide le reste. Le passage ferme la fenêtre et fait quitter la monture ou le véhicule. | `server/src/lib.rs`, `server/src/vue_cubique.rs`, `server/src/bateau.rs`, `client/src/lib.rs`, `shared/src/proto.rs` | `le_passage_garde_le_terrain` compte les cubes envoyés au passage : aucun loin d'un lieu inventé, ceux du lieu près de lui ; un cavalier arrive à pied, sa monture est restée. | — |
| **A35** Le décor qui n'est pas fait de blocs (gros) | Astral | Le joueur retrouve sa maison entière, pas une maison vidée de ses objets. | Joindre aux messages d'un joueur de l'Astral ceux du décor de la Terre autour de lui : objets accrochés, présentoirs, tentures, barques, chariots, trains, engins libres, courroies et état visible des machines. Ce sont des images : ni coup, ni prise, ni siège, ni poussée. Elles ne passent pas par `spawn_mob`, qui les refuserait. Un train n'y est lui aussi qu'une image : aucun convoi ne naît dans l'Astral, l'essai de `server/src/trains.rs` reste vrai, et la phrase « Aucun train dans l'Astral » du plan de la Terre se corrige. Les bêtes et les gens de la Terre n'y paraissent pas. | `server/src/astral.rs`, `server/src/mobs.rs`, `server/src/kakeru.rs`, `server/src/mobs/yoroikake.rs`, `server/src/bateau.rs`, `server/src/wagons.rs`, `server/src/trains.rs`, `server/src/science.rs`, `server/src/engins.rs`, `client/src/lib.rs`, `client/src/engins.rs`, `docs/plan-terre/10-trains.md` | `le_decor_de_la_terre_se_voit` : un objet accroché, une barque et une roue qui tourne sur la petite Terre paraissent dans l'Astral, suivent leurs changements, et un coup reçu de l'Astral ne les change pas. | A31, RT31 |
| **A36** Un même lieu pour les boussoles et les cartes (petit) | Astral | La boussole et la carte du joueur restent bonnes des deux côtés. | Une fonction dit si deux mondes ont le même sol ; la Terre et l'Astral l'ont. L'aiguille d'une pierre d'aimant, celle du lieu de la mort et les cartes `ezu` s'en servent au lieu de comparer les numéros. Le tick de l'Astral appelle `tick_ezu` et `check_lodestones`, qui ne tournent aujourd'hui que dans les autres mondes : une carte se lit et se complète des deux côtés, et l'aiguille sait si sa pierre a disparu. Sur la carte, les lieux inventés ne se dessinent pas. | `shared/src/terre.rs`, `shared/src/hoiban.rs`, `server/src/hoiban.rs`, `server/src/ezu.rs`, `server/src/astral.rs`, `server/src/lib.rs`, `client/src/ezu.rs` | `meme_sol_meme_aiguille` : une boussole réglée sur la Terre donne le même cap dans l'Astral à la même position ; entre deux anciens mondes, l'aiguille s'affole comme avant ; une carte commencée sur la Terre se complète en marchant dans l'Astral. | — |
| **A37** Chaque lien reste de son côté (moyen) | Astral | Ce que fait un joueur dans l'Astral ne dérange plus ceux de la Terre. | Donner un monde à chaque vibration de `sasayaki`, et un à la barre d'Orochi : son témoin `orochi_shown` est commun à tous, si bien qu'un monde sans Orochi l'éteint et que la barre reste affichée dans l'autre à la mort du serpent. Tenir la règle pour toute boucle qui parcourt les joueurs : elle ne touche que ceux du monde qui tourne (les sièges sont au lot RT24, la barre de monture au lot RT31). Le temps sans repos s'arrête dans l'Astral, comme la faim. Une cordée se défait au passage en le disant ; un compagnon ou une bête en laisse attend déjà au point de départ, et l'essai le garde. Un bloc posé depuis la Terre sur quelqu'un de l'Astral le pousse à la première place libre au lieu de l'étouffer. | `server/src/sasayaki.rs`, `server/src/mobs/orochi.rs`, `server/src/mobs/laisse.rs`, `server/src/cordee.rs`, `server/src/lib.rs` | `deux_mondes_eveilles_ne_se_genent_pas` : un joueur court dans l'Astral et ses pas ne réveillent rien sur la Terre ; Orochi abattu dans l'Astral y emporte sa barre, un autre joueur étant sur la Terre ; une bête en laisse attend son maître ; un mur bâti sur une ombre la déplace sans la blesser. | RT31 |
| **A38** Les lieux d'épreuve et leur butin (moyen) | Astral | Un lieu inventé vaut le voyage : on sait ce qui s'y bat et ce qu'on y gagne. | Selon la décision 8, stèles et autels d'épreuve sont de la pierre morte, et une phrase le dit à qui les touche ; les gardes de `gardes_des_lieux` font l'épreuve. Aucun coffre ne s'y ouvre : la récompense vient du garde. L'antre du dragon a déjà la sienne, la pierre de dragon, une fois par joueur (`boss_vaincu`, `donner_legende`, `Vie::legendes`). Donner aux cinq autres lieux la leur par le même chemin, portée par un garde principal que chaque lieu désigne. Les êtres communs naissent loin des lumières, que `communs` ne regarde pas aujourd'hui. Selon la décision 11, un autel d'enchantement est dessiné dans un lieu inventé. | `server/src/astral.rs`, `shared/src/planete/astral.rs`, `server/src/shiren.rs`, `server/src/mobs.rs`, `server/src/mobs/boss_usa.rs`, `server/src/mobs/boss_suisse.rs`, `server/src/vie.rs`, `server/src/lumiere.rs` | `chaque_lieu_invente_a_sa_recompense` abat les gardes des six lieux, compte la récompense une fois, puis zéro au second passage ; aucun être commun ne naît sous une lanterne. | A31 |
| **A39** La vasque (petit) | Astral | Le joueur bâtit de ses mains, en pierre et en eau, l'endroit d'où l'on part. | Une lecture de forme, sur le modèle de `kanju`, reconnaît une vasque : un fond et un bord continu de vraie pierre, posés sur le sol, et une nappe d'eau calme d'une case de profondeur, assez large pour qu'on y saute. Ronde ou carrée, taillée ou en moellons, elle ne demande aucun objet nouveau. Elle n'est lue que sur la Terre. Quand il manque quelque chose, un mot dit quoi : le bord ouvert, l'eau qui court, la pierre absente. | `shared/src/vasque.rs` (neuf), `server/src/vasque.rs` (neuf), `shared/src/ishi.rs`, `server/src/world.rs`, `server/src/lib.rs` | `la_vasque_se_reconnait` : une ronde et une carrée sont acceptées ; un trou creusé, un bord percé, une vasque de bois et la même vasque dans un ancien monde sont refusés, chacun avec sa raison. | — |
| **A40** Sauter pour partir, plonger pour revenir (gros) | Astral | On passe d'un monde à l'autre avec son corps, sans rien taper. | Tomber d'un saut dans une vasque appelle `passer_l_astral` ; y marcher ne fait rien. Dans l'Astral, le serveur compte cinq secondes où pieds, taille et tête sont sous une eau profonde (décision 6), puis ramène à la même position. À l'arrivée, un court répit protège des coups, et se rompt au premier coup donné. L'interdit de passer en combat vaut pour la vasque. `/astral` devient une commande d'opérateur, et `/terre` cesse d'ouvrir une sortie depuis l'Astral. | `server/src/astral.rs`, `server/src/vasque.rs` (neuf, créé par A39), `server/src/planete.rs`, `server/src/lib.rs`, `shared/src/commands.rs`, `shared/src/proto.rs` | `sauter_puis_plonger` : un bot saute, se retrouve à la même position, plonge quatre secondes et ressort sans rien, puis cinq secondes et rentre ; `/astral` et `/terre` ne ramènent pas un joueur ordinaire. | A33, A34, A39 |
| **A41** Mourir mène dans l'Astral (gros) | Astral | Mourir devient un voyage, et ce qu'on portait attend qu'on revienne. | Selon la décision 5, `respawn` mène, sur la Terre, dans l'Astral au-dessus du futon ou du berceau ; `save_player` lit la même place pour qui quitte mort. Ce qui tombe reste au lieu de la mort en un seul tas, noté dans `Vie` avec le temps qui lui reste, compté seulement quand un joueur est de son côté. La besace rend au réveil les objets inventés qu'elle gardait, et rien d'autre ; les niveaux suivent la décision 10. Mourir dans l'Astral y fait renaître. La règle qui garde l'inventaire, `/apparition`, le mode sans retour et les anciens mondes ne changent pas. | `server/src/lib.rs`, `server/src/sommeil.rs`, `server/src/planete.rs`, `server/src/vie.rs`, `server/src/astral.rs` | `mourir_mene_dans_l_astral` : le bot meurt, renaît au-dessus de son lit, le serveur redémarre, il trouve l'eau et reprend tout son sac au gramme près ; un second bot quitte mort et revient au même endroit. | A40, A42, RT24 |
| **A42** Les portes (petit) | Astral | Qui renaît chez lui n'est pas enfermé : une ombre passe où une main suffirait. | Un troisième habillage de `BlockSource`, à côté de `PowderWalker`, ne rend pas solides les blocs que `opens_by_hand` accepte : portes, trappes et portillons. Le client et la garde du serveur prennent le même, dans l'Astral seulement. Rien ne s'ouvre et rien ne grince. Le fer arrête toujours, et les créatures restent arrêtées par tout. | `shared/src/physics.rs`, `shared/src/blocks.rs`, `server/src/garde.rs`, `client/src/lib.rs` | `une_ombre_passe_les_portes` : le bot traverse une porte de bois fermée dans l'Astral, pas sur la Terre ; il bute sur une porte de fer ; la porte n'a pas changé. | — |
| **A43** La dérive (moyen) | Astral | Personne ne reste enfermé, même au milieu d'un désert ou dans une cave de fer. | Rester immobile, sans combat, propose la dérive quand aucune eau profonde n'est proche. Elle cherche par cercles, comme `terre_ferme`, l'eau naturelle la plus proche, vérifie sa profondeur dans les cubes et pose le joueur sur la berge, toujours dans l'Astral : il lui reste à plonger. Le sac laissé à la mort est perdu, et le jeu le dit avant d'accepter. | `server/src/astral.rs`, `server/src/planete.rs`, `shared/src/planete/source.rs`, `server/src/vie.rs`, `client/src/hud.rs` | `la_derive_mene_a_l_eau` : un bot muré dans du fer, loin de toute eau de la petite Terre, arrive sur une berge d'où cinq secondes de plongée suffisent ; son sac a disparu, et un refus le lui laisse. | A41 |
| **A44** Reconnaître l'Astral (moyen) | Astral | Au premier regard et au premier son, on sait de quel côté on est, et où est l'eau. | Ajouter une humeur Astral à `Mood`, qui retombe aujourd'hui sur la musique du jour, et une ambiance. Garder visibles en plein jour les vraies étoiles, déjà dessinées dans l'Astral mais éteintes le jour par `vs_sky`. Cinq perles comptent les secondes sous l'eau, à côté des bulles d'air et sans les cacher. Des lucioles glissent vers l'eau profonde la plus proche. Les sons à produire s'ajoutent à la liste de ceux qui attendent. | `client/src/audio.rs`, `client/src/lib.rs`, `client/src/shader.wgsl`, `client/src/hud.rs`, `client/src/sonotheque.rs`, `shared/src/proto.rs`, `docs/sons-usa.md` | Deux photos du même lieu à midi se distinguent sans texte ; `les_perles_suivent_le_compte` lit une perle par seconde et zéro dès que la tête sort ; la musique demandée est celle de l'Astral. | A40 |
| **A45** Les mods et le passage (petit) | Astral | L'auteur d'un mod peut accompagner le passage, ou le refuser dans son aventure. | Un événement de passage dit qui, d'où, vers où et pourquoi : vasque, plongée, mort, dérive ou commande. Il passe par `mod_event`, et le kit des mods gagne la fonction qui le reçoit, à côté de `OnRespawn`. Un mod peut refuser la vasque et la commande ; ni la mort, ni la plongée, ni la dérive, sans quoi quelqu'un resterait sans issue. | `server/src/mods.rs`, `server/src/astral.rs`, `kit-go/server/server.go`, `docs/mods.md`, `docs/plugins.md` | `un_mod_refuse_le_passage` : un mod d'essai garde le bot sur la Terre malgré son saut, puis ne peut pas empêcher sa renaissance ; l'exemple de la documentation est celui de l'essai. | A40 |
| **A46** Textes, guide et vitrine (petit) | Astral | Le joueur comprend l'Astral dans sa langue. | Passer par `dit` et par `langue` tous les textes du passage, de la vasque, du sac et de la dérive, en français, anglais et japonais. Écrire dans le guide comment bâtir une vasque et comment revenir. Corriger la page des États-Unis, qui dit encore que l'Astral n'est pas commencé, et celle de la Suisse, qui dit son numéro seulement réservé. Préparer une scène `EPICUBE_DEMO` du même lieu vu des deux côtés, sans laisser de bloc d'essai. | `shared/src/usa/dits.rs`, `client/src/langue.rs`, `docs/jouer.md`, `docs/serveur.md`, `docs/plan-usa/02-mondes-portails.md`, `docs/plan-suisse/01-socle.md`, `client/src/lib.rs` | `aucun_texte_de_l_astral_sans_traduction` parcourt les trois langues ; les deux photos de la vitrine montrent le même cadrage, la Terre puis l'Astral. | A40, A41, A43, A44 |
| **A48** L'au-delà dans l'Astral (gros) | Astral | Sans portail, l'au-delà se visite quand même : le Ryūjin a son ciel, et le Yomi une porte sous terre. | Seulement si la décision 3 écarte les portails ; sinon, A47. Le Ryūjin garde la cité céleste, dont il devient le garde principal : sa ronde, son perchoir et ses cristaux, comptés aujourd'hui depuis le centre de Takamagahara (`node`, `wyrm_step`), se comptent depuis le lieu, et sa barre de vie, que seul `spawn_zenith` envoie, le suit ; le dessin de la cité gagne le perchoir et les aiguilles qui portent les cristaux. Un seul veille à la fois, et il s'en va quand personne n'est près. Un cristal brisé ne revient pas pendant le combat, alors que `gardes_des_lieux` refait naître tout garde manquant. À sa mort, `ryujin_slain` ne pose ni autel, ni voile, ni perle, et n'écrit pas la marque `wyrm_vaincu`, qui est celle de Takamagahara : sa récompense suit le lot A38, et son repos se note dans `Vie`. Une septième sorte s'ajoute à `SORTES` : une forteresse du Yomi, tirée de `toride`, dans une salle creusée sous le Japon, avec ses mousses et ses champignons, un escalier ouvert jusqu'au jour, et pour gardes wanyūdō et gaki. Tout est dessiné par `TerreAstrale` ; rien ne s'écrit dans les cubes. Deux choses lui manquent : `toride` ne sait peindre que dans un chunk, d'où ses cases se recopient dans le dessin ; `toit`, qui ne fait que monter, doit descendre au-dessus de l'escalier pour que le jour y entre. | `shared/src/planete/astral.rs`, `shared/src/toride.rs`, `shared/src/ryujin.rs`, `shared/src/tenku.rs`, `server/src/astral.rs`, `server/src/mobs/ryujin.rs`, `server/src/mobs.rs`, `server/src/vie.rs`, `docs/plan-terre/09-pays-et-astral.md` | `le_ryujin_garde_la_cite` : sur la petite Terre, il naît seul près de la cité, tourne autour d'elle, perd le soin d'un cristal brisé, et meurt sans qu'un cube ait changé ; `on_descend_au_yomi` marche du jour jusqu'à la forteresse, un bloc à la fois ; `chaque_etre_invente_vit_dans_l_astral` n'excepte plus que les crocs d'un sort et le chariot. | A38 |
| **A47** Les portails de l'au-delà (gros) | Après | Si les portails de l'au-delà sont gardés, le voyage vers le Yomi et Takamagahara passe par l'Astral. | Seulement si la décision 3 garde P5. On bâtit sur la Terre le cadre d'obsidienne du Yomi ou l'anneau de daiza de Takamagahara, où ils restent inertes. Depuis l'Astral, on allume l'un, on garnit l'autre d'yeux, et on les franchit. Rien de cela ne s'écrit : `light_torii` et `daiza_use`, qui posent aujourd'hui des blocs, et `tick_veils`, qui écarte la Terre et l'Astral, sont repris pour lire un état tenu à part, visible du seul Astral ; `jumeau` apprend ce chemin. Le retour ramène dans l'Astral. `portail`, qui relie les pays, n'est pas touché. Ce lot remplace A48. | `server/src/realms.rs`, `server/src/ryujin_me.rs`, `server/src/astral.rs`, `shared/src/terre.rs`, `server/src/portail_essais.rs` | `le_portail_ne_vit_que_dans_l_astral` : le même cadre ne s'allume pas sur la Terre, s'allume et se franchit dans l'Astral, et aucun cube de la Terre n'a changé ; `aucun_portail_sur_la_terre` passe toujours. | A40 |

## 4. Ce que la fiche attend, ce qu'elle fournit

**Elle attend :**

- de la fiche 02, la petite Terre d'essai (RT29), qui rend jouables sans les données de la planète tous les essais ci-dessus ; ceux des lots A38 et A48 y veulent une terre et une côte du Japon et une montagne de Suisse, seuls endroits où naissent les lieux inventés ;
- de la fiche 02, les défauts lus dans le code (RT24) : le bloc fantôme après un changement de monde, car on passe bien plus souvent quand chaque mort fait passer (A41) ; et les cavaliers de la Terre descendus de selle, dont A37 garde ensuite la règle ;
- de la fiche 02, chaque chose dans son monde (RT31), pour A35 et A37 : la cordée comptée une seule fois par tick, les automates rangés avec leur monde, la barre de monture jugée dans le sien ;
- de la fiche 07, le message clair quand la Terre manque (RM25), que suppose la décision 7 ;
- du plan de la Terre, ses lots A1 à A6, qui ont bâti l'Astral et ne sont pas repris ici.

**Elle fournit :**

- à la fiche 06, le voyage de la mort (A41), sur lequel s'appuie le retour à la vie (RV36) : état du corps au réveil et convalescence ;
- au plan de la Terre, un chemin tout tracé pour ses lieux encore à faire : une sorte de plus dans `SORTES`, une récompense portée par un garde (A38, A48) ;
- à toutes les fiches, la règle du lot A35 : une machine nouvelle montre dans l'Astral son état visible et rien de plus ;
- à toutes les fiches, le classement du lot A32 : un objet nouveau dit, dès son entrée dans le jeu, s'il est réel ou inventé ;
- à toutes les fiches, la règle du lot A33 : un geste nouveau dit ce qu'il fait dans l'Astral, sinon le jeu ne se construit pas.

Aucun lot d'ici n'attend le plan de la science ni ne demande de grandeur réelle nouvelle.

## 5. Décisions à valider par le propriétaire

**Décision 1. La vasque est-elle un portail ?**
*Question.* Le 10 décembre demande une grande vasque d'eau où l'on saute ; le 27 dit « je ne veux pas de portail ». Garde-t-on la vasque ?
*Aujourd'hui.* Aucune vasque : on tape `/astral`.
*Choix.* a) La vasque de pierre et d'eau ; b) plonger partout, dans les deux sens ; c) la commande seule.
*Recommandation : a.* C'est un bassin que l'on bâtit, sans objet inventé. Elle a été demandée, et les mots du 27, qui parlaient du Nether et de l'End, ne la retirent pas. Avec b, tout baigneur attardé passerait sans le vouloir.
*Lots : A39, A40.*

**Décision 2. Qui garde `/astral` ?**
*Question.* Une fois la vasque et la plongée en place, la commande reste-t-elle à tous ?
*Aujourd'hui.* Tout joueur peut taper `/astral`, et `/terre` ramène aussi de l'Astral.
*Choix.* a) Les deux réservées aux opérateurs pour ce passage ; b) ouvertes à tous ; c) retirées.
*Recommandation : a.* Une commande ouverte rend la vasque et la recherche de l'eau inutiles. L'opérateur en a besoin pour dépanner. `/terre` reste à tous depuis un ancien monde ; elle ne sert plus à fuir l'Astral.
*Lot : A40.*

**Décision 3. Les portails de l'au-delà**
*Question.* Fait-on P5, les portails bâtis en bas et utilisés depuis l'Astral ?
*Aujourd'hui.* Aucun portail sur la Terre : depuis une partie qui s'y joue, on ne va déjà ni au Yomi ni à Takamagahara. L'Astral a la cité céleste, Onigashima et les créatures communes de ces deux mondes. Il n'a ni le Ryūjin, ni ses cristaux, ni les autres lieux du Yomi.
*Choix.* a) Suivre le 27 décembre : pas de portail, et le lot A48 ; b) garder P5 : le lot A47.
*Ce que l'on perd avec a.* Deux mondes entiers ne se visitent plus depuis la Terre : les grandes cavernes du Yomi, ses forêts de champignons et ses lacs de lave ; les îles suspendues de Takamagahara et leurs portes célestes. A48 en loge les figures et un lieu, pas l'étendue. Ces mondes restent dans les parties des anciens mondes qui les ont déjà.
*Ce que l'on gagne.* Une seule règle, facile à dire : la Terre, et son autre côté. Un seul moyen de passer, l'eau. Ni cadre ni objet inventé à bâtir sur la Terre. Et des légendes que l'on rencontre dans leur pays.
*Recommandation : a, avec le lot A48.* Ce sont les mots les plus récents et les plus nets. Sans A48, en revanche, le Ryūjin n'existerait plus nulle part pour qui joue sur la Terre.
*Lots : A48 avec le choix a, A47 avec le choix b ; jamais les deux.*

**Décision 4. Les anciens mondes par pays**
*Question.* L'ancien Japon, les anciens États-Unis et l'ancienne Suisse reçoivent-ils un Astral ?
*Aujourd'hui.* Non : l'Astral est le double de la seule Terre à 1:1.
*Choix.* a) Rien n'y change, légendes et mort comprises ; b) un double pour chacun.
*Recommandation : a.* Leurs légendes y vivent déjà ; un double viderait des mondes que des joueurs connaissent.
*Lots : A39, A41.*

**Décision 5. La mort, le sac et la dérive**
*Question.* Où renaît-on dans l'Astral, que devient ce qu'on portait, combien de temps, et que coûte la dérive ?
*Aujourd'hui.* Tout tombe au sol et disparaît au bout de cinq minutes (`server/src/lib.rs:4743`), sans jamais être enregistré : un arrêt du serveur l'efface. On renaît sur la Terre, près de son futon ou à son berceau.
*Choix pour le lieu.* a) Au-dessus du lit ou, à défaut, du berceau ; b) au lieu même de la mort.
*Choix pour le sac.* a) Il attend vingt minutes au lieu de la mort, enregistré, et le temps ne court que si quelqu'un est de ce côté ; b) cinq minutes comme aujourd'hui ; c) sans limite.
*Choix pour la dérive.* a) Elle fait perdre le sac ; b) elle est gratuite ; c) elle n'existe pas.
*Recommandation : a pour les trois.* Renaître près de son lit est ce que veut dire « respawn » dans la demande ; renaître où l'on est tombé laisserait le sac à deux pas, et parfois le joueur au fond du gouffre qui l'a tué. Cinq minutes ne suffisent pas pour trouver l'eau, rentrer et revenir. Sans limite, mourir ne coûterait rien. La dérive doit exister, car la Terre est à 1:1 et la rivière peut être à des kilomètres ; son prix en fait un secours, pas un raccourci. Qui est venu par la vasque n'a pas de sac : elle ne lui prend rien. Mourir dans l'Astral suit la même règle, le sac restant du côté où l'on est mort.
*Lots : A41, A43.*

**Décision 6. Qu'est-ce qu'une eau profonde ?**
*Question.* Quelle eau ramène, et qu'est-ce qui remet les cinq secondes à zéro ?
*Aujourd'hui.* Rien : le jeu ne connaît que l'air qui manque sous l'eau.
*Choix.* a) Deux cases d'eau l'une sur l'autre, le corps entier dessous ; b) trois cases ou plus ; c) toute eau où la tête passe.
*Recommandation : a.* C'est la plus petite hauteur qui couvre un corps debout, et une rivière ou un puits suffit. L'eau peut couler si elle emplit ces cases. Ne comptent pas : la pluie, une marmite, une mince coulée, la vasque et sa case unique. Une glace au-dessus ne gêne pas. Sortir la tête, donner un coup ou monter un véhicule remet à zéro ; recevoir un coup, non, sinon un poisson garderait un joueur prisonnier.
*Lots : A39, A40, A44.*

**Décision 7. Jouer sans les données de la Terre**
*Question.* Que voit celui qui n'a pas les données de la planète ?
*Aujourd'hui.* Le jeu ouvre sans un mot l'ancien Japon, qui n'a pas d'Astral.
*Choix.* a) Ni Terre ni Astral, et le jeu le dit clairement ; b) une petite Terre livrée avec le jeu.
*Recommandation : a.* La petite Terre d'essai sert aux essais ; elle est trop pauvre pour qu'on y joue. Le message clair est le lot RM25 de la fiche 07.
*Lots : A40, A41.*

**Décision 8. Les stèles et les autels d'épreuve**
*Question.* Dans l'Astral, une stèle fait-elle naître des êtres sans fin, et un autel d'épreuve se joue-t-il ?
*Aujourd'hui.* Les stèles des lieux inventés sont visibles et ne font rien, sans que le jeu le dise ; aucun coffre ne s'ouvre. Aucun autel d'épreuve ne s'y trouve encore : la réponse vaudra pour le dōjō des épreuves, quand le plan de la Terre l'y mettra.
*Choix.* a) De la pierre morte, annoncée comme telle, les gardes portant la récompense une fois par joueur ; b) les faire vivre, avec leur état tenu hors du monde.
*Recommandation : a.* Rien ne se casse dans l'Astral : une stèle vivante y serait une source sans fin d'êtres et de butin.
*Lot : A38.*

**Décision 9. Le combat entre joueurs dans l'Astral**
*Question.* La demande dit que dans l'Astral « on peut juste se déplacer et PvP ou PvE » : les joueurs s'y battent-ils toujours, ou selon la règle de la partie ?
*Aujourd'hui.* La règle `combat_entre_joueurs`, vraie par défaut, vaut dans l'Astral comme sur la Terre. On ne frappe que quelqu'un du même côté. Coupée, elle arrête les coups, pas les tirs : la flèche d'un joueur blesse encore (`server/src/mobs.rs:4190`).
*Choix.* a) Suivre la règle de la partie des deux côtés ; b) toujours ouvert dans l'Astral, quelle que soit la règle ; c) ouvert dans l'Astral seulement, la Terre étant en paix.
*Recommandation : a.* Elle sert déjà la demande, puisque le combat est ouvert par défaut. Avec b, des amis qui ont fermé le combat se blesseraient dès leur première mort, sans l'avoir voulu. Avec c, la Terre perdrait un combat que la demande n'interdit pas.
*Lots : A33, qui étend la règle aux tirs et dont l'essai la garde ; A40 pour le répit d'arrivée. Rien d'autre à bâtir avec a.*

**Décision 10. L'expérience sur la Terre**
*Question.* Les orbes disparaissent de la Terre, puisque rien de tel n'existe ; que deviennent les niveaux ?
*Aujourd'hui.* Miner et pêcher en donnent partout. La mort les remet à zéro et n'en laisse qu'une petite part au sol, en orbes : sans orbes sur la Terre, cette part serait perdue. Qui joue sur la Terre ne dépense ses niveaux qu'à l'enclume (`server/src/lib.rs:4466`) : l'autel d'enchantement y est sans pouvoir (`server/src/lib.rs:5313`), et aucun bloc ne s'ouvre dans l'Astral (`server/src/astral.rs:172`).
*Choix.* a) Sur la Terre, on n'en gagne plus, et mourir n'efface pas ceux qu'on a ; on en gagne dans l'Astral ; b) on en gagne encore sur la Terre, sans orbe visible ; c) rien ne change, orbes comprises.
*Recommandation : a.* L'expérience n'existe pas en vrai : elle se gagne là où vivent les légendes. L'enclume de la Terre garde son prix, payé avec ce qu'on rapporte de l'Astral ; rien d'autre ne l'emploie aujourd'hui. Mourir dans l'Astral suit la règle d'aujourd'hui.
*Lots : A32, A41.*

**Décision 11. Où enchante-t-on ?**
*Question.* L'enchantement n'existe pas en vrai. Dans une partie sur la Terre, où enchante-t-on ce qu'on emporte dans l'Astral ?
*Aujourd'hui.* Nulle part. Sur la Terre, l'autel d'enchantement est sans pouvoir (`server/src/reel.rs:21`) et tout objet enchanté attend dans la besace (`server/src/reel.rs:10`). Dans l'Astral, aucun bloc ne s'emploie (`server/src/astral.rs:172`). Un objet enchanté ne vient donc que de ce qu'on prend aux légendes.
*Choix.* a) Nulle part : l'enchanté ne se gagne qu'en butin ; b) aux autels des lieux inventés de l'Astral, par un geste qui ne change que l'objet tenu ; c) à un autel bâti sur la Terre, sans pouvoir là, et que l'on emploie depuis l'Astral, comme la demande le voulait des portails.
*Recommandation : b.* Tout l'inventé reste dans l'Astral, et rien ne s'y pose ni ne s'y casse : le geste ne touche que l'objet tenu. Les niveaux gagnés dans l'Astral (décision 10) y trouvent leur emploi ; avec a, ils ne paieraient que l'enclume. Avec c, un objet inventé se bâtirait sur la Terre, ce que les mots du 27 décembre écartent.
*Lots : A33, qui tranche le geste ; A38, qui dessine l'autel.*

## 6. Approximations et limites, dites franchement

- **L'Astral n'a pas de source réelle.** Vingt minutes, cinq perles, répit d'arrivée, attente avant la dérive : ce sont des règles de jeu. Les cinq secondes sont celles de la demande ; aucune ne prétend mesurer quoi que ce soit.
- **On voit la Terre avec un léger retard.** Un bloc posé paraît au tick suivant. Une machine rapide se voit tourner, mais ne s'y mesure pas.
- **Les habitants de la Terre n'y paraissent pas.** Une maison pleine semble vide, et un joueur resté sur la Terre est invisible. La réplique vaut pour les lieux et les choses, pas pour les vivants.
- **Le corps y est mis de côté.** Ni faim, ni soif, ni sommeil ; un long séjour ne coûte rien au corps, ce qui en fait un abri. Le lot RV36 dira comment on en revient.
- **« Réel ou inventé » est un choix écrit à la main.** L'essai du lot A32 garantit que rien n'est oublié, pas que chaque réponse est juste. Une créature de mod vaut ce que son auteur en dit.
- **La fontaine des bourgs suisses ressemble à une vasque** (`shared/src/suisse/villages.rs:141`) : un bord de calcaire et une case d'eau autour d'une colonne. Elle se dresse aussi sur la Terre. Son bord est un muret trop haut pour un simple saut ; le lot A39 dira si elle compte.
- **La dérive déplace.** Elle rompt la règle de la même position, et le jeu l'annonce avant. Elle ne cherche que l'eau de la nature : un bassin bâti peut être ignoré.
- **Un lieu inventé cède devant ce que l'on bâtit.** Quand un cube de la Terre change, l'Astral le recopie tout entier (`server/src/cubes.rs:784`) : un joueur qui bâtit ou creuse à l'endroit d'un lieu inventé en efface un morceau. La réplique passe avant la légende.

## 7. Non vérifié

- Rien n'a été lancé : tout ce qui est dit du jeu est lu dans le code, y compris le cavalier descendu de sa monture, les bâtons du splintercat et le bloc du yūrei, qu'un essai doit confirmer.
- Non vérifié : tout ce qu'écrit chaque légende ; les lots A31 et A32 commencent par en dresser la liste.
- Non mesurés : la place que prend le terrain gardé au passage (A34) et le débit qu'ajoute le décor de la Terre (A35).
- La source du relief dit s'il y a de l'eau à un endroit ; sa profondeur doit se lire dans les cubes.
- L'absence de l'Astral dans la table des traductions n'est établie que par une recherche de mots.
- Lu, pas essayé : au passage, un compagnon et une bête en laisse restent où ils sont (`server/src/mobs/laisse.rs:176`).
- Non vérifié : la place qu'il faut sous le Japon pour une forteresse du Yomi, sa lumière et la longueur de son escalier (A48).
- Non vérifié : comment un joueur de la Terre se procurerait des daiza et des yeux de Ryūjin ; si P5 est gardé, le lot A47 commence par là.
