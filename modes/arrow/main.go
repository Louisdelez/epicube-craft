// Arrow : un arc, une seule flèche, et elle tue d'un coup. Chaque victoire rend une flèche ; une flèche manquée
// est perdue, il reste le sabre de bois. On revient après chaque mort. Le premier à 10 (réglable) gagne.
package main

import (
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
	goal := int(server.SettingNum("points_victoire", 10))       // victoires pour gagner
	power := int(server.SettingNum("puissance_arc", 5))         // enchantement puissance de l'arc
	arrows := int(server.SettingNum("fleches_depart", 1))       // flèches à chaque retour en jeu
	reward := int(server.SettingNum("fleches_par_victoire", 1)) // flèches rendues à chaque victoire

	kit := func(p server.Player) {
		p.GiveEnchanted("arc_yumi", "puissance", power)
		p.Give("bokken", 1)
		p.Give("fleche", arrows)
	}

	minijeu.New(minijeu.Def{
		ID: "arrow", Name: "Arrow",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Endless:   true,
		Build: func(g *minijeu.Game) {
			server.Fill(g.OX-12, g.OY, g.OZ-12, g.OX+12, g.OY, g.OZ+12, "herbe")
			for _, w := range [][4]int{{-12, -12, 12, -12}, {-12, 12, 12, 12}, {-12, -12, -12, 12}, {12, -12, 12, 12}} {
				server.Fill(g.OX+w[0], g.OY+1, g.OZ+w[1], g.OX+w[2], g.OY+3, g.OZ+w[3], "tronc_de_cedre")
			}
			// De quoi se cacher : quelques murets.
			for _, o := range [][2]int{{-6, 0}, {6, 0}, {0, -6}, {0, 6}, {-3, -3}, {3, 3}} {
				server.Fill(g.OX+o[0], g.OY+1, g.OZ+o[1], g.OX+o[0]+1, g.OY+2, g.OZ+o[1], "pierre_de_muraille")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 9)
			p.SetHome(float64(x)+0.5, float64(g.OY)+2, float64(z)+0.5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			kit(p)
		},
		Death: func(g *minijeu.Game, p server.Player, by string) bool {
			if by == "" {
				return true
			}
			if killer, ok := server.Find(by); ok {
				if reward > 0 {
					killer.Give("fleche", reward)
				}
				if g.Kills[by] >= goal {
					g.Win(by + " remporte la partie d'Arrow !")
				}
			}
			return true
		},
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Status: func(g *minijeu.Game, p server.Player) string {
			// Les pseudos dans l'ordre, pour que le meneur affiché ne change pas d'une seconde à l'autre.
			names := make([]string, 0, len(g.Kills))
			for name := range g.Kills {
				names = append(names, name)
			}
			sort.Strings(names)
			best, who := 0, "personne"
			for _, name := range names {
				if g.Kills[name] > best {
					best, who = g.Kills[name], name
				}
			}
			return "vous " + strconv.Itoa(g.Kills[p.Name]) + " / " + strconv.Itoa(goal) + " - en tete : " + who + " " + strconv.Itoa(best)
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
