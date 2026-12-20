# Les sons et les musiques des USA (lot O13)

La liste à mettre dans l'app **Epicube Sons**, puis à générer. Les descriptions sont en anglais de sonothèque, prêtes à coller ; chacune se suffit à elle-même.

**Comment les poser.** Un bruitage se range dans `audio/sfx/<nom>_<n>.mp3`, une musique dans `audio/musique/<nom>_<n>.mp3` (`n` : 1, 2, 3… pour les variantes). C'est tout : le jeu prend le fichier dès qu'il existe. Tant qu'il manque, le jeu joue le son le plus proche qu'il a déjà, rien n'est muet.

**Réglages.** Bruitages : outil Sound Effects, influence du texte 35 %, sans boucle. Musiques : instrumentales, sans boucle, sauf `usa_boss`.

**Ce qu'on ne génère pas** : aucune musique, aucun chant, aucun tambour qui imite ceux des nations. Ils se demandent aux nations, avec leurs textes (voir [05-peuples.md](plan-usa/05-peuples.md)).

## 1. Les voix des bêtes (50 bêtes, 150 fiches)

Les bêtes sans ligne (poissons, crustacés, lucioles, papillons, bétail du Japon) gardent le silence ou la voix du jeu.

| Nom | Durée | Variantes | Description |
|---|---|---|---|
| `usa_vache_longhorn_cri` | 2 s | 4 | Large longhorn cow, deep drawn-out moo, chesty and resonant, close-up creature vocalization, clean recording |
| `usa_vache_longhorn_blesse` | 1 s | 3 | Large longhorn cow, short startled low bellow, close-up creature vocalization, clean recording |
| `usa_vache_longhorn_mort` | 2 s | 2 | Large longhorn cow, long fading groaning moo, close-up creature vocalization, clean recording |
| `usa_bison_cri` | 2 s | 4 | Massive American bison bull, deep rumbling guttural grunt, heavy breath, close-up creature vocalization, clean recording |
| `usa_bison_blesse` | 1 s | 3 | Massive American bison bull, sharp angry snorting bellow, close-up creature vocalization, clean recording |
| `usa_bison_mort` | 2 s | 2 | Massive American bison bull, low collapsing growling exhale, close-up creature vocalization, clean recording |
| `usa_dindon_sauvage_cri` | 2 s | 4 | Wild turkey tom, fast descending gobble call, close-up creature vocalization, clean recording |
| `usa_dindon_sauvage_blesse` | 1 s | 3 | Wild turkey tom, sharp alarmed putt call, close-up creature vocalization, clean recording |
| `usa_dindon_sauvage_mort` | 2 s | 2 | Wild turkey tom, short strangled gobble fading out, close-up creature vocalization, clean recording |
| `usa_antilope_pronghorn_cri` | 2 s | 4 | Pronghorn antelope, dry nasal snort-wheeze call, close-up creature vocalization, clean recording |
| `usa_antilope_pronghorn_blesse` | 1 s | 3 | Pronghorn antelope, short high bleat, close-up creature vocalization, clean recording |
| `usa_antilope_pronghorn_mort` | 2 s | 2 | Pronghorn antelope, soft fading bleat and breath, close-up creature vocalization, clean recording |
| `usa_chien_de_prairie_cri` | 2 s | 4 | Prairie dog, rapid bright chirping yip series, close-up creature vocalization, clean recording |
| `usa_chien_de_prairie_blesse` | 1 s | 3 | Prairie dog, single sharp squeak, close-up creature vocalization, clean recording |
| `usa_chien_de_prairie_mort` | 2 s | 2 | Prairie dog, tiny fading squeak, close-up creature vocalization, clean recording |
| `usa_coyote_cri` | 2 s | 4 | Lone coyote, yipping bark rising into a thin howl, close-up creature vocalization, clean recording |
| `usa_coyote_blesse` | 1 s | 3 | Lone coyote, short high yelp, close-up creature vocalization, clean recording |
| `usa_coyote_mort` | 2 s | 2 | Lone coyote, whimper fading to silence, close-up creature vocalization, clean recording |
| `usa_cerf_de_virginie_cri` | 2 s | 4 | White-tailed deer, soft breathy grunt and foot-stamp snort, close-up creature vocalization, clean recording |
| `usa_cerf_de_virginie_blesse` | 1 s | 3 | White-tailed deer, sharp alarmed blow through the nose, close-up creature vocalization, clean recording |
| `usa_cerf_de_virginie_mort` | 2 s | 2 | White-tailed deer, short bleat and heavy exhale, close-up creature vocalization, clean recording |
| `usa_ours_noir_cri` | 2 s | 4 | Black bear, low huffing growl with jaw popping, close-up creature vocalization, clean recording |
| `usa_ours_noir_blesse` | 1 s | 3 | Black bear, sharp pained roar, close-up creature vocalization, clean recording |
| `usa_ours_noir_mort` | 2 s | 2 | Black bear, long tired groan, close-up creature vocalization, clean recording |
| `usa_grizzly_cri` | 2 s | 4 | Grizzly bear, huge chesty roar with wet growl, close-up creature vocalization, clean recording |
| `usa_grizzly_blesse` | 1 s | 3 | Grizzly bear, short furious bark-like roar, close-up creature vocalization, clean recording |
| `usa_grizzly_mort` | 2 s | 2 | Grizzly bear, deep rumbling groan collapsing, close-up creature vocalization, clean recording |
| `usa_raton_laveur_cri` | 2 s | 4 | Raccoon, chittering purring trill, close-up creature vocalization, clean recording |
| `usa_raton_laveur_blesse` | 1 s | 3 | Raccoon, angry high-pitched squeal, close-up creature vocalization, clean recording |
| `usa_raton_laveur_mort` | 2 s | 2 | Raccoon, short fading chitter, close-up creature vocalization, clean recording |
| `usa_opossum_cri` | 2 s | 4 | Opossum, quiet raspy open-mouth hiss, close-up creature vocalization, clean recording |
| `usa_opossum_blesse` | 1 s | 3 | Opossum, sharper rasping hiss, close-up creature vocalization, clean recording |
| `usa_opossum_mort` | 2 s | 2 | Opossum, soft sigh and a small thud, close-up creature vocalization, clean recording |
| `usa_moufette_cri` | 2 s | 4 | Skunk, low grumbling squeak and foot stamps, close-up creature vocalization, clean recording |
| `usa_moufette_blesse` | 1 s | 3 | Skunk, short high squeal, close-up creature vocalization, clean recording |
| `usa_moufette_mort` | 2 s | 2 | Skunk, small fading squeak, close-up creature vocalization, clean recording |
| `usa_wapiti_cri` | 2 s | 4 | Bull elk, high eerie bugle call rising then dropping into grunts, close-up creature vocalization, clean recording |
| `usa_wapiti_blesse` | 1 s | 3 | Bull elk, short nasal bark, close-up creature vocalization, clean recording |
| `usa_wapiti_mort` | 2 s | 2 | Bull elk, broken bugle fading to breath, close-up creature vocalization, clean recording |
| `usa_orignal_cri` | 2 s | 4 | Bull moose, deep hollow nasal grunt, large chest resonance, close-up creature vocalization, clean recording |
| `usa_orignal_blesse` | 1 s | 3 | Bull moose, loud startled bellow, close-up creature vocalization, clean recording |
| `usa_orignal_mort` | 2 s | 2 | Bull moose, long heavy groan, close-up creature vocalization, clean recording |
| `usa_mouflon_cri` | 2 s | 4 | Bighorn sheep ram, dry raspy bleat, close-up creature vocalization, clean recording |
| `usa_mouflon_blesse` | 1 s | 3 | Bighorn sheep ram, short rough bleat, close-up creature vocalization, clean recording |
| `usa_mouflon_mort` | 2 s | 2 | Bighorn sheep ram, weak fading bleat, close-up creature vocalization, clean recording |
| `usa_puma_cri` | 2 s | 4 | Mountain lion, raspy drawn-out scream-like yowl, close-up creature vocalization, clean recording |
| `usa_puma_blesse` | 1 s | 3 | Mountain lion, spitting snarl, close-up creature vocalization, clean recording |
| `usa_puma_mort` | 2 s | 2 | Mountain lion, low growl trailing off, close-up creature vocalization, clean recording |
| `usa_pygargue_cri` | 2 s | 4 | Bald eagle, series of high thin piping chirps, close-up creature vocalization, clean recording |
| `usa_pygargue_blesse` | 1 s | 3 | Bald eagle, sharp single shriek, close-up creature vocalization, clean recording |
| `usa_pygargue_mort` | 2 s | 2 | Bald eagle, weak falling whistle, close-up creature vocalization, clean recording |
| `usa_condor_cri` | 2 s | 4 | California condor, low hissing grunt and slow heavy wing beat, close-up creature vocalization, clean recording |
| `usa_condor_blesse` | 1 s | 3 | California condor, harsh hiss, close-up creature vocalization, clean recording |
| `usa_condor_mort` | 2 s | 2 | California condor, wheezing breath and feathers rustling, close-up creature vocalization, clean recording |
| `usa_crotale_cri` | 2 s | 4 | Rattlesnake, dry fast tail rattle buzz, close-up creature vocalization, clean recording |
| `usa_crotale_blesse` | 1 s | 3 | Rattlesnake, sudden tense hiss, close-up creature vocalization, clean recording |
| `usa_crotale_mort` | 2 s | 2 | Rattlesnake, rattle slowing down to a stop, close-up creature vocalization, clean recording |
| `usa_tatou_cri` | 2 s | 4 | Nine-banded armadillo, soft snuffling grunts and dry leaf scratching, close-up creature vocalization, clean recording |
| `usa_tatou_blesse` | 1 s | 3 | Nine-banded armadillo, short squeaky grunt, close-up creature vocalization, clean recording |
| `usa_tatou_mort` | 2 s | 2 | Nine-banded armadillo, small sighing grunt, close-up creature vocalization, clean recording |
| `usa_geocoucou_cri` | 2 s | 4 | Roadrunner bird, descending cooing notes and bill clatter, close-up creature vocalization, clean recording |
| `usa_geocoucou_blesse` | 1 s | 3 | Roadrunner bird, sharp bill clack, close-up creature vocalization, clean recording |
| `usa_geocoucou_mort` | 2 s | 2 | Roadrunner bird, soft falling coo, close-up creature vocalization, clean recording |
| `usa_tortue_du_desert_cri` | 2 s | 4 | Desert tortoise, slow hollow throat grunt, close-up creature vocalization, clean recording |
| `usa_tortue_du_desert_blesse` | 1 s | 3 | Desert tortoise, short hiss of breath, shell scrape, close-up creature vocalization, clean recording |
| `usa_tortue_du_desert_mort` | 2 s | 2 | Desert tortoise, long quiet exhale, close-up creature vocalization, clean recording |
| `usa_castor_cri` | 2 s | 4 | Beaver, soft nasal whining murmur, close-up creature vocalization, clean recording |
| `usa_castor_blesse` | 1 s | 3 | Beaver, loud flat tail slap on water, close-up creature vocalization, clean recording |
| `usa_castor_mort` | 2 s | 2 | Beaver, small whining sigh, close-up creature vocalization, clean recording |
| `usa_alligator_cri` | 2 s | 4 | Large alligator, infrasonic bellowing rumble over swamp water, close-up creature vocalization, clean recording |
| `usa_alligator_blesse` | 1 s | 3 | Large alligator, open-mouth hiss and jaw snap, close-up creature vocalization, clean recording |
| `usa_alligator_mort` | 2 s | 2 | Large alligator, deep bubbling growl fading, close-up creature vocalization, clean recording |
| `usa_tortue_happeuse_cri` | 2 s | 4 | Snapping turtle, harsh hiss and dry beak snap, close-up creature vocalization, clean recording |
| `usa_tortue_happeuse_blesse` | 1 s | 3 | Snapping turtle, fast beak snap, close-up creature vocalization, clean recording |
| `usa_tortue_happeuse_mort` | 2 s | 2 | Snapping turtle, slow hissing exhale, close-up creature vocalization, clean recording |
| `usa_loutre_de_mer_cri` | 2 s | 4 | Sea otter, high squeaky chatter, shell tapped on a stone, close-up creature vocalization, clean recording |
| `usa_loutre_de_mer_blesse` | 1 s | 3 | Sea otter, sharp squeal, close-up creature vocalization, clean recording |
| `usa_loutre_de_mer_mort` | 2 s | 2 | Sea otter, soft fading squeak, close-up creature vocalization, clean recording |
| `usa_lamantin_cri` | 2 s | 4 | Manatee, underwater chirping squeaks, soft bubbles, close-up creature vocalization, clean recording |
| `usa_lamantin_blesse` | 1 s | 3 | Manatee, short underwater squeak, close-up creature vocalization, clean recording |
| `usa_lamantin_mort` | 2 s | 2 | Manatee, slow bubbles and a low hum, close-up creature vocalization, clean recording |
| `usa_baleine_cri` | 2 s | 4 | Humpback whale, long melodic underwater whale song phrase, deep reverberation, close-up creature vocalization, clean recording |
| `usa_baleine_blesse` | 1 s | 3 | Humpback whale, short low underwater moan, close-up creature vocalization, clean recording |
| `usa_baleine_mort` | 2 s | 2 | Humpback whale, slow descending underwater groan, close-up creature vocalization, clean recording |
| `usa_otarie_cri` | 2 s | 4 | California sea lion, loud honking barks, close-up creature vocalization, clean recording |
| `usa_otarie_blesse` | 1 s | 3 | California sea lion, short rough bark, close-up creature vocalization, clean recording |
| `usa_otarie_mort` | 2 s | 2 | California sea lion, tired falling bark, close-up creature vocalization, clean recording |
| `usa_colibri_cri` | 2 s | 4 | Hummingbird, tiny buzzing wing hum with fast chips, close-up creature vocalization, clean recording |
| `usa_colibri_blesse` | 1 s | 3 | Hummingbird, single sharp chip, close-up creature vocalization, clean recording |
| `usa_colibri_mort` | 2 s | 2 | Hummingbird, wing hum stopping, close-up creature vocalization, clean recording |
| `usa_jackalope_cri` | 2 s | 4 | Large antlered hare, soft grunting purr and a short nasal yodel, close-up creature vocalization, clean recording |
| `usa_jackalope_blesse` | 1 s | 3 | Large antlered hare, sharp high squeal, close-up creature vocalization, clean recording |
| `usa_jackalope_mort` | 2 s | 2 | Large antlered hare, small fading grunt, close-up creature vocalization, clean recording |
| `usa_squonk_cri` | 2 s | 4 | Small sad wrinkled creature, soft pitiful sobbing sniffles, wet nose, close-up creature vocalization, clean recording |
| `usa_squonk_blesse` | 1 s | 3 | Small sad wrinkled creature, hiccuping whimper, close-up creature vocalization, clean recording |
| `usa_squonk_mort` | 2 s | 2 | Small sad wrinkled creature, last sniffle dissolving into water drops, close-up creature vocalization, clean recording |
| `usa_hidebehind_cri` | 2 s | 4 | Tall thin forest monster, close dry breathing behind a tree, faint wooden creak, close-up creature vocalization, clean recording |
| `usa_hidebehind_blesse` | 1 s | 3 | Tall thin forest monster, hissing snarl, close-up creature vocalization, clean recording |
| `usa_hidebehind_mort` | 2 s | 2 | Tall thin forest monster, long hollow exhale and dry leaves, close-up creature vocalization, clean recording |
| `usa_splintercat_cri` | 2 s | 4 | Stocky wild cat, rough growling meow with wood splinters cracking, close-up creature vocalization, clean recording |
| `usa_splintercat_blesse` | 1 s | 3 | Stocky wild cat, spitting hiss, close-up creature vocalization, clean recording |
| `usa_splintercat_mort` | 2 s | 2 | Stocky wild cat, low growl collapsing, close-up creature vocalization, clean recording |
| `usa_chat_cactus_cri` | 2 s | 4 | Desert cat covered with spines, drunken warbling yowl, dry spines rattling, close-up creature vocalization, clean recording |
| `usa_chat_cactus_blesse` | 1 s | 3 | Desert cat covered with spines, short prickly hiss, close-up creature vocalization, clean recording |
| `usa_chat_cactus_mort` | 2 s | 2 | Desert cat covered with spines, falling slurred meow, close-up creature vocalization, clean recording |
| `usa_hugag_cri` | 2 s | 4 | Giant long-legged moose-like beast, very deep slow lowing, huge lungs, close-up creature vocalization, clean recording |
| `usa_hugag_blesse` | 1 s | 3 | Giant long-legged moose-like beast, startled deep honk, close-up creature vocalization, clean recording |
| `usa_hugag_mort` | 2 s | 2 | Giant long-legged moose-like beast, long groan and a heavy tree-like fall, close-up creature vocalization, clean recording |
| `usa_wampus_cri` | 2 s | 4 | Large mountain cat monster, low menacing growl turning into a wail, close-up creature vocalization, clean recording |
| `usa_wampus_blesse` | 1 s | 3 | Large mountain cat monster, sharp furious snarl, close-up creature vocalization, clean recording |
| `usa_wampus_mort` | 2 s | 2 | Large mountain cat monster, wail fading into a growl, close-up creature vocalization, clean recording |
| `usa_cavalier_sans_tete_cri` | 2 s | 4 | Ghostly rider on a black horse, horse snort, leather creak, hollow ghostly laugh, close-up creature vocalization, clean recording |
| `usa_cavalier_sans_tete_blesse` | 1 s | 3 | Ghostly rider on a black horse, metallic clang and angry horse neigh, close-up creature vocalization, clean recording |
| `usa_cavalier_sans_tete_mort` | 2 s | 2 | Ghostly rider on a black horse, distant neigh swallowed by wind, close-up creature vocalization, clean recording |
| `usa_diable_du_new_jersey_cri` | 2 s | 4 | Winged goat-headed creature, chilling screech between a goat and a woman, close-up creature vocalization, clean recording |
| `usa_diable_du_new_jersey_blesse` | 1 s | 3 | Winged goat-headed creature, short harsh shriek, close-up creature vocalization, clean recording |
| `usa_diable_du_new_jersey_mort` | 2 s | 2 | Winged goat-headed creature, shriek falling away with leathery wing flaps, close-up creature vocalization, clean recording |
| `usa_bigfoot_cri` | 2 s | 4 | Huge hairy ape-man, deep far-carrying whoop and wood knock, close-up creature vocalization, clean recording |
| `usa_bigfoot_blesse` | 1 s | 3 | Huge hairy ape-man, surprised heavy grunt, close-up creature vocalization, clean recording |
| `usa_bigfoot_mort` | 2 s | 2 | Huge hairy ape-man, long low moan, close-up creature vocalization, clean recording |
| `usa_snallygaster_cri` | 2 s | 4 | Metal-beaked flying reptile, steam-like shriek and metal beak clack, close-up creature vocalization, clean recording |
| `usa_snallygaster_blesse` | 1 s | 3 | Metal-beaked flying reptile, grinding metallic squawk, close-up creature vocalization, clean recording |
| `usa_snallygaster_mort` | 2 s | 2 | Metal-beaked flying reptile, falling whistle and iron clatter, close-up creature vocalization, clean recording |
| `usa_automate_d_acier_cri` | 2 s | 4 | Riveted steel walking automaton, clanking gears, steam puff, low mechanical hum, close-up creature vocalization, clean recording |
| `usa_automate_d_acier_blesse` | 1 s | 3 | Riveted steel walking automaton, ringing hammer blow on boiler plate, close-up creature vocalization, clean recording |
| `usa_automate_d_acier_mort` | 2 s | 2 | Riveted steel walking automaton, gears grinding to a halt, steam escaping, close-up creature vocalization, clean recording |
| `usa_homme_papillon_cri` | 2 s | 4 | Moth-like winged figure, soft low flutter of huge velvet wings, faint electric buzz, close-up creature vocalization, clean recording |
| `usa_homme_papillon_blesse` | 1 s | 3 | Moth-like winged figure, dry papery flutter, close-up creature vocalization, clean recording |
| `usa_homme_papillon_mort` | 2 s | 2 | Moth-like winged figure, wings dispersing into dust, close-up creature vocalization, clean recording |
| `usa_baleine_blanche_cri` | 2 s | 4 | Colossal old sperm whale, powerful slow sonar clicks and a deep underwater roar, close-up creature vocalization, clean recording |
| `usa_baleine_blanche_blesse` | 1 s | 3 | Colossal old sperm whale, thunderous underwater bellow, close-up creature vocalization, clean recording |
| `usa_baleine_blanche_mort` | 2 s | 2 | Colossal old sperm whale, immense fading groan with rising bubbles, close-up creature vocalization, clean recording |
| `usa_marteau_a_vapeur_cri` | 2 s | 4 | Gigantic steam-driven rock drill, pistons pounding, hissing steam, iron ringing in a tunnel, close-up creature vocalization, clean recording |
| `usa_marteau_a_vapeur_blesse` | 1 s | 3 | Gigantic steam-driven rock drill, boiler plate clang and steam burst, close-up creature vocalization, clean recording |
| `usa_marteau_a_vapeur_mort` | 2 s | 2 | Gigantic steam-driven rock drill, machine losing pressure, rods slowing, last heavy clank, close-up creature vocalization, clean recording |
| `usa_pirate_noye_cri` | 2 s | 4 | Drowned sailor ghost, gurgling wet laugh, chains dripping, close-up creature vocalization, clean recording |
| `usa_pirate_noye_blesse` | 1 s | 3 | Drowned sailor ghost, bubbling growl, close-up creature vocalization, clean recording |
| `usa_pirate_noye_mort` | 2 s | 2 | Drowned sailor ghost, gurgle sinking away under water, close-up creature vocalization, clean recording |
| `usa_mineur_fantome_cri` | 2 s | 4 | Ghost miner, hollow tunnel whisper and pickaxe taps, close-up creature vocalization, clean recording |
| `usa_mineur_fantome_blesse` | 1 s | 3 | Ghost miner, dry echoing gasp, close-up creature vocalization, clean recording |
| `usa_mineur_fantome_mort` | 2 s | 2 | Ghost miner, sigh fading down a mine shaft, close-up creature vocalization, clean recording |
| `usa_hors_la_loi_fantome_cri` | 2 s | 4 | Ghost cowboy outlaw, breathy ghostly chuckle with spur jingle, close-up creature vocalization, clean recording |
| `usa_hors_la_loi_fantome_blesse` | 1 s | 3 | Ghost cowboy outlaw, ghostly angry grunt, close-up creature vocalization, clean recording |
| `usa_hors_la_loi_fantome_mort` | 2 s | 2 | Ghost cowboy outlaw, spurs jingling away into wind, close-up creature vocalization, clean recording |
| `usa_epouvantail_cri` | 2 s | 4 | Walking straw scarecrow, dry straw rustling, creaking wooden pole, low hoarse whisper, close-up creature vocalization, clean recording |
| `usa_epouvantail_blesse` | 1 s | 3 | Walking straw scarecrow, straw tearing and a wooden crack, close-up creature vocalization, clean recording |
| `usa_epouvantail_mort` | 2 s | 2 | Walking straw scarecrow, straw bundle collapsing, pole clattering on the ground, close-up creature vocalization, clean recording |
| `usa_feu_des_marais_cri` | 2 s | 4 | Floating swamp light, soft flickering gas flame with glassy shimmer, close-up creature vocalization, clean recording |
| `usa_feu_des_marais_blesse` | 1 s | 3 | Floating swamp light, bright crackling spark, close-up creature vocalization, clean recording |
| `usa_feu_des_marais_mort` | 2 s | 2 | Floating swamp light, flame puffed out, close-up creature vocalization, clean recording |

