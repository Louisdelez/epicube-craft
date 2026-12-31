package client

import "github.com/Louisdelez/epicube-craft/kit-go"

// La vague 2 du plan des extensions (docs/plan-extensions.md) : la fiche d'un objet, les écrans du jeu et leurs
// info-bulles, les fenêtres des extensions, les recettes et le contenu du jeu (objets, commerces, exploits,
// statistiques).

// ------------------------------------------------------------------------------------------------ objets

// Enchant est un enchantement d'un objet.
type Enchant struct {
	Name     string
	Level    int
	MaxLevel int
	Desc     string // ce qu'il fait, en une ligne
	Curse    bool
}

// FoodEffect est un effet que donne une nourriture.
type FoodEffect struct {
	Name    string
	Level   int
	Seconds float64
	Chance  float64 // de 0 à 1
}

// Content est un objet rangé dans une bourse ou un jūbako.
type Content struct {
	Word  string
	Name  string
	Count int
	ID    int
}

// Sheet est la fiche d'un objet.
type Sheet struct {
	Word          string
	Name          string // le nom lu sur l'objet (son nom donné à l'enclume, s'il en a un)
	Count         int
	MaxStack      int
	Durability    int // l'usure qui reste
	MaxDurability int // 0 : l'objet ne s'use pas
	Rarity        int // 0 commun, 1 peu commun, 2 rare, 3 épique
	ID            int
	Potion        int // le remède d'une fiole ; -1 : aucun

	Food       float64 // la faim rendue ; -1 : ne se mange pas
	Saturation float64

	Tool         string // "pioche", "hache", "pelle", "katana", "houe" ; vide : pas un outil
	Tier         int    // 0 bois, 1 pierre, 2 fer, 3 diamant, 4 tamahagane, 5 akagane, 6 or ; -1 : aucun
	HarvestLevel int

	Damage      float64 // dégâts d'un coup à pleine charge
	AttackSpeed float64 // coups par seconde

	ArmorPiece          int // 1 tête, 2 torse, 3 jambes, 4 pieds ; 0 : pas une armure
	Armor               float64
	Toughness           float64
	KnockbackResistance float64

	Enchants    []Enchant
	FoodEffects []FoodEffect
	Contents    []Content
}

// IsFood dit si l'objet se mange.
func (it Sheet) IsFood() bool { return it.Food >= 0 }

func sheetOf(v []epicube.Val) (Sheet, bool) {
	if len(v) < 21 || v[0].Kind != epicube.Str {
		return Sheet{}, false
	}
	at := func(i int) epicube.Val { return epicube.At(v, i) }
	it := Sheet{
		Word: at(0).Text(), Name: at(1).Text(), Count: at(2).Int(), MaxStack: at(3).Int(), Durability: at(4).Int(),
		MaxDurability: at(5).Int(), Rarity: at(6).Int(), ID: at(7).Int(), Potion: at(8).Int(),
		Food: at(9).Float(), Saturation: at(10).Float(),
		Tool: at(11).Text(), Tier: at(12).Int(), HarvestLevel: at(13).Int(),
		Damage: at(14).Float(), AttackSpeed: at(15).Float(),
		ArmorPiece: at(16).Int(), Armor: at(17).Float(), Toughness: at(18).Float(), KnockbackResistance: at(19).Float(),
	}
	i := 20
	for k := at(i).Int(); k > 0; k-- {
		it.Enchants = append(it.Enchants, Enchant{Name: at(i + 1).Text(), Level: at(i + 2).Int(), MaxLevel: at(i + 3).Int(), Desc: at(i + 4).Text(), Curse: at(i + 5).Truth()})
		i += 5
	}
	i++
	for k := at(i).Int(); k > 0; k-- {
		it.FoodEffects = append(it.FoodEffects, FoodEffect{Name: at(i + 1).Text(), Level: at(i + 2).Int(), Seconds: at(i + 3).Float(), Chance: at(i + 4).Float()})
		i += 4
	}
	i++
	for k := at(i).Int(); k > 0; k-- {
		it.Contents = append(it.Contents, Content{Word: at(i + 1).Text(), Name: at(i + 2).Text(), Count: at(i + 3).Int(), ID: at(i + 4).Int()})
		i += 4
	}
	return it, true
}

