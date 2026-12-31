//! G21 : la langue de l'interface (l'écran « Langue » de Minecraft) : le français, la langue du jeu, l'anglais ou
//! (G75) le japonais, écrit avec la police à points Misaki (`font::ja_index`).
//! - le choix se garde dans les paramètres (`langue=fr|en|ja`) ;
//! - la traduction se fait au moment de dessiner : un texte connu est remplacé tel quel ; un texte « libellé : valeur »
//!   voit son libellé traduit, et sa valeur aussi quand c'est un mot connu (oui, non, auto…) ; « libellé (n) » garde
//!   son nombre ;
//! - (G113) les noms des blocs, des objets et des créatures se traduisent aussi (`namae.rs`).
use std::borrow::Cow;
use std::cell::Cell;

/// Les langues : (code, nom dans sa langue).
pub const LANGS: [(&str, &str); 3] = [("fr", "Français"), ("en", "English"), ("ja", "日本語")];

thread_local! {
    static LANG: Cell<u8> = const { Cell::new(0) };
}

pub fn set(lang: u8) {
    LANG.with(|l| l.set(lang.min(LANGS.len() as u8 - 1)));
}

pub fn get() -> u8 {
    LANG.with(|l| l.get())
}

/// Le code d'une langue (« fr », « en ») vers son numéro.
pub fn of_code(code: &str) -> Option<u8> {
    LANGS.iter().position(|l| l.0 == code).map(|k| k as u8)
}

