package client

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go"
)

// Ce que voit le joueur : ces fonctions ne répondent que dans une extension.

// FPS rend les images par seconde.
func FPS() float64 { return first(call(epicube.OpEFps)).Float() }

// Ping rend la latence avec le serveur, en ms.
func Ping() float64 { return first(call(epicube.OpEPing)).Float() }

// GameTime rend l'heure du jeu, de 0 à 24.
func GameTime() float64 { return first(call(epicube.OpETime)).Float() }

// Dimension rend le monde : 0 la surface, 1 Yomi, 2 Takamagahara.
func Dimension() int { return first(call(epicube.OpEDimension)).Int() }

// GameMode rend le mode de jeu (0 survie, 1 créatif, 2 aventure, 3 spectateur).
func GameMode() int { return first(call(epicube.OpEMode)).Int() }

// Debug : l'écran d'informations (F3) est ouvert.
func Debug() bool { return first(call(epicube.OpEDebug)).Truth() }

// Health rend la vie et la vie maximale.
func Health() (hp, maxHP float64) {
	v := call(epicube.OpEHealth)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// Food rend la faim, de 0 à 20.
func Food() float64 { return first(call(epicube.OpEFood)).Float() }

// Look rend le cap en degrés (0 nord, 90 est) et l'inclinaison.
func Look() (heading, pitch float64) {
	v := call(epicube.OpELook)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// North rend le cap du vrai nord, en degrés : 0 dans les pays, dont le nord est vers -Z ; sur la Terre, la grille n'y
// est pas alignée. Le cap depuis le vrai nord est donc Look() - North().
func North() float64 {
	return epicube.At(call(epicube.OpELook), 2).Float()
}

// PlayerPos rend la position exacte du joueur.
func PlayerPos() (x, y, z float64) {
	v := call(epicube.OpEPlayerPos)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float(), epicube.At(v, 2).Float()
}

// Item est un objet que porte le joueur.
type Item struct {
	Name    string
	Count   int
	Wear    int // usure qui reste
	MaxWear int // usure neuve ; 0 s'il ne s'use pas
	ID      int // son numéro (pour IconID)
}

func itemOf(v []Val) (Item, bool) {
	if len(v) < 5 || v[0].Kind != epicube.Str {
		return Item{}, false
	}
	return Item{Name: v[0].S, Count: v[1].Int(), Wear: v[2].Int(), MaxWear: v[3].Int(), ID: v[4].Int()}, true
}

// Held rend l'objet tenu ; ok est faux main vide.
func Held() (Item, bool) { return itemOf(call(epicube.OpEHeld)) }

// Offhand rend l'objet de la main gauche.
func Offhand() (Item, bool) { return itemOf(call(epicube.OpEOffhand)) }

// Armor rend la pièce d'armure i : 1 tête, 2 torse, 3 jambes, 4 pieds.
func Armor(i int) (Item, bool) { return itemOf(call(epicube.OpEArmor, i)) }

// CountOf rend combien le joueur porte de l'objet de ce numéro.
func CountOf(id int) int { return first(call(epicube.OpECount, id)).Int() }

// Setting rend un réglage de l'extension (la roue à côté de son interrupteur, déclarée dans extension.json) :
// sa valeur, 1 ou 0 pour un interrupteur.
func Setting(key string) float64 { return first(call(epicube.OpESetting, key)).Float() }

// Flag rend un réglage interrupteur de l'extension.
func Flag(key string) bool { return Setting(key) != 0 }

// Column est une colonne du monde vue du ciel.
type Column struct {
	R, G, B uint8
	Height  int
	Loaded  bool
}

// Map rend les colonnes du monde vues du ciel, sur w × d blocs à partir du coin (x, z) (en coordonnées du monde),
// rangée après rangée (z croissant). cave : sous terre, la hauteur du plafond (Cave), ou math.MinInt pour la
// surface. Une colonne pas encore chargée a Loaded faux. 256 × 256 colonnes au plus par appel.
func Map(x, z, w, d, cave int) []Column { return ParseMap(MapRaw(x, z, w, d, cave), nil) }

// MapRaw rend les colonnes comme le jeu les donne : « rrggbbhhhh » chacune (hhhh, la hauteur plus 64, en
// hexadécimal), « ---------- » pour une colonne pas encore chargée. Utile pour ne relire que ce qui a changé.
// La dernière carte reçue est gardée : quand elle n'a pas changé, le jeu ne la renvoie pas (rien n'est recopié).
func MapRaw(x, z, w, d, cave int) string {
	var c any
	if cave != math.MinInt {
		c = cave
	}
	v := call(epicube.OpEMap, x, z, w, d, c, mapVer)
	// Un jeu d'avant ne rend pas de numéro : la carte vient toujours entière.
	if len(v) < 2 || v[1].Kind != epicube.Num {
		mapVer = -1
		return first(v).Text()
	}
	if !v[0].IsNil() {
		mapLast = v[0].Text()
	}
	mapVer = v[1].N
	return mapLast
}

// La dernière carte reçue et son numéro (-1 : aucune).
var (
	mapLast string
	mapVer  = -1.0
)

// ParseMap lit ce que rend MapRaw, dans out s'il est assez grand.
func ParseMap(s string, out []Column) []Column {
	out = out[:0]
	for i := 0; i+10 <= len(s); i += 10 {
		if s[i] == '-' {
			out = append(out, Column{})
			continue
		}
		r, _ := strconv.ParseUint(s[i:i+2], 16, 8)
		g, _ := strconv.ParseUint(s[i+2:i+4], 16, 8)
		b, _ := strconv.ParseUint(s[i+4:i+6], 16, 8)
		h, _ := strconv.ParseUint(s[i+6:i+10], 16, 16)
		out = append(out, Column{R: uint8(r), G: uint8(g), B: uint8(b), Height: int(h) - 64, Loaded: true})
	}
	return out
}

// Cave rend la hauteur du plafond si le joueur est sous terre (ou dans un monde à plafond) ; ok est faux à l'air
// libre.
func Cave() (ceiling int, ok bool) {
	v := first(call(epicube.OpECave))
	return v.Int(), v.Kind == epicube.Num
}

// Thing est un joueur ou une créature autour du joueur.
type Thing struct {
	Kind string // "joueur", "hostile" ou "creature"
	X, Z float64
}

// Nearby rend les joueurs et les créatures à moins de r blocs.
func Nearby(r float64) []Thing {
	v := call(epicube.OpENearby, r)
	out := make([]Thing, 0, len(v)/3)
	for i := 0; i+2 < len(v); i += 3 {
		out = append(out, Thing{Kind: v[i].Text(), X: v[i+1].Float(), Z: v[i+2].Float()})
	}
	return out
}

// NightVision éclaire le monde pour cette image : la lumière, de 0 à 1. La touche de vision nocturne (Contrôles)
// l'éteint et la rallume.
func NightVision(level float64) { call(epicube.OpENight, level) }

// Reserve dit au jeu la place que prend l'extension, pour qu'il range le reste autour, en points :
// "haut" (hauteur prise en haut au milieu : les barres de boss descendent), "droite" (largeur prise à droite :
// les effets se rangent à gauche), "notifications" (où commencent les notifications en haut à droite),
// "bas-droite" (hauteur et largeur prises en bas à droite : les sous-titres s'écartent).
func Reserve(zone string, a, b float64) { call(epicube.OpEReserve, zone, a, b) }