// SheetAt rend la fiche de l'objet d'une case : "main", "main-gauche", "curseur", "survol" (la case sous la souris
// dans un écran du jeu), "slot:0" à "slot:35" (0 à 8 : la barre rapide), "armure:1" à "armure:4", "cont:i" (le
// coffre ou la machine ouverte), "grille:i", "resultat". ok est faux si la case est vide.
func SheetAt(where string) (Sheet, bool) { return sheetOf(call(epicube.OpEItem, where)) }

// SheetOf rend la fiche d'un genre d'objet, par son numéro (variant : le remède d'une fiole, sinon 0).
func SheetOf(id, variant int) (Sheet, bool) { return sheetOf(call(epicube.OpEItem, id, variant)) }

// Dig dit combien de secondes l'objet d'une case met à casser un bloc (par son mot : "pierre", "terre"...), si
// c'est le bon outil, et si le bloc tombe. seconds vaut -1 pour un bloc incassable ; ok est faux si la case est
// vide.
func Dig(where, block string) (seconds float64, rightTool, harvest, ok bool) {
	return digOf(call(epicube.OpEDig, where, block))
}

// DigWith : comme Dig, pour un genre d'objet donné par son numéro.
func DigWith(id int, block string) (seconds float64, rightTool, harvest, ok bool) {
	return digOf(call(epicube.OpEDig, id, 0, block))
}

func digOf(v []epicube.Val) (float64, bool, bool, bool) {
	if len(v) < 3 {
		return 0, false, false, false
	}
	return v[0].Float(), v[1].Truth(), v[2].Truth(), true
}

// Satiety rend la saturation (de 0 à la faim) et l'épuisement (de 0 à 4 : à 4, un point de saturation ou de faim
// s'en va).
func Satiety() (saturation, exhaustion float64) {
	v := call(epicube.OpESatiety)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// ------------------------------------------------------------------------------------------------ écrans du jeu

// Hover rend la case sous la souris dans l'écran du jeu ouvert (son nom pour SheetAt), sa position et sa taille ;
// ok est faux si la souris n'est sur aucune case.
func Hover() (where string, x, y, size float64, ok bool) {
	v := call(epicube.OpEHover)
	if len(v) < 4 || v[0].Kind != epicube.Str {
		return "", 0, 0, 0, false
	}
	return v[0].S, v[1].Float(), v[2].Float(), v[3].Float(), true
}

// SlotPos est une case de l'écran du jeu ouvert : son nom (pour SheetAt), sa position et sa taille.
type SlotPos struct {
	Where      string
	X, Y, Size float64
}

// Slots rend toutes les cases de l'écran du jeu ouvert (aucune s'il n'y en a pas).
func Slots() []SlotPos {
	v := call(epicube.OpESlots)
	out := make([]SlotPos, 0, len(v)/4)
	for i := 0; i+3 < len(v); i += 4 {
		out = append(out, SlotPos{Where: v[i].Text(), X: v[i+1].Float(), Y: v[i+2].Float(), Size: v[i+3].Float()})
	}
	return out
}

// Window rend l'écran du jeu ouvert ("inventory", "chest", "bigchest", "table", "furnace", "trade"... vide :
// aucun) et le nombre de cases de son contenu (les cases "cont:i").
func Window() (kind string, size int) {
	v := call(epicube.OpEWindow)
	return epicube.At(v, 0).Text(), epicube.At(v, 1).Int()
}

// Above : dans OnHUD, ce qui se dessine ensuite, à cette image, passe par-dessus le HUD du jeu (la barre rapide, la
// vie, la faim), sous le chat. Sans lui, une extension dessine sous le HUD du jeu.
func Above() { call(epicube.OpEAbove) }

// OnTooltip : le jeu écrit l'info-bulle d'une case (where, pour SheetAt) ; Tip y ajoute des lignes.
func OnTooltip(f func(where string)) {
	On("tooltip", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// Tip ajoute une ligne à l'info-bulle en cours (seulement dans OnTooltip). Les codes « § » colorent le texte :
// §a vert, §c rouge, §e jaune, §7 gris, §9 bleu...
func Tip(line string) { call(epicube.OpETip, line) }

// OnWindowDraw : un écran du jeu est ouvert et vient d'être dessiné ; ce qu'on dessine ici paraît par-dessus.
func OnWindowDraw(f func()) {
	On("over", func([]epicube.Val) bool {
		f()
		return true
	})
}

// ------------------------------------------------------------------------------------------------ fenêtres

// OnRelease : un bouton de la souris relâché dans la fenêtre de l'extension (OpenScreen).
func OnRelease(f func(x, y float64, button int)) {
	On("release", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Float(), epicube.At(a, 1).Float(), epicube.At(a, 2).Int())
		return true
	})
}

// OnWheel : la molette dans la fenêtre de l'extension (positif : vers le haut).
func OnWheel(f func(dy float64)) {
	On("wheel", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Float())
		return true
	})
}

