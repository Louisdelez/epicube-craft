//! G113 : les noms des blocs, des objets et des créatures dans la langue choisie, comme Minecraft les tire de
//! en_us.json ou ja_jp.json.
//! - les noms du jeu sont écrits en français, avec des mots japonais : « Marches de shikkui vert clair » ;
//! - on les lit comme une phrase française : le nom, ses adjectifs, son complément (« de », « en », « du »…), et ce
//!   qu'il porte (« à », « au bout d'un ») ; puis on les écrit dans l'ordre de l'anglais (« Lime Shikkui Stairs »)
//!   ou du japonais (« 黄緑色の漆喰の階段 ») ;
//! - les mots japonais gardent leur rōmaji en anglais, et s'écrivent en kanji en japonais (ou en katakana quand le
//!   lexique ne les connaît pas) ;
//! - les mods et les pays apportent leurs noms traduits (`ajouts`) ; les lignes du chat ne se traduisent pas.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Les noms français : (français, anglais « attributif|plein » ou une seule forme, japonais).
const WORDS: &[(&str, &str, &str)] = &[
    ("alambic", "Still", "蒸留器"),
    ("algue", "Seaweed", "海藻"),
    ("amas", "Cluster", "塊"),
    ("âmes", "Soul|Souls", "魂"),
    ("ampoule", "Bulb", "電球"),
    ("arbalète", "Crossbow", "弩"),
    ("arc", "Bow", "弓"),
    ("ardoise", "Slate", "粘板岩"),
    ("argile", "Clay", "粘土"),
    ("armure", "Armor", "鎧"),
    ("artisan", "Artisan", "職人"),
    ("autel", "Altar", "祭壇"),
    ("bac a compost", "Composter", "堆肥箱"),
    ("bac de trempe", "Quench Tank", "焼き入れ槽"),
    ("baies", "Berry|Berries", "実"),
    ("balance", "Balance", "天秤"),
    ("bambou", "Bamboo", "竹"),
    ("bambouseraie", "Bamboo Grove", "竹林"),
    ("basalte", "Basalt", "玄武岩"),
    ("baton", "Stick", "棒"),
    ("bibliotheque", "Bookshelf", "本棚"),
    ("biscuit", "Cookie", "クッキー"),
    ("bloc", "Block", "ブロック"),
    ("bois", "Wooden|Wood", "木"),
    ("bol", "Bowl", "椀"),
    ("botte", "Bundle", "束"),
    ("bouclier", "Shield", "盾"),
    ("boue", "Mud", "泥"),
    ("bougie", "Candle", "蝋燭"),
    ("boule", "Ball", "玉"),
    ("boule de neige", "Snowball", "雪玉"),
    ("boussole", "Compass", "羅針盤"),
    ("bouton", "Button", "ボタン"),
    ("braise", "Ember", "熾火"),
    ("braises", "Ember", "熾火"),
    ("brique", "Brick", "煉瓦片"),
    ("briques", "Brick|Bricks", "煉瓦"),
    ("briquet", "Fire Starter", "火打ち金"),
    ("brume", "Mist", "霧"),
    ("buisson", "Bush", "茂み"),
    ("cabane", "Hut", "小屋"),
    ("cactus", "Cactus", "サボテン"),
    ("cadran solaire", "Sundial", "日時計"),
    ("cahier et fude", "Book and Fude", "帳面と筆"),
    ("campement", "Camp", "野営地"),
    ("canne a peche", "Fishing Rod", "釣り竿"),
    ("carapace", "Shell", "甲羅"),
    ("carreau", "Tile", "タイル"),
    ("carreaux", "Tile|Tiles", "タイル"),
    ("casque", "Helmet", "兜"),
    ("cerf", "Deer", "鹿"),
    ("chaîne", "Chain", "連鎖"),
    ("chair", "Flesh", "肉"),
    ("champ", "Field", "畑"),
    ("champignon", "Mushroom", "キノコ"),
    ("chapeau", "Cap", "傘"),
    ("charbon", "Coal", "石炭"),
    ("charbon de bois sumi", "Sumi Charcoal", "木炭"),
    ("chariot", "Cart", "荷車"),
    ("chemin de terre battue", "Dirt Path", "土の道"),
    ("chrysanthème", "Chrysanthemum", "菊"),
    ("ciseaux", "Shears", "鋏"),
    ("cible", "Target", "的"),
    ("cire", "Wax", "蝋"),
    ("clé", "Key", "鍵"),
    ("clochette", "Bell", "鈴"),
    ("cloison", "Pane", "仕切り"),
    ("coeur", "Heart", "心臓"),
    ("coffre", "Chest", "箱"),
    ("concretion", "Dripstone", "鍾乳石"),
    ("coquille", "Shell", "殻"),
    ("corde", "Rope", "縄"),
    ("cosse", "Pod", "莢"),
    ("crâne", "Skull", "頭蓋骨"),
    ("creme", "Cream", "クリーム"),
    ("créature", "Creature", "生き物"),
    ("cristal", "Crystal", "結晶"),
    ("cuir", "Leather", "革"),
    ("cuirasse", "Cuirass", "胴鎧"),
    ("cuissards", "Cuisses", "腿当て"),
    ("dague", "Dagger", "短剣"),
    ("dalle", "Plate", "敷石"),
    ("demi-bloc", "Slab", "ハーフブロック"),
    ("demi-muraille", "Rampart Slab", "城壁のハーフブロック"),
    ("demi-plancher", "Slab", "床板"),
    ("diamant", "Diamond", "ダイヤモンド"),
    ("distributeur", "Dispenser", "分配器"),
    ("dunes", "Dune|Dunes", "砂丘"),
    ("eau", "Water", "水"),
    ("écaille", "Scale", "鱗"),
    ("echelle", "Ladder", "梯子"),
    ("eclat", "Shard", "欠片"),
    ("enchantement", "Enchanting", "魔法付与"),
    ("enclume", "Anvil", "金床"),
    ("encre", "Ink", "墨汁"),
    ("engrais", "Fertilizer", "肥料"),
    ("épreuves", "Trial|Trials", "試練"),
    ("esprit", "Spirit", "霊"),
    ("etabli", "Workbench", "作業台"),
    ("étoile", "Star", "星"),
    ("éventail", "Fan", "扇"),
    ("eveil", "Awakening", "目覚め"),
    ("experience", "Experience", "経験値"),
    ("fer", "Iron", "鉄"),
    ("feuillage", "Leaves", "葉"),
    ("feuilles", "Leaf|Leaves", "葉"),
    ("feux d'artifice", "Fireworks", "仕掛け花火"),
    ("fève", "Bean", "豆"),
    ("fiole", "Vial", "小瓶"),
    ("fleche", "Arrow", "矢"),
    ("fleur", "Flower", "花"),
    ("fougère", "Fern", "羊歯"),
    ("four", "Oven", "窯"),
    ("fourneau", "Furnace", "炉"),
    ("fourrure", "Fur", "毛皮"),
    ("foyer", "Hearth", "炉端"),
    ("frai", "Spawn", "卵塊"),
    ("fruit", "Fruit", "果実"),
    ("fusée", "Rocket", "ロケット"),
    ("gabarit", "Template", "型"),
    ("galeries de mine", "Mineshaft", "坑道"),
    ("gerbe", "Sheaf", "稲束"),
    ("glace", "Ice", "氷"),
    ("globe", "Globe", "地球"),
    ("glycine", "Wisteria", "藤"),
    ("graines", "Seed|Seeds", "種"),
    ("grains", "Grain|Grains", "粒"),
    ("grande fougère", "Large Fern", "大きな羊歯"),
    ("grande pousse", "Large Bud", "大きな芽"),
    ("gravier", "Gravel", "砂利"),
    ("gril", "Grill", "焼き網"),
    ("grille", "Grate", "グレート"),
    ("grue", "Crane", "鶴"),
    ("hache", "Axe", "斧"),
    ("haute herbe", "Tall Grass", "背の高い草"),
    ("hautes herbes", "Tall Grass|Tall Grasses", "背の高い草むら"),
    ("herbe", "Grass", "草"),
    ("herbes", "Grass|Grasses", "草むら"),
    ("houe", "Hoe", "鍬"),
    ("humus", "Humus", "腐植土"),
    ("hyphes", "Hyphae", "菌糸"),
    ("immortalité", "Immortality", "不死"),
    ("impulsion", "Impulse", "衝撃"),
    ("jade lilas", "Lilac Jade", "藤色の翡翠"),
    ("jambieres", "Greaves", "脛当て"),
    ("jarre", "Jar", "壺"),
    ("joueur", "Player", "プレイヤー"),
    ("lait", "Milk", "牛乳"),
    ("lance", "Spear", "槍"),
    ("lanceur", "Launcher", "投下器"),
    ("lanterne", "Lantern", "灯籠"),
    ("larme", "Tear", "涙"),
    ("lave", "Lava", "溶岩"),
    ("levier", "Lever", "レバー"),
    ("liane", "Vine", "蔓"),
    ("lichen", "Lichen", "地衣"),
    ("lingot", "Ingot", "インゴット"),
    ("litière", "Litter", "敷き藁"),
    ("livre", "Book", "本"),
    ("locomotive a charbon", "Coal Locomotive", "石炭機関車"),
    ("lotus", "Lotus", "蓮"),
    ("lune", "Moon", "月"),
    ("lycoris", "Lycoris", "彼岸花"),
    ("mailles", "Chain|Chains", "鎖帷子"),
    ("malle", "Chest", "長持"),
    ("manche", "Handle", "柄"),
    ("marches", "Stair|Stairs", "階段"),
    ("marmite", "Pot", "鍋"),
    ("massue", "Club", "棍棒"),
    ("mauvais présage", "Ill Omen", "凶兆"),
    ("métier", "Loom", "機"),
    ("meule", "Grindstone", "砥石"),
    ("minerai", "Ore", "鉱石"),
    ("mosaïque", "Mosaic", "寄木"),
    ("mousse", "Moss", "苔"),
    ("mouton", "Mutton", "羊肉"),
    ("muraille", "Rampart", "城壁"),
    ("muret", "Wall", "塀"),
    ("natte", "Mat", "敷物"),
    ("neige", "Snow", "雪"),
    ("neiges", "Snow|Snows", "雪国"),
    ("nid", "Nest", "巣"),
    ("objet", "Item", "アイテム"),
    ("obsidienne", "Obsidian", "黒曜石"),
    ("oeil", "Eye", "目"),
    ("oeuf", "Egg", "卵"),
    ("oeufs", "Egg|Eggs", "卵"),
    ("or", "Gold", "金"),
    ("os", "Bone", "骨"),
    ("ossements", "Bone|Bones", "骨"),
    ("palissade", "Fence", "柵"),
    ("panda", "Panda", "パンダ"),
    ("papier", "Paper", "紙"),
    ("paroi", "Wall", "壁"),
    ("patte", "Foot", "足"),
    ("peau", "Hide", "皮"),
    ("pêche", "Peach", "桃"),
    ("pelle", "Shovel", "シャベル"),
    ("pepite", "Nugget", "粒金"),
    ("perle", "Pearl", "珠"),
    ("petite pousse", "Small Bud", "小さな芽"),
    ("pétales", "Petal|Petals", "花びら"),
    ("phare", "Beacon", "灯台"),
    ("pied de champignon", "Mushroom Stem", "キノコの柄"),
    ("pierre", "Stone", "石"),
    ("pierres", "Stone|Stones", "石積み"),
    ("pilier", "Pillar", "柱"),
    ("pioche", "Pickaxe", "ツルハシ"),
    ("piquet", "Post", "杭"),
    ("plaines", "Plains", "平原"),
    ("plancher", "Floor", "床"),
    ("planches", "Plank|Planks", "板材"),
    ("plateau de balance", "Balance Plate", "天秤皿"),
    ("plume", "Feather", "羽根"),
    ("poche", "Sac", "袋"),
    ("pomme", "Apple", "林檎"),
    ("porte", "Door", "扉"),
    ("poudre", "Powder", "粉"),
    ("pousse", "Sapling", "苗木"),
    ("pousses", "Sprout|Sprouts", "芽"),
    ("poussoir", "Pusher", "押し出し機"),
    ("racines", "Root|Roots", "根"),
    ("rail", "Rail", "レール"),
    ("rappel", "Recall", "呼び戻し"),
    ("rayon de cire", "Honeycomb", "蜂の巣板"),
    ("relais", "Relay", "中継器"),
    ("remede", "Remedy", "薬"),
    ("répétition", "Repeat", "反復"),
    ("riz", "Rice", "米"),
    ("robe de plumes hagoromo", "Hagoromo Feather Robe", "羽衣"),
    ("roche", "Rock", "岩"),
    ("roche-mère", "Bedrock", "岩盤"),
    ("sable", "Sand", "砂"),
    ("sanctuaire", "Shrine", "社"),
    ("sandales", "Sandal|Sandals", "サンダル"),
    ("sanglier", "Boar", "猪"),
    ("sceau", "Seal", "印"),
    ("seau", "Bucket", "桶"),
    ("selle", "Saddle", "鞍"),
    ("silex", "Flint", "火打石"),
    ("soja", "Soy", "大豆"),
    ("souffle", "Breath", "息吹"),
    ("soupe miso", "Miso Soup", "味噌汁"),
    ("statue", "Statue", "像"),
    ("stele", "Stele", "石碑"),
    ("tambour", "Drum", "太鼓"),
    ("tapis", "Carpet", "敷物"),
    ("tarte", "Pie", "パイ"),
    ("teinture", "Dye", "染料"),
    ("temple", "Temple", "寺院"),
    ("terre", "Dirt", "土"),
    ("tesson", "Sherd", "陶片"),
    ("tête", "Head", "頭"),
    ("the", "Tea", "茶"),
    ("the vert", "Green Tea", "緑茶"),
    ("theier", "Teapot", "急須"),
    ("tige", "Stem", "茎"),
    ("toile", "Web", "糸"),
    ("tourbillon", "Whirl", "渦"),
    ("train", "Train", "列車"),
    ("tranche", "Slice", "切れ"),
    ("trappe", "Trapdoor", "跳ね上げ戸"),
    ("trésor", "Treasure", "宝"),
    ("tremie", "Hopper", "ホッパー"),
    ("tronc", "Log", "丸太"),
    ("vent", "Wind", "風"),
    ("veste", "Tunic", "上着"),
    ("viande", "Meat", "肉"),
    ("village", "Village", "村"),
    ("villageois", "Villager", "村人"),
    ("voile", "Veil", "帳"),
    ("volaille", "Poultry", "鶏肉"),
    ("bordure", "Border", "縁"),
    // Les mots des USA.
    ("balle", "Bale", "俵"),
    ("bardeaux", "Shingle", "こけら板"),
    ("bardeaux de bois", "Wood Shingle", "木のこけら板"),
    ("barque", "Boat", "小舟"),
    ("borax", "Borax", "硼砂"),
    ("cadre", "Frame", "枠"),
    ("calcaire", "Limestone", "石灰岩"),
    ("canneberge", "Cranberry Bush", "クランベリーの株"),
    ("clin", "Clapboard", "下見板"),
    ("clôture", "Picket Fence", "木柵"),
    ("comptoir", "Counter", "カウンター"),
    ("croûte de sel", "Salt Crust", "塩の殻"),
    ("cuivre natif", "Native Copper", "自然銅"),
    ("forge", "Forge", "鍛冶"),
    ("granite", "Granite", "花崗岩"),
    ("grès", "Sandstone", "砂岩の石"),
    ("gypse", "Gypsum", "石膏"),
    ("mur de rondins", "Log Wall", "丸太の壁"),
    ("panneau", "Sign", "標識"),
    ("panneau suspendu", "Hanging Sign", "吊り標識"),
    ("plaque de pression", "Pressure Plate", "感圧板"),
    ("plâtre", "Plaster", "石膏塗り"),
    ("portillon", "Fence Gate", "柵の門"),
    ("stuc", "Stucco", "化粧漆喰"),
    ("suintement de pétrole", "Oil Seep", "石油の染み出し"),
    ("toit d'ardoise", "Slate Roof", "石板葺き屋根"),
    ("tourbe", "Peat", "泥炭"),
    ("tuile ronde", "Barrel Tile", "丸瓦"),
    ("tôle ondulée", "Corrugated Iron", "波板"),
    ("turquoise", "Turquoise", "トルコ石"),
    ("étagère", "Wall Shelf", "壁棚"),
    ("bison", "Bison", "バイソン"),
    ("maïs", "Corn", "玉蜀黍"),
    ("coton", "Cotton", "綿花"),
    ("blé", "Wheat", "小麦粒"),
    ("haricots", "Beans", "隠元豆"),
    ("courge", "Squash", "西洋南瓜"),
    ("tournesol", "Sunflower", "ヒマワリ"),
    ("topinambour", "Sunchoke", "菊芋"),
    ("bœuf", "Beef", "牛肉"),
    ("porc", "Pork", "豚肉"),
    ("dinde", "Turkey Meat", "七面鳥の肉"),
    ("batte", "Bat", "バット"),
    ("dindon", "Turkey", "七面鳥"),
    ("poule", "Hen", "雌鶏"),
    ("cochon", "Pig", "豚"),
    ("vache longhorn", "Longhorn Cow", "長角牛"),
    ("épouvantail", "Scarecrow", "案山子"),
    ("hors-la-loi fantôme", "Ghost Outlaw", "無法者の亡霊"),
    ("feu des marais", "Swamp Light", "沼の怪火"),
    ("mineur fantôme", "Ghost Miner", "坑夫の亡霊"),
    ("habitant", "Townsfolk", "町の住人"),
    ("montagnard", "Alpine Villager", "アルプスの村人"),
    ("mineur", "Miner", "坑夫"),
    // Les mots de la Suisse.
    ("arole", "Swiss Stone Pine", "スイス五葉松"),
    ("asphalte", "Asphalt Lump", "アスファルトの塊"),
    ("banc de traite", "Milking Bench", "搾乳台"),
    ("biscôme", "Biscome", "ビスコーム"),
    ("bureau des guides", "Guides' Office", "山岳案内所"),
    ("carte des cols", "Mountain Pass Map", "峠の地図"),
    ("cerisier", "Wild Cherry", "西洋実桜"),
    // Les arbres du reste du monde, pour la Terre.
    ("palmier", "Palm", "ヤシ"),
    ("acacia", "Acacia", "アカシア"),
    ("baobab", "Baobab", "バオバブ"),
    ("fromager", "Kapok", "カポック"),
    ("eucalyptus", "Eucalyptus", "ユーカリ"),
    ("olivier", "Olive", "オリーブ"),
    ("châtaignier", "Sweet Chestnut", "欧州栗"),
    ("chevalet de forestier", "Forester's Sawhorse", "森番の木挽き台"),
    ("colis postal", "Parcel", "小包"),
    ("colombage", "Half-Timbering", "木骨造"),
    ("conche à chocolat", "Chocolate Conche", "チョコレートの練り機"),
    ("cristal de roche alpin", "Alpine Rock Crystal", "アルプスの水晶"),
    ("crépi blanc", "White Render", "白い漆喰"),
    ("dalles de gneiss", "Gneiss Flagstones", "片麻岩の敷石"),
    ("dentelle", "Lace", "レース"),
    ("épicéa", "Norway Spruce", "欧州唐檜"),
    ("érable sycomore", "Sycamore Maple", "セイヨウカジカエデ"),
    ("établi à gouges", "Carver's Bench", "彫刻の作業台"),
    ("étau à cristaux", "Crystal Vise", "水晶の万力"),
    ("fente à cristaux", "Crystal Cleft", "水晶の割れ目"),
    ("fente à fluorite rose", "Pink Fluorite Cleft", "桃色蛍石の割れ目"),
    ("fente à quartz fumé", "Smoky Quartz Cleft", "煙水晶の割れ目"),
    ("fluorite rose", "Pink Fluorite", "桃色の蛍石"),
    ("four à pain", "Bread Oven", "パン窯"),
    ("franc d'argent", "Silver Franc", "銀貨フラン"),
    ("frêne", "European Ash", "西洋トネリコ"),
    ("gneiss", "Gneiss", "片麻岩"),
    ("gabbro", "Gabbro", "斑れい岩"),
    ("péridotite", "Peridotite", "かんらん岩"),
    ("ringwoodite", "Ringwoodite", "リングウッド石"),
    ("bridgmanite", "Bridgmanite", "ブリッジマン石"),
    ("fer du noyau", "Core Iron", "核の鉄"),
    ("centre de la terre", "Center of the Earth", "地球の中心"),
    ("guichet postal", "Post Office Counter", "郵便の窓口"),
    ("hêtre", "European Beech", "欧州ブナ"),
    ("lentille de cristal", "Crystal Lens", "水晶のレンズ"),
    ("madrier noirci", "Blackened Log Beam", "黒ずんだ角材"),
    ("marbre blanc", "White Marble", "白大理石"),
    ("marbre blanc poli", "Polished White Marble", "磨いた白大理石"),
    ("masque de fête sculpté", "Carved Carnival Mask", "彫った祭りの面"),
    ("mélèze", "European Larch", "欧州カラマツ"),
    ("métier à broder", "Embroidery Frame", "刺繍台"),
    ("molasse", "Molasse", "モラッセ砂岩"),
    ("molasse taillée", "Dressed Molasse", "切りモラッセ砂岩"),
    ("noyer", "Walnut", "胡桃"),
    ("or de filon", "Vein Gold", "山金"),
    ("pain de seigle", "Rye Bread", "ライ麦パン"),
    ("pin sylvestre", "Scots Pine", "欧州赤松"),
    ("pressoir à vin", "Grape Press", "葡萄搾り機"),
    ("quartz fumé", "Smoky Quartz", "煙水晶"),
    ("roche asphaltique", "Asphalt Rock", "アスファルト岩"),
    ("réception d'hôtel", "Hotel Reception", "ホテルの帳場"),
    ("serpentine", "Serpentine", "蛇紋岩"),
    ("sgraffito", "Sgraffito", "掻き落とし壁"),
    ("tavillons", "Larch Shingles", "落葉松のこけら板"),
    ("tilleul", "Linden", "菩提樹"),
    ("toit de cuivre vert", "Green Copper Roof", "緑青の銅屋根"),
    ("tresse au beurre", "Butter Braid", "バターの編みパン"),
    ("tuile plate", "Flat Tile", "平瓦"),
    ("montre laquée", "Lacquered Watch", "漆塗りの時計"),
    ("piolet de l'arête", "Ridge Ice Axe", "稜線のピッケル"),
    ("clochette des cimes", "Summit Bell", "山頂の鈴"),
    ("lanterne de neige", "Snow Lantern", "雪の灯籠"),
    ("boîte à secret", "Puzzle Box", "秘密箱"),
    ("riz gratiné", "Rice Gratin", "ライスグラタン"),
    ("montre de cheminot", "Railwayman's Watch", "鉄道員の時計"),
    ("horloge de gare", "Station Clock", "駅の時計"),
    ("sac de guide", "Guide's Pack", "山岳案内人の背嚢"),
    ("lunettes de neige", "Snow Goggles", "雪眼鏡"),
    ("couverture de refuge", "Hut Blanket", "山小屋の毛布"),
    ("burger au fromage d'alpage", "Alpine Cheeseburger", "アルプのチーズバーガー"),
    ("râtelier paravalanche", "Avalanche Rack", "雪崩止め柵"),
    ("raquettes", "Snowshoes", "かんじき"),
    ("skis", "Skis", "スキー板"),
    ("luge", "Sled", "そり"),
    // Etape 3, eaux et glaces
    ("glace bleue de glacier", "Glacier Blue Ice", "氷河の青氷"),
    ("pont de neige", "Snow Bridge", "雪橋"),
    ("edelweiss", "Edelweiss", "エーデルワイス"),
    ("gentiane bleue", "Blue Gentian", "リンドウ"),
    ("narcisse", "Narcissus", "水仙"),
    ("palmier du tessin", "Windmill Palm", "シュロ"),
];

