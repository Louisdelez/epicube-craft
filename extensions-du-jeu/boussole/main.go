// Boussole : en haut au milieu, le cap, les points cardinaux et les degrés.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var names = map[int]string{0: "N", 45: "NE", 90: "E", 135: "SE", 180: "S", 225: "SO", 270: "O", 315: "NO"}

var gold = client.RGBA(0.95, 0.75, 0.2, 1)

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			w, _ := client.Screen()
			bw := math.Floor(math.Min(200, w*0.45))
			const bh = 12.0
			x0, y0 := math.Floor((w-bw)/2), 2.0
			cx := math.Floor(w / 2)
			cap, _ := client.Look()
			// Le cap depuis le vrai nord : sur la Terre, la grille n'y est pas alignée.
			cap = math.Mod(cap-client.North()+360, 360)
			// On voit 140 degrés de part et d'autre ; tout pâlit vers les bords.
			const span = 140.0
			ppd := bw / span
			client.Rect(x0, y0, bw, bh, client.Shadow)
			client.Rect(x0, y0+bh-1, bw, 1, client.White.Alpha(0.12))
			first := int(math.Ceil((cap - span/2) / 15))
			last := int(math.Floor((cap + span/2) / 15))
			for k := first; k <= last; k++ {
				deg := k * 15
				off := float64(deg) - cap
				x := cx + off*ppd
				fade := math.Pow(math.Max(0, math.Min(1, 1-math.Abs(off)/(span/2))), 0.6)
				name := names[((deg%360)+360)%360]
				if name == "" {
					client.Rect(math.Floor(x), y0+bh-4, 1, 3, client.White.Alpha(0.6*fade))
					continue
				}
				col := client.RGBA(0.75, 0.78, 0.85, fade)
				if name == "N" {
					col = client.RGBA(1, 0.35, 0.3, fade)
				} else if len(name) == 1 {
					col = client.White.Alpha(fade)
				}
				client.Text(math.Floor(x-client.TextWidth(name)/2), y0+2, name, col)
			}
			// Le repère du milieu, et le cap en degrés dessous.
			client.Rect(cx-1, y0-1, 2, 2, gold)
			client.Rect(cx-1, y0+bh-1, 2, 2, gold)
			if !client.Flag("degres") {
				client.Reserve("haut", 15, 0)
				return
			}
			deg := strconv.Itoa(int(math.Round(cap))%360) + "°"
			tw := client.TextWidth(deg)
			client.Rect(math.Floor(cx-tw/2-3), y0+bh+1, tw+6, 9, client.Shadow)
			client.Text(math.Floor(cx-tw/2), y0+bh+2, deg, client.RGBA(0.95, 0.85, 0.55, 1))
			client.Reserve("haut", 24, 0)
		})
	})
}