// Buttons dit si les boutons gauche et droit de la souris sont enfoncés (pour glisser).
func Buttons() (left, right bool) {
	v := call(epicube.OpEButtons)
	return epicube.At(v, 0).Truth(), epicube.At(v, 1).Truth()
}

// ------------------------------------------------------------------------------------------------ contenu

// Stack est un objet et son nombre ; Variant est le remède d'une fiole.
type Stack struct {
	ID      int
	Variant int
	Count   int
}

// Recipe est une façon d'obtenir un objet : "atelier" (une case par matière de son schéma), "cuisson", "alambic" ou
// "forge".
type Recipe struct {
	Kind  string
	W, H  int
	Out   Stack
	Known bool    // toujours vrai : tous les schémas du jeu sont dans la bibliothèque
	Cells []Stack // W × H cases, rangée après rangée ; ID 0 : vide
}

func recipesOf(v []epicube.Val) []Recipe {
	var out []Recipe
	for i := 0; i < len(v); {
		size := v[i].Int()
		r := v[i+1 : min(len(v), i+1+size)]
		i += 1 + size
		if len(r) < 7 {
			break
		}
		rec := Recipe{Kind: r[0].Text(), W: r[1].Int(), H: r[2].Int(), Out: Stack{ID: r[3].Int(), Variant: r[4].Int(), Count: r[5].Int()}, Known: r[6].Truth()}
		for k := 7; k+1 < len(r); k += 2 {
			rec.Cells = append(rec.Cells, Stack{ID: r[k].Int(), Variant: r[k+1].Int(), Count: 1})
		}
		out = append(out, rec)
	}
	return out
}

// RecipesFor rend les recettes qui donnent l'objet d'une case (voir SheetAt).
func RecipesFor(where string) []Recipe { return recipesOf(call(epicube.OpERecipes, "pour", where)) }

// UsesOf rend les recettes qui se servent de l'objet d'une case.
func UsesOf(where string) []Recipe { return recipesOf(call(epicube.OpERecipes, "usages", where)) }

// RecipesForID et UsesOfID : la même chose pour un genre d'objet (variant : le remède d'une fiole).
func RecipesForID(id, variant int) []Recipe {
	return recipesOf(call(epicube.OpERecipes, "pour", id, variant))
}

func UsesOfID(id, variant int) []Recipe {
	return recipesOf(call(epicube.OpERecipes, "usages", id, variant))
}

// ItemName est un genre d'objet du jeu.
type ItemName struct {
	ID   int
	Word string
	Name string
}

// Items rend les objets du jeu, dans l'ordre de l'inventaire créatif : ceux d'un onglet (voir Tabs), ou tous
// (tab = -1).
func Items(tab int) []ItemName {
	v := call(epicube.OpEItems, tab)
	out := make([]ItemName, 0, len(v)/3)
	for i := 0; i+2 < len(v); i += 3 {
		out = append(out, ItemName{ID: v[i].Int(), Word: v[i+1].Text(), Name: v[i+2].Text()})
	}
	return out
}

// Tabs rend les noms des onglets de l'inventaire créatif.
func Tabs() []string {
	v := call(epicube.OpETabs)
	out := make([]string, len(v))
	for i := range v {
		out[i] = v[i].Text()
	}
	return out
}

// Offer est une offre d'un marchand.
type Offer struct {
	Cost, Cost2, Out Stack // Cost2.ID 0 : un seul prix
	SoldOut          bool
}

// Trades rend le marchand ouvert : son titre, son niveau et ses offres ; ok est faux hors de son écran.
func Trades() (title string, level int, offers []Offer, ok bool) {
	v := call(epicube.OpETrades)
	if len(v) < 2 || v[0].Kind != epicube.Str {
		return "", 0, nil, false
	}
	for i := 2; i+6 < len(v); i += 7 {
		offers = append(offers, Offer{
			Cost:    Stack{ID: v[i].Int(), Count: v[i+1].Int()},
			Cost2:   Stack{ID: v[i+2].Int(), Count: v[i+3].Int()},
			Out:     Stack{ID: v[i+4].Int(), Count: v[i+5].Int()},
			SoldOut: v[i+6].Truth(),
		})
	}
	return v[0].S, v[1].Int(), offers, true
}

