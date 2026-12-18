// Barre d'armure détaillée : les points d'armure aux couleurs de leurs pièces (Detailed Armor Bar).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Une pièce d'armure de 9 × 9 : 1 le contour, 2 le dedans, 3 le reflet.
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

var (
	ink   = client.RGBA(0.05, 0.05, 0.07, 1)
	empty = client.RGBA(0.14, 0.14, 0.17, 0.8)
	shine = client.RGBA(1, 1, 1, 0.55)
)

// La couleur d'une matière, d'après le mot de la pièce.
func material(word string) client.Color {
	switch {
	case strings.HasSuffix(word, "_de_cuir") || word == "chapeau_kasa" || word == "sandales_waraji":
		return client.RGBA(0.62, 0.4, 0.24, 1)
	case strings.HasSuffix(word, "_de_bambou"):
		return client.RGBA(0.55, 0.72, 0.3, 1)
	case strings.HasSuffix(word, "_de_mailles"):
		return client.RGBA(0.55, 0.57, 0.62, 1)
	case strings.HasSuffix(word, "_de_fer"):
		return client.RGBA(0.86, 0.86, 0.88, 1)
	case strings.HasSuffix(word, "_d_or"):
		return client.RGBA(0.98, 0.82, 0.25, 1)
	case strings.HasSuffix(word, "_de_diamant"):
		return client.RGBA(0.35, 0.9, 0.88, 1)
	case strings.HasSuffix(word, "_de_tamahagane"):
		return client.RGBA(0.42, 0.46, 0.6, 1)
	case strings.HasSuffix(word, "_d_akagane"):
		return client.RGBA(0.85, 0.42, 0.25, 1)
	}
	return client.RGBA(0.45, 0.7, 0.45, 1)
}

type key struct{ left, right client.Color }

var icons = map[key][]client.Color{}

// Une icône dont la moitié gauche et la moitié droite ont chacune leur couleur (vide : transparente).
func icon(left, right client.Color) []client.Color {
	k := key{left, right}
	if c, ok := icons[k]; ok {
		return c
	}
	out := make([]client.Color, 81)
	for i, v := range plate {
		c := right
		if i%9 <= 4 {
			c = left
		}
		switch {
		case v == 1:
			out[i] = ink
		case c.A == 0:
			out[i] = empty
		case v == 3:
			out[i] = shine
		default:
			out[i] = c
		}
	}
	icons[k] = out
	return out
}

var ticks int

func init() {
	client.Start(func() {
		client.OnTick(func() { ticks++ })
		client.OnHUD(func() {
			if m := client.GameMode(); m == 1 || m == 3 {
				return
			}
			client.Hide("armure")
			total, toughness := client.ArmorPoints()
			if total <= 0 {
				return
			}
			// Les points de chaque pièce, de la tête aux pieds, mis bout à bout.
			var points []client.Color
			glint := client.Flag("scintille") && (ticks/3)%14 < 2
			for p := 1; p <= 4; p++ {
				it, ok := client.SheetAt("armure:" + strconv.Itoa(p))
				if !ok || it.Armor <= 0 {
					continue
				}
				c := material(it.Word)
				if len(it.Enchants) > 0 && glint {
					c = client.RGBA(math.Min(1, c.R+0.3), math.Min(1, c.G+0.2), math.Min(1, c.B+0.45), 1)
				}
				for k := 0; k < int(math.Round(it.Armor)); k++ {
					points = append(points, c)
				}
			}
			// Ce que les attributs ajoutent sans pièce (un effet, un mode) garde la couleur du fer.
			for len(points) < int(math.Round(total)) {
				points = append(points, client.RGBA(0.78, 0.8, 0.85, 1))
			}
			at := func(i int) client.Color {
				if i < len(points) && i < 20 {
					return points[i]
				}
				return client.Color{}
			}
			w, h := client.Screen()
			bx := math.Floor((w - 180) / 2)
			// Comme le jeu : au-dessus des rangées de cœurs (plus serrées quand il y en a beaucoup) et de l'absorption.
			_, maxHP := client.Health()
			rows := max(1, (int(math.Ceil(maxHP/2))+9)/10)
			spacing := math.Max(10-math.Max(float64(rows-2), 0), 3)
			lift := float64(rows-1) * spacing
			if client.Absorption() > 0 {
				lift += 10
			}
			y := h - 35 - 10 - lift
			for i := 0; i < 10; i++ {
				client.Grid(bx+float64(i)*8, y, 1, 1, 9, icon(at(2*i), at(2*i+1)))
			}
			x := bx + 82
			if total > 20 {
				t := "+" + strconv.Itoa(int(math.Round(total-20)))
				client.Text(x+1, y+2, t, client.Black.Alpha(0.8))
				client.Text(x, y+1, t, client.RGBA(0.8, 0.85, 0.95, 1))
				x += client.TextWidth(t) + 3
			}
			if client.Flag("robustesse") && toughness > 0 {
				t := "R " + strconv.FormatFloat(toughness, 'f', -1, 64)
				client.TextSize(x+0.5, y+2.5, 0.7, t, client.Black.Alpha(0.8))
				client.TextSize(x, y+2, 0.7, t, client.RGBA(0.55, 0.85, 1, 1))
			}
		})
	})
}
