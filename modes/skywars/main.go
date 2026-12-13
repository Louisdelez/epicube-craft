// Sky Wars : huit îles autour d'une île centrale, haut dans le ciel. Chaque joueur attend dans une cage au-dessus
// de la sienne ; au départ les cages s'ouvrent, on vide ses coffres, on bâtit un pont vers les autres ou vers le
// centre, mieux garni. Tomber dans le vide tue, il n'y a pas de seconde vie : le dernier debout gagne. Les coffres
// se regarnissent une fois en cours de partie.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

const (
	height  = 250 // altitude des îles
	radius  = 34  // du centre à chaque île
	islands = 8
)

// Réglages de l'hôte, lus au démarrage.
var (
	minPlayers int
	countdown  int // secondes d'attente une fois assez de joueurs réunis
	cageTime   int // secondes passées dans la cage avant qu'elle s'ouvre
	refill     int // secondes avant que les coffres se regarnissent (0 : jamais)
	sudden     int // secondes avant la mort subite
)

// loot est un butin possible d'un coffre : objet, minimum, maximum, chances sur 10.
type loot struct {
	item     string
	min, max int
	chance   int
}

// Butin des îles (de quoi s'armer et bâtir) et du centre (de quoi gagner).
var (
	islandLoot = []loot{
		{"planches_de_hinoki", 12, 24, 10}, {"pierre_de_muraille", 8, 20, 8}, {"fourrure", 8, 16, 6},
		{"katana_en_pierre", 1, 1, 6}, {"bokken", 1, 1, 5}, {"hache_ono_en_pierre", 1, 1, 4}, {"pioche_en_pierre", 1, 1, 5},
		{"onigiri", 2, 5, 8}, {"viande_cuite", 1, 3, 5}, {"fleche", 4, 10, 4}, {"arc_yumi", 1, 1, 3},
		{"kunai", 2, 5, 4}, {"bouclier_tate", 1, 1, 2}, {"seau_d_eau", 1, 1, 3}, {"lingot_de_fer", 1, 4, 4},
	}
	islandArmor = []string{"chapeau_kasa", "veste_de_cuir", "hakama_de_cuir", "sandales_waraji"}
	midLoot     = []loot{
		{"katana_en_fer", 1, 1, 7}, {"katana_en_diamant", 1, 1, 2}, {"arc_yumi", 1, 1, 6}, {"fleche", 8, 16, 8},
		{"feux_d_artifice", 1, 3, 4}, {"pomme", 2, 4, 6}, {"diamant", 1, 3, 4}, {"obsidienne", 4, 8, 4},
		{"naginata", 1, 1, 3}, {"massue_tetsubo", 1, 1, 2}, {"planches_de_hinoki", 24, 48, 8}, {"viande_cuite", 3, 6, 7},
	}
	midArmor = []string{"casque_kabuto_de_fer", "cuirasse_do_de_fer", "cuissards_haidate_de_fer", "jambieres_suneate_de_fer"}
)

// chest est un coffre de l'arène ; mid : un coffre du centre.
type chest struct {
	x, y, z int
	mid     bool
}

// État de la partie.
var (
	phase              = "attente" // attente, cage, jeu, fin
	wait, ticks, clock int
	ox, oz             int // centre de l'arène
	built              bool
	islandOf           = map[string]int{} // pseudo -> numéro de son île
	alive              = map[string]bool{}
	count              int
	kills              = map[string]int{}
	chests             []chest
	seed               int64 = 12345
)

// roll est un tirage simple et reproductible, de 0 à n-1 : les scripts n'ont pas d'horloge à eux.
func roll(n int) int {
	seed = (seed*1103515245 + 12345) % 2147483648
	return int(seed % int64(n))
}

func island(i int) (int, int) {
	a := float64(i-1) / islands * 2 * math.Pi
	return ox + int(math.Floor(math.Cos(a)*radius+0.5)), oz + int(math.Floor(math.Sin(a)*radius+0.5))
}

// put range un objet dans un coffre. Un objet existe-t-il sous ce nom ? Une carte ne doit pas tomber en panne pour
// un butin mal nommé : l'erreur du jeu est avalée.
func put(x, y, z int, item string, n int) (ok bool) {
	defer func() {
		if recover() != nil {
			ok = false
		}
	}()
	return server.Chest(x, y, z, item, n)
}

func fillChest(c chest) {
	list, armor, most := islandLoot, islandArmor, 7
	if c.mid {
		list, armor, most = midLoot, midArmor, 9
	}
	placed := 0
	for _, l := range list {
		if roll(10) < l.chance && placed < most {
			put(c.x, c.y, c.z, l.item, l.min+roll(l.max-l.min+1))
			placed++
		}
	}
	// Toujours de quoi bâtir, et une pièce d'armure une fois sur deux.
	put(c.x, c.y, c.z, "planches_de_hinoki", 16)
	if roll(2) == 0 {
		put(c.x, c.y, c.z, armor[roll(len(armor))], 1)
	}
}

