//! Le carnet de route (lots H17 et H4) : une ligne par chose, par bete, par lieu d'Amerique, en trois langues. Il se
//! remplit tout seul ; chacun a le sien. Les choses faites l'une de l'autre (le grain, l'epi, l'epi grille ; le tronc et
//! ses planches) partagent une ligne.
//!
//! Ce qui touche aux nations et aux pages noires porte `relire: true` : ces lignes ne s'ecrivent dans aucun carnet tant que
//! des lecteurs des nations ne les ont pas relues (voir `nations::OUVERTES`).
use crate::gen::Seed;
use crate::items::Id;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Ligne {
    /// Le mot de la chose (celui du registre), ou celui du lieu.
    pub cle: &'static str,
    /// En francais, en anglais, en japonais.
    pub texte: [&'static str; 3],
    pub relire: bool,
}

const fn l(cle: &'static str, fr: &'static str, en: &'static str, ja: &'static str) -> Ligne {
    Ligne { cle, texte: [fr, en, ja], relire: false }
}

const fn r(cle: &'static str, fr: &'static str, en: &'static str, ja: &'static str) -> Ligne {
    Ligne { cle, texte: [fr, en, ja], relire: true }
}

/// On ajoute a la fin : le rang voyage entre le serveur et le jeu.
pub static LIGNES: &[Ligne] = &[
    // ---------------------------------------------------------------- les pierres et les terres
    l("sable_de_gypse", "Le sable blanc des dunes du Nouveau-Mexique. Il reste frais sous le pied, même en été.", "The white sand of New Mexico's dunes. It stays cool underfoot, even in summer.", "ニューメキシコの砂丘の白い砂。夏でもひんやりしている。"),
    l("gypse", "Cuit et broyé, il devient plâtre.", "Baked and ground, it becomes plaster.", "焼いてくだくと、しっくいになる。"),
    l("croute_de_sel", "Ce qui reste d'un lac immense quand le soleil a tout bu.", "What is left of a huge lake once the sun has drunk it all.", "太陽が大きな湖を飲みほしたあとに残ったもの。"),
    l("tourbe", "Des mousses mortes tassées dans l'eau. Elle brûle lentement.", "Dead moss packed under water. It burns slowly.", "水の中でつもった苔。ゆっくり燃える。"),
    l("terre_rouge", "La terre du Piémont et des hauts plateaux : le fer y rouille.", "The soil of the Piedmont and the plateaus: the iron in it rusts.", "高原の土。中の鉄がさびて赤い。"),
    l("gravier_aurifere", "En janvier 1848, James Marshall y vit briller un grain, à Coloma. Le monde entier suivit.", "In January 1848, at Coloma, James Marshall saw a grain shine in it. The whole world followed.", "1848年1月、コロマでマーシャルが光る粒を見つけ、世界中が後を追った。"),
    l("turquoise", "On la taille dans le Sud-Ouest depuis plus de mille ans.", "It has been carved in the Southwest for over a thousand years.", "南西部では千年以上前から細工されている。"),
    l("borax", "Des attelages de vingt mules le sortaient de la vallée de la Mort, de 1883 à 1889.", "Twenty-mule teams hauled it out of Death Valley from 1883 to 1889.", "1883年から1889年、二十頭のラバがデスバレーから運び出した。"),
    l("cuivre_natif", "Il sort de terre déjà en métal, au bord du Grand Lac. On l'y martèle depuis des millénaires.", "It comes out of the ground as metal, by the Great Lake. People have hammered it there for millennia.", "大きな湖のほとりでは、銅がそのまま金属で出てくる。何千年も前から打たれてきた。"),
    l("suintement", "Le pétrole qui monte tout seul. En 1859, Drake creusa à Titusville pour aller le chercher.", "Oil that rises by itself. In 1859, Drake drilled for it at Titusville.", "ひとりでにわく石油。1859年、ドレークがタイタスビルで掘った。"),
    l("granite_gris", "Le Maine et le New Hampshire en ont fait des ponts et des phares.", "Maine and New Hampshire made bridges and lighthouses of it.", "メインとニューハンプシャーはこれで橋や灯台を作った。"),
    l("gres_rouge", "Les arches et les tables du plateau : le vent taille depuis des millions d'années.", "The plateau's arches and mesas: the wind has been carving for millions of years.", "高原のアーチと台地。風が何百万年もけずってきた。"),
    l("gres_creme", "Du sable ancien, durci en dunes fossiles.", "Old sand, hardened into fossil dunes.", "昔の砂が固まった、化石の砂丘。"),
    l("calcaire", "Tout l'Empire State Building en est vêtu : il vient des carrières de l'Indiana.", "The whole Empire State Building wears it: it comes from Indiana quarries.", "エンパイアステートビルを包む石。インディアナの石切り場から来る。"),
    l("ardoise_bleue", "Les trottoirs des vieilles villes du Nord-Est.", "The sidewalks of the old Northeastern towns.", "北東部の古い町の歩道。"),
    l("brique_rouge", "La couleur des usines, des écoles et des rues de l'Est.", "The color of the East's mills, schools and streets.", "東部の工場や学校や通りの色。"),
    l("adobe", "Terre, eau, paille, soleil. Certaines maisons d'adobe ont mille ans.", "Earth, water, straw, sun. Some adobe houses are a thousand years old.", "土と水とわらと太陽。千年たつ家もある。"),
    l("stuc", "L'enduit blanc des missions et des ranchos.", "The white coat of missions and ranchos.", "伝道所や牧場の白いかべ。"),
    l("platre", "Les murs intérieurs, lisses et blancs.", "Indoor walls, smooth and white.", "部屋の中の、なめらかで白いかべ。"),
    l("toit_ardoise", "Un toit qui tient deux siècles, si on le laisse tranquille.", "A roof that lasts two centuries if you leave it alone.", "そっとしておけば二百年もつ屋根。"),
    l("tole_ondulee", "Légère, pliée d'avance : le toit des gens pressés.", "Light and ready-folded: the roof of people in a hurry.", "軽くて波形。急ぐ人の屋根。"),
    l("tuile_ronde", "La tuile espagnole, cuite au soleil puis au four.", "The Spanish tile, dried in the sun, then fired.", "日に干してから焼く、スペインのかわら。"),
    l("bardeaux", "Des planchettes fendues à la main ; le gris leur vient avec la pluie.", "Little boards split by hand; the gray comes with the rain.", "手で割った小さな板。雨にぬれて灰色になる。"),
    l("clin_blanc", "Des planches posées l'une sur l'autre : l'eau glisse, la maison reste sèche.", "Boards laid one over the other: water slides off, the house stays dry.", "重ねて張った板。水はすべり、家はかわいたまま。"),
    l("beton", "Les gratte-ciel et les barrages : il durcit même sous l'eau.", "Skyscrapers and dams: it hardens even under water.", "高層ビルとダム。水の中でも固まる。"),
    l("brique_brune", "Le grès brun de New York, en plus solide.", "New York's brownstone look, but sturdier.", "ニューヨークの茶色い家なみの色。"),
    l("granite_noir", "Poli comme un miroir, au pied des tours des années vingt.", "Polished like a mirror, at the foot of the towers of the twenties.", "鏡のようにみがかれた、二十年代の塔の足もと。"),
    l("carreaux_de_metro", "Le premier métro de New York ouvre le 27 octobre 1904, tout en carreaux blancs.", "New York's first subway opened on October 27, 1904, all in white tile.", "1904年10月27日、白いタイルのニューヨーク地下鉄が開業した。"),
    l("terre_cuite_vernissee", "Elle fait briller les façades art déco, pour trois fois rien.", "It makes art deco fronts shine, for next to nothing.", "アールデコの建物を安く光らせる。"),
    // ---------------------------------------------------------------- les arbres
    l("chene_blanc", "Ses glands sont doux. On en faisait les tonneaux et les navires.", "Its acorns are mild. Barrels and ships were made of it.", "どんぐりは甘い。たるや船になった。"),
    l("erable_a_sucre", "Il rougit à l'automne et donne sa sève à la fin de l'hiver. Écorcez, pendez un seau.", "It reddens in fall and gives its sap at winter's end. Tap it, hang a bucket.", "秋は赤くなり、冬の終わりに樹液をくれる。"),
    l("hickory", "Dur et souple à la fois : les manches, les battes, la fumée du barbecue.", "Both hard and springy: tool handles, bats, barbecue smoke.", "かたくてしなやか。道具の柄、バット、バーベキューのけむり。"),
    l("pacanier", "L'arbre du Texas. Son nom vient d'une langue algonquine : « la noix qu'il faut une pierre pour casser ».", "The tree of Texas. Its name comes from an Algonquian word: “nut that needs a stone to crack”.", "テキサスの木。名はアルゴンキンの言葉で「石で割る実」。"),
    l("bouleau_a_papier", "Son écorce se lève en feuilles ; elle ne pourrit pas et ne prend pas l'eau.", "Its bark peels in sheets; it does not rot and keeps out water.", "皮は紙のようにむける。くさらず、水も通さない。"),
    l("pin_a_longues_aiguilles", "Il aime le feu : sans lui, ses graines ne germent pas.", "It loves fire: without it, its seeds do not sprout.", "火を好む木。火がないと種が芽を出さない。"),
    l("cypres_chauve", "Il vit les pieds dans l'eau et perd ses aiguilles l'hiver. Certains ont plus de deux mille ans.", "It stands in water and drops its needles in winter. Some are over two thousand years old.", "水の中に立ち、冬に葉を落とす。二千才をこえる木もある。"),
    l("cornouiller", "En 1915, les États-Unis en offrent au Japon, en remerciement des cerisiers.", "In 1915, the United States gave some to Japan, in thanks for the cherry trees.", "1915年、桜のお礼にアメリカから日本へおくられた。"),
    l("tremble", "Toute une forêt peut n'être qu'un seul arbre : Pando, dans l'Utah, a 47 000 troncs.", "A whole forest can be one single tree: Pando, in Utah, has 47,000 trunks.", "森ぜんぶが一本の木のこともある。ユタのパンドは幹が四万七千本。"),
    l("pin_ponderosa", "Grattez l'écorce au soleil : elle sent la vanille.", "Scratch its bark in the sun: it smells of vanilla.", "日なたで皮をこすると、バニラのにおいがする。"),
    l("sapin_de_douglas", "Plus de cent mètres pour les plus vieux. Presque toutes les charpentes de l'Ouest.", "The oldest top a hundred meters. Nearly every frame house in the West.", "古い木は百メートルをこえる。西部の家の骨組み。"),
    l("sequoia_geant", "Le plus gros être vivant du monde. Son écorce épaisse ne brûle pas.", "The largest living thing in the world. Its thick bark does not burn.", "世界一大きな生きもの。厚い皮は燃えない。"),
    l("sequoia_cotier", "Le plus haut du monde : 115 mètres. Il boit le brouillard.", "The tallest in the world: 115 meters. It drinks the fog.", "世界一高い木、115メートル。きりを飲む。"),
    l("mesquite", "Ses racines descendent à cinquante mètres. Son bois parfume la viande.", "Its roots go down fifty meters. Its wood flavors meat.", "根は五十メートルもぐる。まきは肉にかおりをつける。"),
    l("pommier", "Venu d'Europe. Chaque pépin donne une pomme différente.", "It came from Europe. Every seed gives a different apple.", "ヨーロッパから来た木。種ごとにちがう実がなる。"),
    l("avocatier", "Venu du Mexique. La variété Hass est née chez un facteur de Californie, vers 1926.", "It came from Mexico. The Hass variety was born in a California mailman's yard, around 1926.", "メキシコから来た木。ハス種は1926年ごろ、郵便配達員の庭で生まれた。"),
    // ---------------------------------------------------------------- les plantes
    l("armoise", "Le parfum du Grand Bassin après la pluie.", "The smell of the Great Basin after rain.", "雨上がりの大盆地のかおり。"),
    l("herbe_a_bison", "Courte, têtue : les bisons la broutent, elle repousse.", "Short and stubborn: bison graze it, it grows back.", "短くて強い草。バイソンが食べても、また生える。"),
    l("barbon", "L'herbe de la grande prairie. Elle montait plus haut qu'un cavalier ; il en reste moins de quatre pour cent.", "The grass of the tall prairie. It grew higher than a rider; less than four percent is left.", "大草原の草。馬に乗った人より高かった。今は四パーセントもない。"),
    l("lupin_bleu", "La fleur du Texas, en avril, au bord de toutes les routes.", "The flower of Texas, in April, along every road.", "テキサスの花。四月、どの道ばたにも咲く。"),
    l("rudbeckie", "Un œil noir, des cils d'or.", "A black eye with golden lashes.", "黒い目に、金のまつげ。"),
    l("castilleja", "Elle vit un peu sur le dos de ses voisines : ses racines boivent aux leurs.", "It lives a little off its neighbors: its roots drink from theirs.", "となりの草の根から、少し水をもらって生きる。"),
    l("echinacee", "Les peuples des plaines la soignaient et se soignaient avec, bien avant les pharmacies.", "The peoples of the plains used it as medicine long before drugstores.", "薬局ができるずっと前から、平原の人びとの薬だった。"),
    l("pavot_de_californie", "Il se ferme la nuit, et quand il pleut.", "It closes at night, and when it rains.", "夜と雨の日は花をとじる。"),
    l("trille", "Trois feuilles, trois pétales. Il met sept ans à fleurir : on ne le cueille pas.", "Three leaves, three petals. It takes seven years to bloom: do not pick it.", "葉が三枚、花びらも三枚。咲くまで七年かかる。つまないこと。"),
    l("canneberge", "Elle pousse en tourbière. On inonde le champ : les baies mûres flottent.", "It grows in bogs. The field is flooded, and ripe berries float.", "湿地にみのる。畑に水をはると、熟した実がうく。"),
    l("spartine", "Elle tient la côte debout : sans elle, la mer mangerait la terre.", "It holds the coast together: without it the sea would eat the land.", "海岸をささえる草。これがないと海が陸を食べる。"),
    l("sarracenie", "Elle attrape des mouches dans son cornet, faute de bon sol.", "It traps flies in its pitcher, for want of good soil.", "土がやせているので、つつの葉で虫をとる。"),
    l("yucca", "Ses fibres font de la corde, ses racines du savon.", "Its fibers make rope, its roots make soap.", "せんいはなわに、根はせっけんになる。"),
    l("rhododendron", "En juin, des montagnes entières passent au rose.", "In June, whole mountains turn pink.", "六月、山がまるごとピンクになる。"),
    l("quenouille", "Tout se mange, de la racine au pollen. Le duvet rembourre les matelas.", "All of it can be eaten, from root to pollen. The fluff stuffs mattresses.", "根から花粉まで食べられる。わたはふとんに。"),
    l("mousse_espagnole", "Ni mousse, ni espagnole : une cousine de l'ananas, qui vit d'air et de pluie.", "Neither moss nor Spanish: a cousin of the pineapple, living on air and rain.", "こけでもスペインでもない。パイナップルの親せきで、空気と雨で生きる。"),
    l("ancolie", "La fleur du Colorado, bleue comme l'ombre sur la neige.", "Colorado's flower, blue as shade on snow.", "コロラドの花。雪のかげのように青い。"),
    l("fougere_epee", "Elle reste verte sous la pluie toute l'année, au pied des géants.", "It stays green in the rain all year, at the feet of giants.", "一年じゅう雨の中で緑。大木の足もとに生える。"),
    l("saguaro", "Son premier bras pousse vers soixante-quinze ans.", "Its first arm grows at around seventy-five years.", "はじめての枝は七十五才ごろに出る。"),
    l("tronc_de_josue", "Ni arbre ni cactus : un yucca géant du désert de Mojave.", "Neither tree nor cactus: a giant yucca of the Mojave Desert.", "木でもサボテンでもない。モハーベ砂漠の大きなユッカ。"),
    l("agave", "Elle fleurit une seule fois, après dix ou vingt ans, puis meurt. Son cœur cuit est un miel.", "It blooms once, after ten or twenty years, then dies. Its baked heart is like honey.", "十年から二十年で一度だけ咲き、かれる。焼いた芯はみつのよう。"),
    l("figuier_de_barbarie", "Otez les piquants au feu : le fruit est doux.", "Burn off the spines: the fruit is sweet.", "とげを火でやけば、実は甘い。"),
    l("myrtillier", "Elizabeth White et Frederick Coville l'ont cultivé les premiers, au New Jersey, en 1916.", "Elizabeth White and Frederick Coville were first to farm it, in New Jersey, in 1916.", "1916年、ニュージャージーでホワイトとコビルがはじめて育てた。"),
    // ---------------------------------------------------------------- les champs
    l("epi_de_mais", "Né au Mexique il y a neuf mille ans. Semez-le en carré : le vent le féconde.", "Born in Mexico nine thousand years ago. Plant it in blocks: the wind pollinates it.", "九千年前にメキシコで生まれた。四角く植えると、風で実がつく。"),
    l("haricots", "Il grimpe au maïs et nourrit la terre pour lui.", "It climbs the corn and feeds the soil for it.", "トウモロコシに登り、かわりに土をこやす。"),
    l("courge", "Ses larges feuilles gardent la terre fraîche au pied des deux autres.", "Its broad leaves keep the ground cool for the other two.", "大きな葉で、ほかの二つの足もとをすずしくする。"),
    l("grains_de_ble", "Venu d'Europe. Le blé rouge d'hiver arrive au Kansas en 1874, dans les malles de mennonites.", "It came from Europe. Red winter wheat reached Kansas in 1874, in the trunks of Mennonites.", "ヨーロッパから来た。赤い冬小麦は1874年、カンザスに着いた。"),
    l("coton", "Une fibre douce. Il faut une longue saison chaude pour l'ouvrir.", "A soft fiber. It takes a long hot season to open.", "やわらかいせんい。ひらくまで長い夏がいる。"),
    l("graines_de_tournesol", "Cultivé ici depuis plus de quatre mille ans, avant même le maïs en certains lieux.", "Farmed here for over four thousand years, before corn in some places.", "四千年以上前からここで育てられてきた。"),
    l("topinambour", "Un cousin du tournesol, né ici. On mange ce qui dort sous terre.", "A cousin of the sunflower, native here. You eat what sleeps underground.", "ヒマワリの親せき。地下でねむるいもを食べる。"),
    l("tomate", "Née en Amérique du Sud ; on la crut longtemps poison.", "Born in South America; long believed to be poison.", "南アメリカ生まれ。長いこと毒だと思われていた。"),
    l("piment", "Au Nouveau-Mexique, on vous demandera toujours : rouge ou vert ?", "In New Mexico they always ask: red or green?", "ニューメキシコでは必ず聞かれる。赤か、緑か？"),
    l("gombo", "Venu d'Afrique avec les gens réduits en esclavage. « Gumbo » est son nom en langue bantoue.", "It came from Africa with enslaved people. “Gumbo” is its Bantu name.", "奴隷にされた人びととアフリカから来た。ガンボはバントゥーの言葉。"),
    l("arachides", "George Washington Carver en fit plus de trois cents usages, pour sauver des terres usées.", "George Washington Carver found over three hundred uses for it, to save worn-out land.", "カーバーはやせた土地を救うため、三百以上の使い道を考えた。"),
    l("patate_douce", "Aucun lien avec la pomme de terre : c'est une cousine du liseron.", "No relation to the potato: it is a cousin of the morning glory.", "ジャガイモとは別もの。アサガオの親せき。"),
    l("manoomin", "Le « bon grain » des Ojibwés. Il pousse dans l'eau ; on le bat dans le canoë, et ce qui tombe resème le lac.", "The “good berry” of the Ojibwe. It grows in water; it is knocked into the canoe, and what falls reseeds the lake.", "オジブワの「よい実」。水に育ち、カヌーの中に落とす。こぼれた実が来年の種になる。"),
    l("seau_de_seve", "Quarante seaux de sève font un seau de sirop.", "Forty buckets of sap make one of syrup.", "樹液四十杯で、シロップ一杯。"),
    l("avocat", "Écrasé avec du piment et du sel : un mot nahuatl, « ahuacamolli ».", "Mashed with chili and salt: a Nahuatl word, “ahuacamolli”.", "とうがらしと塩でつぶす。ナワトルの言葉でアワカモリ。"),
    l("noix_de_pecan", "Le Texas en a fait son arbre en 1919.", "Texas made the pecan its state tree in 1919.", "1919年、テキサス州の木になった。"),
    // ---------------------------------------------------------------- les metiers et le village
    l("poste_fermier", "Il presse l'huile et ne dit jamais si l'année est bonne.", "He presses oil and never tells you if the year is good.", "油をしぼる。今年の出来は決して言わない。"),
    l("poste_forgeron", "Sur l'enclume, tout commence par un fer à cheval.", "On the anvil, everything starts with a horseshoe.", "金とこでは、何でもまず馬のてい鉄から。"),
    l("poste_marchand", "Tonneaux, tissu, nouvelles. Il change aussi vos kobans.", "Barrels, cloth, news. It also changes your koban.", "たると布とうわさ話。小判も両がえする。"),
    l("poste_menuisier", "Une maison à ossature se monte en quelques jours, avec des clous et des voisins.", "A frame house goes up in days, with nails and neighbors.", "くぎと近所の人がいれば、家は数日で建つ。"),
    l("poste_eleveur", "La barre où l'on noue les rênes, devant chaque porte.", "The rail where you tie your reins, before every door.", "どの家の前にもある、たづなを結ぶ横木。"),
    l("poste_meunier", "Deux pierres, un seau de grain, de la patience.", "Two stones, a bucket of grain, some patience.", "石が二つ、麦が一杯、あとは気長に。"),
    l("poste_tisserand", "Filer, tisser, coudre : rien ne se perdait, tout finissait en courtepointe.", "Spin, weave, sew: nothing was wasted, it all ended up in a quilt.", "つむぎ、織り、ぬう。あまりはみなキルトになった。"),
    l("poste_trappeur", "La peau sèche bien tendue, à l'ombre.", "A hide dries stretched tight, in the shade.", "皮はぴんと張って、日かげでほす。"),
    l("poste_orpailleur", "L'eau emporte le sable, l'or reste dans les rainures. La plupart sont repartis pauvres.", "Water takes the sand, gold stays in the riffles. Most went home poor.", "砂は流れ、金はみぞに残る。たいていの人は貧しいまま帰った。"),
    l("poste_docteur", "Une trousse de cuir, un cheval, et trente kilomètres à faire la nuit.", "A leather bag, a horse, and twenty miles to ride at night.", "皮のかばんと馬で、夜の三十キロを行く。"),
    l("poste_institutrice", "Une seule salle pour tous les âges ; les grands aident les petits.", "One room for all ages; the big ones help the small.", "教室は一つ。大きい子が小さい子を助ける。"),
    l("poste_telegraphiste", "« What hath God wrought » : Morse, de Washington à Baltimore, le 24 mai 1844.", "“What hath God wrought”: Morse, from Washington to Baltimore, May 24, 1844.", "1844年5月24日、モールスがワシントンからボルチモアへ最初の電文を送った。"),
    l("poste_cuisinier", "Le café chauffe avant le jour.", "The coffee is on before dawn.", "夜明け前からコーヒーがわいている。"),
    l("balle_de_coton", "Deux cents kilos sous la toile.", "Five hundred pounds under the canvas.", "ぬのの下に二百キロ。"),
    l("botte_de_ble", "On la couche, on s'assoit dessus, on danse autour.", "You stack it, sit on it, dance around it.", "つんで、すわって、まわりでおどる。"),
    l("rondins", "Une cabane de rondins : une hache, une semaine, et de la boue dans les fentes.", "A log cabin: an axe, a week, and mud in the cracks.", "丸太小屋。おのと一週間、すきまには泥。"),
    l("lit", "Sa courtepointe raconte la famille, un carré par histoire.", "Its quilt tells the family, one square per story.", "キルトの四角ひとつずつが、家族の話。"),
    l("cloche", "L'école, le feu, la réunion : tout le village sait lire ses coups.", "School, fire, meeting: the whole town can read its strokes.", "学校、火事、集会。鳴り方で町じゅうがわかる。"),
    l("barrage_de_castor", "Les castors noient la vallée, et la vallée y gagne.", "Beavers flood the valley, and the valley is better for it.", "ビーバーが谷に水をため、谷はゆたかになる。"),
    // ---------------------------------------------------------------- la maison et la ville
    l("fauteuil_a_bascule", "Le soir, sous le porche. On n'est pas obligé de parler.", "In the evening, on the porch. You do not have to talk.", "夕方のポーチで。話さなくてもいい。"),
    l("tabouret", "Au comptoir du diner, à côté d'un inconnu.", "At the diner counter, next to a stranger.", "食堂のカウンター、知らない人のとなり。"),
    l("chaise", "La chaise à barreaux des Shakers se pend au mur pour balayer.", "The Shakers' ladder-back chair hangs on the wall for sweeping.", "シェーカーのいすは、そうじの時かべにかける。"),
    l("banc", "Celui de la place garde les mêmes deux vieux depuis toujours.", "The one on the square has had the same two old men forever.", "広場のベンチには、いつも同じ二人の老人。"),
    l("table_de_ferme", "Douze assiettes, un seul plat au milieu.", "Twelve plates, one dish in the middle.", "皿は十二枚、まん中に大皿ひとつ。"),
    l("plan_de_cuisine", "La pâte à tarte s'y étale, pas ailleurs.", "Pie dough is rolled here and nowhere else.", "パイ生地はここでのばす。"),
    l("horloge_haute", "« My Grandfather's Clock », une chanson de 1876, lui a donné son nom.", "“My Grandfather's Clock”, a song of 1876, gave it its name.", "1876年の歌「大きな古時計」で有名になった。"),
    l("baignoire", "Le samedi, toute la famille, dans l'ordre d'âge.", "Saturdays, the whole family, oldest first.", "土曜の夜、年の順に家族みんなで。"),
    l("lampe_a_petrole", "Elle a sauvé des baleines : son huile a remplacé la leur.", "It saved whales: its oil replaced theirs.", "くじらの油のかわりになり、くじらを救った。"),
    l("boite_aux_lettres", "La distribution gratuite à la campagne commence en 1896.", "Free rural delivery began in 1896.", "いなかへの無料配達は1896年に始まった。"),
    l("girouette", "Le coq regarde d'où vient le temps.", "The rooster looks where the weather comes from.", "おんどりは風の来るほうを見る。"),
    l("abreuvoir", "Le cheval d'abord, le cavalier ensuite.", "The horse first, then the rider.", "まず馬、人はそのあと。"),
    l("pompe_a_eau", "Amorcez-la d'un peu d'eau : elle vous en rendra.", "Prime it with a little water: it will give it back.", "よび水を少し。何倍にもして返してくれる。"),
    l("epouvantail", "Les corbeaux ne sont pas dupes longtemps.", "Crows are not fooled for long.", "カラスはすぐに見ぬく。"),
    l("roue_de_chariot", "Le charron cercle le bois d'un fer rouge ; en refroidissant, il serre tout.", "The wheelwright rims the wood with red-hot iron; cooling, it tightens everything.", "赤く焼いた鉄の輪をはめると、冷えて木をしめる。"),
    l("cloture_de_ranch", "Trois barres, et l'horizon.", "Three rails, and the horizon.", "横木が三本と、地平線。"),
    l("barbele", "Joseph Glidden le brevète en 1874. La prairie ouverte s'arrête là.", "Joseph Glidden patented it in 1874. The open range ended there.", "1874年にグリデンが特許をとり、ひらけた草原は終わった。"),
    l("chrome", "Plus brillant que l'argent, et il ne ternit pas.", "Brighter than silver, and it does not tarnish.", "銀より光り、くもらない。"),
    l("fonte_ouvragee", "Des façades entières coulées en usine, boulonnées sur place.", "Whole fronts cast in a foundry and bolted on site.", "工場で作った鉄の正面を、その場で組み立てる。"),
    l("frise_art_deco", "Éclairs, gerbes, soleils : la ville se prend pour une machine heureuse.", "Bolts, sheaves, suns: the city thinks it is a happy machine.", "いなずま、たば、太陽。町は楽しい機械のつもり。"),
    l("bitume", "Les routes d'avant collaient aux roues quand il pleuvait.", "Before it, roads stuck to your wheels when it rained.", "これがないころ、雨の道は車輪にくっついた。"),
    l("enseigne_doree", "Broadway, « la grande voie blanche » : tant d'ampoules qu'on y lit la nuit.", "Broadway, the “Great White Way”: so many bulbs you can read at night.", "ブロードウェイは電球だらけで、夜でも字が読める。"),
    l("grille_de_fonte", "Les balcons de dentelle du quartier créole.", "The lace balconies of the Creole quarter.", "クレオールの町の、レースのようなバルコニー。"),
    l("vitrail_dore", "Tiffany colore le verre dans la masse, pas en surface.", "Tiffany colored the glass itself, not its surface.", "ティファニーは表面でなく、ガラスそのものに色をつけた。"),
    l("reverbere", "L'allumeur passait à la tombée du jour, une échelle sur l'épaule.", "The lamplighter came at dusk, a ladder on his shoulder.", "夕ぐれに点灯夫がはしごをかついで来た。"),
    l("ascenseur", "En 1853, à New York, Elisha Otis fit couper la corde de son ascenseur sous les yeux de la foule. Le frein tint bon, et les villes montèrent.", "In New York in 1853, Elisha Otis had the rope of his lift cut before a crowd. The brake held, and cities grew upward.", "1853年、オーティスは人々の前でエレベーターのつなを切らせた。ブレーキが止め、街は高くなった。"),
    l("empreinte", "Un pied de quarante centimètres. En 1958, un journal de Californie en fit un nom : Bigfoot.", "A foot sixteen inches long. In 1958 a California newspaper turned it into a name: Bigfoot.", "40センチの足あと。1958年、カリフォルニアの新聞がビッグフットと名づけた。"),
    l("plafonnier", "Un soleil de laiton au plafond des halls.", "A brass sun on the ceiling of lobbies.", "ホールの天じょうの、しんちゅうの太陽。"),
    l("bouche_d_incendie", "L'été, les enfants la préfèrent aux pompiers.", "In summer, children like it better than firemen do.", "夏は消防士より子どもに人気。"),
    l("poste_pecheur", "Le homard entre, et ne trouve plus la porte.", "The lobster walks in and cannot find the door.", "ロブスターは入ったら、出口がわからない。"),
    l("poste_musicien", "Le ragtime, puis le jazz : La Nouvelle-Orléans joue tard.", "Ragtime, then jazz: New Orleans plays late.", "ラグタイム、そしてジャズ。ニューオーリンズの夜は長い。"),
    l("poste_cheminot", "10 mai 1869 : à Promontory, deux rails venus de deux océans se touchent.", "May 10, 1869: at Promontory, rails from two oceans meet.", "1869年5月10日、二つの海から来た線路がつながった。"),
    // ---------------------------------------------------------------- les machines
    l("presse_a_pommes", "Les pommes tombées font le meilleur cidre.", "Windfall apples make the best cider.", "落ちたリンゴが一番よいシードルになる。"),
    l("evaporateur", "La cabane à sucre fume jour et nuit, en mars.", "The sugar shack smokes day and night in March.", "三月、さとう小屋は昼も夜もけむりを上げる。"),
    l("moulin_a_mais", "Pas trop fin : il faut que ça croque.", "Not too fine: it should have some crunch.", "ひきすぎないこと。歯ごたえが大事。"),
    l("fumoir", "Feu bas, longtemps. On ne soulève pas le couvercle.", "Low fire, long time. Do not lift the lid.", "弱い火で長く。ふたは開けない。"),
    l("friteuse", "L'huile chante quand elle est prête.", "The oil sings when it is ready.", "用意ができると油が歌う。"),
    l("sechoir", "Du vent, du soleil, du sel : la viande passe l'hiver.", "Wind, sun, salt: the meat will last the winter.", "風と日と塩で、肉は冬をこす。"),
    l("machine_a_coudre", "Elias Howe la brevète en 1846, Singer la vend à crédit.", "Elias Howe patented it in 1846; Singer sold it on credit.", "1846年ハウが特許をとり、シンガーが月ばらいで売った。"),
    l("derrick", "Il tape la roche du matin au soir, puis la terre répond.", "It pounds rock from morning to night, then the earth answers.", "朝から晩まで岩を打つと、大地がこたえる。"),
    // ---------------------------------------------------------------- les outils et les vehicules
    l("dollar", "Un dollar d'argent pèse près de vingt-sept grammes. « Dollar » vient de « thaler ».", "A silver dollar weighs close to twenty-seven grams. “Dollar” comes from “thaler”.", "銀貨は約二十七グラム。ドルの名はターラーから。"),
    l("sel", "On s'est battu, marié et salé pour lui.", "People have fought and married for it.", "人は塩のためにたたかい、結こんもした。"),
    l("lasso", "Les vaqueros du Mexique l'ont appris aux cow-boys. « La reata » a donné « lariat ».", "The vaqueros of Mexico taught it to the cowboys. “La reata” became “lariat”.", "メキシコのバケーロがカウボーイに教えた。"),
    l("batee", "De l'eau, un poignet souple : l'or est lourd, il reste.", "Water and a loose wrist: gold is heavy, it stays.", "水としなやかな手首。金は重いから残る。"),
    l("hache_de_bucheron", "Deux tranchants : un pour le bois, un pour les nœuds.", "Two edges: one for wood, one for knots.", "刃は二つ。一つは木に、一つはふしに。"),
    l("tomahawk", "Un mot powhatan. Un outil de tous les jours, avant d'être une arme.", "A Powhatan word. An everyday tool before it was a weapon.", "ポウハタンの言葉。武器である前に、毎日の道具。"),
    l("couteau_de_chasse", "Une lame, et l'on peut passer l'hiver.", "One blade, and you can get through winter.", "刃が一本あれば、冬をこせる。"),
    l("harpon", "Lewis Temple, forgeron noir de New Bedford, invente en 1848 la pointe qui pivote.", "Lewis Temple, a Black smith of New Bedford, invented the toggling tip in 1848.", "1848年、ニューベッドフォードの黒人の鍛冶屋テンプルが回る先たんを作った。"),
    l("batte", "Du hickory, puis du frêne. Celle de Babe Ruth pesait plus d'un kilo.", "Hickory, then ash. Babe Ruth's weighed over two pounds.", "はじめはヒッコリー、のちにトネリコ。ベーブ・ルースのは一キロ以上。"),
    l("sac_de_couchage", "Une toile, une couverture, des étoiles.", "A canvas, a blanket, some stars.", "帆布と毛布と星空。"),
    l("toile_ciree", "Du coton, de l'huile, trois couches, une semaine de patience.", "Cotton, oil, three coats, a week of patience.", "綿に油を三度ぬり、一週間待つ。"),
    l("ecorce_de_bouleau", "On la prend en début d'été, sans tuer l'arbre.", "It is taken in early summer, without killing the tree.", "夏のはじめに、木を殺さずにとる。"),
    l("canoe_d_ecorce", "Assez léger pour un seul dos, assez solide pour les Grands Lacs. Bouleau, cèdre, racines, résine.", "Light enough for one back, strong enough for the Great Lakes. Birch, cedar, roots, resin.", "一人でかつげて、大きな湖もわたれる。カバの皮、スギ、根、やに。"),
    l("chariot_bache", "Trois mille kilomètres, cinq mois. La plupart marchaient à côté.", "Two thousand miles, five months. Most people walked beside it.", "三千キロを五か月。たいていの人は横を歩いた。"),
    l("ticket_de_bateau", "Le Clermont de Fulton remonte l'Hudson en 1807, contre le courant et les moqueries.", "Fulton's Clermont went up the Hudson in 1807, against the current and the jokes.", "1807年、フルトンの船が流れと笑い声にさからってハドソン川をのぼった。"),
    l("chapeau_a_large_bord", "John B. Stetson le vend dès 1865 : parapluie, éventail, seau.", "John B. Stetson sold it from 1865: umbrella, fan and bucket.", "1865年からステットソンが売った。かさにも、うちわにも、おけにもなる。"),
    l("manteau_de_bison", "Le poil dedans ou dehors, selon le froid.", "Hair in or hair out, depending on the cold.", "毛は内にも外にも。寒さしだい。"),
    l("salopette", "Une poche pour la règle, une pour les clous, une pour les biscuits.", "One pocket for the ruler, one for nails, one for biscuits.", "ものさしと、くぎと、ビスケットのポケット。"),
    l("santiags", "Le talon tient l'étrier, la pointe le trouve.", "The heel holds the stirrup, the toe finds it.", "かかとであぶみをおさえ、つま先でさがす。"),
    l("impermeable", "Le ciré jaune des marins du Maine.", "The yellow slicker of Maine's sailors.", "メインの船乗りの黄色いかっぱ。"),
    l("pelage", "On n'en prend que ce qu'il faut pour l'hiver.", "Take only what winter asks for.", "冬に要る分だけとる。"),
    l("cuir_de_bison", "En 1800, des dizaines de millions de bisons. En 1889, moins de mille.", "In 1800, tens of millions of bison. In 1889, under a thousand.", "1800年には何千万頭。1889年には千頭もいなかった。"),
    l("sonnette_de_crotale", "Il prévient avant de mordre. C'est plus poli que beaucoup de monde.", "It warns before it bites. That is more polite than most people.", "かむ前に知らせる。たいていの人よりれいぎ正しい。"),
    l("petrole", "La lampe d'abord, la route ensuite.", "First the lamp, then the road.", "まずランプに、それから道に。"),
    l("plan_du_telegraphe", "En 1854, Perry offrit au Japon un vrai télégraphe et un petit train. On fit courir l'un et chevaucher l'autre.", "In 1854, Perry gave Japan a real telegraph and a small train. One was set running, the other was ridden.", "1854年、ペリーは日本に電信機と小さな汽車をおくった。"),
    l("carnet_de_route", "Celui-ci.", "This one.", "これのこと。"),
    // ---------------------------------------------------------------- les jeux et les fetes
    l("balle_de_baseball", "Cent huit points de couture rouge.", "One hundred and eight red stitches.", "赤いぬい目が百八つ。"),
    l("base_de_baseball", "Trois mille kilomètres de poussière entre la première et le marbre, certains jours.", "Some days it is two thousand miles of dust from first to home.", "一塁から本塁まで、果てしなく遠い日もある。"),
    l("baseball", "Horace Wilson l'apprend à ses élèves de Tokyo en 1872. Depuis, c'est le même jeu des deux côtés.", "Horace Wilson taught it to his Tokyo students in 1872. Since then it has been the same game on both sides.", "1872年、ホーレス・ウィルソンが東京の生徒に教えた。今はどちらの国でも同じ遊び。"),
    l("banjo", "Venu d'Afrique dans la mémoire des gens réduits en esclavage : une calebasse, une peau, des cordes.", "It came from Africa in the memory of enslaved people: a gourd, a skin, strings.", "奴隷にされた人びとの記おくとともにアフリカから来た。ひょうたんと皮と弦。"),
    l("collier_de_perles", "Violet pour la justice, vert pour la foi, or pour le pouvoir : les couleurs du Mardi gras depuis 1872.", "Purple for justice, green for faith, gold for power: Mardi Gras colors since 1872.", "むらさきは正義、緑は信仰、金は力。1872年からのマルディグラの色。"),
    l("fer_a_lancer", "Presque compte. C'est le seul jeu où c'est vrai.", "Close counts. It is the only game where that is true.", "おしいでも点になる、ただひとつの遊び。"),
    l("coupe", "La plus grosse courge du comté, gravée pour toujours.", "The biggest squash in the county, engraved forever.", "郡で一番大きなカボチャ、永遠にきざまれる。"),
    l("festin", "En 1863, Lincoln en fait un jour national, à la demande de Sarah Josepha Hale.", "In 1863, Lincoln made it a national day, at Sarah Josepha Hale's request.", "1863年、ヘイルの願いでリンカーンが国の祝日にした。"),
    // ---------------------------------------------------------------- la cuisine
    l("pain", "Le pain de froment fut longtemps celui du dimanche ; le maïs faisait la semaine.", "Wheat bread was long for Sundays; corn made the week.", "小麦のパンは日曜だけ。ふだんはトウモロコシ。"),
    l("soupe_des_trois_soeurs", "Maïs, haricot, courge : ils poussent ensemble et nourrissent mieux ensemble.", "Corn, beans, squash: they grow together and feed you better together.", "トウモロコシ、豆、カボチャ。いっしょに育ち、いっしょだとよく養う。"),
    l("pain_de_mais", "Avec ou sans sucre : ne posez pas la question à table.", "With or without sugar: do not raise it at the table.", "さとうを入れるか入れないか。食卓で聞いてはいけない。"),
    l("boeuf_grille", "Le bœuf longhorn a fait mille kilomètres à pied avant d'arriver au gril.", "The longhorn walked six hundred miles before reaching the grill.", "ロングホーンは千キロ歩いてからあみに乗った。"),
    l("porc_grille", "Rien ne se perd, sauf le cri, disait Chicago.", "Everything is used but the squeal, Chicago used to say.", "すてるのは鳴き声だけ、とシカゴでは言った。"),
    l("dinde_rotie", "Benjamin Franklin la trouvait plus respectable que l'aigle.", "Benjamin Franklin thought it more respectable than the eagle.", "フランクリンはワシより立派な鳥だと言った。"),
    l("bison_grille", "Plus maigre que le bœuf, un peu plus doux.", "Leaner than beef, a little sweeter.", "牛より脂が少なく、少し甘い。"),
    l("graisse_de_bison", "Viande séchée, graisse, baies. Un mot cri. Une poche tient des années.", "Dried meat, fat, berries. A Cree word. One pouch lasts for years.", "ほし肉と脂と木の実。クリーの言葉。一袋が何年ももつ。"),
    l("gumbo", "Une cuillère d'Afrique, une de France, une des Choctaws : tout Louisiane dans un bol.", "A spoon of Africa, one of France, one from the Choctaw: all Louisiana in a bowl.", "アフリカとフランスとチョクトー。ルイジアナが一つのどんぶりに。"),
    l("crepes_au_sirop", "Empilez. Versez. Recommencez.", "Stack. Pour. Repeat.", "つんで、かけて、もう一度。"),
    l("gibier_grille", "Le gibier se respecte : on mange tout.", "Game deserves respect: eat all of it.", "えものは大切に。ぜんぶ食べる。"),
    l("alligator_grille", "Entre le poulet et le poisson, avec plus de dents.", "Between chicken and fish, with more teeth.", "とりと魚の間の味。歯は多い。"),
    l("homard_cuit", "On en donnait aux prisonniers, tant il y en avait sur les plages.", "It used to be fed to prisoners, there was so much on the beaches.", "浜にあふれて、囚人の食事だったころもある。"),
    l("crabe_cuit", "Un maillet, du papier sur la table, tout l'après-midi.", "A mallet, paper on the table, all afternoon.", "木づちと紙をしいた机で、午後いっぱい。"),
    l("poisson_chat", "Moustaches, vase et patience.", "Whiskers, mud and patience.", "ひげと、どろと、しんぼう。"),
    l("achigan", "Il saute, il tire, il se décroche : on en reparle tout l'hiver.", "It jumps, pulls, shakes loose: you talk about it all winter.", "はねて、ひいて、にげる。冬じゅう話のたね。"),
    l("semoule_de_mais", "Le gruau du matin, dans tout le Sud.", "The morning grits of all the South.", "南部の朝のグリッツになる。"),
    l("farine_de_froment", "Minneapolis en moulait pour tout le pays.", "Minneapolis milled it for the whole country.", "ミネアポリスが国じゅうの分をひいた。"),
    l("huile_de_tournesol", "Le tournesol rend le soleil en bouteille.", "The sunflower gives the sun back in a bottle.", "ヒマワリが太陽をびんにつめて返す。"),
    l("fromage", "Du lait, de la présure, une cave.", "Milk, rennet, a cellar.", "牛乳とレンネットと穴ぐら。"),
    l("palourdes", "À marée basse, deux trous dans le sable : creusez vite.", "At low tide, two holes in the sand: dig fast.", "引きしおの砂に穴が二つ。急いでほる。"),
    l("cidre", "La boisson des fermes, petits et grands, quand l'eau était douteuse.", "The farm's drink, young and old, when water could not be trusted.", "水があぶないころ、農家ではみんなこれを飲んだ。"),
    l("saucisse_fumee", "Allemands et Tchèques du Texas l'ont accrochée au-dessus du chêne.", "Germans and Czechs of Texas hung it over oak smoke.", "テキサスのドイツ人とチェコ人がナラのけむりでいぶした。"),
    l("viande_sechee", "« Jerky » vient de « ch'arki », un mot quechua.", "“Jerky” comes from “ch'arki”, a Quechua word.", "ジャーキーはケチュアの言葉チャルキから。"),
    l("saumon_fume", "L'aulne, le vent, la rivière en bas.", "Alder, wind, the river below.", "ハンノキと風と、下を流れる川。"),
    l("poitrine_fumee", "Douze heures. Si quelqu'un la dit prête avant, il ment.", "Twelve hours. Anyone who says sooner is lying.", "十二時間。早くできたと言う人はうそつき。"),
    l("travers_de_porc", "Secs à Memphis, en sauce à Kansas City. Ne choisissez pas devant témoins.", "Dry in Memphis, sauced in Kansas City. Do not choose in front of witnesses.", "メンフィスはからいこな、カンザスシティはソース。人前でえらばないこと。"),
    l("poulet_frit", "La friture d'Écosse et les épices d'Afrique se sont rencontrées dans le Sud.", "Scottish frying met African seasoning in the South.", "スコットランドのあげ方とアフリカの香しんりょうが南部で出会った。"),
    l("poisson_frit", "Le vendredi, au bord de la rivière, pour tout le monde.", "Fridays by the river, for everybody.", "金曜の川べりで、みんなのために。"),
    l("frites_de_patate_douce", "Elles ramollissent vite : c'est une excuse pour se dépêcher.", "They go soft fast: a good excuse to hurry.", "すぐやわらかくなる。急いで食べる言いわけ。"),
    l("beignets", "À La Nouvelle-Orléans, n'inspirez pas en croquant : le sucre vole.", "In New Orleans, do not breathe in as you bite: the sugar flies.", "ニューオーリンズでは、かむ時に息をすわないこと。さとうが飛ぶ。"),
    l("chaudree_de_palourdes", "Crème à Boston, tomate à New York. En 1939, un élu du Maine voulut interdire la seconde.", "Cream in Boston, tomato in New York. In 1939 a Maine lawmaker tried to ban the second.", "ボストンはクリーム、ニューヨークはトマト。1939年メインの議員が後者を禁じようとした。"),
    l("homard_au_beurre", "Du beurre, et le silence.", "Butter, and silence.", "バターと、ちんもく。"),
    l("tarte_aux_pommes", "Ni les pommes, ni la tarte ne sont d'ici. C'est pour cela qu'elle l'est.", "Neither the apples nor the pie came from here. That is why it belongs.", "リンゴもパイもよそから来た。だからこそ、この国のもの。"),
    l("tarte_a_la_courge", "La cannelle, la muscade, la famille.", "Cinnamon, nutmeg, family.", "シナモンとナツメグと家族。"),
    l("sauce_aux_canneberges", "Écoutez-les éclater dans la casserole.", "Listen to them pop in the pot.", "なべの中ではじける音を聞く。"),
    l("biscuits_en_sauce", "Le biscuit d'ici est un petit pain. La sauce, c'est ce qui reste de la saucisse.", "A biscuit here is a small bread. The gravy is what the sausage left behind.", "ここのビスケットは小さなパン。ソースはソーセージののこり。"),
    l("haricots_aux_yeux_noirs", "Au nouvel an, ils portent chance.", "On New Year's Day, they bring luck.", "元日に食べると運がよくなる。"),
    l("jambalaya", "Une paella qui a pris le bateau et changé de musique.", "A paella that took the boat and changed its music.", "船に乗って音楽をかえたパエリア。"),
    l("chili", "Les « Chili Queens » de San Antonio le servaient le soir sur la place, dès les années 1880.", "San Antonio's “Chili Queens” served it on the plaza at night from the 1880s.", "1880年代、サンアントニオの「チリの女王」たちが夜の広場で売った。"),
    l("haricots_de_cow_boy", "Trois repas par jour, pendant trois mois.", "Three meals a day, for three months.", "一日三食、三か月つづく。"),
    l("galette_de_mais", "L'eau de cendre libère ce que le maïs garde : les Mésoaméricains le savaient depuis des millénaires.", "Ash water frees what corn holds back: Mesoamericans have known it for millennia.", "灰の水がトウモロコシの力を引き出す。メソアメリカの古い知えだ。"),
    l("tamales", "On les fait à plusieurs, sinon on n'en finit pas.", "You make them together, or you never finish.", "大ぜいで作る。そうしないと終わらない。"),
    l("ragout_de_piment_vert", "En septembre, tout le Nouveau-Mexique sent le piment grillé.", "In September, all New Mexico smells of roasting chili.", "九月、ニューメキシコじゅうが焼きとうがらしのにおい。"),
    l("saumon_sur_planche", "Le cèdre trempé fume et ne brûle pas.", "Soaked cedar smokes and does not burn.", "ぬらしたスギ板はけむるが、燃えない。"),
    l("hamburger", "Vingt villes jurent l'avoir inventé.", "Twenty towns swear they invented it.", "二十の町が、うちが元祖だと言う。"),
    l("hot_dog", "Nathan Handwerker ouvre à Coney Island en 1916 : cinq cents la saucisse.", "Nathan Handwerker opened at Coney Island in 1916: five cents a hot dog.", "1916年、ネイサンがコニーアイランドで一本五セントで売りはじめた。"),
    l("bagel", "Poché, puis cuit. Les boulangers juifs de New York avaient leur propre syndicat.", "Boiled, then baked. New York's Jewish bagel bakers had their own union.", "ゆでてから焼く。ニューヨークのユダヤ人の職人には組合もあった。"),
    l("pizza", "Lombardi, 1905, Spring Street : la première du pays, dit-on.", "Lombardi's, 1905, Spring Street: the country's first, they say.", "1905年、スプリング通りのロンバルディが最初だという。"),
    l("pain_au_levain", "Les chercheurs d'or dormaient contre leur levain pour qu'il ne gèle pas.", "Gold seekers slept with their starter so it would not freeze.", "金ほりはパンだねがこおらないよう、だいてねた。"),
    l("salade_d_agrumes", "Deux orangers du Brésil, plantés à Riverside en 1873, ont fait les vergers de Californie.", "Two orange trees from Brazil, planted at Riverside in 1873, made California's groves.", "1873年リバーサイドに植えた二本の木が、カリフォルニアの果じゅ園になった。"),
    l("milk_shake", "Deux pailles, un seul verre.", "Two straws, one glass.", "ストロー二本に、グラス一つ。"),
    l("soda", "Inventé par des pharmaciens, servi au comptoir.", "Invented by pharmacists, served at the counter.", "薬ざいしが作り、カウンターで出した。"),
    l("pomme_d_amour", "William Kolb, confiseur à Newark, en trempe une pour Noël 1908.", "William Kolb, a Newark candy maker, dipped one for Christmas 1908.", "1908年のクリスマスに、ニューアークのコルブが作った。"),
    l("bonbons", "À Halloween, deux par porte. Trois si le costume est bon.", "On Halloween, two per door. Three if the costume is good.", "ハロウィンには一けんで二つ。仮装がよければ三つ。"),
    // ---------------------------------------------------------------- les betes
    l("vache_longhorn", "Deux mètres d'une corne à l'autre. Elle se débrouille seule.", "Two meters from horn to horn. It looks after itself.", "角の先から先まで二メートル。一頭でも生きていける。"),
    l("cochon", "Les premiers sont venus avec les Espagnols. Certains ont pris le bois.", "The first came with the Spanish. Some took to the woods.", "はじめはスペイン人と来た。森ににげたものもいる。"),
    l("mouton", "Les churros des Diné donnent la laine des plus belles couvertures.", "Navajo-Churro sheep give the wool of the finest blankets.", "ナバホ・チュロの毛は、もっとも美しい毛布になる。"),
    l("poule", "Un œuf par jour, ou presque, et beaucoup de discussion.", "An egg a day, almost, and much discussion.", "一日一個ほどの卵と、たくさんのおしゃべり。"),
    l("dindon", "Né ici, parti en Espagne, revenu avec les colons.", "Born here, gone to Spain, back with the settlers.", "ここで生まれ、スペインへ行き、開たく者ともどった。"),
    l("bison", "Une tonne, et cinquante-cinq kilomètres à l'heure. Laissez-lui le passage.", "A ton, and thirty-five miles an hour. Give it the right of way.", "一トンで時速五十五キロ。道をゆずること。"),
    l("antilope_pronghorn", "La plus rapide du continent. Elle courait contre un guépard disparu.", "The fastest on the continent. It used to outrun a cheetah now extinct.", "大陸で一番速い。昔いたチーターからにげていた。"),
    l("chien_de_prairie", "Il a des mots : un pour le coyote, un pour l'aigle, un pour vous.", "It has words: one for coyote, one for eagle, one for you.", "コヨーテ、ワシ、人。それぞれちがう声で知らせる。"),
    l("coyote", "On l'a chassé partout ; il habite maintenant toutes les villes.", "Hunted everywhere; now it lives in every city.", "どこでも追われたが、今はどの町にもいる。"),
    l("cerf_de_virginie", "La queue blanche levée : « je t'ai vu ».", "The white tail goes up: “I saw you”.", "白いしっぽが立ったら「見えたぞ」。"),
    l("ours_noir", "Il aime vos restes plus que vous. Fermez les tonneaux.", "It likes your leftovers more than you. Close the barrels.", "人より食べのこしが好き。たるはしめること。"),
    l("raton_laveur", "Il ouvre les portes, les coffres et les loquets.", "It opens doors, chests and latches.", "戸も箱もかけがねも開ける。"),
    l("opossum", "Le seul marsupial du pays. Il fait le mort, sans le décider.", "The country's only marsupial. It plays dead, without choosing to.", "この国でただ一つの有袋類。思わず死んだふりをする。"),
    l("moufette", "Elle tape du pied avant. Écoutez-la.", "It stamps its feet first. Listen to it.", "まず足をふみ鳴らす。聞いたほうがいい。"),
    l("dindon_sauvage", "Il vole, et dort dans les arbres.", "It can fly, and sleeps in trees.", "飛べるし、木の上でねむる。"),
    l("grizzly", "Parlez en marchant. Ne courez jamais.", "Talk as you walk. Never run.", "話しながら歩く。決して走らない。"),
    l("wapiti", "En septembre, il chante comme une flûte rouillée.", "In September, it sings like a rusty flute.", "九月、さびた笛のように鳴く。"),
    l("orignal", "Il plonge à six mètres pour une salade d'étang.", "It dives twenty feet for pond salad.", "池の草を食べに六メートルもぐる。"),
    l("mouflon", "Deux béliers, un choc, et l'écho qui met du temps.", "Two rams, one crash, and an echo that takes its time.", "おす二頭のぶつかる音が、おくれてひびく。"),
    l("puma", "Cougar, panthère, lion des montagnes : le même, que vous n'avez pas vu.", "Cougar, panther, mountain lion: all the same one you did not see.", "クーガー、パンサー、山のライオン。みな同じ、見えないやつ。"),
    l("pygargue", "Presque disparu en 1963, à cause d'un poison. Revenu depuis.", "Nearly gone in 1963, because of a poison. It came back.", "1963年、毒でほとんど消えた。そして帰ってきた。"),
    l("condor", "Vingt-sept oiseaux au monde en 1987. Plus de cinq cents aujourd'hui.", "Twenty-seven birds in the world in 1987. Over five hundred today.", "1987年には世界に二十七羽。今は五百羽以上。"),
    l("crotale", "Reculez de deux pas : l'affaire est close.", "Take two steps back: the matter is closed.", "二歩下がれば、それで終わり。"),
    l("tatou", "Surpris, il saute droit en l'air. Toujours quatre petits, identiques.", "Startled, it jumps straight up. Always four young, identical.", "おどろくと真上にはねる。子はいつも四つ子。"),
    l("geocoucou", "Il court à trente à l'heure et mange des serpents.", "It runs at twenty miles an hour and eats snakes.", "時速三十キロで走り、ヘビを食べる。"),
    l("tortue_du_desert", "Elle boit une fois par an. Ne la portez pas : elle perdrait son eau.", "It drinks once a year. Do not pick it up: it would lose its water.", "水を飲むのは年に一度。持ち上げると水をなくす。"),
    l("castor", "Il entend une fuite et ne dort plus.", "It hears a leak and cannot sleep.", "水もれの音を聞くと、ねむれない。"),
    l("alligator", "Le museau rond : alligator. Pointu : crocodile. Comptez de loin.", "Round snout: alligator. Pointed: crocodile. Check from far away.", "口先が丸いとアリゲーター、とがるとクロコダイル。遠くから見分ける。"),
    l("tortue_happeuse", "Sa langue imite un ver. Gardez vos doigts.", "Its tongue looks like a worm. Keep your fingers.", "舌がミミズに見える。指に気をつけて。"),
    l("poisson_chat_vivant", "Il goûte avec toute sa peau.", "It tastes with its whole skin.", "体じゅうの皮で味がわかる。"),
    l("achigan_vivant", "Le père garde le nid et charge tout ce qui passe.", "The father guards the nest and charges whatever passes.", "父が巣を守り、近づくものに向かう。"),
    l("saumon_des_lacs", "Il retrouve à l'odeur le ruisseau où il est né.", "It finds by smell the stream where it was born.", "生まれた川をにおいで見つける。"),
    l("homard", "Bleu-vert vivant, rouge cuit.", "Blue-green alive, red when cooked.", "生きている時は青緑、ゆでると赤。"),
    l("crabe_bleu", "« Le beau nageur savoureux » : c'est ce que dit son nom latin.", "“The tasty beautiful swimmer”: that is what its Latin name says.", "学名の意味は「おいしい、美しい泳ぎ手」。"),
    l("loutre_de_mer", "Elles se tiennent la patte pour ne pas dériver en dormant.", "They hold paws so as not to drift apart asleep.", "流されないよう、手をつないでねむる。"),
    l("lamantin", "Les marins l'ont pris pour une sirène. Il y avait longtemps qu'ils étaient partis.", "Sailors took it for a mermaid. They had been gone a long time.", "船乗りは人魚だと思った。長い旅だった。"),
    l("baleine", "Son chant change chaque année, et toutes l'apprennent.", "Its song changes every year, and they all learn it.", "歌は毎年かわり、みんながおぼえる。"),
    l("otarie", "Des oreilles et des nageoires qui marchent. Le phoque n'a ni l'un ni l'autre.", "Ears, and flippers that walk. Seals have neither.", "耳があり、ひれで歩く。アザラシとはちがう。"),
    l("luciole", "Dans les Montagnes Fumantes, en juin, elles s'allument toutes ensemble.", "In the Smoky Mountains, in June, they all light up together.", "六月のスモーキー山脈では、いっせいに光る。"),
    l("monarque", "Aucun ne fait l'aller-retour : ce sont les arrière-petits-enfants qui reviennent.", "None makes the round trip: the great-grandchildren come back.", "往復する者はいない。帰るのはひ孫たち。"),
    l("colibri", "Cinquante battements par seconde, et la mémoire de chaque fleur.", "Fifty beats a second, and it remembers every flower.", "一秒に五十回はばたき、花をみなおぼえている。"),
    l("epouvantail_bete", "Celui du champ ne marche pas. Celui-là, si.", "The one in the field does not walk. This one does.", "畑のは歩かない。これは歩く。"),
    l("hors_la_loi_fantome", "Les vrais hors-la-loi manquaient souvent leur coup, et leurs trains.", "Real outlaws often missed, shots and trains alike.", "本物のならず者は、弾も列車もよく外した。"),
    l("feu_des_marais", "Le gaz des marais qui s'allume, disent les uns. Les autres ne disent rien, et rentrent.", "Swamp gas catching fire, some say. Others say nothing and go home.", "沼のガスが燃えるのだという人もいる。だまって帰る人もいる。"),
    l("mineur_fantome", "Les mineurs venus de Cornouailles laissaient un bout de leur pâté aux « Tommyknockers ».", "Cornish miners left a bit of their pasty for the “Tommyknockers”.", "コーンウォールの鉱夫は「ノッカー」にパイを少し残した。"),
    l("habitant", "Demandez-lui son métier. Il a le temps.", "Ask about their trade. They have time.", "仕事を聞いてみよう。時間はある。"),
    // ---------------------------------------------------------------- les contrees
    l("cote_du_maine", "Cinq mille kilomètres de rochers, si l'on suit chaque baie.", "Over three thousand miles of rock, if you follow every bay.", "入り江を全部たどれば五千キロの岩の海岸。"),
    l("nouvelle_angleterre", "L'automne y fait venir des gens pour regarder des feuilles.", "In fall, people come here to look at leaves.", "秋、葉を見るために人が来る。"),
    l("cap_de_sable", "Un bras de sable laissé par un glacier ; la mer le reprend.", "An arm of sand left by a glacier; the sea is taking it back.", "氷河が残した砂のうで。海が少しずつとり返す。"),
    l("marais_sales", "Deux fois par jour, la mer vient et repart.", "Twice a day, the sea comes and goes.", "日に二度、海が来ては帰る。"),
    l("pinede", "Une forêt claire que le feu tient propre.", "An open forest that fire keeps clean.", "火がきれいにする、明るい森。"),
    l("montagnes_blanches", "Le mont Washington a tenu le record du vent : 372 kilomètres à l'heure, en 1934.", "Mount Washington held the wind record: 231 miles an hour, in 1934.", "1934年、ワシントン山で時速372キロの風が吹いた。"),
    l("montagnes_fumantes", "Cette brume bleue, ce sont les arbres qui respirent.", "That blue haze is the trees breathing.", "青いかすみは、木々の息。"),
    l("vallee_aux_cornouillers", "Blanche au printemps, rouge en automne.", "White in spring, red in fall.", "春は白、秋は赤。"),
    l("bois_du_nord", "L'hiver y dure jusqu'à ce qu'on l'oublie.", "Winter lasts there until you stop counting.", "数えるのをやめるまで冬がつづく。"),
    l("lacs_a_manoomin", "Un lac pour chaque jour de ta vie, disent les pêcheurs.", "A lake for every day of your life, fishermen say.", "人生の日数だけ湖がある、とつり人は言う。"),
    l("grand_lac", "Il contient un dixième de l'eau douce du monde. On n'en voit pas l'autre bord.", "It holds a tenth of the world's fresh water. You cannot see the far shore.", "世界の真水の十分の一。むこう岸は見えない。"),
    l("chenes_et_hickorys", "Le toit vert de tout l'est du pays.", "The green roof of the whole East.", "東部ぜんたいの緑の屋根。"),
    l("savane_a_chenes", "Des chênes assez loin l'un de l'autre pour qu'on voie venir.", "Oaks far enough apart to see who is coming.", "だれが来るか見えるほど、木と木がはなれている。"),
    l("bayou", "Un mot choctaw, « bayuk » : l'eau qui ne sait pas où elle va.", "A Choctaw word, “bayuk”: water that has not decided where to go.", "チョクトーの言葉バユク。行き先を決めていない水。"),
    l("everglades", "Une rivière d'herbe, large de cent kilomètres, profonde d'un genou.", "A river of grass, sixty miles wide and knee-deep.", "はば百キロ、ひざまでの深さの草の川。"),
    l("mangrove_de_floride", "Des arbres sur des échasses, et des poissons dans leurs pieds.", "Trees on stilts, with fish among their feet.", "竹馬に乗った木。足もとに魚。"),
    l("cote_du_golfe", "De l'eau tiède, des pélicans, des ouragans.", "Warm water, pelicans, hurricanes.", "ぬるい水と、ペリカンと、ハリケーン。"),
    l("herbes_hautes", "Le feu et les bisons la gardaient ouverte. La charrue a pris presque tout.", "Fire and bison kept it open. The plow took nearly all of it.", "火とバイソンが守った草原。すきがほとんどをうばった。"),
    l("herbes_courtes", "Rien n'arrête le vent, sauf une clôture, et encore.", "Nothing stops the wind but a fence, and barely.", "風を止めるのは柵だけ。それもあやしい。"),
    l("dunes_herbeuses", "Du sable qui dort sous l'herbe. Ne le réveillez pas.", "Sand asleep under grass. Do not wake it.", "草の下でねむる砂。起こさないで。"),
    l("badlands", "Les Lakotas disent « mako sica » : mauvaise terre. Les fossiles s'y plaisent.", "The Lakota say “mako sica”: bad land. Fossils like it there.", "ラコタの言葉でマコシカ、悪い土地。化石には良い土地。"),
    l("collines_aux_sapins_noirs", "De loin, les pins paraissent noirs.", "From afar, the pines look black.", "遠くから見ると松が黒い。"),
    l("plateau_texan", "Des fleurs bleues en avril, des sources toute l'année.", "Blue flowers in April, springs all year.", "四月は青い花、泉は一年じゅう。"),
    l("foret_de_trembles", "En septembre, la montagne est d'or pendant dix jours.", "In September, the mountain is gold for ten days.", "九月の十日間、山は金色。"),
    l("foret_de_pins_tordus", "Leurs cônes attendent l'incendie pour s'ouvrir.", "Their cones wait for fire to open.", "まつぼっくりは火事を待ってひらく。"),
    l("prairie_alpine", "L'été y tient en six semaines, et n'en perd pas une.", "Summer lasts six weeks there, and wastes none.", "夏は六週間。一日もむだにしない。"),
    l("sommets", "L'air se fait rare et le pas se fait court.", "The air gets thin and the steps get short.", "空気はうすく、歩はばはせまく。"),
    l("bassin_des_geysers", "Yellowstone, 1872 : le premier parc national du monde.", "Yellowstone, 1872: the world's first national park.", "1872年、イエローストーンは世界初の国立公園になった。"),
    l("grand_bassin", "Aucune rivière n'en sort : l'eau y reste, ou s'envole.", "No river leaves it: water stays, or flies away.", "出ていく川はない。水はとどまるか、空へ。"),
    l("desert_de_sel", "Si plat qu'on y voit la Terre se courber.", "So flat you can see the Earth curve.", "地球の丸みが見えるほど平ら。"),
    l("plateau_rouge", "Plus de deux mille arches, et chaque année, une de moins ou une de plus.", "Over two thousand arches, and every year one less or one more.", "二千をこえるアーチ。年ごとに増えたり減ったり。"),
    l("grand_canyon", "Un kilomètre et demi de profondeur, deux milliards d'années de pages.", "A mile deep, two billion years of pages.", "深さ一・六キロ、二十億年の本。"),
    l("desert_de_sonora", "Le plus vert des déserts : il y pleut deux fois l'an.", "The greenest of deserts: it rains twice a year.", "一番緑の砂漠。年に二度雨がふる。"),
    l("dunes_de_gypse", "Des bêtes y sont devenues blanches.", "Some animals there have turned white.", "ここの生きものは白くなった。"),
    l("vallee_brulante", "56,7 degrés à l'ombre, le 10 juillet 1913.", "134 degrees Fahrenheit, on July 10, 1913.", "1913年7月10日、56.7度。"),
    l("mesa_de_pins", "Une table haute, et des maisons dans ses tiroirs.", "A high table, with houses in its drawers.", "高いつくえ。引き出しの中に家。"),
    l("sequoias_geants", "Parlez bas. Ils étaient là avant les phrases.", "Speak softly. They were here before sentences.", "小さな声で。言葉より前からここにいる。"),
    l("vallee_de_granite", "John Muir l'a tant aimée qu'un président est venu y dormir sous la neige.", "John Muir loved it so much that a president came to sleep there in the snow.", "ミューアが愛し、大統領も雪の中でねむりに来た。"),
    l("volcans_des_cascades", "Endormis. La plupart.", "Asleep. Most of them.", "ねむっている。たいていは。"),
    l("foret_pluviale", "Quatre mètres de pluie par an, et cent verts différents.", "Twelve feet of rain a year, and a hundred different greens.", "年に四メートルの雨と、百の緑。"),
    l("cote_des_sequoias", "La brume entre le matin et sort à midi.", "Fog comes in the morning and leaves at noon.", "きりは朝に来て、昼に帰る。"),
    l("collines_dorees", "Vertes deux mois, dorées dix.", "Green for two months, golden for ten.", "二か月は緑、十か月は金色。"),
    l("chaparral", "Il sent bon, il pique, il brûle, il revient.", "It smells good, it stings, it burns, it comes back.", "よくかおり、ちくちくして、燃えて、また生える。"),
    l("vallee_centrale", "Un quart de ce que mange le pays pousse ici.", "A quarter of what the country eats grows here.", "国の食べものの四分の一がここで育つ。"),
    l("atlantique", "Des bancs de morues si serrés, disait-on, qu'ils freinaient les navires.", "Cod so thick, they said, that it slowed the ships.", "タラが多くて船が進まない、と言われた海。"),
    l("golfe", "Chaud comme un bain, et profond comme un secret.", "Warm as a bath, deep as a secret.", "ふろのように温かく、ひみつのように深い。"),
    l("pacifique", "De l'autre côté, il y a le Japon. C'est le même océan.", "On the other side there is Japan. It is the same ocean.", "むこう側は日本。同じ海。"),
    l("varech_geant", "Il pousse de soixante centimètres par jour.", "It grows two feet a day.", "一日に六十センチのびる。"),
    // ---------------------------------------------------------------- les villes et les lieux
    l("ville_de_la_prairie", "Une rue, deux rangs de façades plus hautes que leurs maisons.", "One street, two rows of fronts taller than their houses.", "通りが一本。家より高い正面が二列。"),
    l("port_baleinier", "New Bedford éclairait le monde. On y parlait vingt langues sur le quai.", "New Bedford lit the world. Twenty languages were spoken on its docks.", "ニューベッドフォードは世界を照らした。波止場では二十の言葉。"),
    l("village_de_nouvelle_angleterre", "L'église, le pré commun, la salle où l'on vote à main levée.", "The church, the common, the hall where they vote by show of hands.", "教会と、みんなの広場と、手をあげて決める集会所。"),
    l("hameau_des_appalaches", "Les vieilles ballades d'Écosse y ont appris le banjo.", "Old Scottish ballads learned the banjo here.", "スコットランドの古い歌が、ここでバンジョーをおぼえた。"),
    l("quartier_creole", "Français, espagnol, africain, choctaw : la rue parle tout à la fois.", "French, Spanish, African, Choctaw: the street speaks them all at once.", "フランス、スペイン、アフリカ、チョクトー。通りはみんなの言葉で話す。"),
    l("ville_du_far_west", "Moins de duels qu'au cinéma. Beaucoup plus de boue.", "Fewer duels than in movies. Far more mud.", "決とうは映画より少なく、どろはずっと多い。"),
    l("camp_de_mineurs", "On y vendait l'œuf un dollar.", "Eggs sold for a dollar apiece there.", "卵が一個一ドルで売れた。"),
    l("rancho", "Les Californios y vivaient avant que la carte ne change, en 1848.", "The Californios lived there before the map changed, in 1848.", "1848年に地図がかわる前から、カリフォルニオの人びとがくらした。"),
    l("village_de_la_vallee_centrale", "Japonais, Philippins, Mexicains, Sikhs : les vergers sont leur ouvrage.", "Japanese, Filipinos, Mexicans, Sikhs: the orchards are their work.", "日本人、フィリピン人、メキシコ人、シク教徒。果じゅ園はみんなの仕事。"),
    l("quartier_japonais", "Après le séisme de 1906, San Francisco y rebâtit son quartier japonais.", "After the 1906 earthquake, San Francisco rebuilt its Japantown.", "1906年の地しんのあと、サンフランシスコに日本町ができた。"),
    l("quartier_chinois", "Les hommes qui posèrent le rail de l'Ouest y ont ouvert leurs échoppes.", "The men who laid the western railroad opened their shops here.", "西部の鉄道をしいた人びとが、ここに店を開いた。"),
    l("ville_art_deco", "Le Chrysler, 1930 : sa flèche fut cachée dans la tour, puis montée en une heure et demie.", "The Chrysler, 1930: its spire was hidden in the tower, then raised in ninety minutes.", "1930年のクライスラービル。かくした先たんを九十分で上げた。"),
    l("phare", "Le premier du pays, celui de Boston, date de 1716.", "The country's first, in Boston, dates from 1716.", "国で最初のものは1716年のボストン。"),
    l("baleinier_echoue", "Trois ans de mer, et le voilà.", "Three years at sea, and here it lies.", "三年の航海の果て。"),
    l("pont_couvert", "On couvrait le pont, pas les gens : le bois dure plus longtemps au sec.", "The roof was for the bridge, not the people: dry wood lasts longer.", "屋根は人でなく橋のため。かわいた木は長もち。"),
    l("cabane_de_trappeur", "Frappez, entrez, remettez du bois.", "Knock, come in, put back some wood.", "たたいて、入って、まきを足す。"),
    l("village_des_falaises", "À Mesa Verde, les anciens Pueblos ont bâti sous la roche vers 1200. Leurs descendants vivent toujours ; on regarde, on n'emporte rien.", "At Mesa Verde, the Ancestral Pueblo built under the rock around 1200. Their descendants are still here; look, take nothing.", "1200年ごろ、プエブロの祖先が岩の下に建てた。子孫は今もいる。見るだけで、持ち出さないこと。"),
    l("fort_abandonne", "Le vent a pris la garnison.", "The wind relieved the garrison.", "守っているのは風だけ。"),
    l("ranch", "Un cow-boy sur quatre était noir ; beaucoup étaient mexicains. Le métier vient d'eux.", "One cowboy in four was Black; many were Mexican. The trade came from them.", "カウボーイの四人に一人は黒人で、メキシコ人も多かった。仕事は彼らから来た。"),
    l("observatoire", "En 1924, Hubble montre, depuis le mont Wilson, qu'il y a d'autres galaxies.", "In 1924, from Mount Wilson, Hubble showed there are other galaxies.", "1924年、ハッブルはウィルソン山からほかの銀河があることを示した。"),
    l("labyrinthe_de_mais", "Gardez la main droite sur le maïs.", "Keep your right hand on the corn.", "右手をトウモロコシにつけたまま歩く。"),
    l("chariots_en_cercle", "Le cercle servait surtout à garder les bêtes dedans.", "The circle was mostly to keep the animals in.", "輪になるのは、おもに家ちくをにがさないため。"),
    l("station_service", "La route 66 ouvre en 1926 : Chicago, Los Angeles, et tout ce qu'il y a entre.", "Route 66 opened in 1926: Chicago, Los Angeles and all that lies between.", "1926年、国道66号が開通。シカゴからロサンゼルスまで。"),
    l("moulin_a_eau", "L'eau tourne la roue, la roue tourne la pierre, la pierre fait le pain.", "Water turns the wheel, the wheel turns the stone, the stone makes the bread.", "水が車を回し、車が石を回し、石がパンを作る。"),
    l("tour_a_eau", "La locomotive avait soif tous les quinze kilomètres.", "The locomotive was thirsty every ten miles.", "機関車は十五キロごとにのどがかわく。"),
    l("grange_et_silo", "Les voisins la montaient en un jour. Le soir, on l'étrennait en dansant.", "Neighbors raised it in a day. That night, they danced in it.", "近所の人が一日で建て、夜はその中でおどった。"),
    l("epave", "Les Grands Lacs gardent six mille navires.", "The Great Lakes keep six thousand ships.", "五大湖には六千せきの船がねむる。"),
    l("grande_arche", "Landscape Arch : quatre-vingt-huit mètres, et deux d'épaisseur.", "Landscape Arch: ninety meters wide, and two thick.", "ランドスケープ・アーチ。長さ八十八メートル、あつさは二メートル。"),
    l("grand_geyser", "Old Faithful n'est pas le plus haut, seulement le plus ponctuel.", "Old Faithful is not the tallest, only the most punctual.", "オールドフェイスフルは一番高くはない。一番時間に正しい。"),
    l("caverne", "Mammoth Cave : plus de six cent quatre-vingts kilomètres connus. Stephen Bishop, esclave et guide, en dressa la carte en 1842.", "Mammoth Cave: over 420 known miles. Stephen Bishop, enslaved and a guide, mapped it in 1842.", "マンモス・ケーブは六百八十キロ以上。1842年、奴隷で案内人のビショップが地図をかいた。"),
    l("tour_de_basalte", "Le premier monument national, en 1906. Les nations des plaines la nomment la loge de l'ours.", "The first national monument, in 1906. Plains nations call it the bear's lodge.", "1906年、最初の国定記念物。平原の人びとは「クマの家」とよぶ。"),
    l("fer_a_cheval", "Niagara recule d'un pas tous les ans ou presque.", "Niagara steps back a little nearly every year.", "ナイアガラは毎年少しずつ後ろへ下がる。"),
    l("grotte", "L'eau dissout le calcaire, une goutte à la fois.", "Water dissolves limestone, one drop at a time.", "水が一てきずつ石灰岩をとかす。"),
    l("tube_de_lave", "La peau de la lave a durci, son cœur a continué.", "The lava's skin set, and its heart ran on.", "ようがんの皮は固まり、中は流れつづけた。"),
    l("mine_d_or", "On comptait les hommes à la descente et à la remontée.", "They counted the men going down, and coming up.", "下りる時と上がる時、人の数を数えた。"),
    // ---------------------------------------------------------------- l'histoire commune
    l("manjiro", "Nakahama Manjirō, naufragé en 1841, recueilli par le capitaine Whitfield, élève à Fairhaven, rentré au Japon en 1851. Manzō est inspiré de lui.", "Nakahama Manjirō, shipwrecked in 1841, rescued by Captain Whitfield, schooled in Fairhaven, back in Japan in 1851. Manzō is inspired by him.", "中浜万次郎。1841年に漂流、ホイットフィールド船長に救われ、フェアヘブンで学び、1851年に帰国。マンゾウのもとになった人。"),
    l("train", "Le chemin de fer a uni le pays et mangé ses forêts.", "The railroad joined the country and ate its forests.", "鉄道は国をつなぎ、森を食べた。"),
    // ---------------------------------------------------------------- d'une rive a l'autre
    l("mikan", "Venu du Japon en 1876. L'épouse d'un ambassadeur l'appela « satsuma », et l'Alabama donna ce nom à une ville.", "It came from Japan in 1876. An ambassador's wife called it “satsuma”, and Alabama gave a town that name.", "1876年に日本から来た。大使の妻が「サツマ」とよび、アラバマには同じ名の町ができた。"),
    l("kuzu", "Une jolie plante du pavillon japonais, à Philadelphie, en 1876. Elle n'a pas cessé d'avancer depuis.", "A pretty plant at the Japanese pavilion in Philadelphia, in 1876. It has been advancing ever since.", "1876年、フィラデルフィアの日本館の美しい草。それからずっと広がりつづけている。"),
    l("boussole_des_deux_rives", "Deux aiguilles : une pour le nord, une pour la maison.", "Two needles: one for north, one for home.", "針は二本。一本は北を、一本は家をさす。"),
    l("atlas", "Les bords de la carte sont toujours les plus beaux.", "The edges of the map are always the best part.", "地図のはしは、いつも一番美しい。"),
    l("batte_laquee", "Le bois d'ici, la laque de là-bas. Elle frappe des deux côtés de l'océan.", "Wood from here, lacquer from there. It hits on both sides of the ocean.", "こちらの木に、あちらのうるし。海の両側で打てる。"),
    l("necessaire_de_soudure", "Le borax fait couler la soudure : les forgerons des deux pays le savent.", "Borax makes solder flow: smiths of both countries know it.", "ほう砂でろうが流れる。どちらの国の鍛冶屋も知っている。"),
    l("pop_corn_au_soja", "Sucré, salé, et il n'en reste jamais.", "Sweet, salty, and there is never any left.", "甘くて、しょっぱくて、いつもなくなる。"),
    // ---------------------------------------------------------------- a relire : les nations (H4)
    r("village_haudenosaunee", "Haudenosaunee : « ceux de la maison longue ». Six nations, un conseil plus ancien que les États-Unis, et des mères de clan qui choisissent les chefs. Ils sont toujours là.", "Haudenosaunee: “people of the longhouse”. Six nations, a council older than the United States, and clan mothers who choose the chiefs. They are still here.", "ホデノショニは「長い家の人びと」。六つの国、合衆国より古い会議、長をえらぶ氏族の母たち。今もここにいる。"),
    r("village_wampanoag", "Wampanoag : « le peuple de la première lumière ». Ils ont appris aux arrivants de 1620 à semer le maïs.", "Wampanoag: “people of the first light”. They taught the newcomers of 1620 to plant corn.", "ワンパノアグは「最初の光の人びと」。1620年に来た人たちにトウモロコシの植え方を教えた。"),
    r("village_ojibwe", "Les Ojibwés, ou Anishinaabe, ont suivi une prophétie jusqu'au pays où la nourriture pousse sur l'eau.", "The Ojibwe, or Anishinaabe, followed a prophecy to the land where food grows on water.", "オジブワ（アニシナベ）は予言にみちびかれ、水の上に食べものが育つ土地へ来た。"),
    r("ville_cherokee", "Sequoyah crée seul l'écriture cherokee, en 1821. En quelques années, presque toute la nation sait lire.", "Sequoyah created Cherokee writing alone, in 1821. Within years, nearly the whole nation could read.", "1821年、セコイアが一人でチェロキーの文字を作った。数年でほとんどの人が読めた。"),
    r("camp_seminole", "Les Séminoles de Floride n'ont jamais signé de paix : ils se disent « the unconquered ».", "The Florida Seminole never signed a peace: they call themselves “the unconquered”.", "フロリダのセミノールは降伏に署名しなかった。「征服されない人びと」。"),
    r("campement_lakota", "Les Lakotas comptent les hivers en images peintes sur une peau.", "The Lakota count winters in pictures painted on a hide.", "ラコタは皮にえがいた絵で冬を数える。"),
    r("campement_cheyenne", "Les Cheyennes ont été paysans avant d'être cavaliers.", "The Cheyenne were farmers before they were horsemen.", "シャイアンは馬に乗る前、畑をたがやしていた。"),
    r("village_mandan_et_hidatsa", "Leurs villages du Missouri étaient le grand marché des plaines. Sakakawea vient de là.", "Their Missouri River towns were the great market of the plains. Sakakawea came from there.", "ミズーリ川の村は平原の大きな市場だった。サカカウィアもここの人。"),
    r("village_pueblo", "Taos est habité depuis plus de mille ans. Frappez avant d'entrer : ce sont des maisons.", "Taos has been lived in for over a thousand years. Knock first: these are homes.", "タオスには千年以上人がすむ。まず戸をたたくこと。ここは家だから。"),
    r("foyers_dine", "Diné : « le peuple ». La porte du hogan regarde le soleil levant.", "Diné: “the people”. The door of the hogan faces the rising sun.", "ディネは「人びと」。ホーガンの戸は日の出を向く。"),
    r("village_makah", "Les Makahs vont en mer depuis des millénaires. À Ozette, une coulée de boue a gardé cinq maisons entières.", "The Makah have gone to sea for millennia. At Ozette, a mudslide kept five houses whole.", "マカは何千年も海に出てきた。オゼットでは土砂が五けんの家をそのまま残した。"),
    r("village_chinook", "Les Chinooks tenaient le commerce du grand fleuve ; leur jargon servait de langue à toute la côte.", "The Chinook ran the trade of the great river; their jargon was the whole coast's language.", "チヌークは大河の交易をになった。その言葉は海岸じゅうで通じた。"),
    // ---------------------------------------------------------------- a relire : les pages noires (H4)
    r("page_traversee", "De 1619 à 1865, des millions de gens ont été réduits en esclavage ici. Le coton, le riz, des villes entières sont leur travail volé.", "From 1619 to 1865, millions of people were enslaved here. Cotton, rice, whole cities are their stolen labor.", "1619年から1865年まで、何百万もの人がここで奴隷にされた。綿も米も町も、うばわれた労働だ。"),
    r("page_larmes", "1838 : l'armée chasse les Cherokees de leurs maisons. Un sur quatre meurt en route. On appelle ce chemin la piste des Larmes.", "1838: the army drove the Cherokee from their homes. One in four died on the way. It is called the Trail of Tears.", "1838年、軍がチェロキーを家から追い出した。四人に一人が道で死んだ。「涙の道」とよばれる。"),
    r("page_camps", "1942 : cent vingt mille Américains d'origine japonaise sont enfermés dans des camps, parce qu'ils l'étaient. Excuses officielles en 1988.", "1942: one hundred and twenty thousand Japanese Americans were locked in camps for being so. Official apology in 1988.", "1942年、十二万人の日系アメリカ人が、それだけの理由で収容所に入れられた。公式の謝罪は1988年。"),
    r("page_exclusion", "1882 : une loi ferme le pays aux ouvriers chinois, ceux-là mêmes qui avaient posé ses rails.", "1882: a law closed the country to Chinese laborers, the very people who had laid its rails.", "1882年、線路をしいた中国人の労働者に、法りつが国をとざした。"),
    // ---------------------------------------------------------------- les legendes, les donjons, d'une rive a l'autre (etape 6)
    l("jackalope", "Un lièvre à cornes. Douglas, dans le Wyoming, vend des permis de chasse : un jour par an, de minuit à deux heures.", "A hare with horns. Douglas, Wyoming, sells hunting licenses: one day a year, from midnight to two.", "角のある野うさぎ。ワイオミングのダグラスでは狩りの許可しょうを売る。年に一日、夜中の二時間だけ。"),
    l("squonk", "Si laid qu'il pleure tout le temps. Un homme en attrapa un dans un sac : il n'y resta que des larmes.", "So ugly that it weeps all the time. A man caught one in a sack: only tears were left.", "みにくいので、いつも泣いている。袋でつかまえたら、なみだだけが残った。"),
    l("hidebehind", "Il est toujours derrière l'arbre. Se retourner ne sert à rien, sauf à avancer.", "It is always behind the tree. Turning around is no use, except to keep going.", "いつも木のうしろにいる。ふり返ってもむだだが、足は進めなさい。"),
    l("splintercat", "Les arbres fendus par l'orage ? C'est lui, tête la première. Il cherche du miel.", "Trees split by a storm? That was it, head first. It is looking for honey.", "あらしで裂けた木？ あれは頭から飛びこむこいつだ。はちみつを探している。"),
    l("chat_cactus", "Il entaille les cactus, revient plus tard boire le jus fermenté, et chante toute la nuit.", "It slashes the cacti, comes back later for the fermented juice, and sings all night.", "サボテンに切れ目を入れ、あとで発こうした汁を飲み、一晩中歌う。"),
    l("hugag", "Ses genoux ne plient pas : il dort appuyé à un arbre. D'où les arbres penchés.", "Its knees do not bend: it sleeps leaning on a tree. Hence the leaning trees.", "ひざが曲がらず、木によりかかって眠る。だから木がかたむく。"),
    l("wampus", "Le grand chat des Appalaches. Les équipes de sport lui ont pris son nom.", "The great cat of Appalachia. Sports teams have borrowed its name.", "アパラチアの大きな猫。スポーツのチームが名前をもらった。"),
    l("cavalier_sans_tete", "Washington Irving l'a mis à Sleepy Hollow en 1820. Passez le pont : il ne suit pas.", "Washington Irving put him in Sleepy Hollow in 1820. Cross the bridge: he does not follow.", "1820年、アーヴィングが眠り谷に書いた。橋をわたれば追ってこない。"),
    l("diable_du_new_jersey", "Le treizième enfant de Mme Leeds, dit-on. En janvier 1909, on ferma des écoles à cause de lui.", "Mother Leeds's thirteenth child, they say. In January 1909, schools closed because of it.", "リーズ夫人の十三番目の子だという。1909年一月、こいつのせいで学校が休みになった。"),
    l("bigfoot", "On n'a jamais que ses pieds. De près, il n'est plus là ; de loin, il est toujours flou.", "All anyone ever gets is his feet. Up close he is gone; from afar he is always blurry.", "見つかるのは足あとだけ。近づけばいないし、遠くではいつもぼやけている。"),
    l("snallygaster", "Bec de fer, un seul œil. Les étoiles à sept branches peintes sur les granges du Maryland le tiennent à l'écart.", "A metal beak, a single eye. Seven-pointed stars painted on Maryland barns keep it away.", "鉄のくちばし、一つ目。メリーランドの納屋の七つ角の星が追いはらう。"),
    l("automate_d_acier", "L'homme à vapeur des prairies, roman de 1868 : la première machine à marcher dans un livre d'ici.", "The Steam Man of the Prairies, a novel of 1868: the first walking machine in a book from here.", "1868年の小説「大平原の蒸気人間」。この国の本で初めて歩いた機械。"),
    l("homme_papillon", "Deux yeux rouges au-dessus des lignes. Il ne fait rien : il prévient.", "Two red eyes above the lines. It does nothing: it warns.", "電線の上の赤い二つの目。何もしない。ただ知らせに来る。"),
    l("baleine_blanche", "Mocha Dick, au large du Chili, survécut à cent attaques. Melville changea son prénom.", "Mocha Dick, off Chile, survived a hundred attacks. Melville changed his first name.", "チリ沖のモカ・ディックは百度のおそわれに耐えた。メルヴィルは名前を変えた。"),
    l("marteau_a_vapeur", "Elle frappe plus vite qu'un homme. Elle n'a pas de chanson.", "It strikes faster than a man. It has no song.", "人より速く打つ。だが歌はない。"),
    l("pirate_noye", "Jean Lafitte tenait Barataria. Son trésor est toujours au prochain coup de pelle.", "Jean Lafitte held Barataria. His treasure is always one more shovelful away.", "ジャン・ラフィットはバラタリアの主。宝はいつも、あとひと掘り先にある。"),
    l("cabine_d_ascenseur", "Elisha Otis coupa sa propre corde devant la foule, en 1854. La cabine ne tomba pas : les villes purent monter.", "Elisha Otis cut his own rope before a crowd in 1854. The car did not fall: cities could rise.", "1854年、オーティスは人前で自分の綱を切った。かごは落ちず、都市は高くなれた。"),
    l("empreinte_geante", "Quarante centimètres, cinq orteils. Ou une très bonne planche sculptée.", "Sixteen inches, five toes. Or a very good carved board.", "四十センチ、指が五本。または、とてもよくできた木の型。"),
    l("telegraphe_des_portails", "Morse envoya « Ce que Dieu a forgé » en 1844. Celui-ci passe aussi les océans.", "Morse sent “What hath God wrought” in 1844. This one crosses oceans too.", "1844年、モールスは最初の電文を送った。これは海もこえる。"),
    l("malle_jumelle", "Deux malles, un seul dedans.", "Two trunks, a single inside.", "長持は二つ、中は一つ。"),
    l("email_blanc", "Le shippō de Nagoya fit courir l'Amérique à Philadelphie, en 1876. Le borax, lui, est d'ici.", "Nagoya shippō drew all America to Philadelphia in 1876. The borax is from here.", "名古屋の七宝は1876年、フィラデルフィアで人を集めた。ほう砂はこちらのもの。"),
    l("shoji_de_verre", "Le papier laissait passer la lumière. Le verre laisse aussi passer le jardin.", "Paper let the light through. Glass lets the garden through too.", "紙は光を通した。ガラスは庭まで通す。"),
    l("panneau_de_serre", "L'été, gardé sous une vitre.", "Summer, kept under a pane.", "ガラスの下にとっておいた夏。"),
    l("vase_a_la_turquoise", "Le kintsugi avec la pierre du ciel. La fêlure est devenue la plus belle partie.", "Kintsugi with the stone of the sky. The crack became the best part.", "空の石で金つぎを。ひびが一番美しいところになった。"),
    l("bain_de_bois", "Les tonneliers de Californie firent des cuves à vin, puis des bains. On s'y lave avant d'entrer.", "California coopers made wine vats, then tubs. Wash before you get in.", "カリフォルニアのたる職人はワインのたるを、次に風呂を作った。洗ってから入ること。"),
    l("lampe_tempete", "Elle éclaire sans être posée. Le vent a essayé.", "It gives light without being set down. The wind has tried.", "置かなくても照らす。風もためしてみた。"),
    l("courtepointe_asanoha", "La feuille de chanvre pousse droit : on la cousait aux enfants. Ici, on la coud à plusieurs.", "Hemp grows straight, so it was sewn on children's clothes. Here, it is sewn in company.", "麻はまっすぐ育つ。子の着物にぬった。ここではみんなでぬう。"),
    l("boite_a_musique", "Neuf disques, deux pays, pas une pause.", "Nine discs, two countries, no pause.", "九枚のレコード、二つの国、休みなし。"),
    l("table_de_billes", "En 1931, le Ballyhoo coûtait un sou la partie. Au Japon, les clous devinrent le pachinko.", "In 1931, Ballyhoo cost a penny a play. In Japan, the pins became pachinko.", "1931年のバリフーは一回一セント。日本ではくぎがパチンコになった。"),
    l("cerf_volant_d_orage", "Franklin, 1752, une clé au bout du fil. Ne restez pas dessous.", "Franklin, 1752, a key on the string. Do not stand under it.", "1752年、フランクリンは糸にかぎをつけた。下に立たないこと。"),
    l("larmes_de_squonk", "Elles sèchent mal. Elles soignent bien.", "They dry poorly. They heal well.", "かわきにくい。でもよく効く。"),
    l("marteau_de_john_henry", "« Un homme n'est qu'un homme. » Il a battu la machine, puis il a posé son marteau.", "“A man ain't nothing but a man.” He beat the machine, then laid down his hammer.", "「人は、ただの人だ」。機械に勝ち、それからハンマーを置いた。"),
    l("hache_de_paul_bunyan", "Il l'a laissée traîner un jour : cela fit le Grand Canyon.", "He let it drag one day: that made the Grand Canyon.", "ある日、引きずって歩いたら、グランドキャニオンになった。"),
    l("lasso_de_pecos_bill", "Long d'un comté. Il a servi une fois sur une tornade.", "One county long. It was used once on a tornado.", "長さは郡ひとつ分。竜巻に一度使われた。"),
    l("besace_de_johnny_appleseed", "John Chapman, 1774-1845, marchait pieds nus et plantait des pépinières. Le sac n'est jamais vide.", "John Chapman, 1774-1845, walked barefoot and planted nurseries. The sack is never empty.", "ジョン・チャップマンははだしで歩き、なえ畑を作った。袋は空にならない。"),
    l("fer_de_la_baleine_blanche", "Il était planté dans son flanc depuis trente ans. Elle l'a rendu.", "It had been in her side for thirty years. She gave it back.", "三十年わき腹にささっていた。くじらが返してくれた。"),
    l("montgolfiere", "On choisit quand on monte. Le vent choisit où.", "You choose when to rise. The wind chooses where.", "いつ上がるかは自分で。どこへ行くかは風が決める。"),
    l("canoe_laque", "L'écorce est légère, la laque glisse : l'eau s'en aperçoit à peine.", "Bark is light, lacquer is slick: the water barely notices.", "樹皮は軽く、うるしはすべる。水は気づかないほど。"),
    l("wagon_salon", "Du velours, du bois verni, et le paysage comme tableau.", "Velvet, varnished wood, and the landscape for a painting.", "ビロードと、みがいた木と、絵のかわりの景色。"),
    l("locomotive_du_pacifique", "Promontory, 1869 : deux machines nez à nez, un clou d'or. Celle-ci a un toit de sanctuaire.", "Promontory, 1869: two engines nose to nose, a golden spike. This one has a shrine's roof.", "1869年、プロモントリーで二台が向きあい、金のくぎが打たれた。これには社の屋根がある。"),
    l("selle_aux_deux_etriers", "Un étrier d'ici, un abumi de là-bas. Le cheval n'a pas d'avis.", "One stirrup from here, one abumi from there. The horse has no opinion.", "片方はこちらのあぶみ、片方はあちらの。馬に意見はない。"),
    l("manteau_de_pluie", "La paille du mino sur la toile cirée des marins : la neige glisse, le froid aussi.", "A mino's straw over a sailor's oilcloth: snow slides off, and so does the cold.", "みののわらに、船乗りの油布。雪も寒さもすべり落ちる。"),
    l("hanabi_vert", "Le borax brûle en vert. Neuf figures, jamais celle qu'on attend.", "Borax burns green. Nine figures, never the one you expect.", "ほう砂は緑にもえる。九つの形、待っている形は出ない。"),
    l("compost_des_deux_terres", "Un peu de là-bas, un peu d'ici, et beaucoup de patience, déjà faite.", "A bit from there, a bit from here, and much patience, already spent.", "あちらを少し、こちらを少し。がまんはもうすませてある。"),
    l("bento_du_voyageur", "Trois repas, trois étages. On commence toujours par le dernier.", "Three meals, three tiers. You always start with the last one.", "三食、三段。いつも最後の段から食べてしまう。"),
    l("rouleau_a_l_avocat", "Inventé à Los Angeles ou à Vancouver. Le riz est passé dehors pour cacher l'algue.", "Invented in Los Angeles or Vancouver. The rice went outside to hide the seaweed.", "ロサンゼルスかバンクーバーで生まれた。のりをかくすため、米が外に出た。"),
    l("daifuku_a_la_canneberge", "L'acide de la tourbière dans le mochi. On en reprend.", "The bog's tartness inside the mochi. You take another.", "しっ地のすっぱさを、もちの中に。もう一つほしくなる。"),
    l("papier_de_chiffon", "Du vieux coton battu dans l'eau. Dès 1690, un moulin de Pennsylvanie en faisait du papier.", "Old cotton beaten in water. By 1690 a Pennsylvania mill was making paper from it.", "古い綿を水の中でたたいた紙。1690年にはペンシルベニアの水車で作られていた。"),
    l("crepes_au_the_vert", "Trois étages de vert, un fleuve d'érable.", "Three storeys of green, a river of maple.", "緑の三段重ねに、かえでの川。"),
    l("ville_fantome", "Le filon s'est tu, tout le monde est parti le même mois. Les assiettes sont encore mises.", "The vein went quiet, and everyone left the same month. The table is still set.", "金脈がつき、みな同じ月に去った。皿はまだならんでいる。"),
    l("gratte_ciel_vide", "1929 : les étages du haut n'ont jamais trouvé de locataire.", "1929: the top floors never found a tenant.", "1929年、上の階には借り手がつかなかった。"),
    l("tunnel_de_john_henry", "Big Bend, Virginie-Occidentale, vers 1870. Des centaines d'hommes y ont laissé leurs poumons.", "Big Bend, West Virginia, around 1870. Hundreds of men left their lungs there.", "1870年ごろ、ウェストバージニアのビッグベンド。何百人もの肺がここでやられた。"),
    l("metro_abandonne", "La station City Hall a fermé en 1945. Ses vitraux attendent toujours un train.", "City Hall station closed in 1945. Its stained glass still waits for a train.", "シティホール駅は1945年にしまった。ガラスは今も電車を待つ。"),
    l("galion_des_noyes", "La mer rend tout, sauf la date.", "The sea gives everything back, except the date.", "海はすべて返す。日付のほかは。"),
];

/// Les choses qui partagent la ligne d'une autre : (le mot, la cle de la ligne).
const PAREILS: &[(&str, &str)] = &[
    ("minerai_turquoise", "turquoise"), ("bloc_turquoise", "turquoise"), ("minerai_borax", "borax"), ("bloc_borax", "borax"),
    ("granite_gris_taille", "granite_gris"), ("gres_rouge_taille", "gres_rouge"), ("calcaire_taille", "calcaire"),
    ("plant_de_mais", "epi_de_mais"), ("grains_de_mais", "epi_de_mais"), ("mais_grille", "epi_de_mais"),
    ("plant_de_haricot", "haricots"), ("plant_de_courge", "courge"), ("graines_de_courge", "courge"), ("courge_rotie", "courge"),
    ("plant_de_ble", "grains_de_ble"), ("gerbe_de_ble", "grains_de_ble"), ("plant_de_coton", "coton"), ("graines_de_coton", "coton"),
    ("plant_de_tournesol", "graines_de_tournesol"), ("plant_de_topinambour", "topinambour"), ("topinambour_cuit", "topinambour"),
    ("tete_de_josue", "tronc_de_josue"), ("plant_de_tomate", "tomate"), ("plant_de_piment", "piment"), ("plant_de_gombo", "gombo"),
    ("plant_d_arachide", "arachides"), ("plant_de_patate_douce", "patate_douce"), ("patate_douce_rotie", "patate_douce"),
    ("buisson_de_canneberge", "canneberge"), ("baies_de_canneberge", "canneberge"), ("pommes_au_verger", "pommier"),
    ("pecans_au_verger", "noix_de_pecan"), ("avocats_au_verger", "avocat"), ("guacamole", "avocat"), ("myrtilles", "myrtillier"), ("tarte_aux_myrtilles", "myrtillier"),
    ("tarte_aux_pecans", "noix_de_pecan"), ("plant_de_manoomin", "manoomin"), ("bol_de_manoomin", "manoomin"), ("manoomin_aux_baies", "manoomin"),
    ("sirop_d_erable", "seau_de_seve"), ("coeur_d_agave", "agave"), ("agave_confit", "agave"), ("figue_de_barbarie", "figuier_de_barbarie"),
    ("enseigne_rouge", "enseigne_doree"), ("enseigne_bleue", "enseigne_doree"), ("vitrail_rose", "vitrail_dore"), ("vitrail_bleu", "vitrail_dore"),
    ("boeuf_cru", "boeuf_grille"), ("porc_cru", "porc_grille"), ("dinde_crue", "dinde_rotie"), ("bison_cru", "bison_grille"), ("bison_seche", "viande_sechee"),
    ("gibier_cru", "gibier_grille"), ("alligator_cru", "alligator_grille"), ("homard_cru", "homard_cuit"), ("crabe_cru", "crabe_cuit"),
    ("mikans_au_verger", "mikan"), ("racine_de_kuzu", "kuzu"), ("graines_de_kuzu", "kuzu"),
    ("poisson_chat_grille", "poisson_chat"), ("achigan_grille", "achigan"),
    ("email_orange", "email_blanc"), ("email_magenta", "email_blanc"), ("email_bleu_clair", "email_blanc"), ("email_jaune", "email_blanc"), ("email_vert_clair", "email_blanc"), ("email_rose", "email_blanc"), ("email_gris", "email_blanc"), ("email_gris_clair", "email_blanc"), ("email_cyan", "email_blanc"), ("email_violet", "email_blanc"), ("email_bleu", "email_blanc"), ("email_brun", "email_blanc"), ("email_vert", "email_blanc"), ("email_rouge", "email_blanc"), ("email_noir", "email_blanc"),
];

/// Le rang d'une ligne par sa cle.
pub fn rang(cle: &str) -> Option<usize> {
    static R: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    R.get_or_init(|| LIGNES.iter().enumerate().map(|(k, l)| (l.cle, k)).collect()).get(cle).copied()
}

/// Une ligne qui peut s'ecrire aujourd'hui.
pub fn visible(k: usize) -> bool {
    LIGNES.get(k).is_some_and(|l| !l.relire || super::nations::ouvertes())
}

fn du_mot(mot: &str) -> Option<usize> {
    let mot = PAREILS.iter().find(|p| p.0 == mot).map_or(mot, |p| p.1);
    // Les clins de toutes les couleurs.
    rang(if mot.starts_with("clin_") { "clin_blanc" } else { mot })
}

fn de_l_essence(e: crate::woods::Essence) -> Option<usize> {
    rang(crate::woods::NEUVES.get(e.checked_sub(crate::woods::PREMIERE)? as usize)?.mot)
}

/// La ligne d'un objet ou d'un bloc, s'il est d'Amerique.
pub fn ligne_de(id: Id) -> Option<usize> {
    if let Some(e) = crate::woods::of(id).map(|x| x.1).filter(|e| *e >= crate::woods::PREMIERE) {
        return de_l_essence(e);
    }
    if let Some(e) = crate::apport::ema(id) {
        return ligne_de_bete(e);
    }
    if let Some((e, _)) = crate::apport::barque(id) {
        return de_l_essence(e);
    }
    if let Some((f, _)) = crate::ishi::of(id) {
        return du_mot(crate::ishi::FAMS[f].key);
    }
    if let Some(o) = crate::apport::objet_de(id) {
        return du_mot(o.mot);
    }
    crate::apport::props(id).and_then(|p| du_mot(p.key.split_once(':')?.1))
}

/// La ligne d'une creature d'Amerique.
pub fn ligne_de_bete(e: crate::mobs::Espece) -> Option<usize> {
    let mot = super::betes::fiche(e)?.mot;
    // L'epouvantail du champ et celui qui marche : deux lignes.
    rang(if mot == "epouvantail" { "epouvantail_bete" } else { mot })
}

/// La ligne d'un lieu, par son mot.
pub fn ligne_du_lieu(mot: &str) -> Option<usize> {
    rang(mot)
}

/// Les mots des lieux ou l'on se tient : la contree, la ville, le petit lieu, la merveille, la grotte.
pub fn lieux_ici(seed: Seed, x: i32, y: i32, z: i32) -> Vec<String> {
    let mut v = vec![crate::gen::pays_at(seed, x, z).fiche().map_or("", |f| f.mot).to_string()];
    let villes = super::villages::villes(seed, x - 40, z - 40, x + 40, z + 40);
    v.extend(villes.iter().map(|w| w.sorte.mot()));
    // Sous le metro de la grande ville, la ligne abandonnee.
    if villes.iter().any(|w| w.sorte.plat() && y < w.site[1] - super::donjons::CREUX_ABANDON + 9) {
        v.push("metro_abandonne".to_string());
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

    /// H17 : chaque objet, chaque bloc, chaque bete et chaque lieu d'Amerique a sa ligne.
    #[test]
    fn chaque_chose_d_amerique_a_sa_ligne() {
        let mut sans = Vec::new();
        for id in crate::apport::blocs().chain(crate::apport::objets()) {
            if ligne_de(id).is_none() {
                sans.push(format!("{id} {}", crate::items::name(id)));
            }
        }
        sans.extend(super::super::betes::toutes().filter(|e| ligne_de_bete(*e).is_none()).map(|e| super::super::betes::fiche(e).unwrap().mot.to_string()));
        sans.extend(super::super::contrees::CONTREES.iter().map(|c| c.mot).filter(|m| rang(m).is_none()).map(str::to_string));
        sans.extend(super::super::villages::SORTES.iter().map(|s| s.mot()).filter(|m| rang(m).is_none()));
        sans.extend(super::super::haltes::HALTES.iter().map(|h| h.sorte.mot()).filter(|m| rang(m).is_none()));
        sans.extend(super::super::donjons::DONJONS.iter().map(|d| d.sorte.mot()).filter(|m| rang(m).is_none()));
        assert!(sans.is_empty(), "sans ligne : {}", sans.join(", "));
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
        assert!(LIGNES.len() > 250);
        assert!(super::super::nations::ouvertes() || !visible(rang("village_lakota").or(rang("campement_lakota")).unwrap()));
    }
}
