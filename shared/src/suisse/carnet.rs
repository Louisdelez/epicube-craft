//! Le carnet de route de la Suisse (lot G15) : une ligne par chose, par bete, par lieu, en trois langues. Les faits viennent
//! des fiches du plan (`docs/plan-suisse/`), qui donnent leurs sources ; ce qui y est marque « A verifier » n'est pas ici.
//! Les choses faites l'une de l'autre partagent une ligne (`PAREILS`).
//!
//! Les pages noires (`PAGES`) se lisent la ou l'on passe. Celles sur les Yeniches, les Sinti, les enfants places et les
//! Amerindiens de Sutter portent `relire: true` : aucun carnet ne les montre tant que les gens dont elles parlent ne les
//! ont pas relues (voir `usa::nations::OUVERTES`).
use crate::carnet::{Carnet, Ligne};
use crate::gen::Seed;
use crate::items::Id;
use std::collections::HashMap;
use std::sync::OnceLock;

const fn l(cle: &'static str, fr: &'static str, en: &'static str, ja: &'static str) -> Ligne {
    Ligne { cle, texte: [fr, en, ja], relire: false }
}

const fn r(cle: &'static str, fr: &'static str, en: &'static str, ja: &'static str) -> Ligne {
    Ligne { cle, texte: [fr, en, ja], relire: true }
}

