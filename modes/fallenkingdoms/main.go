// Fallen Kingdoms (concept de Zelvac, revu par Trifcan pour Epicube : « vous devez protéger le cœur de votre
// base contre les assauts ennemis ») : de deux à six royaumes qui bâtissent, s'équipent, puis vont détruire le
// cœur des autres.
//
// On attend dans une salle d'attente suspendue en hauteur, et l'on y choisit son royaume en marchant sur sa
// couleur (ou avec /royaume). La partie lancée, chaque royaume reçoit sa base toute prête : une esplanade bordée de
// sa couleur, un torii, un coffre garni, un établi, un fourneau, une mine dessous, et son cœur. Deux cartes :
// « Royaumes », sur le relief du monde, et « Archipel céleste », des îles dans le ciel reliées par ce que l'on
// bâtit. Un trésor est enfoui sous le centre de la carte.
//
// On ne bâtit que chez soi (sauf échelles, lanternes et feux d'artifice) ; les bases ennemies sont intouchables
// jusqu'aux assauts. Le combat s'ouvre après la paix, le Yomi et Takamagahara après un temps, les assauts
// ensuite, et le match à mort fait tomber tous les cœurs. Tant que son cœur bat, une équipe revient en jeu après
// chaque mort, et ses joueurs partis peuvent revenir ; le cœur détruit, elle n'a plus qu'une vie. On peut
// rejoindre une partie en cours dans un royaume dont le cœur bat. Le dernier royaume debout gagne ; au temps,
// celui dont le cœur a le plus de vie. Puis retour en salle d'attente, et une nouvelle carte.
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"

	epicube "github.com/Louisdelez/epicube-craft/kit-go"
	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/minijeu"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

const (
	core  = "fallenkingdoms:coeur"
	apple = "fallenkingdoms:pomme_doree"
	sky   = 150 // altitude du sol des îles de l'Archipel céleste
)

// Un royaume : son nom, le mot de sa couleur (« fourrure_rouge »), sa teinte à l'écran (r,g,b de 0 à 1).
type kingdom struct{ name, color, hue string }

var kingdoms = []kingdom{
	{"Rouge", "rouge", "0.92,0.28,0.24"},
	{"Bleue", "bleue", "0.32,0.55,0.98"},
	{"Verte", "verte", "0.36,0.82,0.32"},
	{"Jaune", "jaune", "0.98,0.86,0.26"},
	{"Orange", "orange", "0.98,0.58,0.18"},
	{"Magenta", "magenta", "0.85,0.35,0.85"},
}

// Les réglages de l'hôte.
var (
	peace, worlds, assault int // secondes : fin de la paix, ouverture des autres mondes, des assauts
	sudden                 int // secondes : le match à mort fait tomber tous les cœurs (0 : jamais)
	heart                  int // coups que tient un cœur
	limit                  int // durée de la partie en secondes (0 : sans fin)
	spread                 int // du centre de la carte au cœur de chaque royaume
	radius                 int // demi-côté d'une base
	border                 int // demi-côté de la carte
	freeBuild              bool
	maxKingdoms            int
	mapChoice              string // « royaumes », « archipel » ou « hasard »
)

// L'état d'une partie.
var (
	game   *minijeu.Game
	inSky  bool               // la carte de la partie est l'Archipel céleste
	used   []int              // les royaumes de la partie (de 1)
	hp     = map[int]int{}    // royaume -> vie de son cœur
	base   = map[int][3]int{} // royaume -> centre de sa base : x, sol, z (le cœur est un bloc au-dessus)
	front  = map[int][2]int{} // royaume -> le côté de sa base qui regarde le centre
	want   = map[string]int{} // pseudo -> royaume choisi en salle d'attente
	alarm  = map[int]int{}    // royaume -> dernière seconde où l'on a prévenu ses joueurs d'une attaque
	anchor [2]int             // sous la salle d'attente : le point de départ du monde
	floorY int                // le plancher de la salle d'attente
	seed   uint32             // le hasard de la carte
)

func itoa(n int) string { return strconv.Itoa(n) }

func iabs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

func sign(n int) int {
	switch {
	case n > 0:
		return 1
	case n < 0:
		return -1
	}
	return 0
}

// roll rend un tirage de 0 à n-1, reproductible pour une carte.
func roll(n int) int {
	seed = seed*1664525 + 1013904223
	return int((seed >> 8) % uint32(max(n, 1)))
}

