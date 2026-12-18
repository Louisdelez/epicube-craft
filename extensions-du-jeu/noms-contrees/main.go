// Noms des contrées : en passant dans une autre contrée, son nom s'écrit en grand au milieu de l'écran, puis
// s'efface ; en changeant de monde, le nom du monde, et la contrée dessous (Traveler's Titles).
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var worlds = []string{"La Surface", "Yomi", "Takamagahara"}

var (
	title, sub string
	shownAt    = -1000.0
	ticks      float64
	lastDim    = -1
	seen       = map[string]float64{} // la dernière fois qu'on a annoncé une contrée
)

func init() {
	client.Start(func() {
		client.OnTick(func() { ticks++ })
		client.OnBiome(func(name string, dim int) {
			newWorld := dim != lastDim
			lastDim = dim
			if newWorld {
				title, sub = worlds[min(max(dim, 0), 2)], name
			} else {
				if client.Flag("mondes") {
					return
				}
				// Une contrée qu'on vient de quitter ne se réannonce pas avant trente secondes.
				if t, ok := seen[name]; ok && ticks-t < 600 {
					seen[name] = ticks
					return
				}
				title, sub = name, ""
			}
			seen[name] = ticks
			shownAt = ticks
		})
		client.OnHUD(func() {
			life := client.Setting("duree") * 20
			age := ticks - shownAt
			if age < 0 || age > life {
				return
			}
			// Il apparaît en une demi-seconde et s'efface pendant la dernière seconde.
			a := math.Min(1, math.Min(age/10, (life-age)/20))
			w, h := client.Screen()
			const big = 2.5
			tw := client.TextWidth(title) * big
			y := math.Floor(h * 0.22)
			client.TextSize(math.Floor((w-tw)/2)+2, y+2, big, title, client.Black.Alpha(0.6*a))
			client.TextSize(math.Floor((w-tw)/2), y, big, title, client.RGBA(1, 0.95, 0.8, a))
			// Un trait doré dessous, qui s'allonge.
			lw := math.Floor(tw * math.Min(1, age/15))
			client.Rect(math.Floor((w-lw)/2), y+22, lw, 1, client.RGBA(0.95, 0.75, 0.3, 0.9*a))
			if sub != "" {
				sw := client.TextWidth(sub)
				client.Text(math.Floor((w-sw)/2)+1, y+28, sub, client.Black.Alpha(0.6*a))
				client.Text(math.Floor((w-sw)/2), y+27, sub, client.RGBA(0.85, 0.85, 0.9, a))
			}
		})
	})
}
