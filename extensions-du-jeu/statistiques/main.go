// Statistiques : le carnet du joueur dans une fenêtre triable, avec une recherche (Stats Plus, Better Stats).
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	pw, ph = 360.0, 230.0
	row    = 12.0
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
)

var (
	open   bool
	tab    int // 0 général, 1 objets, 2 créatures
	search string
	scroll int
	sortBy = 0
	desc   bool
	stats  client.Stats
	ready  bool
	frames int
	hits   []hit
)

type hit struct {
	x, y, w, h float64
	do         func(int)
}

func area(x, y, w, h float64, do func(int)) { hits = append(hits, hit{x, y, w, h, do}) }

func inside(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

// À droite de `x`.
func right(x, y float64, t string, c client.Color) { say(x-client.TextWidth(t), y, t, c) }

func fold(s string) string {
	r := strings.NewReplacer("à", "a", "â", "a", "é", "e", "è", "e", "ê", "e", "ë", "e", "î", "i", "ï", "i", "ô", "o", "ō", "o", "ù", "u", "û", "u", "ū", "u", "ç", "c")
	return r.Replace(strings.ToLower(s))
}

func button(x, y float64, label string, on bool, do func(int)) float64 {
	w := client.TextWidth(label) + 8
	mx, my := client.Mouse()
	bg := client.RGBA(0.2, 0.18, 0.24, 1)
	if on {
		bg = client.RGBA(0.45, 0.3, 0.15, 1)
	}
	if inside(mx, my, x, y, w, 12) {
		bg = client.RGBA(bg.R+0.12, bg.G+0.12, bg.B+0.12, 1)
	}
	client.Rect(x, y, w, 12, bg)
	say(x+4, y+2, label, client.White)
	area(x, y, w, 12, do)
	return w
}

// Un nombre lisible : 12 345.
func count(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + " " + s[i:]
	}
	return s
}

func match(name string) bool {
	q := fold(strings.TrimSpace(search))
	return q == "" || strings.Contains(fold(name), q)
}

// Un en-tête de colonne qui trie : clic une fois du plus grand au plus petit, une seconde fois l'inverse.
func header(x, y float64, label string, col int, alignRight bool) {
	c := dim
	mark := ""
	if sortBy == col {
		c = golden
		mark = map[bool]string{true: " v", false: " ^"}[desc]
	}
	t := label + mark
	w := client.TextWidth(t)
	if alignRight {
		x -= w
	}
	say(x, y, t, c)
	area(x-2, y-2, w+4, 12, func(int) {
		if sortBy == col {
			desc = !desc
		} else {
			sortBy, desc = col, col != 0
		}
		scroll = 0
	})
}

func less(a, b string, x, y int) bool {
	if sortBy == 0 {
		if desc {
			return fold(a) > fold(b)
		}
		return fold(a) < fold(b)
	}
	if x != y {
		if desc {
			return x > y
		}
		return x < y
	}
	return fold(a) < fold(b)
}

