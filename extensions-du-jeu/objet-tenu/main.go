// Objet tenu : les enchantements de l'objet en main, au-dessus de la barre rapide, quand il change (Held Item
// Tooltips).
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var roman = []string{"", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"}

var (
	ticks, since int
	last         string
	lines        []line
)

type line struct {
	text  string
	color client.Color
}

func init() {
	client.Start(func() {
		client.OnTick(func() { ticks++ })
		client.OnHUD(func() {
			if client.GameMode() == 3 {
				return
			}
			it, ok := client.SheetAt("main")
			key := ""
			if ok {
				key = it.Word + "|" + it.Name + "|" + string(rune('0'+client.Selected()))
				for _, e := range it.Enchants {
					key += "|" + e.Name
				}
			}
			if key != last {
				last, since = key, ticks
				lines = lines[:0]
				for _, e := range it.Enchants {
					t := e.Name
					if e.MaxLevel > 1 && e.Level < len(roman) {
						t += " " + roman[e.Level]
					}
					c := client.RGBA(0.6, 0.65, 1, 1)
					if e.Curse {
						c = client.RGBA(1, 0.4, 0.35, 1)
					}
					lines = append(lines, line{t, c})
				}
			}
			if len(lines) == 0 {
				return
			}
			left := client.Setting("duree") - float64(ticks-since)/20
			if left <= 0 {
				return
			}
			a := math.Min(1, left/0.5)
			w, h := client.Screen()
			// Le nom de l'objet s'écrit à h - 49 : les enchantements montent au-dessus, le premier le plus près.
			shown := min(len(lines), 4)
			for k := 0; k < shown; k++ {
				t := lines[k].text
				if k == 3 && len(lines) > 4 {
					t = "..."
				}
				tw := client.TextWidth(t)
				y := h - 60 - float64(k)*10
				client.Text(math.Floor((w-tw)/2)+1, y+1, t, client.Black.Alpha(0.8*a))
				client.Text(math.Floor((w-tw)/2), y, t, lines[k].color.Alpha(a))
			}
		})
	})
}