// buildIsland bâtit une île : un socle de roche qui s'effile vers le bas, de la terre, de l'herbe, un arbre et deux
// coffres.
func buildIsland(ix, iz, r int, mid bool) {
	for d := 0; d <= 4; d++ {
		rr := max(1, r-d)
		block := "pierre"
		if d == 0 {
			block = "herbe"
		} else if d < 2 {
			block = "terre"
		}
		server.Fill(ix-rr, height-d, iz-rr, ix+rr, height-d, iz+rr, block)
	}
	if mid {
		// Le centre : une estrade de pierre, quatre coffres et un minerai de diamant en son cœur.
		server.Fill(ix-2, height+1, iz-2, ix+2, height+1, iz+2, "pierre_de_muraille")
		server.SetBlock(ix, height+1, iz, "minerai_de_diamant")
		for _, o := range [][2]int{{2, 0}, {-2, 0}, {0, 2}, {0, -2}} {
			chests = append(chests, chest{ix + o[0], height + 2, iz + o[1], true})
		}
	} else {
		// Un petit arbre pour le bois, et les coffres de part et d'autre.
		server.Fill(ix+2, height+1, iz+2, ix+2, height+3, iz+2, "tronc_de_cedre")
		server.Fill(ix+1, height+4, iz+1, ix+3, height+5, iz+3, "feuilles")
		chests = append(chests, chest{ix - 2, height + 1, iz, false}, chest{ix, height + 1, iz - 2, false})
	}
}

func cage(ix, iz int, open bool) {
	y := height + 7
	if open {
		server.Fill(ix-1, y, iz-1, ix+1, y+3, iz+1, "air")
	} else {
		server.Fill(ix-1, y, iz-1, ix+1, y+3, iz+1, "paroi_shoji")
		server.Fill(ix, y+1, iz, ix, y+2, iz, "air")
	}
}

// La carte se bâtit pendant l'attente, une île à la fois : elle est prête quand la partie commence.
var todo []int // îles qui restent à bâtir (0 : le centre)

func plan(x, z float64) {
	ox, oz = int(math.Floor(x)), int(math.Floor(z))
	// Un reste toujours positif, comme le % de Lua.
	seed = ((int64(ox)*7919+int64(oz)*104729+int64(ticks))%2147483648 + 2147483648) % 2147483648
	chests, todo, built = nil, []int{0}, false
	for i := 1; i <= islands; i++ {
		todo = append(todo, i)
	}
}

func buildStep() {
	if len(todo) == 0 {
		return
	}
	i := todo[0]
	todo = todo[1:]
	first := len(chests)
	if i == 0 {
		buildIsland(ox, oz, 7, true)
	} else {
		ix, iz := island(i)
		buildIsland(ix, iz, 4, false)
	}
	for _, c := range chests[first:] {
		fillChest(c)
	}
	if len(todo) == 0 {
		todo, built = nil, true
	}
}

func plural(n int, word string) string {
	if n > 1 {
		return word + "s"
	}
	return word
}

func status(p server.Player) string {
	switch phase {
	case "attente":
		n := len(server.Players())
		if n < minPlayers {
			return "Sky Wars - en attente de joueurs (" + itoa(n) + "/" + itoa(minPlayers) + ")"
		}
		return "Sky Wars - depart dans " + itoa(wait) + " s"
	case "cage":
		return "Sky Wars - les cages s'ouvrent dans " + itoa(max(0, cageTime-clock)) + " s"
	case "jeu":
		text := "Sky Wars - " + itoa(count) + " en vie"
		if clock < refill {
			text += " - coffres regarnis dans " + itoa(refill-clock) + " s"
		}
		k := kills[p.Name]
		return text + " - " + itoa(k) + " " + plural(k, "victoire")
	}
	return "Sky Wars - partie terminee"
}

func finish() {
	phase = "fin"
	server.SetRule("pvp", false)
	winner := ""
	for name := range alive {
		winner = name
	}
	text := "Sky Wars termine : personne n'est reste debout."
	if winner != "" {
		text = winner + " remporte la partie de Sky Wars !"
	}
	server.Announce(text)
	server.Say(text)
}

func out(name, why string) {
	if (phase == "jeu" || phase == "cage") && alive[name] {
		delete(alive, name)
		count--
		server.Say(name + " est elimine" + why + ". Il reste " + itoa(count) + " " + plural(count, "joueur") + ".")
		if count <= 1 {
			finish()
		}
	}
}

var eager bool // départ demandé avant la fin de la construction

