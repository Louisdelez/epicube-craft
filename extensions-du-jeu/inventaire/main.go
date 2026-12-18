// Inventaire à l'écran : les 27 cases du sac, toujours visibles en petit, au-dessus de la barre rapide (ou en bas à
// gauche, sous le chat), avec le nombre de chaque pile et l'usure des outils (InventoryHUD+).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const cell = 14.0

func wear(k float64) client.Color {
	k = math.Max(0, math.Min(1, k))
	return client.RGBA(math.Min(2*(1-k), 1), math.Min(2*k, 1)*0.9+0.1, 0.25, 1)
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			w, h := client.Screen()
			gw, gh := 9*cell+2, 3*cell+2
			x0, y0 := 2.0, h-gh-2
			if client.Flag("barre") {
				// Assez haut pour laisser la vie, la faim et l'armure en dessous.
				x0, y0 = math.Floor((w-gw)/2), h-23-45-gh
			}
			any := false
			for i := 9; i < 36; i++ {
				if _, ok := client.Slot(i); ok {
					any = true
					break
				}
			}
			if !any && !client.Flag("vides") {
				return
			}
			client.Rect(x0, y0, gw, gh, client.Black.Alpha(client.Setting("opacite")))
			for i := 9; i < 36; i++ {
				k := i - 9
				x, y := x0+1+float64(k%9)*cell, y0+1+float64(k/9)*cell
				if client.Flag("vides") {
					client.Rect(x+1, y+1, cell-2, cell-2, client.White.Alpha(0.07))
				}
				it, ok := client.Slot(i)
				if !ok {
					continue
				}
				client.IconID(x+1, y+1, 12, it.ID)
				if it.MaxWear > 0 && it.Wear < it.MaxWear {
					k := float64(it.Wear) / float64(it.MaxWear)
					client.Rect(x+2, y+cell-3, 10, 1, client.Black)
					client.Rect(x+2, y+cell-3, math.Max(1, math.Floor(10*k)), 1, wear(k))
				} else if it.Count > 1 {
					n := strconv.Itoa(it.Count)
					tw := client.TextWidth(n) * 0.5
					client.TextSize(x+cell-tw-0.5, y+cell-4.5, 0.5, n, client.Black)
					client.TextSize(x+cell-tw-1, y+cell-5, 0.5, n, client.White)
				}
			}
		})
	})
}