func init() {
	client.Start(func() {
		client.OnKey(func(key string) {
			if open {
				if key == "Backspace" {
					if r := []rune(search); len(r) > 0 {
						search = string(r[:len(r)-1])
						scroll = 0
					}
				}
				return
			}
			if key == "KeyK" {
				if k, _ := client.Window(); k != "" {
					return
				}
				client.OpenScreen()
				open = true
				client.Ask("statistiques")
				stats, ready = client.GetStats()
			}
		})
		client.OnText(func(t string) {
			for _, r := range t {
				if unicode.IsPrint(r) && len([]rune(search)) < 24 {
					search += string(r)
				}
			}
			scroll = 0
		})
		client.OnWheel(func(dy float64) { scroll -= int(math.Copysign(2, dy)) })
		client.OnClick(func(x, y float64, b int) {
			for i := len(hits) - 1; i >= 0; i-- {
				if h := hits[i]; inside(x, y, h.x, h.y, h.w, h.h) {
					h.do(b)
					return
				}
			}
		})
		client.OnClose(func() { open = false })
		client.OnHUD(func() {
			if !open {
				return
			}
			frames++
			if !ready || frames%40 == 0 {
				if s, ok := client.GetStats(); ok {
					stats, ready = s, true
				}
			}
			hits = hits[:0]
			w, h := client.Screen()
			client.Rect(0, 0, w, h, client.Black.Alpha(0.35))
			px, py := math.Floor((w-pw)/2), math.Floor((h-ph)/2)
			client.Rect(px-1, py-1, pw+2, ph+2, edge)
			client.Rect(px, py, pw, ph, panel)
			say(px+6, py+5, "Statistiques", golden)
			button(px+pw-18, py+3, "×", false, func(int) {
				client.CloseScreen()
				open = false
			})
			if !ready {
				say(px+10, py+40, "Le carnet arrive du serveur...", dim)
				return
			}
			x := px + 6
			for i, name := range []string{"Général", "Objets", "Créatures"} {
				i := i
				x += button(x, py+18, name, tab == i, func(int) {
					if tab != i {
						tab, scroll, sortBy, desc = i, 0, 0, false
					}
				}) + 2
			}
			sx := px + pw - 136
			client.Rect(sx, py+18, 130, 12, client.Black.Alpha(0.6))
			caret := ""
			if (frames/30)%2 == 0 {
				caret = "_"
			}
			if search == "" {
				say(sx+3, py+20, "Chercher..."+caret, dim)
			} else {
				say(sx+3, py+20, search+caret, client.White)
			}
			hy, top := py+36, py+50
			rows := int(math.Floor((ph - 56) / float64(row)))
			edgeX := px + pw - 8
			n := 0
			line := func(k int) (float64, bool) {
				if k < scroll || k >= scroll+rows {
					return 0, false
				}
				y := top + float64(k-scroll)*row
				if k%2 == 0 {
					client.Rect(px+4, y-2, pw-8, row, client.White.Alpha(0.04))
				}
				return y, true
			}
			switch tab {
			case 0:
				header(px+8, hy, "Statistique", 0, false)
				header(edgeX, hy, "Valeur", 1, true)
				list := make([]client.StatLine, 0, len(stats.General))
				for _, s := range stats.General {
					if match(s.Label) {
						list = append(list, s)
					}
				}
				sort.SliceStable(list, func(i, j int) bool {
					if sortBy == 0 {
						return less(list[i].Label, list[j].Label, 0, 0)
					}
					if desc {
						return list[i].Value > list[j].Value
					}
					return list[i].Value < list[j].Value
				})
				n = len(list)
				scroll = max(0, min(scroll, n-rows))
				for k, s := range list {
					if y, ok := line(k); ok {
						say(px+8, y, s.Label, client.White)
						right(edgeX, y, s.Text, golden)
					}
				}
			case 1:
				cols := []string{"Minés", "Fabr.", "Util.", "Usés", "Ram.", "Jetés"}
				header(px+8, hy, "Objet", 0, false)
				for c, name := range cols {
					header(edgeX-float64(5-c)*36, hy, name, c+1, true)
				}
				list := make([]client.ItemStat, 0, len(stats.Items))
				for _, s := range stats.Items {
					if match(s.Name) {
						list = append(list, s)
					}
				}
				val := func(s client.ItemStat) int {
					return [...]int{0, s.Mined, s.Crafted, s.Used, s.Broken, s.Picked, s.Dropped}[sortBy]
				}
				sort.SliceStable(list, func(i, j int) bool { return less(list[i].Name, list[j].Name, val(list[i]), val(list[j])) })
				n = len(list)
				scroll = max(0, min(scroll, n-rows))
				for k, s := range list {
					if y, ok := line(k); ok {
						client.IconID(px+8, y-1, 10, s.ID)
						name := s.Name
						for client.TextWidth(name) > 128 && len([]rune(name)) > 3 {
							name = string([]rune(name)[:len([]rune(name))-1])
						}
						say(px+21, y, name, client.White)
						for c, v := range []int{s.Mined, s.Crafted, s.Used, s.Broken, s.Picked, s.Dropped} {
							t, col := count(v), client.White
							if v == 0 {
								t, col = "-", dim
							}
							right(edgeX-float64(5-c)*36, y, t, col)
						}
					}
				}
			case 2:
				header(px+8, hy, "Créature", 0, false)
				header(edgeX-70, hy, "Tuées", 1, true)
				header(edgeX, hy, "T'ont tué", 2, true)
				list := make([]client.MobStat, 0, len(stats.Mobs))
				for _, s := range stats.Mobs {
					if match(s.Name) {
						list = append(list, s)
					}
				}
				val := func(s client.MobStat) int { return [...]int{0, s.Killed, s.Killer}[min(sortBy, 2)] }
				sort.SliceStable(list, func(i, j int) bool { return less(list[i].Name, list[j].Name, val(list[i]), val(list[j])) })
				n = len(list)
				scroll = max(0, min(scroll, n-rows))
				for k, s := range list {
					if y, ok := line(k); ok {
						say(px+8, y, s.Name, client.White)
						right(edgeX-70, y, count(s.Killed), client.White)
						right(edgeX, y, count(s.Killer), client.RGBA(1, 0.5, 0.45, 1))
					}
				}
			}
			if n == 0 {
				say(px+10, top, "Rien à montrer pour l'instant.", dim)
			} else if n > rows {
				hgt := float64(rows) * row
				client.Rect(px+pw-4, top-2, 2, hgt, client.Black.Alpha(0.5))
				client.Rect(px+pw-4, top-2+hgt*float64(scroll)/float64(n), 2, math.Max(6, hgt*float64(rows)/float64(n)), dim)
			}
		})
	})
}
