// Objets nouveaux : une étoile sur les objets que le joueur porte pour la première fois de la partie, jusqu'à ce
// qu'il les survole (Item Highlighter).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	ticks int
	seen  = map[int]bool{} // ce que le joueur a déjà porté
	fresh = map[int]bool{} // ce qu'il n'a pas encore regardé
)

// Une petite étoile de 5 × 5 qui palpite.
var star = []byte{
	0, 0, 1, 0, 0,
	0, 1, 1, 1, 0,
	1, 1, 1, 1, 1,
	0, 1, 1, 1, 0,
	0, 1, 0, 1, 0,
}

func mark(x, y float64) {
	a := 0.75 + 0.25*math.Sin(float64(ticks)*0.3)
	cols := make([]client.Color, len(star))
	for i, v := range star {
		if v == 1 {
			cols[i] = client.RGBA(1, 0.88, 0.25, math.Round(a*10)/10)
		}
	}
	client.Rect(x, y, 5, 5, client.Black.Alpha(0.35))
	client.Grid(x, y, 1, 1, 5, cols)
}

// Tout ce que porte le joueur.
func carried() []int {
	var out []int
	for i := 0; i < 36; i++ {
		if it, ok := client.Slot(i); ok {
			out = append(out, it.ID)
		}
	}
	for p := 1; p <= 4; p++ {
		if it, ok := client.Armor(p); ok {
			out = append(out, it.ID)
		}
	}
	if it, ok := client.Offhand(); ok {
		out = append(out, it.ID)
	}
	return out
}

func init() {
	client.Start(func() {
		client.OnTick(func() {
			ticks++
			// Les deux premières secondes, l'inventaire arrive du serveur : rien n'y est nouveau.
			// Deux fois par seconde, ce que le joueur porte : ramassé, fabriqué, sorti d'un coffre ou reçu. Les deux
			// premières secondes, l'inventaire arrive du serveur : rien n'y est nouveau.
			if ticks%10 != 0 && ticks > 40 {
				return
			}
			for _, id := range carried() {
				if !seen[id] && ticks > 40 {
					fresh[id] = true
				}
				seen[id] = true
			}
		})
		client.OnWindowDraw(func() {
			if len(fresh) == 0 {
				return
			}
			hover, _, _, _, hovering := client.Hover()
			for _, s := range client.Slots() {
				if !strings.HasPrefix(s.Where, "slot:") {
					continue
				}
				i, _ := strconv.Atoi(s.Where[5:])
				it, ok := client.Slot(i)
				if !ok || !fresh[it.ID] {
					continue
				}
				if hovering && hover == s.Where {
					delete(fresh, it.ID)
					continue
				}
				mark(s.X+1, s.Y+1)
			}
		})
		client.OnHUD(func() {
			if len(fresh) == 0 || !client.Flag("barre") || client.GameMode() == 3 {
				return
			}
			if k, _ := client.Window(); k != "" {
				return
			}
			w, h := client.Screen()
			bx := math.Floor((w - 180) / 2)
			client.Above()
			for i := 0; i < 9; i++ {
				if it, ok := client.Slot(i); ok && fresh[it.ID] {
					mark(bx+float64(i)*20+3, h-23+3)
				}
			}
		})
	})
}
