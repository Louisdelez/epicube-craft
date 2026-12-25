// Package minijeu est la base commune des mini-jeux (les modes de jeu : PitchOut, Sky Wars, Bed Wars...). Elle
// tient l'attente des joueurs, le compte à rebours, les équipes, qui est encore en jeu, l'état affiché à l'écran,
// la commande /<id> demarrer et la victoire ; le jeu n'écrit que ce qui lui est propre.
//
//	server.Start(func() {
//		minijeu.New(minijeu.Def{ID: "pitchout", Name: "PitchOut", Void: 14,
//			Build: func(g *minijeu.Game) { server.Fill(g.OX-9, g.OY, g.OZ-9, g.OX+9, g.OY, g.OZ+9, "pierre") },
//			Spawn: func(g *minijeu.Game, p server.Player, i, team int) { p.Teleport(float64(g.OX)+0.5, float64(g.OY)+1.2, float64(g.OZ)+0.5) },
//		})
//	})
package minijeu

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

type Player = server.Player

func itoa(n int) string { return strconv.Itoa(n) }

// Def décrit un mini-jeu. Tout est facultatif sauf ID et Name.
type Def struct {
	ID, Name  string
	Min       int      // joueurs qu'il faut pour lancer (2)
	Countdown int      // secondes du compte à rebours (15)
	Height    int      // altitude de l'arène, g.OY (250)
	Teams     []string // les équipes ; sans équipes, chacun pour soi
	Places    int      // joueurs en jeu au plus ; les autres regardent (64)
	Mode      string   // mode donné aux joueurs en jeu ("aventure")
	NoPvP     bool     // pas de combat entre joueurs
	// FriendlyFire : les coéquipiers peuvent se frapper.
	FriendlyFire bool
	Endless      bool // pas de victoire au dernier debout
	Void         int  // tomber de tant de blocs sous l'arène tue (0 : pas de vide)
	Limit        int  // durée de la partie en secondes (0 : sans fin)

	Build   func(g *Game)                               // bâtit la carte autour de g.OX, g.OY, g.OZ
	Spawn   func(g *Game, p Player, i, team int)        // place le joueur numéro i (de 1) au départ ; team de 1, ou 0
	Start   func(g *Game)                               // une fois tout le monde en place
	Tick    func(g *Game)                               // à chaque tick de la partie
	Second  func(g *Game, clock int)                    // chaque seconde de la partie
	Death   func(g *Game, p Player, killer string) bool // rend vrai si le joueur reste en jeu (il reviendra)
	Respawn func(g *Game, p Player)                     // retour en jeu d'un joueur resté en lice
	Status  func(g *Game, p Player) string              // ce qu'affiche l'écran de ce joueur
	Timeout func(g *Game)                               // fin de partie au temps (Limit)

	// La salle d'attente, facultative. Lobby la bâtit (une fois, à l'arrivée du premier joueur) et rend où y
	// placer les joueurs ; on y attend sans rien porter, sans faim ni blessure. Waiting tourne chaque seconde de
	// l'attente (choix d'une équipe, affichage).
	Lobby   func(g *Game) (x, y, z float64)
	Waiting func(g *Game)
	// Assign rend l'équipe (de 1) de chaque joueur de la liste, au départ ; sans lui, les joueurs sont répartis
	// tour à tour.
	Assign func(g *Game, list []Player) []int
	// Keep : un joueur qui part en pleine partie reste en lice si elle rend vrai ; il reprend sa place en revenant.
	Keep func(g *Game, p Player) bool
	// Late : un nouveau venu en pleine partie y entre dans l'équipe qu'elle rend (de 1 ; 0 : il regarde).
	Late func(g *Game, p Player) int
	// Again : secondes après la fin avant de revenir en salle d'attente pour une nouvelle partie (0 : jamais).
	Again int
}

// Game est une partie en cours.
type Game struct {
	Def   *Def
	Phase string // "attente", "jeu" ou "fin"
	// Clock : secondes de jeu ; Ticks : ticks depuis le lancement du serveur ; Wait : secondes avant le départ.
	Clock, Ticks, Wait int
	OX, OY, OZ         int // le centre de l'arène
	Count              int // joueurs encore en jeu
	Started, Total     int // joueurs au départ
	Kills              map[string]int
	Data               map[string]any // ce que le jeu veut retenir

	Round int // numéro de la partie depuis le lancement du serveur (de 1)
	// LX, LY, LZ : où l'on attend, dans la salle d'attente (Lobby).
	LX, LY, LZ float64

	alive  map[string]bool
	teamOf map[string]int
	seed   int64
	lobby  bool // la salle d'attente est bâtie
	ended  int  // Ticks à la fin de la partie
}

