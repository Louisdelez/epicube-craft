// Faim détaillée : la saturation et l'épuisement sur la barre de faim, ce que rendra la nourriture tenue, et ce que
// rend chaque nourriture dans son info-bulle (AppleSkin).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Un onigiri de 9 × 9 : 1 le contour, 2 le riz, 3 la feuille de nori.
var onigiri = [81]byte{
	0, 0, 0, 0, 1, 0, 0, 0, 0,
	0, 0, 0, 1, 2, 1, 0, 0, 0,
	0, 0, 1, 2, 2, 2, 1, 0, 0,
	0, 0, 1, 2, 2, 2, 1, 0, 0,
	0, 1, 2, 2, 2, 2, 2, 1, 0,
	0, 1, 2, 3, 3, 3, 2, 1, 0,
	1, 2, 3, 3, 3, 3, 3, 2, 1,
	1, 2, 3, 3, 3, 3, 3, 2, 1,
	0, 1, 1, 1, 1, 1, 1, 1, 0,
}

var (
	ink      = client.RGBA(0.06, 0.05, 0.04, 1)
	rice     = client.RGBA(0.97, 0.96, 0.9, 1)
	nori     = client.RGBA(0.12, 0.22, 0.13, 1)
	riceSick = client.RGBA(0.72, 0.84, 0.45, 1)
	noriSick = client.RGBA(0.3, 0.4, 0.15, 1)
	hollow   = client.RGBA(0.22, 0.19, 0.17, 0.85)
	gold     = client.RGBA(1, 0.82, 0.2, 1)
)

type iconKey struct {
	fill      float64
	sick, sat bool
	alpha     float64
}

var icons = map[iconKey][]client.Color{}

// Les couleurs d'un onigiri : vide, à moitié (la moitié droite, comme le jeu) ou plein ; `sat` n'en garde que le
// contour, en or.
func icon(k iconKey) []client.Color {
	if c, ok := icons[k]; ok {
		return c
	}
	out := make([]client.Color, 81)
	for i, v := range onigiri {
		full := k.fill >= 1 || (k.fill > 0 && i%9 >= 4)
		if k.sat {
			if v == 1 && full {
				out[i] = gold.Alpha(k.alpha)
			}
			continue
		}
		r, n := hollow, hollow
		if full {
			r, n = rice, nori
			if k.sick {
				r, n = riceSick, noriSick
			}
		}
		switch v {
		case 1:
			out[i] = ink.Alpha(k.alpha)
		case 2:
			out[i] = r.Alpha(r.A * k.alpha)
		case 3:
			out[i] = n.Alpha(n.A * k.alpha)
		}
	}
	icons[k] = out
	return out
}

// Plein, moitié ou vide.
func step(v float64) float64 {
	switch {
	case v >= 1:
		return 1
	case v > 0:
		return 0.5
	}
	return 0
}

var ticks int

func num(v float64) string {
	s := strconv.FormatFloat(v, 'f', 1, 64)
	s = strings.TrimSuffix(s, ".0")
	return strings.Replace(s, ".", ",", 1)
}

func init() {
	client.Start(func() {
		client.OnTick(func() { ticks++ })
		client.OnHUD(func() {
			if m := client.GameMode(); m == 1 || m == 3 {
				return
			}
			// En selle sur une monture vivante, ses cœurs prennent la place de la faim.
			if s, ok := client.Mount(); ok && s.HP >= 0 {
				return
			}
			client.Hide("faim")
			// Par-dessus le HUD du jeu : le trait de l'épuisement longe le cadre de la barre rapide.
			client.Above()
			w, h := client.Screen()
			bx := math.Floor((w - 180) / 2)
			y := h - 35
			food := client.Food()
			sat, exh := client.Satiety()
			sick := false
			for _, e := range client.Effects() {
				if e.Name == "Faim" {
					sick = true
				}
			}
			// La nourriture tenue : ce qu'elle rendra clignote.
			gain, satGain := 0.0, 0.0
			if client.Flag("apercu") {
				if it, ok := client.SheetAt("main"); ok && it.IsFood() {
					gain, satGain = it.Food, it.Saturation
				}
			}
			blink := 0.55 + 0.3*math.Sin(float64(ticks)*0.35)
			x := func(i int) float64 { return bx + 172 - float64(i)*8 }
			for i := 0; i < 10; i++ {
				fill := step((food - float64(i)*2) / 2)
				client.Grid(x(i), y, 1, 1, 9, icon(iconKey{fill: 0, alpha: 1}))
				if fill > 0 {
					client.Grid(x(i), y, 1, 1, 9, icon(iconKey{fill: fill, sick: sick, alpha: 1}))
				}
				if gain > 0 {
					after := step((math.Min(20, food+gain) - float64(i)*2) / 2)
					if after > fill {
						client.Grid(x(i), y, 1, 1, 9, icon(iconKey{fill: after, sick: sick, alpha: math.Round(blink*10) / 10}))
					}
				}
			}
			// L'épuisement : un trait sous la barre, qui part de la droite ; plein, un point de saturation (ou de faim)
			// s'en va.
			if client.Flag("epuisement") && exh > 0 {
				k := math.Min(exh/4, 1)
				client.Rect(bx+101, y+9, 80, 1, client.Black.Alpha(0.45))
				client.Rect(bx+181-math.Max(1, math.Round(80*k)), y+9, math.Max(1, math.Round(80*k)), 1, client.RGBA(1, 0.62, 0.25, 0.95))
			}
			if client.Flag("saturation") {
				// La saturation ne dépasse jamais la faim : un liseré doré sur les onigiris qu'elle couvre.
				shown := sat
				if gain > 0 {
					shown = math.Min(math.Min(20, food+gain), sat+satGain)
				}
				for i := 0; i < 10; i++ {
					fill := step((shown - float64(i)*2) / 2)
					if fill == 0 {
						break
					}
					a := 1.0
					if gain > 0 && (sat-float64(i)*2) < 2 {
						a = math.Round(blink*10) / 10
					}
					client.Grid(x(i), y, 1, 1, 9, icon(iconKey{fill: fill, sat: true, alpha: a}))
				}
			}
		})
		client.OnTooltip(func(where string) {
			if !client.Flag("bulle") {
				return
			}
			it, ok := client.SheetAt(where)
			if !ok || !it.IsFood() {
				return
			}
			client.Tip("§6Faim +" + num(it.Food) + "  §eSaturation +" + num(it.Saturation))
			for _, e := range it.FoodEffects {
				line := "§9" + e.Name
				if e.Level > 1 {
					line += " " + strconv.Itoa(e.Level)
				}
				line += " (" + num(e.Seconds) + " s"
				if e.Chance < 1 {
					line += ", " + strconv.Itoa(int(math.Round(e.Chance*100))) + " %"
				}
				client.Tip(line + ")")
			}
		})
	})
}
