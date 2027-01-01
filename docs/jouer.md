# Guide du joueur

## Lancer une partie

À l'écran titre :

- **Reprendre** : la dernière partie, d'un clic.
- **Jouer** : la liste des modes de jeu ; pour chacun, les parties à rejoindre et un « + » pour créer aussitôt la sienne, publique ou privée (voir [Jouer et serveurs](serveur.md)).
- **La barre de droite** : amis, sauvegardes, captures, relectures, réglages (affichage, son, micro, performances, [textures et packs de ressources](ressources.md#textures)) et [extensions](extensions.md), toutes éteintes au départ. La même barre est là en pause.

À la création d'un monde, vous réglez aussi le [mode de jeu](#modes-de-jeu), la [difficulté](#difficultés), le **pays de départ** (au hasard, sauf si vous en [choisissez un](monde.md#les-pays-et-leurs-portails)) et la **triche** (le droit de changer de mode et d'utiliser les commandes qui modifient la partie).

## Commandes

Les touches sont données pour un clavier AZERTY ; elles occupent la même place sur un clavier QWERTY (`WASD`, `Q` pour jeter).

Toutes ces touches se changent dans **Paramètres → Contrôles** : on clique sur la touche d'une action, puis on appuie sur la nouvelle. En tenant Ctrl, Maj ou Alt avec elle, on en fait une touche combinée (« Ctrl + Q » : la touche seule ne fait plus rien). Une touche donnée à deux actions s'affiche en rouge ; **Réinitialiser** remet les touches d'origine. Le champ du haut cherche une action ou une touche (« saut », « F3 ») ; la molette fait défiler la liste. Les touches des extensions allumées suivent celles du jeu, et se changent de la même façon.

| Action | Touche |
|---|---|
| Avancer, reculer, aller à gauche, à droite | `Z` `S` `Q` `D` |
| Sauter, nager vers le haut | `Espace` |
| Courir (si la faim le permet) | `Ctrl` gauche |
| Casser un bloc, frapper | clic gauche (maintenu pour miner) |
| Poser un bloc, utiliser | clic droit |
| Manger, boire | clic droit maintenu 1,6 s (on avance au ralenti) |
| Choisir une case de la barre rapide | molette ou `1` à `9` |
| Inventaire | `E` |
| Échanger les deux mains | `F` |
| Jeter l'objet tenu | `A` (`Ctrl` + `A` : toute la pile) |
| La grande carte | `M` |
| Poser un repère sur la carte | `B` |
| Chat | `T` |
| Commande | `/` |
| Parler (micro en mode « appuyer pour parler ») | `V` |
| Informations (coordonnées, images par seconde, ping) | `F3` |
| Changer de mode de jeu (si la triche est autorisée) | `F4` |
| Afficher les frontières des chunks | `F6` |
| Menu pause, fermer une fenêtre | `Échap` |
| Réapparaître après la mort | `Entrée` |

**Le corps.** Le personnage se déplace comme dans Minecraft : 4,3 blocs par seconde à la marche, 5,6 en courant, un saut d'un bloc et quart. Au sol il s'arrête net ; en l'air il garde son élan ; sur la glace il glisse ; dans l'eau tout est freiné, et `Espace` fait remonter. La lave est bien plus épaisse : on y avance à moins d'un bloc par seconde, on s'y enfonce lentement, et l'on en sort en sautant contre le bord ; la tête dedans, on n'y voit presque rien. Tomber dans l'eau ou dans la lave ne fait pas de dégâts de chute. Sur une échelle de corde, on grimpe en avançant contre elle ou avec `Espace`, et accroupi on s'y tient immobile. Un demi-bloc ou une marche se gravit sans sauter. Un saut pris en courant porte plus loin, et `Espace` tenu fait ressauter. On court avec `Ctrl`, ou en appuyant deux fois de suite sur « avancer ». Tout cela ne dépend pas de la cadence d'affichage. Les autres joueurs et les créatures glissent d'une position à l'autre sans à-coups : le jeu estime leur vitesse et prolonge leur course entre deux nouvelles du serveur.

**La vue.** `F5` change de vue : à la première personne (on voit son bras, tel que son skin le dessine), de dos, puis de face. De l'extérieur on se voit marcher, courir, sauter, frapper, exactement comme les autres nous voient : la tête suit le regard pendant que le buste tourne avec un temps de retard, les bras respirent au repos. Le champ de vision s'élargit en courant, et un coup reçu fait pencher la tête un instant.

**S'accroupir** (`Maj` gauche maintenu) : on avance à petits pas sans jamais tomber d'un bord, et le regard s'abaisse. Les autres joueurs voient la posture, comme ils voient l'objet tenu, les coups de bras, le bouclier levé, l'arc tendu, la course et les sauts.

**Barque et chariot.** Clic droit pour monter, `Maj` pour descendre. Dans la barque, les touches de déplacement la conduisent (avancer, reculer, tourner) et la caméra tourne avec elle ; dans le chariot, elles le poussent du pied. Un clic droit sur un daihachi à malle ou un daihachi-entonnoir l'ouvre ; sur la fune à malle, il fait monter, et `Maj` + clic droit ouvre sa malle. Un clic droit sur le kikansha avec du charbon en main le charge et le lance dans le sens opposé à soi.

**Montures.** Clic droit, la main vide, pour monter sur un uma, une roba ou un raba ; `Maj` pour descendre. Sauvage, il rue jusqu'à vous faire confiance. Apprivoisé et sellé, il va là où vous regardez : « avancer » le lance, les côtés le font aller de biais, « reculer » le fait reculer lentement. Tenez `Espace` pour préparer le saut (la barre de saut remplace l'expérience ; pleine au bout d'une demi-seconde) et lâchez pour sauter. Ses cœurs remplacent la faim. En selle, la touche d'inventaire ouvre son harnachement (selle, bajo ou malle) ; à pied, `Maj` + clic droit aussi. Sur un sanglier sellé, tenez le daikon au bout d'un bâton : il va où vous regardez, et un clic droit l'emballe. La kamoshika se monte aussi, mais va où elle veut.

**La tsuna (laisse).** Clic droit sur un animal ou une barque, la tsuna en main, pour le mener ; clic droit à nouveau pour le lâcher. Clic droit sur une palissade pour y nouer ce qu'on mène, et encore pour le reprendre. Accroupi (`Maj`), un clic droit sur une autre créature lui confie ce qu'on mène. Les ciseaux coupent les laisses. Le rakuda se selle sans dressage et porte deux cavaliers (le second monte derrière d'un clic droit) ; `Espace` tenu puis lâché le fait bondir en avant (la barre se recharge en moins de trois secondes), `Ctrl` le fait courir, et « avancer » le relève quand il est assis.

**Compagnons.** Un clic droit avec un os sur un ōkami sauvage, ou avec du poisson cru sur un neko sauvage, tente de l'apprivoiser (une fois sur trois). Ensuite, un clic droit de son maître le fait s'asseoir ou se relever ; avec sa nourriture en main, il se soigne s'il est blessé, sinon il est prêt à se reproduire. Pour approcher un neko sauvage, il faut tenir le poisson sans bouger ni tourner la tête quand il arrive à 6 blocs, ou avancer accroupi.

**L'akagane.** Un clic droit avec un rayon de miel (mitsuro) sur un bloc d'akagane le cire : il ne verdira plus. Un clic droit à la hache retire la cire, puis gratte une patine à chaque coup ; avec un bouclier dans la main gauche, accroupissez-vous (`Maj`) pour gratter plutôt que parer. Un tsuri-doro se pend sous un plafond si vous regardez en haut en le posant ; une chaîne suit la face que vous visez.

**Écorcer.** Un clic droit à la hache sur un tronc ou un bois lui retire son écorce : il devient un tronc écorcé ou un bois écorcé, sans changer de sens, et la hache s'use d'un point. Avec un bouclier dans la main gauche, accroupissez-vous (`Maj`) pour écorcer plutôt que parer.

**Portes, trappes et kido.** Un clic droit ouvre ou ferme une fusuma, une porte d'akagane, une trappe de bois ou d'akagane, ou un kido (le portillon des barrières kakine, qui s'ouvre toujours en s'éloignant de vous) ; celles de fer (kura) ne s'ouvrent qu'au ki. La porte se tourne comme vous regardez ; visez la moitié gauche ou droite de la case pour choisir le côté de sa charnière (un mur ou une porte voisine décident avant). Contre le côté d'un bloc, une trappe, un demi-bloc ou une marche se posent en haut si vous visez au-dessus du milieu, en bas sinon. Accroupi (`Maj`) avec un objet en main, le clic droit sert l'objet et n'ouvre rien : ainsi le rayon de miel cire une porte ou un tansu d'akagane, et la hache les gratte.

**Kabocha sculptée.** Un clic droit aux cisailles sur une kabocha y sculpte un visage, tourné vers la face visée (ou vers vous si vous visez le dessus) ; quatre graines en tombent. Bâtie autour d'une torche à l'atelier, elle donne la kabocha-chochin, qui éclaire.

**Teintures.** Un clic droit avec une teinture sur un tanuki qui a sa fourrure lui donne sa couleur ; sur votre ōkami ou votre neko, elle teint son collier. À l'atelier, une couche de teinture sur une fourrure la reteint, et deux teintures se mélangent (rouge et blanche : rose).

**Bannières nobori et métier hataori.** Une bannière se dresse sur le sol, tournée vers vous, ou s'accroche au mur que vous visez. Un clic droit sur un **métier hataori** ouvre sa fenêtre : posez une bannière en haut à gauche, une teinture à côté d'elle et, au besoin, un pochoir katagami dessous. Cliquez l'un des motifs proposés (celui qui est choisi est cerclé d'or) : l'aperçu montre la bannière tissée, que vous prenez dans la case de droite (`Maj` + clic : autant que les piles le permettent). Chaque tissage prend une bannière et une teinture ; le katagami reste. Une bannière porte six motifs au plus, que son infobulle énumère. À l'établi, une bannière à motifs et une bannière nue de la même couleur copient les motifs sur la nue, sans rien ôter à la première ; un bouclier tate et une bannière donnent un bouclier paré de son étoffe. Un clic droit sur un kama plein d'eau lave le dernier motif d'une bannière.

**Panneaux kanban et ema.** Un kanban se dresse sur le sol, tourné vers vous, ou se plaque au mur que vous visez ; un ema se suspend sous un bloc (accroupi : en biais) ou, contre le côté d'un bloc, à sa potence. L'écran d'écriture s'ouvre aussitôt : tapez vos quatre lignes ; `Entrée` ou `↓` passe à la ligne suivante, `↑` revient à la précédente, `Retour arrière` efface, `Échap` ou le bouton **Terminé** valide. Un clic droit sur un panneau rouvre la face que vous regardez, le devant ou le dos. Clic droit avec une teinture : l'encre de cette face prend sa couleur ; avec l'encre de hotaru-ika : elle luit ; avec la poche d'encre sumi : elle s'éteint ; avec un rayon de mitsurō : le panneau est ciré, et plus personne ne le modifie. Sans clavier (tactile, manette), celui de l'écran monte tout seul ; sa touche de rangement découvre le bouton Terminé.

**Tanas.** Un clic droit sur une place de la façade d'un tana y pose ce que vous tenez, ou échange avec ce qu'elle porte (main vide : vous le reprenez). Donnez-lui du ki : il se lie à ses voisins chargés (trois au plus) et un clic droit échange toute la rangée avec la droite de votre barre d'objets.

**Tanpopo dorée.** Un clic droit avec une tanpopo dorée sur un petit animal le garde petit ; une seconde le laisse grandir.

**Pétales de sakura.** Un clic droit avec des pétales sur des pétales en ajoute une poignée, jusqu'à quatre par bloc.

**Karakuri.** Posez une kabocha sculptée (ou une kabocha-chochin) sur un bloc d'akagane : un karakuri s'éveille, et le bloc devient un tansu d'akagane. Un clic droit la main vide lui reprend ce qu'il porte ; le rayon de miel le cire, la hache retire sa cire ou gratte sa patine. Un clic droit sur une statue de karakuri change sa pose ; à la hache, une statue neuve et non cirée se ranime.

En vol (créatif et spectateur) : `Espace` monte, `Maj` gauche descend, `Ctrl` accélère. En créatif, deux appuis rapides sur `Espace` font décoller ou atterrir.

### Manette

Une manette branchée est reconnue toute seule.

| Bouton | En jeu | Dans les menus |
| --- | --- | --- |
| Manche gauche | se déplacer (à fond vers l'avant : courir) | pousser le curseur |
| Manche droit | regarder | faire défiler |
| A | sauter | cliquer |
| B | s'accroupir (reste enclenché) | retour |
| X | changer de vue | clic droit |
| Y | inventaire | inventaire |
| Gâchette droite / gauche | frapper / utiliser | clic / clic droit |
| LB / RB | case précédente / suivante | faire défiler |
| Clic du manche gauche / droit | courir / choisir le bloc visé | |
| Croix vers le haut (tenue) | menu radial | pousser le curseur |
| Croix vers le bas | échanger les deux mains | pousser le curseur |
| Croix vers la droite | jeter l'objet tenu | pousser le curseur |
| Start, Select | pause, chat | retour |

Le **menu radial** s'ouvre tant que la croix vers le haut reste enfoncée : le manche droit montre l'une de ses huit actions (changer de vue, chat, capture d'écran, masquer l'interface, emaki des exploits, amis, actions rapides, jeter l'objet), et la lâcher la fait.

Les boutons des actions se changent dans **Paramètres → Contrôles → Manette** : cliquez sur une action, puis appuyez sur le bouton de la manette voulu (`Échap` annule, `Suppr` la laisse sans bouton). La même page règle la force des **vibrations** : la manette vibre quand on est blessé (d'autant plus fort que le coup fait mal), quand un bloc cède, quand une explosion éclate tout près, quand l'omamori vous sauve, quand l'arc est bandé à fond et quand un poisson mord. Sur macOS, les manettes ne vibrent pas.

Quand un champ attend du texte, un clavier monte à l'écran : on y tape avec le curseur et A.

### Écran tactile

Le pouce gauche déplace, le reste de l'écran tourne le regard, des boutons font le reste ; toucher un champ de saisie fait monter le clavier.

### Armes

- **Arc yumi** : maintenir le clic droit pour tendre la corde, relâcher pour tirer. Une jauge sous le viseur indique la tension.
- **Arbalète dōkyū** : maintenir le clic droit 1,25 seconde pour la bander, relâcher : elle garde sa flèche. Un clic droit la tire.
- **Lance yari, kunai** : clic droit pour lancer.
- **Bouclier tate** : maintenir le clic droit pour parer ce qui vient de face.
- **Hoko** : le clic gauche porte l'estoc (l'arme en garde), qui transperce tout ce qui est dans la ligne entre 2 et 4,5 blocs ; le clic droit tenu abaisse le hoko pour charger : en courant ou au galop, ce qu'on embroche est repoussé, blessé, voire désarçonné. Le hoko ne mine pas.
- Une arme frappe à pleine force quand la jauge sous le viseur est pleine ; frapper trop vite ne fait qu'une fraction des dégâts.

### Combat

Les mêmes règles valent contre les créatures et, quand la partie l'autorise, entre joueurs.

- **Retour en garde** : après un coup, un coup dans le vide ou un changement d'arme, l'arme met un moment à revenir en garde (la jauge sous le viseur). Un katana frappe vite, une hache lentement mais fort.
- **Coup critique** : porté en retombant d'un saut, l'arme en garde et sans courir, il fait une fois et demie les dégâts.
- **Coup en courant** : il repousse bien plus loin, mais n'est jamais critique.
- **Fauchage** : un katana en garde, les pieds au sol et sans courir, effleure aussi les voisins de la cible.
- **Recul** : un coup soulève qui a les pieds au sol ; en l'air, il ne fait que pousser, ce qui permet d'enchaîner.
- **Invulnérabilité** : une demi-seconde après un coup reçu ; seul un coup plus fort passe, pour la différence.
- **Bouclier** : il pare un quart de seconde après avoir été levé, et renvoie un peu l'attaquant. Une **hache** l'abat : cinq secondes sans pouvoir le relever.
- **Armure** : elle retire une part des dégâts et amortit le recul ; elle s'use à chaque coup.

### Extensions

**Extensions**, dans la barre de droite, allume et éteint ce qui ne change que votre affichage : boussole, images par seconde et ping, vision nocturne, armure et objet tenu avec leur usure... Toutes sont éteintes au départ et vous attendent dans le magasin. On y télécharge, ajoute et crée d'autres extensions : voir [Extensions](extensions.md).

### Carte

La **mini-carte** est en haut à droite : le nord, ce qui vous entoure, et votre position dessous (latitude et longitude sur la Terre). **M** ouvre la grande carte de tout ce que vous avez exploré : on la tire à la souris, la molette zoome ; **B** pose un repère là où vous êtes. *Réglages → Jeu* éteint la mini-carte, change sa portée et cache la position.

### Captures

**F2** prend une capture d'écran, rangée dans le dossier `captures`. Le bouton **Captures** (écran titre, menu de pause) ouvre leur galerie : les plus récentes d'abord, douze par page ; un clic en montre une en grand, avec sa taille, son poids et sa date, et des boutons pour passer à la suivante, l'ouvrir, ouvrir le dossier ou la supprimer (après confirmation : elle ne se récupère pas). En haut de la galerie, **Taille des captures** (Écran, 2×, 4×, 8K, 16K) fait prendre à F2 une image plus grande que l'écran, l'interface agrandie avec elle ; **Capture sans interface** la retire de l'image.

### Relectures

Le bouton **Relectures** de l'écran titre liste les parties enregistrées (dossier `relectures`). En haut, **Enregistrer mes parties** enregistre chaque partie dès qu'on la rejoint ; un **REC** rouge clignote alors en haut à droite, et le menu de pause peut arrêter l'enregistrement. **Regarder** rejoue la partie avec une caméra libre : la souris et les touches de déplacement la guident (**E** monte, Maj descend, la touche pour courir accélère, la molette règle sa vitesse), **Espace** met en pause, **haut** et **bas** changent la vitesse (de ×0,25 à ×8), **gauche** et **droite** sautent de 10 secondes, **Tab** libère la souris pour cliquer sur la barre du temps, **N** éclaire la nuit, **H** cache les commandes. Le joueur enregistré y paraît avec sa skin. Une relecture d'une autre version du jeu ne se lit pas.

### Textures et packs de ressources

**Paramètres → Textures** choisit la résolution des blocs (16, 32, 64 ou 128 pixels de côté), les variantes des blocs, leur relief (simple, profond, profond avec ses ombres), les arêtes adoucies, les ombres des coins, les aplats de lumière, les touffes d'herbe et les vitres raccordées. Son onglet **Lumière et eau** règle les ombres du soleil, le halo des lumières, les rayons du soleil, les nuages en volume, l'eau (vagues, reflets, profondeur) et l'ambiance des contrées. **Paramètres → Packs** allume les packs de ressources du dossier `packs/` et en crée. Voir [Modifier les ressources](ressources.md#textures).

### Skin

**Paramètres → Skin** ouvre l'atelier où l'on dessine son personnage. Un skin est une image de 64 × 64 pixels, au format de Minecraft : un skin de Minecraft s'y importe tel quel.

**L'éditeur.** À gauche, le personnage (on le fait tourner en le saisissant) ; au milieu, la face que l'on peint, pixel par pixel ; à droite, les outils et les couleurs.

- On choisit une **partie** (tête, buste, bras, jambes) puis une **face** (devant, derrière, droite, gauche, dessus, dessous).
- Chaque partie a deux **couches** : la première est le corps, la seconde se pose par-dessus (cheveux qui dépassent, chapeau, veste, manches). Les pixels vides de la seconde laissent voir la première.
- **Pinceau**, **gomme** (elle n'efface que la seconde couche), **pot** (remplit une plage de même couleur), **pipette** (reprend une couleur du dessin), **miroir** (peint aussi le pixel symétrique), **annuler**.
- **Enregistrer** garde le skin (`saves/skin.png`) ; en partie, les autres joueurs le voient aussitôt. **Retour** sans enregistrer abandonne les changements.
- **Importer** lit le fichier `skin.png` posé dans le dossier du jeu ; **Exporter** l'y écrit. **Skin de départ** revient au voyageur d'origine.

**La bibliothèque.** L'autre onglet montre les skins que les joueurs ont publiés : on cherche par nom ou par auteur, on en choisit un, **Porter ce skin** le met sur son personnage (il reste à l'enregistrer dans l'éditeur). **Publier mon skin** partage le sien sous le nom que l'on donne ; il faut être connecté à son compte, donc avoir lancé le jeu depuis Epicube Hub. On retire ses propres skins avec **Retirer** (trente au plus par compte).

### Expérience et enchantements

L'**expérience** se ramasse en **hitodama**, de petites flammes d'âme vertes qui palpitent, comme les orbes de Minecraft : elles naissent d'une créature vaincue (5 points pour un monstre, 1 à 3 pour un animal), d'un minerai (charbon, blende, diamant, gunjō, or de Yomi), d'une naissance à l'élevage (1 à 7), d'une prise à la pêche (1 à 6), d'un échange avec un villageois (3 à 6) et de ce qu'on retire d'un four (1 point par lingot d'or ou diamant, 0,7 par lingot de fer ou d'akagane, 0,35 par plat, 0,1 pour la pierre, le verre et les pépites). Une hitodama file vers le joueur le plus proche à 8 blocs, d'autant plus vite qu'il est près, et s'éteint au bout de 5 minutes ; on en prend une tous les deux ticks. Le **Raccommodage** d'un objet tenu, porté ou dans la main gauche en prend d'abord sa part. La barre verte au-dessus de la barre rapide montre la progression, et le niveau en son milieu. À la mort, on laisse 7 points par niveau (100 au plus) ; le reste est perdu.

**La forge.** Une pièce de métal se travaille sur trois postes, de la main ([la fiche](plan-postes.md)). Il faut un feu à trois pas : on y met la pièce, on l'en sort à la bonne couleur.

- **L'enclume** (une trentaine de kilos de fer) répare. Ce qui s'est usé a perdu du métal : on pose à côté un lingot, une chute ou un vieil outil du même métal, on chauffe, puis on tient le clic pour lever le marteau et on le lâche sur l'anneau, là où il en manque. On y grave aussi un nom, on y incruste un motif sur une armure, on y pose un **makimono**.
- **Le bac de trempe** durcit l'acier. Au rouge cerise (vers 800 °C), on plonge la pièce dans l'eau, la saumure ou l'huile : elle devient dure et cassante. On la fait **revenir** au-dessus des braises : jaune, elle tranche ; bleue, elle tient. Un bain trop vif la fend ; un feu trop fort grossit son grain. La dureté donne Tranchant, Efficacité ou Protection, la ténacité donne Solidité. Remise au rouge, elle redevient douce.
- **La meule** refait un fil : on règle l'angle, l'appui et l'eau, on tourne la manivelle. À sec, la lame bleuit et perd sa trempe. Elle ne rend pas le métal : quand la lame est trop mangée, il faut l'enclume.

**Livres et makimono.** Un **makimono** est un rouleau qui garde des enchantements. On les trouve dans les coffres des sanctuaires, des temples et des tombeaux, en pêchant, ou chez le prêtre kannushi. Ils se posent à l'enclume, et n'ont cours que hors de la Terre.

| Enchantement | Sur | Effet |
|---|---|---|
| Protection I-IV | armure | 4 % de dégâts en moins par niveau porté (80 % au plus, toutes protections comprises) |
| Protection contre le feu I-IV | armure | 8 % de dégâts de feu en moins par niveau, et 15 % de brûlure en moins |
| Protection contre les explosions I-IV | armure | 8 % de dégâts d'explosion en moins par niveau, et 15 % de recul en moins |
| Protection contre les projectiles I-IV | armure | 8 % de dégâts de flèches et de jets en moins par niveau |
| Épines I-III | armure | 15 % de chance par niveau de blesser qui vous frappe (1 à 5 points) |
| Apnée I-III | casque | plus de souffle sous l'eau |
| Affinité aquatique | casque | on mine sous l'eau aussi vite qu'à l'air libre |
| Furtivité I-III (trésor) | jambières | accroupi, on avance à 45, 60 puis 75 % de la vitesse |
| Chute amortie I-IV | sandales | 12 % de dégâts de chute en moins par niveau |
| Agilité aquatique I-III | sandales | on nage un tiers plus près de la vitesse de marche par niveau |
| Semelle givrante I-II (trésor) | sandales | l'eau gèle sous les pas dans un rayon de 3 ou 4 blocs, puis la glace fond |
| Agilité des âmes I-III (trésor) | sandales | sur le sable des âmes, on file au lieu d'être retenu (les sandales s'usent) |
| Tranchant I-V | lames, hoko, haches | 1 point de plus, puis 0,5 par niveau |
| Châtiment I-V | lames, hoko, haches, tetsubo | 2,5 points par niveau contre les morts-vivants (oni, samouraï squelette, yūrei) |
| Fléau des arthropodes I-V | lames, hoko, haches, tetsubo | 2,5 points par niveau contre la tsuchigumo et la lanterne hantée, et les ralentit |
| Recul I-II | lames, hoko | repousse plus loin |
| Aura de feu I-II | lames, hoko, tetsubo | la cible brûle 4 secondes par niveau |
| Butin I-III | lames, hoko | les créatures laissent plus de butin |
| Fauchage I-III | katana, naginata | le fauchage frappe plus fort les voisins |
| Élan I-III | hoko, naginata | chaque estoc (un coup en garde de la naginata) lance en avant de 9,16 blocs par seconde par niveau, à pied, hors de l'eau, avec plus de 6 de faim ; creuse la faim et use l'arme |
| Efficacité I-V | outils (cisailles par l'enclume) | mine plus vite |
| Fortune I-III | outils | les minerais donnent plus |
| Toucher de soie | outils | le bloc tombe tel quel |
| Puissance I-V | arc | flèches plus fortes |
| Frappe I-II | arc | flèches qui repoussent plus loin |
| Flamme | arc | les flèches mettent le feu 5 secondes |
| Infinité | arc | les flèches ne sont pas dépensées |
| Loyauté I-III | yari | la lance revient seule à son lanceur, d'autant plus vite que le niveau est haut |
| Empalement I-V | yari | 2,5 points par niveau contre les créatures aquatiques (il n'y en a pas encore) |
| Impulsion I-III | yari | dans l'eau ou sous la pluie, la lance emporte son porteur au lieu de partir |
| Canalisation | yari | pendant l'orage, la foudre tombe sur ce que la lance touche à ciel ouvert |
| Densité I-V | tetsubo | le coup plongeant gagne un demi-point par bloc de chute et par niveau |
| Brèche I-IV | tetsubo | l'armure de la cible retient 15 % de moins par niveau |
| Rafale I-III (trésor) | tetsubo | après un coup plongeant, on rebondit haut en l'air (environ 7, 12, 17 blocs) |
| Chance de la mer I-III | canne à pêche | plus de trésors, moins d'objets perdus |
| Appât I-III | canne à pêche | ça mord 5 secondes plus tôt par niveau |
| Tir multiple | dōkyū | trois flèches pour une, à dix degrés l'une de l'autre |
| Charge rapide I-III | dōkyū | un quart de seconde de moins pour bander, par niveau |
| Perforation I-IV | dōkyū | la flèche traverse un corps de plus par niveau |
| Solidité I-III | tout ce qui s'use | s'use moins souvent |
| Raccommodage (trésor) | tout ce qui s'use | les hitodama ramassées réparent l'objet |
| Malédiction du lien (trésor) | ce qui se porte | la pièce ne s'ôte plus (sauf en créatif) |
| Malédiction de disparition (trésor) | tout ce qui s'use ou se porte | l'objet s'efface à la mort au lieu de tomber |

Ne vont pas ensemble : les quatre protections ; Tranchant, Châtiment, Fléau, Empalement, Densité et Brèche ; Agilité aquatique et Semelle givrante ; Fortune et Toucher de soie ; Infinité et Raccommodage ; Tir multiple et Perforation ; Impulsion avec Loyauté ou Canalisation. Un objet enchanté luit dans l'inventaire, et son infobulle liste ses enchantements.

### Futon, mort et réapparition

Le **futon** (trois fourrures d'une même couleur sur trois planches) existe en seize couleurs ; une teinture reteint un futon d'une autre couleur. Il se déroule sur deux cases : le pied là où l'on vise, le chevet une case plus loin devant soi. Il devient votre point de réapparition dès qu'on s'y couche, de jour comme de nuit. On n'y dort que la nuit (du soir à l'aube) ou pendant l'orage, et jamais quand un monstre rôde à moins de 8 blocs ; il faut être à trois blocs au plus, que personne n'y dorme déjà et qu'aucun bloc plein ne le couvre. Couché, l'écran s'assombrit ; au bout de cinq secondes, si tous les joueurs du même pays dorment (la règle `pourcentage_dormeurs`, 100 % au départ), la nuit passe : c'est l'aube du lendemain, et l'averse est partie. `Maj` ou `Échap` font se relever ; un coup réveille. On dort dans chaque [pays](monde.md#les-pays-et-leurs-portails) ; à Yomi et à Takamagahara, le futon explose.

On rebondit sur un futon (sauf accroupi), et il amortit la chute de moitié. La **natte goza** (trois bottes de wara en ligne en donnent quatre) est le couchage du voyageur : elle fait passer la nuit sans devenir le point de réapparition, et se défait quand on la quitte.

À la mort, le chat dit ce qui l'a causée (« un oni terrasse Aiko », « Aiko tombe de trop haut », « Aiko a voulu nager dans la lave »…). On réapparaît à son futon s'il est encore là, dans le pays où il est ; sinon, près du point d'apparition, dans le pays de départ, à 10 blocs au plus, sur un sol sûr.

### Remèdes et alambic

Les **remèdes** sont les potions de Minecraft, dans des **tokkuri**, de petites fioles de verre. On remplit un tokkuri en visant l'eau ; on boit un remède en tenant le clic droit 1,6 seconde, le ventre plein ou non, et le tokkuri vide revient.

**L'alambic yakuen** infuse trois fioles à la fois, en une heure du monde (l'[allure du temps](plan-temps.md) s'y applique). On garnit son foyer de charbon, on l'allume, on jette l'ingrédient dans la cucurbite et on pose les fioles sous les becs. Il travaille dans la bonne chaleur : trop froid, rien ne se fait ; trop chaud, cela brûle. L'infusion ne part que si l'ingrédient change au moins une fiole.

- On commence par l'eau et le **reishi**, le champignon de Yomi (dans les coffres de Yomi ; il pousse sur le sable des âmes, sans lumière ni eau) : c'est l'**infusion de reishi**, la base de tout. D'autres ingrédients sur l'eau ne donnent qu'une eau trouble.
- Puis un ingrédient donne le remède : daikon doré (vision nocturne), crème de braise (résistance au feu), patte d'usagi (saut), carapace de kappa (lenteur IV et résistance III), kuromitsu (rapidité), fugu (respiration), suika dorée (soin), œil de tsuchigumo (poison), larme d'ōkubi (régénération), cristal de braise (force), voile de yūrei (chute lente), plume (chargé de vent), toile (tissage), mochi (suintement), pierre (infestation).
- La **poudre de zinc** prolonge (3 → 8 minutes) ; la **mousse lumineuse** renforce (niveau II, durée moindre) ; l'**œil de tsuchigumo fermenté** inverse (vision nocturne → invisibilité, saut ou rapidité → lenteur, soin ou poison → dégâts) et, sur l'eau, donne la faiblesse.
- Les **spores** de lanterne hantée font une **fiole éclatante**, qu'on lance : elle agit à 4 blocs autour du point d'impact, d'autant moins qu'on est loin ; l'eau éclatante éteint ce qui brûle. Le **souffle de Ryūjin** (laissé par le Ryūjin) fait d'une fiole éclatante une **fiole de brume** : un nuage de 3 blocs qui dure 30 secondes et agit une fois par seconde, avec un quart de la durée.
- Huit flèches autour d'une fiole de brume font huit **ya enduites**, qui portent un huitième de la durée.

Le soin blesse les morts-vivants et les dégâts les soignent. Les créatures ne reçoivent encore que le soin, les dégâts et la lenteur. Les ingrédients (daikon doré, suika dorée, kuromitsu, mochi, crème de braise, œil fermenté) se préparent à l'atelier ; la patte d'usagi tombe une fois sur dix de l'usagi, l'œil de la tsuchigumo, la larme de l'ōkubi, le voile du makura-gaeshi ; la carapace de kappa se trouve dans les temples.

### Inventaire

`E` ouvre **Mes affaires** ([la fiche](plan-postes.md)). On s'y voit, vêtu de ce que l'on porte ; le sac à dos est ouvert à sa vraie taille, avec chaque chose dedans, et pesé ; la ceinture a neuf passants, un par touche.

- **Tirer** une chose et la lâcher là où elle va : sur soi pour la porter, à la ceinture, dans le sac, ou par terre, à ses pieds. Un **simple clic** l'envoie à la place qui lui convient.
- **Bouton droit** : une seule à la fois. Sur un kinchaku, un clic droit montre ce que tient la bourse.
- La souris sur une chose : `1` à `9` la met à ce passant, `F` dans la main gauche, `A` en jette une (`Ctrl` + `A` : toutes).
- **Les coffres, les machines et les marchands** se servent de même : ce que l'on a sur soi est en bas, et l'on choisit d'en porter *un seul*, *un panier* ou *tout* (`Maj` tenu : tout). Un coffre sait *ranger ce qu'il a déjà*, *tout ranger* et *tout prendre*.
- **Un rangement a la place et la charge d'un vrai** : chaque chose y garde sa taille et son poids, et une unité prend la place d'une unité. Ce qui est trop grand, trop lourd ou de trop n'entre pas ; l'infobulle dit la taille de chaque objet ([les mesures](plan-postes.md#4-ranger-pour-de-vrai)).
- **La main gauche** : `F` échange les deux mains en jeu. Le clic droit sert la main droite ; si elle n'a rien à faire, la main gauche prend le relais : une lanterne à gauche se pose quand on tient une pioche, un bouclier à gauche pare quand on tient un sabre, un aliment à gauche se mange, un arc à gauche tire. L'arc prend d'abord les flèches de la main gauche. Ce qu'on ramasse va d'abord avec son pareil, à la ceinture ou dans le sac. À la mort, elle tombe avec le reste.
- À droite, ce que l'on peut **finir de ses mains** et ce que l'on a **de quoi construire** ; *Atelier* ouvre vos mains, *Bibliothèque* tous les schémas. En créatif, c'est le catalogue : on y cherche tout le jeu, et ce que l'on y lâche disparaît.

### Porter

Ce que l'on a sur soi a **une place et un poids** ([la fiche](plan-portage.md)) : le sac à dos tient 81 litres et 35 kg, les bras une seule charge de 50 kg, le corps 60 kg en tout. Chargé, on marche moins vite. En créatif, rien de tout cela ne compte.

- **Un gros bloc laisse un tas.** La pierre pèse 2 650 kg le mètre cube : cassée, elle reste par terre. **Clic gauche** sur le tas : on en prend ce que l'on peut porter. **Clic droit** : on verse sa charge là où l'on vise. Quand tout le poids y est, le bloc se forme ; un tas complet se redresse d'un clic droit.
- **La brouette** (120 kg) et **la charrette à bras** (500 kg) se bâtissent à l'atelier. Clic droit : on prend les brancards ; s'accroupir : on les lâche. Les brancards en main, **clic gauche** sur un tas la charge, **clic droit** la vide. Accroupi, un clic droit l'ouvre. À cheval, la charrette suit la bête.
- **L'atelier prend la matière autour de lui**, à cinq mètres : les tas, les coffres, les charrettes. Inutile de tout avoir dans le sac.
- **Un ancien monde ne perd rien** : un sac trop plein garde tout, mais plus rien n'y entre tant qu'il déborde.

### Fabriquer

Il n'y a ni grille ni recette : **tout se bâtit, morceau par morceau**, comme on pose des blocs, en plus petit. Vos mains suffisent pour commencer ; l'établi, la forge, la taille de pierre et le métier à tisser font ce qu'elles ne peuvent pas, puis viennent les grandes machines.

- **Un schéma** montre en transparence quoi poser et où, étape par étape, comme la notice d'un Lego. Tous les objets du jeu en ont un, et les joueurs partagent les leurs.
- **Sans schéma**, vous bâtissez ce que vous voulez. Trente-quatre formes : cube, dalle, planche, escalier, pente, rondin, tube, arche, boule... `F` change de forme, `X` la tourne, `L` montre l'objet fini. Un outil ou une arme de votre invention marche pour de bon, selon sa forme, son poids et sa matière, et garde votre dessin.
- **Les matières se paient au kilo**, prises dans votre sac. Ce qui reste d'un objet entamé vous revient en chute, qui ressert.
- **Le fer et l'acier se forgent** : il faut un foyer à plus de 900 °C à trois blocs de la forge.

**Le four** se bâtit en brique, en argile ou en pierre : un creux, une gueule pour l'air, une cheminée pour le tirage. On l'ouvre d'un clic droit et on le voit en coupe : on charge le foyer, on allume, on tire la porte, la prise d'air et la clé de la cheminée, on pose ce qui cuit sur la sole. Une viande cuit vers 180 °C et brûle au-delà de 320 ; une brique demande 900 °C. Le jeu calcule la vraie chaleur : plus d'air et une cheminée plus haute chauffent plus fort.

Le détail est dans [Tout se fabrique à l'atelier](plan-fabrication.md).

## Modes de jeu

| Mode | Ce qui change |
|---|---|
| **Survie** | Le jeu normal : on récolte, on fabrique, on a faim, on peut mourir. |
| **Créatif** | Tous les objets à volonté, casse instantanée sans butin ni usure, les blocs posés ne se consomment pas, aucun dégât ni faim, les créatures vous ignorent, vol libre. |
| **Aventure** | Comme la survie, mais on ne casse ni ne pose de blocs. Coffres, leviers, combat et commerce restent possibles. |
| **Spectateur** | On vole à travers les murs, invisible pour les autres, sans rien pouvoir toucher ni ramasser. |
| **Extrême** | Survie verrouillée en difficile, une seule vie : après la mort, on reste spectateur. Se choisit à la création du monde. |

On change de mode avec `F4`, le bouton « Mode » du menu pause ou la commande `/mode`, si le monde autorise la triche.

## Difficultés

| Difficulté | Créatures | Faim |
|---|---|---|
| **Paisible** | aucune créature hostile | ne descend pas ; chaque seconde un point de vie revient, chaque demi-seconde un point de faim |
| **Facile** | coups réduits (moitié plus un) | cesse de blesser à cinq cœurs |
| **Normale** | coups normaux | cesse de blesser à un demi-cœur |
| **Difficile** | coups une fois et demie plus forts | peut tuer |

La difficulté règle la force des créatures, de leurs projectiles et des explosions ; les coups et les flèches des joueurs, la chute et la noyade n'en dépendent pas. Elle se change dans le menu pause ou avec `/difficulte`, sauf en mode extrême.

## Effets

Comme dans Minecraft, un joueur peut porter des effets : chacun a un niveau (I, II, III…) et une durée, affichés en haut à droite de l'écran. Un effet plus fort remplace le plus faible, qui reprend ensuite s'il durait plus longtemps.

| Effet | Ce qu'il fait |
|---|---|
| Vitesse du vent / Lenteur | +20 % / −15 % de vitesse par niveau |
| Hâte / Fatigue de mineur | mine 20 % plus vite par niveau / 3 fois plus lentement par niveau |
| Force d'oni / Faiblesse | +3 / −4 points par coup et par niveau |
| Saut du lièvre | saute plus haut, et tombe d'un bloc de plus sans se blesser par niveau |
| Régénération | un point de vie toutes les 2,5 s (deux fois plus vite par niveau) |
| Poison | un point toutes les 1,25 s (deux fois plus vite par niveau), sans jamais tuer ; les cœurs verdissent |
| Malédiction tatari | comme le poison, mais peut tuer ; les cœurs noircissent |
| Résistance | 20 % de dégâts en moins par niveau |
| Résistance au feu | ni lave ni feu ne blessent |
| Souffle de kappa | on respire sous l'eau |
| Absorption | des cœurs dorés qui partent avant la vie |
| Faim / Satiété | on a faim plus vite / on se rassasie |
| Chute de plume / Lévitation | on tombe doucement / on s'élève |
| Vision nocturne / Cécité / Ténèbres | on voit dans le noir / on n'y voit qu'à cinq blocs / la vue se ferme par vagues |

Le fugu empoisonne (poison II, faim III, nausée), la chair crue d'oiseau et la chair d'oni peuvent donner faim ; le thé vert chasse poison, faim et nausée puis requinque (régénération I, 10 s). La **vie renforcée** ajoute quatre points de vie par niveau (des rangées de cœurs en plus), qui disparaissent avec elle. Un joueur **invisible** ne laisse voir que son armure et ce qu'il tient ; les monstres ne le repèrent que de tout près (0,7 fois la part d'armure portée, un dixième au moins). Un joueur **lumineux** se voit à travers les murs. La **nausée** tord l'image en tournant, de plus en plus fort pendant 7,5 s. La mort efface les effets. Ils sont gardés quand on quitte la partie, comme la satiété et le souffle.

**Le feu.** La lave met le feu pour quinze secondes ; en feu, on perd un point par seconde, et l'eau éteint.

## Chat et commandes

`T` ouvre le chat, `/` l'ouvre sur une commande. `Entrée` envoie, `Échap` ferme.

Pendant la saisie d'une commande, le jeu propose la suite : noms de commandes, puis valeurs possibles de chaque argument (modes, objets, créatures, joueurs connectés).

- `Tab` complète avec la suggestion choisie.
- Les flèches parcourent les suggestions ; sans suggestion, elles rappellent les lignes déjà envoyées.
- Le mode d'emploi de la commande s'affiche au-dessus ; une commande inconnue passe en rouge.

| Commande | Effet | Triche |
|---|---|---|
| `/aide [commande]` | liste les commandes, ou en explique une | |
| `/mode <mode> [joueur]` | `survie`, `creatif`, `aventure`, `spectateur` | oui |
| `/difficulte <difficulté>` | `paisible`, `facile`, `normale`, `difficile` | oui |
| `/echelle [vitesse]` | dit l'allure du temps, ou la change : `1` (le temps réel), `1.5`, `2`, `3`, `4`… jusqu'à `1440` | non (hôte ou opérateur) |
| `/heure <moment ou heure>` | `aube`, `jour`, `midi`, `crepuscule`, `nuit`, `minuit`, ou une heure de 0 à 24 | oui |
| `/meteo <clair, pluie ou orage> [secondes]` | change la météo pour un temps donné (sinon, la durée d'une averse, d'un orage ou d'une éclaircie) | oui |
| `/tp <x> <y> <z>` | téléporte ; `~` vaut « ici », `~5` « cinq blocs plus loin » | oui |
| `/tp <joueur>` | téléporte auprès d'un joueur | oui |
| `/donner <objet> [quantité] [joueur]` | donne des objets, par nom (`katana_en_fer`) ou numéro | oui |
| `/effet <effet> [secondes] [niveau] [joueur]` | donne un effet (30 s et niveau I par défaut) : `/effet vitesse 60 2` | oui |
| `/effet retirer [effet] [joueur]` | retire un effet, ou tous | oui |
| `/vider [joueur]` | vide l'inventaire | oui |
| `/tuer [joueur]` | tue un joueur (soi-même par défaut) | oui |
| `/invoquer <créature>` | fait apparaître une créature devant soi (aussi celles des autres pays : `bison`, `habitant`…) | oui |
| `/apparition` | fixe son point de réapparition | oui |
| `/regle [règle] [valeur]` | montre les règles de jeu, ou en change une (voir plus bas) | pour changer |
| `/titre <joueurs> <texte>` | affiche un titre en grand au milieu de l'écran | oui |
| `/poser <x> <y> <z> <bloc> [remplacer, garder, detruire]` | pose un bloc | oui |
| `/remplir <x1> <y1> <z1> <x2> <y2> <z2> <bloc> [remplacer, creux, contour, garder, detruire]` | remplit un pavé (32 768 blocs au plus) | oui |
| `/cloner <x1> <y1> <z1> <x2> <y2> <z2> <x> <y> <z> [masque]` | copie un pavé ailleurs | oui |
| `/pointmonde [x y z]` | fixe le point d'apparition du monde | oui |
| `/tableau objectif ajouter, retirer, afficher <nom>` ; `/tableau score fixer, ajouter, retirer <joueurs> <nom> <n>` ; `/tableau liste` | tableau des scores, affiché sur le côté | oui |
| `/graine` | affiche la graine du monde (un clic la copie) | |
| `/profil nom <nom>`, `/profil id <identifiant>`, `/profil entite <cible>` | le profil d'un joueur, avec ses offres au clic : copier, donner sa tête, faire naître un wara-ningyō à son image | oui |
| `/publier [vrai, faux] [port]` | ouvre la partie solo au réseau local (avec ou sans commandes pour les invités) ; aussi depuis la pause | hôte |
| `/depublier` | ferme la partie au réseau local ; les autres joueurs s'en vont | hôte |
| `/epreuve lancer <épreuves>`, `lancer_proche`, `lancer_ici`, `lancer_vise`, `relancer_echecs`, `verifier`, `trouver`, `remettre_…`, `effacer_…`, `arreter`, `pos`, `creer <nom>` | les épreuves des shiken (le `/test` de Minecraft) : les lancer, les rejouer, les retrouver, les effacer ; un bilan à la fin | oui |
| `/liste` | liste les joueurs connectés | |
| `/dire <texte>` | annonce un message à tous | |
| `/moi <texte>` | décrit une action : « * Joueur ... » | |
| `/msg <joueur> <texte>` | message privé | |

Partout où l'on attend des joueurs, les **sélecteurs** de Minecraft marchent : `@p` (le plus proche), `@a` (tous), `@r` (un au hasard), `@s` (soi-même). `/xp ajouter|fixer|voir <joueurs> <nombre> [points|niveaux]` règle l'expérience (`/xp 5` ajoute cinq niveaux), et `/tp` accepte `/tp <joueurs> <x y z>` ou `/tp <joueurs> <joueur>`.

### Règles de jeu

Les 59 règles de jeu de Minecraft, avec leurs valeurs d'origine. `/regle` les liste, `/regle <règle>` en montre une, `/regle <règle> <valeur>` la change (dans un monde qui autorise la triche) ; le nom anglais de Minecraft est accepté. Elles se gardent avec le monde. Certaines attendent encore ce qu'elles règlent (les raids, le gardien, les blocs de commande…) : elles prendront effet avec lui.

| Règle | Nom de Minecraft | Valeur d'origine | Ce qu'elle règle |
|---|---|---|---|
| `cycle_du_jour` | `advance_time` | vrai | Le soleil avance |
| `cycle_meteo` | `advance_weather` | vrai | La meteo change d'elle-meme |
| `entree_dans_yomi` | `allow_entering_nether_using_portals` | vrai | Les torii menent a Yomi |
| `butin_des_blocs` | `block_drops` | vrai | Un bloc casse laisse son objet |
| `perte_explosion_blocs` | `block_explosion_drop_decay` | vrai | Une explosion de bloc (futon hors de la surface) perd une part de son butin |
| `sortie_blocs_de_commande` | `command_block_output` | vrai | Les blocs de commande disent ce qu'ils font |
| `blocs_de_commande_actifs` | `command_blocks_work` | vrai | Les blocs de commande obeissent |
| `degats_de_noyade` | `drowning_damage` | vrai | On se noie |
| `controle_du_vol_plane` | `elytra_movement_check` | vrai | Le serveur surveille le vol de la robe hagoromo |
| `perles_perdues_a_la_mort` | `ender_pearls_vanish_on_death` | vrai | Les perles lancees disparaissent quand leur lanceur meurt |
| `butin_des_entites` | `entity_drops` | vrai | Chariots et objets d'entites tombent quand on les casse |
| `degats_de_chute` | `fall_damage` | vrai | Les chutes blessent |
| `degats_du_feu` | `fire_damage` | vrai | Le feu et la lave brulent |
| `rayon_du_feu` | `fire_spread_radius_around_player` | 128 | Le feu ne se propage qu'a ce nombre de blocs d'un joueur (-1 : partout) |
| `pardon_des_morts` | `forgive_dead_players` | vrai | Les creatures oublient un joueur mort |
| `degats_du_gel` | `freeze_damage` | vrai | Le gel blesse |
| `sons_pour_tous` | `global_sound_events` | vrai | Certains sons s'entendent de partout |
| `reapparition_immediate` | `immediate_respawn` | faux | On reapparait sans attendre |
| `garder_inventaire` | `keep_inventory` | faux | On garde ses objets et son experience a la mort |
| `sources_de_lave` | `lava_source_conversion` | faux | Deux sources de lave en font une troisieme |
| `fabrication_limitee` | `limited_crafting` | faux | On ne fabrique que les objets du jeu, d'après leur schéma |
| `barre_de_reperage` | `locator_bar` | vrai | La barre de reperage montre les autres joueurs |
| `journal_des_commandes` | `log_admin_commands` | vrai | Les commandes des administrateurs sont notees |
| `blocs_par_commande` | `max_block_modifications` | 32768 | Blocs qu'une commande (/remplir, /cloner) change au plus |
| `embranchements_max` | `max_command_forks` | 65536 | Embranchements d'une fonction de commandes |
| `longueur_max_commandes` | `max_command_sequence_length` | 65536 | Commandes d'une fonction |
| `entassement_max` | `max_entity_cramming` | 24 | Creatures entassees au-dela desquelles elles s'etouffent |
| `vitesse_max_chariot` | `max_minecart_speed` | 8 | Vitesse du chariot daihachi, en blocs par seconde |
| `hauteur_max_neige` | `max_snow_accumulation_height` | 1 | Couches de neige qu'une averse empile |
| `butin_des_creatures` | `mob_drops` | vrai | Les creatures laissent leur butin |
| `perte_explosion_creatures` | `mob_explosion_drop_decay` | vrai | Une explosion de creature perd une part de son butin |
| `degats_des_creatures` | `mob_griefing` | vrai | Les creatures abiment le monde (explosions, oni qui ramassent...) |
| `regeneration_naturelle` | `natural_health_regeneration` | vrai | On regagne de la vie le ventre plein |
| `controle_des_deplacements` | `player_movement_check` | vrai | Le serveur surveille les deplacements |
| `delai_torii_creatif` | `players_nether_portal_creative_delay` | 0 | Ticks dans un torii avant le voyage, en creatif |
| `delai_torii` | `players_nether_portal_default_delay` | 80 | Ticks dans un torii avant le voyage |
| `pourcentage_dormeurs` | `players_sleeping_percentage` | 100 | Part des joueurs qui doivent dormir pour que la nuit passe |
| `projectiles_casseurs` | `projectiles_can_break_blocks` | vrai | Les projectiles cassent ce qui est fragile |
| `combat_entre_joueurs` | `pvp` | vrai | Les joueurs peuvent se battre |
| `raids` | `raids` | vrai | Les raids peuvent avoir lieu |
| `vitesse_des_ticks_au_hasard` | `random_tick_speed` | 3 | Ticks au hasard par section de 16 blocs et par tick |
| `informations_reduites` | `reduced_debug_info` | faux | L'ecran d'informations (F3) en dit moins |
| `rayon_apparition` | `respawn_radius` | 10 | Rayon autour du point d'apparition ou l'on reapparait |
| `retour_des_commandes` | `send_command_feedback` | vrai | Les commandes disent ce qu'elles ont fait |
| `messages_de_progres` | `show_advancement_messages` | vrai | Les progres s'annoncent dans le chat |
| `messages_de_mort` | `show_death_messages` | vrai | Les morts s'annoncent dans le chat |
| `apparition_des_creatures` | `spawn_mobs` | vrai | Les creatures apparaissent d'elles-memes |
| `apparition_des_monstres` | `spawn_monsters` | vrai | Les monstres apparaissent d'eux-memes |
| `apparition_des_patrouilles` | `spawn_patrols` | vrai | Des patrouilles parcourent le pays |
| `apparition_des_fantomes` | `spawn_phantoms` | vrai | Les fantomes visitent qui ne dort pas |
| `apparition_des_marchands` | `spawn_wandering_traders` | vrai | Des marchands ambulants passent |
| `apparition_des_gardiens` | `spawn_wardens` | vrai | Le gardien des profondeurs peut surgir |
| `steles_actives` | `spawner_blocks_work` | vrai | Les steles maudites font surgir leurs creatures |
| `spectateurs_explorent` | `spectators_generate_chunks` | vrai | Les spectateurs font naitre le terrain |
| `explosifs_actifs` | `tnt_explodes` | vrai | Les explosifs explosent |
| `perte_explosion_explosifs` | `tnt_explosion_drop_decay` | faux | Une explosion d'explosif perd une part de son butin |
| `colere_universelle` | `universal_anger` | faux | Une creature provoquee s'en prend a tous les joueurs |
| `sources_d_eau` | `water_source_conversion` | vrai | Deux sources d'eau en font une troisieme |
| `rayon_des_chunks_d_apparition` | `spawn_chunk_radius` | 2 | Chunks gardes charges autour du point d'apparition |
| `vrai_sac` | `real_bag` | vrai | Le sac a une vraie place et un vrai poids : ce qui est trop lourd se porte par morceaux |

Les noms anglais sont acceptés (`/gamemode`, `/give`, `/time`, `/tp`, `/kill`...), de même qu'un début de mot sans ambiguïté (`/mode spec`). Les commandes marquées « triche » sont refusées, et ne sont pas proposées, dans un monde qui ne l'autorise pas.

## Chat vocal de proximité

On entend les joueurs situés à moins de 48 blocs, dans le même monde. La voix sort de l'endroit où se trouve celui qui parle : plus forte de près, à gauche ou à droite selon sa position. Les spectateurs ne sont entendus que des autres spectateurs.

Dans **Paramètres → Son**, le bouton **Micro** propose :

- **Coupé** (par défaut) : le micro est fermé.
- **Appuyer sur V pour parler**.
- **Ouvert en permanence** : tout ce que capte le micro part vers les joueurs proches.
- **Se déclenche à la voix** : la transmission démarre quand le niveau dépasse le seuil réglable.

Le test **S'entendre** vous renvoie votre propre voix sans rien envoyer : c'est le moyen de vérifier son micro seul. À la première activation, le système demande l'autorisation d'accéder au micro.

En jeu, le nom de chaque joueur qui parle s'affiche en haut à droite. Un casque évite que la voix des autres reparte dans votre micro.

## Réglages

- **Paramètres** : distance de vue (4 à 12 chunks), champ de vision, sensibilité de la souris, taille de l'interface, plein écran, nuages, balancement de la caméra, contours à l'encre.
- **Son** : volume général, musique, bruitages, ambiance, voix des joueurs, micro.
- **Performances** :
  - *Résolution* : celle de la scène 3D. `auto` la calcule à la résolution de l'écran sans sa haute densité ; `100 %` rétablit le rendu natif.
  - *Interface basse résolution* (macOS) : dessine aussi l'interface en basse résolution, ce qui est bien plus rapide. Le texte garde la même taille et la même netteté.
  - *Images par seconde* : limite réglable de 30 à 240, ou illimitées.
  - *Synchro verticale* : à couper pour dépasser la fréquence de l'écran.

Les réglages sont enregistrés dans `epicube-craft.cfg`, à côté du jeu.

Si le jeu se ferme tout seul, il note la raison dans `plantage.txt`, à côté du jeu : c'est le fichier à joindre pour signaler le problème.

Si la fenêtre reste blanche au démarrage, le jeu écrit où il en est après 10, 30 et 60 secondes (ces lignes partent dans le rapport envoyé par Epicube Hub). Au lancement suivant, s'il voit que le précédent n'a jamais rien affiché, il repart en fenêtre plutôt qu'en plein écran. `EPICUBE_DEMARRAGE=1` affiche chaque étape du démarrage et son heure.

## Limites connues

- Pas de choix du périphérique d'entrée pour le micro, ni de réduction de bruit ou d'annulation d'écho.
- Pas de sélecteurs de cibles (`@p`, `@a`) dans les commandes.
- Les touches ne sont pas reconfigurables.
