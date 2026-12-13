// EpicSmash : des plateformes au-dessus du vide, trois vies chacun. Les coups repoussent, et de plus en plus fort
// à mesure que la partie dure. Qui tombe perd une vie ; le dernier en jeu gagne.
package main

import (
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
	lifeCount := int(server.SettingNum("vies", 3))
	start := int(server.SettingNum("recul_depart", 2))    // force du recul au départ (10 au plus)
	rise := int(server.SettingNum("montee_secondes", 30)) // toutes les combien de secondes le recul monte
	lives := map[string]int{}

	power := func(g *minijeu.Game) int { return min(10, start+g.Clock/rise) }

	kit := func(g *minijeu.Game, p server.Player) {
		p.Clear()
		p.GiveEnchanted("bokken", "recul", power(g))
	}

	minijeu.New(minijeu.Def{
		ID: "epicsmash", Name: "EpicSmash",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Void:      16,
		Build: func(g *minijeu.Game) {
			server.Fill(g.OX-7, g.OY, g.OZ-4, g.OX+7, g.OY, g.OZ+4, "pierre_de_muraille")
			server.Fill(g.OX-13, g.OY+3, g.OZ-2, g.OX-10, g.OY+3, g.OZ+2, "planches_de_hinoki")
			server.Fill(g.OX+10, g.OY+3, g.OZ-2, g.OX+13, g.OY+3, g.OZ+2, "planches_de_hinoki")
			server.Fill(g.OX-2, g.OY+5, g.OZ-2, g.OX+2, g.OY+5, g.OZ+2, "planches_de_hinoki")
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			lives[p.Name] = lifeCount
			p.SetHome(float64(g.OX)+0.5, float64(g.OY)+7, float64(g.OZ)+0.5)
			p.Teleport(float64(g.OX-6+((i-1)*3)%13)+0.5, float64(g.OY)+1.2, float64(g.OZ)+0.5)
			kit(g, p)
		},
		Death: func(g *minijeu.Game, p server.Player, killer string) bool {
			left, ok := lives[p.Name]
			if !ok {
				left = 1
			}
			lives[p.Name] = left - 1
			return left-1 > 0
		},
		Respawn: func(g *minijeu.Game, p server.Player) { kit(g, p) },
		Second: func(g *minijeu.Game, clock int) {
			if clock%rise == 0 && power(g) <= 10 {
				server.Announce("Les coups portent plus loin !")
				for _, p := range g.Players() {
					kit(g, p)
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return strconv.Itoa(g.Count) + " en jeu - " + strconv.Itoa(lives[p.Name]) + " vie(s) - force " + strconv.Itoa(power(g))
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
