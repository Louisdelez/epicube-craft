// SkyFall : trois étages de neige (réglable) au-dessus du vide. Chaque bloc où l'on pose le pied s'efface un instant
// plus tard : on tombe d'étage en étage, puis dans le vide. Le dernier à ne pas tomber gagne.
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

// Un bloc condamné : où il est, et le tick où il s'efface.
type doomedBlock struct{ x, y, z, at int }

func serveur() {
	const gap = 7
	r := int(server.SettingNum("rayon", 9))
	floors := int(server.SettingNum("etages", 3))         // étages de neige
	delay := int(server.SettingNum("depart_secondes", 3)) // secondes avant que les blocs s'effacent
	doomed := map[string]doomedBlock{}

	minijeu.New(minijeu.Def{
		ID: "skyfall", Name: "SkyFall",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Void:      floors*gap + 6,
		NoPvP:     true,
		Build: func(g *minijeu.Game) {
			doomed = map[string]doomedBlock{}
			for floor := 0; floor < floors; floor++ {
				server.Fill(g.OX-r, g.OY-floor*gap, g.OZ-r, g.OX+r, g.OY-floor*gap, g.OZ+r, "neige")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 6)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
		},
		Tick: func(g *minijeu.Game) {
			if g.Clock < delay {
				return
			}
			// Les blocs condamnés il y a un instant disparaissent ; ceux que l'on foule le sont à leur tour.
			now := g.Ticks
			for key, d := range doomed {
				if now >= d.at {
					server.SetBlock(d.x, d.y, d.z, "air")
					delete(doomed, key)
				}
			}
			for _, p := range g.Players() {
				x, y, z, ok := p.Pos()
				if !ok {
					continue
				}
				bx, by, bz := server.Floor(x), int(math.Floor(y-0.5)), server.Floor(z)
				key := strconv.Itoa(bx) + "," + strconv.Itoa(by) + "," + strconv.Itoa(bz)
				if _, gone := doomed[key]; !gone && by <= g.OY && by >= g.OY-(floors-1)*gap && (g.OY-by)%gap == 0 {
					doomed[key] = doomedBlock{bx, by, bz, now + 8}
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return strconv.Itoa(g.Count) + " encore en l'air"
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
