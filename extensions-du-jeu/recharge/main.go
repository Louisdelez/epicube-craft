// Indicateur de recharge : l'indicateur d'attaque du jeu ne montre que le retour en garde de l'arme. Celui-ci
// montre aussi l'arc qui se tend, l'aliment entamé, le bouclier abattu qui revient et le hoko qui se charge, avec
// l'icône de l'objet (Enhanced Attack Indicator).
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	frame = client.RGBA(0.07, 0.06, 0.13, 0.8)
	fill  = client.RGBA(0.9, 0.9, 0.95, 1)
	ready = client.RGBA(0.91, 0.73, 0.23, 1)
)

// Ce que montre la jauge : sa part, sa couleur, et l'objet à côté (-1 : aucun).
func gauge() (k float64, col client.Color, item int, ok bool) {
	held, has := client.Held()
	id := -1
	if has {
		id = held.ID
	}
	if what, p, using := client.Using(); using {
		switch what {
		case "arc":
			return p, map[bool]client.Color{true: ready, false: fill}[p >= 1], id, true
		case "manger":
			return p, client.RGBA(0.95, 0.7, 0.35, 1), id, true
		case "bouclier-abattu":
			return p, client.RGBA(1, 0.45, 0.4, 1), id, true
		case "hoko":
			return p, client.RGBA(0.45, 0.85, 1, 1), id, true
		}
	}
	if c := client.Cooldown(); c < 1 {
		return c, fill, -1, true
	}
	return 0, fill, -1, false
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			client.Hide("indicateur")
			k, col, item, ok := gauge()
			if !ok {
				return
			}
			k = math.Max(0, math.Min(1, k))
			w, h := client.Screen()
			if client.Flag("barre") {
				// Une petite case à droite de la barre rapide, remplie de bas en haut.
				ix, iy := math.Floor((w+180)/2)+8, h-21
				client.Rect(ix, iy, 16, 16, frame)
				if item >= 0 {
					client.IconID(ix, iy, 16, item)
					client.Rect(ix, iy, 16, math.Floor(16*(1-k)), client.Black.Alpha(0.55))
				} else {
					f := math.Floor(16 * k)
					client.Rect(ix+7, iy+16-f, 2, f, col)
				}
				return
			}
			cx, cy := math.Floor(w/2), math.Floor(h/2)
			gx, gy := cx-8, cy+8
			client.Rect(gx-1, gy-1, 18, 4, frame)
			client.Rect(gx, gy, math.Floor(16*k), 2, col)
			if item >= 0 {
				client.IconID(gx+19, gy-3, 8, item)
			}
		})
	})
}