/// On ajoute a la fin : le rang voyage entre le serveur et le jeu.
pub static LIGNES: &[Ligne] = &[
    // ---------------------------------------------------------------- les arbres
    l("epicea", "L'arbre des chalets : la poutre, la planche, le bardeau, et le feu avec les restes.", "The tree of chalets: beam, plank, shingle, and the fire with what is left.", "山小屋の木。はりも板も屋根も、残りはたきぎに。"),
    l("sapin_blanc", "Haut et sombre. Il sait attendre des années à l'ombre des autres.", "Tall and dark. It can wait for years in the shade of others.", "高くて暗い木。ほかの木のかげで何年も待てる。"),
    l("hetre", "Sous lui, rien ne pousse : il garde toute la lumière. Il rend des faînes.", "Nothing grows beneath it: it keeps all the light. It gives beechnuts in return.", "下には何も生えない。光をひとりじめして、かわりに実を落とす。"),
    l("meleze", "Un conifère qui perd ses aiguilles : or en automne, nu en hiver. Son bois ne pourrit pas, on en fait les bisses.", "A conifer that drops its needles: gold in autumn, bare in winter. Its wood does not rot; watercourses are made of it.", "葉を落とす針葉樹。秋は金色、冬ははだか。くさらない木で、用水路になる。"),
    l("arole", "Le dernier arbre avant la roche. Il pousse très lentement, et c'est un oiseau qui le sème.", "The last tree before the rock. It grows very slowly, and a bird sows it.", "岩の手前の最後の木。とてもゆっくり育ち、種をまくのは鳥。"),
    l("pin_sylvestre", "Une écorce orange, sur les versants où il ne pleut guère.", "Orange bark, on slopes where it hardly rains.", "雨の少ない斜面に立つ、だいだい色の幹。"),
    l("chataignier", "Au sud, on en mange toute l'année : grillées, en farine, en pain.", "In the south, people eat its nuts all year: roasted, as flour, as bread.", "南では一年じゅう食べる。焼いて、粉にして、パンにして。"),
    l("noyer", "Des noix, de l'huile, et une teinture brune qui ne quitte plus les doigts.", "Walnuts, oil, and a brown dye that never leaves your fingers.", "くるみと油と、指から落ちない茶色の染料。"),
    l("tilleul", "On le plante au milieu de la place. Il donne l'ombre, la tisane et le bois des sculpteurs.", "It is planted in the middle of the square. It gives shade, tea, and wood for carvers.", "広場のまん中に植える木。木かげとお茶と、ほり物の木をくれる。"),
    l("erable_sycomore", "Un grand arbre tout seul dans le pré : les vaches lui ont laissé la place.", "One big tree alone in the meadow: the cows left it room.", "牧場に一本だけ立つ大きな木。牛が場所をゆずった。"),
    l("frene", "Il plie sans casser : les manches, les luges, les skis.", "It bends without breaking: handles, sleds, skis.", "しなっても折れない。道具の柄、そり、スキー。"),
    l("cerisier", "Des fruits noirs, en juin. Ce n'est pas le sakura : lui, on l'attend pour manger.", "Black fruit, in June. It is not the sakura: people wait for this one in order to eat.", "六月に黒い実がなる。桜とはちがって、食べるために待つ木。"),
    l("abricotier", "Il lui faut du soleil et peu de pluie : la grande vallée lui va bien.", "It needs sun and little rain: the great valley suits it.", "日ざしが多く雨の少ない大きな谷がお気に入り。"),
    // ---------------------------------------------------------------- les pierres et les murs
    l("calcaire_jaune", "La pierre blonde des villes au pied du Jura. Au soleil du soir, elle garde la lumière.", "The blond stone of towns at the foot of the Jura. It holds the evening light.", "ジュラのふもとの町の黄色い石。夕日の光をためこむ。"),
    l("molasse", "Un grès tendre, gris-vert : facile à tailler, et la pluie le taille aussi.", "A soft, gray-green sandstone: easy to carve, and the rain carves it too.", "やわらかい緑がかった砂岩。人も雨もかんたんにけずる。"),
    l("gneiss", "Il se fend en dalles. On en couvre les toits, on en pave les chemins, on s'assoit dessus.", "It splits into slabs. They cover roofs, pave paths, and make good seats.", "板のように割れる石。屋根にも道にもいすにもなる。"),
    l("serpentine", "Verte, lisse, froide : on dirait une peau de serpent, d'où son nom.", "Green, smooth, cold: like a snake's skin, hence the name.", "緑でなめらかで冷たい。蛇の皮のようなのでこの名。"),
    l("marbre_blanc", "Un calcaire que la montagne a recuit.", "Limestone the mountain has baked again.", "山がもう一度焼いた石灰岩。"),
    l("ardoise_noire", "On écrit dessus à l'école, on dort dessous à la maison.", "You write on it at school and sleep under it at home.", "学校ではこれに書き、家ではこの下でねむる。"),
    l("tuile_plate", "Des centaines de petites écailles : le toit des bourgs du Plateau.", "Hundreds of little scales: the roof of the Plateau's towns.", "小さなうろこが何百枚。高原の町の屋根。"),
    l("toit_de_cuivre_vert", "Posé rouge, il devient vert tout seul. Il suffit d'attendre qu'il pleuve, longtemps.", "Laid red, it turns green by itself. Just wait for rain, for a long time.", "はじめは赤く、ひとりでに緑になる。雨を長く待てばいい。"),
    l("pierre_seche", "Aucun mortier. Le mur tient parce que chaque pierre a trouvé sa place, et il garde la chaleur pour la vigne.", "No mortar. The wall holds because every stone has found its place, and it keeps the heat for the vine.", "しっくいなし。石がみな自分の場所にあるからくずれない。ぶどうのために熱もためる。"),
    l("crepi_blanc", "De la chaux, du sable, un coup de main. Le soleil fait le reste.", "Lime, sand, a deft hand. The sun does the rest.", "石灰と砂と手ぎわ。あとは太陽。"),
    l("sgraffito", "On passe un enduit clair sur un sombre, puis on gratte. La maison porte ses dessins sur elle.", "Light plaster over dark, then you scratch. The house wears its own drawings.", "暗い下地に明るい上ぬり、それをひっかく。家が絵を着ている。"),
    l("madrier_noirci", "Le bois noirci par le soleil, des siècles durant. Personne ne l'a peint.", "Wood blackened by the sun, over centuries. Nobody painted it.", "何百年も日に焼けて黒くなった木。だれもぬっていない。"),
    l("colombage", "Un squelette de bois, et des murs entre les os.", "A skeleton of timber, with walls between the bones.", "木の骨組みと、骨の間のかべ。"),
    l("tavillons", "Des planchettes fendues, posées par milliers. Un bon toit de tavillons se répare une poignée à la fois.", "Split shingles, laid by the thousand. A good shingle roof is mended a handful at a time.", "割った小板を何千枚も。直す時はひとつかみずつ。"),
    l("cristal_de_roche_alpin", "Il dort dans les fentes du granit. On descend au bout d'une corde, et l'on parle bas.", "It sleeps in the cracks of the granite. You go down on a rope, and you speak softly.", "花こう岩のさけ目でねむる水晶。ロープで下り、小声で話す。"),
    l("quartz_fume", "Un cristal couleur de fumée. Plus on monte, plus on en trouve.", "A smoke-colored crystal. The higher you climb, the more you find.", "けむり色の水晶。高く登るほど見つかる。"),
    l("fluorite_rose", "Rose, au milieu de la roche grise. Les cristalliers en parlent encore dix ans après.", "Pink, in the middle of gray rock. Crystal hunters still talk about it ten years later.", "灰色の岩の中のピンク。水晶さがしの人は十年たっても話す。"),
    l("sel_gemme", "Le pays était pauvre en métaux, mais il avait du sel : on le tire de la montagne à Bex depuis le XVIe siècle.", "The country was poor in metals but had salt: it has been drawn from the mountain at Bex since the 16th century.", "金属は少ないが塩はあった。ベーの山では十六世紀から塩をとっている。"),
    l("asphalte", "Une roche qui sent la route. Le Jura en donnait un cinquième du monde en 1846.", "A rock that smells of roads. In 1846 the Jura gave a fifth of the world's supply.", "道のにおいがする岩。1846年、世界の五分の一がジュラ産だった。"),
    l("or_de_filon", "À Gondo, près du col du sud, on a cherché l'or dès 1550. La montagne en a rendu un peu, et gardé le reste.", "At Gondo, near the southern pass, people dug for gold from 1550. The mountain gave a little and kept the rest.", "南の峠に近いゴンドでは1550年から金をほった。山は少しくれて、残りはしまっている。"),
    l("glace_bleue_de_glacier", "De la neige tassée par le poids des hivers. L'air en est parti, le bleu est resté.", "Snow packed by the weight of winters. The air left, the blue stayed.", "冬の重みで固まった雪。空気がぬけて、青が残った。"),
    l("pont_de_neige", "Il a l'air solide. C'est tout ce qu'il a.", "It looks solid. That is all it has going for it.", "じょうぶそうに見える。それだけだ。"),
    l("ratelier_paravalanche", "On le plante en haut, là où la neige commence à glisser. Une forêt fait la même chose, sans qu'on la peigne.", "It is planted up high, where snow starts to slide. A forest does the same job, and needs no paint.", "雪がすべり始める高い所に立てる柵。森も同じ仕事をする。"),
    // ---------------------------------------------------------------- les plantes et les cultures
    l("edelweiss", "Une étoile de feutre blanc. Elle est belle là-haut, et triste dans une poche.", "A star of white felt. Lovely up there, sad in a pocket.", "白いフェルトの星。山の上では美しく、ポケットの中ではさびしい。"),
    l("gentiane_bleue", "Un bleu qu'on ne trouve pas ailleurs. Elle se ferme quand le soleil s'en va.", "A blue you will not find elsewhere. It closes when the sun leaves.", "ほかにない青。日がかげると閉じる。"),
    l("gentiane_jaune", "Haute comme un enfant. Sa racine est si amère que c'est forcément un remède. Elle ne pousse qu'en altitude.", "Tall as a child. Its root is so bitter it has to be medicine. It only grows up high.", "子どもの背たけほど。根はにがくて、薬にちがいない。高い所にしか生えない。"),
    l("narcisse", "En mai, des prés entiers en sont blancs. De loin, on croit qu'il a neigé.", "In May, whole meadows turn white with them. From afar, it looks like snow.", "五月には牧場がまっ白。遠くからは雪に見える。"),
    l("palmier_du_tessin", "Un palmier avec vue sur les neiges. Il n'a pas l'air surpris.", "A palm tree with a view of the snows. It does not seem surprised.", "雪の見えるやしの木。おどろいた様子もない。"),
    l("pomme_de_terre", "Venue d'Amérique du Sud, elle pousse jusque dans la montagne. On l'a crue suspecte, puis on l'a râpée.", "It came from South America and grows right up into the mountains. People distrusted it, then they grated it.", "南アメリカから来て、山の上でも育つ。はじめはあやしまれ、やがてすりおろされた。"),
    l("seigle", "Le grain des hautes vallées : le froid ne lui fait pas peur.", "The grain of the high valleys: the cold does not scare it.", "高い谷の麦。寒さをこわがらない。"),
    l("orge", "Elle mûrit vite, là où l'été est court. La soupe l'attend.", "It ripens fast where summer is short. The soup is waiting.", "夏の短い所で早くみのる。スープが待っている。"),
    l("epeautre", "Un vieux cousin du blé, qui garde son grain bien habillé.", "An old cousin of wheat, which keeps its grain well dressed.", "麦の古いいとこ。つぶにしっかり服を着せている。"),
    l("lin", "Une fleur bleue le matin, une chemise l'année d'après.", "A blue flower in the morning, a shirt the year after.", "朝は青い花、次の年にはシャツ。"),
    l("chou", "Il passe l'hiver en tonneau et ressort en choucroute.", "It spends winter in a barrel and comes out as sauerkraut.", "たるの中で冬をこして、すっぱくなって出て来る。"),
    l("poireau", "Le vert, le blanc, et beaucoup de terre entre les deux.", "The green, the white, and a lot of dirt in between.", "緑と白と、その間のたくさんの土。"),
    l("oignon", "On pleure, puis on mange.", "You weep, then you eat.", "泣いてから食べる。"),
    l("betterave", "Elle a l'air de rien. Elle est pleine de sucre.", "It looks like nothing much. It is full of sugar.", "見た目はさえないが、中は砂糖でいっぱい。"),
    l("vigne", "Contre un mur de pierres sèches, face au sud, elle mûrit deux fois plus vite.", "Against a dry-stone wall, facing south, it ripens twice as fast.", "南向きの石がきのそばなら、二倍早くみのる。"),
    l("jus_de_raisin", "Pressé ce matin. On trinque, on se regarde dans les yeux.", "Pressed this morning. You clink glasses and look each other in the eye.", "今朝しぼったばかり。目を見て乾杯する。"),
    l("brins_de_safran", "Trois brins par fleur, cueillis à la main. C'est pour cela qu'on n'en met qu'une pincée.", "Three threads per flower, picked by hand. That is why you only use a pinch.", "花一つに三本、手でつむ。だから入れるのはひとつまみ。"),
    l("bisse", "Un canal de bois accroché à la falaise mène l'eau aux champs. Le Valais en compte plus de six cents.", "A wooden channel hung on the cliff brings water to the fields. Valais has more than six hundred.", "がけにかけた木の水路が畑へ水を運ぶ。ヴァレー州には六百以上ある。"),
    l("foin", "On fauche, on prie pour qu'il ne pleuve pas, on rentre. Le lait de l'hiver est là-dedans.", "You mow, you pray it does not rain, you bring it in. Winter's milk is in there.", "かって、雨がふらないようにいのって、しまう。冬の乳はこの中。"),
    // ---------------------------------------------------------------- les postes et les machines
    l("banc_de_traite", "Un pied suffit : le vacher a les deux autres.", "One leg is enough: the herdsman brings the other two.", "足は一本でいい。あとの二本は牛飼いの足。"),
    l("pressoir_a_vin", "Le raisin entre d'un côté, le jus sort de l'autre, et les guêpes sont au courant.", "Grapes go in one side, juice comes out the other, and the wasps have heard.", "ぶどうを入れるとジュースが出る。はちにもすぐ知れる。"),
    l("bureau_des_guides", "On y demande le temps qu'il fera. On y écoute la réponse.", "You ask what the weather will do. You listen to the answer.", "天気をたずねる所。そして答えをよく聞く所。"),
    l("etau_a_cristaux", "On serre à peine. Un cristal a mis des millions d'années, on peut mettre une minute.", "Barely tighten it. The crystal took millions of years; you can take a minute.", "そっとはさむ。何百万年かかった石に、一分くらいかけよう。"),
    l("conche", "Elle brasse le chocolat des heures durant, jusqu'à ce qu'il fonde sur la langue. L'idée date de 1879.", "It stirs chocolate for hours, until it melts on the tongue. The idea dates from 1879.", "チョコレートを何時間もねって、舌の上でとけるようにする。1879年の工夫。"),
    l("four_a_pain", "Un seul four pour tout le village : on y va le même jour, et l'on parle en attendant.", "One oven for the whole village: everyone goes the same day, and talks while waiting.", "村にかまは一つ。同じ日に集まって、待つ間に話をする。"),
    l("etabli_a_gouges", "Vingt gouges, un seul bout de tilleul, et le visage finit par sortir.", "Twenty gouges, one piece of linden, and the face comes out in the end.", "のみが二十本、しなの木が一つ。やがて顔が出て来る。"),
    l("metier_a_broder", "Le fil passe, repasse, et le vide devient une fleur.", "The thread goes back and forth, and the empty space becomes a flower.", "糸が行ったり来たりして、すき間が花になる。"),
    l("chevalet_de_forestier", "Il tient la bûche pendant que vous tenez la scie.", "It holds the log while you hold the saw.", "あなたがのこぎりを持つ間、丸太を持っていてくれる。"),
    l("guichet_postal", "Un tampon, un sourire, et le colis passe les cols.", "A stamp, a smile, and the parcel crosses the passes.", "はんこ一つ、にっこり一つ。荷物は峠をこえる。"),
    l("reception_d_hotel", "La clef, le petit-déjeuner à sept heures, et « la montagne sera découverte demain ».", "The key, breakfast at seven, and “the mountain will clear tomorrow”.", "かぎ、朝食は七時、そして「あすは山が見えますよ」。"),
    l("chaudron_de_cuivre", "On y chauffe le lait, on y verse la présure, on brasse. Le cuivre se souvient de chaque été.", "You heat the milk, pour in the rennet, stir. The copper remembers every summer.", "乳を温め、レンネットを入れ、かきまぜる。銅はどの夏も覚えている。"),
    l("presse_a_fromage", "Une planche, une pierre, et de la patience par-dessus.", "A board, a stone, and patience on top.", "板と石と、その上に気長さをのせる。"),
    l("etagere_de_cave", "Sombre, fraîche, en pierre. On y retourne les meules comme on borde des enfants.", "Dark, cool, stone-walled. You turn the wheels the way you tuck in children.", "暗くてすずしい石の部屋。子どもにふとんをかけるようにチーズを返す。"),
    l("etabli_d_horloger", "Tout l'hiver sous la fenêtre, une loupe dans l'œil. L'horlogerie mécanique est à l'UNESCO depuis 2020.", "All winter by the window, a loupe in one eye. Mechanical watchmaking has been on UNESCO's list since 2020.", "冬じゅう窓ぎわで、目に拡大鏡。機械式時計の技は2020年からユネスコの遺産。"),
    l("horloge_de_clocher", "Elle donne l'heure à tout le village, même à ceux qui ne l'ont pas demandée.", "It gives the time to the whole village, even to those who did not ask.", "村じゅうに時を告げる。たずねていない人にも。"),
    l("automate_a_figure", "Remontez-la : elle refait le même geste, avec le même soin.", "Wind it up: it makes the same gesture again, with the same care.", "ねじをまくと、同じしぐさを同じようにていねいにくり返す。"),
    l("borne", "Une pierre dit où finit ton pré. Elle ne bouge pas, et les voisins restent des amis.", "A stone says where your meadow ends. It does not move, and neighbors stay friends.", "牧場のさかいを示す石。動かなければ、となり同士は友だち。"),
    l("horloge_de_gare", "Toutes sonnent ensemble. Le train aussi les écoute.", "They all strike together. The train listens too.", "全部いっしょに鳴る。汽車も聞いている。"),
    l("lanterne_de_neige", "Du papier du Japon, un cristal d'ici : elle éclaire sans faire fondre la neige.", "Paper from Japan, crystal from here: it glows without melting the snow.", "日本の紙とここの水晶。雪をとかさずに照らす。"),
    l("boite_a_secret", "Il y a un geste à faire, puis un autre. Celui qui l'a faite rit encore.", "There is one move to make, then another. Whoever built it is still laughing.", "動かす順番がある。作った人はまだ笑っている。"),
    // ---------------------------------------------------------------- le fromage, le lait
    l("seau_de_lait_d_alpage", "Le lait a le goût de l'herbe. Celui d'en haut fait un autre fromage que celui de la plaine.", "Milk tastes of the grass. Milk from up high makes a different cheese from the plain's.", "乳は草の味がする。山の上の乳からは、平地とちがうチーズができる。"),
    l("presure", "Quelques gouttes, et le lait se fige. C'est là que tout commence.", "A few drops, and the milk sets. That is where it all begins.", "数滴で乳が固まる。すべてはここから。"),
    l("caille_d_alpage", "Ni lait, ni fromage encore. Il grince un peu sous la dent.", "No longer milk, not yet cheese. It squeaks a little when you bite.", "もう乳ではなく、まだチーズでもない。かむと少しきゅっと鳴る。"),
    l("pate_molle", "Une croûte blanche, un cœur qui coule. Il n'attend pas.", "A white rind, a heart that runs. It does not wait.", "白い皮と、とろける中身。待ってはくれない。"),
    l("fromage_a_racler", "On le fait fondre d'un côté, on racle, on recommence.", "You melt one side, scrape, and start again.", "片側をとかして、けずって、またくり返す。"),
    l("meule_d_alpage", "Un jour, elle est bonne. Quatre jours, elle nourrit longtemps. Douze jours, on se l'arrache.", "One day old, it is good. Four days, it keeps you going. Twelve days, people fight over it.", "一日でおいしく、四日で腹もちがよく、十二日で取り合いになる。"),
    // ---------------------------------------------------------------- la maison et la ville
    l("poele_a_catelles", "Des carreaux peints autour du feu. Toute la pièce est chaude, et le chat a la meilleure place.", "Painted tiles around the fire. The whole room is warm, and the cat has the best seat.", "火を絵タイルでかこんだストーブ。部屋じゅう暖かく、一番いい席は猫のもの。"),
    l("banc_de_coin", "On s'y serre toujours à un de plus.", "There is always room to squeeze in one more.", "いつでも、もう一人すわれる。"),
    l("berceau_sculpte", "Une date, un prénom, une fleur. Le suivant y dormira aussi.", "A date, a name, a flower. The next one will sleep in it too.", "日付と名前と花。次の子もここでねむる。"),
    l("volet_peint", "Fermés, ils gardent la chaleur. Ouverts, ils disent bonjour.", "Closed, they keep the warmth in. Open, they say hello.", "閉じれば暖かさを守り、開けばあいさつする。"),
    l("jardiniere_de_geraniums", "Du rouge à toutes les fenêtres. Personne n'a jamais avoué que c'était un concours.", "Red at every window. Nobody has ever admitted it is a contest.", "どの窓にも赤い花。競争だとはだれも言わない。"),
    l("bassin_de_tronc", "Un tronc creusé, un filet d'eau. Les bêtes connaissent l'adresse.", "A hollow log, a trickle of water. The animals know the address.", "くりぬいた丸太と細い水。動物たちは場所を知っている。"),
    l("pilotis_a_disque", "Un disque de pierre sous chaque pied du grenier : la souris arrive là, regarde en l'air, et redescend.", "A stone disk under each leg of the granary: the mouse gets that far, looks up, and climbs back down.", "倉の足ごとに石の円ばん。ねずみはそこまで来て、上を見て、下りて行く。"),
    l("vaisselier", "Les belles assiettes sont devant. On mange dans celles de derrière.", "The fine plates are in front. You eat off the ones behind.", "前にはいい皿。食べるのは後ろの皿で。"),
    l("boille_a_lait", "Quarante litres sur le dos, un chemin de cailloux, pas une goutte par terre.", "Forty liters on your back, a stony path, not a drop spilled.", "背中に四十リットル、石ころ道、一滴もこぼさない。"),
    l("lustre_de_cristal", "Trois cents pendeloques, une seule échelle, un seul volontaire.", "Three hundred drops, one ladder, one volunteer.", "かざり玉三百、はしご一つ、手をあげた人も一人。"),
    l("balcon_de_fer", "Du fer plié comme un ruban. On y prend l'air, et des nouvelles de la rue.", "Iron bent like ribbon. You take the air there, and the street's news.", "リボンのように曲げた鉄。風にあたり、通りのうわさも聞く。"),
    l("vitrail_alpestre", "Le soleil passe au travers, et le parquet devient un pré.", "The sun comes through, and the floor becomes a meadow.", "日がさしこむと、ゆかが牧場になる。"),
    l("bitte_d_amarrage", "Le vapeur y laisse sa corde quelques minutes, puis s'en va à l'heure.", "The steamer leaves its rope here a few minutes, then departs on time.", "汽船が数分つなをかけて、時間どおりに出て行く。"),
    l("voie_de_tram", "Elle brille au milieu du pavé. Quand elle chante, on s'écarte.", "It shines in the middle of the cobbles. When it sings, step aside.", "石だたみの中で光る線路。歌い出したら、わきへよける。"),
    l("miroir_dore", "On vérifie son chapeau. On fait semblant de regarder le lustre.", "You check your hat. You pretend to look at the chandelier.", "帽子を直しながら、シャンデリアを見るふりをする。"),
    l("fauteuil_de_velours", "Après deux mille mètres de montée, c'est le plus beau meuble du monde.", "After a two-thousand-meter climb, it is the finest piece of furniture in the world.", "二千メートル登ったあとでは、世界一の家具。"),
    l("gueridon", "Juste la place d'une tasse, d'une cuillère et d'une longue conversation.", "Just enough room for a cup, a spoon and a long conversation.", "カップとスプーンと、長いおしゃべりの分だけの広さ。"),
    l("telescope_de_terrasse", "On y suit les cordées depuis son fauteuil. C'est l'alpinisme le plus sûr.", "You follow the climbers from your armchair. It is the safest kind of mountaineering.", "いすにすわって登山者をながめる。一番安全な登山。"),
    l("malles_de_voyage", "Trois malles pour deux semaines. Le porteur a des mots pour cela, qu'il garde pour lui.", "Three trunks for two weeks. The porter has words for that, which he keeps to himself.", "二週間でトランク三つ。荷物係は言いたいことを胸にしまう。"),
    l("tableau_des_heures", "Une heure est une heure. Quatorze heures deux n'est pas quatorze heures.", "The time is the time. Two minutes past two is not two o'clock.", "時刻は時刻。二時二分は二時ではない。"),
    // ---------------------------------------------------------------- les cables, la poste, les voyages
    l("cable_de_montagne", "D'un pylône à l'autre, quatre-vingt-seize blocs au plus. Entre les deux, on balance les pieds.", "From tower to tower, ninety-six blocks at most. In between, you swing your feet.", "鉄塔から鉄塔へ、最大96ブロック。その間は足をぶらぶら。"),
    l("tete_de_pylone", "Elle porte le câble, la neige et les corneilles.", "It carries the cable, the snow and the crows.", "ケーブルと雪とからすをのせている。"),
    l("billet_de_montagne", "Le premier train d'Europe à monter une montagne partit de Vitznau en 1871, vers le Rigi.", "Europe's first train up a mountain left Vitznau in 1871, for the Rigi.", "ヨーロッパ初の登山電車は1871年、フィッツナウからリギ山へ登った。"),
    l("cor_de_postillon", "On l'entend avant de voir les chevaux. Un cor répond, et la diligence se détourne pour vous.", "You hear it before you see the horses. A horn answers, and the coach turns your way.", "馬が見える前に聞こえる角笛。ふき返せば、馬車がよってくれる。"),
    l("franc", "Un franc vaut un koban, ou un dollar. Les banquiers ont trouvé cela trop simple.", "One franc is worth one koban, or one dollar. The bankers found that too simple.", "一フランは一小判、一ドル。銀行家にはかんたんすぎた。"),
    l("colis", "Du papier, une ficelle, une adresse. Le postier connaît le reste.", "Paper, string, an address. The mail carrier knows the rest.", "紙とひもとあて先。あとは郵便屋が知っている。"),
    l("carte_des_cols", "Le bleu, c'est l'eau. Le brun, ce sont vos mollets.", "Blue is water. Brown is your calves.", "青は水。茶色はあなたのふくらはぎ。"),
    // ---------------------------------------------------------------- la montre
    l("mouvement_d_horlogerie", "Un ressort, un rouage, un échappement : ce petit bruit, c'est le temps qu'on mesure.", "A spring, a gear, an escapement: that little sound is time being measured.", "ぜんまいと歯車と脱進機。小さな音は、時をはかる音。"),
    l("montre_de_poche", "Elle donne l'heure du pays où l'on est. Son fabricant l'a signée, dedans, là où personne ne regarde.", "It tells the time of the country you are in. Its maker signed it, inside, where nobody looks.", "今いる国の時刻を示す。作った人の名は、だれも見ない内側に。"),
    l("montre_a_lune", "Une petite lune passe derrière une petite fenêtre. Quand elle est pleine, il y a fête.", "A little moon passes behind a little window. When it is full, there is a feast.", "小さな窓の向こうを小さな月が通る。まるくなったら祭り。"),
    l("montre_a_repetition", "Elle sonne l'heure dans le noir. On n'a même pas besoin de rallumer.", "It strikes the hour in the dark. No need to light the lamp.", "暗やみで時を鳴らす。明かりをつけなくていい。"),
    l("montre_laquee", "Laque du Japon, rouages d'ici. Elle garde l'heure de chaque pays que vous avez vu.", "Lacquer from Japan, gears from here. It keeps the time of every country you have seen.", "日本のうるしとここの歯車。行った国の時刻をみな覚えている。"),
    l("montre_de_cheminot", "Elle sait où est le prochain train. Elle ne sait pas courir à votre place.", "It knows where the next train is. It cannot run for you.", "次の汽車の場所を知っている。かわりに走ってはくれない。"),
    l("montre_du_traite", "Le 6 février 1864, la Suisse et le Japon signent un traité. Aimé Humbert, qui le négocia, présidait l'Union horlogère.", "On February 6, 1864, Switzerland and Japan signed a treaty. Aimé Humbert, who negotiated it, headed the watchmakers' union.", "1864年2月6日、スイスと日本が条約を結んだ。交渉したエメ・アンベールは時計組合の会長だった。"),
    // ---------------------------------------------------------------- la montagne
    l("piolet", "Une pointe pour la glace, une lame pour les marches, un manche pour s'appuyer et réfléchir.", "A pick for the ice, a blade for the steps, a handle to lean on and think.", "氷には先、足場には刃、休んで考えるには柄。"),
    l("crampons", "Dix pointes sous le pied : la glace ne discute plus.", "Ten points underfoot: the ice stops arguing.", "足の下に十本のつめ。氷も文句を言わない。"),
    l("corde_d_alpiniste", "On s'attache à deux. Si l'un tombe, l'autre s'assoit.", "Two people tie in. If one falls, the other sits down.", "二人で結ぶ。一人が落ちたら、もう一人はすわりこむ。"),
    l("piton", "Un clou dans la fente. Il chante plus haut à chaque coup : c'est bon signe.", "A spike in the crack. It rings higher at each blow: a good sign.", "さけ目に打つくぎ。打つたびに音が高くなれば、よいしるし。"),
    l("cor_des_alpes", "Un tronc creusé, plus long qu'un homme. Il parle d'une montagne à l'autre, et les vaches comprennent.", "A hollowed trunk, longer than a man. It speaks from mountain to mountain, and the cows understand.", "人より長い、くりぬいた木。山から山へ話し、牛にも通じる。"),
    l("raquettes", "Marcher comme un canard, mais sur la neige au lieu de dedans.", "You walk like a duck, but on the snow instead of in it.", "あひるのように歩く。雪の中ではなく、雪の上を。"),
    l("skis", "Deux planches de frêne. On descend en une minute ce qu'on a monté en une heure, et l'on remonte.", "Two ash boards. You go down in a minute what took an hour to climb, and up you go again.", "とねりこの板二枚。一時間登った道を一分で下り、また登る。"),
    l("luge", "On s'assoit, on lève les pieds, on espère.", "You sit, you lift your feet, you hope.", "すわって、足を上げて、いのる。"),
    l("piolet_de_l_arete", "Acier du Japon, bois d'arole. Il connaît l'arête mieux que vous.", "Steel from Japan, stone-pine wood. It knows the ridge better than you do.", "日本のはがねとアローラ松。尾根のことはあなたよりくわしい。"),
    l("clochette_des_cimes", "Elle tinte toute seule, une minute avant que la montagne bouge.", "It rings by itself, a minute before the mountain moves.", "山が動く一分前に、ひとりでに鳴る。"),
    l("sac_de_guide", "Trente-cinq kilos sur le dos. Les plus utiles sont ceux du casse-croûte.", "Thirty-five kilos on your back. The most useful ones are lunch.", "背中に三十五キロ。一番役に立つのは弁当の分。"),
    l("lunettes_de_neige", "La neige brille plus que le ciel. Sans elles, on rentre en tâtonnant.", "Snow shines brighter than the sky. Without these, you grope your way home.", "雪は空よりまぶしい。これがないと手さぐりで帰ることになる。"),
    l("couverture_de_refuge", "Coton d'Amérique, laine de nez-noir : on dort là-haut comme en bas.", "American cotton, blacknose wool: you sleep up there as you would down here.", "アメリカの綿と黒鼻羊の毛。山の上でも下と同じにねむれる。"),
    l("laine_de_nez_noir", "Longue, bouclée, chaude. Le mouton n'en a pas l'air fâché.", "Long, curly, warm. The sheep does not seem to mind.", "長くてちぢれて暖かい。羊もおこっていないようだ。"),
    l("lentille_de_cristal", "Un cristal poli tant qu'il a fini par agrandir le monde.", "A crystal polished until it ended up making the world bigger.", "みがいてみがいて、世界を大きく見せるようになった水晶。"),
    l("remede_de_gentiane", "Une grimace, et l'on va mieux. L'ordre est toujours celui-là.", "You make a face, then you feel better. Always in that order.", "顔をしかめて、それから元気になる。順番はいつも同じ。"),
    // ---------------------------------------------------------------- les habits
    l("pelerine_de_loden", "De la laine foulée si serré que la pluie glisse et s'excuse.", "Wool fulled so tight that rain slides off and apologizes.", "きつくちぢめた毛織り。雨はすべって、あやまって行く。"),
    l("bredzon", "Le gilet brodé du vacher, à manches courtes et bouffantes. Le troupeau le reconnaît de loin.", "The herdsman's embroidered jacket, with short puffed sleeves. The herd knows it from afar.", "牛飼いのししゅう入り上着。短いふくらみそで。群れは遠くからでもわかる。"),
    l("souliers_cloutes", "On vous entend arriver sur le carrelage. Sur la roche, on ne vous entend pas tomber.", "People hear you coming on the tiles. On rock, nobody hears you fall.", "ゆかの上では足音が聞こえる。岩の上では落ちる音が聞こえない。"),
    l("bonnet_de_nez_noir", "Il descend jusqu'aux sourcils. Au-dessus de l'alpage, on ne s'en plaint pas.", "It comes down to your eyebrows. Above the pasture, nobody complains.", "まゆ毛まですっぽり。牧場より上ではだれも文句を言わない。"),
    l("gants_de_guide", "La paume est usée par la corde. C'est à cela qu'on reconnaît une bonne paire.", "The palm is worn by the rope. That is how you know a good pair.", "手のひらがロープですりへっている。いい手袋のしるし。"),
    l("dentelle", "Des trous, très bien entourés.", "Holes, very nicely surrounded.", "とてもきれいにかこまれた、あな。"),
    // ---------------------------------------------------------------- le chocolat et la table
    l("chocolat_noir", "Les fèves viennent de loin. Ici, on les torréfie, on les broie, et l'on prend son temps.", "The beans come from far away. Here they are roasted, ground, and given time.", "豆は遠くから来る。ここでは焼いて、ひいて、時間をかける。"),
    l("chocolat_au_lait", "Daniel Peter, à Vevey, vers 1875 : il mit du lait dans le chocolat, et personne ne s'en est plaint depuis.", "Daniel Peter, in Vevey, around 1875: he put milk in chocolate, and nobody has complained since.", "1875年ごろ、ヴェヴェーのダニエル・ペーターが乳を入れた。それからだれも文句を言わない。"),
    l("pain_de_seigle", "Noir, dense, il se garde des semaines. On le coupe à la hache, disent ceux qui exagèrent.", "Dark and dense, it keeps for weeks. You cut it with an axe, say those who exaggerate.", "黒くてずっしり、何週間ももつ。おので切ると言うのは大げさ。"),
    l("tresse", "Le pain du dimanche, au beurre, tressé la veille. Il n'arrive jamais à lundi.", "Sunday's bread, with butter, braided the day before. It never makes it to Monday.", "日曜のバターパン。前の日に編む。月曜まで残ったことはない。"),
    l("biscome", "Un pain d'épices avec un dessin dessus. On mange le dessin en dernier.", "A gingerbread with a picture on it. You eat the picture last.", "絵のついたスパイスの焼き菓子。絵は最後に食べる。"),
    l("rosti", "Des pommes de terre râpées et dorées. C'était le petit-déjeuner des fermes.", "Grated, golden potatoes. It used to be the farm's breakfast.", "すりおろして金色に焼いたじゃがいも。もとは農家の朝ごはん。"),
    l("emince_a_la_creme", "Coupé fin, saisi vite, noyé dans la crème. Le rösti à côté n'est pas une option.", "Thinly sliced, quickly seared, drowned in cream. The rösti beside it is not optional.", "うすく切って、さっと焼いて、クリームにひたす。レシュティは必ずそえる。"),
    l("muesli", "Des flocons, des fruits, du lait : on peut le faire la veille et se croire en avance.", "Flakes, fruit, milk: make it the night before and feel ahead of the day.", "麦と果物と乳。前の晩に作れば、一日先に進んだ気分。"),
    l("soupe_a_l_orge", "Elle cuit pendant qu'on travaille, et vous attend sans reproche.", "It cooks while you work, and waits for you without reproach.", "働いている間に煮えて、だまって待っていてくれる。"),
    l("choucroute_garnie", "Le chou de l'automne, le cochon de l'hiver, et une longue sieste.", "Autumn's cabbage, winter's pork, and a long nap.", "秋のキャベツと冬の豚肉、それから長い昼寝。"),
    l("papet_aux_poireaux", "Poireaux et pommes de terre, fondus ensemble jusqu'à ne plus savoir qui est qui.", "Leeks and potatoes, melted together until nobody can tell which is which.", "ねぎとじゃがいもが、どちらかわからなくなるまで煮る。"),
    l("filets_de_perche", "Petits, dorés, avec une vue sur l'endroit d'où ils viennent.", "Small, golden, with a view of where they came from.", "小さく金色。とれた湖をながめながら食べる。"),
    l("gateau_au_fromage", "Il gonfle au four, puis il retombe un peu en vous voyant.", "It puffs up in the oven, then sinks a little when it sees you.", "かまの中でふくらみ、あなたを見て少ししぼむ。"),
    l("taille", "Un pain feuilleté, salé, plein de petits morceaux de lard qui se cachent.", "A flaky, salty bread, full of little bits of bacon in hiding.", "塩味のパイのようなパン。ベーコンがかくれている。"),
    l("malakoff", "Une boule de fromage frit. On dit « un seul », puis on recompte.", "A ball of fried cheese. You say “just one”, then you count again.", "あげたチーズの玉。一つだけと言って、また数え直す。"),
    l("soupe_aux_legumes", "Tout le jardin, dans l'ordre où il est arrivé.", "The whole garden, in order of arrival.", "庭のもの全部、来た順番に。"),
    l("macaronis_du_vacher", "Des pâtes, des pommes de terre, du fromage, de la crème. Le vacher a marché, lui.", "Pasta, potatoes, cheese, cream. The herdsman, mind you, has been walking.", "めんにじゃがいもにチーズにクリーム。牛飼いはよく歩くから。"),
    l("caquelon_a_fondue", "Un plat, six fourchettes, une seule règle : ne perdez pas votre pain.", "One pot, six forks, a single rule: do not lose your bread.", "なべ一つ、フォーク六本、決まりは一つ。パンを落とすな。"),
    l("raclette", "La meule regarde le feu, elle fond, on racle. On s'arrête quand il n'y a plus de meule.", "The wheel faces the fire, melts, gets scraped. You stop when there is no wheel left.", "チーズを火に向けて、とけたらけずる。なくなるまで続く。"),
    l("meringues_a_la_creme_double", "Du sucre, de l'air, et une crème où la cuillère tient debout.", "Sugar, air, and a cream your spoon can stand in.", "砂糖と空気と、スプーンが立つクリーム。"),
    l("serac_grille", "Le fromage du petit-lait : quand on a tout pris au lait, il reste encore cela.", "Whey cheese: when everything has been taken from the milk, there is still this.", "ホエーのチーズ。乳から全部とったあとに、まだこれが残る。"),
    l("assiette_de_viande_sechee", "Séchée à l'air des montagnes, coupée si fin qu'on voit le lac au travers.", "Dried in mountain air, sliced so thin you can see the lake through it.", "山の風で干した肉。湖がすけて見えるほどうすく切る。"),
    l("cholera_aux_pommes_de_terre", "Une tourte pommes de terre, fromage, poireau, pomme. Le nom fait peur, la croûte rassure.", "A pie of potato, cheese, leek and apple. The name is alarming, the crust is reassuring.", "じゃがいもとチーズとねぎとりんごのパイ。名前はこわいが、皮を見れば安心。"),
    l("tarte_aux_abricots", "Les abricots se serrent, le jus déborde, c'est bien parti.", "The apricots huddle, the juice runs over, all is well.", "あんずがぎゅうぎゅうで、汁があふれる。いい調子。"),
    l("risotto_au_safran", "On remue, on remue encore. Trois brins, et tout devient jaune.", "You stir, and stir again. Three threads, and everything turns yellow.", "まぜて、またまぜる。三本入れると、みんな黄色。"),
    l("capuns", "De petits paquets dans des feuilles vertes. Chaque famille a la seule vraie recette.", "Little parcels in green leaves. Every family has the only true recipe.", "緑の葉でくるんだ小さな包み。どの家にも、ただ一つの本物の作り方がある。"),
    l("viande_des_grisons", "Du bœuf pressé, séché, rougi. Elle voyage mieux que vous.", "Beef, pressed, dried and red. It travels better than you do.", "おして干した赤い牛肉。旅はあなたより得意。"),
    l("pizokel", "De petits bouts de pâte jetés dans l'eau, puis dans le beurre. Ils ne s'en plaignent pas.", "Little bits of dough dropped in water, then in butter. They do not complain.", "生地の小さなかけらを湯に、それからバターに。文句は言わない。"),
    l("tourte_aux_noix", "Des noix, du caramel, une croûte. Une part suffit ; on en prend deux.", "Walnuts, caramel, a crust. One slice is enough; you take two.", "くるみとキャラメルと皮。一切れで十分なのに二切れ食べる。"),
    l("polenta", "Du maïs venu d'Amérique, une heure de bras, et tout le Tessin à table.", "Corn that came from America, an hour of stirring, and all of Ticino at the table.", "アメリカから来たとうもろこしを一時間ねれば、ティチーノじゅうが食卓に。"),
    l("brasato", "Une viande oubliée tout l'après-midi sur le feu. Exprès.", "Meat forgotten on the fire all afternoon. On purpose.", "午後じゅう火の上にわすれた肉。わざと。"),
    l("pain_de_chataignes", "Quand le blé manquait, la châtaigne faisait la farine. On l'a gardée par goût.", "When wheat was scarce, chestnuts made the flour. People kept it because they liked it.", "麦が足りない時は栗を粉にした。おいしいので、今も作る。"),
    l("minestrone", "Il est meilleur le lendemain. Il faudrait qu'il en reste.", "It is better the next day. If only there were any left.", "次の日のほうがおいしい。残っていればの話。"),
    l("tourte_au_pain", "Le pain d'hier, du lait, des raisins secs : rien ne se jette, tout se mange.", "Yesterday's bread, milk, raisins: nothing is thrown away, everything gets eaten.", "きのうのパンと乳と干しぶどう。何もすてず、みんな食べる。"),
    l("pain_d_anis", "Dur comme du bois, blanc comme la neige, avec une image pressée dedans.", "Hard as wood, white as snow, with a picture pressed into it.", "木のようにかたく、雪のように白く、絵がおしてある。"),
    l("soupe_du_premier_aout", "On la mange dehors, en attendant que les hauteurs s'allument.", "You eat it outdoors, waiting for the heights to light up.", "外で食べながら、高い所に火がともるのを待つ。"),
    l("gateau_des_rois", "Une figurine s'y cache. Qui la trouve porte la couronne, et ne débarrasse pas la table.", "A little figure hides in it. Whoever finds it wears the crown, and does not clear the table.", "中に小さな人形が一つ。当たった人は王冠をかぶり、片づけをしなくていい。"),
    l("riz_gratine", "Du riz du Japon, une meule d'alpage : ils ne se connaissaient pas, ils s'entendent très bien.", "Rice from Japan, a mountain cheese: they had never met, and they get along very well.", "日本の米と山のチーズ。初めて会ったのに、とても仲がいい。"),
    l("burger_au_fromage_d_alpage", "Un bison, une meule, deux tranches de pain et deux mains.", "One bison, one wheel of cheese, two slices of bread and both hands.", "バイソンとチーズとパン二枚。両手で持つ。"),
    // ---------------------------------------------------------------- les fetes et les jeux
    l("masque_de_fete", "Sculpté dans le tilleul pour faire fuir l'hiver. Il a un peu fait fuir le chat.", "Carved in linden to scare winter off. It has scared the cat off a little too.", "冬を追いはらうため、しなの木にほった面。猫も少しにげた。"),
    l("lampion", "Du papier et une bougie. Toute la rue avance derrière.", "Paper and a candle. The whole street walks behind it.", "紙とろうそく。通りじゅうがついて歩く。"),
    l("sonnaille", "Chaque bête a la sienne, et le vacher les reconnaît les yeux fermés.", "Every animal has its own, and the herdsman knows them with his eyes shut.", "牛ごとにちがう音。牛飼いは目をつぶってもわかる。"),
    l("table_de_jass", "Trente-six cartes, quatre joueurs, et une grand-mère qui a tout vu.", "Thirty-six cards, four players, and a grandmother who saw everything.", "札は三十六枚、四人で遊ぶ。おばあさんは全部見ている。"),
    l("poteau_a_la_pomme", "Un livre écrit vers 1470 raconte la pomme de Tell. Les historiens la tiennent pour une légende.", "A book written around 1470 tells of Tell's apple. Historians hold it to be a legend.", "1470年ごろの本にテルのりんごの話がある。歴史家は伝説だと考えている。"),
    l("palet_de_hornuss", "Il siffle en l'air comme un frelon. En face, on l'arrête avec une planche, et beaucoup de foi.", "It buzzes through the air like a hornet. Across the field, they stop it with a board, and a lot of faith.", "すずめばちのようにうなって飛ぶ。向かいでは板と、たくさんの信心で止める。"),
    l("pierre_du_berger", "La vraie pèse 83,5 kilos. La première grande fête des bergers se tint à Unspunnen en 1805.", "The real one weighs 83.5 kilos. The first great herdsmen's festival was held at Unspunnen in 1805.", "本物は83.5キロ。最初の大きな羊飼いの祭りは1805年、ウンシュプンネンで開かれた。"),
    l("pierre_de_curling", "Elle glisse, elle hésite, elle s'arrête toujours un peu trop loin.", "It slides, it hesitates, it always stops a little too far.", "すべって、まよって、いつも少し遠くで止まる。"),
    l("carnet_de_suisse", "Celui que vous tenez. Il s'écrit tout seul, pourvu que vous marchiez.", "The one you are holding. It writes itself, as long as you keep walking.", "今あなたが持っているもの。歩いていれば、ひとりでに書かれる。"),
    l("chaudron_de_l_emigrant", "En 1845, des gens de Glaris fondèrent New Glarus, dans le Wisconsin. On y fait toujours du fromage.", "In 1845, people from Glarus founded New Glarus, in Wisconsin. Cheese is still made there.", "1845年、グラールスの人びとがウィスコンシンにニューグラルスを開いた。今もチーズを作っている。"),
    // ---------------------------------------------------------------- les betes de la ferme
    l("montagnard", "On se salue sur le chemin, même sans se connaître. Surtout sans se connaître.", "People greet each other on the path, even strangers. Especially strangers.", "道で会えば、知らない人にもあいさつする。知らない人だからこそ。"),
    l("vache_brune", "En 1869, un taureau et sept vaches brunes de Schwytz débarquent au Massachusetts. Leurs filles sont partout en Amérique.", "In 1869, one bull and seven brown cows from Schwyz landed in Massachusetts. Their daughters are all over America.", "1869年、シュヴィーツの茶色い牛がおす一頭とめす七頭でマサチューセッツへ。子孫はアメリカじゅうにいる。"),
    l("vache_tachetee", "Pas une n'a les mêmes taches. Elle vous dirait laquelle est la plus réussie.", "No two have the same patches. She would tell you which one is the best.", "同じもようの牛はいない。どれが一番か、牛は知っている。"),
    l("vache_d_herens", "Noire, trapue. Elles luttent front contre front pour mener le troupeau. La vaincue s'en va, voilà tout.", "Black and stocky. They push head to head to lead the herd. The loser walks away, and that is that.", "黒くてがっしり。群れの先頭をかけて頭でおし合う。負けたら去る、それだけ。"),
    l("chevre_a_col_noir", "Noire devant, blanche derrière : la nuit et la neige dans la même bête.", "Black in front, white behind: night and snow in one animal.", "前は黒、後ろは白。夜と雪が一頭の中に。"),
    l("mouton_nez_noir", "Un nuage avec un nez. Il vous suit s'il pense que vous avez du sel.", "A cloud with a nose. It follows you if it thinks you have salt.", "鼻のついた雲。塩を持っていると思えばついて来る。"),
    l("saint_bernard", "Il cherche sous la neige, et il trouve. Le tonnelet au cou n'a jamais existé : il vient d'un tableau.", "It searches under the snow, and it finds. The little barrel never existed: it comes from a painting.", "雪の下をさがして見つけ出す。首の小さなたるは本当はなく、一枚の絵から広まった。"),
    l("bouvier", "Trois couleurs, quatre pattes, et le sentiment que tout ce troupeau est à lui.", "Three colors, four paws, and the feeling that this whole herd is his.", "三つの色、四本の足、群れは全部自分のものという気持ち。"),
    // ---------------------------------------------------------------- les betes sauvages
    l("bouquetin_des_alpes", "Il avait disparu du pays. En 1906, les premiers cabris revinrent d'Italie, en fraude. Tous descendent de là.", "It had vanished from the country. In 1906 the first kids came back from Italy, smuggled. All descend from there.", "一度は国からいなくなった。1906年、最初の子がイタリアからこっそり運ばれた。"),
    l("chamois", "Il descend en courant ce que vous descendez à genoux.", "It runs down what you go down on your knees.", "あなたがひざで下りる所を、走って下りる。"),
    l("marmotte", "Elle siffle quand un aigle approche. L'écouter suffit. Puis elle dort six mois.", "It whistles when an eagle comes near. Just listen. Then it sleeps for six months.", "わしが近づくと口笛をふく。聞けばわかる。そして半年ねむる。"),
    l("lievre_variable", "Brun l'été, blanc l'hiver. Il ne se trompe que les années où la neige est en retard.", "Brown in summer, white in winter. It is only wrong in years when the snow is late.", "夏は茶、冬は白。まちがえるのは雪のおそい年だけ。"),
    l("hermine", "Toute blanche, sauf le bout de la queue : elle n'a pas pu s'en empêcher.", "All white, except for the tip of its tail: it could not help itself.", "まっ白、しっぽの先だけ黒い。がまんできなかったらしい。"),
    l("lagopede", "Il a des plumes jusque sous les pieds. C'est cela, être d'ici.", "It has feathers right down to the soles of its feet. That is what being from here means.", "足のうらまで羽がある。ここで生きるとはそういうこと。"),
    l("aigle_royal", "Deux mètres d'ailes. Il ne bat presque jamais : l'air monte, il attend.", "Two meters of wings. It hardly ever flaps: the air rises, it waits.", "つばさは二メートル。ほとんど羽ばたかず、上がる風を待つ。"),
    l("gypaete_barbu", "Il laisse tomber les os sur les rochers, puis il mange ce qui casse. Il n'a jamais volé d'agneau.", "It drops bones on the rocks, then eats what breaks. It never stole a lamb.", "骨を岩に落として、割れたら食べる。子羊をさらったことはない。"),
    l("cerf_des_alpes", "En automne, on l'entend avant l'aube. Toute la vallée est au courant.", "In autumn, you hear it before dawn. The whole valley is informed.", "秋は夜明け前に鳴く。谷じゅうに聞こえる。"),
    l("chevreuil", "Il vous a vu bien avant. Il attend juste de savoir si vous l'avez vu aussi.", "It saw you long before. It is only waiting to know if you saw it too.", "とっくにあなたを見ている。気づかれたかどうか、待っているだけ。"),
    l("lynx", "Des pinceaux aux oreilles et pas un bruit. Si vous l'avez vu, c'est qu'il l'a bien voulu.", "Tufted ears and not a sound. If you saw it, that is because it let you.", "耳に筆のような毛、音はなし。見えたのは、見せてくれたから。"),
    l("ours_brun", "Le dernier ours sauvage du pays fut tué en 1904. Dix ans plus tard, on ouvrait le parc national.", "The country's last wild bear was killed in 1904. Ten years later, the national park opened.", "国で最後の野生のくまは1904年に撃たれた。十年後、国立公園ができた。"),
    l("ecureuil_roux", "Il cache cent noix et en retrouve quatre-vingts. La forêt compte sur les vingt autres.", "It hides a hundred nuts and finds eighty. The forest is counting on the other twenty.", "百かくして八十見つける。森は残りの二十を待っている。"),
    l("blaireau", "Il sort sa vieille litière au printemps. Lui aussi fait son grand ménage.", "In spring it drags out its old bedding. It does a spring clean too.", "春には古いしきわらを外へ出す。あなぐまも大そうじ。"),
    l("grand_tetras", "Il danse à l'aube, les plumes en éventail, pour des dames qui font semblant de regarder ailleurs.", "It dances at dawn, tail fanned out, for ladies who pretend to look elsewhere.", "夜明けに尾を広げておどる。めすはそっぽを向いたふり。"),
    l("cassenoix", "Il enterre les graines de l'arole pour l'hiver. Celles qu'il oublie deviennent des arbres.", "It buries stone-pine seeds for winter. The ones it forgets become trees.", "冬のためにアローラ松の種をうめる。わすれた種が木になる。"),
    l("salamandre_tachetee", "Noire et jaune, elle sort quand il pleut. C'est la seule que cela réjouit.", "Black and yellow, it comes out when it rains. It is the only one pleased about it.", "黒と黄色。雨がふると出て来る。よろこんでいるのはこの子だけ。"),
    l("vipere_aspic", "Elle dort au soleil sur le mur. Tapez du pied : elle préfère s'en aller.", "It sleeps in the sun on the wall. Stamp your foot: it would rather leave.", "石がきの上で日なたぼっこ。足をならせば、向こうから去る。"),
    l("apollon", "Quatre taches rouges sur des ailes de papier. Il aime les éboulis, allez savoir pourquoi.", "Four red spots on paper wings. It loves scree, who knows why.", "紙のような羽に赤い点が四つ。なぜかがれ場が好き。"),
    l("sanglier_d_europe", "Il a labouré votre champ cette nuit. Gratuitement.", "It plowed your field last night. Free of charge.", "ゆうべ畑をたがやしてくれた。ただで。"),
    l("truite", "Elle se tient dans le courant sans bouger, et cela lui demande beaucoup de travail.", "It holds still in the current, which takes a great deal of work.", "流れの中でじっとしている。それがなかなか大変。"),
    l("omble_chevalier", "Il vit au fond, où l'eau est froide et sombre. Le ventre est rouge : personne ne le voit, c'est dommage.", "It lives at the bottom, where water is cold and dark. Its belly is red: nobody sees it, which is a shame.", "冷たく暗い底に住む。腹は赤いのに、だれも見ないのがおしい。"),
    l("fera", "Un poisson d'argent des grands lacs. Le pêcheur se lève à trois heures pour lui.", "A silver fish of the great lakes. The fisherman gets up at three for it.", "大きな湖の銀色の魚。漁師は三時に起きる。"),
    l("brochet", "Sept cents dents et pas de patience. Attention aux doigts.", "Seven hundred teeth and no patience. Mind your fingers.", "歯は七百本、がまんはゼロ。指に気をつけて。"),
    l("cygne", "Il glisse, très digne. Dessous, il pédale.", "It glides along, very dignified. Underneath, it pedals.", "水の上ではすまし顔。下では足をこいでいる。"),
    l("grebe_huppe", "Au printemps, deux grèbes se saluent, se dressent, s'offrent une algue. C'est très sérieux.", "In spring, two grebes bow, rise up, and offer each other a weed. It is very serious.", "春、二羽がおじぎをし、立ち上がり、水草をおくり合う。とてもまじめ。"),
    l("ecrevisse", "Elle recule. Selon elle, c'est vous qui avancez dans le mauvais sens.", "It walks backward. As far as it knows, you are the one going the wrong way.", "後ろへ進む。本人によれば、逆を向いているのはあなた。"),
    l("cigogne", "Elle revient au même nid chaque année, et trouve qu'il manque toujours une branche.", "It comes back to the same nest every year, and always finds it one twig short.", "毎年同じ巣にもどり、枝が一本足りないと思う。"),
    // ---------------------------------------------------------------- les creatures de la nuit
    l("porteur_de_borne", "Il porte une pierre brûlante et cherche où la poser. Plantez une borne : il s'apaise.", "He carries a burning stone and looks for where to set it down. Plant a boundary stone: he calms down.", "焼けた石を持って、置き場所をさがしている。さかい石を立てると落ち着く。"),
    l("reitre_de_fer", "Une armure des ruines, et plus personne dedans. Ils vont par trois, sans se presser.", "Armor from the ruins, with nobody left inside. They go in threes, in no hurry.", "廃きょのよろい、中にはだれもいない。三人組で、急がず来る。"),
    l("cristallier_de_glace", "Il casse les lampes. C'est donc qu'elles le gênent. C'est donc qu'il faut en apporter.", "He breaks lamps. So they bother him. So you should bring some.", "明かりをこわす。つまり苦手なのだ。つまり持って行くといい。"),
    l("bonhomme_d_hiver", "Il ne bouge pas quand on le regarde. Clignez des yeux avec prudence.", "He does not move while you look at him. Blink with care.", "見ている間は動かない。まばたきは気をつけて。"),
    // ---------------------------------------------------------------- les contrees
    l("collines_cultivees", "Des champs, un bois, un clocher, des champs. Tout est à une heure de marche.", "Fields, a wood, a steeple, fields. Everything is an hour's walk away.", "畑、林、鐘の塔、また畑。どこへ行くにも歩いて一時間。"),
    l("vergers_a_hautes_tiges", "On fauche sous les arbres et l'on cueille avec une échelle. Les vaches font le reste.", "You mow under the trees and pick with a ladder. The cows do the rest.", "木の下で草をかり、はしごで実をとる。あとは牛がやる。"),
    l("hetraie", "En avril, trois semaines de vert si tendre qu'on marche plus doucement.", "In April, three weeks of green so tender you walk more softly.", "四月の三週間、緑がやわらかくて、足音まで静かになる。"),
    l("rive_de_roseaux", "Il y a cinq mille ans, on y bâtissait sur pilotis. Aujourd'hui, ce sont les grèbes.", "Five thousand years ago, people built on stilts here. Today, it is the grebes.", "五千年前はくいの上に家があった。今はかいつぶりの家。"),
    l("grand_lac", "Il change de couleur dix fois par jour. Les gens d'ici ne regardent plus leur montre.", "It changes color ten times a day. People here no longer look at their watches.", "一日に十回色が変わる。ここの人は時計を見ない。"),
    l("coteau_de_vignes", "Trois soleils mûrissent le raisin : celui du ciel, celui du lac, celui des murs.", "Three suns ripen the grapes: the sky's, the lake's, and the walls'.", "ぶどうをみのらせる太陽は三つ。空と湖と石がき。"),
    l("plaine_noire", "Un ancien marais, noir et plat. Plantez-y n'importe quoi, puis reculez.", "An old marsh, black and flat. Plant anything, then stand back.", "もとは沼の黒くて平らな土地。何でも植えて、一歩下がろう。"),
    l("collines_de_l_emmental", "Des collines rondes comme des dos de vaches, avec une ferme sur chacune.", "Hills as round as cows' backs, with a farm on every one.", "牛の背のような丸い丘。どの上にも農家が一つ。"),
    l("cretes_de_sapins", "Le Jura se plie en longues vagues. Du haut de chacune, on voit la suivante.", "The Jura folds in long waves. From the top of each, you see the next.", "ジュラは長い波のようにうねる。一つ登れば次が見える。"),
    l("paturage_boise", "Un pré ou une forêt ? Les vaches ne se sont jamais posé la question.", "A meadow or a forest? The cows have never asked themselves.", "牧場か森か。牛は考えたこともない。"),
    l("haute_tourbiere", "Le sol tremble un peu sous le pied. Il a dix mille ans et garde tout ce qu'on lui confie.", "The ground trembles a little underfoot. It is ten thousand years old and keeps everything it is given.", "足の下が少しゆれる。一万年の土は、あずけた物を全部とっておく。"),
    l("combe_aux_dolines", "La pluie entre par des trous dans l'herbe et ressort dans une autre vallée.", "Rain goes in through holes in the grass and comes out in another valley.", "雨は草のあなに入り、別の谷から出て来る。"),
    l("falaises_blanches", "Des parois claires au-dessus des sapins. Les chamois y tiennent salon.", "Pale walls above the firs. The chamois hold court there.", "もみの木の上の白いがけ。シャモアの集会所。"),
    l("pres_a_narcisses", "Deux semaines par an, le pré est blanc. Le reste du temps, il attend.", "Two weeks a year, the meadow is white. The rest of the time, it waits.", "年に二週間だけまっ白。あとは待っている。"),
    l("sapins_et_epiceas", "L'un a les cônes debout, l'autre les a pendus. Voilà, vous êtes forestier.", "One holds its cones upright, the other hangs them. There, you are a forester.", "松ぼっくりが上向きなのと下向きなの。これであなたも森の人。"),
    l("marais_d_altitude", "Des touffes de coton blanc, de l'eau noire, et aucune envie d'y poser le pied.", "Tufts of white cotton, black water, and no wish to set foot there.", "白いわたの草と黒い水。足を入れる気にはならない。"),
    l("cretes_calcaires", "Le calcaire coupe les mains et use les semelles. La vue paie tout.", "Limestone cuts your hands and wears out your soles. The view pays for everything.", "石灰岩は手を切り、くつ底をへらす。ながめで元がとれる。"),
    l("lac_des_falaises", "Le lac entre dans la montagne comme un fjord. L'écho répond en retard.", "The lake cuts into the mountain like a fjord. The echo answers late.", "フィヨルドのように山へ入りこむ湖。こだまはおくれて答える。"),
    l("vallee_glaciaire", "Un glacier l'a creusée en forme d'auge, puis il s'est retiré en laissant les cascades.", "A glacier carved it like a trough, then withdrew and left the waterfalls.", "氷河がおけのようにほった谷。去る時に滝を残した。"),
    l("pessiere_de_montagne", "La forêt qui retient la neige. On n'y coupe un arbre qu'en réfléchissant.", "The forest that holds back the snow. You think before you cut a tree here.", "雪をせき止める森。木を切る前によく考える。"),
    l("alpage_fleuri", "Vivre l'été là-haut avec les bêtes : la saison d'alpage est à l'UNESCO depuis 2023.", "Spending summer up there with the herd: the alpine pasture season has been on UNESCO's list since 2023.", "夏を群れとともに山で暮らす。この習わしは2023年からユネスコの遺産。"),
    l("lande_a_rhododendrons", "En juillet, la montagne rougit. Personne ne sait pourquoi elle est gênée.", "In July, the mountain blushes. Nobody knows what it is embarrassed about.", "七月、山が赤くなる。何がはずかしいのか、だれも知らない。"),
    l("eboulis_et_moraines", "Ce que le glacier a laissé en partant. Il n'a pas rangé.", "What the glacier left when it withdrew. It did not tidy up.", "氷河が去る時に残したもの。片づけはしていない。"),
    l("grand_glacier", "Un fleuve qui coule d'un pas par jour. Il recule d'année en année.", "A river that flows one step a day. It draws back year after year.", "一日に一歩だけ流れる川。年ごとに短くなっている。"),
    l("cimes_eternelles", "De la roche, de la glace, du vent. On parle peu, on respire beaucoup.", "Rock, ice, wind. You talk little and breathe a lot.", "岩と氷と風。口数は少なく、息は多く。"),
    l("plaine_du_fleuve", "Une bande plate entre deux murs de trois mille mètres. Le vent y a ses habitudes.", "A flat strip between two three-thousand-meter walls. The wind has its habits here.", "三千メートルのかべの間の平地。風はいつもの道を通る。"),
    l("steppe_rocheuse", "Il y pleut si peu que l'herbe se croit en Espagne.", "It rains so little that the grass thinks it is in Spain.", "雨が少なくて、草はスペインだと思っている。"),
    l("vignes_en_murs_secs", "Des terrasses jusqu'au ciel. On y monte la terre à dos, et on redescend le raisin de même.", "Terraces up to the sky. You carry the soil up on your back, and the grapes down the same way.", "空までの段々畑。土を背負って上がり、ぶどうを背負って下りる。"),
    l("pinede_claire", "Du soleil entre les troncs, des aiguilles sèches, une odeur de résine et de vacances.", "Sun between the trunks, dry needles, a smell of resin and holidays.", "幹の間の日ざし、かわいた松葉、やにと休みの日のにおい。"),
    l("vergers_d_abricotiers", "En fleurs, on y allume parfois de petits feux la nuit, contre le gel.", "At blossom time, small fires are sometimes lit at night against the frost.", "花の時期には、霜よけに夜の小さな火をたくことがある。"),
    l("melezin", "Dix jours d'or en octobre. On prend le train exprès.", "Ten days of gold in October. People take the train just for that.", "十月の十日間は金色。それだけのために汽車に乗る。"),
    l("foret_d_aroles", "Des arbres de cinq cents ans, plus petits que vous ne pensiez, plus têtus aussi.", "Trees five hundred years old, smaller than you expected, and more stubborn.", "五百才の木。思ったより小さく、思ったよりがんこ。"),
    l("haute_vallee_aux_lacs", "Quatre lacs en chapelet, un ciel immense, l'air qui pique.", "Four lakes on a string, a huge sky, air that stings.", "じゅずのように四つの湖、大きな空、ぴりっとした空気。"),
    l("vallee_de_granit", "Le torrent a poli la pierre des milliers d'années. Il n'est toujours pas satisfait.", "The torrent has polished the stone for thousands of years. It is still not satisfied.", "何千年も石をみがいてきた流れ。まだ満足していない。"),
    l("chataigneraie", "Des arbres creux où l'on tient à trois, et un tapis qui pique.", "Hollow trees big enough for three, and a carpet that stings.", "三人入れるうろの木と、ちくちくするじゅうたん。"),
    l("collines_aux_camelias", "Des camélias en fleurs en mars, avec la neige juste au-dessus. Ils viennent du Japon, eux aussi.", "Camellias in bloom in March, with snow just above. They too come from Japan.", "三月に咲くつばき、すぐ上には雪。この花も日本から来た。"),
    l("lac_du_sud", "Le même pays, et pourtant on enlève sa veste en arrivant.", "The same country, and yet you take off your jacket when you get here.", "同じ国なのに、着くと上着をぬぐ。"),
    l("plaine_du_sud", "Du maïs, du riz, de la brume le matin. Les Alpes sont derrière, pour une fois.", "Corn, rice, morning mist. For once, the Alps are behind you.", "とうもろこしと米と朝もや。めずらしくアルプスは後ろ。"),
    // ---------------------------------------------------------------- les quatre langues
    l("langue_francaise", "À l'ouest, on dit « Bonjour ». Le pays a quatre langues nationales : on change de mot en changeant de vallée.", "In the west, people say “Bonjour”. The country has four national languages: change valleys, change words.", "西では「ボンジュール」。この国の国語は四つ。谷が変われば言葉も変わる。"),
    l("langue_allemande", "Au centre, on dit « Grüezi », ou « Grüessech » dans l'Emmental. L'allemand des livres, c'est pour écrire.", "In the center, people say “Grüezi”, or “Grüessech” in the Emmental. The German of books is for writing.", "まん中では「グリュエツィ」、エメンタールでは「グリュエサッハ」。本のドイツ語は書くためのもの。"),
    l("langue_romanche", "À l'est, on dit « Allegra ». Le romanche est la quatrième langue nationale depuis 1938.", "In the east, people say “Allegra”. Romansh has been the fourth national language since 1938.", "東では「アレグラ」。ロマンシュ語は1938年から四つめの国語。"),
    l("langue_italienne", "Au sud, on dit « Buongiorno », et l'on mange dehors dès qu'on peut.", "In the south, people say “Buongiorno”, and eat outdoors whenever they can.", "南では「ブオンジョルノ」。できるだけ外で食べる。"),
    // ---------------------------------------------------------------- les villages
    l("bourg_a_arcades", "On fait ses courses au sec, sous les maisons. La fontaine est peinte, la tour a l'heure.", "You do your shopping in the dry, beneath the houses. The fountain is painted, the tower has the time.", "家の下のアーケードで、ぬれずに買い物。泉には色がぬられ、塔には時計。"),
    l("village_vigneron", "Des maisons serrées pour laisser toute la place à la vigne.", "Houses squeezed together to leave all the room to the vines.", "ぶどうに場所をゆずって、家はくっつき合う。"),
    l("village_d_horlogers", "Des fenêtres en rang, un établi derrière chacune : dans le Jura, l'hiver se passait à l'heure près.", "Windows in rows, a bench behind each: in the Jura, winter was spent to the minute.", "並んだ窓のうしろに仕事台が一つずつ。ジュラの冬は一分ごとに過ぎた。"),
    l("hameau_de_l_emmental", "Un toit qui touche presque terre. Dessous : la famille, le foin, vingt vaches et trois générations.", "A roof that almost touches the ground. Beneath it: the family, the hay, twenty cows and three generations.", "地面にとどきそうな屋根。下には家族と干し草と牛二十頭、三世代。"),
    l("port_du_lac", "Des filets qui sèchent, un vapeur à l'heure, une dame qui attend quelqu'un.", "Nets drying, a steamer on time, a lady waiting for someone.", "ほした網、時間どおりの汽船、だれかを待つ人。"),
    l("village_de_chalets", "Des pierres sur le toit pour que le vent n'y touche pas, des dates au-dessus des portes.", "Stones on the roof so the wind will leave it alone, dates above the doors.", "風に飛ばされないよう屋根に石。戸の上には年号。"),
    l("alpage", "Quatre cabanes, un chaudron. On y vit l'été, avec les bêtes ; l'hiver, c'est la neige qui habite là.", "Four huts, one cauldron. People live here in summer, with the herd; in winter, the snow moves in.", "小屋が四つ、大なべが一つ。夏は人と牛、冬は雪が住む。"),
    l("village_de_madriers", "Des maisons noires, des greniers sur des champignons de pierre, et des souris contrariées.", "Black houses, granaries on stone mushrooms, and disappointed mice.", "黒い家、石のきのこの上の倉、がっかりしたねずみ。"),
    l("village_engadinois", "Des murs épais comme un bras, gravés de fleurs et de poissons. Les fenêtres boivent la lumière.", "Walls an arm thick, carved with flowers and fish. The windows drink the light.", "うでの長さほどの厚いかべに花と魚のもよう。窓は光を飲む。"),
    l("village_de_pierre", "La maison, le toit, la table, le banc : tout est sorti de la même montagne.", "House, roof, table, bench: everything came out of the same mountain.", "家も屋根も机もいすも、みんな同じ山から出た。"),
    l("station_de_montagne", "On venait pour l'air. On est resté pour la patinoire, la terrasse et le train de cinq heures.", "People came for the air. They stayed for the ice rink, the terrace and the five o'clock train.", "空気のために来て、スケートとテラスと五時の汽車のために残った。"),
    l("grande_ville", "Des trams, des quais, une gare de verre. On court, mais poliment.", "Trams, quays, a glass station. People hurry, but politely.", "路面電車、川岸、ガラスの駅。みんな急ぐが、礼ぎ正しい。"),
    // ---------------------------------------------------------------- les petits lieux
    l("chateau_sur_le_lac", "Il a les pieds dans l'eau depuis des siècles et n'a jamais pris froid.", "It has had its feet in the water for centuries and never caught cold.", "何百年も足を水につけて、かぜをひいたことがない。"),
    l("hospice_du_col", "La porte n'est pas fermée. Elle ne l'a jamais été : quelqu'un arrive peut-être.", "The door is not locked. It never has been: someone may be coming.", "戸にかぎはない。むかしからない。だれか来るかもしれないから。"),
    l("cabane_de_montagne", "Une couverture, une soupe, un livre où l'on écrit son nom avant de monter.", "A blanket, some soup, and a book where you write your name before climbing.", "毛布とスープと、登る前に名前を書く帳面。"),
    l("pont_du_diable", "Dans la gorge des Schöllenen, on l'appelle ainsi depuis 1587 au moins. Le diable n'a pas touché son salaire.", "In the Schöllenen gorge, it has had that name since at least 1587. The devil never got paid.", "シェレネン渓谷の橋。1587年にはもうこの名だった。悪魔は手間賃をもらっていない。"),
    l("pont_couvert", "Un toit sur un pont : ce n'est pas pour les gens, c'est pour les poutres. Les gens en profitent.", "A roof on a bridge: not for the people, for the beams. The people make the most of it.", "橋の屋根は人のためでなく、はりのため。人はちゃっかり雨やどり。"),
    l("moulin", "La roue tourne, la meule grogne, le meunier sait tout sur tout le monde.", "The wheel turns, the millstone grumbles, the miller knows everything about everyone.", "車が回り、うすがうなり、粉屋は村のことを何でも知っている。"),
    l("bisse_suspendu", "Une planche au-dessus du vide et l'eau qui court à côté de vous. Un homme marchait là toutes les nuits, pour écouter.", "A plank above the drop, and water running beside you. A man walked it every night, to listen.", "谷の上の板一枚、となりを水が走る。毎晩、音を聞いて歩く人がいた。"),
    l("chalet_d_alpage", "Une pièce pour le feu, une pièce pour le fromage. On dort au-dessus, dans le foin.", "One room for the fire, one for the cheese. You sleep above, in the hay.", "一部屋は火に、一部屋はチーズに。人は上の干し草でねる。"),
    l("raccard", "On y battait et gardait le seigle. Les disques de pierre veillent encore.", "Rye was threshed and kept here. The stone disks are still on guard.", "ライ麦を打ってしまった倉。石の円ばんは今も番をしている。"),
    l("ruine_de_chateau", "Trois murs et un hibou. Le quatrième mur est dans les maisons du village.", "Three walls and an owl. The fourth wall is in the village's houses.", "かべが三つとふくろう。四つめは村の家になった。"),
    l("village_sur_pilotis", "Autour des Alpes, l'UNESCO protège 111 de ces villages, dont 56 en Suisse. L'eau a gardé jusqu'aux filets.", "Around the Alps, UNESCO protects 111 of these villages, 56 of them in Switzerland. The water kept even the nets.", "アルプスのまわりの111か所がユネスコの遺産、うち56がスイス。水は網まで残した。"),
    l("kiosque_a_musique", "Le dimanche, la fanfare joue. Le reste de la semaine, les moineaux.", "On Sundays, the band plays. The rest of the week, the sparrows do.", "日曜は音楽隊、ほかの日はすずめが歌う。"),
    l("buvette", "Une planche, deux tonneaux, un sirop. Elle est toujours juste après la montée.", "A plank, two barrels, a cordial. It is always just past the climb.", "板とたる二つとシロップ。いつも坂を登りきった所にある。"),
    l("poste_de_douane", "« Rien à déclarer ? » Le douanier regarde votre fromage. Il a déjà compris.", "“Anything to declare?” The officer looks at your cheese. They already know.", "「申告する物は？」役人はあなたのチーズを見ている。もうわかっている。"),
    l("glaciere", "On y rangeait la glace de l'hiver pour l'été. Le frigo, en pierre, sans prise.", "Winter's ice was stored here for summer. A stone fridge, with no plug.", "冬の氷を夏までしまう所。コンセントのいらない石の冷蔵庫。"),
    l("oratoire", "Un toit pour une bougie. On s'arrête, on souffle, on repart.", "A roof for one candle. You stop, catch your breath, and go on.", "ろうそく一本のための屋根。立ち止まり、息をついて、また歩く。"),
    // ---------------------------------------------------------------- les merveilles et les grottes
    l("coeur_du_grand_glacier", "L'idée vient d'Aletsch, le plus grand glacier des Alpes. Il a reculé de 1,3 kilomètre entre 1980 et 2016.", "The idea comes from Aletsch, the largest glacier in the Alps. It drew back 1.3 kilometers between 1980 and 2016.", "もとはアルプス最大のアレッチ氷河。1980年から2016年に1.3キロ短くなった。"),
    l("grande_chute", "Comme celle du Rhin : large de cent cinquante mètres, haute de vingt-trois. On ne s'entend plus, on sourit.", "Like the Rhine's: a hundred and fifty meters wide, twenty-three high. You cannot hear each other, so you smile.", "ライン滝のように幅150メートル、高さ23メートル。声が聞こえないので笑い合う。"),
    l("la_dent", "Une pyramide seule contre le ciel. Elle a sa propre météo.", "A pyramid alone against the sky. It has its own weather.", "空に一つだけ立つ三角の山。天気も自分だけのもの。"),
    l("cirque_de_pierre", "Un fer à cheval de falaises. Dites votre nom : il revient par l'autre bord.", "A horseshoe of cliffs. Say your name: it comes back from the other side.", "馬のひづめの形のがけ。名前を呼ぶと、向こうから返って来る。"),
    l("trou_sans_fond", "Des étages de galeries sous la montagne. On n'a jamais trouvé le dernier.", "Floor upon floor of galleries beneath the mountain. Nobody has ever found the last one.", "山の下に何階もの通路。一番下はだれも見つけていない。"),
    l("grotte_du_jura", "L'eau a dessiné des colonnes, une goutte à la fois. Ne parlez pas trop fort, elle travaille.", "Water has drawn columns, a drop at a time. Do not talk too loud, it is working.", "水が一滴ずつ柱をえがいた。仕事中なので静かに。"),
    l("gouffre", "Lâchez un caillou, comptez. Vous comptez encore ? Attachez la corde.", "Drop a pebble, count. Still counting? Tie the rope.", "小石を落として数えよう。まだ数えている？ ロープを結ぼう。"),
    l("galerie_a_cristaux", "Votre lampe entre, et mille autres s'allument.", "Your lamp goes in, and a thousand others light up.", "明かりを一つ入れると、千の明かりがともる。"),
    // ---------------------------------------------------------------- les legendes et les liens (etape 5)
    // les creatures rares
    l("vouivre", "Un serpent ailé qui porte sa pierre au front. Elle la pose pour se baigner, et ne regarde plus que l'eau.", "A winged serpent with a stone on its brow. She sets it down to bathe, and then watches only the water.", "額に石をつけた翼のあるへび。水あびの時だけ石を置き、水しか見ていない。"),
    l("basilic", "Ne le regardez pas. Montrez-lui plutôt de quoi il a l'air.", "Do not look at it. Show it what it looks like instead.", "目を合わせないこと。自分の顔を見せてやろう。"),
    l("dahu", "Deux pattes courtes, deux longues : parfait dans la pente, tant qu'il ne se retourne pas. Appelez-le de derrière.", "Two short legs, two long ones: perfect on a slope, as long as it never turns around. Call it from behind.", "短い足が二本、長い足が二本。坂では完ぺき、ふり返らなければ。後ろから呼ぼう。"),
    l("diable_du_pont", "Il bâtit bien, et vite. C'est sur le prix qu'il faut l'écouter jusqu'au bout.", "He builds well, and fast. It is about the price that you should listen to the end.", "仕事は早くて上手。ただし、代金の話は最後まで聞くこと。"),
    l("nain_de_montagne", "Une gorgée de lait d'alpage, et vos outils sont neufs. Ne riez pas de sa taille : il entend tout.", "A sip of alpine milk, and your tools are new. Do not laugh at his size: he hears everything.", "高原のミルクを一口あげると、道具が新品に。背たけを笑わないこと。全部聞こえている。"),
    l("servan", "Laissez-lui un seau de lait, il rangera l'étable. Oubliez-le, il la rangera aussi, à sa façon.", "Leave him a pail of milk and he will tidy the barn. Forget him, and he will tidy it too, his own way.", "ミルクを置けば牛小屋を片づけてくれる。忘れると、彼なりのやり方で片づける。"),
    l("automate_horloger", "Il s'arrête, et l'on croit qu'il est fini. La clef est dans son dos : tournez-la.", "It stops, and you think it is done for. The key is in its back: turn it.", "止まると、もうだめだと思う。背中の鍵を回してみよう。"),
    l("creature_du_glacier", "Elle fuit qui va bien. Elle vient à qui tombe dans la neige.", "It flees those who are well. It comes to those who fall in the snow.", "元気な人からは逃げる。雪にたおれた人のところへ来る。"),
    l("marcheur_du_glacier", "La nuit, ils passent en file, une lanterne chacun. Laissez la porte ouverte, et le chemin libre.", "At night they pass in single file, one lantern each. Leave your door open, and their path clear.", "夜、一人ずつちょうちんを持って列で通る。戸は開け、道は空けておこう。"),
    l("rollibock", "Le bouc du grand glacier. On ne le réveille qu'en criant son nom ; on ne le bat qu'en le faisant tomber.", "The billy goat of the great glacier. Only shouting its name wakes it; only a fall beats it.", "大氷河のおすヤギ。名前を叫ばないと起きず、落とさないと勝てない。"),
    l("dragon_du_pilate", "Il dort au sommet, là où le vent tourne. Marchez doucement, et gardez le vent dans le dos.", "It sleeps at the summit, where the wind turns. Walk softly, and keep the wind at your back.", "風の回る山頂で眠っている。そっと歩き、追い風を背に。"),
    // les objets d'or
    l("arbalete_de_tell", "Un seul carreau par jour. Le premier a pris une pomme, et tout le monde a respiré.", "One bolt a day. The first one took an apple, and everyone breathed again.", "一日に一本だけ。最初の一本はリンゴに当たり、みんなほっとした。"),
    l("escarboucle", "La pierre de la vouivre. Dans la main, la nuit s'éclaire et l'eau se respire.", "The vouivre's stone. In your hand, the night grows bright and water can be breathed.", "ヴイーヴルの石。手に持つと夜が明るくなり、水の中で息ができる。"),
    l("pierre_du_dragon", "Tiède, même en hiver. Une fois par jour, elle prend tous vos maux.", "Warm, even in winter. Once a day, it takes away all your pains.", "冬でも温かい。一日に一度、痛みをすべて取ってくれる。"),
    l("corne_du_rollibock", "Elle dit « gèle » à l'eau, et « casse » à la glace. Elle ne sait rien dire d'autre.", "It says “freeze” to water, and “break” to ice. It can say nothing else.", "水には「凍れ」、氷には「割れろ」と言う。ほかの言葉は知らない。"),
    l("clef_de_l_horloger", "Trois tours, et le temps repart à zéro pour un objet. Une fois tous les huit jours.", "Three turns, and time starts afresh for one object. Once every eight days.", "三回まわすと、道具一つの時間がはじめにもどる。八日に一度。"),
    // ce que l'on fait a deux, a trois
    l("servante_a_the", "Née au Japon, remontée par un horloger du Jura. Elle porte la tasse aux autres, jamais à vous.", "Born in Japan, wound by a clockmaker of the Jura. It carries the cup to others, never to you.", "日本で生まれ、ジュラの時計師が巻いた。お茶はほかの人へ運び、自分には来ない。"),
    l("skis_laques", "Douze couches de laque sur un bon frêne. La neige n'a rien compris.", "Twelve coats of lacquer on good ash wood. The snow never understood.", "よいトネリコに漆を十二回。雪は何が起きたかわからない。"),
    l("chocolat_au_the_vert", "Doux, puis amer, puis doux. On en reprend pour vérifier.", "Sweet, then bitter, then sweet. You take another to make sure.", "甘く、苦く、また甘い。たしかめるために、もう一つ。"),
    l("table_a_caquelon", "Les pieds au chaud sous la couverture, la fondue au milieu. Personne ne se lève plus.", "Feet warm under the blanket, fondue in the middle. Nobody gets up any more.", "足はこたつ、まん中にフォンデュ。もうだれも立たない。"),
    l("paravent_grave", "Du papier noir découpé comme au Pays-d'Enhaut, dans un cadre du Japon. Il y a seize images : touchez-le.", "Black paper cut as in the Pays-d'Enhaut, in a Japanese frame. It has sixteen pictures: touch it.", "ペイ・ダンオーの切り絵を日本の屏風に。絵は十六枚。さわってみよう。"),
    l("jardin_de_poche", "Une mousse, une pierre, un edelweiss, une cloche de verre. Une montagne qui tient dans la main.", "Some moss, a stone, an edelweiss, a glass bell. A mountain that fits in your hand.", "こけと石とエーデルワイス、ガラスの鐘。手のひらにのる山。"),
    l("bob_a_quatre", "Quatre personnes, un seul frein. Choisissez bien celle qui le tient.", "Four people, one brake. Choose well who holds it.", "四人乗りで、ブレーキは一つ。だれに持たせるかはよく選ぼう。"),
    l("grande_cabine", "Huit places, cent soixante blocs de vide, et quelqu'un qui dit toujours « ne regardez pas en bas ».", "Eight places, a hundred and sixty blocks of nothing, and someone who always says “don't look down”.", "八人乗り、足の下は百六十ブロックの空。「下を見ないで」と必ずだれかが言う。"),
    l("pont_suspendu", "Il se déroule d'une rive à l'autre, et se remporte sous le bras.", "It unrolls from one side to the other, and leaves again under your arm.", "向こう岸までのばして渡り、わきにかかえて持ち帰る。"),
    l("accordeon_des_deux_rives", "Un air d'ici, un air de là-bas. Le soufflet ne fait pas la différence.", "One tune from here, one from over there. The bellows cannot tell them apart.", "こちらの曲と、向こうの曲。ふいごに区別はない。"),
    l("tablette_aux_pacanes", "Du lait des alpages, des noix du Sud. Elle se croque en marchant.", "Milk from the alps, nuts from the South. You can munch it as you walk.", "高原のミルクと南部の木の実。歩きながらかじれる。"),
    l("chocolat_chaud_a_l_erable", "Il chasse le froid pour trois minutes de plus que le courage.", "It drives off the cold for three minutes longer than courage does.", "勇気より三分長く、寒さを追いはらう。"),
    l("express_des_cimes", "Il monte à la vitesse où les autres descendent. Huit wagons derrière lui.", "It climbs as fast as others come down. Eight carts behind it.", "ほかの列車が下る速さで登る。後ろに貨車を八両。"),
    l("planetaire", "Trois pays, trois heures, une seule lune. Tout le monde regarde la même.", "Three countries, three hours, one moon. Everyone looks at the same one.", "三つの国、三つの時刻、月は一つ。みんな同じ月を見ている。"),
    l("poste_des_trois_mondes", "Un plateau, une pièce, un cor qui sonne à l'autre bout du monde.", "One tray, one coin, and a horn that sounds at the other end of the world.", "箱一つと硬貨一枚。世界の反対側で角笛が鳴る。"),
    l("vitrail_des_heures", "Il a la couleur du ciel de là-bas. Quand il rougit, quelqu'un y ferme ses volets.", "It wears the color of the sky over there. When it reddens, someone there is closing their shutters.", "遠い国の空の色をしている。赤くなるころ、だれかが雨戸をしめている。"),
    l("bouquet_final", "Trois étages, trois pays. Le silence d'après fait partie du feu d'artifice.", "Three stages, three countries. The silence afterwards is part of the fireworks.", "三段の花火、三つの国。そのあとの静けさも花火のうち。"),
    l("banquet_des_trois_tables", "Huit parts, huit bienfaits. On ne se sert qu'une fois : il faut donc inviter.", "Eight shares, eight boons. You serve yourself only once: so you have to invite.", "八皿に八つのめぐみ。食べられるのは一度だけ。だから人を招こう。"),
    // les donjons
    l("mine_de_sel", "On y descend sec. On en remonte plus vite qu'on ne voudrait : l'eau aussi.", "You go down dry. You come up faster than you meant to: so does the water.", "下りる時は乾いている。上がる時は急ぎ足。水もいっしょに上がってくる。"),
    l("mine_d_or_du_col", "Le plafond n'aime pas qu'on se presse. Accroupi, il vous laisse passer.", "The ceiling dislikes haste. Crouch, and it lets you by.", "天井は急ぐ人がきらい。しゃがめば通してくれる。"),
    l("chateau_du_reitre", "Le pont est levé, et la garde n'a pas été relevée depuis longtemps. Il reste une cloche.", "The drawbridge is up, and the guard has not been relieved for a long time. There is still a bell.", "橋は上がったまま、見張りもずっと交代していない。鐘だけが残っている。"),
    l("manufacture_arretee", "Mille montres à la même heure. Trois rouages, et elles se remettent à en discuter.", "A thousand watches at the same hour. Three gears, and they start arguing about it again.", "千の時計が同じ時刻で止まっている。歯車三つで、また言い合いを始める。"),
    l("grand_hotel_ferme", "Les lustres sont encore là. La clef de la suite est quelque part dans les étages.", "The chandeliers are still there. The key to the suite is somewhere upstairs.", "シャンデリアはまだある。特別室の鍵は、上の階のどこかに。"),
    l("coeur_du_glacier", "Tout est bleu, et rien n'est chaud. Gardez une flamme à la main.", "Everything is blue, and nothing is warm. Keep a flame in your hand.", "すべてが青く、温かいものは何もない。火を手放さないこと。"),
    l("antre_du_dragon", "Un nid de pierre au sommet. Ce qui brille au fond n'a pas été oublié.", "A nest of stone at the summit. What shines at the bottom has not been forgotten.", "山頂の石の巣。底で光るものは、忘れ物ではない。"),
    // ---------------------------------------------------------------- les pages noires
    l("page_vote_des_femmes", "Ici, tout le monde lève la main. En vrai, les femmes n'ont voté dans tout le pays qu'en 1971, et en 1991 à Appenzell Rhodes-Intérieures.", "Here, everyone raises a hand. In truth, women could vote nationwide only from 1971, and in Appenzell Innerrhoden from 1991.", "ここではみんなが手を挙げる。実際には、女性が国の選挙で投票できたのは1971年から、アッペンツェル・インナーローデンでは1991年から。"),
    l("page_commerce_colonial", "Le pays n'avait ni mer ni colonies. Des maisons suisses ont pourtant pris part à la traite et aux plantations. Le coton, le cacao et le sucre en portent la trace.", "The country had no sea and no colonies. Yet Swiss firms took part in the slave trade and in plantations. Cotton, cocoa and sugar carry the trace.", "海も植民地もない国だった。それでもスイスの商会は奴隷貿易や農園に加わった。綿、カカオ、砂糖にその跡が残る。"),
    r("page_enfants_yeniches", "De 1926 à 1973, environ six cents enfants yéniches furent enlevés à leurs familles. En février 2025, le Conseil fédéral a reconnu un crime contre l'humanité.", "From 1926 to 1973, about six hundred Yenish children were taken from their families. In February 2025, the Federal Council recognized a crime against humanity.", "1926年から1973年、約六百人のイェニシェの子どもが家族から引きはなされた。2025年2月、連邦政府は人道に対する罪と認めた。"),
    r("page_yeniches_et_sinti", "Les Yéniches et les Sinti sont d'ici, eux aussi, depuis des siècles. Cette page attend d'être relue par eux.", "The Yenish and the Sinti are from here too, and have been for centuries. This page is waiting for them to read it.", "イェニシェとシンティも、何百年も前からこの国の人びと。このページは本人たちに読んでもらうのを待っている。"),
    r("page_enfants_places", "Longtemps, des enfants pauvres furent placés de force dans des fermes, pour y travailler. Le pays leur a présenté ses excuses le 11 avril 2013.", "For a long time, poor children were placed by force on farms, to work. The country apologized to them on April 11, 2013.", "長い間、まずしい子どもが無理やり農家にあずけられ、働かされた。2013年4月11日、国はあやまった。"),
    r("page_sutter", "John Sutter partit d'ici et fonda la « Nouvelle-Helvétie » en Californie. Il y fit travailler des Amérindiens sous la contrainte.", "John Sutter left here and founded “New Helvetia” in California. There he forced Native Americans to work for him.", "ジョン・サッターはこの国を出て、カリフォルニアに「新ヘルヴェティア」を作った。そこで先住民を無理やり働かせた。"),
];

