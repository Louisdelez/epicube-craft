// Bed Wars : quatre îles dans le ciel, un lit par équipe. Tant que son lit tient, une équipe revient en jeu après
// chaque mort (au bout de quelques secondes) ; le lit détruit, elle n'a plus qu'une vie. Chaque île forge du fer
// et de l'or ; les îlots de diamant et le centre, ses cristaux de braise, se disputent. La partie se durcit avec
// le temps : diamants plus rapides, puis tous les lits détruits, puis la mort subite. La dernière équipe gagne.
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

const (
	modID    = "bedwars"
	gameName = "Bed Wars"
	height   = 250 // altitude des îles
	distance = 26  // du centre à chaque île
)

type team struct {
	id, name string
	dx, dz   int
}

var teams = []team{
	{"rouge", "Rouge", 1, 0},
	{"bleu", "Bleue", -1, 0},
	{"vert", "Verte", 0, 1},
	{"jaune", "Jaune", 0, -1},
}

// Un article de la boutique : objet, quantité, monnaie, prix. Le côté écran affiche la même liste.
type article struct {
	item  string
	n     int
	coin  string
	price int
}

var shop = []article{
	{"fourrure", 16, "lingot_de_fer", 4},
	{"planches_de_hinoki", 8, "lingot_de_fer", 6},
	{"katana_en_pierre", 1, "lingot_de_fer", 10},
	{"pioche_en_bois", 1, "lingot_de_fer", 8},
	{"onigiri", 4, "lingot_de_fer", 3},
	{"katana_en_fer", 1, "diamant", 3},
	{"cuirasse_do_de_fer", 1, "diamant", 4},
	{"obsidienne", 4, "diamant", 4},
	{"pierre_de_muraille", 12, "lingot_d_or", 4},
	{"pioche_en_fer", 1, "lingot_d_or", 6},
	{"arc_yumi", 1, "lingot_d_or", 12},
	{"fleche", 8, "lingot_d_or", 2},
	{"bouclier_tate", 1, "lingot_d_or", 5},
	{"feux_d_artifice", 1, "lingot_d_or", 8},
	{"pomme", 2, "lingot_d_or", 3},
	{"katana_en_diamant", 1, "cristal_de_braise", 4},
	{"casque_kabuto_de_fer", 1, "cristal_de_braise", 2},
	{"jambieres_suneate_de_fer", 1, "cristal_de_braise", 2},
}

// Les réglages de l'hôte, lus au démarrage.
var (
	minPlayers int
	countdown  int
	respawn    int    // secondes d'attente avant de revenir en jeu
	diamondII  int    // secondes : les diamants tombent deux fois plus vite
	bedsGone   int    // secondes : tous les lits sont détruits
	sudden     int    // secondes : mort subite
	kitName    string // équipement donné à chaque entrée en jeu
	// Cadence des générateurs, en secondes (la forge améliorée et Diamants II la divisent par deux).
	ironEvery, goldEvery, gemEvery, emberEvery int
	// Amélioration d'équipe : la forge de l'île produit deux fois plus vite. Elle se paie en diamants.
	forgePrice int
	// Nombre d'équipes au plus (les joueurs s'y répartissent ; au moins deux équipes).
	maxTeams int
)

// L'état de la partie.
var (
	phase              = "attente" // attente, jeu, fin
	wait, ticks, clock int
	ox, oz             int                 // centre de l'arène
	teamOf             = map[string]int{}  // pseudo -> numéro d'équipe (de 1)
	bed                = map[int]bool{}    // numéro d'équipe -> son lit tient encore
	out                = map[string]bool{} // pseudo -> éliminé
	placed             = map[[3]int]bool{} // blocs posés par les joueurs : eux seuls se cassent
	used               int                 // nombre d'équipes de la partie
	forge              = map[int]bool{}    // numéro d'équipe -> forge améliorée
	back               = map[string]int{}  // pseudo -> secondes avant de revenir en jeu
	kills              = map[string]int{}
)

func itoa(n int) string { return strconv.Itoa(n) }

