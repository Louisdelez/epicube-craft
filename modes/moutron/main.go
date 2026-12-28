// MouTron (d'après le jeu d'Alaric sur Epicube, inspiré du film Tron) : chacun laisse derrière lui une traînée de
// couleur sur le sol de l'arène. Marcher sur une traînée, la sienne ou celle d'un autre, c'est perdre ; rester sur
// place aussi. Le dernier en course gagne. (Ici on court à pied : pas de monture.)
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

var colors = []string{"bloc_de_braise", "fourrure_violette", "mousse_lumineuse", "glace", "fourrure", "tuiles_kawara", "mousse_pourpre", "bloc_d_ossements"}

// cell est une case du sol de l'arène.
type cell struct{ x, z int }

func serveur() {
	r := int(server.SettingNum("arene", 20))            // demi-largeur de l'arène
	runup := int(server.SettingNum("elan", 3))          // secondes avant que les traînées comptent
	stillKills := server.SettingBool("arret_tue", true) // rester sur place fait perdre

	marks := map[cell]bool{}     // les cases marquées d'une traînée
	last := map[string]cell{}    // la dernière case de chaque joueur
	color := map[string]string{} // la couleur de chaque joueur
	idle := map[string]int{}     // depuis combien de tours chaque joueur n'a pas bougé

	minijeu.New(minijeu.Def{
		ID: "moutron", Name: "MouTron",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		NoPvP:     true,
		Build: func(g *minijeu.Game) {
			marks, last, idle = map[cell]bool{}, map[string]cell{}, map[string]int{}
			server.Fill(g.OX-r, g.OY, g.OZ-r, g.OX+r, g.OY, g.OZ+r, "pierre")
			for _, w := range [][4]int{{-r, -r, r, -r}, {-r, r, r, r}, {-r, -r, -r, r}, {r, -r, r, r}} {
				server.Fill(g.OX+w[0], g.OY+1, g.OZ+w[1], g.OX+w[2], g.OY+3, g.OZ+w[3], "obsidienne")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, float64(r-5))
			color[p.Name] = colors[(i-1)%len(colors)]
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			p.Tell("Courez sans vous arreter : votre trainee et celles des autres sont mortelles.")
		},
		Tick: func(g *minijeu.Game) {
			// Trois secondes (réglable) pour s'élancer avant que les traînées comptent.
			if g.Ticks%2 != 0 || g.Clock < runup {
				return
			}
			for _, p := range g.Players() {
				x, _, z, ok := p.Pos()
				if !ok {
					continue
				}
				here := cell{int(math.Floor(x)), int(math.Floor(z))}
				was, moved := last[p.Name]
				if !moved || was != here {
					if marks[here] {
						p.Damage(1000)
					} else if moved {
						marks[was] = true
						server.SetBlock(was.x, g.OY, was.z, color[p.Name])
					}
					last[p.Name], idle[p.Name] = here, 0
				} else {
					idle[p.Name]++
					if stillKills && idle[p.Name] > 15 {
						p.Damage(1000)
					}
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string { return strconv.Itoa(g.Count) + " en course" },
	})
}

// countdown lit le compte à rebours choisi par l'hôte. Zéro (partir aussitôt) devient une seconde : la base des
// mini-jeux prend zéro pour « par défaut », et une seconde part au même moment.
func countdown() int { return max(1, int(server.SettingNum("compte_a_rebours", 15))) }

// ecran : l'état de la partie, en haut au milieu.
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
