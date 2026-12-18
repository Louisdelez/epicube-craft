package main

// La taille des créatures, par leur mot : la demi-largeur et la hauteur de leur boîte (celle d'un adulte, comme
// le jeu la compte). Les autres ont celle d'un humain.
var tailles = map[string][2]float64{
	"cerf": {0.4, 1.5}, "koke-shika": {0.4, 1.5}, "sanglier": {0.42, 0.95}, "tanuki": {0.32, 0.95}, "grue": {0.22, 1.3},
	"oni": {0.3, 1.95}, "suna-oni": {0.3, 1.95}, "funayurei": {0.3, 1.95}, "tsukimono": {0.3, 1.95}, "gaki": {0.3, 1.95},
	"squelette": {0.3, 1.99}, "yuki-bushi": {0.3, 1.99}, "doro-bushi": {0.3, 1.99}, "kare-bushi": {0.3, 1.99},
	"araignee": {0.7, 0.9}, "jorogumo": {0.35, 0.5}, "lanterne": {0.35, 1.3}, "yurei": {0.3, 2.9}, "wanyudo": {0.3, 1.8},
	"ryujin": {1.5, 2}, "villageois": {0.3, 1.95}, "mitsubachi": {0.35, 0.6}, "daidarabotchi": {1.8, 12},
	"okami": {0.3, 0.85}, "neko": {0.3, 0.7}, "uma": {0.7, 1.6}, "roba": {0.7, 1.5}, "raba": {0.7, 1.6},
	"hone-uma": {0.7, 1.6}, "kusare-uma": {0.7, 1.6}, "kamoshika": {0.45, 1.87}, "rakuda": {0.85, 2.375},
	"miira-rakuda": {0.85, 2.375}, "karakuri": {0.245, 0.98}, "ika": {0.4, 0.8}, "hotaru-ika": {0.4, 0.8},
	"saba": {0.25, 0.3}, "sake": {0.35, 0.4}, "fugu": {0.175, 0.35}, "nettaigyo": {0.25, 0.4}, "usagi": {0.2, 0.5},
	"yagi": {0.45, 1.3}, "umigame": {0.6, 0.4}, "panda": {0.65, 1.25}, "higuma": {0.7, 1.4}, "gama": {0.25, 0.5},
	"otamajakushi": {0.2, 0.3}, "komori": {0.25, 0.9}, "baku": {0.95, 1.75}, "senzanko": {0.35, 0.65},
	"kitsune": {0.3, 0.7}, "mejiro": {0.25, 0.9}, "yamaneko": {0.3, 0.7}, "iruka": {0.45, 0.6},
	"osanshouo": {0.375, 0.42}, "omugai": {0.44, 0.95}, "kusare-omugai": {0.44, 0.95}, "sango-omugai": {0.44, 0.95},
	"kesaran": {0.175, 0.6}, "nuppeppo": {0.26, 0.52}, "yogan-nuppeppo": {0.26, 0.52}, "yamauba": {0.3, 1.95},
	"ishi-mushi": {0.2, 0.3}, "tama-mushi": {0.2, 0.3}, "makura-gaeshi": {0.45, 0.5}, "kodama": {0.45, 2.7},
	"kamaitachi": {0.3, 1.77}, "shachihoko": {0.425, 0.85}, "o-shachihoko": {1, 2}, "io-mochi": {0.49, 0.98},
	"nio": {0.7, 2.7}, "yuki-daruma": {0.35, 1.9}, "shikigami": {0.2, 0.8}, "ushi-oni": {0.975, 2.2},
	"okubi": {2, 4}, "gashadokuro": {0.35, 2.4}, "yama-inoshishi": {0.7, 1.4}, "tatari-gami": {0.7, 1.4},
	"yogan-gani": {0.45, 1.7}, "reiseki": {1, 2}, "sazae-oni": {0.5, 1}, "orochi": {0.45, 3.5},
	"kuraoni": {0.45, 2.9}, "ittan-momen": {2, 4},
}

// taille rend la demi-largeur et la hauteur d'une créature.
func taille(word string) (half, height float64) {
	if t, ok := tailles[word]; ok {
		return t[0], t[1]
	}
	return 0.3, 1.8
}

// Ce qui n'a pas de vie à montrer : les véhicules, les décorations, le porte-armure.
var sansVie = map[string]bool{
	"chariot": true, "chariot_malle": true, "chariot_entonnoir": true, "chariot_poudre": true, "kikansha": true,
	"meirei_guruma": true, "noroi_guruma": true, "fune": true, "fune_malle": true, "shirushi": true, "sawari": true,
	"kazari_bloc": true, "kazari_objet": true, "kazari_texte": true, "kakejiku": true, "tokonoma": true,
	"hotaru_tokonoma": true, "yoroi-kake": true, "zabuton": true,
}