## 2. Les effets (17 fiches)

| Nom | Durée | Variantes | Description |
|---|---|---|---|
| `usa_grondement` | 2 s | 3 | Large wild mammal warning growl, low and close, long exhale through the nose |
| `usa_sonnette` | 1.5 s | 3 | Rattlesnake tail warning, dry fast buzzing rattle, very close |
| `usa_sifflement` | 1 s | 3 | Prairie rodent alarm whistle, single bright piercing note outdoors |
| `usa_jet` | 1 s | 3 | Short pressurized liquid spray, quick wet hiss |
| `usa_coquillage` | 1 s | 3 | Shellfish cracked open on a flat stone, two taps then a crack |
| `usa_souffle` | 3 s | 3 | Whale blowhole exhale at the surface, powerful misty burst, water raining back on the sea |
| `usa_ronge` | 2 s | 3 | Beaver teeth gnawing a tree trunk, fast wooden scraping, chips falling |
| `usa_pleure` | 2 s | 3 | Small creature sobbing softly, sniffling and hiccuping |
| `usa_cri_lointain` | 3 s | 3 | Chilling inhuman shriek far away across a foggy pine forest at night, long echo |
| `usa_galop` | 2 s | 3 | Heavy horse galloping on a dirt road at night, close pass-by |
| `usa_vapeur` | 2 s | 3 | Large steam valve burst, violent white-noise hiss tapering off |
| `usa_marteau` | 1.5 s | 4 | Enormous steel hammer striking rock in a tunnel, metallic ring, stone chips, short reverb |
| `usa_geante` | 3 s | 2 | Gigantic whale breaching and crashing on the ocean, massive deep splash, foam |
| `usa_automate` | 2 s | 3 | Heavy steel machine starting up, gears engaging, chain tension, steam puff |
| `usa_miaule` | 2 s | 3 | Wild cat yowling drunkenly in the desert at night, wavering pitch |
| `usa_bec` | 1.5 s | 3 | Metal beak snapping shut during a dive, rushing air then a hard steel clack |
| `usa_fend` | 1.5 s | 3 | Thick tree trunk split in half by an impact, loud crack, splinters flying |

