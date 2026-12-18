// La liste des points de passage, dans sa fenêtre : les montrer ou les cacher, les renommer, les effacer (un
// second clic le confirme), en ajouter un là où l'on est. Le point de la mort est en tête.
package main

import (
	"math"
	"strconv"
	"strings"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

const (
	lw, lh  = 480.0, 240.0
	lrow    = 14.0
	maxName = 24
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
)

var (
	listOpen   bool
	editing    = -1 // le numéro du point qu'on renomme ; -1 : aucun
	editBuf    string
	confirm    = -2 // le numéro du point dont l'effacement attend un second clic (0 : la mort) ; -2 : aucun
	wasConfirm = -2
	listScroll int
	frames     int
	hits       []hit
)

type hit struct {
	x, y, w, h float64
	do         func()
}

func area(x, y, w, h float64, do func()) { hits = append(hits, hit{x, y, w, h, do}) }

func within(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

// button dessine un bouton à partir de x ; il rend sa largeur.
func button(x, y float64, label string, bg client.Color, do func()) float64 {
	w := client.TextWidth(label) + 8
	mx, my := client.Mouse()
	if within(mx, my, x, y, w, 12) {
		bg = client.RGBA(bg.R+0.12, bg.G+0.12, bg.B+0.12, 1)
	}
	client.Rect(x, y, w, 12, bg)
	say(x+4, y+2, label, client.White)
	area(x, y, w, 12, do)
	return w
}

// rbutton dessine un bouton qui finit en x ; il rend son bord gauche.
func rbutton(x, y float64, label string, bg client.Color, do func()) float64 {
	w := client.TextWidth(label) + 8
	button(x-w, y, label, bg, do)
	return x - w
}

var (
	plain = client.RGBA(0.2, 0.18, 0.24, 1)
	green = client.RGBA(0.18, 0.4, 0.22, 1)
	red   = client.RGBA(0.55, 0.15, 0.12, 1)
)

// byN rend le point de ce numéro (0 : la mort), ou nil.
func byN(n int) *point {
	if n == 0 {
		if hasDeath {
			return &death
		}
		return nil
	}
	for i := range points {
		if points[i].n == n {
			return &points[i]
		}
	}
	return nil
}

func openList() {
	listOpen, editing, confirm, listScroll = true, -1, -2, 0
	client.OpenScreen()
}

func closeList() {
	commitEdit()
	if listOpen {
		listOpen = false
		client.CloseScreen()
	}
}

// commitEdit garde le nom tapé (vide : l'ancien reste).
func commitEdit() {
	if editing < 0 {
		return
	}
	if p := byN(editing); p != nil {
		if name := strings.TrimSpace(editBuf); name != "" {
			p.name = name
			savePoint(*p)
		}
	}
	editing, editBuf = -1, ""
}

func listKey(key string) {
	if editing < 0 {
		return
	}
	switch key {
	case "Backspace":
		if r := []rune(editBuf); len(r) > 0 {
			editBuf = string(r[:len(r)-1])
		}
	case "Enter", "NumpadEnter":
		commitEdit()
	}
}

func remove(n int) {
	if editing == n {
		editing, editBuf = -1, ""
	}
	if n == 0 {
		hasDeath = false
		saveDeath()
		return
	}
	for i := range points {
		if points[i].n == n {
			points = append(points[:i], points[i+1:]...)
			client.Forget("pp:" + strconv.Itoa(n))
			return
		}
	}
}

func startList() {
	client.OnText(func(t string) {
		if editing < 0 {
			return
		}
		for _, r := range t {
			if unicode.IsPrint(r) && len([]rune(editBuf)) < maxName {
				editBuf += string(r)
			}
		}
	})
	client.OnWheel(func(dy float64) { listScroll -= int(math.Copysign(1, dy)) })
	client.OnClick(func(x, y float64, b int) {
		wasConfirm, confirm = confirm, -2
		for i := len(hits) - 1; i >= 0; i-- {
			if h := hits[i]; within(x, y, h.x, h.y, h.w, h.h) {
				h.do()
				return
			}
		}
		commitEdit()
	})
	client.OnClose(func() {
		commitEdit()
		listOpen = false
	})
}

// drawList dessine la fenêtre de la liste, si elle est ouverte.
func drawList(px, py, pz float64) {
	if !listOpen {
		return
	}
	frames++
	hits = hits[:0]
	client.Above()
	w, h := client.Screen()
	client.Rect(0, 0, w, h, client.Black.Alpha(0.35))
	x0, y0 := math.Floor((w-lw)/2), math.Floor((h-lh)/2)
	client.Rect(x0-1, y0-1, lw+2, lh+2, edge)
	client.Rect(x0, y0, lw, lh, panel)
	say(x0+6, y0+5, "Points de passage", golden)
	say(x0+12+client.TextWidth("Points de passage"), y0+5, fitText(place, 150), dim)
	button(x0+lw-18, y0+3, "×", plain, closeList)
	hy := y0 + 20
	say(x0+20, hy, "Nom", dim)
	say(x0+150, hy, "Position", dim)
	say(x0+250, hy, "Où", dim)
	rows := make([]*point, 0, len(points)+1)
	if hasDeath {
		rows = append(rows, &death)
	}
	for i := range points {
		rows = append(rows, &points[i])
	}
	top := y0 + 33
	fit := int(math.Floor((lh - 33 - 22) / lrow))
	listScroll = max(0, min(listScroll, len(rows)-fit))
	here := client.Dimension()
	for k := listScroll; k < len(rows) && k < listScroll+fit; k++ {
		p := rows[k]
		n := p.n
		y := top + float64(k-listScroll)*lrow
		if k%2 == 0 {
			client.Rect(x0+4, y-2, lw-8, lrow, client.White.Alpha(0.04))
		}
		// Sa marque, comme sur la carte.
		if n == 0 {
			cross(x0+11, y+4, 3, 0.8, deathColor)
		} else {
			client.Rect(x0+8, y+1, 7, 7, client.Black.Alpha(0.8))
			client.Rect(x0+9, y+2, 5, 5, colorOf(*p))
		}
		nameCol := client.White
		if !p.shown {
			nameCol = dim
		}
		if n == 0 {
			nameCol = client.RGBA(1, 0.6, 0.55, 1)
		}
		if editing == n && n != 0 {
			client.Rect(x0+18, y-1, 126, 11, client.Black.Alpha(0.7))
			caret := ""
			if (frames/30)%2 == 0 {
				caret = "_"
			}
			say(x0+20, y, tailText(editBuf, 116)+caret, client.White)
			area(x0+18, y-1, 126, 11, func() {})
		} else {
			say(x0+20, y, fitText(p.name, 124), nameCol)
		}
		say(x0+150, y, coords(*p), client.RGBA(0.85, 0.85, 0.88, 1))
		where := dimName(p.dim)
		if p.dim == here {
			d := math.Sqrt(sq(float64(p.x)+0.5-px) + sq(float64(p.y)-py) + sq(float64(p.z)+0.5-pz))
			where = strconv.Itoa(int(math.Round(d))) + " m"
		}
		say(x0+250, y, where, dim)
		// Les boutons, de droite à gauche.
		bx := x0 + lw - 8
		del, delBg := "Suppr.", plain
		if confirm == n {
			del, delBg = "Sûr ?", red
		}
		bx = rbutton(bx, y-2, del, delBg, func() {
			if wasConfirm == n {
				remove(n)
			} else {
				commitEdit()
				confirm = n
			}
		}) - 2
		if n != 0 {
			bx = rbutton(bx, y-2, "Renommer", plain, func() {
				commitEdit()
				if q := byN(n); q != nil {
					editing, editBuf = n, q.name
				}
			}) - 2
		}
		label, bg := "Caché", plain
		if p.shown {
			label, bg = "Visible", green
		}
		rbutton(bx, y-2, label, bg, func() {
			commitEdit()
			if q := byN(n); q != nil {
				q.shown = !q.shown
				if n == 0 {
					saveDeath()
				} else {
					savePoint(*q)
				}
			}
		})
	}
	if len(rows) == 0 {
		say(x0+10, top, "Aucun point pour l'instant.", dim)
		say(x0+10, top+12, "La touche « Ajouter un point » (B) en pose un ici.", dim)
	} else if len(rows) > fit {
		hgt := float64(fit) * lrow
		client.Rect(x0+lw-4, top-2, 2, hgt, client.Black.Alpha(0.5))
		client.Rect(x0+lw-4, top-2+hgt*float64(listScroll)/float64(len(rows)), 2, math.Max(6, hgt*float64(fit)/float64(len(rows))), dim)
	}
	by := y0 + lh - 17
	button(x0+6, by, "Ajouter ici", green, func() {
		commitEdit()
		addHere()
		listScroll = len(points)
	})
	hint := strconv.Itoa(len(points)) + " point(s)"
	if editing >= 0 {
		hint = "Entrée : garder le nom"
	}
	say(x0+lw-8-client.TextWidth(hint), by+2, hint, dim)
}

func sq(v float64) float64 { return v * v }

// fitText coupe un texte trop large, avec « ... ».
func fitText(t string, w float64) string {
	if client.TextWidth(t) <= w {
		return t
	}
	r := []rune(t)
	for len(r) > 1 && client.TextWidth(string(r)+"...") > w {
		r = r[:len(r)-1]
	}
	return string(r) + "..."
}

// tailText garde la fin d'un texte trop large (ce qu'on tape).
func tailText(t string, w float64) string {
	r := []rune(t)
	for len(r) > 1 && client.TextWidth(string(r)) > w {
		r = r[1:]
	}
	return string(r)
}