// New installe un mini-jeu : à appeler dans server.Start.
func New(def Def) *Game {
	if def.Min <= 0 {
		def.Min = 2
	}
	if def.Countdown <= 0 {
		def.Countdown = 15
	}
	if def.Height == 0 {
		def.Height = 250
	}
	if def.Places <= 0 {
		def.Places = 64
	}
	if def.Mode == "" {
		def.Mode = "aventure"
	}
	g := &Game{Def: &def, Phase: "attente", Wait: def.Countdown, OY: def.Height, Kills: map[string]int{}, Data: map[string]any{}, alive: map[string]bool{}, teamOf: map[string]int{}, seed: 7}
	g.install()
	return g
}

// Alive : le joueur est encore en jeu.
func (g *Game) Alive(p Player) bool { return g.alive[p.Name] }

// Team rend l'équipe du joueur (de 1), ou 0.
func (g *Game) Team(p Player) int { return g.teamOf[p.Name] }

// TeamOf rend l'équipe d'un joueur par son pseudo.
func (g *Game) TeamOf(name string) int { return g.teamOf[name] }

// TeamName rend le nom de l'équipe n.
func (g *Game) TeamName(n int) string {
	if n >= 1 && n <= len(g.Def.Teams) {
		return g.Def.Teams[n-1]
	}
	return ""
}

// Players rend les joueurs encore en jeu.
func (g *Game) Players() []Player {
	var out []Player
	for _, p := range server.Players() {
		if g.alive[p.Name] {
			out = append(out, p)
		}
	}
	return out
}

// Mates rend le nombre de joueurs encore en jeu de l'équipe n.
func (g *Game) Mates(n int) int {
	c := 0
	for name, t := range g.teamOf {
		if t == n && g.alive[name] {
			c++
		}
	}
	return c
}

// Ring rend la place numéro i (de 1) sur un cercle de rayon r autour du centre : x, z.
func (g *Game) Ring(i int, r float64) (int, int) {
	a := float64(i-1) / float64(max(1, g.Total)) * 2 * math.Pi
	return g.OX + int(math.Floor(math.Cos(a)*r+0.5)), g.OZ + int(math.Floor(math.Sin(a)*r+0.5))
}

// Roll rend un tirage de 1 à n, reproductible.
func (g *Game) Roll(n int) int {
	g.seed = (g.seed*1103515245 + 12345 + int64(g.Ticks)) % 2147483648
	return int(g.seed%int64(max(n, 1))) + 1
}

// Win termine la partie.
func (g *Game) Win(text string) {
	if g.Phase == "fin" {
		return
	}
	g.Phase, g.ended = "fin", g.Ticks
	server.SetRule("pvp", false)
	server.Announce(text)
	server.Say(text)
}

// Check : reste-t-il de quoi jouer ? La dernière équipe, ou le dernier joueur, l'emporte.
func (g *Game) Check() {
	if g.Phase != "jeu" || g.Def.Endless {
		return
	}
	if len(g.Def.Teams) > 0 {
		standing, last := 0, 0
		for n := 1; n <= len(g.Def.Teams); n++ {
			if g.Mates(n) > 0 {
				standing, last = standing+1, n
			}
		}
		if standing <= 1 {
			if last > 0 {
				g.Win("L'equipe " + g.TeamName(last) + " remporte la partie de " + g.Def.Name + " !")
			} else {
				g.Win(g.Def.Name + " : partie terminee.")
			}
		}
	} else if g.Count <= 1 && g.Started > 1 {
		winner := ""
		for name := range g.alive {
			winner = name
		}
		if winner != "" {
			g.Win(winner + " remporte la partie de " + g.Def.Name + " !")
		} else {
			g.Win(g.Def.Name + " : personne n'a gagne.")
		}
	}
}

// Out élimine un joueur ; why complète le message (" par Aki").
func (g *Game) Out(p Player, why string) { g.Drop(p.Name, why) }

// Drop élimine un joueur par son pseudo, qu'il soit là ou parti (Keep).
func (g *Game) Drop(name, why string) {
	if g.Phase != "jeu" || !g.alive[name] {
		return
	}
	delete(g.alive, name)
	g.Count--
	s := ""
	if g.Count > 1 {
		s = "s"
	}
	server.Say(name + " est elimine" + why + ". Il reste " + itoa(g.Count) + " joueur" + s + ".")
	g.Check()
}

// Members rend les pseudos encore en jeu de l'équipe n, présents ou partis.
func (g *Game) Members(n int) []string {
	var out []string
	for name, t := range g.teamOf {
		if t == n && g.alive[name] {
			out = append(out, name)
		}
	}
	return out
}