/// Les textes de l'interface et leur traduction anglaise.
const EN: &[(&str, &str)] = &[
    ("Accessibilité", "Accessibility"),
    ("Ajouter un ami : son pseudo", "Add a friend: their name"),
    ("Amis", "Friends"),
    ("Annonce", "Now playing toast"),
    ("Attaquer : bascule", "Attack: toggle"),
    ("Aucun message.", "No messages."),
    ("Balancement de la caméra", "View bobbing"),
    ("Bibliothèque", "Library"),
    ("Bibliothèque indisponible", "Library unavailable"),
    ("Capture d'écran", "Take screenshot"),
    ("Carnet du pèlerin", "Pilgrim's notebook"),
    ("Champ de vision", "FOV"),
    ("Changer de mode de jeu", "Switch game mode"),
    ("Effets de spectateur", "Toggle spectator shader effects"),
    ("Changer de vue", "Toggle perspective"),
    ("Chargement...", "Loading..."),
    ("Charger une barre (créatif)", "Load hotbar (creative)"),
    ("Caméra cinématique", "Cinematic camera"),
    ("Bordures des chunks", "Chunk borders"),
    ("Barre des amis", "Friends bar"),
    ("Complet", "Full"),
    ("Compte", "Account"),
    ("Confirmer ?", "Confirm?"),
    ("Contour du bloc contrasté", "High contrast block outline"),
    ("Contours à l'encre", "Ink outlines"),
    ("Contrôles", "Controls"),
    ("Courir", "Sprint"),
    ("Courir : bascule", "Sprint: toggle"),
    ("Demandes envoyées", "Sent requests"),
    ("Demandes reçues", "Received requests"),
    ("Difficulté", "Difficulty"),
    ("Temps", "Time"),
    ("Distance de vue", "Render distance"),
    ("Distance de simulation", "Simulation distance"),
    ("Distance des entités", "Entity distance"),
    ("Distorsions", "Distortion effects"),
    ("Double appui pour courir", "Sprint window"),
    ("Durée des notifications", "Notification time"),
    ("Effets sur le champ", "FOV effects"),
    ("Emaki des exploits", "Advancements"),
    ("Exploits", "Advancements"),
    ("Exporter les ressources", "Export resources"),
    ("Fond des textes", "Text background opacity"),
    ("Garder la barre (créatif)", "Save hotbar (creative)"),
    ("Hors ligne", "Offline"),
    ("Images par seconde", "Max framerate"),
    ("Images à l'inactivité", "Inactivity FPS limit"),
    ("Inclinaison au coup", "Damage tilt"),
    ("Indicateur d'attaque", "Attack indicator"),
    ("Infos de débogage réduites", "Reduced debug info"),
    ("Informations à l'écran", "Debug screen"),
    ("Interface basse résolution", "Low resolution interface"),
    ("Inventaire", "Inventory"),
    ("Jeter l'objet tenu", "Drop selected item"),
    ("Jouer", "Play"),
    ("Solo", "Singleplayer"),
    ("Multijoueur", "Multiplayer"),
    ("En ligne", "Online"),
    ("Signaler", "Report"),
    ("Propos haineux", "Hate speech"),
    ("Harcèlement ou intimidation", "Harassment or bullying"),
    ("Menace de faire du mal", "Imminent harm"),
    ("Diffamation, usurpation ou fausses informations", "Defamation, impersonation or false information"),
    ("Automutilation ou suicide", "Self-harm or suicide"),
    ("Alcool, tabac ou drogues", "Drugs, alcohol or tobacco"),
    ("Contenu sexuel non consenti", "Non-consensual intimate imagery"),
    ("Exploitation ou abus d'enfants", "Child sexual exploitation or abuse"),
    ("Terrorisme ou extrémisme violent", "Terrorism or violent extremism"),
    ("Autre", "Other"),
    ("Langue", "Language"),
    ("Le carnet arrive...", "The notebook is coming..."),
    ("Le rouleau se déroule...", "The scroll unrolls..."),
    ("Luminosité", "Brightness"),
    ("Masquer l'interface", "Hide HUD"),
    ("Masquer l'éclat des éclairs", "Hide lightning flashes"),
    ("Mes amis", "My friends"),
    ("Micro", "Microphone"),
    ("Micro indisponible", "Microphone unavailable"),
    ("Mode de jeu", "Game mode"),
    ("Mods", "Mods"),
    ("Musique", "Music frequency"),
    ("Narrateur", "Narrator"),
    ("Nuages", "Clouds"),
    ("Options du chat", "Chat settings"),
    ("Ouvrir le chat", "Open chat"),
    ("Aller ici", "Go here"),
    ("Au hasard", "Random"),
    ("Encyclopédie", "Encyclopedia"),
    ("Ce qui est là", "What is there"),
    ("Climat", "Climate"),
    ("Températures", "Temperatures"),
    ("Vents", "Winds"),
    ("Courants marins", "Ocean currents"),
    ("Pluie et neige", "Rain and snow"),
    ("Pression", "Pressure"),
    ("Humidité", "Humidity"),
    ("Cyclones", "Cyclones"),
    ("Fuseaux horaires", "Time zones"),
    ("Minéraux découverts", "Mineral localities"),
    ("Retour à la page", "Back to the page"),
    ("Carte du monde", "World map"),
    ("Carte à plat", "Flat map"),
    ("Choisir un lieu", "Pick a place"),
    ("Données de la Terre", "Earth data"),
    ("Globe", "Globe"),
    ("Rester ici", "Stay here"),
    ("C'est la pleine mer : choisissez un point plus près des terres", "This is the open sea: pick a point closer to land"),
    ("Cliquez sur la carte ; molette : zoom, glisser : se déplacer", "Click the map; wheel: zoom, drag: move"),
    ("Glisser : tourner la Terre ; molette : zoom ; clic droit : pencher ; clic : choisir", "Drag: turn the Earth; wheel: zoom; right-click: tilt; click: pick"),
    ("Paramètres", "Options"),
    ("Parler au micro", "Push to talk"),
    ("Particules", "Particles"),
    ("Parties indisponibles", "Games unavailable"),
    ("Pause", "Game menu"),
    ("Pays", "Country"),
    ("Performances", "Performance"),
    ("Personne pour le moment.", "Nobody yet."),
    ("Plein écran", "Fullscreen"),
    ("Privée", "Private"),
    ("Précédent", "Previous"),
    ("Pseudo", "Name"),
    ("Pulsation de l'obscurité", "Darkness effect"),
    ("Quitter", "Quit"),
    ("Recharger les ressources", "Reload resources"),
    ("Rechercher un mode", "Search a mode"),
    ("Rechercher une partie", "Search a game"),
    ("Rejoindre", "Join"),
    ("Reprendre", "Back to game"),
    ("Retour", "Done"),
    ("Rien encore : tout commence avec un établi.", "Nothing yet: everything starts with a workbench."),
    ("Rien encore.", "Nothing yet."),
    ("Réinitialiser", "Reset"),
    ("Résolution", "Resolution"),
    ("Définition", "Fullscreen Resolution"),
    ("S'accroupir : bascule", "Sneak: toggle"),
    ("S'accroupir, descendre en vol", "Sneak, fly down"),
    ("S'entendre (test du micro)", "Hear yourself (mic test)"),
    ("Saut automatique", "Auto-jump"),
    ("Sauter, nager, monter en vol", "Jump, swim, fly up"),
    ("Sensibilité", "Sensitivity"),
    ("Seuil de la voix", "Voice threshold"),
    ("Skin", "Skin"),
    ("Son", "Music & Sounds"),
    ("Souris inversée (gauche-droite)", "Invert mouse X"),
    ("Souris inversée (haut-bas)", "Invert mouse Y"),
    ("Sous-titres", "Show subtitles"),
    ("Statistiques", "Statistics"),
    ("Suivant", "Next"),
    ("Supprimer", "Delete"),
    ("Synchro verticale", "VSync"),
    ("Taille de l'interface", "GUI scale"),
    ("Type de monde", "World type"),
    ("Utiliser : bascule", "Use: toggle"),
    ("Avancer", "Walk forwards"),
    ("Reculer", "Walk backwards"),
    ("Aller à gauche", "Strafe left"),
    ("Aller à droite", "Strafe right"),
    ("Échanger les mains", "Swap item with offhand"),
    ("Appuyez sur la nouvelle touche", "Press the new key"),
    ("Contraste élevé", "High contrast"),
    ("Flou des menus", "Menu background blur"),
    ("Lueur des enchantements", "Glint speed"),
    ("Force de la lueur", "Glint strength"),
    ("Ombres des créatures", "Entity shadows"),
    ("Fondu des chunks", "Chunk fade"),
    ("Feuillage", "Leaves"),
    ("Niveaux de mipmap", "Mipmap levels"),
    ("Filtrage", "Texture filtering"),
    ("Sortie du son", "Device"),
    ("Molette", "Scroll sensitivity"),
    ("Défilement discret", "Discrete scrolling"),
    ("Objets d'opérateur", "Operator items tab"),
    ("Tourner avec le chariot", "Rotate with minecarts"),
    ("Vitesse du panorama", "Panorama scroll speed"),
    ("Logo monochrome", "Monochrome logo"),
    ("Masquer les phrases du titre", "Hide splash texts"),
    ("Chat", "Chat"),
    ("Couleurs du chat", "Colors"),
    ("Liens", "Web links"),
    ("Confirmer les liens", "Prompt on links"),
    ("Opacité du chat", "Chat text opacity"),
    ("Fond des lignes", "Text background opacity"),
    ("Taille du texte", "Chat text size"),
    ("Interligne", "Line spacing"),
    ("Délai du chat", "Chat delay"),
    ("Largeur", "Width"),
    ("Hauteur (ouvert)", "Focused height"),
    ("Hauteur (fermé)", "Unfocused height"),
    ("Masquer les noms correspondants", "Hide matched names"),
    ("Seulement le chat signé", "Only show secure chat"),
    ("Joueurs", "Players"),
    ("Masquer", "Hide"),
    ("Montrer", "Show"),
    ("Masqué", "Hidden"),
    ("Écran titre", "Title screen"),
    ("Réapparaître", "Respawn"),
    ("Renoncer", "Give up"),
    ("Valider", "Done"),
    ("Fermer", "Close"),
    ("Coffre", "Chest"),
    ("Four", "Furnace"),
    ("Établi", "Crafting table"),
    ("Enclume", "Anvil"),
    ("Sauvegarde", "Saving world"),
    ("Mode spectateur", "Spectator mode"),
    ("Vol activé", "Flying"),
    ("Échap pour ouvrir le menu", "Press Esc for the menu"),
    ("Recueil de recettes", "Recipe book"),
    ("Recueil des cuissons", "Smelting recipes"),
    ("Toutes les recettes", "Showing all"),
    ("Fabricables seulement", "Showing craftable"),
    ("Nouvelles recettes !", "New recipes unlocked!"),
    ("Voyez votre recueil", "Check your recipe book"),
    ("Aucune recette ici", "No recipes here"),
    ("Vous", "You"),
    ("Police Unicode forcée", "Force Unicode font"),
];

