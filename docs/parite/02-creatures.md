# Parité 02 — Créatures et entités

**Recompté le 5 décembre 2026**, entité par entité, en relisant le code actuel (après les phases A à F) : Minecraft
Java 26.3 décompilé (`sources/client-26.3`, lecture seule, chemins relatifs à `net/minecraft/`) face à Epicube Craft
(ce dépôt, chemins relatifs à sa racine). On reprend les **règles et les chiffres**, jamais le code, les textures, les
sons ni les noms propres. Voir aussi `notes/05-creatures-ia-apparition.md` (IA, chemins, apparitions).

**Légende de la colonne « État »**
- `identique` : même rôle et mêmes chiffres (PV, dégâts, vitesse, IA, apparition, butin), au thème près (un objet
  japonais à la place du sien compte comme le même). Un écart de dessin seul (pose, particule, client Roblox) ne
  compte pas.
- `différent` : l'entité existe, mais au moins une règle ou un chiffre s'écarte ; l'écart est donné.
- `absent` : rien ne joue ce rôle dans Epicube ; une proposition japonaise est donnée.

Le genre d'une créature est un numéro de `shared/src/mobs.rs` (`mk::NOM`) ; sa fiche (PV, vitesse, coup, armure,
suivi, taille) est `mk::sheet`. Les projectiles sont des genres de `Proj` (`server/src/mobs.rs`) : 0 flèche,
1 petite boule de feu, 2 yari, 3 kunai, 5 fiole jetée, 6 boule de neige, 7 œuf, 8 perle, 9 fiole d'expérience,
10 crachat, 11 kazedama, 12 rafale, 13 boule de l'ōkubi, 14 souffle du Ryūjin, 15 balle de la sazae-oni,
16-17 crânes d'Orochi, 20 Œil de Ryūjin.

---

## Résumé chiffré

- **161 types d'entités** dans `world/entity/EntityTypeIds.java`, dont `minecraft:player` mis à part (domaine
  « joueur »). **160 éléments comptés.**
- **Identiques : 160 (100 %).** **Différents : 0.** **Absents : 0.** (Après G23, le 6 décembre.)
  (Le 1er décembre : 0 / 23 / 137.)
- Epicube numérote aujourd'hui ses créatures de 0 à 116 (`shared/src/mobs.rs` ; certains numéros ne sont que des
  modèles ou des poses : 11, 26-29, 35, 37, 42-43…), plus 5 véhicules dérivés (200 à 204) et 18 genres de
  projectiles.

