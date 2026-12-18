// Usure en chiffres : l'usure qui reste, écrite sur la case des objets qui s'usent (Durability Viewer).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Vert neuf, jaune à moitié, rouge presque cassé.
func tint(k float64) client.Color {
	k = math.Max(0, math.Min(1, k))
	return client.RGBA(math.Min(2*(1-k), 1), math.Min(2*k, 1)*0.9+0.1, 0.25, 1)
}

func label(left, top int) string {
	if client.Flag("pourcent") {
		return strconv.Itoa(int(math.Round(100*float64(left)/float64(top)))) + "%"
	}
	return strconv.Itoa(left)
}

// Le chiffre en petit, en haut à gauche d'une case de `size` points.
func mark(x, y, size float64, left, top int) {
	if top <= 0 {
		return
	}
	t := label(left, top)
	k := 0.5
	if size >= 18 {
		k = 0.6
	}
	tw := client.TextWidth(t) * k
	tx := math.Min(x+1, x+size-tw-1)
	client.TextSize(tx+0.5, y+1.5, k, t, client.Black)
	client.TextSize(tx, y+1, k, t, tint(float64(left)/float64(top)))
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			if !client.Flag("barre") || client.GameMode() == 3 {
				return
			}
			w, h := client.Screen()
			bx, by := math.Floor((w-180)/2), h-23
			client.Above()
			for i := 0; i < 9; i++ {
				if it, ok := client.Slot(i); ok && it.MaxWear > 0 {
					mark(bx+float64(i)*20+2, by+2, 16, it.Wear, it.MaxWear)
				}
			}
		})
		client.OnWindowDraw(func() {
			if !client.Flag("ecrans") {
				return
			}
			for _, s := range client.Slots() {
				if it, ok := client.SheetAt(s.Where); ok && it.MaxDurability > 0 {
					mark(s.X, s.Y, s.Size, it.Durability, it.MaxDurability)
				}
			}
		})
		client.OnTooltip(func(where string) {
			it, ok := client.SheetAt(where)
			if !ok || it.MaxDurability <= 0 {
				return
			}
			k := float64(it.Durability) / float64(it.MaxDurability)
			col := "§a"
			if k < 0.25 {
				col = "§c"
			} else if k < 0.5 {
				col = "§e"
			}
			client.Tip("§7Usure : " + col + strconv.Itoa(it.Durability) + " §7/ " + strconv.Itoa(it.MaxDurability) + " (" + strconv.Itoa(int(math.Round(100*k))) + " %)")
		})
	})
}