// Enter place un joueur dans la salle d'attente : rien en main, pleine vie, en aventure.
func (g *Game) Enter(p Player) {
	if g.Def.Lobby == nil {
		p.SetMode("aventure")
		return
	}
	if !g.lobby {
		g.lobby = true
		g.LX, g.LY, g.LZ = g.Def.Lobby(g)
	}
	p.Clear()
	p.SetMode("aventure")
	p.SetHealth(20)
	p.SetHunger(20)
	p.SetHome(g.LX, g.LY, g.LZ)
	p.Teleport(g.LX, g.LY, g.LZ)
}

// late fait entrer un nouveau venu dans la partie en cours, si Late lui trouve une équipe ; rend l'équipe, ou 0.
func (g *Game) late(p Player) int {
	if g.Phase != "jeu" || g.Def.Late == nil || g.Count >= g.Def.Places {
		return 0
	}
	t := g.Def.Late(g, p)
	if t < 1 || t > len(g.Def.Teams) {
		return 0
	}
	g.teamOf[p.Name], g.alive[p.Name] = t, true
	g.Count++
	g.Total++
	p.Clear()
	p.SetMode(g.Def.Mode)
	p.SetHealth(20)
	p.SetHunger(20)
	if g.Def.Spawn != nil {
		g.Def.Spawn(g, p, g.Total, t)
	}
	p.Tell("Vous rejoignez la partie dans l'equipe " + g.TeamName(t) + ".")
	return t
}

// reset ramène tout le monde en salle d'attente pour une nouvelle partie.
func (g *Game) reset() {
	g.Phase, g.Wait, g.Clock = "attente", g.Def.Countdown, 0
	g.alive, g.teamOf, g.Count, g.Started = map[string]bool{}, map[string]int{}, 0, 0
	server.SetRule("pvp", false)
	for _, p := range server.Players() {
		g.Enter(p)
	}
	server.Say("Retour en salle d'attente : la prochaine partie de " + g.Def.Name + " se prepare.")
}

// Begin lance la partie.
func (g *Game) Begin() {
	list := server.Players()
	if len(list) == 0 {
		return
	}
	if x, _, z, ok := list[0].Pos(); ok {
		g.OX, g.OZ = int(math.Floor(x)), int(math.Floor(z))
	}
	g.alive, g.teamOf, g.Count, g.Kills, g.Data = map[string]bool{}, map[string]int{}, 0, map[string]int{}, map[string]any{}
	g.Total = min(len(list), g.Def.Places)
	g.Round++
	var picks []int
	if g.Def.Assign != nil && len(g.Def.Teams) > 0 {
		picks = g.Def.Assign(g, list[:g.Total])
	}
	// Les équipes sont connues avant de bâtir la carte : Build sait lesquelles ont des joueurs.
	for i, p := range list {
		if i < g.Def.Places && len(g.Def.Teams) > 0 {
			team := i%len(g.Def.Teams) + 1
			if i < len(picks) && picks[i] >= 1 && picks[i] <= len(g.Def.Teams) {
				team = picks[i]
			}
			g.teamOf[p.Name] = team
		}
	}
	if g.Def.Build != nil {
		g.Def.Build(g)
	}
	for i, p := range list {
		if i < g.Def.Places {
			team := g.teamOf[p.Name]
			g.teamOf[p.Name], g.alive[p.Name] = team, true
			g.Count++
			p.Clear()
			p.SetMode(g.Def.Mode)
			p.SetHealth(20)
			p.SetHunger(20)
			if g.Def.Spawn != nil {
				g.Def.Spawn(g, p, i+1, team)
			}
			if team > 0 {
				p.Tell("Vous etes dans l'equipe " + g.TeamName(team) + ".")
			}
		} else {
			p.SetMode("spectateur")
		}
	}
	g.Started, g.Phase, g.Clock = g.Count, "jeu", 0
	server.SetRule("pvp", !g.Def.NoPvP)
	server.Announce(g.Def.Name + " : c'est parti !")
	if g.Def.Start != nil {
		g.Def.Start(g)
	}
}

func (g *Game) status(p Player) string {
	d := g.Def
	switch g.Phase {
	case "attente":
		n := len(server.Players())
		if n < d.Min {
			return d.Name + " - en attente de joueurs (" + itoa(n) + "/" + itoa(d.Min) + ")"
		}
		return d.Name + " - depart dans " + itoa(g.Wait) + " s"
	case "jeu":
		if d.Status != nil {
			return d.Name + " - " + d.Status(g, p)
		}
		return d.Name + " - " + itoa(g.Count) + " en jeu"
	}
	return d.Name + " - partie terminee"
}

