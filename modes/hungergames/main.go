// Hunger Games : les tributs attendent sur leurs socles, en cercle autour de la corne d'abondance et de ses
// coffres. Au signal, on court s'y armer ou l'on fuit vers les coffres dispersés dans l'arène. On ne casse ni ne
// pose rien : on vit de ce que l'on trouve. Les coffres se regarnissent une fois ; puis vient le match à mort : les
// survivants sont ramenés à la corne, dans une zone qui se referme. Le dernier tribut en vie gagne.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go"
	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

const (
	tributes = 12 // socles autour de la corne
	ring     = 11 // du centre à chaque socle
)

// Butin : objet, minimum, maximum, chances sur 10. La corne est mieux garnie que les coffres de l'arène.
type loot struct {
	item           string
	lo, hi, chance int
}

var lootArena = []loot{
	{"bokken", 1, 1, 6}, {"katana_en_pierre", 1, 1, 3}, {"hache_ono_en_bois", 1, 1, 4}, {"dague_tanto", 1, 1, 3},
	{"onigiri", 1, 3, 8}, {"pomme", 1, 2, 6}, {"viande_crue", 1, 2, 5}, {"daikon", 1, 3, 5},
	{"fleche", 2, 5, 4}, {"kunai", 1, 3, 4}, {"baton", 1, 3, 5}, {"cuir", 1, 2, 4},
	{"chapeau_kasa", 1, 1, 3}, {"veste_de_cuir", 1, 1, 3}, {"hakama_de_cuir", 1, 1, 3}, {"sandales_waraji", 1, 1, 3},
}

var lootCorn = []loot{
	{"katana_en_fer", 1, 1, 5}, {"katana_en_pierre", 1, 1, 8}, {"arc_yumi", 1, 1, 6}, {"fleche", 6, 12, 8},
	{"lance_yari", 1, 1, 3}, {"naginata", 1, 1, 2}, {"bouclier_tate", 1, 1, 4}, {"kunai", 3, 6, 5},
	{"viande_cuite", 2, 4, 7}, {"onigiri", 3, 6, 8}, {"pomme", 2, 4, 5},
	{"casque_kabuto_de_fer", 1, 1, 3}, {"cuirasse_do_de_fer", 1, 1, 3}, {"cuissards_haidate_de_fer", 1, 1, 3}, {"jambieres_suneate_de_fer", 1, 1, 3},
	{"cuirasse_do_de_bambou", 1, 1, 5}, {"casque_kabuto_de_bambou", 1, 1, 5},
}

// Un coffre de la carte ; corn : un de ceux de la corne d'abondance.
type chest struct {
	x, y, z int
	corn    bool
}

// Les réglages de l'hôte, lus au démarrage.
var (
	minPlayers int
	countdown  int  // secondes d'attente une fois assez de joueurs réunis
	hold       int  // secondes passées sur le socle avant le signal
	grace      int  // secondes sans combat après le signal : le temps de courir
	arena      int  // demi-côté de l'arène, en blocs (50 au moins : les coffres tombent dedans)
	caches     int  // coffres dispersés dans l'arène
	refill     int  // secondes avant que les coffres se regarnissent (0 : jamais)
	deathmatch int  // secondes avant le match à mort
	early      int  // le match à mort avance quand il ne reste que ce nombre de tributs
	finalZone  int  // demi-côté de la zone du match à mort (14 au moins : les socles sont dedans)
	build      bool // casser et poser des blocs
)

// L'état de la partie.
var (
	phase           = "attente" // attente, socle, jeu, fin
	wait            int
	ticks, clock    int
	ox, oy, oz      int  // centre de l'arène, au sol
	built           bool // la carte est bâtie
	todo            int  // morceaux de carte qui restent à bâtir (0 : rien en cours)
	chests          []chest
	post            = map[string][3]float64{} // pseudo -> son socle
	alive           = map[string]bool{}
	count, startedN int
	kills           = map[string]int{}
	final           bool
	eager           bool  // départ demandé avant la fin de la construction
	seed            int64 = 4242
)

func roll(n int) int {
	seed = (seed*1103515245 + 12345) % 2147483648
	return int(seed % int64(n))
}

// La hauteur du bloc le plus haut de la colonne ; ok est faux si elle est vide (server.Top rendrait 0).
func top(x, z int) (int, bool) {
	v := epicube.At(epicube.Call(epicube.OpTop, x, z), 0)
	return v.Int(), !v.IsNil()
}