## 3. Les musiques (20 morceaux)

| Nom | Durée | Où | Description |
|---|---|---|---|
| `usa_cote` | 150 s | Côtes et tourbières de l'est | Atlantic lighthouse morning, slow concertina and nylon guitar, soft upright bass, wide calm, gentle sea-shanty flavor, 70 BPM, instrumental |
| `usa_automne` | 150 s | Forêts d'automne | Autumn hardwood forest, warm string quartet and dulcimer, hymn-like early American harmony, nostalgic, 72 BPM, instrumental |
| `usa_appalaches` | 150 s | Appalaches | Appalachian mountain waltz, solo fiddle, clawhammer banjo, dulcimer drone, misty and tender, 84 BPM, instrumental |
| `usa_nord` | 150 s | Bois et lacs du nord | Northern lakes at dawn, solo clarinet over soft strings and harp, spacious, loon-like phrases, 60 BPM, instrumental |
| `usa_midwest` | 150 s | Chênes et savanes | Open oak savanna, fingerpicked acoustic guitar, light harmonica, pastoral strings, optimistic, 80 BPM, instrumental |
| `usa_sud` | 150 s | Pinèdes du sud | Slow Delta blues, resonator slide guitar, foot stomp, humid evening, sparse, 66 BPM, instrumental |
| `usa_bayou` | 150 s | Bayou et mangroves | Bayou at dusk, accordion and fiddle lullaby, soft frottoir, deep upright bass, mysterious, 76 BPM, instrumental |
| `usa_plaines` | 170 s | Grandes plaines | Vast prairie under a huge sky, open-fifth strings, solo horn, slow hopeful theme in mid-century American orchestral style, 68 BPM, instrumental |
| `usa_badlands` | 150 s | Badlands et sapins noirs | Eroded badlands, low cello ostinato, bowed psaltery, distant timpani, austere beauty, 64 BPM, instrumental |
| `usa_texas` | 150 s | Texas et Sonora | Desert border evening, two nylon guitars, muted trumpet, light guitarron, warm and dignified, 88 BPM, instrumental |
| `usa_rocheuses` | 160 s | Rocheuses | High alpine peaks, French horns and shimmering strings, celesta snow sparkle, majestic and calm, 66 BPM, instrumental |
| `usa_geysers` | 150 s | Geysers et volcans | Geothermal basin, bubbling marimba patterns, soft woodwinds, deep warm synth pad, curious, 78 BPM, instrumental |
| `usa_desert` | 150 s | Déserts de sel et d'armoise | Empty salt flat at noon, lonely pedal steel guitar, sparse piano, heat-shimmer pads, 56 BPM, instrumental |
| `usa_canyon` | 170 s | Canyons et plateaux rouges | Immense red canyon at sunset, solo oboe, slow brass chorale, wide reverberant strings, awe, 58 BPM, instrumental |
| `usa_geants` | 160 s | Séquoias et forêt pluviale | Ancient giant trees in fog, low strings, alto flute, soft bell tones, reverent and still, 54 BPM, instrumental |
| `usa_californie` | 150 s | Collines dorées | Golden hills in late sun, gentle ragtime-tinged piano, brushed snare, warm clarinet, 92 BPM, instrumental |
| `usa_large` | 150 s | Pacifique et varech | Underwater kelp cathedral light, harp arpeggios, vibraphone, slow swelling strings, 60 BPM, instrumental |
| `usa_ville` | 170 s | Dans la grande ville | 1920s art deco city at night, small swing jazz combo, muted trumpet, stride piano, brushed drums, elegant, 112 BPM, instrumental |
| `usa_bourg` | 150 s | Dans les bourgs | Small frontier town at noon, upright saloon piano, banjo, harmonica, friendly ragtime feel, 100 BPM, instrumental |
| `usa_boss` | 120 s | Contre la Baleine blanche et le Marteau à vapeur | Epic duel, pounding work-song rhythm on anvils and low drums, driving strings, growling brass, relentless, 132 BPM, seamless loop, instrumental |

*Maple Leaf Rag* (Scott Joplin, 1899) est dans le domaine public : une interprétation peut remplacer une variante de `usa_bourg`.