/// Les adjectifs, qui suivent le nom en français : (français, anglais, japonais écrit devant le nom).
const ADJS: &[(&str, &str, &str)] = &[
    ("américain", "American", "アメリカの"),
    ("suisse", "Swiss", "スイスの"),
    ("japonais", "Japanese", "日本の"),
    ("blanc", "White", "白色の"),
    ("blanche", "White", "白色の"),
    ("bleu", "Blue", "青色の"),
    ("bleue", "Blue", "青色の"),
    ("bleu clair", "Light Blue", "空色の"),
    ("brun", "Brown", "茶色の"),
    ("brune", "Brown", "茶色の"),
    ("cyan", "Cyan", "青緑色の"),
    ("gris", "Gray", "灰色の"),
    ("grise", "Gray", "灰色の"),
    ("gris clair", "Light Gray", "薄灰色の"),
    ("jaune", "Yellow", "黄色の"),
    ("magenta", "Magenta", "赤紫色の"),
    ("noir", "Black", "黒色の"),
    ("noire", "Black", "黒色の"),
    ("orange", "Orange", "橙色の"),
    ("rose", "Pink", "桃色の"),
    ("rouge", "Red", "赤色の"),
    ("vert", "Green", "緑色の"),
    ("verte", "Green", "緑色の"),
    ("vert clair", "Lime", "黄緑色の"),
    ("violet", "Purple", "紫色の"),
    ("violette", "Purple", "紫色の"),
    ("cire", "Waxed", "蝋引きの"),
    ("terni", "Exposed", "曇った"),
    ("patine", "Weathered", "風化した"),
    ("rokusho", "Oxidized", "緑青の"),
    ("cisele", "Chiseled", "模様入りの"),
    ("taille", "Cut", "切り出した"),
    ("taillé", "Cut", "切り出した"),
    ("poli", "Polished", "磨かれた"),
    ("polie", "Polished", "磨かれた"),
    ("lisse", "Smooth", "滑らかな"),
    ("sculpté", "Chiseled", "彫られた"),
    ("sculptée", "Chiseled", "彫られた"),
    ("sculptées", "Chiseled", "彫られた"),
    ("fendues", "Cracked", "ひび割れた"),
    ("fendus", "Cracked", "ひび割れた"),
    ("moussue", "Mossy", "苔むした"),
    ("moussues", "Mossy", "苔むした"),
    ("brut", "Raw", "粗"),
    ("blanchi", "Bleached", "白化した"),
    ("écorcé", "Stripped", "皮を剥いだ"),
    ("écorcée", "Stripped", "皮を剥いだ"),
    ("écorcées", "Stripped", "皮を剥いだ"),
    ("cru", "Raw", "生の"),
    ("crue", "Raw", "生の"),
    ("cuite", "Cooked", "調理された"),
    ("grillé", "Grilled", "焼き"),
    ("grillée", "Grilled", "焼き"),
    ("roti", "Roasted", "丸焼き"),
    ("dore", "Golden", "金の"),
    ("doré", "Golden", "金の"),
    ("dorée", "Golden", "金の"),
    ("sèche", "Dry", "乾いた"),
    ("seche", "Dried", "干した"),
    ("sombre", "Dark", "暗い"),
    ("géant", "Huge", "巨大な"),
    ("scellé", "Sealed", "封印された"),
    ("scellée", "Sealed", "封印された"),
    ("maudite", "Cursed", "呪われた"),
    ("enchante", "Enchanted", "魔法の"),
    ("enduite", "Tipped", "塗られた"),
    ("fermente", "Fermented", "発酵した"),
    ("allume", "Lit", "光る"),
    ("lumineuse", "Glowing", "光る"),
    ("pourpre", "Crimson", "深紅の"),
    ("céleste", "Celestial", "天の"),
    ("célestes", "Celestial", "天の"),
    ("hantée", "Haunted", "憑かれた"),
    ("hanté", "Haunted", "憑かれた"),
    ("bénie", "Blessed", "祝福された"),
    ("gluant", "Sticky", "粘着"),
    ("guetteur", "Watcher", "見張りの"),
    ("tassée", "Packed", "固めた"),
    ("labouree", "Tilled", "耕された"),
    ("noirci", "Blackened", "黒ずんだ"),
    ("vierge", "Blank", "白紙の"),
    ("éclos", "Blooming", "咲いた"),
    ("fermé", "Closed", "閉じた"),
    ("accordé", "Tuned", "調律された"),
    ("pendante", "Hanging", "垂れ下がる"),
    ("nacré", "Pearlescent", "真珠色の"),
    ("ocre", "Ochre", "黄土色の"),
    ("leger", "Light", "軽い"),
    ("lourd", "Heavy", "重い"),
    ("ardente", "Blazing", "灼熱の"),
    ("eclatante", "Splash", "炸裂する"),
    ("boueuses", "Muddy", "泥まみれの"),
    ("aimanté", "Magnetized", "磁化された"),
    ("laque", "Lacquered", "漆塗りの"),
    ("laquees", "Lacquered", "漆塗りの"),
    ("vermillon", "Vermilion", "朱色の"),
    ("pétrifiée", "Petrified", "化石の"),
    ("rossignol", "Nightingale", "鶯張りの"),
    ("gorgé d'eau", "Wet", "濡れた"),
    ("en fleurs", "Flowering", "花咲く"),
    ("en larmes", "Crying", "泣く"),
    ("a fouiller", "Suspicious", "怪しい"),
    ("a ishi-mushi", "Infested", "石虫入りの"),
    ("engloutis", "Sunken", "沈んだ"),
    ("mort", "Dead", "枯れた"),
    ("crème", "Cream", "象牙色の"),
    ("de prairie", "Prairie", "草原の"),
];