func serveur() {
	peace = int(server.SettingNum("grace", 300))
	worlds = int(server.SettingNum("autres_mondes", 600))
	assault = int(server.SettingNum("assauts", 900))
	sudden = int(server.SettingNum("mort_subite", 2400))
	heart = max(1, int(server.SettingNum("coeur", 10)))
	limit = int(server.SettingNum("duree", 60)) * 60
	spread = int(server.SettingNum("distance", 90))
	radius = int(server.SettingNum("taille_base", 14))
	border = max(int(server.SettingNum("taille_carte", 180)), spread+radius*2+12)
	freeBuild = server.SettingBool("construire_partout", false)
	maxKingdoms = min(len(kingdoms), max(2, int(server.SettingNum("equipes", 4))))
	mapChoice = server.SettingText("carte", "royaumes")
	var teams []string
	for _, k := range kingdoms[:maxKingdoms] {
		teams = append(teams, k.name)
	}
	server.RegisterBlock(server.Block{ID: "coeur", Name: "Coeur du royaume", Hardness: 2, Light: 12, NoDrop: true})
	// La pomme dorée : une pomme entourée d'or ; elle rend quatre cœurs (réglable).
	server.RegisterItem(server.Item{ID: "pomme_doree", Name: "Pomme doree", Stack: 16})
	server.Shaped("pomme_doree", 1, []string{"GGG", "GPG", "GGG"}, map[rune]string{'G': "lingot_d_or", 'P': "pomme"})
	appleHeal := server.SettingNum("soin_pomme", 8)
	server.OnUse(func(p server.Player, item string) bool {
		if item != apple {
			return true
		}
		if p.Health() >= 20 {
			p.Info("Vous etes deja en pleine forme.")
			return false
		}
		if p.Take(item, 1) {
			p.SetHealth(math.Min(20, p.Health()+appleHeal))
			p.Sound("mange", 0.9)
		}
		return false
	})

	game = minijeu.New(minijeu.Def{
		ID: "fallenkingdoms", Name: "Fallen Kingdoms",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    max(1, int(server.SettingNum("compte_a_rebours", 30))),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        teams,
		Places:       40,
		Mode:         "survie",
		Limit:        limit,
		Again:        20,
		Lobby:        lobby,
		Waiting:      waiting,
		Assign:       assign,
		Build:        build,
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, y, z := home(team)
			p.SetHome(x, y, z)
			p.Teleport(x, y, z)
			kit(p)
		},
		Start: func(g *minijeu.Game) {
			server.SetRule("pvp", peace <= 0)
			server.SetTime(7)
			server.Say("Batissez votre royaume et equipez-vous : on ne pose de blocs que dans sa base. Combat dans " + clock(peace) + ", autres mondes dans " + clock(worlds) + ", assauts dans " + clock(assault) + ".")
			if sudden > 0 {
				server.Say("Match a mort dans " + clock(sudden) + " : tous les coeurs tomberont.")
			}
			server.Say("Un tresor est enfoui sous le centre de la carte. Le chat va a votre royaume ; commencez par ! pour parler a tous.")
		},
		// Tant que le cœur de son royaume bat, on y revient après chaque mort.
		Death:   func(g *minijeu.Game, p server.Player, killer string) bool { return hp[g.Team(p)] > 0 },
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		// Qui se déconnecte garde sa place tant que le cœur de son royaume bat.
		Keep:    func(g *minijeu.Game, p server.Player) bool { return hp[g.Team(p)] > 0 },
		Late:    late,
		Second:  second,
		Status:  status,
		Timeout: timeout,
	})

	// Les créatures, si l'hôte les veut (le mini-jeu les coupe d'office).
	if server.SettingBool("mobs", true) {
		server.SetRule("mobs", true)
	}
	// Le tableau des royaumes reste à jour après la fin.
	server.OnTick(func() {
		if game.Phase == "fin" && game.Ticks%20 == 0 {
			board()
		}
	})
	// En partie, on parle à son royaume ; « ! » devant le message, à tous.
	server.OnChat(func(p server.Player, text string) bool {
		t := game.Team(p)
		if game.Phase != "jeu" || t == 0 || !game.Alive(p) {
			return true
		}
		if strings.HasPrefix(text, "!") {
			if rest := strings.TrimSpace(text[1:]); rest != "" {
				server.Say("[Tous] " + p.Name + " (" + kingdoms[t-1].name + ") : " + rest)
			}
			return false
		}
		for _, name := range game.Members(t) {
			if q, ok := server.Find(name); ok {
				q.Tell("[" + kingdoms[t-1].name + "] " + p.Name + " : " + text)
			}
		}
		return false
	})
	server.OnBreak(onBreak)
	server.OnPlace(onPlace)
	server.OnInteract(func(p server.Player, x, y, z int, block string) bool {
		if game.Phase != "jeu" || !game.Alive(p) || !strings.HasPrefix(block, "coffre") && block != "fourneau_kamado" {
			return true
		}
		if t := owner(x, z); t != 0 && t != game.Team(p) && game.Clock < assault {
			p.Info("Les coffres des autres royaumes sont scelles jusqu'aux assauts.")
			return false
		}
		return true
	})
	server.Command("royaume", "Choisit son royaume en salle d'attente : /royaume rouge, bleue, verte, jaune...", func(p server.Player, args string) string {
		if game.Phase != "attente" {
			return "On choisit son royaume en salle d'attente, avant la partie."
		}
		arg := strings.TrimSpace(args)
		for k := 1; k <= maxKingdoms; k++ {
			if strings.EqualFold(arg, kingdoms[k-1].color) || strings.EqualFold(arg, kingdoms[k-1].name) {
				want[p.Name] = k
				return "Vous rejoindrez le royaume " + kingdoms[k-1].name + "."
			}
		}
		var names []string
		for _, k := range kingdoms[:maxKingdoms] {
			names = append(names, k.color)
		}
		return "Royaumes : " + strings.Join(names, ", ") + "."
	})
}

// L'équipement donné à l'entrée en jeu et à chaque retour.
func kit(p server.Player) {
	p.Give("katana_en_pierre", 1)
	p.Give("pioche_en_pierre", 1)
	p.Give("hache_ono_en_pierre", 1)
	p.Give("onigiri", 8)
}

