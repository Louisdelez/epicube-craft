// Monture : en selle, la vie de la monture se range au-dessus de la faim au lieu de la cacher, avec son nom, sa
// vitesse et la barre de saut au-dessus de l'expérience (Better Mount HUD).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Un cœur de 9 × 9 : 1 le contour, 2 le dedans, 3 le reflet.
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

type cacheKey struct {
	fill   float64
	inside client.Color
}

// Les cœurs déjà faits : ils reviennent d'une image à l'autre.
var cache = map[cacheKey][]client.Color{}

// Les couleurs d'un cœur plein, à moitié et vide (la moitié gauche seulement est pleine).
func heartColors(fill float64, inside client.Color) []client.Color {
	// Seuls comptent le plein, la moitié et le vide.
	switch {
	case fill >= 1:
		fill = 1
	case fill > 0:
		fill = 0.5
	default:
		fill = 0
	}
	key := cacheKey{fill, inside}
	if c, ok := cache[key]; ok {
		return c
	}
	out := make([]client.Color, 81)
	defer func() { cache[key] = out }()
	empty := client.RGBA(0.2, 0.05, 0.05, 0.85)
	for i, v := range heart {
		col := i % 9
		full := fill >= 1 || (fill > 0 && col <= 4)
		switch v {
		case 0:
			out[i] = client.Color{}
		case 1:
			out[i] = client.RGBA(0.05, 0.02, 0.02, 1)
		case 2:
			if full {
				out[i] = inside
			} else {
				out[i] = empty
			}
		case 3:
			if full {
				out[i] = client.RGBA(1, 0.85, 0.75, 1)
			} else {
				out[i] = empty
			}
		}
	}
	return out
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			m, ok := client.Mount()
			if !ok {
				return
			}
			client.Hide("monture")
			w, h := client.Screen()
			bx := math.Floor((w - 180) / 2)
			by := h - 23
			iy := by - 12
			// Au-dessus de la faim (à droite), autant de rangées de dix cœurs qu'il faut.
			hearts := 0
			if m.MaxHP > 0 {
				hearts = min(int(math.Ceil(m.MaxHP/2)), 30)
			}
			rows := (hearts + 9) / 10
			top := iy - 10
			// L'air sous l'eau occupe déjà la rangée au-dessus de la faim.
			if air, full := client.Air(); air < full {
				top -= 10
			}
			for k := 0; k < hearts; k++ {
				x := bx + 180 - 8 - float64(k%10)*8
				y := top - float64(k/10)*10
				fill := math.Max(0, math.Min(1, (m.HP-float64(k)*2)/2))
				client.Grid(x, y, 1, 1, 9, heartColors(fill, client.RGBA(1, 0.62, 0.3, 1)))
			}
			// Le nom et la vitesse au-dessus des cœurs.
			name := m.Name
			if m.MaxHP > 0 {
				name += "  " + strconv.FormatFloat(m.HP, 'f', 0, 64) + "/" + strconv.FormatFloat(m.MaxHP, 'f', 0, 64)
			}
			if client.Flag("vitesse") {
				vx, _, vz := client.Motion()
				name += "  " + strconv.FormatFloat(math.Hypot(vx, vz), 'f', 1, 64) + " blocs/s"
			}
			ny := top - float64(max(rows-1, 0))*10 - 11
			if hearts == 0 {
				ny = top
			}
			nw := client.TextWidth(name)
			nx := bx + 180 - nw
			client.Rect(nx-2, ny-1, nw+4, 10, client.Shadow)
			client.Text(nx, ny, name, client.RGBA(1, 0.85, 0.6, 1))
			// La barre de saut, debout contre la barre rapide à gauche : l'expérience garde sa place.
			if m.Jump >= 0 {
				jx := bx - 6
				client.Rect(jx, by, 3, 20, client.RGBA(0.08, 0.05, 0.04, 0.8))
				fill := math.Floor(20 * math.Max(0, math.Min(1, m.Jump)))
				client.Rect(jx, by+20-fill, 3, fill, client.RGBA(1, 0.62, 0.2, 1))
			}
		})
	})
}