// dry remonte un sol carré (de demi-côté r, voulu à la hauteur y) au niveau de l'eau qui le touche : creusé plus bas qu'un
// lac voisin, il finirait au fond.
func dry(cx, cz, r, y int) int {
	r++
	for d := -r; d <= r; d++ {
		for _, c := range [][2]int{{cx + d, cz - r}, {cx + d, cz + r}, {cx - r, cz + d}, {cx + r, cz + d}} {
			h, ok := top(c[0], c[1])
			for h = max(h, y); ok && server.BlockAt(c[0], h+1, c[1]) == "eau"; h++ {
				y = h + 1
			}
		}
	}
	return y
}

// Une carte ne doit pas tomber en panne pour un butin mal nommé.
func put(c chest, item string, n int) (ok bool) {
	defer func() {
		if recover() != nil {
			ok = false
		}
	}()
	return server.Chest(c.x, c.y, c.z, item, n)
}

func fillChest(c chest) {
	list, most := lootArena, 4
	if c.corn {
		list, most = lootCorn, 6
	}
	placed := 0
	for _, it := range list {
		if placed < most && roll(10) < it.chance {
			put(c, it.item, it.lo+roll(it.hi-it.lo+1))
			placed++
		}
	}
	if placed == 0 {
		put(c, "onigiri", 2)
	}
}

func pedestal(i int) (int, int) {
	a := float64(i-1) / tributes * 2 * math.Pi
	return ox + int(math.Floor(math.Cos(a)*ring+0.5)), oz + int(math.Floor(math.Sin(a)*ring+0.5))
}

// La corne d'abondance : une esplanade dégagée, un pavillon au centre et ses huit coffres, les socles autour.
func buildCenter() {
	server.Fill(ox-14, oy, oz-14, ox+14, oy, oz+14, "pierre_de_muraille")
	server.Fill(ox-14, oy+1, oz-14, ox+14, oy+4, oz+14, "air")
	server.Fill(ox-14, oy+5, oz-14, ox+14, oy+9, oz+14, "air")
	server.Fill(ox-3, oy+1, oz-3, ox+3, oy+1, oz+3, "tuiles_kawara")
	for _, o := range [][2]int{{-3, -3}, {3, -3}, {-3, 3}, {3, 3}} {
		server.Fill(ox+o[0], oy+2, oz+o[1], ox+o[0], oy+4, oz+o[1], "bois_laque_vermillon")
	}
	server.Fill(ox-4, oy+5, oz-4, ox+4, oy+5, oz+4, "tuiles_kawara")
	server.Fill(ox-2, oy+6, oz-2, ox+2, oy+6, oz+2, "tuiles_kawara")
	for _, o := range [][2]int{{-2, 0}, {2, 0}, {0, -2}, {0, 2}, {-2, -2}, {2, 2}, {-2, 2}, {2, -2}} {
		chests = append(chests, chest{ox + o[0], oy + 2, oz + o[1], true})
	}
	for i := 1; i <= tributes; i++ {
		px, pz := pedestal(i)
		server.SetBlock(px, oy+1, pz, "obsidienne")
	}
}

// Un coffre de l'arène, posé au sol à un endroit tiré au sort.
func buildCache() {
	x := ox + roll(2*arena-40) - (arena - 20)
	z := oz + roll(2*arena-40) - (arena - 20)
	if abs(x-ox) < 20 && abs(z-oz) < 20 {
		x += 30
	}
	if y, ok := top(x, z); ok {
		chests = append(chests, chest{x, y + 1, z, false})
	}
}

func abs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

func plan(x, z float64) {
	ox, oz = int(math.Floor(x)), int(math.Floor(z))
	if y, ok := top(ox, oz); ok {
		oy = y
	} else {
		oy = 150
	}
	oy = dry(ox, oz, 14, oy)
	// Le reste positif, comme le % de Lua, même au sud ou à l'ouest du monde.
	seed = (int64(ox)*7919 + int64(oz)*104729 + int64(ticks)) % 2147483648
	if seed < 0 {
		seed += 2147483648
	}
	chests, todo, built = nil, caches+1, false
}

// La carte se bâtit pendant l'attente, un morceau à la fois : la corne, puis chaque coffre.
func buildStep() {
	if todo == 0 {
		return
	}
	first := len(chests)
	if todo == caches+1 {
		buildCenter()
	} else {
		buildCache()
	}
	for _, c := range chests[first:] {
		fillChest(c)
	}
	todo--
	if todo == 0 {
		built = true
	}
}

func zone() int {
	if final {
		return finalZone
	}
	return arena
}

func plural(n int) string {
	if n > 1 {
		return "s"
	}
	return ""
}

