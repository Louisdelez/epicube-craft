// BuildWar : un thème est tiré au sort, chacun reçoit une parcelle et tous les blocs du jeu. Trois minutes
// (réglable) pour bâtir ; puis l'on visite chaque parcelle, et chacun note celle des autres de 1 à 5 avec /note.
// La meilleure moyenne gagne.
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/minijeu"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

var themes = []string{"un torii", "un chateau", "un dragon", "une maison de the", "un bateau", "un pont", "une lanterne geante", "un jardin zen", "une tour", "un monstre"}

func iabs(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

func serveur() {
	build := int(server.SettingNum("construction", 180)) // secondes pour bâtir
	visitFor := int(server.SettingNum("visite", 15))     // secondes de visite par parcelle
	// owner[k-1] : à qui est la parcelle k ; votes[k-1] : ses notes, par votant ; visiting : la parcelle visitée.
	theme, stage, visiting, left := "", "batir", 0, build
	var owner []string
	var votes []map[string]int

	ownerOf := func(k int) string {
		if k >= 1 && k <= len(owner) {
			return owner[k-1]
		}
		return "?"
	}

	plot := func(g *minijeu.Game, i int) (int, int) { return g.OX + (i-1)*22, g.OZ }

	visit := func(g *minijeu.Game, k int) {
		visiting, left = k, visitFor
		x, z := plot(g, k)
		for _, p := range server.Players() {
			p.Teleport(float64(x)+0.5, float64(g.OY)+3, float64(z)-9.5)
		}
		server.Announce("Parcelle de " + owner[k-1] + " : notez-la avec /note 1 a 5.")
	}

	game := minijeu.New(minijeu.Def{
		ID: "buildwar", Name: "BuildWar",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		NoPvP:     true,
		Endless:   true,
		Mode:      "creatif",
		Places:    12,
		Build: func(g *minijeu.Game) {
			theme, owner, votes, stage, visiting, left = themes[g.Roll(len(themes))-1], nil, nil, "batir", 0, build
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := plot(g, i)
			for len(owner) < i {
				owner, votes = append(owner, ""), append(votes, nil)
			}
			owner[i-1], votes[i-1] = p.Name, map[string]int{}
			server.Fill(x-8, g.OY, z-8, x+8, g.OY, z+8, "obsidienne")
			server.Fill(x-7, g.OY, z-7, x+7, g.OY, z+7, "herbe")
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
		},
		Start: func(g *minijeu.Game) {
			server.Announce("Theme : " + theme + " ! Vous avez " + strconv.Itoa(build) + " secondes.")
			server.Say("Theme du BuildWar : " + theme + ".")
		},
		Death: func(g *minijeu.Game, p server.Player, killer string) bool { return true },
		Second: func(g *minijeu.Game, clock int) {
			left--
			if stage == "batir" {
				if left == 30 {
					server.Announce("Plus que 30 secondes !")
				}
				if left <= 0 {
					stage = "noter"
					for _, p := range g.Players() {
						p.SetMode("aventure")
					}
					visit(g, 1)
				}
			} else if left <= 0 {
				if visiting < len(owner) {
					visit(g, visiting+1)
				} else {
					// Le décompte : la meilleure moyenne l'emporte.
					best, who := -1.0, ""
					for k, name := range owner {
						sum, n := 0, 0
						for _, v := range votes[k] {
							sum, n = sum+v, n+1
						}
						avg := 0.0
						if n > 0 {
							avg = float64(sum) / float64(n)
						}
						server.Say(name + " : " + strconv.FormatFloat(avg, 'f', 1, 64) + " / 5")
						if avg > best {
							best, who = avg, name
						}
					}
					if who == "" {
						who = "Personne"
					}
					g.Win(who + " remporte le BuildWar sur le theme « " + theme + " » !")
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			if stage == "batir" {
				return "theme : " + theme + " - " + strconv.Itoa(max(0, left)) + " s"
			}
			return "vote : parcelle de " + ownerOf(visiting) + " - " + strconv.Itoa(max(0, left)) + " s"
		},
	})

	server.Command("note", "Note de 1 a 5 la parcelle que l'on visite", func(p server.Player, args string) string {
		n, err := strconv.ParseFloat(strings.TrimSpace(args), 64)
		if game.Phase != "jeu" || stage != "noter" {
			return "Le vote n'est pas ouvert."
		}
		if err != nil || math.IsNaN(n) || n < 1 || n > 5 {
			return "Une note de 1 a 5."
		}
		if owner[visiting-1] == p.Name {
			return "On ne note pas sa propre parcelle."
		}
		votes[visiting-1][p.Name] = int(math.Floor(n))
		return "Vous donnez " + strconv.Itoa(int(math.Floor(n))) + " a la parcelle de " + owner[visiting-1] + "."
	})

	// Chacun ne bâtit que sur sa parcelle, et seulement pendant le temps de construction.
	mine := func(p server.Player, x, z int) bool {
		if game.Phase != "jeu" || stage != "batir" {
			return false
		}
		for k, name := range owner {
			if name == p.Name {
				px, pz := plot(game, k+1)
				return iabs(x-px) <= 7 && iabs(z-pz) <= 7
			}
		}
		return false
	}
	server.OnPlace(func(p server.Player, x, y, z int, block string) bool { return mine(p, x, z) })
	server.OnBreak(func(p server.Player, x, y, z int, block string) bool { return mine(p, x, z) })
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