/// Les mots japonais en kanji (ou en kana) ; « + » devant : le mot qualifie le nom français qu'il suit (« Cloison
/// shoji », un 障子 + 仕切り), sinon il le remplace (« Hache ono », un 斧).
const KANJI: &[(&str, &str)] = &[
    ("age-buta", "揚げ蓋"),
    ("ai", "藍"),
    ("akagane", "銅"),
    ("akane", "茜"),
    ("akari", "灯り"),
    ("akasagan", "赤砂岩"),
    ("akita-buki", "秋田蕗"),
    ("amamo", "甘藻"),
    ("andon", "行灯"),
    ("anzan-gan", "安山岩"),
    ("aretsuchi", "荒土"),
    ("arita", "有田"),
    ("asagi", "+浅葱"),
    ("ashiba", "足場"),
    ("aso", "阿蘇"),
    ("awa-sango", "泡珊瑚"),
    ("ayashii-jiru", "怪しい汁"),
    ("azami", "薊"),
    ("bajo", "馬鎧"),
    ("baku", "獏"),
    ("beni-renga", "紅煉瓦"),
    ("beni-tengu-take", "紅天狗茸"),
    ("bento", "弁当"),
    ("bokken", "木剣"),
    ("bonbori", "雪洞"),
    ("bonshō", "梵鐘"),
    ("botan", "牡丹"),
    ("cha", "茶"),
    ("chikuonki", "蓄音機"),
    ("chōchin-obake", "提灯お化け"),
    ("chōchin-take", "提灯茸"),
    ("dai", "台"),
    ("daidarabotchi", "だいだらぼっち"),
    ("daihachi", "大八車"),
    ("daikon", "大根"),
    ("daiza", "台座"),
    ("daruma", "達磨"),
    ("densho", "伝書"),
    ("do", "胴"),
    ("dokuro", "髑髏"),
    ("dōjō", "道場"),
    ("dōkyū", "弩弓"),
    ("doro", "泥"),
    ("doro-bushi", "泥武士"),
    ("edamame", "枝豆"),
    ("ema", "絵馬"),
    ("ezu", "絵図"),
    ("ezu-dai", "絵図台"),
    ("fude", "筆"),
    ("fugu", "河豚"),
    ("fuki", "蕗"),
    ("funayūrei", "船幽霊"),
    ("fune", "舟"),
    ("furoshiki", "風呂敷"),
    ("fusuma", "襖"),
    ("futon", "布団"),
    ("funki-ishi", "噴気石"),
    ("fuyodo", "腐葉土"),
    ("gaki", "餓鬼"),
    ("gama", "蝦蟇"),
    ("gama-tōrō", "蝦蟇灯籠"),
    ("gashadokuro", "がしゃどくろ"),
    ("gekka bijin", "月下美人"),
    ("gin-nezu", "銀鼠"),
    ("gofun", "胡粉"),
    ("goza", "茣蓙"),
    ("gunjō", "群青"),
    ("gyoshonin", "魚商人"),
    ("hachi", "鉢"),
    ("hachimitsu", "蜂蜜"),
    ("hagi", "萩"),
    ("haha-goke", "母苔"),
    ("haidate", "佩楯"),
    ("haigoke", "這い苔"),
    ("hakama", "袴"),
    ("hake", "刷毛"),
    ("hanabi", "花火"),
    ("haniwa", "+埴輪"),
    ("hanko", "判子"),
    ("hata", "旗"),
    ("hataori", "+機織り"),
    ("hi-sango", "緋珊瑚"),
    ("hibiki", "響"),
    ("hidama", "火玉"),
    ("higuma", "羆"),
    ("himawari", "向日葵"),
    ("hinagata", "雛形"),
    ("hinoki", "檜"),
    ("hiraishin", "避雷針"),
    ("hitodama", "+人魂"),
    ("hoko", "鉾"),
    ("hōi-ban", "方位盤"),
    ("hōkai-seki", "崩壊石"),
    ("hone-uma", "骨馬"),
    ("horagai", "法螺貝"),
    ("hoshi-momen", "星木綿"),
    ("hotaru", "+蛍"),
    ("hotaru-ika", "蛍烏賊"),
    ("hotaru-tokonoma", "蛍床の間"),
    ("hotaru-ya", "蛍屋"),
    ("hotarubukuro", "蛍袋"),
    ("hozuki", "鬼灯"),
    ("ika", "烏賊"),
    ("ikada", "筏"),
    ("inoshishi", "猪"),
    ("inoshishi-bito", "猪人"),
    ("inoshishi-musha", "猪武者"),
    ("iō", "硫黄"),
    ("iō-ishi", "硫黄石"),
    ("iō-mochi", "硫黄餅"),
    ("io-mochi", "硫黄餅"),
    ("iō-toge", "硫黄棘"),
    ("irori", "囲炉裏"),
    ("iruka", "海豚"),
    ("ishi-mushi", "石虫"),
    ("ishigaki", "石垣"),
    ("ishikiri-dai", "石切台"),
    ("ittan-momen", "一反木綿"),
    ("jishaku-ishi", "磁石"),
    ("jorōgumo", "女郎蜘蛛"),
    ("jūbako", "重箱"),
    ("kabocha", "南瓜"),
    ("kabocha-chochin", "南瓜提灯"),
    ("kabu", "蕪"),
    ("kabu-jiru", "蕪汁"),
    ("kabuto", "兜"),
    ("kaede", "楓"),
    ("kagami-mochi", "鏡餅"),
    ("kagaribibana", "篝火花"),
    ("kage-shōji", "影障子"),
    ("kaimen", "海綿"),
    ("kajiba", "鍛冶場"),
    ("kakejiku", "掛軸"),
    ("kaki", "柿"),
    ("kakine", "垣根"),
    ("kakitsubata", "杜若"),
    ("kama", "鎌"),
    ("kamado", "竈"),
    ("kamaitachi", "鎌鼬"),
    ("kamoshika", "羚羊"),
    ("kanban", "看板"),
    ("kappa", "河童"),
    ("karakuri", "+からくり"),
    ("kare-bushi", "枯武士"),
    ("kareshiba", "枯芝"),
    ("kasa", "笠"),
    ("kaseki-ita", "化石板"),
    ("katagami", "型紙"),
    ("katana", "刀"),
    ("kawara", "瓦"),
    ("kaya", "茅"),
    ("kaze", "風"),
    ("kazari", "飾り"),
    ("kazedama", "風玉"),
    ("kekkai", "結界"),
    ("kendai", "見台"),
    ("keyaki", "欅"),
    ("kido", "木戸"),
    ("kikansha", "機関車"),
    ("kiba", "牙"),
    ("kiku", "菊"),
    ("kikyō", "桔梗"),
    ("kin-ringo", "金林檎"),
    ("kinchaku", "巾着"),
    ("kinoko-jiru", "茸汁"),
    ("kinshi", "菌糸"),
    ("kiso", "木曽"),
    ("kitsune", "狐"),
    ("kitsune-tsuki", "狐憑き"),
    ("koban", "小判"),
    ("kodama", "木霊"),
    ("kofun", "古墳"),
    ("koke-shika", "苔鹿"),
    ("kokemomo", "苔桃"),
    ("kombu", "昆布"),
    ("komori", "蝙蝠"),
    ("konayuki", "粉雪"),
    ("koshi", "格子"),
    ("kuchinashi", "梔子"),
    ("kuda-sango", "管珊瑚"),
    ("kūhaku", "空白"),
    ("kumiki", "組木"),
    ("kunai", "苦無"),
    ("kura", "蔵"),
    ("kuraoni", "蔵鬼"),
    ("kurayami", "暗闇"),
    ("kurenai", "+紅"),
    ("kuro-higanbana", "黒彼岸花"),
    ("kuro-renga", "黒煉瓦"),
    ("kuromitsu", "黒蜜"),
    ("kusari", "鎖"),
    ("kusare-uma", "腐れ馬"),
    ("kusu", "楠"),
    ("kusudama", "薬玉"),
    ("kuwa", "鍬"),
    ("kyudo", "弓道"),
    ("maizōkin", "埋蔵金"),
    ("maki-e", "蒔絵"),
    ("makimono", "巻物"),
    ("makura-gaeshi", "枕返し"),
    ("masu", "枡"),
    ("matsu", "松"),
    ("meirei-ban", "命令盤"),
    ("meirei-guruma", "命令車"),
    ("mejiro", "目白"),
    ("mikage-ishi", "御影石"),
    ("mimi-goke", "耳苔"),
    ("miso", "味噌"),
    ("mitsubachi", "蜜蜂"),
    ("mitsudomoe", "三つ巴"),
    ("mitsuro", "蜜蝋"),
    ("mizuame", "水飴"),
    ("mochi", "餅"),
    ("moegi", "萌黄"),
    ("momo", "桃"),
    ("momo-sango", "桃珊瑚"),
    ("mōsen", "毛氈"),
    ("murasaki", "紫"),
    ("nabe", "鍋"),
    ("nadeshiko", "撫子"),
    ("nafuda", "名札"),
    ("naginata", "薙刀"),
    ("nazuna", "薺"),
    ("nejire-zuru", "捩れ蔓"),
    ("nebari", "粘り土"),
    ("neko", "猫"),
    ("nendo", "粘土"),
    ("nettaigyo", "熱帯魚"),
    ("nezumi", "鼠"),
    ("nio", "仁王"),
    ("nobana", "野花"),
    ("nobori", "幟"),
    ("nobushi", "野武士"),
    ("nojigiku", "野路菊"),
    ("nori", "海苔"),
    ("noroi-guruma", "呪い車"),
    ("o-shachihoko", "大鯱"),
    ("ochiba", "落ち葉"),
    ("ofuda", "+御札"),
    ("ōkami", "狼"),
    ("okami", "狼"),
    ("ōkubi", "大首"),
    ("omamori", "御守"),
    ("oni", "鬼"),
    ("onibi", "鬼火"),
    ("onigiri", "御握り"),
    ("oniyuri", "鬼百合"),
    ("onmyo", "+陰陽"),
    ("ono", "斧"),
    ("onmyōji", "陰陽師"),
    ("orochi", "大蛇"),
    ("ōsanshōuo", "大山椒魚"),
    ("otamajakushi", "御玉杓子"),
    ("ōya-ishi", "大谷石"),
    ("raba", "騾馬"),
    ("rakuda", "駱駝"),
    ("raku", "楽焼"),
    ("reiseki", "+霊石"),
    ("reishi", "霊芝"),
    ("rekōdo", "レコード"),
    ("roba", "驢馬"),
    ("rōnin", "浪人"),
    ("rōsoku", "蝋燭"),
    ("ryugu", "竜宮"),
    ("ryūgū", "竜宮"),
    ("ryūgū-jō", "竜宮城"),
    ("ryujin", "竜神"),
    ("saba", "鯖"),
    ("saboten", "仙人掌"),
    ("sagan", "砂岩"),
    ("sake", "鮭"),
    ("sakebi-goke", "叫び苔"),
    ("sakura", "桜"),
    ("sanzoku", "山賊"),
    ("saru-no-koshikake", "猿の腰掛"),
    ("sasa", "笹"),
    ("sasayaki-goke", "囁き苔"),
    ("sasayaki-suji", "囁き筋"),
    ("satokibi", "砂糖黍"),
    ("satsuki", "皐月"),
    ("sawari", "障り"),
    ("sazae", "栄螺"),
    ("sazae-oni", "栄螺鬼"),
    ("sekiei", "石英"),
    ("senryoku-gan", "閃緑岩"),
    ("senzankō", "穿山甲"),
    ("shachihoko", "鯱"),
    ("shakujō", "錫杖"),
    ("shakuyaku", "芍薬"),
    ("shichirin", "七輪"),
    ("shidare-zuru", "枝垂れ蔓"),
    ("shiitake", "椎茸"),
    ("shikigami", "式神"),
    ("shikkui", "漆喰"),
    ("shimenawa", "注連縄"),
    ("shinkansen", "新幹線"),
    ("shinsha", "辰砂"),
    ("shirabe-bō", "調べ棒"),
    ("shirakaba", "白樺"),
    ("shirayuri", "白百合"),
    ("shirushi", "印"),
    ("shodana", "書棚"),
    ("shoji", "+障子"),
    ("shōnyū", "鍾乳"),
    ("sora", "空"),
    ("su-bako", "巣箱"),
    ("sugi", "杉"),
    ("suika", "西瓜"),
    ("suishō", "水晶"),
    ("sumi", "墨"),
    ("sumi-ishi", "墨石"),
    ("suna-oni", "砂鬼"),
    ("suneate", "脛当"),
    ("sushi", "寿司"),
    ("susuki", "薄"),
    ("suzuran", "鈴蘭"),
    ("taiko", "太鼓"),
    ("tama", "玉"),
    ("tama-mushi", "玉虫"),
    ("tamagoyaki", "卵焼き"),
    ("tamahagane", "玉鋼"),
    ("tana", "棚"),
    ("tanpopo", "蒲公英"),
    ("tansu", "箪笥"),
    ("tanto", "短刀"),
    ("tanuki", "狸"),
    ("taru", "樽"),
    ("tatami", "畳"),
    ("tatara", "踏鞴"),
    ("tatari-gami", "祟り神"),
    ("tate", "盾"),
    ("tetsubo", "鉄棒"),
    ("tofu", "豆腐"),
    ("toishi", "砥石"),
    ("tokiwa", "常盤"),
    ("tokkuri", "徳利"),
    ("tokonoma", "床の間"),
    ("tōmegane", "遠眼鏡"),
    ("torii", "鳥居"),
    ("tōrō", "灯籠"),
    ("tsubaki", "椿"),
    ("tsuchigumo", "土蜘蛛"),
    ("tsukimono", "憑き物"),
    ("tsuna", "綱"),
    ("tsuno-sango", "角珊瑚"),
    ("tsuri-dōrō", "釣灯籠"),
    ("tsuri-doro", "釣灯籠"),
    ("tsuta", "蔦"),
    ("tsutsuji", "躑躅"),
    ("uma", "馬"),
    ("umi-hotaru", "海蛍"),
    ("umi-no-kokoro", "海の心"),
    ("umigame", "海亀"),
    ("urushi", "漆"),
    ("usagi", "兎"),
    ("ushi-oni", "牛鬼"),
    ("utsubokazura", "靫葛"),
    ("uzumaki", "渦巻"),
    ("wadokei", "和時計"),
    ("wanyūdō", "輪入道"),
    ("wara", "藁"),
    ("wara-ningyō", "藁人形"),
    ("waraji", "草鞋"),
    ("warabi", "蕨"),
    ("washi", "和紙"),
    ("ya", "矢"),
    ("yagi", "山羊"),
    ("yakitori", "焼き鳥"),
    ("yakuen", "+薬園"),
    ("yama-inoshishi", "山猪"),
    ("yamagata", "山形"),
    ("yamaneko", "山猫"),
    ("yamauba", "山姥"),
    ("yanagi", "柳"),
    ("yari", "槍"),
    ("yashiki", "屋敷"),
    ("yogan-gani", "溶岩蟹"),
    ("yōgan-nuppeppō", "溶岩ぬっぺっぽう"),
    ("yomi", "黄泉"),
    ("yoroi-kake", "鎧掛け"),
    ("yuki-bushi", "雪武士"),
    ("yuki-daruma", "雪達磨"),
    ("yumi", "弓"),
    ("yumi-shi", "弓師"),
    ("yūrei", "幽霊"),
    ("zabuton", "座布団"),
    ("zenmai", "薇"),
    ("nuppeppō", "ぬっぺっぽう"),
    ("kesaran-pasaran", "けさらんぱさらん"),
];