func island(i int) (int, int) { return ox + teams[i-1].dx*distance, oz + teams[i-1].dz*distance }

// Les îlots de diamant, entre les îles des équipes.
func gem(k int) (int, int) {
	d := int(math.Floor(distance * 0.7))
	sx, sz := -1, -1
	if k == 1 || k == 4 {
		sx = 1
	}
	if k <= 2 {
		sz = 1
	}
	return ox + sx*d, oz + sz*d
}

// Une île : son plateau, et un socle qui s'effile vers le bas.
func slab(x, z, r int) {
	server.Fill(x-r, height-1, z-r, x+r, height, z+r, "pierre")
	server.Fill(x-r+1, height-2, z-r+1, x+r-1, height-2, z+r-1, "pierre")
	if r > 2 {
		server.Fill(x-r+2, height-3, z-r+2, x+r-2, height-3, z+r-2, "pierre")
	}
}

func build() {
	// Le centre : une grande île et son générateur de cristaux de braise.
	slab(ox, oz, 5)
	server.SetBlock(ox, height, oz, modID+":generateur")
	for k := 1; k <= 4; k++ {
		gx, gz := gem(k)
		slab(gx, gz, 2)
		server.SetBlock(gx, height, gz, modID+":generateur")
	}
	for i := 1; i <= used; i++ {
		ix, iz := island(i)
		t := teams[i-1]
		slab(ix, iz, 4)
		server.SetBlock(ix, height, iz, modID+":generateur")
		// Le lit, du côté opposé au centre ; la boutique à côté.
		server.SetBlock(ix+t.dx*3, height+1, iz+t.dz*3, modID+":lit_"+t.id)
		server.SetBlock(ix+t.dz*3, height+1, iz+t.dx*3, modID+":boutique")
		bed[i] = true
	}
}

func members(i int) int {
	n := 0
	for name, t := range teamOf {
		if t == i && !out[name] {
			n++
		}
	}
	return n
}

func status(p server.Player) string {
	if phase == "attente" {
		n := len(server.Players())
		if n < minPlayers {
			return gameName + " - en attente de joueurs (" + itoa(n) + "/" + itoa(minPlayers) + ")"
		}
		return gameName + " - depart dans " + itoa(wait) + " s"
	}
	parts := make([]string, 0, used)
	for i := 1; i <= used; i++ {
		state := "sans lit"
		if bed[i] {
			state = "lit"
		}
		parts = append(parts, teams[i-1].name+" "+state+" "+itoa(members(i)))
	}
	mine := ""
	if t := teamOf[p.Name]; t != 0 {
		mine = " - vous : " + teams[t-1].name
	}
	// Ce qui vient : les diamants, les lits, la mort subite (le plus proche, dans l'ordre choisi par l'hôte).
	nextAt, what := 0, ""
	for _, e := range []struct {
		at   int
		what string
	}{{diamondII, "diamants II"}, {bedsGone, "fin des lits"}, {sudden, "mort subite"}} {
		if clock < e.at && (what == "" || e.at < nextAt) {
			nextAt, what = e.at, e.what
		}
	}
	soon := ""
	if what != "" {
		soon = " - " + what + " dans " + itoa(nextAt-clock) + " s"
	} else if clock >= sudden {
		soon = " - mort subite"
	}
	waitText := ""
	if left, ok := back[p.Name]; ok {
		waitText = " - retour dans " + itoa(left) + " s"
	}
	return strings.Join(parts, " | ") + mine + soon + waitText
}

func kit(p server.Player) {
	switch kitName {
	case "base":
		p.Give("bokken", 1)
		p.Give("fourrure", 8)
	case "fer":
		p.Give("katana_en_fer", 1)
		p.Give("cuirasse_do_de_fer", 1)
		p.Give("fourrure", 16)
	}
}

func sendHome(p server.Player) {
	ix, iz := island(teamOf[p.Name])
	p.Teleport(float64(ix)+0.5, height+2, float64(iz)+0.5)
}