func (g *Game) install() {
	d := g.Def
	server.SetRule("pvp", false)
	server.SetRule("mobs", false)
	server.OnJoin(func(p Player) {
		if g.Phase == "attente" {
			g.Enter(p)
			p.Tell("Bienvenue dans " + d.Name + " ! La partie commence des que " + itoa(d.Min) + " joueurs sont la.")
		} else if g.Phase == "jeu" && g.alive[p.Name] {
			// Un joueur resté en lice (Keep) reprend sa place, là où il était.
			p.SetMode(d.Mode)
			p.Tell("Vous reprenez votre place dans la partie.")
			server.Say(p.Name + " revient dans la partie.")
		} else if t := g.late(p); t > 0 {
			server.Say(p.Name + " rejoint la partie dans l'equipe " + g.TeamName(t) + ".")
		} else {
			p.SetMode("spectateur")
			p.Teleport(float64(g.OX)+0.5, float64(g.OY)+12, float64(g.OZ)+0.5)
			p.Tell("La partie est en cours : vous la regardez en spectateur.")
		}
	})
	server.OnLeave(func(p Player) {
		if g.Phase == "jeu" && g.alive[p.Name] && d.Keep != nil && d.Keep(g, p) {
			server.Say(p.Name + " s'est deconnecte : il garde sa place s'il revient.")
			return
		}
		g.Out(p, " (parti)")
	})
	// Pas de coup entre coéquipiers (sauf FriendlyFire).
	server.OnHit(func(p Player, victim string) bool {
		if len(d.Teams) > 0 && !d.FriendlyFire && g.teamOf[p.Name] != 0 && g.teamOf[p.Name] == g.teamOf[victim] {
			return false
		}
		return true
	})
	server.OnDeath(func(p Player, killer string) {
		if g.Phase != "jeu" || !g.alive[p.Name] {
			return
		}
		if killer != "" {
			g.Kills[killer]++
		}
		if d.Death != nil && d.Death(g, p, killer) {
			return
		}
		if killer != "" {
			g.Out(p, " par "+killer)
		} else {
			g.Out(p, "")
		}
	})
	server.OnRespawn(func(p Player) {
		if g.Phase == "attente" {
			if d.Lobby != nil {
				g.Enter(p)
			}
			return
		}
		if g.alive[p.Name] && d.Respawn != nil {
			p.SetMode(d.Mode)
			d.Respawn(g, p)
		} else {
			p.SetMode("spectateur")
			p.Teleport(float64(g.OX)+0.5, float64(g.OY)+12, float64(g.OZ)+0.5)
		}
	})
	server.OnTick(func() {
		g.Ticks++
		if g.Phase == "jeu" && d.Tick != nil {
			d.Tick(g)
		}
		if g.Ticks%20 != 0 {
			return
		}
		list := server.Players()
		switch g.Phase {
		case "attente":
			if d.Lobby != nil {
				for _, p := range list {
					p.SetHealth(20)
					p.SetHunger(20)
				}
			}
			if d.Waiting != nil {
				d.Waiting(g)
			}
			if len(list) >= d.Min {
				g.Wait--
				if g.Wait <= 0 {
					g.Begin()
				} else if g.Wait <= 5 || g.Wait%5 == 0 {
					server.Announce("Depart dans " + itoa(g.Wait) + " s")
				}
			} else {
				g.Wait = d.Countdown
			}
		case "jeu":
			g.Clock++
			// Tomber dans le vide, c'est mourir.
			if d.Void > 0 {
				for _, p := range list {
					if _, y, _, ok := p.Pos(); ok && g.alive[p.Name] && y < float64(g.OY-d.Void) {
						p.Damage(1000)
					}
				}
			}
			if d.Second != nil {
				d.Second(g, g.Clock)
			}
			if d.Limit > 0 && g.Clock >= d.Limit && g.Phase == "jeu" {
				if d.Timeout != nil {
					d.Timeout(g)
				} else {
					g.Win(d.Name + " : temps ecoule.")
				}
			}
		case "fin":
			if d.Again > 0 && g.Ticks-g.ended >= d.Again*20 {
				g.reset()
			}
		}
		for _, p := range list {
			p.Send("etat", g.status(p))
		}
	})
	server.Command(d.ID, "Lance la partie sans attendre (avec « demarrer »), ou dit ou elle en est", func(p Player, args string) string {
		if args == "demarrer" && g.Phase == "attente" {
			g.Begin()
			return d.Name + " lance."
		}
		return g.status(p)
	})
}