/// Les noms entiers qui ne se lisent pas mot à mot.
const WHOLE: &[(&str, &str, &str)] = &[
    // Le vrai courant (docs/plan-science.md).
    ("fil de cuivre", "Copper Wire", "銅線"),
    ("batterie au plomb", "Lead-Acid Battery", "鉛蓄電池"),
    ("voyant", "Indicator Light", "表示灯"),
    ("relais", "Relay", "継電器"),
    ("relais à contact de repos", "Normally Closed Relay", "常閉継電器"),
    ("panneau solaire", "Solar Panel", "太陽電池パネル"),
    ("rail électrique", "Electric Rail", "電気レール"),
    ("blende", "Sphalerite", "閃亜鉛鉱"),
    ("blende qui luit", "Glowing Sphalerite", "光る閃亜鉛鉱"),
    ("poudre de zinc", "Zinc Powder", "亜鉛の粉"),
    ("atelier de montage", "Assembly Workshop", "組み立て台"),
    ("vieille tringlerie", "Old Linkage", "古い鉄の連結棒"),
    ("pièce", "Part", "部品"),
    ("multimètre", "Multimeter", "マルチメーター"),
    ("tour d'horloger", "Watchmaker's Lathe", "時計師の旋盤"),
    ("centre d'usinage", "Machining Center", "マシニングセンタ"),
    ("graveuse de cartes", "Board Etcher", "基板製造機"),
    ("aligneur de masques", "Mask Aligner", "マスクアライナー"),
    ("scanner à immersion", "Immersion Scanner", "液浸スキャナー"),
    ("scanner euv", "EUV Scanner", "極端紫外線スキャナー"),
    ("presse à pneus géants", "Giant Tire Press", "巨大タイヤ成形機"),
    ("fonderie", "Foundry", "鋳造所"),
    ("chantier naval", "Shipyard", "造船所"),
    ("châssis de machine", "Machine Frame", "機械の架台"),
    ("ouvrage", "Build", "作品"),
    ("analyseur", "Analyzer", "分析計"),
    ("oscilloscope", "Oscilloscope", "オシロスコープ"),
    ("clé de mécanicien", "Mechanic's Spanner", "整備士のスパナ"),
    ("courroie", "Drive Belt", "伝動ベルト"),
    ("brouette", "Wheelbarrow", "一輪車"),
    ("charrette à bras", "Handcart", "人力荷車"),
    ("lot de matière", "Batch of Matter", "材料の山"),
    // Les betes du reste du monde (lot J1 du plan de la Terre).
    ("lion", "Lion", "ライオン"),
    ("éléphant", "Elephant", "ゾウ"),
    ("girafe", "Giraffe", "キリン"),
    ("zèbre", "Zebra", "シマウマ"),
    ("gnou", "Wildebeest", "ヌー"),
    ("gazelle", "Gazelle", "ガゼル"),
    ("hippopotame", "Hippopotamus", "カバ"),
    ("autruche", "Ostrich", "ダチョウ"),
    ("rhinocéros", "Rhinoceros", "サイ"),
    ("gorille", "Gorilla", "ゴリラ"),
    ("tigre", "Tiger", "トラ"),
    ("yack", "Yak", "ヤク"),
    ("chameau", "Camel", "フタコブラクダ"),
    ("bouquetin", "Ibex", "アイベックス"),
    ("sanglier d'europe", "Eurasian Wild Boar", "ヨーロッパイノシシ"),
    ("cerf élaphe", "Red Deer", "アカシカ"),
    ("renne", "Reindeer", "トナカイ"),
    ("ours blanc", "Polar Bear", "ホッキョクグマ"),
    ("jaguar", "Jaguar", "ジャガー"),
    ("vigogne", "Vicuña", "ビクーニャ"),
    ("capybara", "Capybara", "カピバラ"),
    ("tapir", "Tapir", "バク"),
    ("nandou", "Rhea", "レア"),
    ("ara", "Macaw", "コンゴウインコ"),
    ("kangourou", "Kangaroo", "カンガルー"),
    ("émeu", "Emu", "エミュー"),
    ("koala", "Koala", "コアラ"),
    ("kiwi", "Kiwi", "キーウィ"),
    ("manchot", "Penguin", "ペンギン"),
    ("phoque", "Seal", "アザラシ"),
    ("crocodile", "Crocodile", "クロコダイル"),
    // La ferme de la Suisse (plan Suisse, lots B1, B4 et M5).
    ("vache brune", "Brown Swiss Cow", "ブラウンスイス牛"),
    ("vache tachetée", "Spotted Cow", "まだら牛"),
    ("vache d'hérens", "Herens Cow", "エランス牛"),
    ("chèvre à col noir", "Blackneck Goat", "首黒山羊"),
    ("mouton nez-noir", "Blacknose Sheep", "鼻黒羊"),
    ("laine de nez-noir", "Blacknose Wool", "鼻黒羊の羊毛"),
    ("seau de lait de plaine", "Lowland Milk Bucket", "平地の牛乳桶"),
    ("seau de lait de montagne", "Mountain Milk Bucket", "山の牛乳桶"),
    ("seau de lait d'alpage", "Alpine Milk Bucket", "高原の牛乳桶"),
    ("présure", "Rennet", "レンネット"),
    ("lait emprésuré de plaine", "Renneted Lowland Milk", "平地の凝乳液"),
    ("lait emprésuré de montagne", "Renneted Mountain Milk", "山の凝乳液"),
    ("lait emprésuré d'alpage", "Renneted Alpine Milk", "高原の凝乳液"),
    ("caillé de plaine", "Lowland Curds", "平地の凝乳"),
    ("caillé de montagne", "Mountain Curds", "山の凝乳"),
    ("caillé d'alpage", "Alpine Curds", "高原の凝乳"),
    ("chaudron de cuivre", "Copper Cauldron", "銅の大釜"),
    ("presse à fromage", "Cheese Press", "チーズ圧搾機"),
    ("étagère de cave", "Cellar Shelf", "熟成庫の棚"),
    ("pâte molle fraîche", "Fresh Soft Cheese Wheel", "新しい軟質チーズ"),
    ("pâte molle jeune", "Young Soft Cheese", "若い軟質チーズ"),
    ("pâte molle mi-vieille", "Half-Aged Soft Cheese", "半熟成の軟質チーズ"),
    ("pâte molle vieille", "Aged Soft Cheese", "熟成した軟質チーズ"),
    ("fromage à racler frais", "Fresh Raclette Wheel", "新しいラクレット"),
    ("fromage à racler jeune", "Young Raclette", "若いラクレット"),
    ("fromage à racler mi-vieux", "Half-Aged Raclette", "半熟成のラクレット"),
    ("fromage à racler vieux", "Aged Raclette", "熟成したラクレット"),
    ("meule d'alpage fraîche", "Fresh Alpine Wheel", "新しい高原チーズ"),
    ("meule d'alpage jeune", "Young Alpine Cheese", "若い高原チーズ"),
    ("meule d'alpage mi-vieille", "Half-Aged Alpine Cheese", "半熟成の高原チーズ"),
    ("meule d'alpage vieille", "Aged Alpine Cheese", "熟成した高原チーズ"),
    ("betterave", "Beet", "ビーツ"),
    ("graines de betterave", "Beet Seeds", "ビーツの種"),
    ("oignon", "Onion", "玉葱"),
    ("fibre de lin", "Flax Fiber", "亜麻の繊維"),
    ("graines de lin", "Flaxseed", "亜麻の種"),
    ("grains d'orge", "Barley Grains", "大麦の粒"),
    ("grains d'épeautre", "Spelt Grains", "スペルト小麦の粒"),
    ("grains de seigle", "Rye Grains", "ライ麦の粒"),
    ("bouton de glycine céleste", "Celestial Wisteria Bud", "天の藤の蕾"),
    ("ema d'invocation", "Summoning Ema", "召喚の絵馬"),
    ("kabocha sculptee", "Carved Kabocha", "くり抜かれた南瓜"),
    ("riz cuit", "Cooked Rice", "ご飯"),
    ("viande cuite", "Cooked Meat", "焼いた肉"),
    ("glace bleue aogōri", "Aogōri Blue Ice", "青氷"),
    ("sable de fer satetsu", "Satetsu Iron Sand", "砂鉄"),
    ("terre cuite suyaki", "Suyaki Terracotta", "素焼き"),
    ("neige poudreuse konayuki", "Konayuki Powder Snow", "粉雪"),
    ("buisson mort kareki", "Kareki Dead Bush", "枯れ木"),
    ("tuile kawara", "Kawara Tile", "瓦"),
    ("tuiles kawara", "Kawara Tiles", "瓦屋根"),
    ("demi-tuiles kawara", "Kawara Tile Slab", "瓦屋根のハーフブロック"),
    ("pente de toit kawara", "Kawara Roof Slope", "瓦屋根の傾斜"),
    ("muret de tuiles kawara", "Kawara Tile Wall", "瓦屋根の塀"),
    ("daihachi-entonnoir", "Hopper Daihachi", "ホッパー付きの大八車"),
    ("daihachi a poudre", "Daihachi with Powder", "火薬付きの大八車"),
    ("samouraï squelette", "Skeleton Samurai", "骸骨武者"),
    ("kusare-ōmugai", "Kusare-ōmugai", "腐れ大蛤"),
    ("sango-ōmugai", "Sango-ōmugai", "珊瑚大蛤"),
    ("ōmugai", "Ōmugai", "大蛤"),
    ("miira-rakuda", "Miira-rakuda", "木乃伊駱駝"),
    // Les animaux de la vraie Terre.
    ("addax", "Addax", "アダックス"),
    ("albatros hurleur", "Wandering Albatross", "ワタリアホウドリ"),
    ("anaconda", "Anaconda", "アナコンダ"),
    ("baleine bleue", "Blue Whale", "シロナガスクジラ"),
    ("bec-en-sabot", "Shoebill", "ハシビロコウ"),
    ("buffle d'Afrique", "African Buffalo", "アフリカスイギュウ"),
    ("bœuf musqué", "Muskox", "ジャコウウシ"),
    ("cacatoès", "Cockatoo", "オウム"),
    ("cachalot", "Sperm Whale", "マッコウクジラ"),
    ("calao", "Hornbill", "サイチョウ"),
    ("caméléon", "Chameleon", "カメレオン"),
    ("casoar", "Cassowary", "ヒクイドリ"),
    ("cerf axis", "Axis Deer", "アクシスジカ"),
    ("cheval de Przewalski", "Przewalski's Horse", "モウコノウマ"),
    ("chimpanzé", "Chimpanzee", "チンパンジー"),
    ("cobra", "Cobra", "コブラ"),
    ("condor des Andes", "Andean Condor", "コンドル"),
    ("corbeau", "Raven", "ワタリガラス"),
    ("dendrobate", "Poison Dart Frog", "ヤドクガエル"),
    ("diable de Tasmanie", "Tasmanian Devil", "タスマニアデビル"),
    ("dragon de Komodo", "Komodo Dragon", "コモドオオトカゲ"),
    ("dugong", "Dugong", "ジュゴン"),
    ("entelle", "Gray Langur", "ハヌマンラングール"),
    ("fennec", "Fennec Fox", "フェネック"),
    ("flamant rose", "Flamingo", "フラミンゴ"),
    ("gavial", "Gharial", "ガビアル"),
    ("glouton", "Wolverine", "クズリ"),
    ("goéland", "Seagull", "カモメ"),
    ("grand requin blanc", "Great White Shark", "ホホジロザメ"),
    ("guanaco", "Guanaco", "グアナコ"),
    ("guépard", "Cheetah", "チーター"),
    ("gélada", "Gelada", "ゲラダヒヒ"),
    ("harfang des neiges", "Snowy Owl", "シロフクロウ"),
    ("hyène tachetée", "Spotted Hyena", "ブチハイエナ"),
    ("hérisson", "Hedgehog", "ハリネズミ"),
    ("kéa", "Kea", "ミヤマオウム"),
    ("loup à crinière", "Maned Wolf", "タテガミオオカミ"),
    ("lycaon", "African Wild Dog", "リカオン"),
    ("léopard", "Leopard", "ヒョウ"),
    ("macaque", "Macaque", "マカク"),
    ("macareux", "Puffin", "ニシツノメドリ"),
    ("maki catta", "Ring-tailed Lemur", "ワオキツネザル"),
    ("mamba noir", "Black Mamba", "ブラックマンバ"),
    ("manchot Adélie", "Adelie Penguin", "アデリーペンギン"),
    ("manchot de Magellan", "Magellanic Penguin", "マゼランペンギン"),
    ("manchot du Cap", "African Penguin", "ケープペンギン"),
    ("mandrill", "Mandrill", "マンドリル"),
    ("moloch", "Thorny Devil", "モロクトカゲ"),
    ("monstre de Gila", "Gila Monster", "アメリカドクトカゲ"),
    ("morpho bleu", "Blue Morpho", "モルフォチョウ"),
    ("morse", "Walrus", "セイウチ"),
    ("narval", "Narwhal", "イッカク"),
    ("nilgaut", "Nilgai", "ニルガイ"),
    ("onagre", "Onager", "オナガー"),
    ("ornithorynque", "Platypus", "カモノハシ"),
    ("orque", "Orca", "シャチ"),
    ("oryx d'Arabie", "Arabian Oryx", "アラビアオリックス"),
    ("oryx gazelle", "Gemsbok", "ゲムズボック"),
    ("ours lippu", "Sloth Bear", "ナマケグマ"),
    ("ours à lunettes", "Spectacled Bear", "メガネグマ"),
    ("panda roux", "Red Panda", "レッサーパンダ"),
    ("panthère des neiges", "Snow Leopard", "ユキヒョウ"),
    ("paradisier", "Bird of Paradise", "フウチョウ"),
    ("paresseux", "Sloth", "ナマケモノ"),
    ("phacochère", "Warthog", "イボイノシシ"),
    ("phoque du Baïkal", "Baikal Seal", "バイカルアザラシ"),
    ("pieuvre", "Octopus", "タコ"),
    ("renard polaire", "Arctic Fox", "ホッキョクギツネ"),
    ("requin-baleine", "Whale Shark", "ジンベエザメ"),
    ("rhinopithèque", "Snub-nosed Monkey", "キンシコウ"),
    ("saïga", "Saiga", "サイガ"),
    ("serpentaire", "Secretary Bird", "ヘビクイワシ"),
    ("singe hurleur", "Howler Monkey", "ホエザル"),
    ("springbok", "Springbok", "スプリングボック"),
    ("suricate", "Meerkat", "ミーアキャット"),
    ("tamanoir", "Giant Anteater", "オオアリクイ"),
    ("tortue géante", "Giant Tortoise", "ゾウガメ"),
    ("toucan", "Toucan", "オオハシ"),
    ("vautour", "Vulture", "ハゲワシ"),
    ("wombat", "Wombat", "ウォンバット"),
    ("échidné", "Echidna", "ハリモグラ"),
    ("éléphant de mer", "Elephant Seal", "ゾウアザラシ"),
    // Les plantes de la vraie Terre.
    ("coquelicot", "Field Poppy", "雛芥子"),
    ("bleuet", "Cornflower", "矢車菊"),
    ("grande marguerite", "Oxeye Daisy", "フランス菊"),
    ("trèfle des prés", "Red Clover", "赤詰草"),
    ("bouton-d'or", "Buttercup", "金鳳花"),
    ("bruyère", "Heather", "エリカ"),
    ("ajonc", "Gorse", "針金雀枝"),
    ("lavande", "Lavender", "ラベンダー"),
    ("ciste", "Rockrose", "ゴジアオイ"),
    ("sauge sauvage", "Wild Sage", "セージ"),
    ("digitale", "Foxglove", "ジギタリス"),
    ("épilobe", "Fireweed", "柳蘭"),
    ("primevère", "Primrose", "桜草"),
    ("violette", "Wild Violet", "菫"),
    ("anémone des bois", "Wood Anemone", "一輪草"),
    ("tulipe sauvage", "Wild Tulip", "チューリップ"),
    ("protée", "Protea", "プロテア"),
    ("aloès", "Aloe", "アロエ"),
    ("euphorbe cierge", "Candelabra Spurge", "ユーフォルビア"),
    ("oiseau de paradis", "Crane Flower", "極楽鳥花"),
    ("héliconia", "Heliconia", "ヘリコニア"),
    ("broméliacée", "Bromeliad", "アナナス"),
    ("orchidée sauvage", "Wild Orchid", "野生蘭"),
    ("philodendron", "Philodendron", "フィロデンドロン"),
    ("bananier sauvage", "Wild Banana", "芭蕉"),
    ("gingembre rouge", "Red Ginger", "赤花月桃"),
    ("spinifex", "Spinifex", "スピニフェックス"),
    ("banksia", "Banksia", "バンクシア"),
    ("grévillée", "Grevillea", "グレビレア"),
    ("patte-de-kangourou", "Kangaroo Paw", "カンガルーポー"),
    ("lin des maoris", "New Zealand Flax", "入才蘭"),
    ("stipe plumeuse", "Feather Grass", "羽茅"),
    ("herbe de la pampa", "Pampas Grass", "パンパスグラス"),
    ("lobélie géante", "Giant Lobelia", "大ロベリア"),
    ("puya", "Puya", "プヤ"),
    ("saxifrage", "Saxifrage", "雪の下"),
    ("linaigrette", "Cottongrass", "綿菅"),
    ("dryade", "Mountain Avens", "長之助草"),
    ("silène", "Campion", "シレネ"),
    ("yareta", "Yareta", "ヤレータ"),
    ("welwitschia", "Welwitschia", "奇想天外"),
    ("rose du désert", "Desert Rose", "砂漠の薔薇"),
    ("papyrus", "Papyrus", "パピルス"),
    ("hibiscus", "Hibiscus", "ハイビスカス"),
    ("créosotier", "Creosote Bush", "クレオソート"),
    ("salicorne", "Glasswort", "厚岸草"),
    ("oyat", "Beach Grass", "浜麦"),
    ("asphodèle", "Asphodel", "アスフォデル"),
    ("verge d'or", "Goldenrod", "秋の麒麟草"),
    ("aster sauvage", "Wild Aster", "野紺菊"),
    ("asclépiade", "Milkweed", "唐綿"),
    ("ail sauvage", "Wild Garlic", "行者大蒜"),
    ("immortelle", "Everlasting Daisy", "麦藁菊"),
    // Les richesses du sous-sol de la vraie Terre.
    ("roche à cristaux blancs", "White Crystal Rock", "白い結晶の岩"),
    ("roche à cristaux jaunes", "Yellow Crystal Rock", "黄色い結晶の岩"),
    ("roche à cristaux rouges", "Red Crystal Rock", "赤い結晶の岩"),
    ("roche à cristaux verts", "Green Crystal Rock", "緑の結晶の岩"),
    ("roche à cristaux bleus", "Blue Crystal Rock", "青い結晶の岩"),
    ("roche à cristaux violets", "Purple Crystal Rock", "紫の結晶の岩"),
    ("roche à cristaux sombres", "Dark Crystal Rock", "黒い結晶の岩"),
    ("roche à cristaux métalliques", "Metallic Crystal Rock", "金属結晶の岩"),
    ("laboratoire", "Laboratory", "化学実験台"),
    ("minerai d'argent", "Silver Ore", "銀鉱石"),
    ("minerai d'étain", "Tin Ore", "錫鉱石"),
    ("minerai de plomb", "Lead Ore", "鉛鉱石"),
    ("minerai de zinc", "Zinc Ore", "亜鉛鉱石"),
    ("minerai de nickel", "Nickel Ore", "ニッケル鉱石"),
    ("minerai de cobalt", "Cobalt Ore", "コバルト鉱石"),
    ("minerai de chrome", "Chromium Ore", "クロム鉱石"),
    ("minerai de platine", "Platinum Ore", "白金鉱石"),
    ("minerai de titane", "Titanium Ore", "チタン鉱石"),
    ("minerai de tungstène", "Tungsten Ore", "タングステン鉱石"),
    ("minerai de molybdène", "Molybdenum Ore", "モリブデン鉱石"),
    ("minerai de manganèse", "Manganese Ore", "マンガン鉱石"),
    ("minerai de vanadium", "Vanadium Ore", "バナジウム鉱石"),
    ("minerai de niobium", "Niobium Ore", "ニオブ鉱石"),
    ("minerai de tantale", "Tantalum Ore", "タンタル鉱石"),
    ("minerai d'antimoine", "Antimony Ore", "アンチモン鉱石"),
    ("minerai de lithium", "Lithium Ore", "リチウム鉱石"),
    ("minerai d'uranium", "Uranium Ore", "ウラン鉱石"),
    ("minerai de terres rares", "Rare Earth Ore", "希土鉱石"),
    ("bauxite", "Bauxite", "ボーキサイト"),
    ("couche de phosphate", "Phosphate Bed", "燐酸塩の層"),
    ("couche de potasse", "Potash Bed", "カリ塩の層"),
    ("minerai de soufre", "Sulfur Ore", "硫黄鉱石"),
    ("minerai de graphite", "Graphite Ore", "黒鉛鉱石"),
    ("filon de spath fluor", "Fluorspar Vein", "蛍石の脈"),
    ("minerai de barytine", "Barite Ore", "重晶石鉱石"),
    ("minerai de magnésite", "Magnesite Ore", "菱苦土石鉱石"),
    ("minerai de mica", "Mica Ore", "雲母鉱石"),
    ("couche de talc", "Talc Bed", "滑石の層"),
    ("couche de kaolin", "Kaolin Bed", "陶土の層"),
    ("minerai d'amiante", "Asbestos Ore", "石綿鉱石"),
    ("minerai de zircon", "Zircon Ore", "ジルコン鉱石"),
    ("minerai de béryl", "Beryl Ore", "緑柱石鉱石"),
    ("minerai de cinabre", "Cinnabar Ore", "辰砂鉱石"),
    ("gangue d'émeraude", "Emerald Ore", "翠玉鉱石"),
    ("gangue de rubis", "Ruby Ore", "紅玉鉱石"),
    ("gangue de saphir", "Sapphire Ore", "青玉鉱石"),
    ("gangue d'opale", "Opal Ore", "蛋白石鉱石"),
    ("gangue de jade", "Jade Ore", "翡翠鉱石"),
    ("gangue d'améthyste", "Amethyst Ore", "紫石英鉱石"),
    ("gangue de topaze", "Topaz Ore", "黄玉鉱石"),
    ("gangue de grenat", "Garnet Ore", "柘榴石鉱石"),
    ("grès pétrolifère", "Oil Sandstone", "含油砂岩"),
    ("grès gazier", "Gas Sandstone", "含ガス砂岩"),
    ("sable bitumineux", "Oil Sand", "油砂"),
    ("schiste bitumineux", "Oil Shale", "油頁岩"),
    ("hydrate de méthane", "Methane Hydrate", "メタン氷"),
    ("bloc d'argent", "Silver Block", "銀のブロック"),
    ("bloc d'étain", "Tin Block", "錫のブロック"),
    ("bloc de plomb", "Lead Block", "鉛のブロック"),
    ("bloc de zinc", "Zinc Block", "亜鉛のブロック"),
    ("bloc de nickel", "Nickel Block", "ニッケルのブロック"),
    ("bloc de cobalt", "Cobalt Block", "コバルトのブロック"),
    ("bloc de chrome", "Chromium Block", "クロムのブロック"),
    ("bloc de platine", "Platinum Block", "白金のブロック"),
    ("bloc de titane", "Titanium Block", "チタンのブロック"),
    ("bloc d'aluminium", "Aluminum Block", "軽銀のブロック"),
    ("bloc de tungstène", "Tungsten Block", "タングステンのブロック"),
    ("bloc de molybdène", "Molybdenum Block", "モリブデンのブロック"),
    ("bloc de manganèse", "Manganese Block", "マンガンのブロック"),
    ("bloc de vanadium", "Vanadium Block", "バナジウムのブロック"),
    ("bloc de niobium", "Niobium Block", "ニオブのブロック"),
    ("bloc de tantale", "Tantalum Block", "タンタルのブロック"),
    ("bloc d'antimoine", "Antimony Block", "アンチモンのブロック"),
    ("bloc de lithium", "Lithium Block", "リチウムのブロック"),
    ("bloc d'uranium", "Uranium Block", "ウランのブロック"),
    ("bloc d'alliage de terres rares", "Rare Earth Block", "希土のブロック"),
    ("bloc d'émeraude", "Emerald Block", "翠玉のブロック"),
    ("bloc de rubis", "Ruby Block", "紅玉のブロック"),
    ("bloc de saphir", "Sapphire Block", "青玉のブロック"),
    ("bloc d'opale", "Opal Block", "蛋白石のブロック"),
    ("bloc de jade", "Jade Block", "翡翠のブロック"),
    ("bloc d'améthyste", "Amethyst Block", "紫石英のブロック"),
    ("bloc de topaze", "Topaz Block", "黄玉のブロック"),
    ("bloc de grenat", "Garnet Block", "柘榴石のブロック"),
    ("argent brut", "Raw Silver", "銀の原石"),
    ("étain brut", "Raw Tin", "錫の原石"),
    ("plomb brut", "Raw Lead", "鉛の原石"),
    ("zinc brut", "Raw Zinc", "亜鉛の原石"),
    ("nickel brut", "Raw Nickel", "ニッケルの原石"),
    ("cobalt brut", "Raw Cobalt", "コバルトの原石"),
    ("chrome brut", "Raw Chromium", "クロムの原石"),
    ("platine brut", "Raw Platinum", "白金の原石"),
    ("titane brut", "Raw Titanium", "チタンの原石"),
    ("tungstène brut", "Raw Tungsten", "タングステンの原石"),
    ("molybdène brut", "Raw Molybdenum", "モリブデンの原石"),
    ("manganèse brut", "Raw Manganese", "マンガンの原石"),
    ("vanadium brut", "Raw Vanadium", "バナジウムの原石"),
    ("niobium brut", "Raw Niobium", "ニオブの原石"),
    ("tantale brut", "Raw Tantalum", "タンタルの原石"),
    ("antimoine brut", "Raw Antimony", "アンチモンの原石"),
    ("lithium brut", "Raw Lithium", "リチウムの原石"),
    ("uranium brut", "Raw Uranium", "ウランの原石"),
    ("terres rares brutes", "Raw Rare Earth", "希土の原石"),
    ("lingot d'argent", "Silver Ingot", "銀インゴット"),
    ("lingot d'étain", "Tin Ingot", "錫インゴット"),
    ("lingot de plomb", "Lead Ingot", "鉛インゴット"),
    ("lingot de zinc", "Zinc Ingot", "亜鉛インゴット"),
    ("lingot de nickel", "Nickel Ingot", "ニッケルインゴット"),
    ("lingot de cobalt", "Cobalt Ingot", "コバルトインゴット"),
    ("lingot de chrome", "Chromium Ingot", "クロムインゴット"),
    ("lingot de platine", "Platinum Ingot", "白金インゴット"),
    ("lingot de titane", "Titanium Ingot", "チタンインゴット"),
    ("lingot d'aluminium", "Aluminum Ingot", "軽銀インゴット"),
    ("lingot de tungstène", "Tungsten Ingot", "タングステンインゴット"),
    ("lingot de molybdène", "Molybdenum Ingot", "モリブデンインゴット"),
    ("lingot de manganèse", "Manganese Ingot", "マンガンインゴット"),
    ("lingot de vanadium", "Vanadium Ingot", "バナジウムインゴット"),
    ("lingot de niobium", "Niobium Ingot", "ニオブインゴット"),
    ("lingot de tantale", "Tantalum Ingot", "タンタルインゴット"),
    ("lingot d'antimoine", "Antimony Ingot", "アンチモンインゴット"),
    ("lingot de lithium", "Lithium Ingot", "リチウムインゴット"),
    ("lingot d'uranium", "Uranium Ingot", "ウランインゴット"),
    ("lingot de terres rares", "Rare Earth Ingot", "希土インゴット"),
    ("phosphate", "Phosphate", "燐酸塩"),
    ("potasse", "Potash", "カリ塩"),
    ("graphite", "Graphite", "黒鉛"),
    ("barytine", "Barite", "重晶石"),
    ("magnésite", "Magnesite", "菱苦土石"),
    ("mica", "Mica", "雲母"),
    ("talc", "Talc", "滑石"),
    ("kaolin", "Kaolin", "陶土"),
    ("amiante", "Asbestos", "石綿"),
    ("zircon", "Zircon", "ジルコン"),
    ("béryl", "Beryl", "緑柱石"),
    ("cinabre", "Cinnabar", "硫化水銀"),
    ("émeraude", "Emerald", "翠玉"),
    ("rubis", "Ruby", "紅玉"),
    ("saphir", "Sapphire", "青玉"),
    ("opale", "Opal", "蛋白石"),
    ("jade", "Jade", "翡翠"),
    ("améthyste", "Amethyst", "紫石英"),
    ("topaze", "Topaz", "黄玉"),
    ("grenat", "Garnet", "柘榴石"),
    ("fiole de mercure", "Vial of Mercury", "水銀の小瓶"),
    ("bonbonne de gaz naturel", "Natural Gas Canister", "天然ガスのボンベ"),
    // Les USA : essences, fleurs, postes, recoltes, outils.
    ("bouleau a papier", "Paper Birch", "紙樺"),
    ("chêne blanc", "White Oak", "白樫の木"),
    ("cornouiller", "Dogwood", "花水木"),
    ("cyprès chauve", "Bald Cypress", "沼杉"),
    ("érable a sucre", "Sugar Maple", "砂糖楓"),
    ("hickory", "Hickory", "ヒッコリー"),
    ("mesquite", "Mesquite", "メスキート"),
    ("pacanier", "Pecan", "ペカン"),
    ("pin ponderosa", "Ponderosa Pine", "ポンデローサ松"),
    ("pin a longues aiguilles", "Longleaf Pine", "大王松"),
    ("sapin de douglas", "Douglas Fir", "米松"),
    ("séquoia côtier", "Redwood", "セコイア"),
    ("araucaria", "Araucaria", "ナンヨウスギ"),
    ("cèdre du Liban", "Cedar", "レバノン杉"),
    ("genévrier", "Juniper", "ビャクシン"),
    ("aulne", "Alder", "ハンノキ"),
    ("méranti", "Meranti", "メランチ"),
    ("teck", "Teak", "チーク"),
    ("lenga", "Lenga", "レンガブナ"),
    ("saxaoul", "Saxaul", "サクサウール"),
    ("tamaris", "Tamarisk", "ギョリュウ"),
    ("fougère arborescente", "Tree Fern", "木生シダ"),
    ("jacaranda", "Jacaranda", "ジャカランダ"),
    ("kauri", "Kauri", "カウリ"),
    ("acajou", "Mahogany", "マホガニー"),
    ("ébénier", "Ebony", "黒檀"),
    ("dragonnier", "Dragon Tree", "竜血樹"),
    ("séquoia géant", "Giant Sequoia", "巨大セコイア"),
    ("tremble", "Aspen", "ポプラ"),
    ("ancolie bleue", "Blue Columbine", "青苧環"),
    ("armoise", "Sagebrush", "山艾"),
    ("balle de coton", "Cotton Bale", "綿花の俵"),
    ("barbon de gérard", "Big Bluestem", "大きな青茎草"),
    ("borax en croûte", "Borax Crust", "硼砂の殻"),
    ("cadre a peaux", "Hide Frame", "皮張り枠"),
    ("fougère-épée", "Sword Fern", "剣羊歯"),
    ("gravier aurifère", "Gold-bearing Gravel", "砂金入りの砂利"),
    ("lupin bleu du texas", "Texas Bluebonnet", "テキサスルピナス"),
    ("mousse espagnole", "Spanish Moss", "スパニッシュモス"),
    ("pavot de californie", "California Poppy", "花菱草"),
    ("pinceau des prairies", "Prairie Paintbrush", "草原の絵筆草"),
    ("poêle a bois", "Wood Stove", "薪ストーブ"),
    ("pressoir a graines", "Seed Press", "種搾り機"),
    ("pupitre d'école", "School Desk", "学校机"),
    ("quenouille", "Cattail", "蒲"),
    ("rampe de lavage", "Sluice Box", "砂金樋"),
    ("rhododendron", "Rhododendron", "石楠花"),
    ("rouet", "Spinning Wheel", "糸車"),
    ("rudbeckie", "Black-eyed Susan", "大反魂草"),
    ("sable de gypse", "Gypsum Sand", "石膏の砂"),
    ("sable de corail", "Coral Sand", "珊瑚砂"),
    ("nappe de pétrole", "Oil Slick", "油溜まり"),
    ("herbe brûlée", "Burnt Grass", "焼けた草地"),
    ("sarracénie", "Pitcher Plant", "瓶子草"),
    ("spartine", "Cordgrass", "スパルティナ"),
    ("table a télégraphe", "Telegraph Table", "電信機の机"),
    ("trille blanc", "White Trillium", "白い延齢草"),
    ("trousse du docteur", "Doctor's Bag", "医者の鞄"),
    ("yucca", "Yucca", "ユッカ"),
    ("échinacée", "Coneflower", "エキナセア"),
    ("établi de menuisier", "Carpenter's Bench", "大工の作業台"),
    ("barre d'attache", "Hitching Post", "繋ぎ棒"),
    ("meule a grains", "Gristmill", "粉挽き臼"),
    ("enclume de forge", "Blacksmith Anvil", "鍛冶屋の金床"),
    ("botte de blé", "Wheat Bale", "小麦の束"),
    ("gerbe de blé", "Wheat Sheaf", "小麦"),
    ("grains de blé", "Wheat Seeds", "小麦の種"),
    ("grains de maïs", "Corn Kernels", "玉蜀黍の粒"),
    ("épi de maïs", "Ear of Corn", "玉蜀黍"),
    ("graines de courge", "Squash Seeds", "西洋南瓜の種"),
    ("graines de coton", "Cotton Seeds", "綿花の種"),
    ("graines de tournesol", "Sunflower Seeds", "ヒマワリの種"),
    ("sel", "Salt", "塩"),
    ("pétrole brut", "Crude Oil", "原油"),
    ("dollar d'argent", "Silver Dollar", "銀貨ドル"),
    ("pain de froment", "Bread", "パン"),
    ("maïs grillé", "Grilled Corn", "焼き玉蜀黍"),
    ("topinambour cuit", "Cooked Sunchoke", "焼いた菊芋"),
    ("courge rôtie", "Roasted Squash", "焼いた西洋南瓜"),
    ("soupe des trois sœurs", "Three Sisters Soup", "三姉妹のスープ"),
    ("pain de maïs", "Cornbread", "コーンブレッド"),
    ("bœuf cru", "Raw Beef", "生の牛肉"),
    ("bœuf grillé", "Steak", "ステーキ"),
    ("porc cru", "Raw Pork", "生の豚肉"),
    ("porc grillé", "Cooked Pork", "焼き豚"),
    ("dinde crue", "Raw Turkey", "生の七面鳥"),
    ("dinde rôtie", "Roast Turkey", "七面鳥の丸焼き"),
    ("viande de bison", "Raw Bison", "バイソンの肉"),
    ("bison grillé", "Bison Steak", "焼いたバイソン"),
    ("cuir de bison", "Bison Hide", "バイソンの革"),
    ("lasso", "Lasso", "投げ縄"),
    ("batée", "Gold Pan", "砂金皿"),
    ("hache de bûcheron", "Lumberjack Axe", "木こりの斧"),
    ("tomahawk", "Tomahawk", "トマホーク"),
    ("couteau de chasse", "Hunting Knife", "狩猟刀"),
    ("harpon", "Harpoon", "銛"),
    ("batte de hickory", "Hickory Bat", "ヒッコリーのバット"),
    ("batte laquée", "Lacquered Bat", "漆塗りのバット"),
    ("boussole des deux rives", "Compass of Two Shores", "両岸の羅針盤"),
    ("lit à courtepointe", "Quilt Bed", "キルトのベッド"),
    ("cloche d'école", "School Bell", "学校の鐘"),
    ("atlas", "Atlas", "地図帳"),
    ("sac de couchage", "Sleeping Bag", "寝袋"),
    ("nécessaire de soudure", "Welding Kit", "鍛接道具"),
    ("pop-corn au soja", "Soy Popcorn", "醤油ポップコーン"),
    ("pemmican", "Pemmican", "ペミカン"),
    ("canneberges", "Cranberries", "クランベリー"),
    // Les USA, la terre entiere : vergers, cultures du sud, betes sauvages.
    ("agave", "Agave", "リュウゼツラン"),
    ("agave confit", "Roasted Agave", "焼いたリュウゼツラン"),
    ("cœur d'agave", "Agave Heart", "リュウゼツランの芯"),
    ("alligator", "Alligator", "アリゲーター"),
    ("alligator cru", "Raw Alligator", "生のアリゲーター"),
    ("alligator grillé", "Cooked Alligator", "焼いたアリゲーター"),
    ("antilope pronghorn", "Pronghorn", "プロングホーン"),
    ("arachides", "Peanuts", "落花生"),
    ("plant d'arachide", "Peanut Plant", "落花生の株"),
    ("avocatier", "Avocado", "アボカドの木"),
    ("avocat", "Avocado Fruit", "アボカド"),
    ("avocats sur la branche", "Avocados on the Branch", "枝のアボカド"),
    ("baleine à bosse", "Humpback Whale", "ザトウクジラ"),
    ("pommier", "Apple Tree", "リンゴの木"),
    ("branches et boue", "Sticks and Mud", "枝と泥"),
    ("castor", "Beaver", "ビーバー"),
    ("cerf de virginie", "White-tailed Deer", "オジロジカ"),
    ("colibri", "Hummingbird", "ハチドリ"),
    ("condor de californie", "California Condor", "カリフォルニアコンドル"),
    ("coyote", "Coyote", "コヨーテ"),
    ("crabe bleu", "Blue Crab", "アオガニ"),
    ("crabe cru", "Raw Crab", "生のカニ"),
    ("crabe cuit", "Cooked Crab", "茹でたカニ"),
    ("crotale", "Rattlesnake", "ガラガラヘビ"),
    ("sonnette de crotale", "Rattlesnake Rattle", "ガラガラヘビの尾"),
    ("crêpes au sirop", "Pancakes with Syrup", "シロップのパンケーキ"),
    ("dindon sauvage", "Wild Turkey", "野生の七面鳥"),
    ("arbre de josué", "Joshua Tree", "ジョシュアツリー"),
    ("figue de barbarie", "Prickly Pear", "ウチワサボテンの実"),
    ("figuier de barbarie", "Prickly Pear Cactus", "ウチワサボテン"),
    ("gibier cru", "Raw Venison", "生の鹿肉"),
    ("gibier grillé", "Cooked Venison", "焼いた鹿肉"),
    ("gombo", "Okra", "オクラ"),
    ("grand géocoucou", "Greater Roadrunner", "オオミチバシリ"),
    ("grizzly", "Grizzly Bear", "グリズリー"),
    ("guacamole", "Guacamole", "ワカモレ"),
    ("gumbo", "Gumbo", "ガンボ"),
    ("homard", "Lobster", "ロブスター"),
    ("homard cru", "Raw Lobster", "生のロブスター"),
    ("homard cuit", "Cooked Lobster", "茹でたロブスター"),
    ("lamantin", "Manatee", "マナティー"),
    ("loutre de mer", "Sea Otter", "ラッコ"),
    ("luciole", "Firefly", "ホタル"),
    ("mikans sur la branche", "Mikans on the Branch", "枝の蜜柑"),
    ("pommes sur la branche", "Apples on the Branch", "枝のリンゴ"),
    ("noix de pécan sur la branche", "Pecans on the Branch", "枝のペカン"),
    ("noix de pécan", "Pecans", "ペカンの実"),
    ("tarte aux pécans", "Pecan Pie", "ペカンパイ"),
    ("tarte aux myrtilles", "Blueberry Pie", "ブルーベリーパイ"),
    ("myrtilles", "Blueberries", "ブルーベリー"),
    ("myrtillier", "Blueberry Bush", "ブルーベリーの木"),
    ("mouflon", "Bighorn Sheep", "ビッグホーン"),
    ("opossum", "Opossum", "オポッサム"),
    ("orignal", "Moose", "ヘラジカ"),
    ("ours noir", "American Black Bear", "アメリカグマ"),
    ("papillon monarque", "Monarch Butterfly", "オオカバマダラ"),
    ("patate douce", "Sweet Potato", "サツマイモ"),
    ("patate douce rôtie", "Roasted Sweet Potato", "焼き芋"),
    ("pelage", "Pelt", "毛皮"),
    ("piment", "Chili Pepper", "唐辛子"),
    ("poisson-chat", "Catfish", "ナマズ"),
    ("poisson-chat grillé", "Grilled Catfish", "焼いたナマズ"),
    ("pygargue à tête blanche", "Bald Eagle", "ハクトウワシ"),
    ("racine de kuzu", "Kuzu Root", "葛の根"),
    ("raton laveur", "Raccoon", "アライグマ"),
    ("seau de sève d'érable", "Bucket of Maple Sap", "楓の樹液入りバケツ"),
    ("sirop d'érable", "Maple Syrup", "メープルシロップ"),
    ("tortue du désert", "Desert Tortoise", "サバクゴファーガメ"),
    ("tortue happeuse", "Snapping Turtle", "カミツキガメ"),
    // Les USA, les gens : la maison, la ville, les machines, la cuisine, les fetes.
    ("fauteuil à bascule", "Rocking Chair", "揺り椅子"),
    ("tabouret de comptoir", "Counter Stool", "カウンターの丸椅子"),
    ("chaise de cuisine", "Kitchen Chair", "台所の椅子"),
    ("banc", "Bench", "長椅子"),
    ("table de ferme", "Farm Table", "農家の食卓"),
    ("plan de cuisine", "Kitchen Counter", "調理台"),
    ("horloge haute", "Grandfather Clock", "大きな古時計"),
    ("baignoire à pieds", "Clawfoot Tub", "猫足の浴槽"),
    ("lampe à pétrole", "Oil Lamp", "石油ランプ"),
    ("boîte aux lettres", "Mailbox", "郵便受け"),
    ("girouette", "Weathervane", "風見鶏"),
    ("abreuvoir", "Water Trough", "水飲み桶"),
    ("pompe à eau", "Water Pump", "手押しポンプ"),
    ("roue de chariot", "Wagon Wheel", "荷車の車輪"),
    ("clôture de ranch", "Ranch Fence", "牧場の柵"),
    ("barbelé", "Barbed Wire", "有刺鉄線"),
    ("chrome", "Chrome", "クロム"),
    ("fonte ouvragée", "Ornate Cast Iron", "飾り鋳鉄"),
    ("frise art déco", "Art Deco Frieze", "アールデコの帯飾り"),
    ("bitume", "Asphalt", "アスファルト"),
    ("enseigne lumineuse rouge", "Red Neon Sign", "赤いネオン看板"),
    ("enseigne lumineuse bleue", "Blue Neon Sign", "青いネオン看板"),
    ("enseigne lumineuse dorée", "Golden Neon Sign", "金色のネオン看板"),
    ("grille de balcon", "Balcony Railing", "バルコニーの手すり"),
    ("vitrail rose", "Pink Stained Glass Window", "桃色のステンドグラス窓"),
    ("vitrail bleu", "Blue Stained Glass Window", "青色のステンドグラス窓"),
    ("vitrail doré", "Golden Stained Glass Window", "金色のステンドグラス窓"),
    ("réverbère de fonte", "Cast Iron Street Lamp", "鋳鉄の街灯"),
    ("plafonnier art déco", "Art Deco Ceiling Lamp", "アールデコの天井灯"),
    ("bouche d'incendie", "Fire Hydrant", "消火栓"),
    ("casier à homards", "Lobster Trap", "ロブスターの籠"),
    ("piano droit", "Upright Piano", "アップライトピアノ"),
    ("signal de voie", "Railroad Signal", "鉄道の信号"),
    ("presse à pommes", "Apple Press", "リンゴ搾り機"),
    ("évaporateur à sirop", "Syrup Evaporator", "シロップの蒸発釜"),
    ("moulin à maïs", "Corn Mill", "玉蜀黍の石臼"),
    ("fumoir à barbecue", "Barbecue Smoker", "バーベキューの燻製釜"),
    ("bassine à frire", "Deep Fryer", "揚げ鍋"),
    ("claie à sécher", "Drying Rack", "干し棚"),
    ("machine à coudre", "Sewing Machine", "ミシン"),
    ("derrick", "Oil Derrick", "油井やぐら"),
    ("dinde de fête", "Feast Turkey", "祝いの七面鳥"),
    ("base de baseball", "Baseball Base", "野球の塁"),
    ("coupe du comté", "County Cup", "郡の優勝杯"),
    ("béton", "Concrete", "コンクリート"),
    ("brique brune", "Brown Brick", "茶色の煉瓦"),
    ("granite noir poli", "Polished Black Granite", "磨いた黒御影石"),
    ("carreaux de métro", "Subway Tiles", "地下鉄のタイル"),
    ("terre cuite vernissée", "Glazed Brick Cladding", "釉薬の外壁タイル"),
    ("semoule de maïs", "Cornmeal", "玉蜀黍の粉"),
    ("farine de froment", "Wheat Flour", "小麦粉"),
    ("huile de tournesol", "Sunflower Oil", "ヒマワリ油"),
    ("fromage", "Cheese", "チーズ"),
    ("palourdes", "Clams", "ハマグリ"),
    ("cidre de pomme", "Apple Cider", "アップルサイダー"),
    ("saucisse fumée", "Smoked Sausage", "燻製ソーセージ"),
    ("bœuf séché", "Beef Jerky", "ビーフジャーキー"),
    ("bison séché", "Bison Jerky", "バイソンジャーキー"),
    ("saumon fumé", "Smoked Salmon", "スモークサーモン"),
    ("poitrine de bœuf fumée", "Smoked Brisket", "燻製ブリスケット"),
    ("travers de porc", "Barbecue Ribs", "スペアリブ"),
    ("poulet frit", "Fried Chicken", "フライドチキン"),
    ("poisson frit", "Fried Fish", "白身魚のフライ"),
    ("frites de patate douce", "Sweet Potato Fries", "サツマイモのフライ"),
    ("beignets", "Beignets", "ベニエ"),
    ("chaudrée de palourdes", "Clam Chowder", "クラムチャウダー"),
    ("homard au beurre", "Buttered Lobster", "ロブスターのバター焼き"),
    ("tarte aux pommes", "Apple Pie", "アップルパイ"),
    ("tarte à la courge", "Squash Pie", "カボチャの甘いパイ"),
    ("sauce aux canneberges", "Cranberry Sauce", "クランベリーソース"),
    ("biscuits et sauce", "Biscuits and Gravy", "ビスケットとグレイビー"),
    ("haricots aux yeux noirs", "Black-eyed Peas", "黒目豆の煮込み"),
    ("jambalaya", "Jambalaya", "ジャンバラヤ"),
    ("chili", "Chili", "チリコンカン"),
    ("haricots de cow-boy", "Cowboy Beans", "カウボーイの煮豆"),
    ("galette de maïs", "Tortilla", "トルティーヤ"),
    ("tamales", "Tamales", "タマレス"),
    ("ragoût de piment vert", "Green Chili Stew", "青唐辛子のシチュー"),
    ("manoomin aux baies", "Manoomin with Berries", "木の実のマヌーミン"),
    ("saumon sur planche de cèdre", "Cedar-planked Salmon", "杉板焼きの鮭"),
    ("hamburger", "Hamburger", "ハンバーガー"),
    ("hot-dog", "Hot Dog", "ホットドッグ"),
    ("bagel", "Bagel", "ベーグル"),
    ("pizza", "Pizza", "ピザ"),
    ("pain au levain", "Sourdough Bread", "サワードウのパン"),
    ("salade d'agrumes", "Citrus Salad", "柑橘のサラダ"),
    ("milk-shake", "Milkshake", "ミルクセーキ"),
    ("soda", "Soda", "ソーダ水"),
    ("pomme d'amour", "Candy Apple", "リンゴ飴"),
    ("bonbons", "Candies", "飴玉"),
    ("chapeau à large bord", "Wide-brimmed Hat", "つばの広い帽子"),
    ("manteau de bison", "Bison Coat", "バイソンの外套"),
    ("salopette", "Overalls", "オーバーオール"),
    ("santiags", "Cowboy Boots", "カウボーイブーツ"),
    ("imperméable", "Yellow Slicker", "黄色い雨合羽"),
    ("toile cirée", "Oilcloth", "油布"),
    ("écorce de bouleau", "Birch Bark", "樺の樹皮"),
    ("canoë d'écorce", "Birchbark Canoe", "樺皮のカヌー"),
    ("chariot bâché", "Covered Wagon", "幌馬車"),
    ("balle de baseball", "Baseball", "野球のボール"),
    ("banjo", "Banjo", "バンジョー"),
    ("collier de mardi gras", "Mardi Gras Beads", "マルディグラの首飾り"),
    ("fer à cheval", "Horseshoe", "蹄鉄"),
    ("carnet de route", "Road Journal", "旅の手帳"),
    ("plan du télégraphe", "Telegraph Plans", "電信機の図面"),
    ("billet de bateau", "Steamboat Ticket", "蒸気船の切符"),
    // La sixieme etape : les legendes, les donjons, les objets des deux rives.
    ("jackalope", "Jackalope", "ジャッカロープ"),
    ("squonk", "Squonk", "スクォンク"),
    ("hidebehind", "Hidebehind", "ハイドビハインド"),
    ("splintercat", "Splintercat", "スプリンターキャット"),
    ("chat-cactus", "Cactus Cat", "サボテン猫"),
    ("hugag", "Hugag", "ヒューガグ"),
    ("wampus", "Wampus Cat", "ワンパス"),
    ("cavalier sans tête", "Headless Horseman", "首なし騎士"),
    ("diable du new jersey", "Jersey Devil", "ジャージーデビル"),
    ("bigfoot", "Bigfoot", "ビッグフット"),
    ("snallygaster", "Snallygaster", "スナリーガスター"),
    ("automate d'acier", "Steel Automaton", "鋼の自動人形"),
    ("homme-papillon", "Mothman", "モスマン"),
    ("baleine blanche", "White Whale", "白鯨"),
    ("marteau à vapeur", "Steam Hammer", "蒸気ハンマー"),
    ("pirate noyé", "Drowned Pirate", "溺れた海賊"),
    ("cabine d'ascenseur", "Elevator Car", "昇降機のかご"),
    ("empreinte géante", "Giant Footprint", "巨大な足跡"),
    ("télégraphe des portails", "Portal Telegraph", "門の電信機"),
    ("malle jumelle", "Twin Trunk", "双子の長持"),
    ("shōji de verre", "Glass Shōji", "硝子の障子"),
    ("panneau de serre", "Greenhouse Panel", "温室の硝子板"),
    ("vase réparé à la turquoise", "Turquoise-mended Vase", "トルコ石継ぎの壺"),
    ("bain de bois", "Wooden Bath", "木の風呂"),
    ("lampe-tempête", "Storm Lantern", "嵐のランプ"),
    ("courtepointe asanoha", "Asanoha Quilt", "麻の葉のキルト"),
    ("boîte à musique", "Music Box", "オルゴール"),
    ("table de billes", "Pinball Table", "コリントゲーム台"),
    ("cerf-volant d'orage", "Storm Kite", "雷の凧"),
    ("larmes de squonk", "Squonk Tears", "スクォンクの涙"),
    ("marteau de john henry", "John Henry's Hammer", "ジョン・ヘンリーの金槌"),
    ("hache de paul bunyan", "Paul Bunyan's Axe", "ポール・バニヤンの斧"),
    ("lasso de pecos bill", "Pecos Bill's Lasso", "ペコス・ビルの投げ縄"),
    ("besace de johnny appleseed", "Johnny Appleseed's Satchel", "ジョニー・アップルシードの肩掛け袋"),
    ("fer de la baleine blanche", "White Whale Iron", "白鯨の銛"),
    ("montgolfière", "Hot-air Balloon", "熱気球"),
    ("canoë laqué", "Lacquered Canoe", "漆塗りのカヌー"),
    ("wagon-salon", "Parlor Car", "展望車"),
    ("locomotive du pacifique", "Pacific Locomotive", "太平洋号機関車"),
    ("selle aux deux étriers", "Two-stirrup Saddle", "二つ鐙の鞍"),
    ("manteau de pluie", "Straw Raincoat", "油布の蓑"),
    ("hanabi vert", "Green Hanabi", "緑の花火"),
    ("compost des deux terres", "Two Soils Compost", "二つの土の堆肥"),
    ("compost", "Compost", "堆肥"),
    ("bento du voyageur", "Traveler's Bento", "旅人の弁当"),
    ("rouleau à l'avocat", "Avocado Roll", "アボカド巻き"),
    ("daifuku à la canneberge", "Cranberry Daifuku", "クランベリー大福"),
    ("crêpes au thé vert", "Matcha Pancakes", "抹茶のパンケーキ"),
    ("papier de chiffon", "Rag Paper", "綿の紙"),
    ("émail shippō blanc", "White Shippō Enamel", "白の七宝"),
    ("émail shippō orange", "Orange Shippō Enamel", "橙色の七宝"),
    ("émail shippō magenta", "Magenta Shippō Enamel", "赤紫色の七宝"),
    ("émail shippō bleu clair", "Light Blue Shippō Enamel", "空色の七宝"),
    ("émail shippō jaune", "Yellow Shippō Enamel", "黄色の七宝"),
    ("émail shippō vert clair", "Lime Shippō Enamel", "黄緑色の七宝"),
    ("émail shippō rose", "Pink Shippō Enamel", "桃色の七宝"),
    ("émail shippō gris", "Gray Shippō Enamel", "灰色の七宝"),
    ("émail shippō gris clair", "Light Gray Shippō Enamel", "薄灰色の七宝"),
    ("émail shippō cyan", "Cyan Shippō Enamel", "青緑色の七宝"),
    ("émail shippō violet", "Purple Shippō Enamel", "紫の七宝"),
    ("émail shippō bleu", "Blue Shippō Enamel", "青の七宝"),
    ("émail shippō brun", "Brown Shippō Enamel", "茶色の七宝"),
    ("émail shippō vert", "Green Shippō Enamel", "緑の七宝"),
    ("émail shippō rouge", "Red Shippō Enamel", "赤の七宝"),
    ("émail shippō noir", "Black Shippō Enamel", "黒の七宝"),
    // La Suisse : l'horlogerie, la montagne et ses nuits (M6, M8, B11).
    ("établi d'horloger", "Watchmaker's Bench", "時計師の作業台"),
    ("horloge de clocher", "Belfry Clock", "鐘楼の時計"),
    ("automate à figure", "Figure Automaton", "からくり人形"),
    ("borne", "Boundary Stone", "境界石"),
    ("ressort", "Mainspring", "ぜんまい"),
    ("rouage", "Gear Train", "輪列"),
    ("échappement", "Escapement", "脱進機"),
    ("cadran", "Dial", "文字盤"),
    ("boîtier de montre", "Watch Case", "時計の側"),
    ("verre de cristal", "Crystal Glass", "水晶のガラス"),
    ("mouvement d'horlogerie", "Clockwork Movement", "時計の機械"),
    ("montre de poche", "Pocket Watch", "懐中時計"),
    ("montre à lune", "Moonphase Watch", "月齢の時計"),
    ("montre à répétition", "Repeater Watch", "時打ちの時計"),
    ("piolet", "Ice Axe", "ピッケル"),
    ("crampons", "Crampons", "アイゼン"),
    ("corde d'alpiniste", "Climbing Rope", "登山の綱"),
    ("piton", "Piton", "ハーケン"),
    ("cor des alpes", "Alphorn", "アルプホルン"),
    ("porteur de borne", "Boundary Bearer", "境界石を運ぶ者"),
    ("reître de fer", "Iron Mercenary", "鉄の傭兵"),
    ("cristallier de glace", "Ice Crystaller", "氷の水晶掘り"),
    ("bonhomme d'hiver", "Winter Snowman", "冬の雪だるま"),
    // Etape 5 : les legendes, les objets d'or, ce que l'on fait a deux et trois pays.
    ("vouivre", "Vouivre", "ヴイーヴル"),
    ("basilic", "Basilisk", "バジリスク"),
    ("dahu", "Dahu", "ダユー"),
    ("diable du pont", "Devil of the Bridge", "橋の悪魔"),
    ("nain de montagne", "Mountain Dwarf", "山の小人"),
    ("servan", "Servan", "セルヴァン"),
    ("automate horloger", "Clockmaker's Automaton", "時計師の自動人形"),
    ("créature du glacier", "Creature of the Glacier", "氷河の怪物"),
    ("marcheur de la procession", "Procession Walker", "行列を歩く者"),
    ("rollibock", "Rollibock", "ロリボック"),
    ("dragon du pilate", "Dragon of Mount Pilatus", "ピラトゥスの竜"),
    ("servante à thé", "Tea Server", "茶運び人形"),
    ("table à caquelon", "Fondue Kotatsu", "フォンデュこたつ"),
    ("paravent gravé", "Engraved Screen", "版画の屏風"),
    ("jardin de poche", "Pocket Garden", "小さな庭"),
    ("planétaire", "Orrery", "天球儀"),
    ("poste des trois mondes", "Post of the Three Worlds", "三世界の郵便局"),
    ("vitrail des heures", "Window of the Hours", "時のステンドグラス"),
    ("banquet des trois tables", "Banquet of the Three Tables", "三卓の宴"),
    ("tablier de pont suspendu", "Suspension Bridge Deck", "つり橋の床"),
    ("grande horloge de manufacture", "Great Workshop Clock", "工房の大時計"),
    ("arbalète de tell", "Tell's Crossbow", "テルの弩"),
    ("escarboucle de la vouivre", "Vouivre's Carbuncle", "ヴイーヴルの紅玉"),
    ("pierre du dragon", "Dragon Stone", "竜の石"),
    ("corne du rollibock", "Rollibock Horn", "ロリボックの角"),
    ("clef de l'horloger", "Clockmaker's Key", "時計師の鍵"),
    ("skis laqués", "Lacquered Skis", "漆塗りのスキー"),
    ("chocolat au thé vert", "Green Tea Chocolate", "抹茶チョコレート"),
    ("bob à quatre", "Four-Man Bobsleigh", "四人乗りボブスレー"),
    ("grande cabine", "Great Cable Cabin", "大ゴンドラ"),
    ("pont suspendu", "Suspension Bridge", "つり橋"),
    ("accordéon des deux rives", "Accordion of Two Shores", "両岸のアコーディオン"),
    ("tablette aux pacanes", "Pecan Chocolate Bar", "ピーカンチョコレート"),
    ("chocolat chaud à l'érable", "Maple Hot Chocolate", "メープルのホットチョコレート"),
    ("express des cimes", "Summit Express", "頂の急行"),
    ("bouquet final", "Grand Finale", "花火の大団円"),
    // Etape 3, alpage : la vigne, les vergers, le safran, la gentiane, le bisse, le foin, la sonnaille (B2, B3, B5).
    ("abricotier", "Apricot Tree", "杏の木"),
    ("vigne", "Grapevine", "葡萄の木"),
    ("crocus à safran", "Saffron Crocus", "サフランの花"),
    ("gentiane jaune", "Great Yellow Gentian", "黄色のリンドウ"),
    ("cerises sur la branche", "Cherries on the Branch", "枝の桜桃"),
    ("abricots sur la branche", "Apricots on the Branch", "枝の杏"),
    ("noix sur la branche", "Walnuts on the Branch", "枝の胡桃の実"),
    ("châtaignes sur la branche", "Chestnuts on the Branch", "枝の栗の実"),
    ("bisse", "Bisse Channel", "用水路"),
    ("andain d'herbe fauchée", "Swath of Mown Grass", "刈った草の列"),
    ("andain de foin sec", "Swath of Dry Hay", "乾いた干し草の列"),
    ("botte de foin", "Hay Bale", "干し草の束"),
    ("raisin", "Grapes", "葡萄"),
    ("sarment de vigne", "Vine Cutting", "葡萄の挿し木"),
    ("jus de raisin", "Grape Juice", "葡萄の果汁"),
    ("cerises", "Cherries", "桜桃"),
    ("abricot", "Apricot", "杏"),
    ("noix", "Walnuts", "胡桃の実"),
    ("châtaigne", "Chestnut", "栗の実"),
    ("châtaignes grillées", "Roasted Chestnuts", "焼き栗"),
    ("bulbe de safran", "Saffron Bulb", "サフランの球根"),
    ("brins de safran", "Saffron Threads", "サフランの雌しべ"),
    ("graines de gentiane", "Gentian Seeds", "リンドウの種"),
    ("racine de gentiane", "Gentian Root", "リンドウの根"),
    ("remède de gentiane", "Gentian Tonic", "リンドウの薬"),
    ("faux", "Scythe", "大鎌"),
    ("foin", "Hay", "干し草"),
    ("sonnaille", "Cowbell", "カウベル"),
    // Etape 4, les gens
    ("poêle à catelles", "Tiled Stove", "陶製暖炉"),
    ("catelles vertes", "Green Stove Tiles", "緑の暖炉用タイル"),
    ("banc de coin", "Corner Bench", "隅の腰掛け"),
    ("berceau sculpté", "Carved Cradle", "彫刻の揺りかご"),
    ("volet peint", "Painted Shutter", "絵付けの鎧戸"),
    ("jardinière de géraniums", "Geranium Box", "ゼラニウムの花箱"),
    ("bassin de tronc", "Log Trough", "丸太の水槽"),
    ("pilotis à disque de pierre", "Stone Disc Stilt", "石円盤の支柱"),
    ("vaisselier", "Dresser", "食器棚"),
    ("boille à lait", "Milk Churn", "牛乳缶"),
    ("lustre de cristal", "Crystal Chandelier", "水晶のシャンデリア"),
    ("balcon de fer forgé", "Wrought Iron Balcony", "鍛鉄のバルコニー"),
    ("vitrail alpestre", "Alpine Stained Glass", "アルプスのステンドグラス"),
    ("bitte d'amarrage", "Mooring Bollard", "係船柱"),
    ("voie de tram", "Tram Track", "路面電車の線路"),
    ("mât de tram", "Tram Mast", "路面電車の架線柱"),
    ("miroir doré", "Gilded Mirror", "金縁の鏡"),
    ("fauteuil de velours", "Velvet Armchair", "ビロードの肘掛け椅子"),
    ("guéridon de marbre", "Marble Side Table", "大理石の丸机"),
    ("télescope de terrasse", "Terrace Telescope", "展望台の望遠鏡"),
    ("malles de voyage", "Travel Trunks", "旅行トランク"),
    ("torréfacteur", "Cocoa Roaster", "カカオ焙煎機"),
    ("broyeur à cacao", "Cocoa Grinder", "カカオ粉砕機"),
    ("caquelon à fondue", "Fondue Pot", "フォンデュ鍋"),
    ("demi-meule à racler", "Raclette Half Wheel", "ラクレットの半円チーズ"),
    ("tableau des heures", "Timetable Board", "時刻表の板"),
    ("tête de pylône", "Pylon Head", "支柱の滑車台"),
    ("table de jass", "Jass Table", "ヤスの卓"),
    ("lampion de papier", "Paper Lantern of August", "八月の紙提灯"),
    ("poteau à la pomme", "Apple Post", "りんごの的柱"),
    ("rampe de hornuss", "Hornuss Ramp", "ホルヌッセンの発射台"),
    ("fèves torréfiées", "Roasted Cocoa Beans", "焙煎カカオ豆"),
    ("pâte de cacao", "Cocoa Paste", "カカオの練り物"),
    ("chocolat noir", "Dark Chocolate", "黒チョコレート"),
    ("chocolat au lait", "Milk Chocolate", "ミルクチョコレート"),
    ("rösti", "Hash Brown Cake", "レシュティ"),
    ("émincé à la crème", "Creamed Veal Strips", "細切り肉のクリーム煮"),
    ("müesli", "Muesli", "ミューズリー"),
    ("soupe à l'orge", "Barley Soup", "大麦のスープ"),
    ("choucroute garnie", "Dressed Sauerkraut", "シュークルート"),
    ("papet aux poireaux", "Leek and Potato Stew", "ポロ葱の煮込み"),
    ("filets de perche", "Perch Fillets", "パーチの切り身"),
    ("gâteau au fromage", "Cheese Tart", "チーズのタルト"),
    ("taillé aux greubons", "Crackling Pastry", "脂かすのパイ"),
    ("malakoff", "Malakoff Cheese Fritter", "マラコフ揚げ"),
    ("soupe aux légumes", "Vegetable Soup", "野菜のスープ"),
    ("macaronis du vacher", "Herdsman's Macaroni", "牛飼いのマカロニ"),
    ("raclette au feu", "Fireside Raclette", "ラクレット"),
    ("meringues à la crème double", "Meringues with Double Cream", "メレンゲのクリーム添え"),
    ("sérac grillé", "Grilled Whey Cheese", "焼きセラック"),
    ("assiette de viande séchée", "Dried Meat Platter", "干し肉の盛り合わせ"),
    ("choléra aux pommes de terre", "Potato and Cheese Pie", "じゃが芋の包みパイ"),
    ("tarte aux abricots", "Apricot Tart", "杏のタルト"),
    ("risotto au safran", "Saffron Risotto", "サフランのリゾット"),
    ("capuns", "Chard Dumpling Rolls", "カプンス"),
    ("soupe d'orge des grisons", "Grisons Barley Soup", "グラウビュンデンの大麦スープ"),
    ("viande des grisons", "Grisons Dried Beef", "グラウビュンデンの干し肉"),
    ("pizokel", "Pizokel Noodles", "ピツォッケル"),
    ("tourte aux noix", "Walnut Torte", "胡桃のタルト"),
    ("polenta", "Polenta", "ポレンタ"),
    ("brasato", "Braised Beef", "牛の煮込み"),
    ("pain de châtaignes", "Chestnut Bread", "栗のパン"),
    ("minestrone", "Minestrone", "ミネストローネ"),
    ("tourte au pain", "Bread Cake", "パンのケーキ"),
    ("pain d'anis", "Anise Biscuit", "アニスの焼き菓子"),
    ("soupe du premier août", "First of August Soup", "八月一日のスープ"),
    ("gâteau des rois", "Three Kings Bread", "三王のパン"),
    ("pèlerine de loden", "Loden Cape", "ローデンの外套"),
    ("bredzon du vacher", "Herdsman's Jacket", "牛飼いの上着"),
    ("souliers cloutés", "Hobnailed Boots", "鋲打ちの靴"),
    ("bonnet de laine de nez-noir", "Blacknose Wool Cap", "黒鼻羊の毛糸帽"),
    ("gants de guide", "Guide's Gloves", "山案内人の手袋"),
    ("câble de montagne", "Mountain Cable", "山の鋼索"),
    ("billet de montagne", "Mountain Ticket", "山の切符"),
    ("cor de postillon", "Post Horn", "郵便馬車の角笛"),
    ("palet de hornuss", "Hornuss Puck", "ホルヌッセンの円盤"),
    ("planchette de hornuss", "Hornuss Paddle", "ホルヌッセンの板"),
    ("pierre du berger", "Shepherd's Stone", "羊飼いの石"),
    ("pierre de curling", "Curling Stone", "カーリングの石"),
    ("carnet de suisse", "Swiss Notebook", "スイスの手帳"),
    ("chaudron de l'émigrant", "Emigrant's Cauldron", "移民の大釜"),
    ("montre du traité", "Treaty Watch", "条約の時計"),
    // Etape 3, faune
    ("saint-bernard", "Saint Bernard", "セントバーナード"),
    ("bouvier bernois", "Bernese Mountain Dog", "バーニーズ犬"),
    ("bouquetin des alpes", "Alpine Ibex", "アルプスアイベックス"),
    ("chamois", "Chamois", "シャモア"),
    ("marmotte", "Alpine Marmot", "アルプスマーモット"),
    ("lièvre variable", "Mountain Hare", "ユキウサギ"),
    ("hermine", "Stoat", "オコジョ"),
    ("lagopède", "Rock Ptarmigan", "ライチョウ"),
    ("aigle royal", "Golden Eagle", "イヌワシ"),
    ("gypaète barbu", "Bearded Vulture", "ヒゲワシ"),
    ("cerf des alpes", "Alpine Red Deer", "アルプスアカシカ"),
    ("chevreuil", "Roe Deer", "ノロジカ"),
    ("lynx", "Eurasian Lynx", "オオヤマネコ"),
    ("ours brun", "Eurasian Brown Bear", "ヨーロッパヒグマ"),
    ("écureuil roux", "Red Squirrel", "キタリス"),
    ("blaireau", "Badger", "アナグマ"),
    ("grand tétras", "Western Capercaillie", "ヨーロッパオオライチョウ"),
    ("cassenoix", "Spotted Nutcracker", "ホシガラス"),
    ("salamandre tachetée", "Fire Salamander", "ファイアサラマンダー"),
    ("vipère aspic", "Asp Viper", "アスプクサリヘビ"),
    ("papillon apollon", "Apollo Butterfly", "アポロウスバシロチョウ"),
    ("truite", "Brown Trout", "ブラウントラウト"),
    ("omble chevalier", "Arctic Char", "ホッキョクイワナ"),
    ("féra", "Common Whitefish", "シロマス"),
    ("brochet", "Northern Pike", "カワカマス"),
    ("cygne", "Mute Swan", "コブハクチョウ"),
    ("grèbe huppé", "Great Crested Grebe", "カンムリカイツブリ"),
    ("écrevisse", "Crayfish", "ザリガニ"),
    ("cigogne blanche", "White Stork", "シュバシコウ"),
];

