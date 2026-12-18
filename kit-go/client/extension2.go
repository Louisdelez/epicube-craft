package client

import "github.com/Louisdelez/epicube-craft/kit-go"

// La vague 1 du plan des extensions (docs/plan-extensions.md) : tout l'état du joueur, ce qu'il vise, les
// entités et les blocs autour de lui, les événements du jeu, et les éléments du HUD qu'une extension remplace.

// XP rend le niveau d'expérience et l'avancée vers le suivant (0 à 1).
func XP() (level int, progress float64) {
	v := call(epicube.OpEXp)
	return epicube.At(v, 0).Int(), epicube.At(v, 1).Float()
}

// Air rend l'air qui reste sous l'eau, en bulles (10 : plein).
func Air() (air, maxAir float64) {
	v := call(epicube.OpEAir)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// ArmorPoints rend les points d'armure (20 : la barre pleine, plus au-delà) et la robustesse.
func ArmorPoints() (points, toughness float64) {
	v := call(epicube.OpEArmorPoints)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// Absorption rend la vie dorée (absorption), en points.
func Absorption() float64 { return first(call(epicube.OpEAbsorption)).Float() }

// Effect est un effet sur le joueur.
type Effect struct {
	Name    string
	Level   int     // 1 pour un effet de niveau I
	Seconds float64 // ce qui reste ; -1 : sans fin
	Color   uint32  // 0xRRGGBB, la couleur de l'effet
	Good    bool    // faux pour un effet néfaste
}

// Effects rend les effets du joueur.
func Effects() []Effect {
	v := call(epicube.OpEEffects)
	out := make([]Effect, 0, len(v)/5)
	for i := 0; i+4 < len(v); i += 5 {
		out = append(out, Effect{Name: v[i].Text(), Level: v[i+1].Int(), Seconds: v[i+2].Float(), Color: uint32(v[i+3].Int()), Good: v[i+4].Truth()})
	}
	return out
}

// Cooldown rend le retour en garde de l'arme tenue : 0 juste après un coup, 1 prête.
func Cooldown() float64 { return first(call(epicube.OpECooldown)).Float() }

// Using rend ce que le joueur utilise et où il en est (0 à 1) : "arc", "manger", "hoko", "bouclier",
// "bouclier-abattu" ou "longue-vue" ; ok est faux s'il n'utilise rien.
func Using() (what string, progress float64, ok bool) {
	v := call(epicube.OpEUsing)
	if len(v) < 2 || v[0].Kind != epicube.Str {
		return "", 0, false
	}
	return v[0].S, v[1].Float(), true
}

// Slot rend la case i de l'inventaire : 0 à 8 la barre rapide, 9 à 35 le sac ; ok est faux si elle est vide.
func Slot(i int) (Item, bool) { return itemOf(call(epicube.OpESlot, i)) }

// Selected rend la case tenue de la barre rapide (0 à 8).
func Selected() int { return first(call(epicube.OpESelected)).Int() }

// Motion rend la vitesse du joueur, en blocs par seconde.
func Motion() (vx, vy, vz float64) {
	v := call(epicube.OpEMotion)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float(), epicube.At(v, 2).Float()
}

// PlayerState dit ce que fait le joueur.
type PlayerState struct {
	OnGround, Sneaking, Sprinting, Gliding, Underwater, Burning, Sleeping, Flying, Riding bool
}

// State rend ce que fait le joueur.
func State() PlayerState {
	v := call(epicube.OpEState)
	b := func(i int) bool { return epicube.At(v, i).Truth() }
	return PlayerState{b(0), b(1), b(2), b(3), b(4), b(5), b(6), b(7), b(8)}
}

// Steed est la monture ou le véhicule du joueur.
type Steed struct {
	Word, Name string
	HP, MaxHP  float64 // -1 : un véhicule sans vie
	Jump       float64 // la barre de saut, 0 à 1 ; -1 : elle ne saute pas
}

// Mount rend la monture du joueur ; ok est faux s'il ne monte rien.
func Mount() (Steed, bool) {
	v := call(epicube.OpEMount)
	if len(v) < 5 || v[0].Kind != epicube.Str {
		return Steed{}, false
	}
	return Steed{Word: v[0].S, Name: v[1].Text(), HP: v[2].Float(), MaxHP: v[3].Float(), Jump: v[4].Float()}, true
}

// Biome rend le nom de la contrée où est le joueur.
func Biome() string { return first(call(epicube.OpEBiome)).Text() }

// BiomeAt rend le nom de la contrée en x, z.
func BiomeAt(x, z float64) string { return first(call(epicube.OpEBiome, x, z)).Text() }

// Light rend la lumière des blocs et celle du ciel (0 à 15) là où est le joueur ; ok est faux hors du monde chargé.
func Light() (block, sky int, ok bool) { return lightOf(call(epicube.OpELight)) }

// LightAt rend la lumière en x, y, z.
func LightAt(x, y, z float64) (block, sky int, ok bool) {
	return lightOf(call(epicube.OpELight, x, y, z))
}

func lightOf(v []Val) (int, int, bool) {
	if len(v) < 2 {
		return 0, 0, false
	}
	return v[0].Int(), v[1].Int(), true
}

// Player est un joueur de la partie, comme dans la liste des joueurs.
type Player struct {
	Name     string
	Ping     int // en ms
	Mode     int // 0 survie, 1 créatif, 2 aventure, 3 spectateur
	Platform int
}

// Players rend les joueurs de la partie.
func Players() []Player {
	v := call(epicube.OpEPlayers)
	out := make([]Player, 0, len(v)/4)
	for i := 0; i+3 < len(v); i += 4 {
		out = append(out, Player{Name: v[i].Text(), Ping: v[i+1].Int(), Mode: v[i+2].Int(), Platform: v[i+3].Int()})
	}
	return out
}

// Aim est ce que vise le joueur : un bloc, une créature ou un joueur.
type Aim struct {
	Kind    string // "bloc", "hostile", "creature" ou "joueur"
	ID      int    // le numéro de l'entité
	Word    string // son mot (« pierre », « kitsune »...)
	Name    string
	X, Y, Z float64
	HP      float64 // la vie d'une créature ; -1 pour un joueur
	MaxHP   float64
	// Pour un bloc :
	Face     string  // "haut", "bas", "nord", "sud", "est" ou "ouest"
	Progress float64 // le minage en cours, 0 à 1
	Tool     string  // l'outil qui le mine vite : "pioche", "hache", "pelle", "houe", "katana" ou ""
	Harvest  bool    // l'objet tenu le récolte
	Meta     int
}

// Target rend ce que vise le joueur ; ok est faux s'il ne vise rien.
func Target() (Aim, bool) { return aimOf(call(epicube.OpETarget)) }

func aimOf(v []Val) (Aim, bool) {
	if len(v) < 9 || v[0].Kind != epicube.Str {
		return Aim{}, false
	}
	if v[0].S == "bloc" && len(v) >= 11 {
		return Aim{Kind: "bloc", Word: v[1].Text(), Name: v[2].Text(), X: v[3].Float(), Y: v[4].Float(), Z: v[5].Float(), HP: -1, MaxHP: -1,
			Face: v[6].Text(), Progress: v[7].Float(), Tool: v[8].Text(), Harvest: v[9].Truth(), Meta: v[10].Int()}, true
	}
	return Aim{Kind: v[0].S, ID: v[1].Int(), Word: v[2].Text(), Name: v[3].Text(), X: v[4].Float(), Y: v[5].Float(), Z: v[6].Float(), HP: v[7].Float(), MaxHP: v[8].Float()}, true
}

// Entity est un joueur, une créature ou un objet au sol.
type Entity struct {
	Kind    string // "joueur", "hostile", "creature" ou "objet"
	ID      int
	Word    string
	Name    string
	X, Y, Z float64
	HP      float64 // -1 : sans vie connue (joueurs, objets)
	MaxHP   float64
	Age     float64 // l'âge d'un objet au sol, en secondes (il disparaît à 300) ; -1 sinon
}

// Entities rend les joueurs, les créatures et les objets au sol à moins de r blocs (128 au plus).
func Entities(r float64) []Entity {
	v := call(epicube.OpEEntities, r)
	out := make([]Entity, 0, len(v)/10)
	for i := 0; i+9 < len(v); i += 10 {
		out = append(out, Entity{Kind: v[i].Text(), ID: v[i+1].Int(), Word: v[i+2].Text(), Name: v[i+3].Text(), X: v[i+4].Float(), Y: v[i+5].Float(), Z: v[i+6].Float(),
			HP: v[i+7].Float(), MaxHP: v[i+8].Float(), Age: v[i+9].Float()})
	}
	return out
}

// BlockInfo est un bloc du monde.
type BlockInfo struct {
	Word, Name string
	Meta       int
}

// Block rend le bloc en x, y, z ; ok est faux si cette partie du monde n'est pas chargée.
func Block(x, y, z float64) (BlockInfo, bool) {
	v := call(epicube.OpEBlock, x, y, z)
	if len(v) < 3 || v[0].Kind != epicube.Str {
		return BlockInfo{}, false
	}
	return BlockInfo{Word: v[0].S, Name: v[1].Text(), Meta: v[2].Int()}, true
}

// Hide masque pour cette image un élément du HUD du jeu, que l'extension dessine à sa façon : "viseur", "vie",
// "faim", "armure", "air", "effets", "monture", "experience", "f3", "joueurs", "indicateur" (le retour en garde)
// ou "nom-objet" (le nom de l'objet tenu). À appeler dans OnHUD, à chaque image.
func Hide(element string) { call(epicube.OpEHide, element) }

// Space est la place que prennent déjà les extensions passées avant celle-ci à cette image (Reserve), en points.
type Space struct {
	Top, TopLeft, Right float64 // en haut au milieu, en haut à gauche, à droite
	Toasts              float64 // où commencent les notifications en haut à droite ; -1 : à leur place
	CornerH, CornerW    float64 // en bas à droite
}

// Taken rend la place que prennent déjà les autres extensions (celles du jeu passent les premières).
func Taken() Space {
	v := call(epicube.OpELayout)
	f := func(i int) float64 { return epicube.At(v, i).Float() }
	return Space{f(0), f(1), f(2), f(3), f(4), f(5)}
}

// Les événements du jeu.

// OnTick : vingt fois par seconde, comme le jeu.
func OnTick(f func()) {
	On("tick", func([]Val) bool {
		f()
		return true
	})
}

// Pickup est un objet que le joueur vient de ramasser.
type Pickup struct {
	Word, Name string
	Count      int
	ID         int
}

// OnPickup : le joueur ramasse un objet.
func OnPickup(f func(p Pickup)) {
	On("pickup", func(a []Val) bool {
		f(Pickup{Word: epicube.At(a, 0).Text(), Name: epicube.At(a, 1).Text(), Count: epicube.At(a, 2).Int(), ID: epicube.At(a, 3).Int()})
		return true
	})
}

// OnHurt : le joueur perd de la vie (amount points) ; hp est la vie qui reste.
func OnHurt(f func(amount, hp float64)) {
	On("hurt", func(a []Val) bool {
		f(epicube.At(a, 0).Float(), epicube.At(a, 1).Float())
		return true
	})
}

// OnHit : le joueur frappe une créature ou un joueur.
func OnHit(f func(t Aim)) {
	On("hit", func(a []Val) bool {
		if t, ok := aimOf(a); ok {
			f(t)
		}
		return true
	})
}

// OnDeath : le joueur meurt ; message dit comment.
func OnDeath(f func(message string)) {
	On("death", func(a []Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// OnExploit : le joueur réussit un exploit (un progrès) ; key est sa clé, title son titre.
func OnExploit(f func(key, title string)) {
	On("exploit", func(a []Val) bool {
		f(epicube.At(a, 0).Text(), epicube.At(a, 1).Text())
		return true
	})
}

// OnBiome : le joueur entre dans une autre contrée, ou dans un autre monde (dim : 0 la surface, 1 Yomi,
// 2 Takamagahara). Il arrive aussi à l'arrivée dans la partie.
func OnBiome(f func(name string, dim int)) {
	On("biome", func(a []Val) bool {
		f(epicube.At(a, 0).Text(), epicube.At(a, 1).Int())
		return true
	})
}

// OnScreen : une fenêtre du jeu s'ouvre (« chest », « crafting », « chat »...) ou se ferme (name vide).
func OnScreen(f func(name string)) {
	On("screen", func(a []Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// OnTotem : un omamori d'immortalité sauve le joueur.
func OnTotem(f func()) {
	On("totem", func([]Val) bool {
		f()
		return true
	})
}

// OnBite : un poisson mord à la ligne du joueur.
func OnBite(f func()) {
	On("bite", func([]Val) bool {
		f()
		return true
	})
}
