// Catch The Cow (d'après le jeu de Likaos sur Epicube, inspiré du Goulet des Chanteguerres) : chaque équipe
// garde une vache dans sa base. On va prendre celle d'en face en marchant dessus, on la ramène chez soi :
// un point. Qui tombe en la portant la laisse repartir. La première équipe à trois points (réglable) gagne.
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

const flag = "catchthecow:vache"

func serveur() {
	goal := int(server.SettingNum("points_victoire", 3))
	arrows := int(server.SettingNum("fleches", 8))
	server.RegisterBlock(server.Block{ID: "vache", Name: "Vache", Hardness: -1, Light: 8})
	var score [2]int
	var carried [2]string // carried[équipe] : qui porte le trophée de cette équipe ("" : personne)

	kit := func(p server.Player) {
		p.Give("katana_en_fer", 1)
		p.Give("arc_yumi", 1)
		if arrows > 0 {
			p.Give("fleche", arrows)
		}
		p.Give("cuirasse_do_de_bambou", 1)
		p.Give("onigiri", 3)
	}

	base := func(g *minijeu.Game, team int) (int, int) {
		if team == 1 {
			return g.OX - 24, g.OZ
		}
		return g.OX + 24, g.OZ
	}

	// plant remet le trophée de l'équipe dans sa base.
	plant := func(g *minijeu.Game, team int) {
		bx, bz := base(g, team)
		server.SetBlock(bx, g.OY+1, bz, flag)
		carried[team-1] = ""
	}

	minijeu.New(minijeu.Def{
		ID: "catchthecow", Name: "Catch The Cow",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Rouge", "Bleue"},
		Void:         14,
		Endless:      true,
		Build: func(g *minijeu.Game) {
			score, carried = [2]int{}, [2]string{}
			// Deux bases, un terre-plein au milieu, et une chaussée qui les relie.
			server.Fill(g.OX-24, g.OY, g.OZ-2, g.OX+24, g.OY, g.OZ+2, "pierre_de_muraille")
			server.Island(g.OX, g.OY, g.OZ, 6, "herbe")
			for team := 1; team <= 2; team++ {
				bx, bz := base(g, team)
				ground := "bloc_de_reiseki"
				if team == 1 {
					ground = "bloc_de_braise"
				}
				server.Island(bx, g.OY, bz, 5, ground)
				plant(g, team)
			}
			for _, o := range [][2]int{{-3, -3}, {3, 3}, {-3, 3}, {3, -3}} {
				server.Fill(g.OX+o[0], g.OY+1, g.OZ+o[1], g.OX+o[0], g.OY+2, g.OZ+o[1], "tronc_de_cedre")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			bx, bz := base(g, team)
			p.SetHome(float64(bx)+0.5, float64(g.OY)+2, float64(bz)+2.5)
			p.Teleport(float64(bx)+0.5, float64(g.OY)+1.2, float64(bz)+2.5+float64(i%2))
			kit(p)
		},
		Death: func(g *minijeu.Game, p server.Player, killer string) bool {
			// Qui tombe avec le trophée le laisse repartir chez lui.
			for team := 1; team <= 2; team++ {
				if carried[team-1] == p.Name {
					plant(g, team)
					server.Announce("Le trophee de l'equipe " + g.TeamName(team) + " retourne a sa base.")
				}
			}
			return true
		},
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Second: func(g *minijeu.Game, clock int) {
			for _, p := range g.Players() {
				mine := g.Team(p)
				theirs := 3 - mine
				x, _, z, ok := p.Pos()
				if !ok {
					continue
				}
				ex, ez := base(g, theirs)
				hx, hz := base(g, mine)
				if carried[theirs-1] == "" && math.Abs(x-float64(ex)-0.5) < 1.6 && math.Abs(z-float64(ez)-0.5) < 1.6 {
					carried[theirs-1] = p.Name
					server.SetBlock(ex, g.OY+1, ez, "air")
					server.Announce(p.Name + " emporte le trophee de l'equipe " + g.TeamName(theirs) + " !")
				} else if carried[theirs-1] == p.Name && math.Abs(x-float64(hx)-0.5) < 2.5 && math.Abs(z-float64(hz)-0.5) < 2.5 {
					score[mine-1]++
					plant(g, theirs)
					server.Announce("Point pour l'equipe " + g.TeamName(mine) + " ! (" + strconv.Itoa(score[0]) + " - " + strconv.Itoa(score[1]) + ")")
					if score[mine-1] >= goal {
						g.Win("L'equipe " + g.TeamName(mine) + " remporte la partie de Catch The Cow !")
					}
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			text := "Rouge " + strconv.Itoa(score[0]) + " - Bleue " + strconv.Itoa(score[1]) + " (en " + strconv.Itoa(goal) + ")"
			for team := 1; team <= 2; team++ {
				if carried[team-1] == p.Name {
					text += " - ramenez le trophee a votre base !"
				}
			}
			return text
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
