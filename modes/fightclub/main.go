// FightClub : une arène fermée, le même équipement pour tout le monde, et l'on revient aussitôt après chaque mort.
// Le premier à 15 victoires (réglable) l'emporte.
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
	goal := int(server.SettingNum("points_victoire", 15))
	gear := server.SettingText("equipement", "fer") // pierre, fer ou diamant
	arrows := int(server.SettingNum("fleches", 12))

	kit := func(p server.Player) {
		switch gear {
		case "pierre":
			p.Give("katana_en_pierre", 1)
		case "diamant":
			p.Give("katana_en_diamant", 1)
		default:
			p.Give("katana_en_fer", 1)
		}
		p.Give("arc_yumi", 1)
		if arrows > 0 {
			p.Give("fleche", arrows)
		}
		armor := "fer"
		if gear == "pierre" {
			armor = "bambou"
		}
		p.Give("casque_kabuto_de_"+armor, 1)
		p.Give("cuirasse_do_de_"+armor, 1)
		p.Give("viande_cuite", 4)
	}

	minijeu.New(minijeu.Def{
		ID: "fightclub", Name: "FightClub",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Endless:   true,
		Build: func(g *minijeu.Game) {
			server.Fill(g.OX-13, g.OY, g.OZ-13, g.OX+13, g.OY, g.OZ+13, "sable")
			for _, w := range [][4]int{{-13, -13, 13, -13}, {-13, 13, 13, 13}, {-13, -13, -13, 13}, {13, -13, 13, 13}} {
				server.Fill(g.OX+w[0], g.OY+1, g.OZ+w[1], g.OX+w[2], g.OY+4, g.OZ+w[3], "pierre_de_muraille")
			}
			for _, o := range [][2]int{{-5, -5}, {5, 5}, {-5, 5}, {5, -5}} {
				server.Fill(g.OX+o[0], g.OY+1, g.OZ+o[1], g.OX+o[0], g.OY+2, g.OZ+o[1], "bois_laque_vermillon")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 10)
			p.SetHome(float64(x)+0.5, float64(g.OY)+2, float64(z)+0.5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			kit(p)
		},
		Death: func(g *minijeu.Game, p server.Player, by string) bool {
			if by != "" && g.Kills[by] >= goal {
				g.Win(by + " remporte le FightClub avec " + strconv.Itoa(goal) + " victoires !")
			}
			return true
		},
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Status: func(g *minijeu.Game, p server.Player) string {
			names := make([]string, 0, len(g.Kills))
			for name := range g.Kills {
				names = append(names, name)
			}
			sort.Strings(names)
			best, who := 0, "personne"
			for _, name := range names {
				if k := g.Kills[name]; k > best {
					best, who = k, name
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