// Exploit est un exploit de l'emaki.
type Exploit struct {
	Key    string // "story/mine_stone"...
	Tab    int    // 0 Histoire, 1 Aventure, 2 Yomi, 3 Takamagahara, 4 Élevage
	Parent string // vide : la racine du rouleau
	Icon   int    // l'objet dessiné dans son cadre
	Title  string
	Desc   string
	Frame  int  // 0 ouvrage, 1 but, 2 épreuve
	Hidden bool // caché tant qu'il n'est pas obtenu
	Done   bool
	Have   int // critères cochés
	Need   int // critères attendus
}

// ExploitTabs : les noms des rouleaux de l'emaki.
var ExploitTabs = []string{"Histoire", "Aventure", "Yomi", "Takamagahara", "Élevage"}

// Exploits rend tous les exploits ; ok est faux tant que l'emaki n'est pas venu du serveur (Ask("exploits")).
func Exploits() ([]Exploit, bool) {
	v := call(epicube.OpEExploits)
	if len(v) < 11 {
		return nil, false
	}
	out := make([]Exploit, 0, len(v)/11)
	for i := 0; i+10 < len(v); i += 11 {
		out = append(out, Exploit{Key: v[i].Text(), Tab: v[i+1].Int(), Parent: v[i+2].Text(), Icon: v[i+3].Int(), Title: v[i+4].Text(), Desc: v[i+5].Text(), Frame: v[i+6].Int(), Hidden: v[i+7].Truth(), Done: v[i+8].Truth(), Have: v[i+9].Int(), Need: v[i+10].Int()})
	}
	return out, true
}

// Missing rend ce qui manque encore à un exploit qui se coche un à un (les objets, les créatures, les effets, les
// nourritures).
func Missing(key string) []string {
	v := call(epicube.OpEMissing, key)
	out := make([]string, len(v))
	for i := range v {
		out[i] = v[i].Text()
	}
	return out
}

// Ask demande au serveur l'emaki ("exploits") ou le carnet ("statistiques") ; ils arrivent quelques images plus
// tard (une demande par seconde au plus).
func Ask(what string) { call(epicube.OpEAsk, what) }

// StatLine est une statistique générale du carnet.
type StatLine struct {
	Label string
	Text  string // la valeur écrite : "1,2 km", "3 h 20 min"...
	Value float64
}

// ItemStat : ce que le joueur a fait d'un objet.
type ItemStat struct {
	ID                                            int
	Name                                          string
	Mined, Crafted, Used, Broken, Picked, Dropped int
}

// MobStat : les créatures d'une sorte tuées, et celles qui ont tué le joueur.
type MobStat struct {
	Name           string
	Killed, Killer int
}

// Stats est le carnet du joueur.
type Stats struct {
	General []StatLine
	Items   []ItemStat
	Mobs    []MobStat
}

// GetStats rend le carnet ; ok est faux tant qu'il n'est pas venu du serveur (Ask("statistiques")).
func GetStats() (Stats, bool) {
	v := call(epicube.OpEStats)
	if len(v) < 1 || v[0].Kind != epicube.Num {
		return Stats{}, false
	}
	var st Stats
	i := 0
	for k := v[i].Int(); k > 0 && i+3 < len(v); k-- {
		st.General = append(st.General, StatLine{Label: v[i+1].Text(), Text: v[i+2].Text(), Value: v[i+3].Float()})
		i += 3
	}
	i++
	for k := epicube.At(v, i).Int(); k > 0 && i+8 < len(v); k-- {
		st.Items = append(st.Items, ItemStat{ID: v[i+1].Int(), Name: v[i+2].Text(), Mined: v[i+3].Int(), Crafted: v[i+4].Int(), Used: v[i+5].Int(), Broken: v[i+6].Int(), Picked: v[i+7].Int(), Dropped: v[i+8].Int()})
		i += 8
	}
	i++
	for k := epicube.At(v, i).Int(); k > 0 && i+3 < len(v); k-- {
		st.Mobs = append(st.Mobs, MobStat{Name: v[i+1].Text(), Killed: v[i+2].Int(), Killer: v[i+3].Int()})
		i += 3
	}
	return st, true
}
