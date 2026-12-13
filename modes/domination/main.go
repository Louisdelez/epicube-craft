// Domination (premier jeu du Champ de Bataille d'Epicube, de Likaos) : trois points sur le terrain. On en
// prend un en y étant plus nombreux que l'adversaire pendant cinq secondes (réglable) ; chaque point tenu rapporte
// un point par seconde. La première équipe à 200 (réglable) gagne. On revient en jeu après chaque mort.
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

// Le bloc au centre d'un point : neutre, rouge, bleu.
var mark = [3]string{"pierre", "bloc_de_braise", "bloc_de_reiseki"}

// letter rend le nom du point i : A, B ou C.
func letter(i int) string { return string(rune('A' + i - 1)) }

func serveur() {
	goal := int(server.SettingNum("points_victoire", 200))
	capture := int(server.SettingNum("capture", 5)) // secondes de majorité pour prendre un point
	// score : par équipe ; owner : l'équipe qui tient chaque point (0 : personne) ; hold : secondes de majorité.
	var score [2]int
	var owner, hold [3]int

	point := func(g *minijeu.Game, i int) (int, int) { return g.OX, g.OZ + (i-2)*12 }

	kit := func(p server.Player) {
		p.Give("katana_en_fer", 1)
		p.Give("arc_yumi", 1)
		p.Give("fleche", 8)
		p.Give("cuirasse_do_de_bambou", 1)
		p.Give("onigiri", 3)
	}

	minijeu.New(minijeu.Def{
		ID: "domination", Name: "Domination",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Rouge", "Bleue"},
		Void:         14,
		Endless:      true,
		Build: func(g *minijeu.Game) {
			score, owner, hold = [2]int{}, [3]int{}, [3]int{}
			server.Fill(g.OX-28, g.OY, g.OZ-16, g.OX+28, g.OY, g.OZ+16, "herbe")
			for i := 1; i <= 3; i++ {
				px, pz := point(g, i)
				server.Fill(px-2, g.OY, pz-2, px+2, g.OY, pz+2, "tuiles_kawara")
				server.SetBlock(px, g.OY, pz, "pierre")
			}
			for _, o := range [][2]int{{-9, -6}, {9, 6}, {-9, 6}, {9, -6}, {-14, 0}, {14, 0}} {
				server.Fill(g.OX+o[0], g.OY+1, g.OZ+o[1], g.OX+o[0], g.OY+2, g.OZ+o[1]+1, "pierre_de_muraille")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			bx := g.OX + 25
			if team == 1 {
				bx = g.OX - 25
			}
			p.SetHome(float64(bx)+0.5, float64(g.OY)+2, float64(g.OZ)+0.5)
			p.Teleport(float64(bx)+0.5, float64(g.OY)+1.2, float64(g.OZ+(i*2)%9-4)+0.5)
			kit(p)
		},
		Death:   func(g *minijeu.Game, p server.Player, killer string) bool { return true },
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Second: func(g *minijeu.Game, clock int) {
			for i := 1; i <= 3; i++ {
				px, pz := point(g, i)
				var on [2]int
				for _, p := range g.Players() {
					x, _, z, ok := p.Pos()
					if ok && math.Abs(x-float64(px)-0.5) <= 2.5 && math.Abs(z-float64(pz)-0.5) <= 2.5 {
						on[g.Team(p)-1]++
					}
				}
				lead := 0
				if on[0] > on[1] {
					lead = 1
				} else if on[1] > on[0] {
					lead = 2
				}
				if lead > 0 && lead != owner[i-1] {
					hold[i-1]++
					if hold[i-1] >= capture {
						owner[i-1], hold[i-1] = lead, 0
						server.SetBlock(px, g.OY, pz, mark[lead])
						server.Announce("L'equipe " + g.TeamName(lead) + " prend le point " + letter(i) + " !")
					}
				} else {
					hold[i-1] = 0
				}
				if owner[i-1] > 0 {
					score[owner[i-1]-1]++
				}
			}
			for team := 1; team <= 2; team++ {
				if score[team-1] >= goal {
					g.Win("L'equipe " + g.TeamName(team) + " remporte la Domination " + strconv.Itoa(score[0]) + " a " + strconv.Itoa(score[1]) + " !")
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			held := ""
			for i := 1; i <= 3; i++ {
				who := "-"
				switch owner[i-1] {
				case 1:
					who = "R"
				case 2:
					who = "B"
				}
				held += letter(i) + ":" + who + " "
			}
			return "Rouge " + strconv.Itoa(score[0]) + " - Bleue " + strconv.Itoa(score[1]) + " / " + strconv.Itoa(goal) + " - " + held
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
