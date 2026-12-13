// King Of The Hill : une colline au centre de l'arène. Qui se tient seul à son sommet marque un point par
// seconde ; à plusieurs, personne ne marque. Le premier à 60 points (réglable) est roi. On revient en jeu après
// chaque mort.
package main

import (
	"math"
	"sort"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/minijeu"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

func serveur() {
	goal := int(server.SettingNum("points_victoire", 60))
	alone := server.SettingBool("roi_seul", true) // faux : chacun au sommet marque, même à plusieurs
	score := map[string]int{}

	kit := func(p server.Player) {
		p.Give("katana_en_pierre", 1)
		p.Give("cuirasse_do_de_bambou", 1)
		p.Give("onigiri", 4)
	}

	minijeu.New(minijeu.Def{
		ID: "kingofthehill", Name: "King Of The Hill",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Void:      14,
		Endless:   true,
		Build: func(g *minijeu.Game) {
			server.Fill(g.OX-14, g.OY, g.OZ-14, g.OX+14, g.OY, g.OZ+14, "herbe")
			server.Fill(g.OX-5, g.OY+1, g.OZ-5, g.OX+5, g.OY+1, g.OZ+5, "pierre")
			server.Fill(g.OX-3, g.OY+2, g.OZ-3, g.OX+3, g.OY+2, g.OZ+3, "pierre")
			server.Fill(g.OX-1, g.OY+3, g.OZ-1, g.OX+1, g.OY+3, g.OZ+1, "tuiles_kawara")
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 12)
			score[p.Name] = 0
			p.SetHome(float64(x)+0.5, float64(g.OY)+2, float64(z)+0.5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			kit(p)
		},
		Death:   func(g *minijeu.Game, p server.Player, killer string) bool { return true },
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Second: func(g *minijeu.Game, clock int) {
			var kings []server.Player
			for _, p := range g.Players() {
				x, y, z, ok := p.Pos()
				if ok && math.Abs(x-float64(g.OX)-0.5) <= 1.6 && math.Abs(z-float64(g.OZ)-0.5) <= 1.6 && y >= float64(g.OY)+3.5 {
					kings = append(kings, p)
				}
			}
			if len(kings) == 1 || (!alone && len(kings) > 1) {
				for _, k := range kings {
					score[k.Name]++
					if score[k.Name] >= goal {
						g.Win(k.Name + " est le roi de la colline !")
					}
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			// Les pseudos dans l'ordre, pour que le meneur affiché ne change pas d'une seconde à l'autre.
			names := make([]string, 0, len(score))
			for name := range score {
				names = append(names, name)
			}
			sort.Strings(names)
			best, who := 0, "personne"
			for _, name := range names {
				if score[name] > best {
					best, who = score[name], name
				}
			}
			return "vous " + strconv.Itoa(score[p.Name]) + " / " + strconv.Itoa(goal) + " - en tete : " + who + " " + strconv.Itoa(best)
		},
	})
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