/// Ou se lit chaque page noire : (la sorte de village, la page).
const PAGES: &[(&str, &str)] = &[
    ("bourg_a_arcades", "page_vote_des_femmes"),
    ("port_du_lac", "page_commerce_colonial"),
    ("grande_ville", "page_commerce_colonial"),
    ("village_de_chalets", "page_enfants_yeniches"),
    ("bourg_a_arcades", "page_yeniches_et_sinti"),
    ("hameau_de_l_emmental", "page_enfants_places"),
    ("grande_ville", "page_sutter"),
];

/// Les choses qui partagent la ligne d'une autre : (le mot, la cle de la ligne).
const PAREILS: &[(&str, &str)] = &[
    ("calcaire_jaune_taille", "calcaire_jaune"), ("molasse_taillee", "molasse"), ("dalles_de_gneiss", "gneiss"), ("marbre_blanc_poli", "marbre_blanc"), ("toit_ardoise_noire", "ardoise_noire"),
    ("fente_a_cristaux", "cristal_de_roche_alpin"), ("bloc_de_cristal_de_roche", "cristal_de_roche_alpin"), ("fente_a_quartz_fume", "quartz_fume"), ("fente_a_fluorite", "fluorite_rose"), ("roche_asphaltique", "asphalte"),
    ("pommes_de_terre", "pomme_de_terre"), ("pomme_de_terre_cuite", "pomme_de_terre"), ("grains_de_seigle", "seigle"), ("grains_d_orge", "orge"), ("grains_d_epeautre", "epeautre"), ("graines_de_lin", "lin"), ("fibre_de_lin", "lin"),
    ("choux", "chou"), ("graines_de_chou", "chou"), ("poireaux", "poireau"), ("graines_de_poireau", "poireau"), ("oignons", "oignon"), ("betteraves", "betterave"), ("graines_de_betterave", "betterave"),
    ("raisin", "vigne"), ("sarment", "vigne"), ("crocus_a_safran", "brins_de_safran"), ("bulbe_de_safran", "brins_de_safran"), ("graines_de_gentiane", "gentiane_jaune"), ("racine_de_gentiane", "gentiane_jaune"),
    ("cerises_au_verger", "cerisier"), ("cerises", "cerisier"), ("abricots_au_verger", "abricotier"), ("abricot", "abricotier"), ("noix_au_verger", "noyer"), ("noix", "noyer"), ("chataignes_au_verger", "chataignier"), ("chataigne", "chataignier"), ("chataignes_grillees", "chataignier"),
    ("andain", "foin"), ("andain_de_foin_sec", "foin"), ("botte_de_foin", "foin"), ("faux", "foin"),
    ("seau_de_lait_de_plaine", "seau_de_lait_d_alpage"), ("seau_de_lait_de_montagne", "seau_de_lait_d_alpage"),
    ("lait_empresure_de_plaine", "presure"), ("lait_empresure_de_montagne", "presure"), ("lait_empresure_d_alpage", "presure"), ("caille_de_plaine", "caille_d_alpage"), ("caille_de_montagne", "caille_d_alpage"),
    ("pate_molle_jeune", "pate_molle"), ("pate_molle_mi_vieille", "pate_molle"), ("pate_molle_vieille", "pate_molle"), ("fromage_a_racler_jeune", "fromage_a_racler"), ("fromage_a_racler_mi_vieux", "fromage_a_racler"), ("fromage_a_racler_vieux", "fromage_a_racler"),
    ("meule_d_alpage_jeune", "meule_d_alpage"), ("meule_d_alpage_mi_vieille", "meule_d_alpage"), ("meule_d_alpage_vieille", "meule_d_alpage"), ("demi_meule_au_feu", "raclette"),
    ("ressort", "mouvement_d_horlogerie"), ("rouage", "mouvement_d_horlogerie"), ("echappement", "mouvement_d_horlogerie"), ("cadran", "mouvement_d_horlogerie"), ("boitier_de_montre", "mouvement_d_horlogerie"), ("verre_de_cristal", "mouvement_d_horlogerie"),
    ("catelles_vertes", "poele_a_catelles"), ("mat_de_tram", "voie_de_tram"), ("torrefacteur", "chocolat_noir"), ("broyeur_a_cacao", "chocolat_noir"), ("feves_torrefiees", "chocolat_noir"), ("pate_de_cacao", "chocolat_noir"),
    ("soupe_d_orge_des_grisons", "soupe_a_l_orge"), ("rampe_de_hornuss", "palet_de_hornuss"), ("planchette_de_hornuss", "palet_de_hornuss"),
    ("tablier_suspendu", "pont_suspendu"), ("grande_horloge", "manufacture_arretee"),
];