func status(p server.Player) string {
	itoa := strconv.Itoa
	switch phase {
	case "attente":
		n := len(server.Players())
		if n < minPlayers {
			return "Hunger Games - en attente de tributs (" + itoa(n) + "/" + itoa(minPlayers) + ")"
		}
		return "Hunger Games - depart dans " + itoa(wait) + " s"
	case "socle":
		return "Hunger Games - restez sur votre socle : " + itoa(max(0, hold-clock)) + " s"
	case "jeu":
		text := "Hunger Games - " + itoa(count) + " tribut" + plural(count) + " en vie"
		switch {
		case clock < grace:
			text += " - combat dans " + itoa(grace-clock) + " s"
		case final:
			text += " - match a mort"
		case clock < refill:
			text += " - coffres regarnis dans " + itoa(refill-clock) + " s"
		default:
			text += " - match a mort dans " + itoa(max(0, deathmatch-clock)) + " s"
		}
		k := kills[p.Name]
		return text + " - " + itoa(k) + " victoire" + plural(k)
	}
	return "Hunger Games - partie terminee"
}

func finish() {
	phase = "fin"
	server.SetRule("pvp", false)
	winner := ""
	for name := range alive {
		winner = name
	}
	text := "Hunger Games termines : aucun tribut n'a survecu."
	if winner != "" {
		text = winner + " remporte les Hunger Games !"
	}
	server.Announce(text)
	server.Say(text)
}

func startDeathmatch() {
	if final {
		return
	}
	final = true
	i := 0
	for _, p := range server.Players() {
		if alive[p.Name] {
			i++
			px, pz := pedestal((i-1)*max(1, tributes/count) + 1)
			p.Teleport(float64(px)+0.5, float64(oy)+2.2, float64(pz)+0.5)
		}
	}
	server.Announce("Match a mort : les tributs sont ramenes a la corne d'abondance !")
	server.Say("Match a mort ! La zone ne fait plus que " + strconv.Itoa(finalZone) + " blocs autour de la corne.")
}

func out(name, why string) {
	if (phase == "jeu" || phase == "socle") && alive[name] {
		delete(alive, name)
		count--
		// Le canon : tout le monde sait qu'un tribut est tombé.
		server.SoundAt("explosion", float64(ox), float64(oy+20), float64(oz), 1)
		server.Say(name + " est tombe" + why + ". Il reste " + strconv.Itoa(count) + " tribut" + plural(count) + ".")
		if count <= 1 {
			finish()
		} else if count <= early && startedN > early && phase == "jeu" {
			startDeathmatch()
		}
	}
}

func start() {
	list := server.Players()
	// La carte n'est pas finie : la partie partira dès qu'elle le sera.
	if !built {
		if todo == 0 && len(list) > 0 {
			if x, _, z, ok := list[0].Pos(); ok {
				plan(x, z)
			}
		}
		eager = true
		return
	}
	eager = false
	post, alive, count, kills, final = map[string][3]float64{}, map[string]bool{}, 0, map[string]int{}, false
	for i, p := range list {
		if i < tributes {
			px, pz := pedestal(i + 1)
			at := [3]float64{float64(px) + 0.5, float64(oy) + 2.2, float64(pz) + 0.5}
			post[p.Name] = at
			p.Clear()
			p.SetMode("aventure")
			p.SetHealth(20)
			p.SetHunger(20)
			p.Teleport(at[0], at[1], at[2])
			alive[p.Name] = true
			count++
		} else {
			p.SetMode("spectateur")
			p.Tell("Les douze socles sont pris : vous regardez cette partie.")
		}
	}
	startedN = count
	phase, clock = "socle", 0
	server.SetTime(8)
	server.Announce("Hunger Games : restez sur votre socle, le signal est dans " + strconv.Itoa(hold) + " secondes.")
}

