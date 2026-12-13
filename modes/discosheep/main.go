// DiscoSheep : une piste de danse faite de dalles de quatre matières. Une matière est annoncée ; quelques
// secondes plus tard, toutes les autres dalles disparaissent. Qui tombe est éliminé. La piste se refait,
// et tout va de plus en plus vite. Le dernier sur la piste gagne.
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

// Les matières des dalles : leur bloc, et leur nom annoncé.
var tiles = [][2]string{{"fourrure", "Fourrure"}, {"bloc_de_braise", "Braise"}, {"mousse", "Mousse"}, {"glace", "Glace"}}

const (
	size = 4 // 4 x 4 dalles
	cell = 4 // de 4 blocs de côté
)

func serveur() {
	// layout : la matière de chaque dalle (de 1) ; target : celle annoncée.
	layout := make([]int, size*size)
	target, left, round, gone := 1, 0, 0, false
	first := int(server.SettingNum("manche_depart", 7)) // secondes pour rejoindre la bonne dalle à la première manche
	fastest := int(server.SettingNum("manche_min", 2))  // et au plus vite
	pause := int(server.SettingNum("pause", 2))         // secondes avant que la piste revienne

	// paint peint la piste ; si only n'est pas zéro, seules restent les dalles de cette matière.
	paint := func(g *minijeu.Game, only int) {
		for i := 0; i < size; i++ {
			for j := 0; j < size; j++ {
				t := layout[i*size+j]
				x, z := g.OX-8+i*cell, g.OZ-8+j*cell
				block := tiles[t-1][0]
				if only != 0 && t != only {
					block = "air"
				}
				server.Fill(x, g.OY, z, x+cell-1, g.OY, z+cell-1, block)
			}
		}
	}

	shuffle := func(g *minijeu.Game) {
		for k := range layout {
			layout[k] = g.Roll(len(tiles))
		}
		// Chaque matière est sur la piste au moins une fois.
		for t := 1; t <= len(tiles); t++ {
			layout[g.Roll(size*size)-1] = t
		}
		for t := 1; t <= len(tiles); t++ {
			layout[(t*5)%(size*size)] = t
		}
	}

	nextRound := func(g *minijeu.Game) {
		round, gone = round+1, false
		shuffle(g)
		paint(g, 0)
		target = layout[g.Roll(size*size)-1]
		left = max(fastest, first-round/2)
		server.Announce("Tous sur : " + tiles[target-1][1] + " !")
	}

	minijeu.New(minijeu.Def{
		ID: "discosheep", Name: "DiscoSheep",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Void:      6,
		NoPvP:     true,
		Build: func(g *minijeu.Game) {
			round = 0
			shuffle(g)
			paint(g, 0)
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
		},
		Start: func(g *minijeu.Game) { nextRound(g) },
		Second: func(g *minijeu.Game, clock int) {
			left--
			if left > 0 {
				return
			}
			if gone {
				nextRound(g)
			} else {
				// Les mauvaises dalles disparaissent ; la piste revient deux secondes (réglable) plus tard.
				paint(g, target)
				gone, left = true, pause
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return strconv.Itoa(g.Count) + " sur la piste - manche " + strconv.Itoa(round) + " - " + tiles[target-1][1]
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