/// Les valeurs courtes des réglages.
const EN_VALUES: &[(&str, &str)] = &[
    ("oui", "ON"),
    ("non", "OFF"),
    ("auto", "Auto"),
    ("illimitées", "Unlimited"),
    ("toutes", "All"),
    ("réduites", "Decreased"),
    ("minimales", "Minimal"),
    ("sombre", "Moody"),
    ("lumineuse", "Bright"),
    ("ordinaire", "Default"),
    ("fréquente", "Frequent"),
    ("continue", "Constant"),
    ("jamais", "Never"),
    ("coupé", "Off"),
    ("désactivé", "Off"),
    ("tout", "Narrates all"),
    ("chat", "Narrates chat"),
    ("système", "Narrates system"),
    ("sous le viseur", "Crosshair"),
    ("à côté de la barre", "Hotbar"),
    ("aucun", "Off"),
    ("rapides", "Fast"),
    ("actuelle", "Current"),
    ("détaillées", "Fancy"),
    ("caché", "Hidden"),
    ("commandes seulement", "Commands only"),
    ("montré", "Shown"),
];

/// G75 : les textes de l'interface en japonais (la police à points du japonais est `font::ja_index`).
const JA: &[(&str, &str)] = &[
    ("Accessibilité", "アクセシビリティ"),
    ("Ajouter un ami : son pseudo", "フレンド追加：名前を入力"),
    ("Amis", "フレンド"),
    ("Annonce", "再生中の曲の表示"),
    ("Attaquer : bascule", "攻撃：切り替え"),
    ("Aucun message.", "メッセージはありません。"),
    ("Balancement de la caméra", "画面の揺れ"),
    ("Bibliothèque", "ライブラリ"),
    ("Bibliothèque indisponible", "ライブラリに接続できません"),
    ("Capture d'écran", "スクリーンショット"),
    ("Carnet du pèlerin", "巡礼の手帳"),
    ("Champ de vision", "視野角"),
    ("Changer de mode de jeu", "ゲームモード切り替え"),
    ("Effets de spectateur", "観戦者の視覚効果"),
    ("Changer de vue", "視点の切り替え"),
    ("Chargement...", "読み込み中..."),
    ("Charger une barre (créatif)", "ホットバーを呼び出す（クリエイティブ）"),
    ("Caméra cinématique", "シネマティックカメラ"),
    ("Bordures des chunks", "チャンクの境界"),
    ("Barre des amis", "フレンドバー"),
    ("Complet", "満員"),
    ("Compte", "アカウント"),
    ("Confirmer ?", "よろしいですか？"),
    ("Contour du bloc contrasté", "ブロックの輪郭を強調"),
    ("Contours à l'encre", "墨の輪郭線"),
    ("Contrôles", "操作設定"),
    ("Courir", "ダッシュ"),
    ("Courir : bascule", "ダッシュ：切り替え"),
    ("Demandes envoyées", "送った申請"),
    ("Demandes reçues", "届いた申請"),
    ("Difficulté", "難易度"),
    ("Temps", "時間"),
    ("Distance de vue", "描画距離"),
    ("Distance de simulation", "シミュレーション距離"),
    ("Distance des entités", "エンティティの描画距離"),
    ("Distorsions", "画面のゆがみ"),
    ("Double appui pour courir", "二度押しダッシュの間隔"),
    ("Durée des notifications", "通知の表示時間"),
    ("Effets sur le champ", "視野角の効果"),
    ("Emaki des exploits", "功績の絵巻"),
    ("Exploits", "功績"),
    ("Exporter les ressources", "リソースを書き出す"),
    ("Fond des textes", "文字の背景の濃さ"),
    ("Garder la barre (créatif)", "ホットバーを保存（クリエイティブ）"),
    ("Hors ligne", "オフライン"),
    ("Images par seconde", "最大フレームレート"),
    ("Images à l'inactivité", "放置中のフレームレート"),
    ("Inclinaison au coup", "ダメージ時の傾き"),
    ("Indicateur d'attaque", "攻撃インジケーター"),
    ("Infos de débogage réduites", "デバッグ情報を減らす"),
    ("Informations à l'écran", "デバッグ画面"),
    ("Interface basse résolution", "低解像度のインターフェース"),
    ("Inventaire", "持ち物"),
    ("Jeter l'objet tenu", "手に持った物を捨てる"),
    ("Jouer", "遊ぶ"),
    ("Solo", "シングルプレイ"),
    ("Multijoueur", "マルチプレイ"),
    ("En ligne", "オンライン"),
    ("Signaler", "通報"),
    ("Propos haineux", "ヘイトスピーチ"),
    ("Harcèlement ou intimidation", "嫌がらせ・いじめ"),
    ("Menace de faire du mal", "危害の予告"),
    ("Diffamation, usurpation ou fausses informations", "名誉毀損・なりすまし・虚偽の情報"),
    ("Automutilation ou suicide", "自傷・自殺"),
    ("Alcool, tabac ou drogues", "アルコール・タバコ・薬物"),
    ("Contenu sexuel non consenti", "同意のない性的画像"),
    ("Exploitation ou abus d'enfants", "児童の性的搾取・虐待"),
    ("Terrorisme ou extrémisme violent", "テロ・暴力的過激主義"),
    ("Autre", "その他"),
    ("Langue", "言語"),
    ("Le carnet arrive...", "手帳を開いています..."),
    ("Le rouleau se déroule...", "巻物を広げています..."),
    ("Luminosité", "明るさ"),
    ("Masquer l'interface", "画面表示を隠す"),
    ("Masquer l'éclat des éclairs", "稲妻の閃光を隠す"),
    ("Mes amis", "フレンド一覧"),
    ("Micro", "マイク"),
    ("Micro indisponible", "マイクを使えません"),
    ("Mode de jeu", "ゲームモード"),
    ("Mods", "MOD"),
    ("Musique", "音楽の頻度"),
    ("Narrateur", "ナレーター"),
    ("Nuages", "雲"),
    ("Options du chat", "チャット設定"),
    ("Ouvrir le chat", "チャットを開く"),
    ("Aller ici", "ここへ行く"),
    ("Au hasard", "ランダム"),
    ("Encyclopédie", "百科事典"),
    ("Ce qui est là", "ここにあるもの"),
    ("Climat", "気候"),
    ("Températures", "気温"),
    ("Vents", "風"),
    ("Courants marins", "海流"),
    ("Pluie et neige", "雨と雪"),
    ("Pression", "気圧"),
    ("Humidité", "湿度"),
    ("Cyclones", "台風"),
    ("Fuseaux horaires", "時差"),
    ("Minéraux découverts", "鉱物の原産地"),
    ("Retour à la page", "ページに戻る"),
    ("Carte du monde", "世界地図"),
    ("Carte à plat", "平面地図"),
    ("Choisir un lieu", "場所を選ぶ"),
    ("Données de la Terre", "地球のデータ"),
    ("Globe", "地球儀"),
    ("Rester ici", "ここに残る"),
    ("C'est la pleine mer : choisissez un point plus près des terres", "ここは外洋です。陸に近い場所を選んでください"),
    ("Cliquez sur la carte ; molette : zoom, glisser : se déplacer", "地図をクリック。ホイール：拡大、ドラッグ：移動"),
    ("Glisser : tourner la Terre ; molette : zoom ; clic droit : pencher ; clic : choisir", "ドラッグ：地球を回す、ホイール：拡大、右クリック：傾ける、クリック：選ぶ"),
    ("Paramètres", "設定"),
    ("Parler au micro", "押して話す"),
    ("Particules", "パーティクル"),
    ("Parties indisponibles", "ゲームに接続できません"),
    ("Pause", "ゲームメニュー"),
    ("Pays", "国"),
    ("Performances", "パフォーマンス"),
    ("Personne pour le moment.", "まだ誰もいません。"),
    ("Plein écran", "フルスクリーン"),
    ("Privée", "非公開"),
    ("Précédent", "前へ"),
    ("Pseudo", "名前"),
    ("Pulsation de l'obscurité", "暗闇の脈動"),
    ("Quitter", "終了"),
    ("Recharger les ressources", "リソースを再読み込み"),
    ("Rechercher un mode", "モードを探す"),
    ("Rechercher une partie", "ゲームを探す"),
    ("Rejoindre", "参加する"),
    ("Reprendre", "ゲームに戻る"),
    ("Retour", "完了"),
    ("Rien encore : tout commence avec un établi.", "まだ何もありません：すべては作業台から始まります。"),
    ("Rien encore.", "まだ何もありません。"),
    ("Réinitialiser", "リセット"),
    ("Résolution", "解像度"),
    ("Définition", "フルスクリーンの解像度"),
    ("S'accroupir : bascule", "しゃがむ：切り替え"),
    ("S'accroupir, descendre en vol", "しゃがむ・飛行中に降りる"),
    ("S'entendre (test du micro)", "自分の声を聞く（マイクテスト）"),
    ("Saut automatique", "自動ジャンプ"),
    ("Sauter, nager, monter en vol", "ジャンプ・泳ぐ・飛行中に昇る"),
    ("Sensibilité", "感度"),
    ("Seuil de la voix", "声の検出レベル"),
    ("Skin", "スキン"),
    ("Son", "音楽と効果音"),
    ("Souris inversée (gauche-droite)", "マウスの左右反転"),
    ("Souris inversée (haut-bas)", "マウスの上下反転"),
    ("Sous-titres", "字幕"),
    ("Statistiques", "統計"),
    ("Suivant", "次へ"),
    ("Supprimer", "削除"),
    ("Synchro verticale", "垂直同期"),
    ("Taille de l'interface", "画面表示の大きさ"),
    ("Type de monde", "ワールドタイプ"),
    ("Utiliser : bascule", "使う：切り替え"),
    ("Avancer", "前進"),
    ("Reculer", "後退"),
    ("Aller à gauche", "左へ移動"),
    ("Aller à droite", "右へ移動"),
    ("Échanger les mains", "持ち手を入れ替える"),
    ("Appuyez sur la nouvelle touche", "新しいキーを押してください"),
    ("Contraste élevé", "ハイコントラスト"),
    ("Flou des menus", "メニュー背景のぼかし"),
    ("Lueur des enchantements", "エンチャントの輝きの速さ"),
    ("Force de la lueur", "輝きの強さ"),
    ("Ombres des créatures", "エンティティの影"),
    ("Fondu des chunks", "チャンクのフェード"),
    ("Feuillage", "葉"),
    ("Niveaux de mipmap", "ミップマップレベル"),
    ("Filtrage", "テクスチャの補間"),
    ("Sortie du son", "出力デバイス"),
    ("Molette", "スクロールの感度"),
    ("Défilement discret", "段階スクロール"),
    ("Objets d'opérateur", "管理者用アイテムのタブ"),
    ("Tourner avec le chariot", "トロッコと一緒に回る"),
    ("Vitesse du panorama", "パノラマの速さ"),
    ("Logo monochrome", "モノクロのロゴ"),
    ("Masquer les phrases du titre", "タイトルの一言を隠す"),
    ("Chat", "チャット"),
    ("Couleurs du chat", "色"),
    ("Liens", "ウェブのリンク"),
    ("Confirmer les liens", "リンクを開く前に確認"),
    ("Opacité du chat", "チャットの文字の濃さ"),
    ("Fond des lignes", "行の背景の濃さ"),
    ("Taille du texte", "チャットの文字サイズ"),
    ("Interligne", "行間"),
    ("Délai du chat", "チャットの遅延"),
    ("Largeur", "幅"),
    ("Hauteur (ouvert)", "高さ（開いた時）"),
    ("Hauteur (fermé)", "高さ（閉じた時）"),
    ("Masquer les noms correspondants", "一致する名前を隠す"),
    ("Seulement le chat signé", "署名付きチャットのみ"),
    ("Joueurs", "プレイヤー"),
    ("Masquer", "隠す"),
    ("Montrer", "表示する"),
    ("Masqué", "非表示"),
    ("Écran titre", "タイトル画面"),
    ("Réapparaître", "リスポーン"),
    ("Renoncer", "あきらめる"),
    ("Valider", "完了"),
    ("Fermer", "閉じる"),
    ("Coffre", "チェスト"),
    ("Four", "かまど"),
    ("Établi", "作業台"),
    ("Enclume", "金床"),
    ("Sauvegarde", "ワールドを保存中"),
    ("Mode spectateur", "観戦モード"),
    ("Vol activé", "飛行中"),
    ("Échap pour ouvrir le menu", "Escでメニューを開く"),
    ("Recueil de recettes", "レシピ帳"),
    ("Recueil des cuissons", "焼きもののレシピ"),
    ("Toutes les recettes", "すべてを表示"),
    ("Fabricables seulement", "作れる物だけを表示"),
    ("Nouvelles recettes !", "新しいレシピ！"),
    ("Voyez votre recueil", "レシピ帳を見てみよう"),
    ("Aucune recette ici", "ここにレシピはありません"),
    ("Vous", "あなた"),
    ("Police Unicode forcée", "ユニコードフォントを強制"),
];

