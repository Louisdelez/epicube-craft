// Effets détaillés : en haut à droite (à gauche de la mini-carte), chaque effet a sa ligne : sa couleur, son nom
// et son niveau, le temps qui reste, et une barre qui se vide depuis la durée qu'il avait en arrivant ; les dix
// dernières secondes, le temps clignote (Status Effect Bars, Status Effect Timer).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var roman = []string{"", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"}

// La durée la plus longue vue pour chaque effet : la barre en part.
var longest = map[string]float64{}

var ticks float64

func clock(sec float64) string {
	if sec < 0 {
		return "∞"
	}
	s := int(math.Ceil(sec))
	if s >= 3600 {
		return strconv.Itoa(s/3600) + "h" + strconv.Itoa(s%3600/60/10) + strconv.Itoa(s%3600/60%10)
	}
	return strconv.Itoa(s/60) + ":" + strconv.Itoa(s%60/10) + strconv.Itoa(s%10)
}

func init() {
	client.Start(func() {
		client.OnTick(func() { ticks++ })
		client.OnHUD(func() {
			list := client.Effects()
			client.Hide("effets")
			if len(list) == 0 {
				longest = map[string]float64{}
				return
			}
			// Les bons d'abord, puis les néfastes.
			ordered := make([]client.Effect, 0, len(list))
			for _, good := range []bool{true, false} {
				for _, e := range list {
					if e.Good == good {
						ordered = append(ordered, e)
					}
				}
			}
			alive := map[string]bool{}
			width := 0.0
			for _, e := range ordered {
				alive[e.Name] = true
				if e.Seconds > longest[e.Name] {
					longest[e.Name] = e.Seconds
				}
				if client.Flag("noms") {
					width = math.Max(width, client.TextWidth(e.Name+" "+roman[min(e.Level, 10)]))
				}
			}
			for k := range longest {
				if !alive[k] {
					delete(longest, k)
				}
			}
			w, _ := client.Screen()
			space := client.Taken()
			lw := math.Max(width, 0) + 50
			x := w - space.Right - lw - 4
			// Sous le bouton « Amis », là où le jeu range ses ofuda.
			y := 30.0
			for _, e := range ordered {
				col := client.RGBA(float64(e.Color>>16&255)/255, float64(e.Color>>8&255)/255, float64(e.Color&255)/255, 1)
				lh := 12.0
				if client.Flag("barres") {
					lh = 14
				}
				client.Rect(x, y, lw, lh, client.Black.Alpha(0.5))
				client.Rect(x, y, 2, lh, col)
				client.Rect(x+5, y+2, 7, 7, col)
				client.Rect(x+5, y+2, 7, 1, client.White.Alpha(0.35))
				ink := client.White
				if !e.Good {
					ink = client.RGBA(1, 0.75, 0.7, 1)
				}
				if client.Flag("noms") {
					client.Text(x+15, y+2, e.Name+" "+roman[min(e.Level, 10)], ink)
				} else {
					client.Text(x+15, y+2, roman[min(e.Level, 10)], ink)
				}
				t := clock(e.Seconds)
				tc := client.RGBA(0.8, 0.82, 0.88, 1)
				if e.Seconds >= 0 && e.Seconds < 10 && math.Mod(ticks, 10) < 5 {
					tc = client.RGBA(1, 0.45, 0.4, 1)
				}
				client.Text(x+lw-client.TextWidth(t)-3, y+2, t, tc)
				if client.Flag("barres") {
					k := 1.0
					if e.Seconds >= 0 && longest[e.Name] > 0 {
						k = e.Seconds / longest[e.Name]
					}
					client.Rect(x+3, y+lh-3, lw-6, 1, client.Black.Alpha(0.6))
					client.Rect(x+3, y+lh-3, math.Floor((lw-6)*math.Max(0, math.Min(1, k))), 1, col)
				}
				y += lh + 1
			}
			client.Reserve("notifications", y+2, 0)
		})
	})
}
