// Age Of Empire : des royaumes à défendre comme dans Fallen Kingdoms, mais qui traversent les âges. Tout
// le monde commence à l'âge de pierre ; l'âge du fer puis l'âge du diamant arrivent avec le temps et
// équipent chaque joueur encore en jeu. Tant que son cœur bat, une équipe revient après chaque mort.
package main

import (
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

const core = "ageofempire:coeur"

func serveur() {
	peace := int(server.SettingNum("grace", 120))     // secondes sans combat entre joueurs
	assault := int(server.SettingNum("assauts", 300)) // secondes avant que les cœurs puissent être attaqués
	heart := int(server.SettingNum("coeur", 5))       // coups que tient un cœur
	// Deux à quatre royaumes, au choix de l'hôte.
	kingdoms := server.SettingNum("equipes", 4)
	var teams []string
	for n, name := range []string{"Rouge", "Bleue", "Verte", "Jaune"} {
		if float64(n+1) <= kingdoms {
			teams = append(teams, name)
		}
	}
	server.RegisterBlock(server.Block{ID: "coeur", Name: "Coeur du royaume", Hardness: 2, Light: 12, NoDrop: true})
	// Par équipe : la vie du cœur, la place de la base.
	hp := map[int]int{}
	at := map[int][3]int{}
	// Les âges : la seconde où ils arrivent, leur annonce, et ce qu'ils donnent à chacun.
	ages := []struct {
		at    int
		text  string
		items []string
	}{
		{int(server.SettingNum("age_fer_minutes", 4) * 60), "L'age du fer commence !", []string{"katana_en_fer", "pioche_en_fer", "cuirasse_do_de_fer"}},
		{int(server.SettingNum("age_diamant_minutes", 8) * 60), "L'age du diamant commence !", []string{"katana_en_diamant", "casque_kabuto_de_fer", "cuissards_haidate_de_fer"}},
	}

	kit := func(p server.Player) {
		p.Give("katana_en_pierre", 1)
		p.Give("pioche_en_pierre", 1)
		p.Give("hache_ono_en_pierre", 1)
		p.Give("onigiri", 6)
	}

	game := minijeu.New(minijeu.Def{
		ID: "ageofempire", Name: "Age Of Empire",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        teams,
		Mode:         "survie",
		Build: func(g *minijeu.Game) {
			hp, at = map[int]int{}, map[int][3]int{}
			dirs := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
			for team := 1; team <= min(len(teams), g.Total); team++ {
				// Chaque royaume est bâti sur le sol, à soixante blocs du centre : une esplanade, et son cœur.
				bx, bz := g.OX+dirs[team-1][0]*60, g.OZ+dirs[team-1][1]*60
				by, ok := top(bx, bz)
				if !ok {
					by = 100
				}
				by = dry(bx, bz, 5, by) + 1
				server.Fill(bx-5, by, bz-5, bx+5, by, bz+5, "pierre_de_muraille")
				server.Fill(bx-5, by+1, bz-5, bx+5, by+5, bz+5, "air")
				server.SetBlock(bx, by+1, bz, core)
				for _, o := range [][2]int{{-5, -5}, {5, 5}, {-5, 5}, {5, -5}} {
					server.Fill(bx+o[0], by+1, bz+o[1], bx+o[0], by+3, bz+o[1], "bois_laque_vermillon")
				}
				hp[team], at[team] = heart, [3]int{bx, by, bz}
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			b := at[team]
			p.SetHome(float64(b[0])+2.5, float64(b[1])+2, float64(b[2])+0.5)
			p.Teleport(float64(b[0])+2.5, float64(b[1])+1.2, float64(b[2])+0.5)
			kit(p)
		},
		Start: func(g *minijeu.Game) {
			server.SetRule("pvp", peace <= 0)
			server.SetTime(7)
			server.Say("Batissez et equipez-vous : le combat s'ouvre dans " + strconv.Itoa(peace) + " secondes, les assauts dans " + strconv.Itoa(assault) + ".")
		},
		// Tant que le cœur de son royaume bat, on y revient après chaque mort.
		Death:   func(g *minijeu.Game, p server.Player, killer string) bool { return hp[g.Team(p)] > 0 },
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Second: func(g *minijeu.Game, clock int) {
			if clock == peace {
				server.SetRule("pvp", true)
				server.Announce("Le combat entre royaumes est ouvert !")
			}
			if clock == assault {
				server.Announce("Les assauts sont ouverts : allez detruire les coeurs !")
			}
			for _, age := range ages {
				if clock == age.at {
					server.Announce(age.text)
					for _, p := range g.Players() {
						for _, item := range age.items {
							p.Give(item, 1)
						}
					}
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			var parts []string
			for team := 1; team <= 4; team++ {
				h, ok := hp[team]
				if !ok {
					continue
				}
				state := "tombe"
				if h > 0 {
					state = strconv.Itoa(h) + " coeur"
				}
				parts = append(parts, g.TeamName(team)+" "+state)
			}
			soon := ""
			if g.Clock < peace {
				soon = " - combat dans " + strconv.Itoa(peace-g.Clock) + " s"
			} else if g.Clock < assault {
				soon = " - assauts dans " + strconv.Itoa(assault-g.Clock) + " s"
			}
			return strings.Join(parts, " | ") + soon
		},
	})
	// La partie se joue sur le sol : l'arène est à l'altitude zéro (la base des mini-jeux prend zéro pour « par
	// défaut » dans Def.Height).
	game.OY = 0

	// Les créatures, si l'hôte les veut (le mini-jeu les coupe d'office).
	if server.SettingBool("mobs", false) {
		server.SetRule("mobs", true)
	}

	// Le cœur d'un royaume ne se casse pas d'un coup : chaque coup porté lui retire un point de vie.
	server.OnBreak(func(p server.Player, x, y, z int, block string) bool {
		g := game
		if block != core {
			return true
		}
		if g.Phase != "jeu" {
			return false
		}
		whose := 0
		for team, b := range at {
			if b[0] == x && b[2] == z {
				whose = team
			}
		}
		if whose == 0 || g.Team(p) == whose {
			p.Info("C'est le coeur de votre royaume !")
			return false
		}
		if g.Clock < assault {
			p.Info("Les assauts ne sont pas encore ouverts.")
			return false
		}
		hp[whose]--
		server.SoundAt("explosion", float64(x), float64(y), float64(z), 0.7)
		if hp[whose] > 0 {
			server.Announce("Le coeur de l'equipe " + g.TeamName(whose) + " est attaque ! (" + strconv.Itoa(hp[whose]) + " / " + strconv.Itoa(heart) + ")")
			return false
		}
		server.Announce("Le coeur de l'equipe " + g.TeamName(whose) + " est detruit par " + p.Name + " : plus de retour en jeu pour elle !")
		server.Say("Le royaume de l'equipe " + g.TeamName(whose) + " est tombe.")
		return true
	})
}

// top rend la hauteur du bloc le plus haut de la colonne ; ok est faux si la colonne est vide (server.Top rend
// alors zéro, sans le dire).
func top(x, z int) (int, bool) {
	v := epicube.At(epicube.Call(epicube.OpTop, x, z), 0)
	return v.Int(), v.Kind == epicube.Num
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

// countdown lit le compte à rebours choisi par l'hôte. Zéro (partir aussitôt) devient une seconde : la base des
// mini-jeux prend zéro pour « par défaut », et une seconde part au même moment.
func countdown() int { return max(1, int(server.SettingNum("compte_a_rebours", 15))) }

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