/// Un nom traduit : en anglais (forme pleine et forme devant un autre nom) et en japonais.
#[derive(Clone, Debug, Default)]
struct T {
    en: String,
    attr: String,
    ja: String,
}

impl T {
    fn new(en: &str, ja: &str) -> T {
        let (attr, full) = en.split_once('|').unwrap_or((en, en));
        T { en: full.to_string(), attr: attr.to_string(), ja: ja.to_string() }
    }
}

/// Minuscules sans accents (les voyelles longues du rōmaji comprises), et « œ » en « oe » : la clé des lexiques.
fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'é' | 'è' | 'ê' | 'ë' | 'ē' => out.push('e'),
            'à' | 'â' | 'ä' | 'ā' => out.push('a'),
            'î' | 'ï' | 'ī' => out.push('i'),
            'ô' | 'ö' | 'ō' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ū' => out.push('u'),
            'ç' => out.push('c'),
            'œ' => out.push_str("oe"),
            '’' => out.push('\''),
            c => out.push(c),
        }
    }
    out
}

struct Lex {
    words: HashMap<String, T>,
    adjs: HashMap<String, (&'static str, &'static str)>,
    kanji: HashMap<String, (&'static str, bool)>,
    whole: HashMap<String, T>,
    /// Le plus grand nombre de mots d'une entrée.
    longest: usize,
}

fn lex() -> &'static Lex {
    static LEX: OnceLock<Lex> = OnceLock::new();
    LEX.get_or_init(|| {
        let n = |k: &str| tokens(k).len();
        let mut longest = 1;
        let mut words = HashMap::new();
        for (fr, en, ja) in WORDS {
            longest = longest.max(n(fr));
            words.insert(fold(fr), T::new(en, ja));
        }
        let mut adjs = HashMap::new();
        for (fr, en, ja) in ADJS {
            longest = longest.max(n(fr));
            adjs.insert(fold(fr), (*en, *ja));
        }
        let mut kanji = HashMap::new();
        for (r, ja) in KANJI {
            longest = longest.max(n(r));
            kanji.insert(fold(r), ja.strip_prefix('+').map_or((*ja, false), |j| (j, true)));
        }
        let mut whole = HashMap::new();
        for (fr, en, ja) in WHOLE {
            longest = longest.max(n(fr));
            whole.insert(fold(fr), T::new(en, ja));
        }
        Lex { words, adjs, kanji, whole, longest }
    })
}

