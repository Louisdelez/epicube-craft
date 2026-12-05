# Parité 02 — Créatures et entités

Comparaison : Minecraft Java 26.3 (`sources/client-26.3`, lecture seule) ↔ Epicube Craft
(ce dépôt, lecture seule). On reprend les **règles et les chiffres**,
jamais le code, les textures, les sons ni les noms propres. Chemins Minecraft relatifs à
`net/minecraft/` ; chemins Epicube relatifs à la racine du dépôt. Voir aussi
`notes/05-creatures-ia-apparition.md` (IA, chemins, apparitions) : cette note ne le répète pas.

## Résumé chiffré

- **161 types d'entités** dans `world/entity/EntityTypeIds.java` (liste complète vérifiée), dont
  `minecraft:player` mis à part (hors périmètre : domaine « joueur »). **160 éléments comptés.**
- **Identiques : 0.** **Différents : 23.** **Absents : 137.**
- Epicube a **13 genres** de créatures (`shared/src/mobs.rs:8-26`) : 4 animaux, 5 monstres de
  Surface, 1 volant de l'Abîme, 1 boss, 1 villageois, 1 chariot. S'y ajoutent les objets au sol,
  4 projectiles (flèche, boule de feu, lance, kunai), le bloc explosif amorcé et une ligne de pêche
  sans entité. Les mods peuvent habiller une créature de base (`shared/src/mods.rs:376`).
- Aucun élément n'est strictement identique : même les créatures présentes ont souvent les bons PV
  et dégâts (oni 20/3, tsuchigumo 16/2, lanterne 20 PV, mèche 1,5 s, rayon 3, Ryūjin 200 PV,
  soin de 2 PV/s par cristal), mais leur IA, leurs vitesses, leur apparition ou leur butin diffèrent.
- Repère pour les vitesses : pour une créature au sol, vitesse réelle ≈ 43 × s² blocs/s, où
  s = attribut `MOVEMENT_SPEED` × modificateur du but (1,0 en général). C'est une approximation
  (sol plat, friction 0,6) calculée d'après `LivingEntity.travel` et `Mob.setSpeed` ; à confirmer
  par mesure en jeu.

### Les 15 manques les plus importants (classés)

1. **Socle d'IA** : recherche de chemin A*, ligne de vue, mémoire de cible, buts à priorités
   (toutes les créatures en dépendent ; voir note 05).
2. **Bateaux** (`*_boat`, `*_chest_boat`, radeaux : 22 entités) — faits en D3a (fune, fune à malle) et D6e (une par essence) ; restent les deux radeaux de bambou.
3. **Compagnons apprivoisables** : loup et chat (1 chance sur 3, suit et se téléporte à 12 blocs) — faits en D3c (ōkami, neko).
4. **Montures** : cheval, âne, mulet + selle (et le cochon monté).
5. **Œil guide** (`eye_of_ender`) : la perle d'esprit se lance (et fait naître la tama-mushi, D13a), mais
   l'accès au Zénith se fabrique directement.