func checkEnd() {
	standing, last := 0, 0
	for i := 1; i <= used; i++ {
		if members(i) > 0 {
			standing, last = standing+1, i
		}
	}
	if standing <= 1 && phase == "jeu" {
		phase = "fin"
		server.SetRule("pvp", false)
		text := "Partie terminee."
		if last > 0 {
			text = "L'equipe " + teams[last-1].name + " remporte la partie !"
		}
		server.Announce(text)
		server.Say(text)
	}
}

func start() {
	list := server.Players()
	if len(list) == 0 {
		return
	}
	x, _, z, _ := list[0].Pos()
	ox, oz = int(math.Floor(x)), int(math.Floor(z))
	used = min(maxTeams, max(2, len(list)))
	build()
	teamOf, out, placed, forge, back, kills = map[string]int{}, map[string]bool{}, map[[3]int]bool{}, map[int]bool{}, map[string]int{}, map[string]int{}
	for i, p := range list {
		t := i%used + 1
		teamOf[p.Name] = t
		ix, iz := island(t)
		p.Clear()
		p.SetMode("survie")
		p.SetHealth(20)
		p.SetHunger(20)
		p.SetHome(float64(ix)+0.5, height+2, float64(iz)+0.5)
		sendHome(p)
		kit(p)
		p.Tell("Vous etes dans l'equipe " + teams[t-1].name + ". Clic droit sur la boutique pour acheter.")
	}
	phase, clock = "jeu", 0
	server.SetRule("pvp", true)
	server.Announce(gameName + " : c'est parti !")
}

// Seuls se cassent les blocs posés par les joueurs, et les lits des autres équipes.
func breakBlock(p server.Player, x, y, z int, block string) bool {
	if phase != "jeu" {
		return false
	}
	for i := 1; i <= used; i++ {
		if block == modID+":lit_"+teams[i-1].id {
			if teamOf[p.Name] == i {
				p.Info("C'est votre lit !")
				return false
			}
			bed[i] = false
			text := "Le lit de l'equipe " + teams[i-1].name + " est detruit par " + p.Name + " !"
			server.Announce(text)
			server.Say(text)
			server.SoundAt("explosion", float64(x), float64(y), float64(z), 1)
			return true
		}
	}
	k := [3]int{x, y, z}
	if placed[k] {
		delete(placed, k)
		return true
	}
	return false
}

func placeBlock(p server.Player, x, y, z int, block string) bool {
	if phase != "jeu" || y > height+24 || y < height-12 || abs(x-ox) > distance+14 || abs(z-oz) > distance+14 {
		return false
	}
	placed[[3]int{x, y, z}] = true
	return true
}

func abs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

// Le côté écran demande un article de la boutique, ou l'amélioration de la forge.
func message(p server.Player, name, data string) {
	if name == "forge" && phase == "jeu" && teamOf[p.Name] != 0 {
		t := teamOf[p.Name]
		if forge[t] {
			p.Send("achat", "deja")
		} else if p.Take("diamant", forgePrice) {
			forge[t] = true
			p.Sound("clic", 0.8)
			p.Send("achat", "ok")
			server.Say("L'equipe " + teams[t-1].name + " ameliore sa forge : le fer et l'or y tombent deux fois plus vite.")
		} else {
			p.Send("achat", "non")
		}
		return
	}
	if name != "acheter" || phase != "jeu" {
		return
	}
	n, err := strconv.ParseFloat(strings.TrimSpace(data), 64)
	if err != nil || n != math.Floor(n) || n < 1 || n > float64(len(shop)) {
		return
	}
	item := shop[int(n)-1]
	if p.Take(item.coin, item.price) {
		p.Give(item.item, item.n)
		p.Sound("clic", 0.8)
		p.Send("achat", "ok")
	} else {
		p.Send("achat", "non")
	}
}

func tick() {
	ticks++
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
	case "jeu":
		second(list)
	}
	for _, p := range list {
		p.Send("etat", status(p))
	}
}

