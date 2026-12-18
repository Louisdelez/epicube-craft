// Visée : en haut au milieu, ce que l'on vise. Un bloc avec son icône, son nom, l'outil qui le mine et s'il se
// récolte avec ce que l'on tient ; une créature avec sa vie ; un joueur avec son nom.
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Les plantes qu'on peut ignorer (le réglage « Ignorer les plantes ») : l'herbe haute, les fleurs, les pousses.
var plants = []string{"herbe", "fleur", "fougere", "pousse", "buisson", "liane", "champignon", "roseau", "algue", "tulipe", "pissenlit", "coquelicot", "orchidee", "marguerite", "bleuet", "muguet", "rose", "lilas", "pivoine"}

func plant(word string) bool {
	for _, p := range plants {
		if strings.Contains(word, p) {
			return true
		}
	}
	return false
}

var (
	gold  = client.RGBA(0.95, 0.8, 0.35, 1)
	grey  = client.RGBA(0.7, 0.72, 0.78, 1)
	good  = client.RGBA(0.5, 1, 0.5, 1)
	bad   = client.RGBA(1, 0.45, 0.4, 1)
	red   = client.RGBA(0.85, 0.15, 0.15, 1)
	frame = client.RGBA(0.06, 0.05, 0.1, 0.78)
)

// Le mot de l'outil, et l'objet qui le montre.
var tools = map[string]string{"pioche": "pioche_en_fer", "hache": "hache_ono_en_fer", "pelle": "pelle_en_fer", "houe": "houe_kuwa_en_fer", "katana": "katana_en_fer"}

func number(v float64) string {
	if v == math.Floor(v) {
		return strconv.Itoa(int(v))
	}
	return strconv.FormatFloat(v, 'f', 1, 64)
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			t, ok := client.Target()
			if !ok || (t.Kind == "bloc" && client.Flag("plantes") && plant(t.Word)) {
				return
			}
			w, _ := client.Screen()
			title := t.Name
			var line string
			var lineColor client.Color
			switch t.Kind {
			case "bloc":
				if client.Flag("outil") && t.Tool != "" {
					if t.Harvest {
						line, lineColor = "Outil : "+t.Tool, good
					} else {
						line, lineColor = "Outil trop faible : "+t.Tool, bad
					}
				}
			case "joueur":
				line, lineColor = "Joueur", grey
			default:
				if t.MaxHP > 0 {
					line, lineColor = number(t.HP)+" / "+number(t.MaxHP)+" ♥", client.White
				}
			}
			// Le cadre : l'icône à gauche (un bloc), le nom, puis la ligne et la barre.
			lineW := client.TextWidth(line)
			if t.Kind == "bloc" && client.Flag("outil") && tools[t.Tool] != "" {
				lineW += 11
			}
			tw := math.Max(client.TextWidth(title), lineW)
			icon := t.Kind == "bloc"
			pad := 4.0
			left := pad
			if icon {
				left += 20
			}
			bw := math.Max(tw+left+pad, 90)
			bh := 15.0
			if line != "" {
				bh += 10
			}
			bar := t.Kind == "bloc" && t.Progress > 0 || t.Kind != "bloc" && t.Kind != "joueur" && t.MaxHP > 0
			if bar {
				bh += 4
			}
			x0 := math.Floor((w - bw) / 2)
			// Sous la boussole (et tout ce qui se range en haut), plus le décalage choisi.
			y0 := client.Taken().Top + client.Setting("decalage")
			client.Rect(x0, y0, bw, bh, frame)
			client.Rect(x0, y0, bw, 1, client.RGBA(0.42, 0.25, 0.75, 0.9))
			client.Rect(x0, y0+bh-1, bw, 1, client.RGBA(0.25, 0.15, 0.45, 0.9))
			if icon {
				client.Icon(x0+pad, y0+math.Floor((bh-16)/2), 16, t.Word)
			}
			client.Text(x0+left, y0+4, title, client.White)
			if line != "" {
				lx := x0 + left
				if t.Kind == "bloc" && client.Flag("outil") {
					if item, ok := tools[t.Tool]; ok {
						client.Icon(lx, y0+13, 9, item)
						lx += 11
					}
				}
				client.Text(lx, y0+14, line, lineColor)
			}
			if bar {
				k := t.Progress
				col := gold
				if t.Kind != "bloc" {
					k, col = t.HP/t.MaxHP, red
				}
				k = math.Max(0, math.Min(1, k))
				by := y0 + bh - 4
				client.Rect(x0+pad, by, bw-2*pad, 2, client.Black.Alpha(0.6))
				client.Rect(x0+pad, by, math.Floor((bw-2*pad)*k), 2, col)
			}
			client.Reserve("haut", y0+bh+2, 0)
		})
	})
}