func start() {
	list := server.Players()
	if len(list) == 0 {
		return
	}
	// La carte n'est pas finie : la partie partira dès qu'elle le sera.
	if !built {
		if len(todo) == 0 {
			x, _, z, _ := list[0].Pos()
			plan(x, z)
		}
		eager = true
		return
	}
	eager = false
	islandOf, alive, count, kills = map[string]int{}, map[string]bool{}, 0, map[string]int{}
	// Les joueurs sont répartis sur des îles aussi éloignées que possible les unes des autres.
	step := max(1, islands/min(len(list), islands))
	for i, p := range list {
		if i < islands {
			n := (i*step)%islands + 1
			islandOf[p.Name] = n
			ix, iz := island(n)
			cage(ix, iz, false)
			p.Clear()
			p.SetMode("aventure")
			p.SetHealth(20)
			p.SetHunger(20)
			p.Teleport(float64(ix)+0.5, height+8.2, float64(iz)+0.5)
			alive[p.Name] = true
			count++
		} else {
			p.SetMode("spectateur")
			p.Tell("Les huit iles sont prises : vous regardez cette partie.")
		}
	}
	phase, clock = "cage", 0
	server.SetTime(10)
	server.Announce("Sky Wars : les cages s'ouvrent dans " + itoa(cageTime) + " secondes !")
}

func release() {
	for name, n := range islandOf {
		if alive[name] {
			ix, iz := island(n)
			cage(ix, iz, true)
		}
	}
	for _, p := range server.Players() {
		if alive[p.Name] {
			p.SetMode("survie")
		}
	}
	phase, clock = "jeu", 0
	server.SetRule("pvp", true)
	server.Announce("C'est parti ! Videz vos coffres, le centre est mieux garni.")
}

// inside : dans la cage, on ne casse ni ne pose rien ; hors de l'arène non plus.
func inside(x, y, z int) bool {
	return abs(x-ox) <= radius+12 && abs(z-oz) <= radius+12 && y >= height-12 && y <= height+30
}

func serveur() {
	minPlayers = int(server.SettingNum("joueurs_min", 2))
	countdown = int(server.SettingNum("compte_a_rebours", 15))
	cageTime = int(server.SettingNum("cage", 8))
	refill = int(server.SettingNum("coffres_minutes", 3) * 60)
	sudden = int(server.SettingNum("mort_subite_minutes", 8) * 60)
	wait = countdown

	server.SetRule("mobs", server.SettingBool("mobs", false))
	server.SetRule("pvp", false)
	server.SetRule("regen", server.SettingBool("regen", true))

	server.OnJoin(func(p server.Player) {
		if phase == "attente" {
			p.SetMode("aventure")
			p.Tell("Bienvenue dans Sky Wars ! La partie commence des que " + itoa(minPlayers) + " joueurs sont la.")
		} else {
			p.SetMode("spectateur")
			p.Tell("La partie est en cours : vous la regardez en spectateur.")
		}
	})

	server.OnLeave(func(p server.Player) { out(p.Name, " (parti)") })

	server.OnDeath(func(p server.Player, killer string) {
		if killer != "" && alive[p.Name] {
			kills[killer]++
		}
		if killer != "" {
			out(p.Name, " par "+killer)
		} else {
			out(p.Name, "")
		}
	})

	// Pas de seconde vie : on revient en spectateur, au-dessus du centre.
	server.OnRespawn(func(p server.Player) {
		if phase == "attente" {
			return
		}
		p.SetMode("spectateur")
		p.Teleport(float64(ox)+0.5, height+12, float64(oz)+0.5)
	})

	server.OnBreak(func(p server.Player, x, y, z int, block string) bool { return phase == "jeu" && inside(x, y, z) })
	server.OnPlace(func(p server.Player, x, y, z int, block string) bool { return phase == "jeu" && inside(x, y, z) })

	server.OnTick(func() {
		ticks++
		// Dès qu'un joueur est là, la carte se bâtit autour de lui, une île tous les quarts de seconde.
		if phase == "attente" && ticks%5 == 0 {
			if len(todo) > 0 {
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
					server.Announce("Depart dans " + itoa(wait) + " s")
				}
			} else {
				wait = countdown
			}
		case "cage":
			clock++
			if clock >= cageTime {
				release()
			} else if cageTime-clock <= 3 {
				server.Announce(itoa(cageTime - clock))
			}
		case "jeu":
			clock++
			if clock == refill {
				for _, c := range chests {
					fillChest(c)
				}
				server.Announce("Les coffres sont regarnis !")
			}
			if clock == sudden {
				server.Announce("Mort subite : la vie ne remonte plus, et l'air se fait rare.")
				server.SetRule("regen", false)
			}
			for _, p := range list {
				if alive[p.Name] {
					_, y, _, ok := p.Pos()
					// Tomber dans le vide, c'est mourir. À la mort subite, tout le monde perd de la vie.
					if ok && y < height-30 {
						p.Damage(1000)
					} else if clock > sudden && clock%3 == 0 {
						p.Damage(1)
					}
				}
			}
		}
		for _, p := range list {
			p.Send("etat", status(p))
		}
	})

	server.Command("skywars", "Lance la partie sans attendre (avec « demarrer »), ou dit ou elle en est", func(p server.Player, args string) string {
		if args == "demarrer" && phase == "attente" {
			start()
			return "Sky Wars lance."
		}
		if args == "ouvrir" && phase == "cage" {
			release()
			return "Cages ouvertes."
		}
		return status(p)
	})
}

func itoa(n int) string { return strconv.Itoa(n) }

func abs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

// ecran : l'état de la partie, en haut au milieu.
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