// Une seconde de partie.
func second(list []server.Player) {
	clock++
	// Les forges des îles : du fer souvent, de l'or de temps en temps ; deux fois plus vite une fois améliorées.
	for i := 1; i <= used; i++ {
		ix, iz := island(i)
		fast := 1
		if forge[i] {
			fast = 2
		}
		if clock%max(1, ironEvery/fast) == 0 {
			server.DropItem("lingot_de_fer", 1, float64(ix)+0.5, height+1.3, float64(iz)+0.5)
		}
		if clock%max(1, goldEvery/fast) == 0 {
			server.DropItem("lingot_d_or", 1, float64(ix)+0.5, height+1.3, float64(iz)+0.5)
		}
	}
	// Les îlots de diamant, puis le centre et ses cristaux de braise.
	every := gemEvery
	if clock >= diamondII {
		every = max(1, gemEvery/2)
	}
	if clock%every == 0 {
		for k := 1; k <= 4; k++ {
			gx, gz := gem(k)
			server.DropItem("diamant", 1, float64(gx)+0.5, height+1.3, float64(gz)+0.5)
		}
	}
	if clock%emberEvery == 0 {
		server.DropItem("cristal_de_braise", 1, float64(ox)+0.5, height+1.3, float64(oz)+0.5)
	}
	// La partie se durcit.
	if clock == diamondII {
		server.Announce("Diamants II : ils tombent deux fois plus vite.")
	}
	if clock == bedsGone {
		for i := 1; i <= used; i++ {
			if bed[i] {
				ix, iz := island(i)
				server.SetBlock(ix+teams[i-1].dx*3, height+1, iz+teams[i-1].dz*3, "air")
				bed[i] = false
			}
		}
		server.Announce("Tous les lits sont detruits : plus de retour en jeu !")
		server.Say("Tous les lits sont detruits : plus de retour en jeu !")
	}
	if clock == sudden {
		server.Announce("Mort subite !")
	}
	// Ceux qui attendent de revenir en jeu.
	for _, p := range list {
		left, waiting := back[p.Name]
		if !waiting {
			continue
		}
		if left <= 1 {
			delete(back, p.Name)
			if !out[p.Name] {
				p.SetMode("survie")
				p.SetHealth(20)
				p.SetHunger(20)
				sendHome(p)
				kit(p)
			}
		} else {
			back[p.Name] = left - 1
		}
	}
	// Tomber de l'île, c'est mourir.
	for _, p := range list {
		_, y, _, ok := p.Pos()
		_, waiting := back[p.Name]
		playing := teamOf[p.Name] != 0 && !out[p.Name] && !waiting
		if ok && y < height-30 && playing {
			p.Damage(1000)
		} else if playing && clock > sudden && clock%3 == 0 {
			p.Damage(1)
		}
	}
}