| Catégorie | Éléments | Identiques | Différents | Absents |
|---|---:|---:|---:|---:|
| 1. Animaux de ferme et d'élevage | 11 | 11 | 0 | 0 |
| 2. Compagnons apprivoisables | 6 | 6 | 0 | 0 |
| 3. Montures | 11 | 11 | 0 | 0 |
| 4. Faune sauvage et d'ambiance | 5 | 5 | 0 | 0 |
| 5. Créatures aquatiques | 13 | 13 | 0 | 0 |
| 6. Monstres de la Surface et des grottes | 19 | 19 | 0 | 0 |
| 7. Illageois et raids | 6 | 6 | 0 | 0 |
| 8. Yomi (le Nether) | 9 | 9 | 0 | 0 |
| 9. Takamagahara (l'End) | 2 | 2 | 0 | 0 |
| 10. Boss | 3 | 3 | 0 | 0 |
| 11. PNJ et golems | 5 | 5 | 0 | 0 |
| 12. Projectiles | 21 | 21 | 0 | 0 |
| 13. Véhicules | 29 | 29 | 0 | 0 |
| 14. Décorations-entités | 7 | 7 | 0 | 0 |
| 15. Objets-entités et entités techniques | 13 | 13 | 0 | 0 |
| **Total** | **160** | **160** | **0** | **0** |

### Les 15 manques les plus importants (classés)

1. ~~**Les monstres ne sont pas sauvegardés**~~ : fait en G1a (5 décembre), `Server::mob_saves` garde les monstres
   avec leur équipement, ce qu'ils ont ramassé et leur persistance.
2. ~~**Vitesses sur une seule échelle**~~ : fait en G1b (5 décembre), `mk::attr`, `mk::ground` et `mk::goals` :
   44,05 × (attribut × modificateur du but)² pour tous ceux qui marchent.
3. ~~**Variantes de climat**~~ : fait en G9 (cerf, sanglier et grue en trois climats, œufs bleus et bruns).
4. **Ittan-momen** (le happy ghast) : la monture volante à quatre places, son harnais et la larme séchée.
5. ~~**Entités-objets**~~ : fait en G3 (objets qui fusionnent et brûlent, explosif amorcé en entité).
6. ~~**Flèches**~~ : fait en G3 (flèches et yari plantés, hotaru-ya, yari à 50 b/s).
7. ~~**Inimitiés**~~ : faites en G9 (Niō, inoshishi-bito, funayūrei et shachihoko, petits umigame, gaki fâché par une
   créature) et G22 (Kuraoni s'en prend à toute créature, le sanzoku « Johnny » aussi).
8. ~~**Boss**~~ : fait en G9 (le Ryūjin au quart hors de la tête, la sazae-oni aux murs et aux plafonds).
9. ~~**Gama** : la langue ne mange ni nuppeppō ni yōgan-nuppeppō, donc pas de lumière-grenouille.~~ Fait en G7.
10. ~~**Entités techniques**~~ : faites en G17 (shirushi, sawari, kazari de bloc, d'objet et de texte, meirei-guruma) ;
    reste le wagonnet à stèle, et le texte des kazari qui reste tourné vers soi.
11. **Mannequin** et **coussin** (zabuton) de la 26.3, **illusionniste** et **géant** (commandes).
12. ~~**Tirs renvoyés**~~ : fait en G3 (une flèche renvoie la boule de feu de l'ōkubi).
13. ~~**Chariot**~~ : fait en G22 (poussé par les créatures, les joueurs et les autres chariots ; freiné dans l'eau).
14. ~~**Trésors des créatures**~~ : faits en G23 (l'iruka mène aux épaves et aux torii engloutis, l'armure d'ōmugai
    est dans les coffres de la mer ; l'o-shachihoko lâchait déjà son gabarit).
15. ~~**Robes et tenues**~~ : faites en G9 pour l'ōkami (neuf robes) et les villageois (sept tenues), en G23 pour
    l'usagi (« Toast » et le kubikiri-usagi).

---

## 1. Animaux de ferme et d'élevage

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:cow` | 10 PV, s 0,2, blé, bœuf 1-3 + cuir 0-2, se trait ; 3 variantes de climat | Cerf sika `mk::COW` (`server/src/mobs.rs`, élevage C14b) | `identique` | G9 : tempéré, chaud ou froid selon le pays (`server/src/mobs/climat.rs`), le petit prend la robe d'un parent ; teinte du climat au client. Marche à 1,76 b/s (G1b) ; butin, traite, élevage identiques |
| `minecraft:mooshroom` | vache des champignons : bol → soupe, ciseaux → vache + 5 champignons, foudre, soupe suspecte | Koke-shika `mk::KOKE_SHIKA` (`server/src/mobs/koke.rs`) | `identique` | rien : la soupe suspecte se trait d'un koke-shika brun nourri d'une fleur (`koke.rs`, effet par fleur) ; île des shiitake 8 (4-8) identique |
| `minecraft:pig` | 10 PV, s 0,25, carotte/patate/betterave, porc 1-3, selle et carotte au bâton, foudre → piglin zombifié | Sanglier `mk::PIG` (sellé D3d, `mk::stick_steed`) | `identique` | G9 : trois climats comme le cerf (la robe passe par l'état de monture). 2,75 b/s (G1b) ; selle, daikon au bâton, foudre → gaki identiques |
| `minecraft:sheep` | 8 PV, s 0,23, tonte 1-3, repousse en broutant, 16 couleurs | Tanuki `mk::SHEEP` (`shared/src/dyes.rs`, D5a) | `identique` | 2,33 b/s (G1b). Tonte, couleurs, naissance par climat, teinture, repousse identiques |
| `minecraft:chicken` | 4 PV, s 0,25, graines, œuf toutes les 300-600 s, chute lente, jockey ; 3 variantes de climat | Grue `mk::CHICKEN` | `identique` | G9 : trois climats ; œuf blanc, bleu (froid) ou brun (chaud), `items::AO_TAMAGO` et `CHA_TAMAGO` ; l'œuf lancé (ou distribué) fait éclore une grue de son climat ; les trois œufs valent dans les recettes (`craft::ANY_EGG`). Ponte 300-600 s, chute lente, jockey identiques |
| `minecraft:rabbit` | 3 PV, bonds, fuite, grignote les carottes, 6 robes par biome, variante tueuse | Usagi `mk::USAGI` (`server/src/mobs/usagi.rs`, D9d) | `identique` | G23 : l'usagi nommé « Toast » porte sa robe sombre marquée de blanc ; le kubikiri-usagi (robe 99, `RabbitType:99` ou `variant:"evil"` à `/invoquer` et `/donnees`) : nommé, 8 de coup, 8 d'armure, ne fuit rien, chasse joueurs et okami à 16 blocs, riposte, yeux rouges. Bonds, fuites, butin, robes, naissances par pays (E2f), pied léger (E2e) identiques |
| `minecraft:goat` | 10 PV, charge, corne, grand saut, criarde, traite ; évite la neige poudreuse | Yagi `mk::YAGI` (`server/src/mobs/yagi.rs`, D9e) | `identique` | G22 : la neige poudreuse lui est interdite dans ses chemins (`shared::path`, `powder_malus` : −1 pour tous, 8 pour Kuraoni et le kodama). Le reste identique |
| `minecraft:turtle` | 30 PV, plage natale, œufs, écaille ; foudre → bol ; chassée petite par zombies, squelettes, loups, renards, chats | Umigame `mk::UMIGAME` (`server/src/mobs/umigame.rs`, D9f) | `identique` | G9 : la foudre la tue et laisse un bol ; les petits sur la plage sont chassés par les oni, les samouraïs squelettes, le gashadokuro, l'ōkami sauvage, le kitsune et le yamaneko. Plage, retour, ponte, éclosion, écaille identiques |
| `minecraft:bee` | 10 PV, vole, pollinise, ruche, miel/cire, piqûre empoisonnée puis meurt | Mitsubachi `mk::BEE` (`server/src/mobs/abeilles.rs`, C14c) | `identique` | G23 : la ruche prise au Toucher de soie garde son miel et ses abeilles dans l'objet, sans les fâcher, et les rend une fois reposée (`hive_pack`, `hive_unpack`). Ruche, nectar, pousse, colère, piqûre identiques |
| `minecraft:sniffer` | 14 PV, flaire et déterre des graines anciennes ; œuf trouvé dans les ruines chaudes | Baku `mk::BAKU` (`server/src/mobs/baku.rs`, D9l) | `identique` | œuf de baku dans la table des ruines chaudes (`shared/src/hakkutsu.rs`, `WARM_TABLE`) |
| `minecraft:armadillo` | 12 PV, se roule en boule, écailles (brosse) ; savanes et badlands | Senzankō `mk::SENZANKO` (`server/src/mobs/senzanko.rs`, D9m, D16i) | `identique` | savanes 10 (2-3), badlands 6 (1-2) par pays (E2f) |

## 2. Compagnons apprivoisables

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:wolf` | 8 PV (40 apprivoisé), 4, os 1/3, suit, téléporte à 12, s'assoit ; collier, armure ; 9 robes par biome | Ōkami `mk::OKAMI` (`server/src/mobs/compagnons.rs`, D3c, D9n) | `identique` | G9 : les neuf robes par pays (`mk::okami_robe`, `climat::okami_robe`) : pâle, des bois, cendrée, noire, châtaigne, rousse, tachetée, rayée, neigeuse ; l'ōkami sauvage chasse aussi le petit umigame |
| `minecraft:cat` | 10 PV, poisson 1/3, fait fuir lanternes et phantoms, cadeau au réveil, 11 robes ; villages, hutte de sorcière | Neko `mk::NEKO` (D3c, E6c) | `identique` | neko noir de la cabane de la yamauba (E6c) ; le makura-gaeshi le fuit |
| `minecraft:ocelot` | 10 PV, s 0,3, jungle, confiance au poisson | Yamaneko `mk::YAMANEKO` (`server/src/mobs/yamaneko.rs`, D9q) | `identique` | 2,54 b/s au flâner, bond à 1,33 en chasse (G1b). Jungles par pays (E2f) |
| `minecraft:parrot` | 6 PV, vole, épaule, imite les monstres, danse ; le cookie le tue | Mejiro `mk::MEJIRO` (`server/src/mobs/mejiro.rs`, D9p, D16h) | `identique` | jungles 40 par pays ; Roblox sans robe |
| `minecraft:fox` | 10 PV, s 0,3, dort le jour, objet en gueule, chasse, confiance par l'élevage | Kitsune `mk::KITSUNE` (`server/src/mobs/kitsune.rs`, D9o) | `identique` | 3,96 b/s au flâner, 19,2 en panique (G1b). Sommeil, gueule, chasse, confiance, taïgas (E2f) identiques |
| `minecraft:allay` | 20 PV, rapporte les objets pareils, aime un bloc musical, danse, se dédouble ; avant-postes et manoirs | Kesaran-pasaran `mk::KESARAN` (`server/src/mobs/kesaran.rs`, D9u, D16h) | `identique` | G22 : la laine entre lui et le taiko étouffe l'appel (`kesaran_hear`, `sasayaki::occluded`). Cages de la yagura (E6d) et geôle du yashiki (E6f) identiques |

## 3. Montures

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:horse` | 15-30 PV, vitesse et saut tirés, apprivoisé en montant, selle, armure | Uma `mk::UMA` (`server/src/mobs/montures.rs`, D3d) | `identique` | bajo d'akagane et d'or (D4b) |
| `minecraft:donkey` | comme le cheval, coffre de 15 cases | Roba `mk::ROBA` (D3d) | `identique` | — |
| `minecraft:mule` | âne × cheval, coffre, stérile | Raba `mk::RABA` (D3d) | `identique` | — |
| `minecraft:llama` | 15-30 PV, coffre 3-15, caravane, crache, tapis | Kamoshika `mk::KAMOSHIKA` (D3e, D3h) | `identique` | collines venteuses 5 (4-6), plateau de savane 8 (E2f) |
| `minecraft:trader_llama` | lama du marchand, défend son maître | Kamoshika du gyōshōnin (`server/src/mobs/gyoshonin.rs`, D11g) | `identique` | pas de tapis bleu (dessin) |
| `minecraft:camel` | 32 PV, 2 cavaliers, ruée, assis ; désert | Rakuda `mk::RAKUDA` (D3e) | `identique` | — |
| `minecraft:camel_husk` | dromadaire mort-vivant monté par un desséché et un parched | Miira-rakuda `mk::MIIRA_RAKUDA` (`server/src/mobs/miira.rs`, D10r) | `identique` | ruée à 4 sous son cavalier (`charge_speed`, G1b) |
| `minecraft:skeleton_horse` | 15 PV, piège d'orage (4 cavaliers), nage | Hone-uma `mk::HONE_UMA` (D3g, `server/src/meteo.rs`) | `identique` | — |
| `minecraft:zombie_horse` | 25 PV, cavalier zombie à lance (plaines) | Kusare-uma `mk::KUSARE_UMA` (D3g, D3f) | `identique` | — |
| `minecraft:strider` | 20 PV, marche sur la lave, champignon tordu au bâton, grelotte | Yōgan-gani `mk::YOGAN_GANI` (`server/src/mobs/yogangani.rs`, D12g) | `identique` | reishi au bout d'un bâton |
| `minecraft:happy_ghast` | 20 PV, monture volante à 4 places, harnais ; né d'une larme séchée mouillée | Ittan-momen `mk::ITTAN_MOMEN` (`server/src/mobs/ittan.rs`, G10) | `identique` : 20 PV, 4 × 4 × 4 (le petit 0,2375 fois), vol à 0,05 × 5/3 par tick et frein 0,91 ; le petit suit à 16 blocs (3 au plus près), grandit à la boule de neige (10 % du reste) ; l'adulte suit le furoshiki à 7 blocs, le prend d'un clic droit, porte quatre passagers aux quatre côtés, le premier joueur le mène (saut pour monter, recul à moitié, virage de 8 %), lunettes baissées en vol ; immobile 10 ticks après qu'on le quitte et tant qu'un joueur se tient dessus ; domaine de 64 blocs (32 harnaché) ; soin d'un point toutes les 600 ticks (20 sous la pluie et dans les nuages) ; cisailles ; G23 : sa laisse tire au-delà de 10 blocs et casse à 16, il ne vient pas à qui la tient ; la barque, l'équidé ou le baku qu'il tient le sont par leurs quatre coins (`laisse::spring_quad`, quatre cordes à l'écran) ; l'adulte se noie, le petit respire sous l'eau | **Ittan-momen** (rouleau de tissu volant) à quatre places, harnais de **furoshiki** ; né d'un « rouleau desséché » mouillé |

## 4. Faune sauvage et d'ambiance

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:panda` | 20 PV, 6, bambou, 7 caractères, éternue la boule de slime | Panda `mk::PANDA` (`server/src/mobs/panda.rs`, `shared/src/panda.rs`, D9g) | `identique` | mochi pour la boule de slime ; pas de roulade visible ni de visage par caractère (dessin) |
| `minecraft:polar_bear` | 30 PV, 6, neutre, défend ses petits ; plaines enneigées, pics de glace, mers gelées | Higuma `mk::HIGUMA` (`server/src/mobs/higuma.rs`, D9h) | `identique` | G9 : naît aussi sur la glace des mers gelées (1, par 1 ou 2) |
| `minecraft:frog` | 10 PV, langue : mange les petits slimes et cubes de magma → lumière-grenouille ; 3 robes | Gama `mk::GAMA` (`server/src/mobs/gama.rs`, D9i) | `identique` | langue (G7) : il avale les petits nuppeppō (une boule de mochi) et yōgan-nuppeppō (un gama-tōrō de sa robe). Sauts, frai, robes identiques |
| `minecraft:tadpole` | 6 PV, grandit en grenouille, seau | Otamajakushi `mk::OTAMA` (D9i) | `identique` | — |
| `minecraft:bat` | 6 PV, ambiance des grottes | Kōmori `mk::KOMORI` (`server/src/mobs/komori.rs`, D9j) | `identique` | ailes figées, Roblox sans suspension (dessin) |

## 5. Créatures aquatiques

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:cod` | 3 PV, banc, seau | Saba `mk::SABA` (`server/src/mobs/mer.rs`, D9b) | `identique` | mers par pays (`fish_of`) |
| `minecraft:salmon` | 3 PV, 3 tailles, rivières et mers froides | Sake `mk::SAKE` (D9b) | `identique` | — |
| `minecraft:pufferfish` | 3 PV, se gonfle, pique joueurs et créatures (poison) | Fugu `mk::FUGU` (D9b) | `identique` | G9 : gonflé, il pique aussi les créatures qui le touchent (sauf celles de l'eau qui ne le craignent pas) et les empoisonne |
| `minecraft:tropical_fish` | 3 PV, 3 584 motifs, mers chaudes | Nettaigyo `mk::NETTAIGYO` (D9c) | `identique` | — |
| `minecraft:squid` | 10 PV, encre | Ika `mk::IKA` (D9a) | `identique` | pas d'inclinaison du corps en nageant (dessin) |
| `minecraft:glow_squid` | 10 PV, grottes inondées, encre luisante | Hotaru-ika `mk::HOTARU_IKA` (D9a) | `identique` | ne luit pas dans Roblox |
| `minecraft:dolphin` | 10 PV, 3, grâce, mène au trésor si nourri | Iruka `mk::IRUKA` (`server/src/mobs/iruka.rs`, D9r) | `identique` | G23 : nourri de poisson, il mène à l'épave ou aux torii engloutis les plus proches (50 chunks, `iruka::treasure_near`), tant qu'il a de l'air, et s'arrête à 4 blocs |
| `minecraft:axolotl` | 14 PV, chasse les créatures aquatiques et les noyés/gardiens, fait le mort | Ōsanshōuo `mk::OSANSHOUO` (`server/src/mobs/osanshouo.rs`, D9s) | `identique` | G9 : attaque toujours le funayūrei, le shachihoko et l'o-shachihoko (`osanshouo::always`), même repu |
| `minecraft:nautilus` | 15 PV, 3, monture sous-marine apprivoisable, armure, coquille | Ōmugai `mk::OMUGAI` (`server/src/mobs/omugai.rs`, D9t) | `identique` | G23 : l'armure d'ōmugai est tirée dans les coffres de l'épave, des wakō et des torii engloutis (1 sur 185 : akagane 20, fer 10, or 5, diamant 2, `nanpa::omugai_yoroi`). Roblox : pas monté (dessin) |
| `minecraft:zombie_nautilus` | nautile mort-vivant monté par un noyé ; variante de corail | Kusare-ōmugai et sango-ōmugai (`mk::KUSARE_OMUGAI`, `mk::SANGO_OMUGAI`, D10q) | `identique` | G23 : le sango-ōmugai naît dans les récifs d'Okinawa (le `warm_ocean`), le kusare ailleurs ; monté, il garde sa propre ruée sur qui l'a frappé |
| `minecraft:drowned` | zombie aquatique, trident 6,25 %, coquille ; rivières 100, mers 5 | Funayūrei `mk::FUNAYUREI` (`server/src/mobs/funayurei.rs`, D10e) | `identique` | G9 : poids 100 dans les rivières (`naissance::monsters_of`), 5 ailleurs, 95 dans les grottes à concrétions ; vise aussi l'ōsanshōuo et les petits umigame |
| `minecraft:guardian` | 30 PV, 6, laser, épines ; monuments | Shachihoko `mk::SHACHIHOKO` (`server/src/mobs/shachihoko.rs`, D10s, E7b) | `identique` | — |
| `minecraft:elder_guardian` | 80 PV, 8, fatigue de minage, gabarit de garniture 20 % | O-shachihoko `mk::O_SHACHIHOKO` (D10s, E7b) | `identique` | gabarit maki-e de la marée une fois sur cinq (`shachihoko::loot`) ; posé avec le Ryūgū-jō, il reste (`pet.kept`) et se sauvegarde |

## 6. Monstres de la Surface et des grottes

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:zombie` | 20 PV, 3, armure 2, portes, renforts, bébés, vise villageois, golems et petites tortues, brûle au soleil | Oni `mk::ZOMBIE` (`server/src/mobs/oni.rs`, D10a-c) | `identique` | G9 : vise aussi les petits umigame sur la plage (`tsukimono::quarry`). Équipement, horde, chefs, portes, œufs, jockeys, villageois, Niō identiques |
| `minecraft:husk` | zombie du désert, ne brûle pas, faim ; devient zombie sous l'eau ; monte le dromadaire mort-vivant | Suna-oni `mk::SUNA_ONI` (D10d, D10r) | `identique` | ne tremble pas en changeant (dessin) |
| `minecraft:zombie_villager` | villageois infecté ; faiblesse + pomme dorée → réductions | Tsukimono `mk::TSUKIMONO` (`server/src/mobs/tsukimono.rs`, D10l) | `identique` | faveurs « guéri » et baisse des prix ; geôle de la kamakura (E6c) |
| `minecraft:skeleton` | 20 PV, arc, tir latéral, fuit les loups, brûle ; épée sans arc ; vise golems et petites tortues ; devient stray dans la neige poudreuse | Samouraï squelette `mk::SKELETON` (`server/src/mobs/bushi.rs`) | `identique` | G23 : son arc en main (implicite tant qu'il n'a rien d'autre), il ne le lâche que pour un sabre ramassé ou donné, et frappe alors au corps à corps (`bushi::has_bow`), l'arc caché au dessin. G9 : vise le Niō et les petits umigame et leur tire dessus (`tsukimono::oni_hunt_step`) ; riposte au yuki-daruma. 2,75 b/s et pas de côté à 7,8 b/s (G1b). Conversion en yuki-bushi faite (E2e) |
| `minecraft:stray` | squelette des neiges, flèches de lenteur | Yuki-bushi `mk::YUKI_BUSHI` (D10f, E2e) | `identique` | — |
| `minecraft:bogged` | 16 PV, marais et chambres, flèches empoisonnées, tonte | Doro-bushi `mk::DORO_BUSHI` (D10f) | `identique` | — |
| `minecraft:parched` | 16 PV, désert, flèches de faiblesse ; monte le dromadaire mort-vivant | Kare-bushi `mk::KARE_BUSHI` (D10f, D10r) | `identique` | en croupe du miira-rakuda |
| `minecraft:spider` | 16 PV, 2, grimpe, neutre à la lumière, bond, jockey ; effets de naissance en difficile | Tsuchigumo `mk::SPIDER` (`server/src/mobs/kumo.rs`, D10g) | `identique` | G9 : en difficile, une sur dix (× le multiplicateur de la contrée) naît sous un effet sans fin : vitesse, force, régénération ou invisibilité (`kumo::birth_effect`, l'invisible ne se dessine pas) ; vise le Niō dans le noir |
| `minecraft:cave_spider` | 12 PV, poison, passe un bloc ; générateurs des mines | Jorōgumo `mk::JOROGUMO` (D10g, E7h) | `identique` | repaires des galeries de mine (E7h) |
| `minecraft:creeper` | 20 PV, mèche 30, 3/7 blocs, rayon 3 (6 chargée), têtes, disque, brume de ses effets | Chōchin-obake (lanterne hantée) `mk::BOMBYX` (`server/src/mobs/chochin.rs`, D10m, D16c, D16g) | `identique` | G22 : en sautant avec des effets, elle laisse une brume de 2,5 blocs, 15 s, au quart de leur durée (`effect_cloud`, `remedes.rs`) |
| `minecraft:slime` | tailles 1/2/4, division, chunks à slime et marais | Nuppeppō `mk::NUPPEPPO` (`server/src/mobs/nuppe.rs`, D10h) | `identique` | — |
| `minecraft:witch` | 26 PV, fioles lancées, se soigne ; hutte des marais ; soigne les siens en raid | Yamauba `mk::YAMAUBA` (`server/src/mobs/yamauba.rs`, D10i, E6c) | `identique` | G9 : pendant un raid, elle lance régénération (soin sous 4 PV) à l'assaillant blessé le plus proche, toutes les 200 ticks (`yamauba::yama_heal`). Cabane du marais faite (E6c) |
| `minecraft:enderman` | 40 PV, 7, regard, téléportation, eau, blocs portés, perle | Yūrei `mk::SHADE` (`server/src/mobs/yurei.rs`, D10n) | `identique` | G9 : la fiole d'eau jetée le blesse d'un point et il s'éclipse (de même le wanyūdō, le yōgan-gani, le yuki-daruma). Chasse de la tama-mushi faite (D13a) |
| `minecraft:silverfish` | 8 PV, pierres infestées, appel ; générateurs des forts | Ishi-mushi `mk::ISHI_MUSHI` (D10j, E7a) | `identique` | stèle d'ishi-mushi du Chika-jingū (E7a) |
| `minecraft:phantom` | 20 PV, vol, piqué ; nuits blanches | Makura-gaeshi `mk::MAKURA` (`server/src/mobs/makura.rs`, D10k) | `identique` | taille 0 à la naissance, comme Minecraft (`Phantom.finalizeSpawn`) |
| `minecraft:creaking` | invulnérable lié à son cœur, figé sous le regard | Kodama `mk::KODAMA_MOB` (`server/src/mobs/kodama.rs`, D10o) | `identique` | — |
| `minecraft:breeze` | 30 PV, sauts, charges de vent ; chambres d'épreuve | Kamaitachi `mk::KAMAITACHI` (`server/src/mobs/kamaitachi.rs`, D10p, E7d) | `identique` | — |
| `minecraft:sulfur_cube` | avale un bloc et en prend la physique (12 archétypes) | Iō-mochi `mk::IO_MOCHI` (`server/src/mobs/iomochi.rs`, `shared/src/iomochi.rs`, D10t, E3) | `identique` | G23 : la famille chaude : la roche ardente s'avale (`Arch::Hot`, physique du ballon), et brûle d'un point qui le touche (`Act::Scald`, comme le feu : la résistance au feu et les créatures du feu y échappent) |
| `minecraft:giant` | 100 PV, 50, sans IA, commandes seulement | Daidarabotchi `mk::DAIDARABOTCHI` (`shared/src/kyojin.rs`, G19) : 100 PV, 50 de coup, 3,6 × 12, aucune IA (il tombe, se pousse, brûle), monstre chassé en paisible, l'oni ×6 | `identique` | — |

## 7. Illageois et raids

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:pillager` | 24 PV, arbalète, avant-postes, patrouilles, présage | Nobushi `mk::NOBUSHI` (`server/src/mobs/nobushi.rs`, D11h, E6d) | `identique` | yagura des rōnin (E6d) |
| `minecraft:vindicator` | 24 PV, hache, manoirs, raids ; « Johnny » | Sanzoku `mk::SANZOKU` (`server/src/mobs/sanzoku.rs`, D11i, E6f) | `identique` | G22 : nommé « Johnny », il frappe en dernier recours toute créature en vue (`sanzoku::johnny`, `raider_pick`). Yashiki fait (E6f) |
| `minecraft:evoker` | 24 PV, mâchoires, vex, totem | Onmyōji `mk::ONMYOJI` (`server/src/mobs/onmyoji.rs`, D11i, E6f) | `identique` | pas de geste de sort (dessin) |
| `minecraft:illusioner` | 32 PV, cécité et doubles ; commandes seulement | Kitsune-tsuki `mk::KITSUNE_TSUKI` (`server/src/mobs/kitsunetsuki.rs`, G19) : 32 PV, 18 blocs, vise joueurs, villageois, gyoshonin, Nio ; miroir (1 s, 17 s de repos) : invisible 60 s et quatre doubles ; cécité (1 s, 9 s, difficulté locale > 2, jamais deux fois la même cible) 20 s ; arc à 15 blocs, une flèche par seconde, tourne autour de sa cible ; assaillant | `identique` | — |
| `minecraft:ravager` | 100 PV, 12, charge, rugissement, raids | Ushi-oni `mk::USHI_ONI` (`server/src/mobs/ushioni.rs`, D11j) | `identique` | le cavalier le mène |
| `minecraft:vex` | 14 PV, traverse les murs, vie limitée | Shikigami `mk::SHIKIGAMI` (D11i) | `identique` | — |

## 8. Yomi (le Nether)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:blaze` | 20 PV, 6, salve de 3 boules, craint l'eau ; forteresses et générateurs | Wanyūdō `mk::BRAISIER` (`server/src/mobs/wanyudo.rs`, D12d, D12h) | `identique` | cristal de braise pour le bâton ; stèle de la forteresse (`shared/src/toride.rs`) |
| `minecraft:ghast` | 10 PV, boule explosive renvoyable | Ōkubi `mk::OKUBI` (`server/src/mobs/okubi.rs`, D12b) | `identique` | G3 : une flèche qui croise la boule la renvoie dans sa direction et la fait sienne (`okubi.rs`, test `an_arrow_returns_the_fireball_and_breaks_the_bullet`) |
| `minecraft:magma_cube` | se divise, armure 3 × taille, crème | Yōgan-nuppeppō `mk::YOGAN_NUPPE` (D12c) | `identique` | — |
| `minecraft:piglin` | 16 PV, troc, colère collective, danse, petits montés sur hoglin | Inoshishi-bito `mk::INOSHISHI_BITO` (`server/src/mobs/inoshishibito.rs`, D12f) | `identique` | G23 : tout l'or qu'il aime (`inoshishibito::loved`), admiré puis revêtu ou rangé dans sa besace ; la table de troc sans substituts (sekiei, hidama, hotaru-ya) ; il fête la chute de sa cible et danse parfois sur un yama-inoshishi abattu ; les petits chevauchent les marcassins, trois étages au plus |
| `minecraft:piglin_brute` | 50 PV, hache d'or, gardes des bastions | Inoshishi-musha `mk::INOSHISHI_MUSHA` (D12f, D12i) | `identique` | non sauvegardé (voir notes) |
| `minecraft:zombified_piglin` | 20 PV, neutre, colère de groupe contre tout agresseur | Gaki `mk::GAKI` (`server/src/mobs/gaki.rs`, D12a) | `identique` | G9 : la créature qui le blesse (tir, boule de neige) le fâche, lui et ses frères à portée (`gaki::gaki_mob_struck`) ; il la poursuit et la frappe |
| `minecraft:hoglin` | 40 PV, élevable, fuit les champignons tordus, portails, ancres | Yama-inoshishi `mk::YAMA_INOSHISHI` (`server/src/mobs/inoshishi.rs`, D12e) | `identique` | fuit le voile des portails, le champignon asagi et le tōrō de rappel (G4) |
| `minecraft:zoglin` | hoglin zombifié, attaque tout | Tatari-gami `mk::TATARIGAMI` (D12e) | `identique` | — |
| `minecraft:wither_skeleton` | 20 PV, épée, flétrissement, crâne ; vise les piglins | Gashadokuro `mk::GASHADOKURO` (`server/src/mobs/gashadokuro.rs`, D12d, D13f) | `identique` | G9 : s'en prend aux inoshishi-bito, au Niō et aux petits umigame (`tsukimono::quarry`) |

## 9. Takamagahara (l'End)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:endermite` | 8 PV, 5 % par perle, haï de l'enderman | Tama-mushi `mk::TAMA_MUSHI` (`server/src/mobs/tamamushi.rs`, D13a) | `identique` | — |
| `minecraft:shulker` | 30 PV, armure 20 fermé, balle ; s'accroche aux murs et plafonds | Sazae-oni `mk::SAZAE_ONI` (`server/src/mobs/sazae.rs`, D13d, E9b) | `identique` | G9 : s'accroche au sol, au plafond ou aux murs (`sazae::FACES`, Direction.values) ; privée d'appui, elle prend une autre face de sa case avant de se téléporter ; la coquille tourne au client |

## 10. Boss

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:ender_dragon` | 200 PV, phases, souffle, cristaux ; corps : dégâts ÷ 4 hors de la tête | Ryūjin `mk::WYRM` (`server/src/mobs/ryujin.rs`, D13b, D13c) | `identique` | G23 : le rayon du cristal qui le soigne est dessiné (`ryu_links`, le plus proche à 32 blocs, gardé tant qu'il est là). G9 : un quart des coups plus un hors de la tête (`ryujin::share`), la tête se vise à part au client |
| `minecraft:wither` | 300 PV, 3 têtes, crânes, bouclier, casse les blocs ; rose du wither | Orochi `mk::OROCHI` (`server/src/mobs/orochi.rs`, D13g, G3) | `identique` | G22 : le kuro-higanbana pousse aussi pour qui meurt du souffle d'un crâne (`explode_with`, `kuro_higanbana`) |
| `minecraft:warden` | 500 PV, 30, vibrations, colère contre toute créature, cri sonique | Kuraoni `mk::KURAONI` (`server/src/mobs/kuraoni.rs`, D13j, E7c) | `identique` | G22 : sa colère vise aussi toute créature (bruit, flair, coup de 30, cri ; `kuraoni::MOB`, `prey_kind`). Cité de Kurayami faite (E7c) |

## 11. PNJ et golems

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:villager` | 13 métiers, 5 niveaux, réassort, réputation, emploi du temps, reproduction, golem ; 7 tenues de biome | Villageois `mk::VILLAGER` (`shared/src/trade.rs`, `server/src/village.rs`, D11a-d, D11k) | `identique` | G9 : les sept tenues de pays dans son état (bits 8 à 10 : foulard de sable, couronne de feuilles, châle ocre, toque de fourrure, chapeau de roseaux, mante de fourrure) ; son petit prend celle du pays une fois sur deux, sinon celle d'un parent ; avant chaque vague d'un raid, il court sonner le bonshō. Métiers, ragots, emploi du temps, Héros identiques |
| `minecraft:wandering_trader` | 20 PV, 2 lamas, offres, fuit les zombies et les illageois | Gyōshōnin `mk::GYOSHONIN` (`server/src/mobs/gyoshonin.rs`, `shared/src/trade.rs`, D11g) | `identique` | G23 : tous les articles de `wandering_trader` (mochi, bloc de braise, coquille d'ōmugai, fuki, iō-toge, haigoke, nobana, haute herbe sèche, hotarubukuro, saru-no-koshikake), kombu et cactus à trois koban, tanpopo dorée à deux, fiole d'invisibilité longue ; ni kuro-higanbana ni kagaribibana. G9 : fuit aussi le tatari-gami (10) ; glace tassée et bleue, humus fuyodo, cinq coraux, umihotaru, et il rachète la fiole d'eau |
| `minecraft:iron_golem` | 100 PV, 15, défend le village ; visé par squelettes et araignées | Niō `mk::NIO` (`server/src/mobs/nio.rs`, D11e) | `identique` | G9 : les samouraïs squelettes, les tsuchigumo (dans le noir), le gashadokuro et les oni le visent (`tsukimono::quarry`) ; les bras levés ne sont qu'un dessin |
| `minecraft:snow_golem` | 4 PV, boules de neige, traînée, fond au chaud ; tondu au distributeur | Yuki-daruma `mk::YUKI_DARUMA` (`server/src/mobs/yukidaruma.rs`, D11f) | `identique` | G9 : le lanceur karakuri le tond (et le doro-bushi) ; tout monstre chasseur riposte à ses boules |
| `minecraft:copper_golem` | 12 PV, trie les coffres de cuivre, s'oxyde, statue | Karakuri `mk::KARAKURI` (`server/src/mobs/karakuri.rs`, D4g) | `identique` | G22 : il pousse les portes de bois et d'akagane et les referme derrière lui (`mobs/tobira.rs`, comme le villageois et le peuple sanglier) ; le Niō lui pose son lycoris sur l'antenne, les cisailles le reprennent, il le garde au redémarrage |

## 12. Projectiles

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:arrow` | 3 b/tick, gravité 0,05, dégâts ∝ vitesse, critique, reste plantée et se ramasse, effets | Ya, projectile 0 (`server/src/combat.rs`, `server/src/mobs.rs`, G3) | `identique` | plantée la pointe dans le bloc, elle se ramasse après 7 ticks (rien pour une flèche de créature ou d'Infinité, sauf en créatif), disparaît au bout d'une minute, retombe si le bloc s'en va |
| `minecraft:spectral_arrow` | fait luire la cible 10 s | Hotaru-ya `items::HOTARU_YA` (G3) | `identique` | quatre cristaux de braise et une ya en font deux ; Lueur 200 ticks sur ce qu'elle touche |
| `minecraft:trident` | 8, 2,5 b/tick, Loyauté, Impulsion, Canalisation | Yari, projectile 2 (G3) | `identique` | lancé à 50 b/s ; il se plante et se ramasse comme la flèche |
| `minecraft:snowball` | 0 dégât (3 aux blazes), recul | Yukidama, projectile 6 (D2) | `identique` | — |
| `minecraft:egg` | 1/8 poussin (1/32 : 4) | Œuf de grue, projectile 7 (D2) | `identique` | sans variantes d'œuf (voir la grue) |
| `minecraft:ender_pearl` | téléporte, 5 dégâts, 5 % endermite | Perle d'esprit, projectile 8 (D2, D13a) | `identique` | — |
| `minecraft:eye_of_ender` | vole vers le fort, se brise 1 fois sur 5 | Œil de Ryūjin, projectile 20 (`server/src/ryujin_me.rs`, E7a) | `identique` | monde de génération 2 seulement |
| `minecraft:experience_bottle` | 3 à 11 XP en orbes | Fiole d'expérience, projectile 9 (D2) | `identique` | — |
| `minecraft:splash_potion` | effet de zone | Fiole jetée, projectile 5 (`server/src/remedes.rs`, C9) | `identique` | — |
| `minecraft:lingering_potion` | laisse un nuage d'effet | Fiole de brume, projectile 5 (C9) | `identique` | — |
| `minecraft:fireball` | boule du ghast, puissance 1, renvoyable | Boule de l'ōkubi, projectile 13 (D12b, G3) | `identique` | renvoyée d'un coup ou d'un trait (flèche, yari, kunai) dans sa direction |
| `minecraft:small_fireball` | blaze, distributeur : 5, enflamme | Petite boule de feu, projectile 1 (D12d, `server/src/lanceur.rs`) | `identique` | lancée aussi par le lanceur karakuri |
| `minecraft:dragon_fireball` | nuage acide | Souffle du Ryūjin, projectile 14 (D13b) | `identique` | — |
| `minecraft:wither_skull` | explosion, flétrissement ; crânes bleus | Crânes d'Orochi, projectiles 16 et 17 (D13g, G3) | `identique` | le flétrissement touche aussi les créatures (pas le gashadokuro ni Orochi) |
| `minecraft:shulker_bullet` | tête chercheuse, lévitation 10 s | Balle de la sazae-oni, projectile 15 (D13d, G3) | `identique` | un trait la brise ; la créature touchée lévite 10 s |
| `minecraft:llama_spit` | 1 dégât | Crachat de la kamoshika, projectile 10 (D3e) | `identique` | — |
| `minecraft:wind_charge` | rafale du joueur, grand saut | Kazedama, projectile 11 (D10p) | `identique` | — |
| `minecraft:breeze_wind_charge` | rafale du breeze | Rafale du kamaitachi, projectile 12 (D10p) | `identique` | — |
| `minecraft:firework_rocket` | propulsion, arbalète, explosion | Hanabi (`server/src/hanabi.rs`, D13n, D13o) | `identique` | — |
| `minecraft:fishing_bobber` | flotteur, attente 5-30 s, accroche créatures et objets | Flotteur (`server/src/peche.rs`, D2) | `identique` | — |
| `minecraft:evoker_fangs` | mâchoires, 6 dégâts | Kiba `mk::KIBA` (D11i) | `identique` | elles ne s'ouvrent pas (dessin) |

Propre à Epicube : le **kunai** lancé (projectile 3, 4 dégâts, récupéré une fois sur deux) n'a pas d'équivalent.

## 13. Véhicules

Toutes les barques ont la physique de `server/src/bateau.rs` (D3a) ; une par essence depuis D6e (`items::fune`,
`items::chest_fune`). L'essence d'Epicube est celle que `shared/src/woods.rs` donne pour chaque bois de Minecraft.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:oak_boat` | 2 passagers, créatures, glace, usure | Fune de hinoki `mk::BOAT` | `identique` | — |
| `minecraft:spruce_boat` | idem | Fune de sugi | `identique` | — |
| `minecraft:birch_boat` | idem | Fune de shirakaba | `identique` | — |
| `minecraft:jungle_boat` | idem | Fune de kusu | `identique` | — |
| `minecraft:acacia_boat` | idem | Fune de matsu | `identique` | — |
| `minecraft:dark_oak_boat` | idem | Fune de keyaki | `identique` | — |
| `minecraft:mangrove_boat` | idem | Fune de hirugi | `identique` | — |
| `minecraft:cherry_boat` | idem | Fune de sakura | `identique` | — |
| `minecraft:pale_oak_boat` | idem | Fune de yanagi | `identique` | — |
| `minecraft:poplar_boat` | idem | Fune de kaede | `identique` | — |
| `minecraft:oak_chest_boat` | 1 passager + coffre 27 | Fune à malle de hinoki `mk::CHEST_BOAT` (`server/src/wagons.rs`) | `identique` | — |
| `minecraft:spruce_chest_boat` | idem | Fune à malle de sugi | `identique` | — |
| `minecraft:birch_chest_boat` | idem | Fune à malle de shirakaba | `identique` | — |
| `minecraft:jungle_chest_boat` | idem | Fune à malle de kusu | `identique` | — |
| `minecraft:acacia_chest_boat` | idem | Fune à malle de matsu | `identique` | — |
| `minecraft:dark_oak_chest_boat` | idem | Fune à malle de keyaki | `identique` | — |
| `minecraft:mangrove_chest_boat` | idem | Fune à malle de hirugi | `identique` | — |
| `minecraft:cherry_chest_boat` | idem | Fune à malle de sakura | `identique` | — |
| `minecraft:pale_oak_chest_boat` | idem | Fune à malle de yanagi | `identique` | — |
| `minecraft:poplar_chest_boat` | idem | Fune à malle de kaede | `identique` | — |
| `minecraft:bamboo_raft` | radeau de bambou | Ikada (barque de bambou, `woods::TAKE`, modèle 29) | `identique` | — |
| `minecraft:bamboo_chest_raft` | radeau à coffre | Ikada à malle | `identique` | — |
| `minecraft:minecart` | rails, 8 b/s, rails alimentés, poussé par les entités, freiné dans l'eau | Daihachi `mk::CART` (`server/src/rails.rs`) | `identique` | G22 : poussé par les créatures, les joueurs et les autres chariots (`cart_push`) ; dans l'eau, pointe de moitié, frein de 5 %, pente au cinquième (`Roll::wet`). Vitesse, freins, chute, ramassage identiques |
| `minecraft:chest_minecart` | coffre roulant 27 | Daihachi à malle `mk::CHEST_CART` (D3b) | `identique` | aussi dans les galeries de mine (E7h) |
| `minecraft:furnace_minecart` | locomotive à charbon | Kikansha `mk::FURNACE_CART` (D3b) | `identique` | — |
| `minecraft:hopper_minecart` | aspire les objets | Daihachi-entonnoir `mk::HOPPER_CART` (D3b) | `identique` | — |
| `minecraft:tnt_minecart` | explose | Daihachi à poudre `mk::TNT_CART` (D3b) | `identique` | — |
| `minecraft:spawner_minecart` | générateur roulant (commandes) | Noroi-guruma `mk::NOROI_GURUMA` (G19) : daihachi portant une stèle maudite, qui fait naître ses créatures là où il roule (`SpawnData`), brisé il rend un daihachi | `identique` | — |
| `minecraft:command_block_minecart` | bloc de commande roulant | Meirei-guruma `mk::GURUMA` (`server/src/meirei.rs`, G17) | `identique` | une commande au plus tous les 4 ticks sur un rail activateur alimenté ; écran en créatif ; la commande se garde avec le monde |

## 14. Décorations-entités

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:item_frame` | montre un objet, rotation → comparateur, carte | Tokonoma `tokonoma::TOKONOMA` (`server/src/tokonoma.rs`, D16d) | `identique` | un bloc et non une entité, même jeu |
| `minecraft:glow_item_frame` | idem, lumineux | Tokonoma à hotaru `tokonoma::HOTARU` (D16d) | `identique` | idem |
| `minecraft:painting` | motifs 1×1 à 4×4 | Kakejiku (`server/src/kakejiku.rs`, D16e) | `identique` | des blocs ; 51 peintures originales |
| `minecraft:armor_stand` | armure complète, poses, bras, petit | Yoroi-kake `mk::YOROI_KAKE` (`server/src/mobs/yoroikake.rs`, D16l, G23) : bras (`ShowArms`) et deux mains, poses des six membres (`Pose`), petite taille, socle ôté, invisible, cases bloquées (`DisabledSlots`, et +8/+16) ; le clic vise la case à sa hauteur | `identique` | — |
| `minecraft:leash_knot` | nœud de laisse sur une clôture | Nœud de tsuna (`server/src/mobs/laisse.rs`, D3h) | `identique` | — |
| `minecraft:mannequin` | personnage figé à l'apparence d'un joueur | Wara-ningyō `mk::WARA_NINGYO` (G19) : 20 PV, sans IA, aspect du joueur de son `profile`, cinq poses, `immovable`, description (« Wara-ningyō ») qu'on peut cacher | `identique` | — |
| `minecraft:cushion` | coussin posé, 16 couleurs, on s'y assoit | Zabuton `mk::ZABUTON` (G7, `server/src/mobs/zabuton.rs`) | `identique` | — |

## 15. Objets-entités et entités techniques

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Écart restant / proposition |
|---|---|---|---|---|
| `minecraft:item` | 6 000 ticks, délai 10/40, fusionne, brûle (lave, feu), détruit par cactus et explosions | Objet au sol (`Server::tick_drops`, `server/src/lib.rs`, G3) | `identique` | fusion tous les 2 ticks, 5 PV que le feu et la lave rongent (le tamahagane n'y craint rien), ramassé quand la boîte du joueur élargie d'un bloc (½ en hauteur) le touche |
| `minecraft:experience_orb` | orbes attirées, fusion, Raccommodage | Hitodama vertes (C7) | `identique` | — |
| `minecraft:tnt` | entité amorcée : 80 ticks, tombe, poussée ; 10-30 ticks si soufflée | Explosif amorcé (`Server::prime`, `server/src/sim.rs` ; `start_primed`, `server/src/chute.rs`, G3) | `identique` | une charge qui saute un peu, tombe, rebondit, se laisse souffler et clignote ; 4 s au briquet, au hidama, au feu et au signal, 10 à 29 ticks soufflée |
| `minecraft:falling_block` | bloc qui tombe, enclume, concrétions | Chute (`server/src/chute.rs`, C2, D15f) | `identique` | — |
| `minecraft:end_crystal` | soigne le dragon, explose (6) | Reiseki `mk::REISEKI` (D13b) | `identique` | son rayon vers le Ryūjin est dessiné (G23) |
| `minecraft:lightning_bolt` | 5 dégâts, feu, transformations, piège, paratonnerre | Foudre (`Server::lightning`, `server/src/meteo.rs`, C5, D4d) | `identique` | — |
| `minecraft:area_effect_cloud` | nuage d'effet (fiole de brume, souffle) | Nuage (`server/src/remedes.rs`, `world.clouds`, C9) | `identique` | — |
| `minecraft:ominous_item_spawner` | objet qui flotte puis tombe (épreuves maudites) | Ofuda maudits (`Server::tick_omen_drops`, `server/src/shiren.rs`, E7d) | `identique` | G23 : l'objet se montre et tourne là où il tombera pendant ses 60 à 120 ticks d'attente (`ServerMsg::Omen`) |
| `minecraft:marker` | point invisible (commandes) | Shirushi `mk::SHIRUSHI` (`shared/src/kazari.rs`, `server/src/kazari.rs`, G17) | `identique` | jamais envoyé aux joueurs, ne bouge pas, garde ses `data` ; aussi `/invoquer marker` |
| `minecraft:interaction` | zone cliquable invisible | Sawari `mk::SAWARI` (G17) | `identique` | boîte `width` × `height` visée par le joueur ; retient `attack` et `interaction` (joueur, tick), balance le bras si `response`, sans dégâts |
| `minecraft:block_display` | affichage d'un bloc | Kazari de bloc `mk::KAZARI_BAN` (G17) | `identique` | `block_state`, `transformation` (translation, rotations gauche et droite, échelle ; ou matrice), `billboard` |
| `minecraft:item_display` | affichage d'un objet | Kazari d'objet `mk::KAZARI_MONO` (G17) | `identique` | `item`, même transformation, centré sur l'entité |
| `minecraft:text_display` | texte flottant | Kazari de texte `mk::KAZARI_MOJI` (G17, G23) : texte (composants lus en clair), `line_width`, retours, alignement ; dessiné dans le monde à 1/40 de bloc par point (`push_kazari_text`), posé au-dessus de l'entité, avec sa transformation, `billboard` (`fixed`, `vertical`, `horizontal`, `center` : `kazari_turn`), fond ARGB, ombre et `see_through` vu à travers les murs | `identique` | — |
| `minecraft:player` | le joueur | présent | hors compte | — |

---

## Notes transverses

- **Sauvegarde** : `Server::mob_saves` (`server/src/mobs.rs`) enregistre toutes les créatures (G1a), monstres compris,
  avec leur équipement et leur persistance ; restent à part les créatures de mods, le Ryūjin et ses cristaux (que
  leur combat fait renaître), le kodama de son cœur, le shikigami et les assaillants d'un raid.
- **Vitesses** (G1b) : un seul barème, la loi du sol de Minecraft (MoveControl, LivingEntity.travel) :
  44,05 × x² b/s, x = attribut × modificateur du but (`mk::ground`, linéaire passé 1). `mk::attr` donne l'attribut de
  ceux qui marchent, `mk::goals` les modificateurs de flâner, paniquer, suivre la nourriture ou un parent, rejoindre un
  partenaire, attaquer ; tout ce qui change l'attribut ou le but compte au carré (`mk::pace` : effets, petits,
  yūrei fâché, fuites, charges, caravanes, laisse). Le pas de côté du samouraï squelette suit la loi linéaire
  (44,05 × attribut × 0,707) et cède s'il n'y a pas de sol. Ceux qui volent, nagent ou bondissent ont leurs allures
  propres, calées sur les mêmes formules (abeille 2,67, mejiro 1,78, kesaran 2,22/6,8/11,2, iruka 4,8/5,76/19,2,
  ōsanshōuo 5,0/7,2, ōmugai 2,2/2,86) ; l'usagi bondit encore à son pas.
- **Apparitions** : `server/src/naissance.rs` suit NaturalSpawner (plafonds, lumière, groupes, 128/32 blocs) ; en
  génération 2, les animaux et les poissons suivent les pays (`pays_creatures`, `fish_of`), mais les monstres
  suivent encore la famille du pays (`monsters`), d'où l'absence du poids des rivières pour le funayūrei.
- **Butin** codé dans `loot` (`server/src/mobs.rs`) et dans chaque module, aux chiffres de Minecraft ; les mods ont un
  butin en données.
- **Client Roblox** : plusieurs créatures y sont dessinées sans robe ni pose (mejiro, kitsune, higuma, kōmori,
  ōmugai monté, karakuri patiné) ; ce n'est pas compté dans les états.

---

## Ordre de travail proposé (phase G)

| # | Lot | Contenu | Ampleur |
|---|---|---|---|
| G1 | Sauvegarde des monstres | Enregistrer toutes les créatures avec leur chunk ; persistance de ceux qui ont ramassé un objet, des gardiens anciens, des gardes de bastion, des boss | petite |
| G2 | Vitesses et variantes d'élevage | ~~Un seul barème~~ (fait en G1b) ; cerf, sanglier, grue en trois climats, œufs bleus et bruns ; soupe suspecte du koke-shika ; robes manquantes (ōkami 9, usagi Toast et tueur, tenues des villageois) | moyenne |
| G3 | Inimitiés et cibles | Petits umigame chassés (oni, samouraïs, ōkami), Niō visé (squelettes, araignées), inoshishi-bito visés par le gashadokuro, Kuraoni contre les créatures, ōsanshōuo contre funayūrei et shachihoko, gaki fâché par toute créature, gyōshōnin qui fuit les illageois, yama-inoshishi qui fuit l'asagi, yagi qui évite la neige poudreuse, langue du gama et lumière-grenouille | moyenne |
| G4 | ~~Projectiles et entités-objets~~ (fait en G3) | Flèches plantées (et flèche spectrale hotaru-ya), yari à 50 b/s, renvoi des boules par projectile, crânes et balles sur les créatures, objets qui fusionnent et brûlent, explosif en entité (chute, poussée, mèches de 4 s), objet maudit visible | moyenne |
| G5 | Boss et trésors | Dégâts du Ryūjin hors de la tête, sazae-oni aux murs et plafonds, iruka qui mène aux épaves, gabarit de l'o-shachihoko, armure d'ōmugai dans les coffres, fiole d'eau contre le yūrei | moyenne |
| G6 | Ittan-momen | Le happy ghast : rouleau desséché, éclosion dans l'eau, harnais, vol à quatre places | grosse |
| G7 | Entités de commande et décor | Marqueur, interaction, affichages (bloc, objet, texte), wagonnets à stèle et à commande, wara-ningyō, zabuton, daidarabotchi, kitsune-tsuki ; bras et poses du yoroi-kake | moyenne |
| G8 | Finitions de comportement | Effets de naissance de la tsuchigumo, sabre du squelette sans arc, brume d'effets de la lanterne, soins de la yamauba en raid, famille chaude de l'iō-mochi, laine contre le taiko, sanzoku « Johnny », piqûre du fugu sur les créatures, troc complet et danse des inoshishi-bito, ruée du miira-rakuda et des kusare-ōmugai, poids des rivières du funayūrei, higuma des mers gelées, chariots qui se poussent et freinent dans l'eau, tonte du yuki-daruma au lanceur, karakuri aux portes | moyenne |
