// Viseur dynamique : il change avec ce que l'on vise (Dynamic Crosshair, Crosshair Indicator). Un point dans le
// vide ; la croix sur un bloc, grise s'il ne se récolte pas avec ce qu'on tient ; des crochets sur une créature,
// rouges si elle est hostile, avec sa vie dessous ; l'arc tendu écarte les branches.
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	white   = client.RGBA(1, 1, 1, 0.9)
	shade   = client.Black.Alpha(0.5)
	greyed  = client.RGBA(0.62, 0.62, 0.66, 0.85)
	hostile = client.RGBA(1, 0.35, 0.3, 0.95)
	tame    = client.RGBA(0.55, 1, 0.55, 0.95)
	player  = client.RGBA(0.55, 0.8, 1, 0.95)
)

// Un trait avec son ombre d'un point.
func bar(x, y, w, h float64, c client.Color) {
	client.Rect(x+1, y+1, w, h, shade)
	client.Rect(x, y, w, h, c)
}

func cross(cx, cy, gap float64, c client.Color) {
	bar(cx-5-gap, cy, 4, 1, c)
	bar(cx+2+gap, cy, 4, 1, c)
	bar(cx, cy-5-gap, 1, 4, c)
	bar(cx, cy+2+gap, 1, 4, c)
	bar(cx, cy, 1, 1, c)
}

// Quatre crochets autour du centre.
func brackets(cx, cy, r float64, c client.Color) {
	for _, s := range [][2]float64{{-1, -1}, {1, -1}, {-1, 1}, {1, 1}} {
		x, y := cx+s[0]*r, cy+s[1]*r
		bar(math.Min(x, x-s[0]*3), y, 4, 1, c)
		bar(x, math.Min(y, y-s[1]*3), 1, 4, c)
	}
	bar(cx, cy, 1, 1, c)
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			if what, _, ok := client.Using(); ok && what == "longue-vue" {
				return
			}
			client.Hide("viseur")
			w, h := client.Screen()
			cx, cy := math.Floor(w/2), math.Floor(h/2)
			gap := 0.0
			if what, k, ok := client.Using(); ok && what == "arc" {
				gap = math.Floor((1 - k) * 5)
			}
			t, ok := client.Target()
			switch {
			case !ok && gap == 0 && client.Flag("vide"):
				bar(cx, cy, 1, 1, white)
			case !ok:
				cross(cx, cy, gap, white)
			case t.Kind == "bloc":
				c := white
				if t.Tool != "" && !t.Harvest {
					c = greyed
				}
				cross(cx, cy, gap, c)
			default:
				c := tame
				switch t.Kind {
				case "hostile":
					c = hostile
				case "joueur":
					c = player
				}
				brackets(cx, cy, 4+gap, c)
				if client.Flag("vie") && t.MaxHP > 0 {
					k := math.Max(0, math.Min(1, t.HP/t.MaxHP))
					client.Rect(cx-8, cy-12, 17, 3, client.Black.Alpha(0.6))
					client.Rect(cx-7, cy-11, math.Floor(15*k), 1, c)
				}
			}
		})
	})
}