func serveur() {
	minPlayers = int(server.SettingNum("joueurs_min", 2))
	countdown = int(server.SettingNum("compte_a_rebours", 15))
	respawn = int(server.SettingNum("reapparition", 5))
	diamondII = int(server.SettingNum("diamants_ii_minutes", 6) * 60)
	bedsGone = int(server.SettingNum("fin_des_lits_minutes", 10) * 60)
	sudden = int(server.SettingNum("mort_subite_minutes", 15) * 60)
	kitName = server.SettingText("kit", "base")
	ironEvery = int(server.SettingNum("fer_secondes", 2))
	goldEvery = int(server.SettingNum("or_secondes", 8))
	gemEvery = int(server.SettingNum("diamant_secondes", 20))
	emberEvery = int(server.SettingNum("braise_secondes", 30))
	forgePrice = int(server.SettingNum("forge_prix", 6))
	maxTeams = int(server.SettingNum("equipes", 4))
	wait = countdown

	for _, t := range teams {
		server.RegisterBlock(server.Block{ID: "lit_" + t.id, Name: "Lit de l'equipe " + t.name, Hardness: 0.6, NoDrop: true})
	}
	server.RegisterBlock(server.Block{ID: "boutique", Name: "Boutique", Hardness: -1})
	server.RegisterBlock(server.Block{ID: "generateur", Name: "Generateur", Hardness: -1, Light: 8})

	server.SetRule("mobs", false)
	server.SetRule("pvp", false)

	server.OnJoin(func(p server.Player) {
		if phase == "attente" {
			p.SetMode("aventure")
			p.Tell("Bienvenue dans " + gameName + " ! La partie commence des que " + itoa(minPlayers) + " joueurs sont la.")
		} else {
			p.SetMode("spectateur")
			p.Tell("La partie est en cours : vous la regardez en spectateur.")
		}
	})

	server.OnLeave(func(p server.Player) {
		if teamOf[p.Name] != 0 {
			out[p.Name] = true
			checkEnd()
		}
	})

	server.OnDeath(func(p server.Player, killer string) {
		t := teamOf[p.Name]
		if phase != "jeu" || t == 0 {
			return
		}
		if killer != "" {
			kills[killer]++
		}
		if !bed[t] {
			out[p.Name] = true
			by := ""
			if killer != "" {
				by = " par " + killer
			}
			server.Say(p.Name + " (equipe " + teams[t-1].name + ") est elimine" + by + ".")
			checkEnd()
		}
	})

	server.OnRespawn(func(p server.Player) {
		if phase == "attente" {
			return
		}
		if out[p.Name] || teamOf[p.Name] == 0 {
			p.SetMode("spectateur")
			return
		}
		// Le lit tient : on attend quelques secondes au-dessus de son île, puis on revient en jeu.
		ix, iz := island(teamOf[p.Name])
		p.SetMode("spectateur")
		p.Teleport(float64(ix)+0.5, height+10, float64(iz)+0.5)
		back[p.Name] = respawn
		p.Info("Retour en jeu dans " + itoa(respawn) + " secondes.")
	})

	server.OnBreak(breakBlock)
	server.OnPlace(placeBlock)

	// La boutique s'ouvre d'un clic droit ; le côté écran envoie ensuite l'article voulu.
	server.OnInteract(func(p server.Player, x, y, z int, block string) bool {
		if block == modID+":boutique" {
			p.Send("boutique", itoa(forgePrice))
			return false
		}
		return true
	})

	server.OnMessage(message)
	server.OnTick(tick)

	server.Command(modID, "Lance la partie sans attendre (avec « demarrer »), ou dit ou elle en est", func(p server.Player, args string) string {
		if args == "demarrer" && phase == "attente" {
			start()
			return gameName + " lance."
		}
		return status(p)
	})
}

// ------------------------------------------------------------------------------------------------ côté écran

// Ce qu'affiche la boutique : l'icône, le nom et le prix de chaque article, dans l'ordre du serveur.
var shopRows = [][3]string{
	{"fourrure", "16 fourrures", "4 fer"},
	{"planches_de_hinoki", "8 planches", "6 fer"},
	{"katana_en_pierre", "Katana en pierre", "10 fer"},
	{"pioche_en_bois", "Pioche en bois", "8 fer"},
	{"onigiri", "4 onigiri", "3 fer"},
	{"katana_en_fer", "Katana en fer", "3 diamants"},
	{"cuirasse_do_de_fer", "Cuirasse de fer", "4 diamants"},
	{"obsidienne", "4 obsidiennes", "4 diamants"},
	{"pierre_de_muraille", "12 pierres", "4 or"},
	{"pioche_en_fer", "Pioche en fer", "6 or"},
	{"arc_yumi", "Arc yumi", "12 or"},
	{"fleche", "8 fleches", "2 or"},
	{"bouclier_tate", "Bouclier", "5 or"},
	{"feux_d_artifice", "Feux d'artifice", "8 or"},
	{"pomme", "2 pommes", "3 or"},
	{"katana_en_diamant", "Katana en diamant", "4 braises"},
	{"casque_kabuto_de_fer", "Casque de fer", "2 braises"},
	{"jambieres_suneate_de_fer", "Jambieres de fer", "2 braises"},
}