/// Les valeurs courtes des réglages, en japonais.
const JA_VALUES: &[(&str, &str)] = &[
    ("oui", "オン"),
    ("non", "オフ"),
    ("auto", "自動"),
    ("illimitées", "無制限"),
    ("toutes", "すべて"),
    ("réduites", "少なめ"),
    ("minimales", "最小"),
    ("sombre", "暗め"),
    ("lumineuse", "明るめ"),
    ("ordinaire", "標準"),
    ("fréquente", "多め"),
    ("continue", "常に"),
    ("jamais", "なし"),
    ("coupé", "オフ"),
    ("désactivé", "オフ"),
    ("tout", "すべて読み上げ"),
    ("chat", "チャットを読み上げ"),
    ("système", "システムを読み上げ"),
    ("sous le viseur", "照準の下"),
    ("à côté de la barre", "ホットバーの横"),
    ("aucun", "オフ"),
    ("rapides", "高速"),
    ("actuelle", "現在"),
    ("détaillées", "詳細"),
    ("caché", "非表示"),
    ("commandes seulement", "コマンドのみ"),
    ("montré", "表示"),
];

/// G113 : les groupes d'emplacements des attributs d'un objet (item.modifiers.*), dans l'ordre de `aventure::SLOTS`.
const SLOTS_EN: [&str; 11] = ["When equipped:", "When in Main Hand:", "When in Off Hand:", "When in Hand:", "When on Feet:", "When on Legs:", "When on Body:", "When on Head:", "When worn:", "When on the mount:", "When saddled:"];
const SLOTS_JA: [&str; 11] = ["装備時：", "利き手に持ったとき：", "オフハンドに持ったとき：", "手に持ったとき：", "足に装備したとき：", "脚に装備したとき：", "胴体に装備したとき：", "頭に装備したとき：", "身に着けたとき：", "乗り物に装備したとき：", "鞍に着けたとき："];