/// Le rang d'une ligne par sa cle.
pub fn rang(cle: &str) -> Option<usize> {
    static R: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    R.get_or_init(|| LIGNES.iter().enumerate().map(|(k, l)| (l.cle, k)).collect()).get(cle).copied()
}

/// Le carnet de Suisse, tel que le reste du jeu le lit.
pub static CARNET: Carnet = Carnet {
    lignes: LIGNES,
    // Le meme interrupteur que les nations d'Amerique.
    relues: crate::usa::nations::ouvertes,
    rang,
    de_la_chose: ligne_de,
    de_la_bete: ligne_de_bete,
    lieux: lieux_ici,
    ascenseur: None,
};

fn du_mot(mot: &str) -> Option<usize> {
    rang(PAREILS.iter().find(|p| p.0 == mot).map_or(mot, |p| p.1))
}

/// Le mot d'une essence, d'une bete, d'un objet ou d'un bloc de pays.
fn mot_de(id: Id) -> Option<&'static str> {
    let essence = |e: crate::woods::Essence| crate::woods::NEUVES.get(e.checked_sub(crate::woods::PREMIERE)? as usize).map(|n| n.mot);
    if let Some(e) = crate::woods::of(id).map(|x| x.1).filter(|e| *e >= crate::woods::PREMIERE) {
        return essence(e);
    }
    if let Some(e) = crate::apport::ema(id) {
        return crate::betes::fiche(e).map(|f| f.mot);
    }
    if let Some((e, _)) = crate::apport::barque(id) {
        return essence(e);
    }
    if let Some((f, _)) = crate::ishi::of(id) {
        return Some(crate::ishi::FAMS[f].key);
    }
    if let Some(o) = crate::apport::objet_de(id) {
        return Some(o.mot);
    }
    crate::apport::props(id).and_then(|p| Some(p.key.split_once(':')?.1))
}

