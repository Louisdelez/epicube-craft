// Équipement : en bas à droite, l'armure portée (la tête en haut), puis l'objet tenu dans chaque main, avec
// l'usure qui leur reste, ou le nombre qu'on en porte. Ou bien, au choix, l'armure en ligne au-dessus de la barre
// rapide.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

type row struct {
	id    int
	text  string
	color client.Color
}

// La couleur d'une jauge d'usure : verte pleine, rouge vide.
func wear(k float64) client.Color {
	k = math.Max(0, math.Min(1, k))
	return client.RGBA(math.Min(2*(1-k), 1), math.Min(2*k, 1)*0.9+0.1, 0.25, 1)
}

func rowOf(it client.Item) row {
	if it.MaxWear > 0 {
		return row{it.ID, strconv.Itoa(it.Wear) + "/" + strconv.Itoa(it.MaxWear), wear(float64(it.Wear) / float64(it.MaxWear))}
	}
	return row{it.ID, strconv.Itoa(client.CountOf(it.ID)), client.White}
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			var rows []row
			for i := 1; i <= 4; i++ {
				if it, ok := client.Armor(i); ok {
					rows = append(rows, rowOf(it))
				}
			}
			armor := len(rows)
			if client.Flag("tenu") {
				if it, ok := client.Held(); ok {
					rows = append(rows, rowOf(it))
				}
				if it, ok := client.Offhand(); ok {
					rows = append(rows, rowOf(it))
				}
			}
			if len(rows) == 0 {
				return
			}
			if client.Flag("barre") {
				aboveBar(rows, armor)
				return
			}
			tw := 0.0
			for _, r := range rows {
				tw = math.Max(tw, client.TextWidth(r.text))
			}
			gh, gw := float64(len(rows))*18+6, tw+26
			w, h := client.Screen()
			x0, y0 := w-gw-2, h-gh-2
			client.Rect(x0, y0, gw, gh, client.Black.Alpha(0.35))
			for k, r := range rows {
				// Un petit écart entre l'armure et ce que l'on tient.
				y := y0 + 3 + float64(k)*18
				if armor > 0 && armor < len(rows) {
					if k >= armor {
						y += 4
					}
					y -= 4
				}
				y = math.Floor(y)
				ix := w - 2 - 19
				client.IconID(ix, y, 16, r.id)
				t := client.TextWidth(r.text)
				client.Text(math.Floor(ix-4-t+0.5), y+4.5, r.text, client.Black.Alpha(0.7))
				client.Text(math.Floor(ix-4-t), y+4, r.text, r.color)
			}
			client.Reserve("bas-droite", gh, gw)
		})
	})
}

// L'armure en ligne au-dessus de la barre rapide, à droite de la vie : chaque pièce avec une jauge d'usure dessous ;
// l'objet tenu à part, avec son usure ou son nombre (Immersive Armor HUD).
func aboveBar(rows []row, armor int) {
	w, h := client.Screen()
	bx := math.Floor((w + 180) / 2)
	y := h - 23 - 12 - 10 - 22
	// Les pièces d'armure de droite à gauche, au-dessus de la faim.
	for k := 0; k < armor; k++ {
		x := bx - 18 - float64(armor-1-k)*18
		client.Rect(x-1, y-1, 18, 20, client.Black.Alpha(0.3))
		client.IconID(x, y, 16, rows[k].id)
		client.Rect(x, y+17, 16, 1, client.Black.Alpha(0.7))
		client.Rect(x, y+17, 16, 1, rows[k].color)
	}
	// Ce que l'on tient, à droite de la barre rapide, avec son texte.
	for k, r := range rows[armor:] {
		x := bx + 8 + float64(k)*40
		yy := h - 21
		client.IconID(x, yy, 16, r.id)
		client.Text(x+18, yy+5, r.text, r.color)
	}
}