func tick() {
	ticks++
	if phase == "attente" && ticks%5 == 0 {
		if todo > 0 {
			buildStep()
			if built && eager {
				start()
			}
		} else if !built {
			if list := server.Players(); len(list) > 0 {
				if x, _, z, ok := list[0].Pos(); ok {
					plan(x, z)
				}
			}
		}
	}
	// Sur le socle, on ne bouge pas : qui s'en écarte y est remis.
	if phase == "socle" {
		for _, p := range server.Players() {
			at, has := post[p.Name]
			x, _, z, ok := p.Pos()
			if has && ok && (math.Abs(x-at[0]) > 0.6 || math.Abs(z-at[2]) > 0.6) {
				p.Teleport(at[0], at[1], at[2])
			}
		}
	}
	if ticks%20 != 0 {
		return
	}
	list := server.Players()
	switch phase {
	case "attente":
		if len(list) >= minPlayers {
			wait--
			if wait <= 0 {
				start()
			} else if wait <= 5 || wait%5 == 0 {
				server.Announce("Depart dans " + strconv.Itoa(wait) + " s")
			}
		} else {
			wait = countdown
		}
	case "socle":
		clock++
		if clock >= hold {
			phase, clock = "jeu", 0
			if grace > 0 {
				server.Announce("Que les Hunger Games commencent ! Combat dans " + strconv.Itoa(grace) + " secondes.")
			} else {
				server.SetRule("pvp", true)
				server.Announce("Que les Hunger Games commencent ! Le combat est ouvert.")
			}
		} else if hold-clock <= 5 {
			server.Announce(strconv.Itoa(hold - clock))
		}
	case "jeu":
		clock++
		if clock == grace {
			server.SetRule("pvp", true)
			server.Announce("Le combat est ouvert !")
		}
		if clock == refill {
			for _, c := range chests {
				fillChest(c)
			}
			server.Announce("Les coffres de l'arene sont regarnis !")
		}
		if clock == deathmatch-30 {
			server.Announce("Match a mort dans 30 secondes.")
		}
		if clock == deathmatch {
			startDeathmatch()
		}
		// Hors de l'arène, ou hors de la zone du match à mort, on perd de la vie.
		r := float64(zone())
		for _, p := range list {
			if alive[p.Name] {
				x, _, z, ok := p.Pos()
				if ok && (math.Abs(x-float64(ox)) > r || math.Abs(z-float64(oz)) > r) {
					p.Damage(2)
					p.Info("Hors de l'arene ! Revenez vers la corne d'abondance.")
				}
			}
		}
	}
	for _, p := range list {
		p.Send("etat", status(p))
	}
}

func serveur() {
	minPlayers = int(server.SettingNum("joueurs_min", 2))
	countdown = int(server.SettingNum("compte_a_rebours", 20))
	hold = int(server.SettingNum("socle", 10))
	grace = int(server.SettingNum("grace", 15))
	arena = int(server.SettingNum("arene", 90))
	caches = int(server.SettingNum("coffres", 24))
	refill = int(server.SettingNum("coffres_minutes", 5) * 60)
	deathmatch = int(server.SettingNum("match_a_mort_minutes", 10) * 60)
	early = int(server.SettingNum("match_a_mort_survivants", 3))
	finalZone = int(server.SettingNum("zone_finale", 18))
	build = server.SettingBool("construire", false)
	wait = countdown

	server.SetRule("mobs", server.SettingBool("mobs", false))
	server.SetRule("pvp", false)
	server.SetRule("regen", server.SettingBool("regen", true))

	server.OnJoin(func(p server.Player) {
		if phase == "attente" {
			p.SetMode("aventure")
			p.Tell("Bienvenue aux Hunger Games ! La partie commence des que " + strconv.Itoa(minPlayers) + " tributs sont la.")
		} else {
			p.SetMode("spectateur")
			p.Tell("La partie est en cours : vous la regardez en spectateur.")
		}
	})

	server.OnLeave(func(p server.Player) { out(p.Name, " (parti)") })

	server.OnDeath(func(p server.Player, by string) {
		if by != "" && alive[p.Name] {
			kills[by]++
		}
		why := ""
		if by != "" {
			why = ", vaincu par " + by
		}
		out(p.Name, why)
	})

	// Pas de seconde vie : on revient en spectateur, au-dessus de la corne.
	server.OnRespawn(func(p server.Player) {
		if phase == "attente" {
			return
		}
		p.SetMode("spectateur")
		p.Teleport(float64(ox)+0.5, float64(oy)+14, float64(oz)+0.5)
	})

	// L'arène ne se casse pas et l'on n'y bâtit rien : on vit de ce que l'on trouve (sauf si l'hôte le permet).
	server.OnBreak(func(server.Player, int, int, int, string) bool { return build })
	server.OnPlace(func(server.Player, int, int, int, string) bool { return build })

	server.OnTick(tick)

	server.Command("hungergames", "Lance la partie sans attendre (avec « demarrer »), ou dit ou elle en est", func(p server.Player, args string) string {
		if args == "demarrer" && phase == "attente" {
			start()
			return "Hunger Games lances."
		}
		if args == "signal" && phase == "socle" {
			clock = hold
			return "Signal donne."
		}
		if args == "final" && phase == "jeu" {
			startDeathmatch()
			return "Match a mort."
		}
		return status(p)
	})
}

// L'état de la partie, en haut au milieu de l'écran.
func ecran() {
	text := ""
	client.OnMessage(func(name, data string) {
		if name == "etat" {
			text = data
		}
	})
	client.OnHUD(func() {
		if text == "" {
			return
		}
		w, _ := client.Screen()
		tw := client.TextWidth(text)
		client.Rect((w-tw)/2-5, 4, tw+10, 13, client.RGBA(0, 0, 0, 0.55))
		client.Text((w-tw)/2, 7, text, client.RGBA(1, 0.86, 0.36, 1))
	})
}