// La fenêtre : deux colonnes de neuf articles, et l'amélioration de la forge en bas.
const winW, winH, rows = 452, 250, 9

// Le rectangle de l'article numéro i (de 1).
func row(i int) (x, y, w, h float64) {
	sw, sh := client.Screen()
	col := (i - 1) / rows
	return (sw-winW)/2 + 8 + float64(col)*220, (sh-winH)/2 + 24 + float64((i-1)%rows)*21, 216, 19
}

func forgeRow() (x, y, w, h float64) {
	sw, sh := client.Screen()
	return (sw-winW)/2 + 8, (sh-winH)/2 + 24 + rows*21 + 2, 216, 19
}

func inside(mx, my, x, y, w, h float64) bool { return mx >= x && mx < x+w && my >= y && my < y+h }

// L'état des équipes en haut, et la fenêtre de la boutique.
func ecran() {
	state, open, note := "", false, ""
	forgePrice := "6" // prix de la forge, envoyé par le serveur à l'ouverture de la boutique

	client.OnMessage(func(name, data string) {
		switch name {
		case "etat":
			state = data
		case "boutique":
			open, note = true, ""
			if data != "" {
				forgePrice = data
			}
			client.OpenScreen()
		case "achat":
			switch data {
			case "ok":
				note = "Achete !"
			case "deja":
				note = "La forge est deja amelioree."
			default:
				note = "Pas assez de quoi payer."
			}
		}
	})

	client.OnClose(func() { open = false })

	client.OnClick(func(x, y float64, button int) {
		if !open || button != 0 {
			return
		}
		for i := 1; i <= len(shopRows); i++ {
			if rx, ry, rw, rh := row(i); inside(x, y, rx, ry, rw, rh) {
				client.Send("acheter", itoa(i))
			}
		}
		if fx, fy, fw, fh := forgeRow(); inside(x, y, fx, fy, fw, fh) {
			client.Send("forge", "")
		}
	})

	client.OnHUD(func() {
		w, h := client.Screen()
		if state != "" {
			tw := client.TextWidth(state)
			client.Rect((w-tw)/2-5, 4, tw+10, 13, client.RGBA(0, 0, 0, 0.55))
			client.Text((w-tw)/2, 7, state, client.RGBA(1, 0.86, 0.36, 1))
		}
		if !open {
			return
		}
		x, y := (w-winW)/2, (h-winH)/2
		client.Rect(x-1, y-1, winW+2, winH+2, client.RGBA(0.3, 0.2, 0.05, 1))
		client.Rect(x, y, winW, winH, client.RGBA(0.09, 0.08, 0.12, 0.96))
		client.Text(x+8, y+8, "Boutique", client.RGBA(1, 0.86, 0.36, 1))
		mx, my := client.Mouse()
		line := func(rx, ry, rw, rh float64, icon, label, price string) {
			if inside(mx, my, rx, ry, rw, rh) {
				client.Rect(rx, ry, rw, rh, client.RGBA(0.85, 0.65, 0.16, 0.9))
			} else {
				client.Rect(rx, ry, rw, rh, client.RGBA(0.2, 0.18, 0.26, 0.9))
			}
			client.Icon(rx+3, ry+2, 15, icon)
			client.Text(rx+23, ry+6, label, client.White)
			client.Text(rx+rw-client.TextWidth(price)-6, ry+6, price, client.RGBA(0.8, 0.82, 0.9, 1))
		}
		for i, item := range shopRows {
			rx, ry, rw, rh := row(i + 1)
			line(rx, ry, rw, rh, item[0], item[1], item[2])
		}
		fx, fy, fw, fh := forgeRow()
		line(fx, fy, fw, fh, "lingot_de_fer", "Forge d'equipe x2", forgePrice+" diamants")
		client.Text(x+236, y+winH-14, note, client.RGBA(0.6, 1, 0.6, 1))
		client.Text(x+winW-8-client.TextWidth("Echap : fermer"), y+winH-14, "Echap : fermer", client.RGBA(0.72, 0.74, 0.8, 1))
	})
}
