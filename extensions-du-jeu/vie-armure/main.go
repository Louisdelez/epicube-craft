// Vie et armure au-delà de 20 : la vie, l'absorption et l'armure tiennent chacune sur une rangée de dix, quelle que
// soit leur taille. Chaque tour de vingt points de plus recouvre le précédent d'une autre couleur, et « ×3 »
// s'écrit à gauche (Overflowing Bars).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Un cœur et une pièce d'armure de 9 × 9 : 1 le contour, 2 le dedans, 3 le reflet.
var heart = [81]byte{
	0, 1, 1, 0, 0, 0, 1, 1, 0,
	1, 3, 2, 1, 0, 1, 2, 2, 1,
	1, 3, 2, 2, 1, 2, 2, 2, 1,
	1, 2, 2, 2, 2, 2, 2, 2, 1,
	0, 1, 2, 2, 2, 2, 2, 1, 0,
	0, 0, 1, 2, 2, 2, 1, 0, 0,
	0, 0, 0, 1, 2, 1, 0, 0, 0,
	0, 0, 0, 0, 1, 0, 0, 0, 0,
	0, 0, 0, 0, 0, 0, 0, 0, 0,
}

var plate = [81]byte{
	0, 1, 1, 0, 0, 0, 1, 1, 0,
	1, 3, 2, 1, 1, 1, 2, 2, 1,
	1, 3, 2, 2, 2, 2, 2, 2, 1,
	0, 1, 2, 2, 2, 2, 2, 1, 0,
	0, 1, 3, 2, 2, 2, 2, 1, 0,
	0, 1, 2, 2, 2, 2, 2, 1, 0,
	0, 1, 2, 2, 2, 2, 2, 1, 0,
	0, 1, 1, 1, 1, 1, 1, 1, 0,
	0, 0, 0, 0, 0, 0, 0, 0, 0,
}

// Les couleurs des tours successifs.
var (
	lifeTurns  = []client.Color{client.RGBA(0.86, 0.12, 0.12, 1), client.RGBA(1, 0.5, 0.15, 1), client.RGBA(0.95, 0.85, 0.2, 1), client.RGBA(0.35, 0.85, 0.3, 1), client.RGBA(0.25, 0.75, 0.95, 1), client.RGBA(0.6, 0.35, 0.95, 1), client.RGBA(0.95, 0.4, 0.8, 1)}
	goldTurns  = []client.Color{client.RGBA(0.95, 0.75, 0.15, 1), client.RGBA(1, 0.92, 0.5, 1), client.RGBA(0.95, 0.6, 0.1, 1)}
	armorTurns = []client.Color{client.RGBA(0.78, 0.8, 0.85, 1), client.RGBA(0.35, 0.85, 0.9, 1), client.RGBA(0.45, 0.5, 0.95, 1), client.RGBA(0.75, 0.45, 0.95, 1)}
	empty      = client.RGBA(0.18, 0.06, 0.06, 0.85)
	ink        = client.RGBA(0.04, 0.02, 0.02, 1)
	shine      = client.RGBA(1, 1, 1, 0.55)
)

// La couleur d'un tour (les dernières se répètent).
func turn(c []client.Color, k int) client.Color { return c[min(k, len(c)-1)] }

// Les icônes déjà faites : elles reviennent d'une image à l'autre.
type iconKey struct {
	shape       *[81]byte
	fill        float64
	over, under client.Color
}

var icons = map[iconKey][]client.Color{}

// Les couleurs d'une icône : `under` pour ce qui n'est pas rempli (le tour d'avant, ou vide), `over` pour la part
// remplie, à moitié (la moitié gauche) ou pleine.
func icon(shape *[81]byte, fill float64, over, under client.Color) []client.Color {
	// Seuls comptent le plein, la moitié et le vide.
	switch {
	case fill >= 1:
		fill = 1
	case fill > 0:
		fill = 0.5
	default:
		fill = 0
	}
	key := iconKey{shape, fill, over, under}
	if c, ok := icons[key]; ok {
		return c
	}
	out := make([]client.Color, 81)
	defer func() { icons[key] = out }()
	for i, v := range shape {
		full := fill >= 1 || (fill > 0 && i%9 <= 4)
		in := under
		if full {
			in = over
		}
		switch v {
		case 1:
			out[i] = ink
		case 2:
			out[i] = in
		case 3:
			if full {
				out[i] = shine
			} else {
				out[i] = in
			}
		}
	}
	return out
}

// Une rangée de dix icônes pour `v` points (sur `top` au plus, en tours de 20) ; rend le nombre de tours.
func row(x, y, v, top float64, shape *[81]byte, colors []client.Color, poor client.Color) int {
	slots := 10
	if top < 20 {
		slots = max(int(math.Ceil(top/2)), 1)
	}
	k := 0
	if v > 0 {
		k = int(math.Ceil(v/20)) - 1
	}
	rest := v - float64(k)*20
	under := poor
	if k > 0 {
		under = turn(colors, k-1)
	}
	for i := 0; i < slots; i++ {
		fill := math.Max(0, math.Min(1, (rest-float64(i)*2)/2))
		client.Grid(x+float64(i)*8, y, 1, 1, 9, icon(shape, fill, turn(colors, k), under))
	}
	return k + 1
}

// Le nombre de tours à gauche de la rangée, et les points en chiffres.
func label(x, y float64, turns int, v float64, col client.Color) {
	text := ""
	if turns > 1 {
		text = "×" + strconv.Itoa(turns)
	}
	if client.Flag("nombre") && v > 20 {
		if text != "" {
			text += " "
		}
		text += strconv.Itoa(int(math.Ceil(v)))
	}
	if text == "" {
		return
	}
	tw := client.TextWidth(text)
	client.Text(x-tw-2+1, y+1+1, text, client.Black.Alpha(0.8))
	client.Text(x-tw-2, y+1, text, col)
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			// Créatif et spectateur n'ont ni vie ni armure à l'écran.
			if m := client.GameMode(); m == 1 || m == 3 {
				return
			}
			client.Hide("vie")
			client.Hide("armure")
			w, h := client.Screen()
			bx := math.Floor((w - 180) / 2)
			iy := h - 23 - 12
			hp, maxHP := client.Health()
			colors := lifeTurns
			for _, e := range client.Effects() {
				switch e.Name {
				case "Poison":
					colors = []client.Color{client.RGBA(0.45, 0.6, 0.2, 1)}
				case "Malediction tatari":
					colors = []client.Color{client.RGBA(0.2, 0.17, 0.15, 1)}
				}
			}
			turns := row(bx, iy, hp, maxHP, &heart, colors, empty)
			label(bx, iy, turns, hp, client.RGBA(1, 0.55, 0.5, 1))
			y := iy - 10
			if abs := client.Absorption(); abs > 0 {
				// Comme le jeu : autant de cœurs dorés qu'il y en a, sans cases vides.
				turns := row(bx, y, abs, math.Min(abs, 20), &heart, goldTurns, empty)
				label(bx, y, turns, abs, client.RGBA(1, 0.85, 0.4, 1))
				y -= 10
			}
			if pts, _ := client.ArmorPoints(); pts > 0 {
				turns := row(bx, y, pts, 20, &plate, armorTurns, client.RGBA(0.12, 0.12, 0.15, 0.8))
				label(bx, y, turns, pts, client.RGBA(0.8, 0.85, 0.95, 1))
			}
		})
	})
}
