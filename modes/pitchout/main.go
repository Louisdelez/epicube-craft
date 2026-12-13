// PitchOut (d'après le jeu de Yoga_Sama sur Epicube) : tout le monde sur une plateforme dans le ciel, cinq vies
// chacun et un bâton au recul énorme. Qui tombe perd une vie ; le dernier en jeu gagne.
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
	lifeCount := int(server.SettingNum("vies", 5))
	push := int(server.SettingNum("recul", 5)) // force du recul du bâton
	lives := map[string]int{}

	kit := func(p server.Player) { p.GiveEnchanted("bokken", "recul", push) }

	// Les vies qui restent, en toutes lettres : « 1 vie », « 3 vies ».
	plural := func(n int) string {
		if n > 1 {
			return strconv.Itoa(n) + " vies"
		}
		return strconv.Itoa(n) + " vie"
	}

	minijeu.New(minijeu.Def{
		ID: "pitchout", Name: "PitchOut",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Void:      14,
		Build: func(g *minijeu.Game) {
			server.Fill(g.OX-9, g.OY, g.OZ-9, g.OX+9, g.OY, g.OZ+9, "pierre_de_muraille")
			server.Fill(g.OX-2, g.OY+1, g.OZ-2, g.OX+2, g.OY+1, g.OZ+2, "tuiles_kawara")
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 6)
			lives[p.Name] = lifeCount
			p.SetHome(float64(g.OX)+0.5, float64(g.OY)+3, float64(g.OZ)+0.5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			kit(p)
		},
		Death: func(g *minijeu.Game, p server.Player, killer string) bool {
			left, ok := lives[p.Name]
			if !ok {
				left = 1
			}
			left--
			lives[p.Name] = left
			if left > 0 {
				p.Info("Il vous reste " + plural(left) + ".")
				return true
			}
			return false
		},
		Respawn: func(g *minijeu.Game, p server.Player) {
			p.Teleport(float64(g.OX)+0.5, float64(g.OY)+3, float64(g.OZ)+0.5)
			kit(p)
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return strconv.Itoa(g.Count) + " en jeu - " + plural(lives[p.Name])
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
