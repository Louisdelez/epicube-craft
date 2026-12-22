// Mini-carte : en haut à droite, les environs vus du ciel (ou la grotte, sous terre), les autres joueurs, les
// créatures hostiles, la position, et les points de passage (points.go, liste.go).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Côté de la carte à l'écran, en points.
const size = 64.0

var (
	gold   = client.RGBA(0.95, 0.75, 0.2, 1)
	unread = client.RGBA(0.08, 0.08, 0.1, 1)
)

// Le dernier relevé des colonnes, et les couleurs qui en sont tirées : on ne refait les couleurs que s'il change.
var (
	raw    string
	cols   []client.Column
	colors []client.Color
	shape  [3]int
)

// shade fait les couleurs de la carte : une case par colonne, plus claire si plus haute que la colonne au nord,
// plus sombre si plus basse (l'ombre des cartes). La première rangée relevée ne sert qu'à cette comparaison.
func shade(n int, cave bool) {
	colors = colors[:0]
	for z := 1; z <= n; z++ {
		for x := 0; x < n; x++ {
			c := cols[z*n+x]
			if !c.Loaded {
				colors = append(colors, unread)
				continue
			}
			k := 1.0
			if north := cols[(z-1)*n+x]; north.Loaded && !cave {
				if c.Height > north.Height {
					k = 1.12
				} else if c.Height < north.Height {
					k = 0.82
				}
			}
			ch := func(v uint8) float64 { return math.Min(float64(v)*k, 255) / 255 }
			colors = append(colors, client.RGBA(ch(c.R), ch(c.G), ch(c.B), 1))
		}
	}
}

func init() {
	client.Start(func() {
		startPoints()
		client.OnHUD(func() {
			defer func() { sawKey = false }()
			t := client.Setting("taille")
			w, _ := client.Screen()
			// Sous la languette des amis (26 points de l'interface), contre le bord droit.
			x0, y0 := math.Floor(w-size-4/t), math.Floor(26/t)
			n := max(2, int(client.Setting("portee"))/2*2)
			half := n / 2
			cell := size / float64(n)
			px, py, pz := client.PlayerPos()
			bx, bz := int(math.Floor(px)), int(math.Floor(pz))
			ceiling, cave := client.Cave()
			c := math.MinInt
			if cave {
				c = ceiling
			}
			// Une rangée de plus au nord, pour l'ombre de la première.
			got := client.MapRaw(bx-half, bz-half-1, n, n+1, c)
			if got != raw || shape != [3]int{n, c, 0} {
				raw, shape = got, [3]int{n, c, 0}
				cols = client.ParseMap(raw, cols)
				if len(cols) == n*(n+1) {
					shade(n, cave)
				}
			}
			// Le cadre.
			client.Rect(x0-2, y0-2, size+4, size+4, client.RGBA(0.55, 0.5, 0.42, 1))
			client.Rect(x0-1, y0-1, size+3, size+3, client.RGBA(0.1, 0.08, 0.06, 1))
			client.Rect(x0-1, y0-1, size+2, size+2, client.RGBA(0.04, 0.04, 0.06, 0.9))
			if len(colors) == n*n {
				client.Grid(x0, y0, cell, cell, n, colors)
			}
			inside := func(x, z float64) (float64, float64, bool) {
				dx, dz := x-px, z-pz
				h := float64(half) - 1
				return x0 + (dx+float64(half))*cell, y0 + (dz+float64(half))*cell, math.Abs(dx) < h && math.Abs(dz) < h
			}
			// Les créatures hostiles en rouge (si le réglage les montre), les autres joueurs en blanc.
			hostiles := client.Flag("creatures")
			for _, th := range client.Nearby(float64(half) * 1.5) {
				mx, my, ok := inside(th.X, th.Z)
				if !ok {
					continue
				}
				switch {
				case th.Kind == "joueur":
					client.Rect(math.Floor(mx-2), math.Floor(my-2), 4, 4, client.Black.Alpha(0.8))
					client.Rect(math.Floor(mx-1), math.Floor(my-1), 2, 2, client.White)
				case th.Kind == "hostile" && hostiles:
					client.Rect(math.Floor(mx-1), math.Floor(my-1), 2, 2, client.RGBA(0.95, 0.2, 0.15, 1))
				}
			}
			// Les points de passage, sous la flèche du joueur.
			pointsOnMap(x0, y0, half, cell, px, pz)
			// Le joueur : une flèche qui tourne avec son regard, le nord en haut de la carte.
			cx, cy := x0+size/2, y0+size/2
			heading, _ := client.Look()
			sin, cos := math.Sincos(heading * math.Pi / 180)
			arrow := [4][2]float64{{0, -4.5}, {3.2, 3.5}, {0, 1.6}, {-3.2, 3.5}}
			turn := func(k float64) (out [4][2]float64) {
				for i, p := range arrow {
					out[i] = [2]float64{cx + (p[0]*cos-p[1]*sin)*k, cy + (p[0]*sin+p[1]*cos)*k}
				}
				return
			}
			shadow := client.Black.Alpha(0.85)
			client.Quad(turn(1.45), [4]client.Color{shadow, shadow, shadow, shadow})
			client.Quad(turn(1), [4]client.Color{client.White, gold, gold, gold})
			// Le nord, au bord de la carte (en haut, sauf sur la Terre), et la position dessous.
			ns, nc := math.Sincos(client.North() * math.Pi / 180)
			bord := (size/2 - 4.5) / math.Max(math.Abs(ns), math.Abs(nc))
			nx, ny := cx+ns*bord, cy-nc*bord
			client.Rect(math.Floor(nx-4), math.Floor(ny-4.5), 8, 9, client.Black.Alpha(0.55))
			client.Text(math.Floor(nx-client.TextWidth("N")/2), math.Floor(ny-3.5), "N", client.RGBA(1, 0.35, 0.3, 1))
			below := 2 / t
			if client.Flag("coordonnees") {
				line := strconv.Itoa(int(math.Floor(px))) + " " + strconv.Itoa(int(math.Floor(py))) + " " + strconv.Itoa(int(math.Floor(pz)))
				tw := client.TextWidth(line)
				ly := y0 + size + 4
				// Les adresses de la Terre sont longues : la ligne reste sur l'écran.
				w, _ := client.Screen()
				lx := math.Max(math.Min(math.Floor(cx-tw/2), w-tw-4), 4)
				client.Rect(lx-3, ly, tw+6, 10, client.Shadow)
				client.Text(lx, ly+1.5, line, client.White)
				below = 14
			}
			if cave {
				tag := "grotte"
				client.Text(math.Floor(x0+size-client.TextWidth(tag)-2), y0+size-9, tag, client.RGBA(0.8, 0.8, 0.85, 0.9))
			}
			client.Reserve("droite", size+8/t, 0)
			client.Reserve("notifications", y0+size+below+4/t, 0)
			beacons(px, py, pz)
			drawList(px, py, pz)
		})
	})
}
