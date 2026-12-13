// PayDay (d'après le jeu de Xstoudi puis Likaos sur Epicube, inspiré du jeu du même nom : « vous, voleur,
// devez ramener un butin en cherchant de l'argent dans différents coffres-forts ») : les braqueurs vont à la
// banque, vident ses coffres et rapportent les lingots à leur fourgon. Les policiers les en empêchent. Les
// braqueurs n'ont qu'une vie, les policiers reviennent. Dix lingots au fourgon avant la fin : les braqueurs
// gagnent ; sinon, ou s'ils sont tous arrêtés, les policiers l'emportent.
package main

import (
	"math"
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
	goal := int(server.SettingNum("lingots", 10))           // lingots au fourgon pour gagner (seize dans la banque)
	limit := int(server.SettingNum("temps_limite", 8) * 60) // durée de la partie
	loot := 0

	van := func(g *minijeu.Game) (int, int) { return g.OX - 26, g.OZ }

	minijeu.New(minijeu.Def{
		ID: "payday", Name: "PayDay",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Braqueurs", "Policiers"},
		Void:         14,
		Limit:        limit,
		Build: func(g *minijeu.Game) {
			loot = 0
			server.Fill(g.OX-30, g.OY, g.OZ-10, g.OX+30, g.OY, g.OZ+10, "pierre_de_muraille")
			// La banque : quatre murs, deux portes, quatre coffres-forts.
			server.Fill(g.OX-5, g.OY+1, g.OZ-5, g.OX+5, g.OY+4, g.OZ+5, "pierre")
			server.Fill(g.OX-4, g.OY+1, g.OZ-4, g.OX+4, g.OY+3, g.OZ+4, "air")
			server.Fill(g.OX-5, g.OY+1, g.OZ, g.OX-5, g.OY+2, g.OZ, "air")
			server.Fill(g.OX+5, g.OY+1, g.OZ, g.OX+5, g.OY+2, g.OZ, "air")
			for _, o := range [][2]int{{-3, -3}, {3, 3}, {-3, 3}, {3, -3}} {
				for range 2 {
					server.Chest(g.OX+o[0], g.OY+1, g.OZ+o[1], "lingot_d_or", 2)
				}
			}
			vx, vz := van(g)
			server.Fill(vx-2, g.OY, vz-2, vx+2, g.OY, vz+2, "obsidienne")
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x := g.OX + 26
			if team == 1 {
				x = g.OX - 26
			}
			p.SetHome(float64(x)+0.5, float64(g.OY)+2, float64(g.OZ)+0.5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(g.OZ+(i*2)%7-3)+0.5)
			if team == 1 {
				p.Give("katana_en_pierre", 1)
				p.Give("bouclier_tate", 1)
				p.Tell("Videz les coffres de la banque et rapportez les lingots sur la dalle d'obsidienne du fourgon.")
			} else {
				p.Give("katana_en_fer", 1)
				p.Give("cuirasse_do_de_fer", 1)
				p.Tell("Empechez les braqueurs de rapporter " + strconv.Itoa(goal) + " lingots a leur fourgon.")
			}
			p.Give("onigiri", 3)
		},
		// Un policier revient ; un braqueur arrêté ne revient pas.
		Death: func(g *minijeu.Game, p server.Player, killer string) bool { return g.Team(p) == 2 },
		Respawn: func(g *minijeu.Game, p server.Player) {
			p.Give("katana_en_fer", 1)
			p.Give("cuirasse_do_de_fer", 1)
		},
		Second: func(g *minijeu.Game, clock int) {
			vx, vz := van(g)
			for _, p := range g.Players() {
				x, _, z, ok := p.Pos()
				if g.Team(p) != 1 || !ok || math.Abs(x-float64(vx)-0.5) > 2.5 || math.Abs(z-float64(vz)-0.5) > 2.5 {
					continue
				}
				n := p.Count("lingot_d_or")
				if n > 0 && p.Take("lingot_d_or", n) {
					loot += n
					s := ""
					if n > 1 {
						s = "s"
					}
					server.Announce(p.Name + " charge " + strconv.Itoa(n) + " lingot" + s + " dans le fourgon (" + strconv.Itoa(loot) + " / " + strconv.Itoa(goal) + ").")
					if loot >= goal {
						g.Win("Les braqueurs repartent avec le butin : ils remportent PayDay !")
					}
				}
			}
		},
		Timeout: func(g *minijeu.Game) {
			g.Win("Le temps est ecoule : les policiers ont protege la banque et remportent PayDay !")
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return "butin " + strconv.Itoa(loot) + " / " + strconv.Itoa(goal) + " - " + strconv.Itoa(g.Mates(1)) + " braqueur(s) libre(s) - " + strconv.Itoa(max(0, limit-g.Clock)) + " s"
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