/// Les attributs en japonais (attribute.name.*), dans l'ordre de `zokusei::DEFS` ; en anglais, leur nom de Minecraft.
const ATTRS_JA: [&str; 40] = [
    "空気抵抗", "防具", "防具強度", "攻撃力", "攻撃ノックバック", "攻撃速度", "名前下の表示距離", "ブロック破壊速度",
    "ブロック到達距離", "弾性", "燃焼時間", "カメラ距離", "爆発ノックバック耐性", "エンティティ到達距離", "落下ダメージ倍率",
    "飛行速度", "追跡範囲", "摩擦", "重力", "跳躍力", "ノックバック耐性", "幸運", "最大衝撃吸収", "最大体力", "採掘効率",
    "移動効率", "移動速度", "名札の表示距離", "酸素ボーナス", "安全落下距離", "大きさ", "スニーク速度", "増援", "段差の高さ",
    "水中採掘速度", "範囲ダメージ率", "誘引範囲", "水中移動効率", "ウェイポイント発信範囲", "ウェイポイント受信範囲",
];

/// Le nom d'un attribut tel que l'écrit l'info-bulle (« Dégâts ») dans la langue choisie.
fn attr(label: &str, lang: u8) -> Option<String> {
    static LABELS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let labels = LABELS.get_or_init(|| (0..shared::zokusei::DEFS.len()).map(shared::aventure::attr_label).collect());
    let k = labels.iter().position(|l| l == label)?;
    if lang == 2 {
        return ATTRS_JA.get(k).map(|j| j.to_string());
    }
    let key = shared::zokusei::DEFS[k].key;
    Some(match key {
        "movement_speed" => "Speed".to_string(),
        "spawn_reinforcements" => "Zombie Reinforcements".to_string(),
        _ => key.split('_').map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        }).collect::<Vec<_>>().join(" "),
    })
}