/// La ligne d'un objet ou d'un bloc, s'il est de Suisse.
pub fn ligne_de(id: Id) -> Option<usize> {
    du_mot(mot_de(id)?)
}

/// La ligne d'une creature de Suisse.
pub fn ligne_de_bete(e: crate::mobs::Espece) -> Option<usize> {
    du_mot(crate::betes::fiche(e)?.mot)
}

/// Les mots des lieux ou l'on se tient : la contree, la langue, le village, le petit lieu, la merveille, la grotte.
pub fn lieux_ici(seed: Seed, x: i32, y: i32, z: i32) -> Vec<String> {
    let mut v = vec![crate::gen::pays_at(seed, x, z).fiche().map_or("", |f| f.mot).to_string(), super::langues::ici(seed, x, z).cle().to_string()];
    let villes = crate::villages::villes(seed, x - 40, z - 40, x + 40, z + 40);
    v.extend(villes.iter().map(|w| w.sorte.mot()));
    // Les pages noires : elles se lisent la ou la chose s'est passee.
    for w in &villes {
        v.extend(PAGES.iter().filter(|p| p.0 == w.sorte.mot()).map(|p| p.1.to_string()));
    }
    v.extend(super::haltes::autour(seed, x - 8, z - 8, x + 8, z + 8).iter().map(|w| w.sorte.mot()));
    v.extend(super::donjons::autour(seed, x - 8, z - 8, x + 8, z + 8).iter().map(|w| w.sorte.mot()));
    v.extend(super::merveilles::autour(seed, x - 20, z - 20, x + 20, z + 20).iter().map(|w| w.sorte.mot().to_string()));
    if y < seed.sea() - 4 {
        v.extend(super::grottes::autour(seed, x, z, x, z).iter().map(|w| w.sorte.mot().to_string()));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G15 : chaque objet, chaque bloc, chaque bete et chaque lieu de Suisse a sa ligne.
    #[test]
    fn chaque_chose_de_suisse_a_sa_ligne() {
        let mut sans = Vec::new();
        for id in crate::apport::blocs().chain(crate::apport::objets()).filter(|id| crate::apport::pays_de(*id).is_some_and(|p| p == "suisse")) {
            if ligne_de(id).is_none() {
                sans.push(mot_de(id).map_or_else(|| crate::items::name(id).to_string(), str::to_string));
            }
        }
        sans.extend(crate::betes::de(crate::terre::SUISSE).filter(|e| ligne_de_bete(*e).is_none()).map(|e| crate::betes::fiche(e).unwrap().mot.to_string()));
        sans.extend(super::super::contrees::CONTREES.iter().map(|c| c.mot).filter(|m| rang(m).is_none()).map(str::to_string));
        sans.extend(super::super::lieux().into_iter().filter(|m| rang(m).is_none()));
        sans.extend(super::super::langues::TOUTES.iter().map(|l| l.cle()).filter(|m| rang(m).is_none()).map(str::to_string));
        sans.dedup();
        assert!(sans.is_empty(), "sans ligne : {}", sans.join(" "));
    }

    #[test]
    fn les_lignes_sont_trilingues_et_uniques() {
        let mut vus = std::collections::HashSet::new();
        for l in LIGNES {
            assert!(vus.insert(l.cle), "deux fois {}", l.cle);
            assert!(l.texte.iter().all(|t| !t.is_empty() && t.chars().count() < 260), "{}", l.cle);
        }
        for (a, b) in PAREILS {
            assert!(rang(b).is_some() && rang(a).is_none(), "{a} -> {b}");
        }
    }

    /// Les pages a relire ne s'ecrivent dans aucun carnet ; les autres pages noires, si.
    #[test]
    fn les_pages_a_relire_restent_eteintes() {
        for p in ["page_enfants_yeniches", "page_yeniches_et_sinti", "page_enfants_places"] {
            assert!(LIGNES[rang(p).unwrap()].relire && (crate::usa::nations::ouvertes() || !CARNET.visible(rang(p).unwrap())), "{p}");
        }
        for (ou, p) in PAGES {
            assert!(rang(p).is_some() && super::super::villages::SORTES.iter().any(|s| s.mot() == *ou), "{ou} {p}");
        }
    }
}