/// Les mots d'un nom, l'élision à part : « d'akagane » donne « d' » et « akagane ».
fn tokens(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for w in s.split(' ').filter(|w| !w.is_empty()) {
        let k = fold(w);
        if (k.starts_with("d'") || k.starts_with("l'")) && w.len() > 2 {
            let cut = w.char_indices().nth(2).map_or(w.len(), |(i, _)| i);
            out.push(&w[..cut]);
            out.push(&w[cut..]);
        } else {
            out.push(w);
        }
    }
    out
}

/// La clé de plusieurs mots : « gorgé d'eau ».
fn key(toks: &[&str]) -> String {
    let mut k = String::new();
    for t in toks {
        if !k.is_empty() && !k.ends_with('\'') {
            k.push(' ');
        }
        k.push_str(&fold(t));
    }
    k
}

/// Ce qu'est un groupe de mots du nom.
enum Seg {
    Whole(T),
    Word(T),
    Adj(&'static str, &'static str),
    Jp(&'static str, bool),
    /// Un mot que le lexique ne connaît pas : un mot japonais, écrit en katakana.
    Other,
    Prep,
}

/// Le groupe le plus long qui commence au mot `i` : (sa longueur, ce qu'il est). Le premier mot d'un groupe nominal
/// est un nom ; les adjectifs ne viennent qu'après.
fn seg(toks: &[&str], i: usize, first: bool) -> (usize, Seg) {
    let l = lex();
    for n in (1..=l.longest.min(toks.len() - i)).rev() {
        let k = key(&toks[i..i + n]);
        if let Some(t) = l.whole.get(&k) {
            return (n, Seg::Whole(t.clone()));
        }
        if !first {
            if let Some((en, ja)) = l.adjs.get(&k) {
                return (n, Seg::Adj(en, ja));
            }
        }
        if let Some(t) = l.words.get(&k).filter(|_| n > 1 || first || !l.adjs.contains_key(&k)) {
            return (n, Seg::Word(t.clone()));
        }
        if let Some((ja, m)) = l.kanji.get(&k) {
            return (n, Seg::Jp(ja, *m));
        }
        if n == 1 && matches!(k.as_str(), "de" | "d'" | "du" | "des" | "en" | "au" | "aux" | "a") {
            return (1, Seg::Prep);
        }
    }
    (1, Seg::Other)
}

/// Le mot japonais tel qu'il s'écrit en anglais : sa première lettre en capitale.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Les syllabes du rōmaji en katakana, des plus longues aux plus courtes.
const KANA: &[(&str, &str)] = &[
    ("kya", "キャ"), ("kyu", "キュ"), ("kyo", "キョ"), ("gya", "ギャ"), ("gyu", "ギュ"), ("gyo", "ギョ"),
    ("sha", "シャ"), ("shi", "シ"), ("shu", "シュ"), ("she", "シェ"), ("sho", "ショ"), ("cha", "チャ"),
    ("chi", "チ"), ("chu", "チュ"), ("che", "チェ"), ("cho", "チョ"), ("tsu", "ツ"), ("nya", "ニャ"),
    ("nyu", "ニュ"), ("nyo", "ニョ"), ("hya", "ヒャ"), ("hyu", "ヒュ"), ("hyo", "ヒョ"), ("bya", "ビャ"),
    ("byu", "ビュ"), ("byo", "ビョ"), ("pya", "ピャ"), ("pyu", "ピュ"), ("pyo", "ピョ"), ("mya", "ミャ"),
    ("myu", "ミュ"), ("myo", "ミョ"), ("rya", "リャ"), ("ryu", "リュ"), ("ryo", "リョ"), ("dzu", "ヅ"),
    ("ka", "カ"), ("ki", "キ"), ("ku", "ク"), ("ke", "ケ"), ("ko", "コ"), ("ga", "ガ"), ("gi", "ギ"),
    ("gu", "グ"), ("ge", "ゲ"), ("go", "ゴ"), ("sa", "サ"), ("si", "シ"), ("su", "ス"), ("se", "セ"),
    ("so", "ソ"), ("za", "ザ"), ("ji", "ジ"), ("zi", "ジ"), ("zu", "ズ"), ("ze", "ゼ"), ("zo", "ゾ"),
    ("ja", "ジャ"), ("ju", "ジュ"), ("je", "ジェ"), ("jo", "ジョ"), ("ta", "タ"), ("ti", "ティ"), ("tu", "トゥ"),
    ("te", "テ"), ("to", "ト"), ("da", "ダ"), ("di", "ディ"), ("du", "ドゥ"), ("de", "デ"), ("do", "ド"),
    ("na", "ナ"), ("ni", "ニ"), ("nu", "ヌ"), ("ne", "ネ"), ("no", "ノ"), ("ha", "ハ"), ("hi", "ヒ"),
    ("fu", "フ"), ("hu", "フ"), ("he", "ヘ"), ("ho", "ホ"), ("fa", "ファ"), ("fi", "フィ"), ("fe", "フェ"),
    ("fo", "フォ"), ("ba", "バ"), ("bi", "ビ"), ("bu", "ブ"), ("be", "ベ"), ("bo", "ボ"), ("pa", "パ"),
    ("pi", "ピ"), ("pu", "プ"), ("pe", "ペ"), ("po", "ポ"), ("ma", "マ"), ("mi", "ミ"), ("mu", "ム"),
    ("me", "メ"), ("mo", "モ"), ("ya", "ヤ"), ("yu", "ユ"), ("yo", "ヨ"), ("ra", "ラ"), ("ri", "リ"),
    ("ru", "ル"), ("re", "レ"), ("ro", "ロ"), ("wa", "ワ"), ("wo", "ヲ"), ("wi", "ウィ"), ("we", "ウェ"),
    ("a", "ア"), ("i", "イ"), ("u", "ウ"), ("e", "エ"), ("o", "オ"),
];

/// Un mot en rōmaji écrit en katakana (« Kōfu » donne コーフ) ; rien si ce n'est pas du rōmaji.
fn kana(word: &str) -> Option<String> {
    // Les voyelles longues : la voyelle, puis le trait d'allongement.
    let mut w = String::new();
    for c in word.chars().flat_map(char::to_lowercase) {
        match c {
            'ā' | 'ē' | 'ī' | 'ō' | 'ū' => {
                w.push_str(&fold(&c.to_string()));
                w.push(':');
            }
            '-' | '\'' => {}
            c if c.is_ascii_lowercase() => w.push(c),
            _ => return None,
        }
    }
    let b = w.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == b':' {
            out.push('ー');
            i += 1;
        } else if c == b'n' && !matches!(next, Some(b'a' | b'i' | b'u' | b'e' | b'o' | b'y')) {
            out.push('ン');
            i += 1;
        } else if !b"aiueon".contains(&c) && (next == Some(c) || (c == b't' && next == Some(b'c'))) {
            out.push('ッ');
            i += 1;
        } else {
            let (r, k) = KANA.iter().find(|(r, _)| w[i..].starts_with(r))?;
            out.push_str(k);
            i += r.len();
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Un mot japonais : en anglais tel quel (capitale en tête), en japonais en kanji, sinon en katakana.
fn jp(tok: &str, ja: Option<&str>) -> T {
    let ja = ja.map(str::to_string).or_else(|| kana(tok)).unwrap_or_else(|| tok.to_string());
    let en = cap(tok);
    T { attr: en.clone(), en, ja }
}

/// Un nom traduit : son groupe nominal (nom, mots japonais, adjectifs), puis son complément.
fn np(toks: &[&str]) -> T {
    // Un article en tête (« la yamauba ») ne se traduit pas.
    let toks = match toks.first().map(|t| fold(t)) {
        Some(a) if toks.len() > 1 && matches!(a.as_str(), "la" | "le" | "les" | "l'" | "un" | "une") => &toks[1..],
        _ => toks,
    };
    if toks.is_empty() {
        return T::default();
    }
    let l = lex();
    if let Some(t) = l.whole.get(&key(toks)) {
        return t.clone();
    }
    // Les groupes de mots, et la place des prépositions.
    let mut segs = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let (n, s) = seg(toks, i, i == 0);
        segs.push((i, n, s));
        i += n;
    }
    // « X au bout d'un Y » : un X porté par un Y (« Daikon on a Stick »).
    if let Some(p) = (1..toks.len().saturating_sub(3)).find(|p| key(&toks[*p..p + 4]) == "au bout d'un") {
        let (a, b) = (np(&toks[..p]), np(&toks[p + 4..]));
        return T { en: format!("{} on a {}", a.attr, b.en), attr: format!("{} on a {}", a.attr, b.en), ja: format!("{}付きの{}", a.ja, b.ja) };
    }
    // « X à Y » : un X qui porte un Y (« Fune with Chest ») ; « X à Y de Z » : un X à Y, fait de Z.
    if let Some(&(p, _, _)) = segs.iter().find(|(p, _, s)| *p > 0 && matches!(s, Seg::Prep) && fold(toks[*p]) == "a") {
        let rest = &toks[p + 1..];
        let (b, comp) = match segs.iter().find(|(q, _, s)| *q > p + 1 && matches!(s, Seg::Prep)) {
            Some(&(q, _, _)) => (&toks[p + 1..q], Some(&toks[q + 1..])),
            None => (rest, None),
        };
        let (a, b) = (np(&toks[..p]), np(b));
        let mut t = T { en: format!("{} with {}", a.en, b.en), attr: format!("{} with {}", a.attr, b.en), ja: format!("{}付きの{}", b.ja, a.ja) };
        if let Some(c) = comp {
            let c = np(c);
            t = T { en: format!("{} {}", c.attr, t.en), attr: format!("{} {}", c.attr, t.attr), ja: format!("{}の{}", c.ja, t.ja) };
        }
        return t;
    }
    // Le complément (« de », « en », « du »…) : il vient avant le nom, en anglais comme en japonais.
    let (head, comp) = match segs.iter().position(|(p, _, s)| *p > 0 && matches!(s, Seg::Prep)) {
        Some(k) => (&segs[..k], Some(np(&toks[segs[k].0 + 1..]))),
        None => (&segs[..], None),
    };
    let mut noun: Option<T> = None;
    let mut jps: Vec<(T, bool)> = Vec::new();
    let mut adjs: Vec<(&str, &str)> = Vec::new();
    for (p, n, s) in head {
        match s {
            Seg::Whole(t) | Seg::Word(t) if noun.is_none() && jps.is_empty() => noun = Some(t.clone()),
            Seg::Whole(t) | Seg::Word(t) => jps.push((t.clone(), true)),
            Seg::Adj(en, ja) => adjs.push((en, ja)),
            Seg::Jp(ja, m) => jps.push((jp(&toks[*p..p + n].join(" "), Some(ja)), *m)),
            Seg::Other | Seg::Prep => jps.push((jp(toks[*p], None), false)),
        }
    }
    // Les adjectifs, du plus éloigné du nom au plus proche (« Waxed Oxidized Cut Akagane »).
    let mut en: Vec<String> = adjs.iter().rev().map(|(e, _)| e.to_string()).collect();
    let mut ja: String = adjs.iter().rev().map(|(_, j)| *j).collect();
    if let Some(c) = &comp {
        en.push(c.attr.clone());
        ja.push_str(&c.ja);
        ja.push('の');
    }
    en.extend(jps.iter().map(|(t, _)| t.en.clone()));
    // En japonais, le mot japonais nomme la chose (« Hache ono », un 斧), à moins qu'il ne la qualifie seulement.
    ja.extend(jps.iter().map(|(t, _)| t.ja.as_str()));
    if jps.iter().all(|(_, m)| *m) {
        if let Some(n) = &noun {
            ja.push_str(&n.ja);
        }
    }
    let base = en.join(" ");
    match noun {
        Some(n) => {
            let sep = if base.is_empty() { "" } else { " " };
            T { en: format!("{base}{sep}{}", n.en), attr: format!("{base}{sep}{}", n.attr), ja }
        }
        None => T { en: base.clone(), attr: base, ja },
    }
}

/// Un nom propre entre guillemets (un titre de disque, un motif de tesson) : tel quel, ou en kanji ou katakana.
fn proper(s: &str) -> T {
    let mut ja = String::new();
    for (k, w) in s.split(' ').enumerate() {
        let (inner, open, close) = match w.strip_prefix('(').and_then(|w| w.strip_suffix(')')) {
            Some(i) => (i, "（", "）"),
            None => (w, "", ""),
        };
        if k > 0 && open.is_empty() {
            ja.push('・');
        }
        let j = lex().kanji.get(&fold(inner)).map(|(j, _)| j.to_string()).or_else(|| kana(inner)).unwrap_or_else(|| inner.to_string());
        ja.push_str(&format!("{open}{j}{close}"));
    }
    T { en: s.to_string(), attr: s.to_string(), ja }
}

/// Un nom du jeu dans l'autre langue (1 : anglais, 2 : japonais).
fn translate(s: &str) -> T {
    // La bête, pas sa viande.
    if matches!(s, "Mouton" | "mouton") {
        return T::new("Sheep", "羊");
    }
    // « Ezu n° 3 », « Fiole du mauvais présage III » : le nombre reste.
    if let Some((a, n)) = s.rsplit_once(" n° ") {
        let t = translate(a);
        return T { en: format!("{} #{n}", t.en), attr: format!("{} #{n}", t.attr), ja: format!("{} No.{n}", t.ja) };
    }
    if let Some((a, n)) = s.rsplit_once(' ').filter(|(_, n)| matches!(*n, "I" | "II" | "III" | "IV" | "V")) {
        let t = translate(a);
        return T { en: format!("{} {n}", t.en), attr: format!("{} {n}", t.attr), ja: format!("{} {n}", t.ja) };
    }
    // « Gabarit maki-e Hana » : le gabarit d'un motif.
    if let Some(m) = s.strip_prefix("Gabarit maki-e ") {
        let p = proper(m);
        return T { en: format!("{m} Maki-e Template"), attr: format!("{m} Maki-e Template"), ja: format!("蒔絵の型「{}」", p.ja) };
    }
    // « Tesson « Kōfu » » : le nom, puis son titre.
    if let Some((a, b)) = s.strip_suffix(" »").and_then(|r| r.split_once(" « ")) {
        let (a, b) = (translate(a), proper(b));
        return T { en: format!("{} \"{}\"", a.en, b.en), attr: format!("{} \"{}\"", a.attr, b.en), ja: format!("{}「{}」", a.ja, b.ja) };
    }
    // « Katagami (vent kaze) », « Teinture rouge (akane) ».
    if let Some((a, b)) = s.strip_suffix(')').and_then(|r| r.split_once(" (")) {
        let (a, b) = (translate(a), translate(b));
        return T { en: format!("{} ({})", a.en, b.en), attr: format!("{} ({})", a.attr, b.en), ja: format!("{}（{}）", a.ja, b.ja) };
    }
    // « Ema d'invocation : kitsune » : l'ema du kitsune.
    if let Some((a, b)) = s.split_once(" : ") {
        let (a, b) = (translate(a), translate(b));
        return T { en: format!("{} {}", b.attr, a.en), attr: format!("{} {}", b.attr, a.attr), ja: format!("{}の{}", b.ja, a.ja) };
    }
    np(&tokens(s))
}

/// Un nom traduit ; un nom en minuscules (« cerf ») le reste.
fn render(s: &str) -> T {
    let t = translate(s);
    if s.chars().next().is_some_and(char::is_lowercase) {
        let low = |x: &str| {
            let mut c = x.chars();
            c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
        };
        return T { en: low(&t.en), attr: low(&t.attr), ja: t.ja };
    }
    t
}

/// Les noms du jeu : ceux de ses objets et de ses blocs (avec leurs couleurs), et de ses créatures.
fn known() -> &'static HashSet<String> {
    static KNOWN: OnceLock<HashSet<String>> = OnceLock::new();
    KNOWN.get_or_init(|| {
        use shared::items;
        let mut set = HashSet::new();
        for id in shared::commands::all_items() {
            if id >= shared::apport::ELEMENTS && shared::apport::est_objet(id) {
                continue;
            }
            let modded = shared::mods::with_item(id, |_| ()).is_some() || (shared::blocks::is_block_item(id) && shared::mods::with(id as shared::blocks::B, |_| ()).is_some());
            if !modded {
                set.insert(items::name(id));
            }
        }
        for c in shared::dyes::MASC {
            set.insert(format!("Kinchaku {c}"));
            set.insert(format!("Zabuton {c}"));
            set.insert(format!("{} {c}", items::name(items::SHIELD)));
        }
        set.insert("Hata des nobushi".to_string());
        set.insert("Hōi-ban aimanté".to_string());
        for k in 0..=255u8 {
            set.insert(shared::ezu::explorer_name(k).to_string());
        }
        for k in (0..=255).chain(shared::betes::toutes()) {
            let label = shared::mobs::label(k);
            let bare = ["un ", "une ", "des ", "le ", "la ", "l'"].iter().find_map(|a| label.strip_prefix(a)).unwrap_or(&label).to_string();
            set.insert(cap(&bare));
            set.insert(bare);
        }
        set
    })
}

/// Taille au-dela de laquelle le cache repart de zero : il ne grossit jamais sans fin.
const CACHE_MAX: usize = 4096;

thread_local! {
    /// Un cache par langue (1 : anglais, 2 : japonais), lu sans rien allouer.
    static CACHE: RefCell<[HashMap<String, Option<String>>; 3]> = RefCell::new(Default::default());
}

thread_local! {
    /// Les noms des pays et des mods de la partie, en anglais puis en japonais.
    static AJOUTS: RefCell<[HashMap<String, String>; 2]> = RefCell::new(Default::default());
}

/// Les noms que les paquets de la partie traduisent (nom francais -> nom), dans la langue `lang` ; vide : plus aucun.
pub fn ajouts(lang: u8, noms: HashMap<String, String>) {
    AJOUTS.with(|a| a.borrow_mut()[(lang as usize).clamp(1, 2) - 1] = noms);
    CACHE.with(|c| c.borrow_mut().iter_mut().for_each(|m| m.clear()));
}

/// « Élément : fer (Fe) », « Minéral : malachite » : leur nom dans la langue `lang`.
fn tableau(s: &str, lang: u8) -> Option<String> {
    use shared::planete::{elements, mineraux};
    let l = (lang as usize).min(2);
    if let Some(e) = s.strip_prefix("Élément : ") {
        let e = elements::tous().iter().find(|x| e.strip_prefix(x.noms[0]).is_some_and(|r| r.starts_with(" (")))?;
        return Some(if l == 2 { format!("元素：{}（{}）", e.noms[2], e.symbole) } else { format!("Element: {} ({})", e.noms[1], e.symbole) });
    }
    static T: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    let m = s.strip_prefix("Minéral : ")?;
    let m = &mineraux::tous()[*T.get_or_init(|| mineraux::tous().iter().enumerate().map(|(k, m)| (m.noms[0], k)).collect()).get(m)?];
    Some(match l {
        2 if !m.noms[2].is_empty() => format!("鉱物：{}", m.noms[2]),
        2 => format!("鉱物：{}", cap(m.noms[1])),
        _ => format!("Mineral: {}", cap(m.noms[1])),
    })
}

/// Les mots que les tables du jeu ecrivent sans accents (les commandes les lisent ainsi), et comme on les lit.
const ACCENTS: &[(&str, &str)] = &[
    ("a", "à"), ("ames", "âmes"), ("baton", "bâton"), ("batons", "bâtons"), ("bibliotheque", "bibliothèque"), ("ble", "blé"), ("cafe", "café"), ("cecite", "cécité"), ("celeste", "céleste"), ("celestes", "célestes"),
    ("cedre", "cèdre"), ("chene", "chêne"), ("chevre", "chèvre"), ("cle", "clé"), ("condamnee", "condamnée"), ("creme", "crème"), ("degats", "dégâts"), ("dore", "doré"), ("doree", "dorée"), ("echelle", "échelle"), ("eclat", "éclat"),
    ("eclatante", "éclatante"), ("ecorce", "écorce"), ("enchante", "enchanté"), ("epee", "épée"), ("epine", "épine"), ("epreuve", "épreuve"), ("erable", "érable"), ("etabli", "établi"), ("etoile", "étoile"), ("eveil", "éveil"),
    ("experience", "expérience"), ("fermente", "fermenté"), ("fleche", "flèche"), ("fleches", "flèches"), ("foret", "forêt"), ("fusee", "fusée"), ("gateau", "gâteau"), ("grace", "grâce"), ("hate", "hâte"), ("heros", "héros"),
    ("hetre", "hêtre"), ("ile", "île"), ("infeste", "infesté"), ("invisibilite", "invisibilité"), ("jambieres", "jambières"), ("labouree", "labourée"), ("laquees", "laquées"), ("levitation", "lévitation"), ("lievre", "lièvre"),
    ("malediction", "malédiction"), ("mere", "mère"), ("nausee", "nausée"), ("oeil", "œil"), ("oeuf", "œuf"), ("pate", "pâte"), ("peche", "pêche"), ("pecheur", "pêcheur"), ("pepite", "pépite"), ("pepites", "pépites"),
    ("piece", "pièce"), ("presage", "présage"), ("regeneration", "régénération"), ("remede", "remède"), ("renforcee", "renforcée"), ("resistance", "résistance"), ("roti", "rôti"), ("satiete", "satiété"), ("sculptee", "sculptée"),
    ("seche", "séché"), ("stele", "stèle"), ("tassee", "tassée"), ("tenebres", "ténèbres"), ("the", "thé"), ("theier", "théier"), ("tremie", "trémie"),
];
/// Un nom du jeu tel qu'il s'ecrit en francais, avec ses accents ; rien s'il n'a rien a changer.
pub fn francais(s: &str) -> Option<String> {
    if s.is_empty() || s.len() > 90 || !s.starts_with(|c: char| c.is_alphabetic()) {
        return None;
    }
    let keep = !s.bytes().any(|b| b.is_ascii_digit());
    CACHE.with(|c| {
        if let Some(t) = c.borrow()[0].get(s) {
            return t.clone();
        }
        let base = s.rsplit_once(" n° ").map_or(s, |(a, _)| a);
        let base = base.rsplit_once(' ').filter(|(_, n)| matches!(*n, "I" | "II" | "III" | "IV" | "V")).map_or(base, |(a, _)| a);
        let t = (known().contains(base) || shared::effects::DEFS.iter().any(|d| d.name == base)).then(|| {
            let mut out = String::with_capacity(s.len() + 4);
            for mot in s.split_inclusive(|c: char| !c.is_alphabetic()) {
                let nu = mot.trim_end_matches(|c: char| !c.is_alphabetic());
                let bas = nu.to_lowercase();
                match ACCENTS.iter().find(|a| a.0 == bas) {
                    Some(a) => out.push_str(&if bas == nu { a.1.to_string() } else { cap(a.1) }),
                    None => out.push_str(nu),
                }
                out.push_str(&mot[nu.len()..]);
            }
            out
        });
        let t = t.filter(|t| t != s);
        if keep {
            let mut c = c.borrow_mut();
            if c[0].len() >= CACHE_MAX {
                c[0].clear();
            }
            c[0].insert(s.to_string(), t.clone());
        }
        t
    })
}

/// Un nom du jeu dans la langue `lang` (1 : anglais, 2 : japonais) ; rien si ce n'est pas un nom du jeu.
pub fn name(s: &str, lang: u8) -> Option<String> {
    if lang == 0 || s.is_empty() {
        return None;
    }
    if let Some(t) = AJOUTS.with(|a| a.borrow()[(lang as usize).min(2) - 1].get(s).cloned()) {
        return Some(t);
    }
    // Les elements et les mineraux portent leurs noms dans leurs tables.
    if let Some(n) = tableau(s, lang) {
        return Some(n);
    }
    // Un texte qui porte des chiffres change sans cesse (lignes de F3, compteurs) : on ne le garde pas.
    let keep = !s.bytes().any(|b| b.is_ascii_digit());
    let lang_i = (lang as usize).min(2);
    CACHE.with(|c| {
        if let Some(t) = c.borrow()[lang_i].get(s) {
            return t.clone();
        }
        let base = s.rsplit_once(" n° ").map_or(s, |(a, _)| a);
        let base = base.rsplit_once(' ').filter(|(_, n)| matches!(*n, "I" | "II" | "III" | "IV" | "V")).map_or(base, |(a, _)| a);
        let t = known().contains(base).then(|| {
            let t = render(s);
            if lang == 2 { t.ja } else { t.en }
        });
        if keep {
            let mut c = c.borrow_mut();
            if c[lang_i].len() >= CACHE_MAX {
                c[lang_i].clear();
            }
            c[lang_i].insert(s.to_string(), t.clone());
        }
        t
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les mots qu'aucun lexique ne connaît et qui ne s'écrivent pas en kana : des mots français oubliés.
    fn unknown_words(s: &str) -> Vec<String> {
        let s = s.replace(['(', ')', '«', '»', ':'], " ");
        let toks = tokens(&s);
        let mut out = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            let (n, sg) = seg(&toks, i, false);
            let (n2, sg2) = seg(&toks, i, true);
            let (n, sg) = if n2 > n { (n2, sg2) } else { (n, sg) };
            if matches!(sg, Seg::Other) && kana(toks[i]).is_none() && !matches!(toks[i], "I" | "II" | "III" | "IV" | "V") && !matches!(fold(toks[i]).as_str(), "la" | "le" | "les" | "un" | "une" | "bout") {
                out.push(toks[i].to_string());
            }
            i += n;
        }
        out
    }

    fn en(s: &str) -> String {
        render(s).en
    }
    fn ja(s: &str) -> String {
        render(s).ja
    }

    /// En français, les noms ont leurs accents, et rien d'autre ne change.
    #[test]
    fn les_noms_ont_leurs_accents() {
        for (nu, lu) in [("Tremie masu", Some("Trémie masu")), ("Etabli", Some("Établi")), ("Canne a peche", Some("Canne à pêche")), ("Hate II", Some("Hâte II")), ("Pioche en fer", None), ("The cat", None)] {
            assert_eq!(francais(nu).as_deref(), lu, "{nu}");
        }
        assert_eq!(crate::langue::tr("64 × Fleche"), "64 × Flèche");
        for (nu, lu) in ACCENTS {
            assert_eq!(fold(lu).replace('œ', "oe"), *nu, "{lu}");
        }
    }

    /// Les noms se lisent comme Minecraft les écrit en anglais et en japonais.
    #[test]
    fn names_in_english_and_japanese() {
        assert_eq!(en("Marches de shikkui vert clair"), "Lime Shikkui Stairs");
        assert_eq!(ja("Marches de shikkui vert clair"), "黄緑色の漆喰の階段");
        assert_eq!(en("Demi-bloc d'akagane taille rokusho cire"), "Waxed Oxidized Cut Akagane Slab");
        assert_eq!(en("Pioche en fer"), "Iron Pickaxe");
        assert_eq!(ja("Pioche en fer"), "鉄のツルハシ");
        assert_eq!(en("Hache ono en bois"), "Wooden Ono Axe");
        assert_eq!(ja("Hache ono en bois"), "木の斧");
        assert_eq!(en("Planches de sakura"), "Sakura Planks");
        assert_eq!(ja("Planches de sakura"), "桜の板材");
        assert_eq!(en("Demi-bloc de briques de sumi-ishi"), "Sumi-ishi Brick Slab");
        assert_eq!(en("Fune a malle de hirugi"), "Hirugi Fune with Chest");
        assert_eq!(en("Daikon au bout d'un baton"), "Daikon on a Stick");
        assert_eq!(en("Ema d'invocation : kitsune"), "Kitsune Summoning Ema");
        assert_eq!(ja("Ema d'invocation : kitsune"), "狐の召喚の絵馬");
        assert_eq!(en("Tesson « Kōfu »"), "Sherd \"Kōfu\"");
        assert_eq!(ja("Tesson « Kōfu »"), "陶片「コーフ」");
        assert_eq!(en("Teinture rouge (akane)"), "Red Dye (Akane)");
        assert_eq!(ja("Teinture rouge (akane)"), "赤色の染料（茜）");
        assert_eq!(en("Pierres d'ishigaki moussues à ishi-mushi"), "Infested Mossy Ishigaki Stones");
        assert_eq!(en("Obsidienne en larmes"), "Crying Obsidian");
        assert_eq!(en("Cloison shoji bleue"), "Blue Shoji Pane");
        assert_eq!(ja("Cloison shoji bleue"), "青色の障子仕切り");
        assert_eq!(en("cerf"), "deer");
        assert_eq!(ja("Kitsune"), "狐");
        assert_eq!(en("Ezu n° 3"), "Ezu #3");
        assert_eq!(en("Katagami (bordure yamagata)"), "Katagami (Yamagata Border)");
        assert_eq!(ja("les kiba d'un onmyōji"), "陰陽師の牙");
        assert_eq!(kana("Kōfu").as_deref(), Some("コーフ"));
        assert_eq!(kana("Tsukkomi").as_deref(), Some("ツッコミ"));
        assert_eq!(kana("ganbare").as_deref(), Some("ガンバレ"));
        assert!(kana("Bloc").is_none());
        // Seuls les noms du jeu se traduisent ; une ligne du chat reste telle quelle.
        assert_eq!(name("Pioche en fer", 1).as_deref(), Some("Iron Pickaxe"));
        assert_eq!(name("Ren : sakura", 1), None);
        assert_eq!(name("Pioche en fer", 0), None);
    }

    /// Chaque nom du jeu se traduit : l'anglais sans mot français, le japonais sans lettre latine et dessiné par la
    /// police ; deux choses différentes ne portent jamais le même nom.
    #[test]
    fn every_name_is_translated() {
        let french = ["de", "du", "des", "en", "à", "au", "aux", "le", "la", "les", "un", "une"];
        let mut seen_en: HashMap<String, String> = HashMap::new();
        let mut seen_ja: HashMap<String, String> = HashMap::new();
        let mut bad = Vec::new();
        let mut names: Vec<&String> = known().iter().collect();
        names.sort();
        for fr in names {
            let t = render(fr);
            let low = t.en.to_lowercase();
            let frenchy = low.split([' ', '(', ')', '"']).any(|w| french.contains(&w) || w.starts_with("d'") || w.chars().any(|c| "éèêçœàâùî".contains(c)));
            if t.en.is_empty() || frenchy {
                bad.push(format!("EN {fr} → {}", t.en));
            }
            if t.ja.is_empty() || t.ja.chars().any(|c| c.is_ascii_alphabetic() && !t.ja.contains("No.")) || t.ja.chars().any(|c| !c.is_ascii() && crate::font::shape(c).is_none()) {
                bad.push(format!("JA {fr} → {}", t.ja));
            }
            for w in unknown_words(fr) {
                bad.push(format!("mot inconnu {w} ({fr})"));
            }
            // Le nom en minuscules d'une créature double celui en capitales.
            let k = fr.to_lowercase();
            for (seen, out) in [(&mut seen_en, t.en.to_lowercase()), (&mut seen_ja, t.ja.clone())] {
                if let Some(other) = seen.get(&out).filter(|o| o.to_lowercase() != k) {
                    bad.push(format!("même nom {out} : {other} / {fr}"));
                }
                seen.insert(out, fr.clone());
            }
        }
        assert!(bad.is_empty(), "{} noms :\n{}", bad.len(), bad.join("\n"));
    }
}