fn find(table: &[(&'static str, &'static str)], s: &str) -> Option<&'static str> {
    table.iter().find(|(fr, _)| *fr == s).map(|(_, en)| *en)
}

/// Le texte dans la langue choisie.
pub fn tr(s: &str) -> Cow<'_, str> {
    if get() == 0 || s.is_empty() {
        return Cow::Borrowed(s);
    }
    // G113 : un code de couleur en tête reste, le texte qui suit se traduit.
    if let Some(rest) = s.strip_prefix('§') {
        let mut c = rest.chars();
        if let Some(code) = c.next() {
            let inner = c.as_str();
            return match tr(inner) {
                Cow::Borrowed(t) if t == inner => Cow::Borrowed(s),
                t => Cow::Owned(format!("§{code}{t}")),
            };
        }
    }
    // Les attributs d'un objet : « Dans la main principale : », puis « 6 Dégâts », « +2 Armure », « -10 % Vitesse ».
    if let Some(k) = s.strip_suffix(" :").and_then(|l| shared::aventure::SLOTS_FR.iter().position(|f| *f == l)) {
        return Cow::Borrowed(if get() == 2 { SLOTS_JA[k] } else { SLOTS_EN[k] });
    }
    let body = s.trim_start_matches(' ');
    let sign = usize::from(body.starts_with('+') || body.starts_with('-'));
    let digits = body[sign..].bytes().take_while(|b| b.is_ascii_digit() || *b == b'.').count();
    if digits > 0 {
        let rest = &body[sign + digits..];
        let (pct, rest) = rest.strip_prefix(" %").map_or(("", rest), |r| (" %", r));
        if let Some(t) = rest.strip_prefix(' ').and_then(|l| attr(l, get())) {
            return Cow::Owned(format!("{}{}{pct} {t}", &s[..s.len() - body.len()], &body[..sign + digits]));
        }
    }
    // G75 : l'anglais ou le japonais, chacun avec ses deux-points.
    let (texts, values, colon) = if get() == 2 { (JA, JA_VALUES, "：") } else { (EN, EN_VALUES, ": ") };
    if let Some(t) = find(texts, s) {
        return Cow::Borrowed(t);
    }
    // G113 : le nom d'un bloc, d'un objet ou d'une créature (« Pioche en fer »), seul ou suivi de son nombre.
    if let Some(t) = crate::namae::name(s, get()) {
        return Cow::Owned(t);
    }
    if let Some((a, n)) = s.rsplit_once(" x").filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
        if let Some(t) = crate::namae::name(a, get()) {
            return Cow::Owned(format!("{t} x{n}"));
        }
    }
    // « Libellé : valeur » : la valeur suit son libellé quand c'est un mot connu (ou un nom du jeu).
    if let Some((label, value)) = s.split_once(" : ") {
        if let Some(t) = find(texts, label) {
            let v = find(values, value).map_or_else(|| crate::namae::name(value, get()).map_or(Cow::Borrowed(value), Cow::Owned), Cow::Borrowed);
            return Cow::Owned(format!("{t}{colon}{v}"));
        }
    }
    // « Libellé (n) ».
    if let Some((label, rest)) = s.split_once(" (") {
        if let Some(t) = find(texts, label) {
            return Cow::Owned(format!("{t} ({rest}"));
        }
    }
    Cow::Borrowed(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interface_speaks_english() {
        set(0);
        assert_eq!(tr("Paramètres"), "Paramètres");
        set(of_code("en").unwrap());
        assert_eq!(tr("Paramètres"), "Options");
        assert_eq!(tr("Plein écran : oui"), "Fullscreen: ON");
        assert_eq!(tr("Distance de vue : 12 chunks"), "Render distance: 12 chunks");
        assert_eq!(tr("Amis (3)"), "Friends (3)");
        // Une ligne du chat n'est pas touchée.
        assert_eq!(tr("Ren : oui"), "Ren : oui");
        assert_eq!(tr("Tamahagane"), "Tamahagane");
        // G113 : les noms du jeu et les attributs d'un objet.
        assert_eq!(tr("Pioche en fer"), "Iron Pickaxe");
        assert_eq!(tr("Pioche en fer x3"), "Iron Pickaxe x3");
        assert_eq!(tr("§7Dans la main principale :"), "§7When in Main Hand:");
        assert_eq!(tr("§2 6 Dégâts"), "§2 6 Attack Damage");
        assert_eq!(tr("§9+10 % Vitesse"), "§9+10 % Speed");
        assert_eq!(tr("§7Rien"), "§7Rien");
        // Chaque texte n'a qu'une traduction.
        for (k, (fr, _)) in EN.iter().enumerate() {
            assert!(!EN[..k].iter().any(|(f, _)| f == fr), "{fr}");
        }
        set(0);
    }

    #[test]
    fn the_interface_speaks_japanese() {
        set(of_code("ja").unwrap());
        assert_eq!(tr("Paramètres"), "設定");
        assert_eq!(tr("Plein écran : oui"), "フルスクリーン：オン");
        assert_eq!(tr("Amis (3)"), "フレンド (3)");
        assert_eq!(tr("Tamahagane"), "Tamahagane");
        assert_eq!(tr("§2 1.6 Vitesse d'attaque"), "§2 1.6 攻撃速度");
        assert_eq!(ATTRS_JA.len(), shared::zokusei::DEFS.len());
        for t in ATTRS_JA.iter().chain(&SLOTS_JA) {
            for ch in t.chars() {
                assert!(crate::font::shape(ch).is_some(), "{ch:?} ({t}) n'a pas de dessin");
            }
        }
        // Chaque texte traduit en anglais l'est aussi en japonais, et rien de plus.
        assert_eq!(JA.len(), EN.len());
        for ((fr, _), (fr_ja, _)) in EN.iter().zip(JA) {
            assert_eq!(fr, fr_ja);
        }
        assert!(EN_VALUES.iter().map(|v| v.0).eq(JA_VALUES.iter().map(|v| v.0)));
        // Tout ce que l'interface écrit en japonais a son dessin dans la police.
        for (_, t) in JA.iter().chain(JA_VALUES) {
            for ch in t.chars() {
                assert!(crate::font::shape(ch).is_some(), "{ch:?} ({t}) n'a pas de dessin");
            }
        }
        set(0);
    }
}
