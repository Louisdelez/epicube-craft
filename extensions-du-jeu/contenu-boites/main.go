// Contenu des boîtes : les objets d'une bourse ou d'un jūbako en icônes, au survol (Shulker Box Tooltip).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const cell = 18.0

var (
	panel = client.RGBA(0.09, 0.07, 0.12, 0.94)
	edge  = client.RGBA(0.36, 0.2, 0.55, 1)
	well  = client.RGBA(1, 1, 1, 0.06)
)

// La grille des objets, son coin haut-gauche en (x, y) ; rend sa largeur et sa hauteur.
func size(n int) (float64, float64) {
	cols := min(n, 9)
	rows := (n + 8) / 9
	return float64(cols)*cell + 6, float64(rows)*cell + 6
}

func grid(x, y float64, items []client.Content) {
	gw, gh := size(len(items))
	client.Rect(x-1, y-1, gw+2, gh+2, edge)
	client.Rect(x, y, gw, gh, panel)
	for i, c := range items {
		cx, cy := x+3+float64(i%9)*cell, y+3+float64(i/9)*cell
		client.Rect(cx+1, cy+1, cell-2, cell-2, well)
		client.IconID(cx+1, cy+1, 16, c.ID)
		if c.Count > 1 {
			t := strconv.Itoa(c.Count)
			tw := client.TextWidth(t)
			client.Text(cx+cell-tw, cy+cell-7, t, client.Black)
			client.Text(cx+cell-tw-1, cy+cell-8, t, client.White)
		}
	}
}

func init() {
	client.Start(func() {
		client.OnWindowDraw(func() {
			_, sx, sy, sz, ok := client.Hover()
			if !ok {
				return
			}
			it, has := client.SheetAt("survol")
			if !has || len(it.Contents) == 0 {
				return
			}
			w, _ := client.Screen()
			gw, gh := size(len(it.Contents))
			// Au-dessus de la case, l'info-bulle du jeu restant à droite de la souris.
			x := math.Max(2, math.Min(sx+sz/2-gw/2, w-gw-2))
			y := sy - gh - 4
			if y < 2 {
				y = sy + sz + 4
			}
			grid(x, y, it.Contents)
		})
		client.OnTooltip(func(where string) {
			it, ok := client.SheetAt(where)
			if !ok || len(it.Contents) == 0 {
				return
			}
			n := 0
			for _, c := range it.Contents {
				n += c.Count
			}
			client.Tip("§7Contient " + strconv.Itoa(n) + " objet" + map[bool]string{true: "s", false: ""}[n > 1])
		})
		client.OnHUD(func() {
			if !client.Flag("main") {
				return
			}
			if k, _ := client.Window(); k != "" {
				return
			}
			it, ok := client.SheetAt("main")
			if !ok || len(it.Contents) == 0 {
				return
			}
			w, h := client.Screen()
			gw, gh := size(len(it.Contents))
			grid(math.Floor((w-gw)/2), h-23-48-gh, it.Contents)
		})
	})
}