6. **Faune aquatique** : poissons, calmars (encre), dauphin, tortue, axolotl ; les océans sont vides.
7. **Variantes de biome des monstres** : noyé, momie, vagabond, embourbé, desséché, villageois zombie
   (les listes d'apparition par biome n'existent qu'à Yomi).
8. **Slime** (et cube de magma) : se divise, boules de slime, poids 100 dans les grottes.
9. **Golem de fer et golem de neige** : défense et vie des villages.
10. **Sorcière** et potions jetables (avec nuage d'effet).
11. **Habitants de l'Abîme** : ghast, piglin (troc d'or), hoglin, strider, squelette wither.
12. **Illageois et raids** : pillard, vindicateur, évocateur (totem), ravageur, vex.
13. **Wither** (second boss, invoqué par le joueur).
14. **Warden** (et son monde sonore : capteurs, hurleurs).
15. **Décorations-entités** : cadre, tableau, support d'armure, coussin.

---

## 1. Animaux de ferme et d'élevage

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:cow` | 10 PV, s 0,2 (≈1,7 b/s), blé, bœuf 1-3 + cuir 0-2, **se trait au seau** | Cerf sika `COW` (`shared/src/mobs.rs:8`, butin `server/src/mobs.rs:84`) | différent : 10 PV, butin et blé identiques ; vitesse 1,2 b/s ; traite au seau (D9e) ; petit 180 s au lieu de 1 200 s (`mobs.rs:942`), parents en pause 120 s au lieu de 300 s (`mobs.rs:935`), les amoureux ne se rejoignent pas | Traire la biche sika au seau → « lait de shika » (soigne les effets) ; aligner les durées d'élevage |
| `minecraft:mooshroom` | vache des îles à champignons : bol → soupe, ciseaux → vache + 5 champignons, foudre change la couleur | Koke-shika (`mk::KOKE_SHIKA` 50, `server/src/mobs/koke.rs`) | fait (D9k) ; naissance naturelle avec l'île des shiitake (E2) ; pas de soupe étrange | **Koke-shika** : cerf couvert de shiitake ; bol → soupe miso de champignons, ciseaux → cerf ordinaire |
| `minecraft:pig` | 10 PV, s 0,25 (≈2,7 b/s), carotte/pomme de terre/betterave, porc 1-3, **se monte avec une selle** et une carotte sur un bâton ; foudre → piglin zombifié | Sanglier `PIG` (`shared/src/mobs.rs:9`) | différent : 10 PV et butin identiques ; 1,3 b/s ; daikon, soja et kabu (D6g) ; ni selle, ni monte, la foudre en fait un gaki (D12a) | **Inoshishi** monté avec une selle de paille et un « radis au bout d'un bâton » |
| `minecraft:sheep` | 8 PV, s 0,23, blé ; 1 laine + 1-2 mouton ; tonte 1-3 laines ; repousse en **mangeant l'herbe** ; 16 couleurs, teinture | Tanuki `SHEEP` (`shared/src/mobs.rs:11`, couleurs `shared/src/dyes.rs`, D5a) | différent : 8 PV ; tonte 1 à 3 fourrures de sa couleur ; une fourrure à la mort ; 16 couleurs, naissance selon le climat (82/5/5/5/3, rose 1 sur 500, chaud et froid), teinture (pas tondu, autre couleur, gardée en créatif), petit au mélange de ses parents ; repousse en broutant ; seule la vitesse s'écarte (1,2 b/s au lieu de ≈2,3) | — |
| `minecraft:chicken` | 4 PV, s 0,25, graines ; poulet 1 + plumes 0-2 ; **œuf toutes les 6 000-12 000 ticks** (300-600 s) ; chute lente ; jockey | Grue `CHICKEN` (`shared/src/mobs.rs:11`, œufs `server/src/mobs.rs:492`) | différent : PV, butin, appât identiques ; œuf toutes les 180-360 s (premier à 120-300 s) ; pas de chute lente (battement d'ailes) ; 1,0 b/s au lieu de ≈2,7 ; pas d'œuf lançable ; porte le petit oni en jockey (D10c : sans ponte, 10 points) | Aligner la ponte sur 300-600 s ; la grue plane en tombant |
| `minecraft:rabbit` | 3 PV, sauts, carottes, peau/patte de lapin ; variante tueuse | **Usagi** `USAGI` (D9d) | conforme : bonds (10 ticks au sol, 0,3 / 0,5 bloc par tick), fuite des joueurs 8, loups 10, monstres 4 (2,2), tentation et reproduction (daikon, daikon doré, tanpopo), grignote les daikon mûrs (RaidGardenGoal, 40 ticks), six robes selon le biome et partagées par le groupe, petits 19/20 d'un parent ; naissance neiges 10, Alpes/cèdres/dunes 4 (2–3), cerisiers 2 (2–6) ; butin peau, chair (grillée au feu), patte 10 % + 3 %/Butin ; chassé par l'ōkami et le neko sauvages ; manquent la robe « Toast », la variante tueuse | **Tsuki-usagi** (lapin de la lune) ; variante rare « usagi démoniaque » aux yeux rouges |
| `minecraft:goat` | 10 PV, charge (bélier) et pousse, grands sauts, cornes → instrument, se trait | **Yagi** `YAGI` (D9e) | conforme : charge (repos 600–6 000 ticks, 100–300 criard ; 4–7 blocs, 20 ticks tête baissée, ×3, 2 points / 1 petit, recul 2,5 / 1), corne brisée contre pierre, troncs, minerais → horagai (4 airs, 4 du criard), criard 2 %, grand saut (600–1 200 ticks, 5 × 5), traite, riz ; Alpes 5 (1–3) ; manquent la tête baissée au dessin et la neige poudreuse | **Kamoshika** (serow japonais) des montagnes ; sa corne donne une conque **horagai** |
| `minecraft:turtle` | 30 PV, pond sur sa plage natale, écaille de bébé → casque (respiration) | **Umigame** `UMIGAME` (D9f) | conforme : plage (5, 2–5, 5 % petits), maison, retour (1/700 au-delà de 64, jusqu'à 7), ponte (9 blocs, 200 ticks, 1–4 œufs), éclosion (aube toujours, 1/500 sinon, sable seul), piétinement (1/3 chute, 1/100 pas), écaille en grandissant, amamo 0–2 ; manquent le bol de la foudre, les oni qui cherchent les œufs et les chasseurs de petits |
| `minecraft:bee` | 10 PV, vole, pollinise (accélère les cultures), ruche, miel/cire, piqûre empoisonnée puis meurt | — | absent | **Mitsubachi** et ruche en tronc creux (**subako**) ; miel et cire d'abeille |
| `minecraft:sniffer` | 14 PV, flaire et déterre des graines anciennes ; naît d'un œuf trouvé | Baku (`mk::BAKU` 51, `server/src/mobs/baku.rs`) | fait (D9l) ; pas d'œuf trouvé dans les ruines avant l'archéologie | **Baku** (mangeur de rêves à trompe) : déterre des graines oubliées |
| `minecraft:armadillo` | 12 PV, se roule en boule face au danger, perd des écailles (brosse) → armure de loup | Senzankō (`mk::SENZANKO` 53, `server/src/mobs/senzanko.rs`) | fait (D9m ; armure d'okami D9n ; le hake lui brosse une écaille, D16i) ; naît dans les dunes faute de savanes et de badlands | **Senzankō** (pangolin) : écailles → armure pour le chien-loup |

## 2. Compagnons apprivoisables

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:wolf` | 8 PV (40 apprivoisé), 4 dégâts ; os : 1 chance sur 3 ; suit, se téléporte à 12 blocs, s'assoit, défend son maître ; collier teint ; armure ; 9 variantes par biome | Ōkami `OKAMI` (`shared/src/mobs.rs`, `server/src/mobs/compagnons.rs`, D3c) | fait (collier teint par son maître depuis D5a), sauf l'armure et 3 robes au lieu de 9 (gris, roux shiba, blanc des neiges, une par biome d'Epicube) | **Ōkami / Shiba-inu** : messager des kami, apprivoisé à l'os |
| `minecraft:cat` | 10 PV ; poisson cru 1/3 ; fait fuir creepers et phantoms ; cadeau au réveil ; 11 robes ; naît dans les villages et les huttes | Neko `NEKO` (D3c) | fait (11 robes, cadeau, coffres, futons, villages, collier teint depuis D5a), et la chasse à l'usagi (D9d), sauf la hutte de sorcière et la fuite des phantoms (absents d'Epicube) | **Neko** (et **bakeneko** noir de la hutte de sorcière) ; la lanterne hantée le fuit |
| `minecraft:ocelot` | 10 PV, jungle, confiance au poisson, effraie les creepers | Yamaneko (`mk::YAMANEKO` 60, `server/src/mobs/yamaneko.rs`) | fait (D9q) ; naît dans la bambouseraie, sans ses petits ni la tentative sur trois qui échoue | **Yamaneko** (chat sauvage d'Iriomote) |
| `minecraft:parrot` | 6 PV, vole, graines, se pose sur l'épaule, imite les monstres proches, danse ; le cookie le tue | Mejiro (`mk::MEJIRO` 58, `server/src/mobs/mejiro.rs`) | fait (D9p) ; danse à 3,46 blocs d'un chikuonki qui joue (D16h) ; naît dans la bambouseraie ; Roblox : sans robe | **Mejiro** (oiseau blanc-œil) perché sur l'épaule |
| `minecraft:fox` | 10 PV, dort le jour, porte un objet en gueule, chasse poules/lapins, se fie au joueur après élevage (baies sucrées) | Kitsune (`mk::KITSUNE` 55, `server/src/mobs/kitsune.rs`) | fait (D9o) ; ne se cache pas la nuit, ne se tapit pas avant de bondir ; naît dans les cèdres et les neiges ; Roblox : sans robe ni pose | **Kitsune** roux (et blanc dans la neige) ; baies de kokemomo pour l'élever |
| `minecraft:allay` | 20 PV, vole, rapporte les objets semblables à celui qu'on lui donne, attiré par les blocs musicaux ; se duplique avec un cristal d'améthyste en dansant | **Kesaran-pasaran** `KESARAN` (D9u) : prend l'objet tendu, aime ce joueur (qui ne peut le blesser), ramasse les objets pareils à 32 blocs dans un sac d'une pile, les rapporte et les lance à 3 blocs, taiko préféré 30 s, soin d'un point par 10 ticks | différent : danse à 10 blocs d'un chikuonki qui joue et se dédouble d'un éclat de suishō (repos 6 000 ticks, D16h) ; ne naît pas (avant-postes et manoirs absents : commande seulement), la laine n'étouffe pas le taiko | **Kesaran-pasaran** (boule de duvet porte-bonheur) : ramasse les objets pareils au sien, aime le taiko |

## 3. Montures

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:horse` | 15-30 PV, vitesse et saut aléatoires, apprivoisé en le montant, selle, armure ; plaines/savane | Uma `UMA` (D3d) | fait : vie, vitesse et saut tirés, apprivoisé en le montant, selle, bajo | **Uma** (cheval de Kiso) ; selle et armure **bajō** |
| `minecraft:donkey` | comme le cheval, coffre de 15 cases | Roba `ROBA` (D3d) | fait : malle de 15 cases | **Roba** (âne de bât) avec malle |
| `minecraft:mule` | âne × cheval, coffre, stérile | Raba `RABA` (D3d) | fait : né d'un uma et d'une roba, malle, stérile | **Rabā** (mulet) |
| `minecraft:llama` | 15-30 PV, coffre 3-15 cases, caravane en laisse, crache, tapis | Kamoshika `KAMOSHIKA` (D3e) | fait : malle selon la force, caravane, crachat, parure | **Yak des cols** (caravane de montagne), crache ; tapis = furoshiki |
| `minecraft:trader_llama` | lama du marchand ambulant, défend son maître | Kamoshika du gyōshōnin (D11g, `server/src/mobs/gyoshonin.rs`) | différent : en laisse, départ avec son marchand, délai propre une fois libre, crachat sur l'agresseur identiques ; pas de tapis bleu | Kamoshika du gyōshōnin |
| `minecraft:camel` | 32 PV, 2 passagers, ruée, hauteur de tête au-dessus des zombies ; désert | Rakuda `RAKUDA` (D3e) | fait : deux cavaliers, bond, assis, cactus | **Kirin des dunes** : deux cavaliers, élan |
| `minecraft:camel_husk` | dromadaire mort-vivant monté par un desséché (déserts) | Miira-rakuda `MIIRA_RAKUDA` (D10r) | fait : monté par un suna-oni au hoko et un kare-bushi, ne brûle pas, sellable sans cavalier, patte d'usagi ; pas de vitesse de charge propre | Kirin momifié monté par un samouraï desséché |
| `minecraft:skeleton_horse` | 15 PV ; « piège » d'orage (4 cavaliers squelettes) ; nage | Hone-uma `HONE_UMA` (D3g) | fait : piège de foudre et ses quatre cavaliers, coule dans l'eau | **Honeuma** (cheval d'os), piège de l'orage |
| `minecraft:zombie_horse` | 25 PV ; naît avec un cavalier zombie à lance (plaines, poids 5) | Kusare-uma `KUSARE_UMA` (D3g) | fait : monté par un oni au hoko qui charge, brûle au soleil, beni-tengu-take | **Kubikire-uma** (cheval sans tête des légendes) |
| `minecraft:strider` | 20 PV, marche sur la lave, champignon tordu sur un bâton, grelotte hors lave | `server/src/mobs/yogangani.rs` | fait (D12g) | **Yōgan-gani** (crabe de lave) : marche sur la lave, grelotte hors d'elle, sellé et mené au reishi au bout d'un bâton ; jockey gaki ; reishi en guise de champignon tordu |
| `minecraft:happy_ghast` | 20 PV, monture volante à 4 places, harnais ; né d'une « larme séchée » mouillée | — | absent | **Ittan-momen** (rouleau de tissu volant) à quatre places |

## 4. Faune sauvage et d'ambiance

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:panda` | 20 PV, 6 dégâts, bambou, 7 personnalités (paresseux, agressif…), éternue la boule de slime | Panda (`mk::PANDA` 41, `server/src/mobs/panda.rs`, gènes `shared/src/panda.rs`), D9g | `différent` : le mochi remplace la boule de slime ; pas de roulade visible ni de visage par caractère ; Roblox : debout seulement | **Panda** des bambouseraies |
| `minecraft:polar_bear` | 30 PV, 6 dégâts, neutre, défend ses petits ; neige | Higuma (`mk::HIGUMA` 44, `server/src/mobs/higuma.rs`), D9h | `différent` : ours brun ; naît dans les neiges (pas de mer gelée) ; chasse le kitsune (D9o) ; Roblox : sans la pose dressée | **Higuma** (ours brun d'Hokkaidō) |
| `minecraft:frog` | 10 PV, langue : mange slimes et petits cubes de magma → lumière-grenouille (3 couleurs selon le climat) | Gama (`mk::GAMA` 46, `server/src/mobs/gama.rs`), D9i : robes, sauts vers les lotus, frai, chute amortie | `différent` : la langue attend ses proies (pas de slime) ; s'accouple au mochi (la boule de slime) | **Gama** (crapaud) : avale les petits nuppeppō → pierre-luciole |
| `minecraft:tadpole` | 6 PV, grandit en grenouille, se met en seau | Otamajakushi (`mk::OTAMA` 47), D9i : nage de poisson, mochi, grandit en gama, seau | identique | **Otamajakushi** |
| `minecraft:bat` | 6 PV, ambiance des grottes (plafond 15) | Kōmori (`mk::KOMORI` 48, `server/src/mobs/komori.rs`), D9j : vol au hasard, suspension, réveil à 4 blocs, naissance au noir sur la pierre | `différent` : ailes figées ; Roblox : sans la suspension | **Kōmori** (chauve-souris porte-bonheur) |

## 5. Créatures aquatiques

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:cod` | 3 PV, banc, pêche au seau, poisson cru | **Saba** `SABA` (`server/src/mobs/mer.rs`) | conforme (D9b) : 3 PV, 0,5 × 0,3 ; nage vers un point (10/7 blocs, 1/40), 0,007 b/tick de poussée, 0,9 d'élan ; banc de 9 au plus (recrutement à 8 blocs toutes les 200-219 ticks, suivi à 11) ; fuite des joueurs à 8 (1,6 / 1,4) ; frétille au sol, 300 ticks d'air puis 2 PV/s ; naissance eau de surface, plafond 20, despawn à 64 ; 1 saba cru (grillé s'il brûle), 5 % poudre d'os ; seau | — |
| `minecraft:salmon` | 3 PV, rivières/océans froids, 3 tailles | **Sake** `SAKE` | conforme (D9b) : trois tailles (6/10/3 sur 19 : 0,35, 0,7, 1,05 de long), gardées au seau ; banc de 7 ; poids 15 dans les eaux froides, 5 ailleurs, par 1 à 5 | — |
| `minecraft:pufferfish` | 3 PV, se gonfle, pique (poison), objet de potion | **Fugu** `FUGU` (modèle gonflé 35) | conforme (D9b) : gonflement à 2 blocs (joueurs en survie/aventure, créatures de la terre), à demi puis tout après 40 ticks, dégonflement après 60 puis 100 ; piqûre 1 + gonflement (échelle de difficulté), poison 60 ticks par cran ; taille × 1, 1,4, 2 ; eaux chaudes, poids 5, par 1 à 3 ; ne pique pas encore les créatures | — |
| `minecraft:tropical_fish` | 3 PV, 3 584 motifs, mers chaudes | **Nettaigyo** `NETTAIGYO` (grande forme 37) | conforme (D9c) : deux formes, six motifs chacune, 16 × 16 couleurs ; 22 robes communes nommées, 90 % des bancs ; banc de 7 qui partage sa robe ; eaux chaudes poids 25, par 8 ; le seau garde et nomme la robe ; butin sans cuisson | robes aux noms d'espèces japonais (kumanomi, hanadai…) |
| `minecraft:squid` | 10 PV, poche d'encre | **Ika** `IKA` (`server/src/mobs/mer.rs`, naissance `server/src/naissance.rs`) | conforme (D9a) : 10 PV, 0,8 × 0,8 ; nage par battements (direction 1/50 par tick, 0,2 b/tick, élan 0,9), fuite à 10 blocs (3 b/s moins au-delà de 5), encre crachée au coup, 300 ticks d'air puis 2 PV/s ; naissance en eau de surface (sea−12 à sea−1, eau dessus et dessous), par 1 à 4, plafond 5, petits 5 % ; 1-3 poches d'encre (+Butin), 1-3 XP ; pas d'inclinaison du corps en nageant, pas de particules d'encre | — |
| `minecraft:glow_squid` | 10 PV, grottes inondées sombres, encre luisante (panneaux, cadres) | **Hotaru-ika** `HOTARU_IKA` (`server/src/mobs/mer.rs`) | conforme (D9a) : comme l'ika, luit (éteinte 100 ticks après un coup) ; naît par 4 à 6 sous sea−32, lumière brute 0, plafond 5 ; 1-3 encres de hotaru-ika ; dans Roblox, elle ne luit pas | — |
| `minecraft:dolphin` | 10 PV, 3 dégâts, grâce du dauphin (nage), mène aux trésors si nourri de poisson | Iruka (`mk::IRUKA` 61, `server/src/mobs/iruka.rs`) | fait (D9r) ; nourri, il ne mène pas encore au trésor (pas d'épaves) | **Iruka** qui guide vers les épaves |
| `minecraft:axolotl` | 14 PV, chasse les créatures aquatiques avec le joueur, régénération, 5 couleurs | Ōsanshōuo (`mk::OSANSHOUO` 62, `server/src/mobs/osanshouo.rs`) | fait (D9s) ; ni noyés ni gardiens à chasser (absents) | **Ōsanshōuo** (salamandre géante) alliée sous l'eau |
| `minecraft:nautilus` | 15 PV, 3 dégâts, monture sous-marine apprivoisable, coquille | **Ōmugai** `OMUGAI` (D9t) : neutre, ruée, apprivoisé au fugu, selle et armure, mené sous l'eau, souffle au cavalier, coquille | différent : armure hors des coffres (absents), pas monté dans Roblox | **Ōmugai** (nautile) monté sous l'eau |
| `minecraft:zombie_nautilus` | nautile mort-vivant monté par un noyé | Kusare-ōmugai `KUSARE_OMUGAI` et sango-ōmugai `SANGO_OMUGAI` (D10q) | fait : monté par le funayūrei au yari, brûle au soleil, mort-vivant, apprivoisable sans cavalier, variante de corail ; pas de rivières ni de mers chaudes (le climat choisit la variante), pas de ruée menée par le cavalier | Nautile des **funayūrei** |
| `minecraft:drowned` | zombie aquatique (s 0,23, 20 PV), trident (6,25 % des naturels), coquille ; né d'un zombie noyé 30 s | Funayūrei `FUNAYUREI` (`server/src/mobs/funayurei.rs`) | différent : yari 6,25 %, canne, coquille 3 %, cible de jour dans l'eau seulement, nage, lancer du yari, retour à l'eau, plage la nuit, naissance en eau profonde, oni noyé converti (D10e) ; pas de nautile mort-vivant, ni villageois, golems, petits umigame ou axolotls ciblés, ni poids des rivières | Nautile mort-vivant (jockey), cibles autres que le joueur |
| `minecraft:guardian` | 30 PV, 6 dégâts, laser chargé, épines ; monuments | Shachihoko `SHACHIHOKO` (D10s) | fait : nage, rayon chargé, épines, bonds hors de l'eau, éclats et perles de Ryūgū ; ne naît que d'une commande (le palais englouti viendra en E7) | **Shachihoko** gardien du palais englouti (Ryūgū-jō) |
| `minecraft:elder_guardian` | 80 PV, 8 dégâts, 3 par monument, fatigue de minage | O-shachihoko `O_SHACHIHOKO` (D10s) | fait : rayon, épines, fatigue de minage III à 50 blocs ; kaimen gorgé d'eau (D15c) ; pas de gabarit (D16), pas de monument (E7) | Grand shachihoko qui alourdit les bras (fatigue) |

## 6. Monstres de la Surface et des grottes

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:zombie` | 20 PV, 3 dégâts, armure 2, s 0,23 (≈2,3 b/s), portée 35 ; casse les portes (difficile), renforts, 5 % bébés, vise villageois/golems, brûle au soleil (feu 8 s, casque protège), chair 0-2 + fer/carotte/pomme de terre rares ; noyé après 30 s sous l'eau | Oni `ZOMBIE` (`shared/src/mobs.rs:12`, IA `server/src/mobs.rs:388`) | différent : 20 PV, 3 dégâts, armure 2, portée 35 en ligne de vue, brûle au soleil (le casque protège et s'use) ; équipement de naissance, ramassage, petit oni (D10a) ; riposte, appel à l'aide, renforts en difficile, chefs, portée de traque, feu au contact, butin rare (D10b) ; portes enfoncées en difficile, œufs d'umigame écrasés, jockeys sur grue (D10c) ; noyade en funayūrei (D10e) ; pas encore de villageois ni de petits umigame ciblés | Ajouter oni-bébés (5 %), renforts, casse-portes, et la vraie combustion au soleil |
| `minecraft:husk` | zombie du désert, ne brûle pas, coup de faim ; devient zombie dans l'eau | **Suna-oni** `SUNA_ONI` (D10d) | identique : chiffres et équipement de l'oni, ne brûle pas, faim 7 s × ⌊difficulté locale⌋, dunes 80/19 à ciel ouvert, renforts de sa sorte à ciel ouvert, devient oni après 600 + 300 ticks sous l'eau ; différent : ne tremble pas en changeant, pas de dromadaire momifié (D10 plus loin) | **Suna-oni** (oni des sables) qui affame |
| `minecraft:zombie_villager` | villageois infecté ; soigné par faiblesse + pomme dorée (3-5 min) → réductions | Tsukimono `TSUKIMONO` (D10l, `server/src/mobs/tsukimono.rs`) | fait : chasse et conversion des villageois selon la difficulté, métier gardé, exorcisme (faiblesse + kin-ringo, koshi de fer et futons), naissance 5 % ; sauf les réductions (pas de réputation) | **Tsukimono** (villageois possédé), exorcisé à l'**ofuda** + pomme dorée |
| `minecraft:skeleton` | 20 PV, s 0,25 (≈2,7 b/s), arc portée 15, une flèche toutes les 40 ticks (20 en difficile), tir latéral, fuit les loups, brûle au soleil, os 0-2 + flèches 0-2 ; devient vagabond dans la neige poudreuse | Samouraï squelette `SKELETON` (`shared/src/mobs.rs:13`, IA `server/src/mobs.rs:360`) | différent : 20 PV et butin identiques ; RangedBowAttackGoal (15 blocs, tir latéral, recul sous 11,25 blocs, arc bandé 1 s puis 2 s / 1 s en difficile) ; flèche 1,6 b/tick, base 2 + 0,11 × difficulté ± 0,57 (D10f) ; fuit l'ōkami ; équipement de naissance (D10a) ; pas d'épée de repli sans arc, pas de conversion en yuki-bushi | Épée de repli, conversion dans la neige poudreuse |
| `minecraft:stray` | squelette des neiges, flèches de lenteur | Yuki-bushi `YUKI_BUSHI` (`server/src/mobs/bushi.rs`) | conforme : flèches de lenteur 30 s, neiges 80 sur 100 à ciel ouvert, ya de lenteur 0-1 (D10f) ; pas de conversion (pas de neige poudreuse) | Conversion dans la neige poudreuse |
| `minecraft:bogged` | 16 PV, marais/chambres, flèches empoisonnées, se tond (champignons) | Doro-bushi `DORO_BUSHI` (`server/src/mobs/bushi.rs`) | conforme : 16 PV, tir 3,5/4,5 s, poison 5 s, marais 30 sur 100, tonte (2 champignons), ya de poison (D10f) | — |
| `minecraft:parched` | 16 PV, désert, flèches à effet ; monte le dromadaire mort-vivant | Kare-bushi `KARE_BUSHI` (`server/src/mobs/bushi.rs`) | différent : 16 PV, tir 3,5/4,5 s, faiblesse 30 s, dunes 50/50 à ciel ouvert, ne brûle pas, ya de faiblesse (D10f) ; ne monte pas le rakuda mort-vivant | Jockey sur rakuda mort-vivant |
| `minecraft:spider` | 16 PV, 2 dégâts, s 0,3 (≈3,9 b/s), **grimpe aux murs**, neutre en pleine lumière, saut d'attaque, voit à travers les murs ; fil 0-2 + œil 1/3 (joueur) ; jockey | Tsuchigumo `SPIDER` (`shared/src/mobs.rs:14`) | différent : 16 PV, 2 dégâts, fil 0-2 identiques ; grimpe aux murs, lâche prise en pleine lumière, bondit à 2-4 blocs ; œil 1/3 tuée par un joueur, jockey 1/100 (D10g) ; 3,2 b/s ; pas d'effet de naissance en difficile | Effets de naissance (difficile) |
| `minecraft:cave_spider` | 12 PV, poison, petite (passe 1 bloc) ; générateurs des mines | Jorōgumo `JOROGUMO` (`server/src/mobs/kumo.rs`) | différent : 12 PV, 0,7 × 0,5, poison 7 s / 15 s, escalade, bond, butin (D10g) ; pas de galeries de mine, donc pas de naissance | Stèles des galeries de mine |
| `minecraft:creeper` | 20 PV, s 0,25, mèche 30 ticks, démarre à 3 blocs / annule au-delà de 7, rayon 3 (6 si chargé par la foudre), fuit chats et ocelots, s'allume au briquet ; poudre 0-2, disque si tué par un squelette | Lanterne hantée `BOMBYX` (D10m, `server/src/mobs/chochin.rs`) | fait : mèche de 30 ticks (3 blocs pour l'allumer, 7 en vue pour la garder, immobile en brûlant), souffle de Minecraft 3 (6 chargée par la foudre) sans dégâts de blocs sans `mobGriefing`, briquet, chute, fuite du neko, spores 0-2, une rekōdo tuée par une flèche de samouraï squelette (D16g) ; sauf les têtes, le disque et la brume d'effets | Formule d'explosion de Minecraft ; « lanterne foudroyée » (rayon ×2) ; elle fuit le neko |
| `minecraft:slime` | taille 1/2/4, PV = taille², se divise en 2-4 à la mort, chunks à slime (y < 40) et marais la nuit selon la lune ; boules de slime | Nuppeppō `NUPPEPPO` (`server/src/mobs/nuppe.rs`) | conforme : tailles, PV, dégâts, sauts, division, mochi (la boule de slime), chunks à nuppeppō et marais à la lune (D10h) | — |
| `minecraft:witch` | 26 PV, potions lancées (poison, lenteur, faiblesse, dégâts), se soigne, résiste à la magie ; hutte des marais, raids ; foudre → villageois | Yamauba `YAMAUBA` (D10i) | fait : 26 PV, fioles lancées selon la cible, boissons (respiration, feu, soin, rapidité), magie à 15 %, butin, naissance poids 5, foudre → villageois, vagues de raid (D11k) ; sauf la hutte des marais et le soin des siens en raid | **Yamauba** (sorcière des montagnes) et sa hutte |
| `minecraft:enderman` | 40 PV, 7 dégâts, s 0,3, portée 64 ; **neutre sauf si on le regarde** (citrouille protège) ; se téléporte (32 blocs) quand frappé par un projectile, sous la pluie, dans l'eau ; porte des blocs ; perle 0-1 | Yūrei `SHADE` (D1b, D10n, `server/src/mobs/yurei.rs`) | fait : 40 PV, 7, 64 blocs, neutre sauf regard (kabocha sculptée protège), figé quand on le fixe, éclipse de trop près, téléportation vers sa proie, esquive des tirs, eau et pluie, feu, jour, blocs portés, perle 0-1 ; sauf le cri, l'eau éclaboussante et les tama-mushi | Yūrei neutre qu'on ne doit pas regarder dans les yeux (masque nō = protection), 40 PV/7 |
| `minecraft:silverfish` | 8 PV, sort des pierres infestées, réveille ses voisins | Ishi-mushi `ISHI_MUSHI` (D10j) | fait : pierres à ishi-mushi (7), réveil, appel, fusion, filons des Alpes, Mushi-tsuki ; sauf les forteresses et les igloos | **Ishi-mushi** (vers de pierre) des forteresses |
| `minecraft:phantom` | 20 PV, vole, plonge ; naît la nuit au-dessus d'un joueur qui n'a pas dormi depuis 3 jours (72 000 ticks) ; membrane | Makura-gaeshi `MAKURA` (D10k) | fait : vol en cercle, piqué, peur des neko, soleil, voile, venue des nuits blanches ; sauf la taille (toujours 0) | **Makura-gaeshi** (esprit des nuits sans sommeil) ; membrane → réparer la robe de plumes céleste (`shared/src/items.rs:159`) |
| `minecraft:creaking` | 1 PV mais invulnérable, lié à un cœur de grinçant ; ne bouge pas quand on le regarde ; forêt pâle la nuit | Kodama `KODAMA_MOB` (D10o) | fait : naissance du cœur éveillé, figé sous le regard, invulnérable lié, urushi qui suinte aux coups, poussière quand le cœur se brise ou s'endort ; pas de particules entre lui et son cœur | **Jubokko** (arbre vampire) lié à son cœur de bois |
| `minecraft:breeze` | 30 PV, saute et lance des charges de vent ; chambres d'épreuve ; bâton → masse | Kamaitachi `KAMAITACHI` (D10p) | fait : rafales, bonds, glissade, tirs renvoyés, manche de kama ; ne naît que d'une commande (pas de salles d'épreuves), le manche ne fait pas de tetsubō | **Kamaitachi** (belette du vent) |
| `minecraft:sulfur_cube` | cube des grottes soufrées ; avale un bloc et en prend la physique (12 archétypes : rebond, glisse, explosif, chaud…) ; se met en seau, se tond ; PV = 4 × taille | `IO_MOCHI` (D10t, `server/src/mobs/iomochi.rs`) | identique, sauf la famille chaude (pas de bloc de magma) ; naît dans les grottes d'iō (100, par 2 à 4, E3) | **Iō-mochi** : avale un bloc et rebondit, glisse ou s'enflamme comme lui |
| `minecraft:giant` | 100 PV, 50 dégâts, aucune IA, commandes seulement | — | absent | **Daidarabotchi** (géant) — décor de commande |

## 7. Illageois et raids

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:pillager` | 24 PV, arbalète, avant-postes, patrouilles, bannière → présage (raid) | Nobushi `NOBUSHI` (D11h, `server/src/mobs/nobushi.rs`) | différent : PV, cibles, tir au dōkyū (bander, attendre, tirer), chef et hata, butin, bandes et leur marche, fiole de présage du chef, raids (D11k) identiques ; ni avant-poste (E6) | **Nobushi** (bandits à l'arbalète) et leur tour de guet |
| `minecraft:vindicator` | 24 PV, hache (≈13 dégâts), manoirs, raids | Sanzoku `SANZOKU` (D11i, `server/src/mobs/sanzoku.rs`) | différent : PV, cibles, course et coup à la hache, bouclier abattu, butin, raids et portes enfoncées (D11k) identiques ; ni manoir (E6), ni Johnny | **Sanzoku** à la hache des forêts sombres |
| `minecraft:evoker` | 24 PV, mâchoires et vex, totem d'immortalité | Onmyōji `ONMYOJI` (D11i, `server/src/mobs/onmyoji.rs`) | différent : PV, fuite, trois sorts et leurs temps, omamori, butin, raids (D11k) identiques ; ni manoir (E6), pas de geste de sort | **Onmyōji renégat** ; totem → **omamori** de résurrection |
| `minecraft:illusioner` | 32 PV, cécité et doubles ; inutilisé en survie | — | absent | Illusionniste **kitsune-tsuki** (commandes) |
| `minecraft:ravager` | 100 PV, 12 dégâts, charge, rugissement, casse les feuilles/cultures ; raids | Ushi-oni `USHI_ONI` (D11j, `server/src/mobs/ushioni.rs`) | différent : PV, coup, figement, étourdissement au bouclier, rugissement, feuillages, selle, raids et cavaliers (D11k) identiques ; le cavalier ne le mène pas, pas de geste de tête | **Ushi-oni** (bœuf-démon) |
| `minecraft:vex` | 14 PV, 4 dégâts, traverse les murs, meurt en 30-119 s | Shikigami `SHIKIGAMI` (D11i) | identique (sans pose de charge) | **Shikigami** de papier volant |

## 8. Abîme (équivalent du Nether)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:blaze` | 20 PV, 6 dégâts au contact, flotte, salve de 3 petites boules de feu (5 dégâts, enflamment), portée 48, craint l'eau ; forteresses et générateurs ; bâton 0-1 | Wanyūdō `BRAISIER` (`server/src/mobs/wanyudo.rs`, D12d) | identique : 20 PV, 6 au contact, suivi 48, chute lente, écart de hauteur et montée, embrasement 3 s puis 3 boules à 0,3 s et repos 5 s, approche à vue perdue, eau et pluie, boule de neige 3, cristal de braise 0-1 tué par un joueur, forteresses (10, par 2 ou 3) ; sauf le cristal de braise qui tient lieu de bâton, et les générateurs (D12h) | Salve de 3, 20 PV, apparition liée à une forteresse de Yomi |
| `minecraft:ghast` | 10 PV, vole loin, boule de feu **explosive** (puissance 1) renvoyable ; larme | Ōkubi `OKUBI` (`server/src/mobs/okubi.rs`, D12b) | identique : 10 PV, 4 × 4, suivi 100, cible à ±4 de hauteur, flânerie à 16 blocs par élans de 0,1, charge 10/20 et repos 40, boule depuis 4 blocs devant, accélération 0,1 et inertie 0,95, 6 puis explosion 1 (feu selon la règle), renvoi au coup, 1 000 sur l'ōkubi, poudre 0-2 et larme 0-1, naissances 50/50/40 une fois sur vingt ; sauf le renvoi par flèche | **Ōkubi** (énorme tête flottante) qui crache des boules de feu |
| `minecraft:magma_cube` | cube de lave qui se divise, armure = 3 × taille, crème de magma | Yōgan-nuppeppō `YOGAN_NUPPE` (`server/src/mobs/nuppe.rs`, D12c) | identique : tailles 1/2/4, PV taille², armure 3 × taille, coup taille + 2, bonds × 4 plus rares et plus hauts, nage dans la lave, insensible au feu, division, crème de braise 1 fois sur 4 chez les grands, naissances 2/100/3 à toute lumière ; sauf les étincelles | **Yōgan-nuppeppō** |
| `minecraft:piglin` | 16 PV, 5 dégâts ; neutre si on porte de l'or ; **troc** d'un lingot d'or ; colère collective | Inoshishi-bito `INOSHISHI_BITO` (`server/src/mobs/inoshishibito.rs`, D12f) | différent : 16 PV, dokyu ou katana d'or, armure d'or 10 %, 20 % de petits, neutre si l'on porte de l'or, colère 30 s propagée, coffre ouvert et or cassé, troc (6 s, table sur 459), fuite du gaki, du tatari-gami et des onibi, chasse du hoglin, conversion en gaki à 15 s, landes (15 ×4) et bois de higanbana (5 ×3-4) identiques ; seul le lingot l'intéresse, table avec substitutions (quartz, charge de feu, obsidienne pleureuse, brique du Nether, flèche spectrale, pierre noire), ni danse ni monte | **Inoshishi-bito** de Yomi qui troquent contre l'or |
| `minecraft:piglin_brute` | 50 PV, 7 dégâts, gardes des bastions, toujours hostiles | Inoshishi-musha `INOSHISHI_MUSHA` (`server/src/mobs/inoshishibito.rs`, D12f) | différent : 50 PV, hache d'or, toujours hostile, sans troc, conversion en gaki, 20 points identiques ; naît seulement dans les bastions, avec le chunk (D12i) | **Inoshishi-musha**, garde du bastion |
| `minecraft:zombified_piglin` | 20 PV, 5 dégâts, neutre, colère de groupe ; né de la foudre ou d'un portail | Gaki `GAKI` (`server/src/mobs/gaki.rs`, D12a) | différent : 20 PV, armure 2, 5 + tachi d'or, petit 5 %, colère 20-39 s qui ne s'écoule que sans proie, rappel de la bande à portée de suivi (au coup, puis toutes les 4-6 s), pardon des morts, immunité au feu, sans renforts ; landes (100 ×4), bois de higanbana (1, 2-4), forteresse (5 ×4) ; voile du torii (difficulté / 2000), sanglier foudroyé ; butin et 5 points ; seuls les joueurs le fâchent | **Gaki** (esprits affamés) en hordes |
| `minecraft:hoglin` | 40 PV, 6 dégâts, élevable (champignon carmin), craint les champignons tordus | Yama-inoshishi `YAMA_INOSHISHI` (`server/src/mobs/inoshishi.rs`, D12e) | différent : 40 PV, coup 3-8 et projection, cadence 2 s, entraide, petit qui fuit, 20 % de petits, conversion à 15 s, butin, bois de higanbana (9, par 3-4) identiques ; chassé par les inoshishi-bito, riposte ; ne fuit que le voile des portails, élevé au lycoris rouge | **Yama-inoshishi** géant |
| `minecraft:zoglin` | hoglin zombifié hors du Nether, attaque tout | Tatari-gami `TATARIGAMI` (`server/src/mobs/inoshishi.rs`, D12e) | identique : né du yama-inoshishi hors de Yomi, 40 PV, coup 3-8 et projection, attaque toute créature vue à 16 blocs sauf les siens et la lanterne, mort-vivant, chair 1-3 ; sauf la nausée de la conversion | **Tatari-gami** (sanglier maudit) |
| `minecraft:wither_skeleton` | 20 PV, épée de pierre, effet wither, crâne 2,5 % ; forteresses | Gashadokuro `GASHADOKURO` (`server/src/mobs/gashadokuro.rs`, D12d) | différent : 20 PV, 0,7 × 2,4, katana de pierre sans armure, 8 de coup, poursuite × 1,2, flétrissement 10 s, insensible au feu, fuit l'okami, charbon et os, forteresses (8, par 5) identiques ; crâne 2,5 % + 1 %/Butin (D13f), qui divise sa vue par deux ; les inoshishi-bito s'en prennent à lui, mais lui ne les cherche pas encore | **Gashadokuro** (squelette noir géant) ; crâne → invocation d'Orochi |

## 9. Zénith (équivalent de l'End)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:endermite` | 8 PV, peut sortir d'une perle lancée, l'enderman le hait | Tama-mushi `TAMA_MUSHI` (`server/src/mobs/tamamushi.rs`, D13a) | identique : 8 PV, 2 de morsure, 0,25, 0,4 × 0,3, arthropode, 5 % par perle à la place du lanceur (pas en paisible), 2400 ticks de vie, chassée par le yūrei à 64 blocs, 3 XP, imitée par le mejiro | **Tama-mushi** née d'une perle d'esprit |
| `minecraft:shulker` | 30 PV, caché dans sa coquille (armure 20), balle de lévitation ; cités ; coquille → boîte | D13d | fait (posée au sol seulement, pas aux murs ni au plafond ; boîte de collision fixe ; Roblox : couvercle fermé) | **Sazae-oni** (`SAZAE_ONI`) ; coquille → coffret **jūbako** portatif (D13e, fait) |

## 10. Boss

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:ender_dragon` | 200 PV ; phases : tourne, mitraille (boule de feu à nuage acide), se pose sur le portail (souffle), charge ; soin +1 PV / 10 ticks par le cristal le plus proche ; 12 000 XP la première fois, œuf, portail de sortie, passerelles | Ryūjin `WYRM` (`server/src/mobs/ryujin.rs`, arène `shared/src/ryujin.rs`) | **identique** (D13b) : dix phases (tourne sur douze points, mitraille, approche, se pose, guette, rugit, souffle, décolle, charge, meurt en s'élevant), soin par le cristal le plus proche à 32, −10 PV au bris, morsure tête/ailes, casse les blocs, 12 000 puis 500 XP, autel et porte suivante ; rappel par quatre cristaux et tama du Ryūjin (D13c) ; différences : pas de rayon visible, dégâts pleins partout | — |
| `minecraft:wither` | 300 PV, armure 4, 3 têtes, crânes explosifs (bleus = plus forts), bouclier sous 50 %, détruit les blocs ; invoqué (4 sable des âmes + 3 crânes) ; étoile du Nether → balise | `OROCHI` (`server/src/mobs/orochi.rs`, D13g) | fait (les têtes de côté ne se tournent pas vers leurs proies dans le modèle ; le flétrissement des crânes ne touche que les joueurs ; seul un tué de plein fouet fait pousser le kuro-higanbana ; pas de terre des âmes, absente) | **Orochi** à trois têtes, invoqué avec trois crânes de gashadokuro ; étoile → **phare tōrō** |
| `minecraft:warden` | 500 PV, 30 dégâts, aveugle, colère par vibrations (paliers 40/80, max 150), attaque sonique, s'enterre après 60 s sans bruit ; invoqué par 4 avertissements de hurleur | Kuraoni `mk::KURAONI` 113 (D13j, `server/src/mobs/kuraoni.rs`) : sort de terre, entend à 16 blocs, flaire, colère 0-150 (35 le bruit, 10 le projectile, 100 le coup), rugit à 80, coup de 30 qui abat le bouclier toutes les 18 ticks, cri à travers les murs (15/20 blocs, 10 sans armure), obscurité à 20 blocs, retourne sous terre ; haha-goke et 5 d'expérience | différent : ne s'en prend qu'aux joueurs (pas aux créatures) ; pas de cités ni d'abîmes où il rôde (D15) ; pas de paliers d'agitation visibles | **Kuraoni** (oni des profondeurs, sans yeux) réveillé par les cloches de mousse sonore |

## 11. PNJ et golems

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:villager` | 20 PV ; 13 métiers + chômeur + idiot, liés à un **bloc métier** ; 5 niveaux (XP), réapprovisionnement 2×/jour, prix selon réputation (ragots) et demande ; emploi du temps (travail 2 000, rendez-vous 9 000, repos 12 000) ; dort au lit ; se reproduit (nourriture + lits) ; invoque un golem de fer quand il a peur ; foudre → sorcière ; zombie → villageois zombie | Villageois `VILLAGER` (D11a : `shared/src/trade.rs`, `server/src/village.rs`) | différent : 20 PV ; les 13 métiers liés à leur poste (l'ezushi sans table avant D14), mushoku et bonkura, prise de poste à 48 blocs et perte du métier, 5 niveaux, tables d'offres (sans les articles absents), usages, réassort deux fois par jour, demande, travail de 2 000 à 9 000, ragots (cinq sortes, poids, plafonds, oubli, redite) et réputation sur les prix, emploi du temps (travail, rassemblement au bonshō, repos), futon pris à 48 blocs, sommeil, huit cases, nourriture et reproduction (futon libre), partage de la nourriture, paysan (récolte, replant, engrais, composteur, pain) identiques ; appel du Niō (5 villageois reposés, 3 en panique) identique ; pas encore de Héros (D11k), ni des sept allures | Métiers liés à des blocs (four à charbon, métier à tisser…), niveaux, emploi du temps au futon |
| `minecraft:wandering_trader` | 20 PV, apparaît près du joueur avec 2 lamas, offres rares, part après 40-60 min | Gyōshōnin `GYOSHONIN` (D11g, `server/src/mobs/gyoshonin.rs`) | différent : apparition (compteur, chances, bonshō, essais), séjour, neuf offres en trois réserves, invisibilité la nuit et lait le jour, fuite et retour, proie des oni identiques ; quelques articles absents (fiole d'eau, glaces compacte et bleue, podzol, étiquette, coraux) ; ne fuit que les oni | **Gyōshōnin** (colporteur) avec deux kamoshika |
| `minecraft:iron_golem` | 100 PV, 15 dégâts (7,5-21,5), recul nul ; défend le village ; fabriqué (4 blocs de fer + citrouille) ; offre un coquelicot ; fer 3-5 | Niō `NIO` (D11e, `server/src/mobs/nio.rs`) | différent : PV, taille, recul, chutes, cibles (monstres sauf bombyx, riposte, joueurs détestés), coup et envol, laisse de 24 blocs, fleur tendue, fissures, réparation au lingot, butin, fabrication en T, Niō du village, appel par les villageois, proie des oni identiques ; les squelettes et araignées ne le visent pas, il ne lève pas les bras ; Roblox sans fissures ni fleur | **Niō** de fer (gardien de temple) |
| `minecraft:snow_golem` | 4 PV, boules de neige, laisse de la neige, fond au chaud ; citrouille + 2 neige | Yuki-daruma `YUKI_DARUMA` (D11f, `server/src/mobs/yukidaruma.rs`) | différent : PV, taille, cible et lancers, arrêt et approche, traînée de neige, fonte (chaleur, eau, pluie), cisailles, butin, fabrication identiques ; seul l'oni riposte, pas de tonte au lanceur ; Roblox toujours coiffé | **Yuki-daruma** lanceur de boules de neige |
| `minecraft:copper_golem` | 12 PV, trie les objets d'un coffre de cuivre vers des coffres, s'oxyde puis se fige en statue ; ciré, gratté | Karakuri `KARAKURI` (D4g, `shared/src/mobs.rs`, IA `server/src/mobs/karakuri.rs`) | différent : naissance, transport (16 objets, 32 × 8 blocs, mémoire, attente, 60 ticks), patine, statue, cire, hache, foudre, butin et objet lancé identiques ; n'ouvre pas les portes, pas de fleur sur l'antenne, pas d'éveil par lanceur ; Roblox : modèle neuf seulement | **Karakuri** de cuivre (automate trieur) qui se patine |

## 12. Projectiles

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:arrow` | gravité 0,05/tick² (20 b/s²), 3 b/tick à pleine tension (60 b/s), dégâts ∝ vitesse, critique, reste plantée et se ramasse, flèches à effet | Flèche, projectile 0 (`server/src/mobs.rs:51`, tir `server/src/combat.rs:40`) | différent : gravité 20 b/s² identique ; 42 b/s (`combat.rs:9`) ; dégâts 2-9 fixés par la tension ; perdue si elle touche une chair, retombe en objet sinon (pas d'entité plantée) ; pas de flèches à effet | Flèches à effet (poison de fugu, lenteur) |
| `minecraft:spectral_arrow` | fait luire la cible 10 s | — | absent | Flèche-luciole (**hotaru-ya**) |
| `minecraft:trident` | 8 dégâts lancé, loyauté / impulsion / canalisation | Lance **yari**, projectile 2 (`server/src/combat.rs:42`) | différent : 8 dégâts identiques, toujours récupérée, 26 b/s ; enchantements de lance non vérifiés ici (domaine enchantements) | — (garder yari ; ajouter loyauté) |
| `minecraft:snowball` | 0 dégât (3 aux blaze), recul ; golem de neige | — | absent | **Yukidama** |
| `minecraft:egg` | lancé : 1/8 poussin (1/32 : 4) | — (l'œuf existe en objet) | absent | Œuf de grue lancé, 1/8 grue-bébé |
| `minecraft:ender_pearl` | lancée : téléporte, 5 dégâts au lanceur, 5 % endermite | Perle d'esprit lancée (projectile 8, `server/src/combat.rs`, `server/src/mobs.rs`) | identique : 1,5 bloc par tick, une seconde entre deux lancers, téléporte, 5 dégâts de chute, 5 % de tama-mushi (D13a) | Lancer la **perle d'esprit** : saut d'âme |
| `minecraft:eye_of_ender` | vole vers le fort le plus proche, se brise 20 % | — (le portail du Zénith se fabrique directement, `shared/src/craft.rs:177-182`) | absent | **Œil de kitsune** guidant vers le sanctuaire du portail |
| `minecraft:experience_bottle` | 3-11 XP en éclatant | — | absent | Fiole de saké d'expérience |
| `minecraft:splash_potion` | effet de zone à l'impact | — | absent | Fiole jetable de **yakuyu** |
| `minecraft:lingering_potion` | laisse un nuage d'effet | — | absent | Fiole à brume persistante |
| `minecraft:fireball` | boule de feu du ghast, explosion puissance 1, renvoyable | Boule de l'ōkubi (projectile 13, D12b) | identique (sauf le renvoi par flèche) | Boule de feu de l'Ōkubi, renvoyable au katana |
| `minecraft:small_fireball` | blaze/distributeur : 5 dégâts, enflamme | Petite boule du wanyūdō, projectile 1 (`server/src/mobs/wanyudo.rs`, D12d) | identique pour le wanyūdō : 0,1 b/tick accélérée (0,1, inertie 0,95), 5 dégâts, feu 5 s à la cible (pas aux insensibles), feu au bloc selon `mobGriefing` ; le distributeur ne la lance pas encore | Mettre le feu (cible 5 s, bloc touché) |
| `minecraft:dragon_fireball` | nuage acide 6 dégâts/s au sol | Boule de souffle du Ryūjin, projectile 14 (`server/src/mobs.rs`) | **identique** (D13b) : accélère sans pesanteur, brume de Mal fort de 3 blocs qui s'étale en 30 s | — |
| `minecraft:wither_skull` | explosion, effet wither ; crânes bleus | genres 16 et 17 (D13g) | fait | Crâne maudit d'Orochi |
| `minecraft:shulker_bullet` | à tête chercheuse, lévitation 10 s | D13d | fait (une flèche ne la détruit pas ; touchant une créature, elle ne la fait pas léviter) | Perle volante du sazae-oni (genre 15) |
| `minecraft:llama_spit` | 1 dégât | — | absent | Crachat du yak |
| `minecraft:wind_charge` | lancé par le joueur : rafale, grand saut | Kazedama `KAZEDAMA` (D10p) | fait : rayon 1,2, recul × 1,22, portes et leviers, chute comptée sous la rafale, lanceur | **Kaze-dama** (boule de vent) |
| `minecraft:breeze_wind_charge` | rafale du breeze | Rafale du kamaitachi (projectile 12, D10p) | fait : rayon 3, recul × 0,6, un point de dégât | Rafale du kamaitachi |
| `minecraft:firework_rocket` | feu d'artifice : propulsion d'élytres, arbalète, explosion colorée | Fusée hanabi (`server/src/hanabi.rs`, D13n) : vol, éclat, dégâts, poussée de la robe, lanceur, dokyu (D13o) | identique | Fusée **hanabi** (renommer le bloc explosif « tonneau de poudre » pour éviter la confusion) |
| `minecraft:fishing_bobber` | flotteur : attente 5-30 s (100-600 ticks), accroche les créatures, ramène des objets | Ligne de pêche (`server/src/farm.rs:7`, `:183`) | différent : attente 5-30 s identique, fenêtre de 2 s ; **aucune entité** (une case d'eau visée), n'accroche ni créature ni objet ; butin propre (`farm.rs:19`) | Flotteur **uki** visible qui accroche les créatures |
| `minecraft:evoker_fangs` | mâchoires sortant du sol, 6 dégâts | Kiba `KIBA` (D11i) | identique (les mâchoires ne s'ouvrent pas) | Mâchoires de shikigami |

Propre à Epicube : le **kunai** lancé (projectile 3, 4 dégâts, récupéré une fois sur deux,
`server/src/combat.rs:47`, `server/src/mobs.rs:648`) n'a pas d'équivalent Minecraft.

## 13. Véhicules

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:oak_boat`, `spruce_boat`, `birch_boat`, `jungle_boat`, `acacia_boat`, `dark_oak_boat`, `mangrove_boat`, `cherry_boat`, `pale_oak_boat`, `poplar_boat` (10) | 2 passagers, embarque les créatures, glisse vite sur la glace (≈40 b/s sur glace bleue), casse en chutant | Fune `BOAT` (`server/src/bateau.rs`) | fait : flottaison, freins, conduite, deux places, créatures embarquées, usure (lot D3a) ; une fune par essence, les dix bois, que son état montre et que la casse rend (lot D6e) | Fune de hinoki, de sugi, de shirakaba, de kusu, de matsu, de keyaki, de hirugi, de sakura, de yanagi, de kaede |
| `minecraft:*_chest_boat` (10 : mêmes essences) | 1 passager + coffre de 27 cases | Fune à malle `CHEST_BOAT` (`shared/src/mobs.rs`, `server/src/wagons.rs`) | fait : une place à 0,15 en avant, malle de 27 cases, `Maj` + clic droit pour l'ouvrir, contenu répandu à la casse ; une fune à malle par essence (lot D6e) | Fune à malle de chaque essence |
| `minecraft:bamboo_raft`, `bamboo_chest_raft` | radeau de bambou (même rôle) | — | absent (×2) | **Ikada** de bambou |
| `minecraft:minecart` | rails, 8 b/s max (0,4 b/tick), boost des rails alimentés, embarque les créatures, poussé par les entités, pente | Chariot daihachi `CART` (`shared/src/mobs.rs`, `server/src/rails.rs`) | différent : **8 b/s max, freins naturels (×0,997 monté, ×0,96 vide), déraillement et chute hors des rails identiques** ; ramasse les créatures ; accélère de 8 b/s² sur rail alimenté, freine à 12 b/s² sur rail éteint ; pas poussé par les créatures ni par les autres chariots, pas de frein dans l'eau | Poussées entre chariots, frein dans l'eau |
| `minecraft:chest_minecart` | coffre roulant 27 cases | Daihachi à malle `CHEST_CART` (`server/src/wagons.rs`) | fait : 27 cases, frein selon le remplissage, entonnoirs, comparateur sur rail détecteur | — |
| `minecraft:furnace_minecart` | locomotive à charbon | **Kikansha** `FURNACE_CART` (`server/src/wagons.rs`) | fait : 3 600 ticks par charbon (32 000 au plus), poussée opposée au joueur, 4 b/s, fumée | — |
| `minecraft:hopper_minecart` | aspire les objets, bloqué par rail activateur | Daihachi-entonnoir `HOPPER_CART` (`server/src/wagons.rs`) | fait : 5 cases, un objet par tick, zone de ramassage de Minecraft, rail d'éveil | — |
| `minecraft:tnt_minecart` | explose (rail activateur, chute, feu) | Daihachi à poudre `TNT_CART` (`server/src/wagons.rs`) | fait : mèche de 80 ticks, choc à 0,1 b/tick, chute de 3 blocs, feu, lave, explosion, casse en mouvement ; puissance selon la vitesse ; rails épargnés | — |
| `minecraft:spawner_minecart` | générateur roulant (commandes seulement) | — | absent | Stèle maudite roulante (commande) |
| `minecraft:command_block_minecart` | bloc de commande roulant | — | absent | Technique, sans thème |

## 14. Décorations-entités

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:item_frame` | montre un objet, rotation 8 positions → signal du comparateur, carte | D16d : `tokonoma::TOKONOMA` | fait (un bloc et non une entité) | **Tokonoma** murale (niche de présentation) |
| `minecraft:glow_item_frame` | idem, lumineux (encre luisante) | D16d : `tokonoma::HOTARU` | fait (un bloc et non une entité) | Tokonoma à encre de hotaru-ika |
| `minecraft:painting` | 50+ motifs de tailles 1×1 à 4×4 | D16e : `kakejiku::KAKEJIKU` | fait (des blocs ; 51 peintures originales) | **Kakejiku** (rouleaux suspendus) et estampes ukiyo-e originales |
| `minecraft:armor_stand` | porte une armure complète, poses, petit/bras via commandes | Yoroi-kake `mobs::YOROI_KAKE` (D16l : `shared/src/yoroikake.rs`, `server/src/mobs/yoroikake.rs`) | différent : 20 PV, 0,5 × 1,975, posé face à qui le pose, armure posée et reprise selon la hauteur du clic, deux coups en cinq ticks, créatif d'un coup, flèche, explosion et feu comme Minecraft ; ni bras, ni poses, ni petite taille (pas de commandes pour les régler), pas de tressaillement visible | **Yoroi-kake** (présentoir d'armure de samouraï) |
| `minecraft:leash_knot` | nœud de laisse sur une clôture ; laisse (10 blocs) | — | absent | Nœud de **shimenawa** ; laisse de corde de paille |
| `minecraft:mannequin` | personnage figé à apparence de joueur (commandes, cartes) | — | absent | **Wara-ningyō** (poupée de paille) configurable |
| `minecraft:cushion` | coussin posé sur un bloc, 16 couleurs, s'asseoir | — | absent | **Zabuton** coloré (s'asseoir sur le tatami) |

## 15. Objets-entités et entités techniques

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:item` | objet au sol : disparaît en 6 000 ticks (5 min), délai de ramassage 10 ticks (40 si jeté), **fusionne** avec les piles voisines, brûle dans lave/feu, détruit par cactus et explosions, aspiré par les entonnoirs | Objet au sol (`server/src/lib.rs:1793`, `:1831`) | différent : 5 min et 0,5 s identiques (1,5 s si jeté, `lib.rs:1828`) ; **pas de fusion**, ne brûle pas, rayon de ramassage 1,5 bloc autour du centre du joueur | Fusion des piles et destruction par lave/feu/explosion |
| `minecraft:experience_orb` | orbes qui volent vers le joueur, fusionnent, réparent par Raccommodage | Don direct au tueur (`server/src/lib.rs:1659`, `server/src/mobs.rs:508`) | différent : quantités 5 (hostile) et 1-3 (animal) identiques, mais **aucune orbe** : rien au sol, rien pour les autres joueurs ni pour les blocs (fours, minerais) | Petites **perles d'âme** qui roulent vers le joueur |
| `minecraft:tnt` | entité amorcée : mèche 80 ticks (4 s), tombe et se fait pousser, puissance 4 | Bloc « Feux d'artifice » amorcé (`server/src/sim.rs:25`, `:32`) | différent : puissance 4 et mèche 4 s par le signal (`server/src/signal.rs:521`) identiques ; **2,5 s** au briquet (`server/src/lib.rs:2311`) ; reste un bloc immobile (ni chute ni poussée) ; formule de dégâts plus faible (voir creeper) | Entité « tonneau de poudre » qui tombe et se fait pousser, mèche 4 s partout |
| `minecraft:falling_block` | sable/gravier/enclume deviennent une entité qui tombe (gravité), dégâts d'enclume, casse sur les torches | Chute par mise à jour de bloc (`server/src/sim.rs:69`) | différent : le bloc descend d'une case par mise à jour, **sans entité** ni vitesse ; pas d'enclume ni de dégâts | Entité de chute (sable, gravier, enclume **kanatoko**) |
| `minecraft:end_crystal` | entité sur pilier, soigne le dragon, **explose (puissance 6)** quand on la frappe ; replaçable pour ressusciter le dragon | Cristal reiseki `REISEKI` (`server/src/mobs/ryujin.rs`) | **identique** (D13b) : entité de 1 PV, explose (6), soigne le Ryūjin, cage sur deux aiguilles, feu sur son socle ; rappel du Ryūjin (D13c) ; différence : pas de rayon visible | — |
| `minecraft:lightning_bolt` | foudre d'orage : 5 dégâts, feu, transforme cochon/villageois/creeper/mooshroom, piège à chevaux squelettes, paratonnerre | — (pas d'orage côté serveur trouvé) | absent | **Kaminari** de Raijin |
| `minecraft:area_effect_cloud` | nuage d'effet (potion persistante, souffle du dragon) | — | absent | Brume d'effet |
| `minecraft:ominous_item_spawner` | fait tomber des objets lors des épreuves sinistres | — | absent | Avec les chambres d'épreuve (domaine structures) |
| `minecraft:marker` | point invisible pour commandes/packs | — | absent | Technique, sans thème |
| `minecraft:interaction` | zone cliquable invisible (packs) | — | absent | Technique |
| `minecraft:block_display` | affichage d'un bloc transformé (packs) | — | absent | Technique |
| `minecraft:item_display` | affichage d'un objet transformé | — | absent | Technique |
| `minecraft:text_display` | texte flottant | — | absent | Technique (utile pour les mods d'Epicube) |
| `minecraft:player` | le joueur | présent | hors périmètre | — |

---

## Notes transverses (valables pour toutes les créatures)

- **Apparition** (`server/src/mobs.rs:969-1044`) : tirage fixe 35/25/20/15/5 % sans biome, 12
  monstres par joueur, distance 20-44, lumière « aucune source à moins de 6 blocs ». Minecraft :
  listes pondérées par biome (`data/worldgen/BiomeDefaultFeatures.monsters` : araignée 100,
  zombie 95, villageois zombie 5, squelette 100, creeper 100, slime 100, enderman 10, sorcière 5 ;
  animaux de ferme : mouton 12, cochon 10, poule 10, vache 8, en groupes de 4), plafonds
  70 / 10 / 15 / 5…, distance 24-128. Détails et idées : note 05, §2.8 et §6.5.
- **Stèle maudite** (`server/src/mobs.rs:948`) = générateur de donjon (bloc, pas entité) : 15 %/s,
  4 créatures à 9 blocs ; Minecraft : délai 200-800 ticks, 4 par vague, max 6.
- **Monstres non sauvegardés** (`server/src/mobs.rs:178`) : en Minecraft ils le sont, avec le chunk.
- **Disparition** à 90 blocs fixes ; Minecraft : 128 immédiat, 1/800 par tick au-delà de 32.
- **Butin** codé en dur (`server/src/mobs.rs:78`) ; Minecraft : tables de butin en données
  (`data/minecraft/loot_table/entities/*.json`, 88 fichiers), avec Butin, « tué par un joueur »,
  « en feu » (viande cuite). Les mods d'Epicube ont déjà un butin en données (`mobs.rs:512`).
- **Dégâts selon la difficulté** : Epicube applique la règle de Minecraft (facile = d/2+1,
  difficile ×1,5, `shared/src/rules.rs:53`) — c'est bon.
- **Points incertains** : vitesses en b/s (formule approchée) ; comportement exact du cube de soufre
  et contenu de sa table de butin (vide, probablement rendue par code) ; existence d'un orage
  ailleurs que dans `server/src/` (cherché seulement là).

---

## Ordre de travail proposé

Chaque lot suppose les précédents. Effort : petit (≤ 2 jours), moyen (≤ 1-2 semaines), gros (plus).

| # | Lot | Contenu | Pourquoi d'abord | Effort |
|---|---|---|---|---|
| 0 | **Registre d'espèces en données** | Remplacer le `u8` + `match` par une fiche par espèce : PV, vitesse (attribut Minecraft), dégâts, armure, portée de suivi, recul, catégorie (monstre/animal/eau/ambiance), taille, table de butin, appâts, XP ; le même format servira aux mods (`shared/src/mods.rs:376`) | Toutes les créatures suivantes s'ajoutent alors sans toucher au cœur | moyen |
| 1 | **Socle d'IA** | A* borné + navigation sol / eau / vol / murs (araignée) ; ligne de vue, accroupi ×0,8, mémoire 60 ticks ; sélecteur de buts à verrous ; étalement 1 tick sur 2 (note 05 §6.1-6.4) | Sans lui, ni compagnons, ni montures, ni villageois, ni boss crédibles | gros |
| 2 | **Apparition et disparition** | Catégories et plafonds, listes par biome (Surface, Yomi, Takamagahara), règles de lumière, groupes, despawn 128/32, sauvegarde des monstres | Les nouvelles espèces ont besoin d'un biome où naître | moyen |
| 3 | **Remise à niveau des 13 existants** | Vitesses (≈2,7 b/s pour le squelette, 3,9 pour l'araignée…), squelette (cadence, tir latéral), lanterne (hystérésis 3/7, formule d'explosion), yūrei = enderman (neutre, regard, 40 PV/7, eau), wanyūdō = blaze (20 PV, salve de 3, feu), soleil = feu 8 s, ponte 300-600 s, élevage 1 200 s / 300 s + recherche de partenaire, butin rare, Ryūjin (perchoir, souffle, XP 12 000), villageois (voir lot 9) | Rapide, corrige l'existant avant d'agrandir | petit → moyen |
| 4 | **Entités-objets et projectiles génériques** | Orbes d'XP, objets qui fusionnent/brûlent, TNT et bloc qui tombe en entités, projectiles lançables (boule de neige, œuf, perle d'esprit, fiole d'XP, potions jetables + nuage d'effet), flotteur de pêche, feu des boules de feu | Pré-requis de la sorcière, du golem de neige, des ghasts, des pêches et de la progression vers le Zénith (perle + œil) | moyen |
| 5 | **Passagers et véhicules** | Système de monture générique (le chariot le fait déjà en partie), bateaux (22), selle, wagonnets dérivés (coffre, entonnoir, locomotive, poudre) | Débloque montures et transport sur l'eau | moyen |
| 6 | **Apprivoisement et montures vivantes** | Propriétaire, « suivre / s'asseoir / se téléporter à 12 blocs », défense ; chien-loup, neko, yamaneko, mejiro, kitsune, kodama ; uma, roba, rabā, yak, kirin, sanglier monté | Dépend des lots 1 et 5 | moyen |
| 7 | **Faune passive et aquatique** | Usagi, kamoshika, umigame, mitsubachi (+ ruche), baku, senzankō, panda, higuma, gama/têtard, kōmori, koke-shika ; poissons, ika, hotaru-ika, iruka, ōsanshōuo, ōmugai | Peuple le monde ; chaque espèce est petite une fois le lot 0 fait | gros (beaucoup d'espèces) |
| 8 | **Monstres de Surface et variantes** | Suna-oni, tsukimono, funayūrei, yuki-samurai, samouraïs des marais et des dunes, jorōgumo, nuppeppō, yamauba, ishi-mushi, makura-gaeshi, jubokko, kamaitachi, mochi soufré, shachihoko (×2) | Dépend des lots 1, 2, 4 | gros |
| 9 | **Villages vivants et raids** | Métiers liés à des blocs, niveaux, réapprovisionnement, emploi du temps, reproduction ; Niō de fer, yuki-daruma, karakuri ; colporteur ; nobushi, sanzoku, onmyōji renégat + shikigami, ushi-oni ; patrouilles et raids | Dépend des lots 1, 4, 6 | gros |
| 10 | **Abîme (Yomi)** | Forteresse et bastion comme lieux d'apparition ; ōkubi, yōgan-nuppeppō, inoshishi-bito (troc), garde, gaki, yama-inoshishi, tatari-gami, gashadokuro, yōgan-gani | Dépend des lots 2, 4, 5 | gros |
| 11 | **Zénith et boss** | Cristaux-entités explosifs, tama-mushi, sazae-oni + jūbako ; Orochi (invocation, crânes) ; Kuraoni (vibrations, colère, hurleurs) | Fin de partie ; dépend de tout le reste | gros |
| 12 | **Décorations-entités** | Tokonoma (×2), kakejiku, yoroi-kake, shimenawa + laisse, wara-ningyō, zabuton | Indépendant après le lot 0 ; peut se faire en parallèle | moyen |
| 13 | **Divers et technique** | Foudre (Raijin) et ses transformations, fusée hanabi (propulsion de la robe de plumes céleste), marqueur/interaction/affichages pour les mods, daidarabotchi, illusionniste | Finitions | petit → moyen |