// clock écrit une durée : « 4 min 30 s », « 45 s ».
func clock(s int) string {
	switch {
	case s <= 0:
		return "0 s"
	case s < 60:
		return itoa(s) + " s"
	case s%60 == 0:
		return itoa(s/60) + " min"
	}
	return itoa(s/60) + " min " + itoa(s%60) + " s"
}

// mmss écrit une durée en minutes et secondes : « 4:05 ».
func mmss(s int) string {
	s = max(0, s)
	r := itoa(s % 60)
	if len(r) < 2 {
		r = "0" + r
	}
	return itoa(s/60) + ":" + r
}

// ------------------------------------------------------------------------------------------- le relief

// top rend la hauteur du bloc plein le plus haut de la colonne ; ok est faux si la colonne est vide.
func top(x, z int) (int, bool) {
	v := epicube.At(epicube.Call(epicube.OpTop, x, z), 0)
	return v.Int(), v.Kind == epicube.Num
}

// ground rend la hauteur du sol d'une colonne : sous les arbres, et à la surface de l'eau ; wet dit s'il y a de
// l'eau dessus.
func ground(x, z int) (y int, wet bool) {
	y, ok := top(x, z)
	if !ok {
		return 64, false
	}
	for n := 0; n < 40 && y > 1; n++ {
		b := server.BlockAt(x, y, z)
		if !strings.Contains(b, "feuill") && !strings.Contains(b, "tronc") && !strings.Contains(b, "bambou") {
			break
		}
		y--
	}
	for n := 0; n < 80 && server.BlockAt(x, y+1, z) == "eau"; n++ {
		y, wet = y+1, true
	}
	return y, wet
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

// site choisit le centre de la carte de la partie numéro round : loin des cartes déjà jouées et, sur le relief,
// là où il y a le moins d'eau. L'archipel n'est jamais sous la salle d'attente.
func site(round int) (int, int) {
	step := 2*border + 400
	bx, bz := anchor[0]+(round-1)*step, anchor[1]
	if inSky {
		return bx + step, bz
	}
	best, bestX, bestZ := -1, bx, bz
	for _, c := range [][2]int{{0, 0}, {0, 300}, {0, -300}, {300, 0}, {-300, 0}, {300, 300}} {
		cx, cz := bx+c[0], bz+c[1]
		dry := 0
		for _, d := range [][2]int{{0, 0}, {1, 0}, {-1, 0}, {0, 1}, {0, -1}, {1, 1}, {-1, -1}, {1, -1}, {-1, 1}} {
			if _, wet := ground(cx+d[0]*spread, cz+d[1]*spread); !wet {
				dry++
			}
		}
		if dry > best {
			best, bestX, bestZ = dry, cx, cz
		}
		if dry == 9 {
			break
		}
	}
	return bestX, bestZ
}

// ------------------------------------------------------------------------------------- salle d'attente

// around rend le point à r blocs du centre de la salle d'attente, dans la direction du royaume k.
func around(k int, r float64) (int, int) {
	a := float64(k-1) / float64(maxKingdoms) * 2 * math.Pi
	return anchor[0] + int(math.Round(math.Cos(a)*r)), anchor[1] + int(math.Round(math.Sin(a)*r))
}

// lobby bâtit la salle d'attente au-dessus du point de départ : un pavillon de shoji, un tapis par royaume.
func lobby(g *minijeu.Game) (float64, float64, float64) {
	if list := server.Players(); len(list) > 0 {
		if x, _, z, ok := list[0].Pos(); ok {
			anchor = [2]int{server.Floor(x), server.Floor(z)}
		}
	}
	ax, az := anchor[0], anchor[1]
	y, _ := ground(ax, az)
	y = min(y+45, 200)
	floorY = y
	// La coque de shoji, vidée ; un plancher de planches sur la pierre.
	server.Fill(ax-11, y-2, az-11, ax+11, y+6, az+11, "paroi_shoji")
	server.Fill(ax-10, y, az-10, ax+10, y+5, az+10, "air")
	server.Fill(ax-11, y-2, az-11, ax+11, y-2, az+11, "pierre_de_muraille")
	server.Fill(ax-11, y-1, az-11, ax+11, y-1, az+11, "planches_de_hinoki")
	server.Fill(ax-2, y-1, az-2, ax+2, y-1, az+2, "tatami")
	// Les piliers de laque aux coins, et des lanternes.
	for _, c := range [][2]int{{-10, -10}, {10, 10}, {-10, 10}, {10, -10}} {
		server.Fill(ax+c[0], y, az+c[1], ax+c[0], y+5, az+c[1], "bois_laque_vermillon")
		server.SetBlock(ax+c[0]-sign(c[0]), y, az+c[1]-sign(c[1]), "lanterne_andon")
	}
	// Un tapis par royaume, et sa colonne de fourrure plus loin.
	for k := 1; k <= maxKingdoms; k++ {
		wool := "fourrure_" + kingdoms[k-1].color
		px, pz := around(k, 6)
		server.Fill(px-1, y-1, pz-1, px+1, y-1, pz+1, wool)
		wx, wz := around(k, 9)
		server.Fill(wx, y, wz, wx, y+3, wz, wool)
		server.SetBlock(wx, y+4, wz, "lanterne_andon")
	}
	return float64(ax) + 0.5, float64(y), float64(az) + 0.5
}

// waiting, chaque seconde de l'attente : qui se tient sur un tapis choisit ce royaume.
func waiting(g *minijeu.Game) {
	for _, p := range server.Players() {
		x, y, z, ok := p.Pos()
		if !ok || math.Abs(y-float64(floorY)) > 2 {
			continue
		}
		for k := 1; k <= maxKingdoms; k++ {
			px, pz := around(k, 6)
			if iabs(server.Floor(x)-px) <= 1 && iabs(server.Floor(z)-pz) <= 1 && want[p.Name] != k {
				want[p.Name] = k
				p.Info("Vous rejoindrez le royaume " + kingdoms[k-1].name + ".")
			}
		}
	}
	board()
}

// assign répartit les joueurs : les royaumes les plus demandés d'abord, chacun son choix tant que les équipes
// restent égales, à un joueur près.
func assign(g *minijeu.Game, list []server.Player) []int {
	n := len(list)
	k := max(1, min(maxKingdoms, n))
	votes := make([]int, maxKingdoms+1)
	for _, p := range list {
		if w := want[p.Name]; w >= 1 && w <= maxKingdoms {
			votes[w]++
		}
	}
	order := make([]int, 0, maxKingdoms)
	for t := 1; t <= maxKingdoms; t++ {
		order = append(order, t)
	}
	sort.SliceStable(order, func(i, j int) bool { return votes[order[i]] > votes[order[j]] })
	used = append([]int(nil), order[:k]...)
	sort.Ints(used)
	in := map[int]bool{}
	for _, t := range used {
		in[t] = true
	}
	most := (n + k - 1) / k
	count := map[int]int{}
	out := make([]int, n)
	for i, p := range list {
		if w := want[p.Name]; in[w] && count[w] < most {
			out[i] = w
			count[w]++
		}
	}
	for i := range list {
		if out[i] != 0 {
			continue
		}
		best := used[0]
		for _, t := range used {
			if count[t] < count[best] {
				best = t
			}
		}
		out[i] = best
		count[best]++
	}
	// Aucun royaume de la partie ne reste vide : on y envoie quelqu'un du plus nombreux.
	for _, t := range used {
		if count[t] > 0 {
			continue
		}
		big := used[0]
		for _, u := range used {
			if count[u] > count[big] {
				big = u
			}
		}
		for i := n - 1; i >= 0; i-- {
			if out[i] == big {
				out[i], count[big], count[t] = t, count[big]-1, count[t]+1
				break
			}
		}
	}
	return out
}

// late : un nouveau venu en pleine partie rejoint le royaume le moins peuplé dont le cœur bat.
func late(g *minijeu.Game, p server.Player) int {
	if g.TeamOf(p.Name) != 0 {
		return 0
	}
	best := 0
	for _, t := range used {
		if hp[t] > 0 && (best == 0 || g.Mates(t) < g.Mates(best)) {
			best = t
		}
	}
	return best
}

// --------------------------------------------------------------------------------------------- la carte

// build bâtit la carte de la partie : une base par royaume, le trésor du centre, la bordure.
func build(g *minijeu.Game) {
	hp, base, front, alarm = map[int]int{}, map[int][3]int{}, map[int][2]int{}, map[int]int{}
	seed = uint32(g.Round*7919 + anchor[0]*31 + anchor[1])
	switch mapChoice {
	case "archipel":
		inSky = true
	case "hasard":
		inSky = roll(2) == 1
	default:
		inSky = false
	}
	cx, cz := site(g.Round)
	g.OX, g.OZ = cx, cz
	if inSky {
		g.OY = sky
	} else {
		g.OY, _ = ground(cx, cz)
	}
	for i, t := range used {
		a := float64(i)/float64(len(used))*2*math.Pi + math.Pi/4
		bx := cx + int(math.Round(math.Cos(a)*float64(spread)))
		bz := cz + int(math.Round(math.Sin(a)*float64(spread)))
		if inSky {
			island(bx, bz, radius*3/2+3, 10, 1)
			buildBase(t, bx, bz, sky)
			// Un îlot de ressources entre ce royaume et le suivant.
			b := a + math.Pi/float64(len(used))
			island(cx+int(math.Round(math.Cos(b)*float64(spread)*0.75)), cz+int(math.Round(math.Sin(b)*float64(spread)*0.75)), 6, 7, 3)
		} else {
			buildBase(t, bx, bz, flatten(bx, bz))
		}
	}
	treasure(cx, cz)
	fence(cx, cz)
	name := "Royaumes"
	if inSky {
		name = "Archipel celeste"
	}
	server.Say("Carte : " + name + ", " + itoa(2*border+1) + " blocs de cote autour de " + itoa(cx) + ", " + itoa(cz) + ".")
}

// flatten aplanit le terrain d'une base sur le relief ; rend la hauteur de son sol.
func flatten(bx, bz int) int {
	R := radius
	// Le sol : la hauteur médiane du terrain sous la base, au sec.
	var hs []int
	for dx := -R; dx <= R; dx += R {
		for dz := -R; dz <= R; dz += R {
			h, _ := ground(bx+dx, bz+dz)
			hs = append(hs, h)
		}
	}
	sort.Ints(hs)
	by := dry(bx, bz, R, min(max(hs[len(hs)/2], 20), 180))
	server.Fill(bx-R, by+1, bz-R, bx+R, by+28, bz+R, "air")
	server.Fill(bx-R, by-2, bz-R, bx+R, by-1, bz+R, "terre")
	server.Fill(bx-R, by, bz-R, bx+R, by, bz+R, "herbe")
	// La mine du royaume, sous sa base : de la pierre et des filons.
	server.Fill(bx-R, by-12, bz-R, bx+R, by-3, bz+R, "pierre")
	veins(bx, by-12, bz, R, by-3, 1)
	return by
}

// veins sème des filons dans la pierre, de y0 à y1, sur un carré de demi-côté r : rich multiplie leur nombre.
func veins(cx, y0, cz, r, y1, rich int) {
	for _, o := range []struct {
		block string
		n     int
	}{{"minerai_de_charbon", 16}, {"minerai_de_fer", 12}, {"minerai_d_or", 4}, {"minerai_de_diamant", 2}} {
		for i := 0; i < o.n*rich; i++ {
			x, z, y := cx-r+roll(2*r+1), cz-r+roll(2*r+1), y0+roll(y1-y0+1)
			if server.BlockAt(x, y, z) == "pierre" {
				server.SetBlock(x, y, z, o.block)
			}
		}
	}
}

// island bâtit une île ronde dans le ciel autour de x, z : de l'herbe, de la terre, puis de la pierre à filons
// qui s'effile sur deep couches ; quelques arbres au bord. rich multiplie les filons.
func island(x, z, r, deep, rich int) {
	for d := 0; d < deep; d++ {
		rr := r
		if d > 2 {
			rr = r - (d-2)*r/deep - (d - 2)
		}
		if rr < 1 {
			break
		}
		block := "pierre"
		switch {
		case d == 0:
			block = "herbe"
		case d <= 2:
			block = "terre"
		}
		for dz := -rr; dz <= rr; dz++ {
			w := int(math.Sqrt(float64(rr*rr - dz*dz)))
			server.Fill(x-w, sky-d, z+dz, x+w, sky-d, z+dz, block)
		}
	}
	veins(x, sky-deep+1, z, r*2/3, sky-3, rich)
	// Des arbres au bord, hors de la base.
	for i := 0; i < r/5+1; i++ {
		a := float64(roll(360)) * math.Pi / 180
		tx, tz := x+int(math.Cos(a)*float64(r-3)), z+int(math.Sin(a)*float64(r-3))
		if server.BlockAt(tx, sky, tz) != "herbe" {
			continue
		}
		server.Fill(tx-2, sky+4, tz-2, tx+2, sky+5, tz+2, "feuillage_de_sakura")
		server.Fill(tx-1, sky+6, tz-1, tx+1, sky+6, tz+1, "feuillage_de_sakura")
		server.Fill(tx, sky+1, tz, tx, sky+5, tz, "tronc_de_sakura")
	}
}

// buildBase bâtit la base du royaume t autour de bx, bz, sur un sol à la hauteur by.
func buildBase(t, bx, bz, by int) {
	R := radius
	wool := "fourrure_" + kingdoms[t-1].color
	// La bordure de la base, à sa couleur, et un poteau à chaque coin.
	server.Fill(bx-R, by, bz-R, bx+R, by, bz-R, wool)
	server.Fill(bx-R, by, bz+R, bx+R, by, bz+R, wool)
	server.Fill(bx-R, by, bz-R, bx-R, by, bz+R, wool)
	server.Fill(bx+R, by, bz-R, bx+R, by, bz+R, wool)
	for _, c := range [][2]int{{-R, -R}, {R, R}, {-R, R}, {R, -R}} {
		server.Fill(bx+c[0], by+1, bz+c[1], bx+c[0], by+3, bz+c[1], wool)
		server.SetBlock(bx+c[0], by+4, bz+c[1], "lanterne_andon")
	}
	// Le côté qui regarde le centre de la carte, et sa perpendiculaire.
	fx, fz := 0, 0
	if dx, dz := game.OX-bx, game.OZ-bz; iabs(dx) >= iabs(dz) {
		fx = sign(dx)
	} else {
		fz = sign(dz)
	}
	if fx == 0 && fz == 0 {
		fx = 1
	}
	sx, sz := fz, fx
	// Le cœur sur son parvis de pierre.
	server.Fill(bx-2, by, bz-2, bx+2, by, bz+2, "pierre_de_muraille")
	server.Fill(bx-2, by+1, bz-2, bx+2, by+6, bz+2, "air")
	server.SetBlock(bx, by+1, bz, core)
	// Le torii devant le cœur, tourné vers le centre.
	tx, tz := bx+fx*5, bz+fz*5
	for _, s := range []int{-2, 2} {
		server.Fill(tx+sx*s, by+1, tz+sz*s, tx+sx*s, by+4, tz+sz*s, "bois_laque_vermillon")
	}
	server.Fill(tx-sx*3, by+5, tz-sz*3, tx+sx*3, by+5, tz+sz*3, "bois_laque_vermillon")
	server.Fill(tx-sx*2, by+4, tz-sz*2, tx+sx*2, by+4, tz+sz*2, "bois_laque_vermillon")
	server.Fill(tx-sx, by+4, tz-sz, tx+sx, by+4, tz+sz, "air")
	// Derrière le cœur : le coffre garni, l'établi, le fourneau.
	kx, kz := bx-fx*4, bz-fz*4
	server.SetBlock(kx+sx, by+1, kz+sz, "etabli")
	server.SetBlock(kx-sx, by+1, kz-sz, "fourneau_kamado")
	for _, it := range []struct {
		item string
		n    int
	}{{"planches_de_hinoki", 32}, {"onigiri", 16}, {"pomme", 6}, {"lanterne_de_papier", 16}, {"echelle_de_corde", 8}, {"pelle_en_fer", 1}} {
		server.Chest(kx, by+1, kz, it.item, it.n)
	}
	hp[t], base[t], front[t] = heart, [3]int{bx, by, bz}, [2]int{fx, fz}
}

// treasure bâtit le sanctuaire du centre, et enfouit dessous le trésor de la carte.
func treasure(cx, cz int) {
	gy := sky
	if inSky {
		island(cx, cz, 12, 12, 3)
	} else {
		gy, _ = ground(cx, cz)
		gy = dry(cx, cz, 3, gy)
		server.Fill(cx-3, gy+1, cz-3, cx+3, gy+8, cz+3, "air")
		server.Fill(cx-3, gy-8, cz-3, cx+3, gy-1, cz+3, "pierre")
	}
	server.Fill(cx-3, gy, cz-3, cx+3, gy, cz+3, "pierre_de_muraille")
	for _, c := range [][2]int{{-3, -3}, {3, 3}, {-3, 3}, {3, -3}} {
		server.SetBlock(cx+c[0], gy+1, cz+c[1], "lanterne_andon")
	}
	server.Fill(cx, gy+1, cz, cx, gy+3, cz, "bois_laque_vermillon")
	server.SetBlock(cx, gy+4, cz, "lanterne_de_papier")
	for _, it := range []struct {
		item string
		n    int
	}{{"katana_en_diamant", 1}, {"cuirasse_do_de_fer", 1}, {"casque_kabuto_de_fer", 1}, {apple, 3}, {"arc_yumi", 1}, {"fleche", 24}, {"feux_d_artifice", 4}, {"diamant", 3}} {
		server.Chest(cx, gy-6, cz, it.item, it.n)
	}
}

// home rend où naît un joueur du royaume t : entre son cœur et son torii.
func home(t int) (float64, float64, float64) {
	b, f := base[t], front[t]
	return float64(b[0]+f[0]*3) + 0.5, float64(b[1]) + 1.1, float64(b[2]+f[1]*3) + 0.5
}

// fence marque le bord de la carte, sur le relief : une lanterne andon sur un poteau tous les huit blocs.
func fence(cx, cz int) {
	if inSky {
		return
	}
	for d := -border; d <= border; d += 8 {
		for _, c := range [][2]int{{cx + d, cz - border}, {cx + d, cz + border}, {cx - border, cz + d}, {cx + border, cz + d}} {
			y, _ := ground(c[0], c[1])
			server.SetBlock(c[0], y+1, c[1], "pierre_de_muraille")
			server.SetBlock(c[0], y+2, c[1], "lanterne_andon")
		}
	}
}

// owner rend le royaume dont la base couvre cette colonne, ou 0.
func owner(x, z int) int {
	for t, b := range base {
		if iabs(x-b[0]) <= radius && iabs(z-b[2]) <= radius {
			return t
		}
	}
	return 0
}

// ------------------------------------------------------------------------------------------ les règles

// Hors de sa base, on ne pose que ce qui sert à grimper, à éclairer, ou à faire sauter (les explosifs, une fois
// les assauts ouverts). L'eau du seau, le jeu la verse sans demander au mode : elle passe partout.
func outsideOK(block string) bool {
	return strings.HasPrefix(block, "echelle") || strings.HasPrefix(block, "lanterne") || block == "feux_d_artifice" && game.Clock >= assault
}

func onPlace(p server.Player, x, y, z int, block string) bool {
	if game.Phase != "jeu" || !game.Alive(p) {
		return game.Phase != "attente" || p.IsOp()
	}
	t := owner(x, z)
	switch {
	case t == game.Team(p):
		return true
	case block == "feux_d_artifice" && game.Clock < assault:
		p.Info("Hors de votre base, les feux d'artifice attendent les assauts.")
		return false
	case t != 0:
		if game.Clock >= assault && outsideOK(block) {
			return true
		}
		if game.Clock < assault {
			p.Info("Les assauts ne sont pas encore ouverts : on ne touche pas a cette base.")
		} else {
			p.Info("Dans une base ennemie, on ne pose qu'echelles, lanternes et feux d'artifice.")
		}
		return false
	case freeBuild || inSky || outsideOK(block):
		// Sur l'archipel, il faut bien bâtir des ponts.
		return true
	}
	p.Info("On ne batit que dans la base de son royaume.")
	return false
}

// Le cœur d'un royaume ne se casse pas d'un coup : chaque coup porté lui retire un point de vie. Les bases ennemies
// ne se touchent pas avant les assauts.
func onBreak(p server.Player, x, y, z int, block string) bool {
	if game.Phase == "attente" {
		return p.IsOp()
	}
	if game.Phase != "jeu" || !game.Alive(p) {
		return block != core
	}
	t := owner(x, z)
	if block != core {
		if t != 0 && t != game.Team(p) && game.Clock < assault {
			p.Info("Les assauts ne sont pas encore ouverts : on ne touche pas a cette base.")
			return false
		}
		return true
	}
	b := base[t]
	if t == 0 || b[0] != x || b[1]+1 != y || b[2] != z || hp[t] <= 0 {
		return false
	}
	if game.Team(p) == t {
		p.Info("C'est le coeur de votre royaume !")
		return false
	}
	if game.Clock < assault {
		p.Info("Les assauts ne sont pas encore ouverts.")
		return false
	}
	return strike(t, p.Name)
}

// strike porte un coup au cœur du royaume t ; rend vrai s'il tombe.
func strike(t int, by string) bool {
	b := base[t]
	hp[t]--
	server.SoundAt("explosion", float64(b[0]), float64(b[1]+1), float64(b[2]), 0.7)
	if hp[t] > 0 {
		if game.Clock-alarm[t] >= 5 || hp[t] <= 3 {
			alarm[t] = game.Clock
			server.Say("Le coeur du royaume " + kingdoms[t-1].name + " est attaque ! (" + itoa(hp[t]) + " / " + itoa(heart) + ")")
			for _, name := range game.Members(t) {
				if p, ok := server.Find(name); ok {
					p.Info("Votre coeur est attaque ! Il lui reste " + itoa(hp[t]) + " / " + itoa(heart) + ".")
				}
			}
		}
		return false
	}
	server.Announce("Le coeur du royaume " + kingdoms[t-1].name + " est detruit par " + by + " !")
	fall(t)
	return true
}

// fall : le cœur du royaume t est tombé ; ses joueurs n'ont plus qu'une vie, ceux qui sont partis sont éliminés.
func fall(t int) {
	hp[t] = 0
	server.Say("Le royaume " + kingdoms[t-1].name + " est tombe : ses joueurs n'ont plus qu'une vie.")
	for _, name := range game.Members(t) {
		if _, ok := server.Find(name); !ok {
			game.Drop(name, " (parti, son coeur est tombe)")
		}
	}
	game.Check()
}

func second(g *minijeu.Game, now int) {
	if now == peace && peace > 0 {
		server.SetRule("pvp", true)
		server.Announce("Le combat entre royaumes est ouvert !")
	}
	if now == worlds && worlds > 0 {
		server.Announce("Le Yomi et Takamagahara sont ouverts !")
	}
	if now == assault && assault > 0 {
		server.Announce("Les assauts sont ouverts : allez detruire les coeurs !")
	}
	if now == sudden && sudden > 0 {
		server.Announce("Match a mort : tous les coeurs tombent !")
		for _, t := range used {
			if hp[t] > 0 {
				b := base[t]
				server.SetBlock(b[0], b[1]+1, b[2], "air")
				fall(t)
			}
		}
	}
	for _, e := range []struct {
		at   int
		what string
	}{{peace, "le combat"}, {worlds, "les autres mondes"}, {assault, "les assauts"}, {sudden, "le match a mort"}} {
		if e.at > 0 && e.at-now == 60 {
			server.Say("Dans une minute : " + e.what + ".")
		}
	}
	if limit > 0 && limit-now == 300 {
		server.Say("Plus que cinq minutes de partie.")
	}
	// Un cœur emporté par une explosion revient à sa place, et compte un coup si les assauts sont ouverts.
	for _, t := range used {
		b := base[t]
		if hp[t] <= 0 || server.BlockAt(b[0], b[1]+1, b[2]) == core {
			continue
		}
		if now >= assault && strike(t, "une explosion") {
			continue
		}
		server.SetBlock(b[0], b[1]+1, b[2], core)
	}
	for _, p := range g.Players() {
		x, y, z, ok := p.Pos()
		if !ok {
			continue
		}
		// Les autres mondes attendent leur heure.
		if now < worlds && p.World() != "surface" {
			hx, hy, hz := home(g.Team(p))
			p.TravelTo("surface", hx, hy, hz)
			p.Info("Le Yomi et Takamagahara ouvrent dans " + clock(worlds-now) + ".")
			continue
		}
		if p.World() != "surface" {
			continue
		}
		// Sous l'archipel, le vide.
		if inSky && y < sky-60 {
			p.Damage(1000)
			continue
		}
		// Le bord de la carte : on revient en deçà.
		dx, dz := server.Floor(x)-g.OX, server.Floor(z)-g.OZ
		if iabs(dx) > border || iabs(dz) > border {
			nx, nz := g.OX+max(-border+2, min(border-2, dx)), g.OZ+max(-border+2, min(border-2, dz))
			ny := sky
			if !inSky {
				ny, _ = ground(nx, nz)
			}
			p.Teleport(float64(nx)+0.5, math.Max(y, float64(ny)+1.1), float64(nz)+0.5)
			p.Info("Vous etes au bord de la carte.")
		}
	}
	board()
}

// timeout : au temps, le royaume encore debout dont le cœur a le plus de vie l'emporte (à égalité, celui qui a le
// plus de joueurs en jeu).
func timeout(g *minijeu.Game) {
	best, tie := 0, false
	for _, t := range used {
		if g.Mates(t) == 0 {
			continue
		}
		switch {
		case best == 0 || hp[t] > hp[best] || hp[t] == hp[best] && g.Mates(t) > g.Mates(best):
			best, tie = t, false
		case hp[t] == hp[best] && g.Mates(t) == g.Mates(best):
			tie = true
		}
	}
	if best == 0 || tie {
		g.Win("Fallen Kingdoms : temps ecoule, egalite entre les royaumes !")
		return
	}
	g.Win("Temps ecoule : le royaume " + kingdoms[best-1].name + " remporte la partie de Fallen Kingdoms !")
}

func status(g *minijeu.Game, p server.Player) string {
	mine := ""
	if t := g.Team(p); t != 0 {
		mine = "royaume " + kingdoms[t-1].name + " - "
	}
	return mine + phase(g)
}

// phase dit où en est la partie : ce qui vient, et dans combien de temps.
func phase(g *minijeu.Game) string {
	switch {
	case g.Clock < peace:
		return "paix " + mmss(peace-g.Clock)
	case g.Clock < assault:
		return "combat ouvert - assauts dans " + mmss(assault-g.Clock)
	case sudden > 0 && g.Clock < sudden:
		return "assauts ouverts - match a mort dans " + mmss(sudden-g.Clock)
	case limit > 0:
		return "match a mort - fin dans " + mmss(limit-g.Clock)
	}
	return "assauts ouverts"
}

// board envoie à chacun le tableau des royaumes : une ligne d'en-tête, puis une ligne par royaume
// « nom|r,g,b|vie|vie max|joueurs|à soi|x|z ».
func board() {
	head := "Salle d'attente - marchez sur la couleur de votre royaume"
	switch game.Phase {
	case "jeu":
		head = phase(game)
	case "fin":
		head = "Partie terminee"
	}
	var shown []int
	if game.Phase == "attente" {
		for k := 1; k <= maxKingdoms; k++ {
			shown = append(shown, k)
		}
	} else {
		shown = used
	}
	for _, p := range server.Players() {
		lines := []string{head}
		for _, t := range shown {
			k := kingdoms[t-1]
			n, life, most, where := 0, "", "", "|"
			if game.Phase == "attente" {
				for _, q := range server.Players() {
					if want[q.Name] == t {
						n++
					}
				}
			} else {
				b := base[t]
				n, life, most, where = game.Mates(t), itoa(hp[t]), itoa(heart), itoa(b[0])+"|"+itoa(b[2])
			}
			me := ""
			if game.Phase == "attente" && want[p.Name] == t || game.Phase != "attente" && game.Team(p) == t {
				me = "1"
			}
			lines = append(lines, k.name+"|"+k.hue+"|"+life+"|"+most+"|"+itoa(n)+"|"+me+"|"+where)
		}
		p.Send("royaumes", strings.Join(lines, "\n"))
	}
}

// ------------------------------------------------------------------------------------------------ l'écran

func ecran() {
	text := ""
	var rows []string
	client.OnMessage(func(name, data string) {
		switch name {
		case "etat":
			text = data
		case "royaumes":
			rows = strings.Split(data, "\n")
		}
	})
	client.OnHUD(func() {
		w, _ := client.Screen()
		if text != "" {
			tw := client.TextWidth(text)
			client.Rect((w-tw)/2-5, 4, tw+10, 13, client.RGBA(0, 0, 0, 0.55))
			client.Text((w-tw)/2, 7, text, client.RGBA(1, 0.86, 0.36, 1))
		}
		if len(rows) < 2 {
			return
		}
		// Le tableau des royaumes, à droite : la couleur, la vie du cœur, les joueurs, la distance à la base.
		pw := math.Max(190, client.TextWidth(rows[0])+12)
		x, y := w-pw-6, 40.0
		client.Rect(x, y, pw, 18+float64(len(rows)-1)*20, client.RGBA(0, 0, 0, 0.5))
		client.Text(x+6, y+5, rows[0], client.RGBA(1, 0.86, 0.36, 1))
		px, _, pz := client.Pos()
		for i, r := range rows[1:] {
			f := strings.Split(r, "|")
			if len(f) < 8 {
				continue
			}
			c := hue(f[1])
			ry := y + 18 + float64(i)*20
			if f[5] == "1" {
				client.Rect(x+2, ry-2, pw-4, 19, c.Alpha(0.18))
			}
			client.Rect(x+6, ry+2, 8, 8, c)
			client.Text(x+18, ry+1, f[0], c)
			right := f[4] + " j"
			if bx, err := strconv.Atoi(f[6]); err == nil {
				bz, _ := strconv.Atoi(f[7])
				right = strconv.Itoa(int(math.Hypot(float64(bx)-px, float64(bz)-pz))) + " m  " + right
			}
			client.Text(x+pw-6-client.TextWidth(right), ry+1, right, client.RGBA(0.9, 0.9, 0.9, 1))
			if life, err := strconv.Atoi(f[2]); err == nil {
				most, _ := strconv.Atoi(f[3])
				bw := 50.0
				client.Rect(x+70, ry+3, bw, 6, client.RGBA(0.2, 0.2, 0.2, 0.9))
				if most > 0 && life > 0 {
					client.Rect(x+70, ry+3, bw*float64(life)/float64(most), 6, client.RGBA(0.9, 0.2, 0.3, 1))
				} else {
					client.Text(x+72, ry+1, "tombe", client.RGBA(0.75, 0.75, 0.75, 1))
				}
			}
		}
	})
}

// hue lit « r,g,b ».
func hue(s string) client.Color {
	f := strings.Split(s, ",")
	if len(f) != 3 {
		return client.RGBA(1, 1, 1, 1)
	}
	r, _ := strconv.ParseFloat(f[0], 64)
	g, _ := strconv.ParseFloat(f[1], 64)
	b, _ := strconv.ParseFloat(f[2], 64)
	return client.RGBA(r, g, b, 1)
}
