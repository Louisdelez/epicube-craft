# Les sons et les musiques de la Suisse (lot M16)

La liste à mettre dans l'app **Epicube Sons**, puis à générer. Les descriptions sont en anglais de sonothèque, prêtes à coller ; chacune se suffit à elle-même.

**Comment les poser.** Comme pour les USA ([sons-usa.md](sons-usa.md)) : un bruitage se range dans `audio/sfx/<nom>_<n>.mp3`, une musique dans `audio/musique/<nom>_<n>.mp3` (`n` : 1, 2, 3… pour les variantes). Le jeu prend le fichier dès qu'il existe. Tant qu'il manque, il joue le son le plus proche qu'il a déjà : rien n'est muet.

**Réglages.** Bruitages : outil Sound Effects, influence du texte 35 %, sans boucle. Musiques : instrumentales, sans boucle, sauf `suisse_boss`.

**Ce qu'on ne génère pas** : le yodel. Une vraie voix vaudrait mieux qu'une voix générée (voir [05-objets.md](plan-suisse/05-objets.md)).

**Ce qui est déjà partagé** : les gestes des créatures (le souffle, la glace qui se fend, le marteau, l'automate qui démarre) prennent les effets `usa_…` de la liste des USA. Il n'y a rien à refaire.

## 1. Les cloches (à faire en premier)

Elles font le pays. Chaque bête d'alpage fait tinter la sienne de temps en temps.

| Nom | Durée | Variantes | Description |
|---|---|---|---|
| `suisse_cloche_grave` | 2 s | 6 | Large forged cow bell on a grazing cow, two or three slow deep hollow clangs, alpine meadow, natural outdoor air, clean recording |
| `suisse_cloche_aigue` | 1.5 s | 5 | Small bright goat bell, three quick light clinks, alpine meadow, natural outdoor air, clean recording |

## 2. Les voix (45 créatures, 135 fiches)

Aucune ne parle : ni mot, ni phrase, dans aucune langue. La salamandre, l'apollon, les poissons et l'écrevisse se taisent.

| Nom | Durée | Variantes | Description |
|---|---|---|---|
| `suisse_vache_brune_cri` | 2 s | 4 | Brown Alpine cow, deep warm moo, calm and chesty, close-up, clean recording |
| `suisse_vache_brune_blesse` | 1 s | 3 | Brown Alpine cow, short surprised low, close-up, clean recording |
| `suisse_vache_brune_mort` | 2 s | 2 | Brown Alpine cow, long fading low moo, close-up, clean recording |
| `suisse_vache_tachetee_cri` | 2 s | 4 | Red and white spotted dairy cow, round friendly moo, slightly nasal, close-up, clean recording |
| `suisse_vache_tachetee_blesse` | 1 s | 3 | Red and white spotted dairy cow, quick startled moo, close-up, clean recording |
| `suisse_vache_tachetee_mort` | 2 s | 2 | Red and white spotted dairy cow, slow descending moo, close-up, clean recording |
| `suisse_vache_d_herens_cri` | 2 s | 4 | Small stocky black mountain fighting cow, deep growling bellow, stubborn and strong, close-up, clean recording |
| `suisse_vache_d_herens_blesse` | 1 s | 3 | Small stocky black mountain fighting cow, sharp angry snort, close-up, clean recording |
| `suisse_vache_d_herens_mort` | 2 s | 2 | Small stocky black mountain fighting cow, rough collapsing bellow, close-up, clean recording |
| `suisse_chevre_a_col_noir_cri` | 2 s | 4 | Long-haired mountain goat, bright shaky bleat, playful, close-up, clean recording |
| `suisse_chevre_a_col_noir_blesse` | 1 s | 3 | Long-haired mountain goat, short high bleat, close-up, clean recording |
| `suisse_chevre_a_col_noir_mort` | 2 s | 2 | Long-haired mountain goat, weak trailing bleat, close-up, clean recording |
| `suisse_mouton_nez_noir_cri` | 2 s | 4 | Large woolly mountain sheep, soft low baa, muffled by thick wool, close-up, clean recording |
| `suisse_mouton_nez_noir_blesse` | 1 s | 3 | Large woolly mountain sheep, short worried baa, close-up, clean recording |
| `suisse_mouton_nez_noir_mort` | 2 s | 2 | Large woolly mountain sheep, long tired baa, close-up, clean recording |
| `suisse_saint_bernard_cri` | 2 s | 4 | Huge gentle mountain rescue dog, single deep booming bark, reverberant in snow, close-up, clean recording |
| `suisse_saint_bernard_blesse` | 1 s | 3 | Huge gentle mountain rescue dog, low whimper, close-up, clean recording |
| `suisse_saint_bernard_mort` | 2 s | 2 | Huge gentle mountain rescue dog, slow heavy sigh, close-up, clean recording |
| `suisse_bouvier_cri` | 2 s | 4 | Bernese herding dog, two cheerful medium barks, close-up, clean recording |
| `suisse_bouvier_blesse` | 1 s | 3 | Bernese herding dog, short yelp, close-up, clean recording |
| `suisse_bouvier_mort` | 2 s | 2 | Bernese herding dog, soft fading whine, close-up, clean recording |
| `suisse_montagnard_cri` | 2 s | 4 | Friendly mountain villager, low wordless humming greeting, no words, close-up, clean recording |
| `suisse_montagnard_blesse` | 1 s | 3 | Friendly mountain villager, short surprised grunt, close-up, clean recording |
| `suisse_montagnard_mort` | 2 s | 2 | Friendly mountain villager, tired breath out, close-up, clean recording |
| `suisse_porteur_de_borne_cri` | 2 s | 4 | Bent ghostly farmer carrying a burning stone, hollow moaning groan, stone grinding, no words, close-up, clean recording |
| `suisse_porteur_de_borne_blesse` | 1 s | 3 | Bent ghostly farmer carrying a burning stone, dull rocky grunt, close-up, clean recording |
| `suisse_porteur_de_borne_mort` | 2 s | 2 | Bent ghostly farmer carrying a burning stone, moan crumbling into falling gravel, close-up, clean recording |
| `suisse_reitre_de_fer_cri` | 2 s | 4 | Empty suit of iron armor, hollow metallic breathing, plates creaking, close-up, clean recording |
| `suisse_reitre_de_fer_blesse` | 1 s | 3 | Empty suit of iron armor, iron plate struck once, short ring, close-up, clean recording |
| `suisse_reitre_de_fer_mort` | 2 s | 2 | Empty suit of iron armor, armor collapsing in a heap on stone, close-up, clean recording |
| `suisse_cristallier_de_glace_cri` | 2 s | 4 | Frozen crystal hunter, brittle icy whisper, glass tinkling, no words, close-up, clean recording |
| `suisse_cristallier_de_glace_blesse` | 1 s | 3 | Frozen crystal hunter, sharp ice crack, close-up, clean recording |
| `suisse_cristallier_de_glace_mort` | 2 s | 2 | Frozen crystal hunter, ice figure shattering into small shards, close-up, clean recording |
| `suisse_bonhomme_d_hiver_cri` | 2 s | 4 | Walking snowman, packed snow creaking, low wooden chuckle, close-up, clean recording |
| `suisse_bonhomme_d_hiver_blesse` | 1 s | 3 | Walking snowman, soft thump in packed snow, close-up, clean recording |
| `suisse_bonhomme_d_hiver_mort` | 2 s | 2 | Walking snowman, large snow lump falling apart, sticks dropping, close-up, clean recording |
| `suisse_vouivre_cri` | 2 s | 4 | Winged water serpent, long eerie high hiss ending in a bird-like cry over water, close-up, clean recording |
| `suisse_vouivre_blesse` | 1 s | 3 | Winged water serpent, quick furious hiss, close-up, clean recording |
| `suisse_vouivre_mort` | 2 s | 2 | Winged water serpent, descending wailing hiss, wet splash, close-up, clean recording |
| `suisse_basilic_cri` | 2 s | 4 | Half rooster half snake, hoarse twisted rooster crow with a hissing tail, close-up, clean recording |
| `suisse_basilic_blesse` | 1 s | 3 | Half rooster half snake, short choking cluck, close-up, clean recording |
| `suisse_basilic_mort` | 2 s | 2 | Half rooster half snake, crow turning into cracking stone, close-up, clean recording |
| `suisse_dahu_cri` | 2 s | 4 | Shy imaginary mountain chamois, short nasal whistle-bleat with a comic wobble, close-up, clean recording |
| `suisse_dahu_blesse` | 1 s | 3 | Shy imaginary mountain chamois, quick startled whistle, close-up, clean recording |
| `suisse_dahu_mort` | 2 s | 2 | Shy imaginary mountain chamois, soft fading bleat, close-up, clean recording |
| `suisse_diable_du_pont_cri` | 2 s | 4 | Elegant folktale devil, low amused chuckle, rubbing hands, no words, close-up, clean recording |
| `suisse_diable_du_pont_blesse` | 1 s | 3 | Elegant folktale devil, annoyed snort, close-up, clean recording |
| `suisse_diable_du_pont_mort` | 2 s | 2 | Elegant folktale devil, furious howl, foot stamp, puff of sulfur, close-up, clean recording |
| `suisse_nain_de_montagne_cri` | 2 s | 4 | Tiny bearded mountain dwarf, gruff little humming, no words, close-up, clean recording |
| `suisse_nain_de_montagne_blesse` | 1 s | 3 | Tiny bearded mountain dwarf, small offended grunt, close-up, clean recording |
| `suisse_nain_de_montagne_mort` | 2 s | 2 | Tiny bearded mountain dwarf, pop and a tiny gust of wind, close-up, clean recording |
| `suisse_servan_cri` | 2 s | 4 | Shy barn spirit, soft breathy giggle in a hayloft, no words, close-up, clean recording |
| `suisse_servan_blesse` | 1 s | 3 | Shy barn spirit, tiny squeak, close-up, clean recording |
| `suisse_servan_mort` | 2 s | 2 | Shy barn spirit, whisper dissolving in the air, close-up, clean recording |
| `suisse_automate_horloger_cri` | 2 s | 4 | Human-sized clockwork automaton, steady ticking, brass gears turning, small bell chime, close-up, clean recording |
| `suisse_automate_horloger_blesse` | 1 s | 3 | Human-sized clockwork automaton, brass panel struck, spring twang, close-up, clean recording |
| `suisse_automate_horloger_mort` | 2 s | 2 | Human-sized clockwork automaton, mainspring unwinding, gears slowing to a stop, close-up, clean recording |
| `suisse_creature_du_glacier_cri` | 2 s | 4 | Immense sorrowful giant on a glacier, deep lonely sigh in the wind, no words, close-up, clean recording |
| `suisse_creature_du_glacier_blesse` | 1 s | 3 | Immense sorrowful giant on a glacier, low pained rumble, close-up, clean recording |
| `suisse_creature_du_glacier_mort` | 2 s | 2 | Immense sorrowful giant on a glacier, long slow exhale fading in the snowstorm, close-up, clean recording |
| `suisse_marcheur_du_glacier_cri` | 2 s | 4 | Silent ghost procession walker, distant breathy wind through a hood, faint lantern creak, no words, close-up, clean recording |
| `suisse_marcheur_du_glacier_blesse` | 1 s | 3 | Silent ghost procession walker, cold gust, close-up, clean recording |
| `suisse_marcheur_du_glacier_mort` | 2 s | 2 | Silent ghost procession walker, wind fading to silence, close-up, clean recording |
| `suisse_rollibock_cri` | 4 s | 4 | House-sized ice-armored billy goat, enormous growling bleat echoing across a glacier, ice cracking, close-up, clean recording |
| `suisse_rollibock_blesse` | 1.5 s | 3 | House-sized ice-armored billy goat, ice plate shattering, angry roar, close-up, clean recording |
| `suisse_rollibock_mort` | 4 s | 2 | House-sized ice-armored billy goat, colossal roar, whole ice armor breaking apart, close-up, clean recording |
| `suisse_dragon_du_pilate_cri` | 4 s | 4 | Great mountain dragon, vast deep roar rolling between peaks, wing leather snapping, close-up, clean recording |
| `suisse_dragon_du_pilate_blesse` | 1.5 s | 3 | Great mountain dragon, harsh enraged roar, close-up, clean recording |
| `suisse_dragon_du_pilate_mort` | 4 s | 2 | Great mountain dragon, long falling roar ending in a heavy crash, close-up, clean recording |
| `suisse_servante_a_the_cri` | 2 s | 4 | Small wooden tea-serving doll automaton, light wooden clicking walk, soft spring ticking, close-up, clean recording |
| `suisse_servante_a_the_blesse` | 1 s | 3 | Small wooden tea-serving doll automaton, tiny wooden knock, close-up, clean recording |
| `suisse_servante_a_the_mort` | 2 s | 2 | Small wooden tea-serving doll automaton, spring unwinding, small wooden clatter, close-up, clean recording |
| `suisse_bouquetin_des_alpes_cri` | 2 s | 4 | Alpine ibex, short sharp nasal whistle-snort on a cliff, close-up, clean recording |
| `suisse_bouquetin_des_alpes_blesse` | 1 s | 3 | Alpine ibex, startled snort, close-up, clean recording |
| `suisse_bouquetin_des_alpes_mort` | 2 s | 2 | Alpine ibex, low fading bleat, close-up, clean recording |
| `suisse_chamois_cri` | 2 s | 4 | Chamois, quick hissing alarm whistle through the nose, close-up, clean recording |
| `suisse_chamois_blesse` | 1 s | 3 | Chamois, short high bleat, close-up, clean recording |
| `suisse_chamois_mort` | 2 s | 2 | Chamois, weak fading bleat, close-up, clean recording |
| `suisse_marmotte_cri` | 2 s | 4 | Alpine marmot, one piercing clear alarm whistle echoing in a mountain valley, close-up, clean recording |
| `suisse_marmotte_blesse` | 1 s | 3 | Alpine marmot, quick angry squeak, close-up, clean recording |
| `suisse_marmotte_mort` | 2 s | 2 | Alpine marmot, descending squeak, close-up, clean recording |
| `suisse_lievre_variable_cri` | 2 s | 4 | Mountain hare, soft nose snuffle and a foot thump in snow, close-up, clean recording |
| `suisse_lievre_variable_blesse` | 1 s | 3 | Mountain hare, short squeal, close-up, clean recording |
| `suisse_lievre_variable_mort` | 2 s | 2 | Mountain hare, thin fading squeal, close-up, clean recording |
| `suisse_hermine_cri` | 2 s | 4 | Stoat, fast tiny chattering trill, close-up, clean recording |
| `suisse_hermine_blesse` | 1 s | 3 | Stoat, sharp squeak, close-up, clean recording |
| `suisse_hermine_mort` | 2 s | 2 | Stoat, thin fading squeak, close-up, clean recording |
| `suisse_lagopede_cri` | 2 s | 4 | Rock ptarmigan, dry croaking belching cackle, close-up, clean recording |
| `suisse_lagopede_blesse` | 1 s | 3 | Rock ptarmigan, startled cluck and wing flutter, close-up, clean recording |
| `suisse_lagopede_mort` | 2 s | 2 | Rock ptarmigan, soft fading cluck, feathers, close-up, clean recording |
| `suisse_aigle_royal_cri` | 2 s | 4 | Golden eagle, two thin high yelping calls far up in the sky, close-up, clean recording |
| `suisse_aigle_royal_blesse` | 1 s | 3 | Golden eagle, harsh short scream, close-up, clean recording |
| `suisse_aigle_royal_mort` | 2 s | 2 | Golden eagle, falling cry, heavy wings, close-up, clean recording |
| `suisse_gypaete_barbu_cri` | 2 s | 4 | Bearded vulture, thin trembling high whistle in the wind, close-up, clean recording |
| `suisse_gypaete_barbu_blesse` | 1 s | 3 | Bearded vulture, hoarse squeal, close-up, clean recording |
| `suisse_gypaete_barbu_mort` | 2 s | 2 | Bearded vulture, falling whistle, heavy wings, close-up, clean recording |
| `suisse_cerf_des_alpes_cri` | 2 s | 4 | Red deer stag, long deep roaring bellow in an autumn forest, close-up, clean recording |
| `suisse_cerf_des_alpes_blesse` | 1 s | 3 | Red deer stag, short pained bark, close-up, clean recording |
| `suisse_cerf_des_alpes_mort` | 2 s | 2 | Red deer stag, groan fading out, close-up, clean recording |
| `suisse_chevreuil_cri` | 2 s | 4 | Roe deer, one hoarse dog-like bark in the forest, close-up, clean recording |
| `suisse_chevreuil_blesse` | 1 s | 3 | Roe deer, high short squeal, close-up, clean recording |
| `suisse_chevreuil_mort` | 2 s | 2 | Roe deer, soft fading whimper, close-up, clean recording |
| `suisse_lynx_cri` | 2 s | 4 | Eurasian lynx, hoarse eerie single yowl at dusk, close-up, clean recording |
| `suisse_lynx_blesse` | 1 s | 3 | Eurasian lynx, spitting hiss, close-up, clean recording |
| `suisse_lynx_mort` | 2 s | 2 | Eurasian lynx, low growl fading out, close-up, clean recording |
| `suisse_ours_brun_cri` | 2 s | 4 | European brown bear, deep breathy huff and low growl, close-up, clean recording |
| `suisse_ours_brun_blesse` | 1 s | 3 | European brown bear, angry short roar, close-up, clean recording |
| `suisse_ours_brun_mort` | 2 s | 2 | European brown bear, long heavy groan, close-up, clean recording |
| `suisse_ecureuil_roux_cri` | 2 s | 4 | Red squirrel, quick chuck-chuck chatter with tail flicks, close-up, clean recording |
| `suisse_ecureuil_roux_blesse` | 1 s | 3 | Red squirrel, sharp squeak, close-up, clean recording |
| `suisse_ecureuil_roux_mort` | 2 s | 2 | Red squirrel, tiny fading squeak, close-up, clean recording |
| `suisse_blaireau_cri` | 2 s | 4 | European badger, low snuffling and short growly churr, close-up, clean recording |
| `suisse_blaireau_blesse` | 1 s | 3 | European badger, angry snort, close-up, clean recording |
| `suisse_blaireau_mort` | 2 s | 2 | European badger, weak grunt, close-up, clean recording |
| `suisse_grand_tetras_cri` | 2 s | 4 | Western capercaillie, accelerating wooden clicks ending in a cork pop, close-up, clean recording |
| `suisse_grand_tetras_blesse` | 1 s | 3 | Western capercaillie, startled cluck, loud wings, close-up, clean recording |
| `suisse_grand_tetras_mort` | 2 s | 2 | Western capercaillie, soft fading cluck, feathers, close-up, clean recording |
| `suisse_cassenoix_cri` | 2 s | 4 | Spotted nutcracker, dry harsh rolling caw, twice, close-up, clean recording |
| `suisse_cassenoix_blesse` | 1 s | 3 | Spotted nutcracker, short rasping caw, close-up, clean recording |
| `suisse_cassenoix_mort` | 2 s | 2 | Spotted nutcracker, weak fading caw, close-up, clean recording |
| `suisse_vipere_aspic_cri` | 2 s | 4 | Asp viper, long low hiss in dry leaves, close-up, clean recording |
| `suisse_vipere_aspic_blesse` | 1 s | 3 | Asp viper, quick loud hiss, close-up, clean recording |
| `suisse_vipere_aspic_mort` | 2 s | 2 | Asp viper, hiss running out, close-up, clean recording |
| `suisse_sanglier_d_europe_cri` | 2 s | 4 | European wild boar, deep rooting grunts in dead leaves, close-up, clean recording |
| `suisse_sanglier_d_europe_blesse` | 1 s | 3 | European wild boar, loud angry squeal, close-up, clean recording |
| `suisse_sanglier_d_europe_mort` | 2 s | 2 | European wild boar, long falling squeal, close-up, clean recording |
| `suisse_cygne_cri` | 2 s | 4 | Mute swan, soft nasal snort and a low hiss on a lake, close-up, clean recording |
| `suisse_cygne_blesse` | 1 s | 3 | Mute swan, loud hiss, wing beat, close-up, clean recording |
| `suisse_cygne_mort` | 2 s | 2 | Mute swan, long fading sigh, water, close-up, clean recording |
| `suisse_grebe_huppe_cri` | 2 s | 4 | Great crested grebe, barking croaking call over a calm lake, close-up, clean recording |
| `suisse_grebe_huppe_blesse` | 1 s | 3 | Great crested grebe, short harsh croak, close-up, clean recording |
| `suisse_grebe_huppe_mort` | 2 s | 2 | Great crested grebe, fading croak, small splash, close-up, clean recording |
| `suisse_cigogne_cri` | 2 s | 4 | White stork, fast wooden bill clattering on a rooftop nest, close-up, clean recording |
| `suisse_cigogne_blesse` | 1 s | 3 | White stork, short hiss, one clack, close-up, clean recording |
| `suisse_cigogne_mort` | 2 s | 2 | White stork, slowing bill clatter, feathers, close-up, clean recording |

## 3. Les musiques (9 thèmes)

Une ou deux variantes par thème, soit une quinzaine de morceaux.

| Nom | Durée | Où | Description |
|---|---|---|---|
| `suisse_jura` | 150 s | Jura | Quiet pine ridges and watchmakers' farms, solo clarinet, soft clockwork-like celesta pattern, warm strings, 72 BPM, instrumental |
| `suisse_plateau` | 150 s | Plateau | Gentle farmland and lakes at noon, diatonic accordion, double bass, light clarinet, walking pace, friendly, 96 BPM, instrumental |
| `suisse_prealpes` | 150 s | Préalpes | Green alpine meadows, hammered dulcimer (hackbrett) and violin, open sunny melody, 88 BPM, instrumental |
| `suisse_hautes_alpes` | 170 s | Hautes Alpes | Sunrise over a great glacier, solo alphorn with long mountain echo, slow shimmering strings, awe, 54 BPM, instrumental |
| `suisse_grandes_vallees` | 150 s | Grandes vallées | Dry sunny valley between giant peaks, fifes and soft field drum far away, low strings, proud and simple, 76 BPM, instrumental |
| `suisse_alpes_du_sud` | 150 s | Alpes du Sud | Larch forest in clear autumn light, zither and cello duet, pure and nostalgic, 64 BPM, instrumental |
| `suisse_tessin` | 150 s | Tessin | Lakeside chestnut groves, mandolin and nylon guitar, warm evening serenade, 90 BPM, instrumental |
| `suisse_bourg` | 150 s | Dans les villages et les villes | Village square dance, accordion, clarinet, hammered dulcimer and upright bass, lively landler in three, 126 BPM, instrumental |
| `suisse_boss` | 120 s | Contre le Rollibock et le dragon du Pilate | Epic mountain duel, alphorn blasts, pounding deep drums, driving low strings, cracking ice percussion, 138 BPM, seamless loop, instrumental |
