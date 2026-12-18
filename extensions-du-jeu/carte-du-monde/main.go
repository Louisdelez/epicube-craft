// Carte du monde (Xaero's World Map, JourneyMap) : en jouant, le terrain exploré est relevé et gardé monde par
// monde (releve.go) ; une touche l'ouvre en grand. On la déplace en la tirant à la souris, la molette zoome, les
// coordonnées sous la souris s'écrivent en bas, « Centrer » revient sur le joueur. Un onglet par monde (la
// surface, le Yomi, Takamagahara).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Les zooms, en points par bloc.
var zooms = [...]float64{0.125, 0.25, 0.5, 1, 2, 4, 8}

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.92)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
	plain  = client.RGBA(0.2, 0.18, 0.24, 1)
	chosen = client.RGBA(0.45, 0.3, 0.15, 1)
	ground = client.RGBA(0.05, 0.05, 0.07, 1)
)

var dimNames = [...]string{"Surface", "Yomi", "Takamagahara"}

var (
	open     bool
	viewDim  int
	cx, cz   float64 // le centre de la vue, en blocs
	zi       = 4     // dans zooms
	tracking bool    // la vue suit le joueur
	dragging bool
	dragMX   float64
	dragMY   float64
	dragCX   float64
	dragCZ   float64
	sawKey   bool
	hits     []hit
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

func floorDiv(a, b int) int {
	q := a / b
	if (a%b != 0) && ((a < 0) != (b < 0)) {
		q--
	}
	return q
}

// La grille dessinée : ses couleurs, et ce dont elles sont faites (refaites seulement quand cela change).
var (
	grid    []client.Color
	gridKey [7]int
)

// rebuild refait les couleurs de la grille : cols × rows mailles de k × k cases, à partir de la maille (gx, gz).
func rebuild(d, gx, gz, cols, rows, k int) {
	key := [7]int{d, gx, gz, cols, rows, k, version}
	if key == gridKey && len(grid) == cols*rows {
		return
	}
	gridKey = key
	if cap(grid) < cols*rows {
		grid = make([]client.Color, cols*rows)
	}
	grid = grid[:cols*rows]
	var last *region
	lk := rkey{rx: math.MinInt}
	for r := 0; r < rows; r++ {
		mz := (gz+r)*k + k/2
		for c := 0; c < cols; c++ {
			mx := (gx+c)*k + k/2
			col := client.Color{}
			if rk := (rkey{d, mx >> 4, mz >> 4}); rk != lk {
				lk, last = rk, regions[rk]
			}
			if last != nil {
				if v := last.cells[(mz&15)*16+(mx&15)]; v != 0 {
					col = colors[v&0xfff]
				}
			}
			grid[r*cols+c] = col
		}
	}
}

func recenter() {
	px, _, pz := client.PlayerPos()
	cx, cz, tracking = px, pz, true
	if viewDim != client.Dimension() {
		tracking = false
	}
}

// zoomTo change le zoom, en gardant sous la souris (ou au centre, si la vue suit le joueur) le même point.
func zoomTo(n int, w, h float64) {
	n = max(0, min(len(zooms)-1, n))
	if n == zi {
		return
	}
	if !tracking {
		mx, my := client.Mouse()
		wx, wz := cx+(mx-w/2)/zooms[zi], cz+(my-h/2)/zooms[zi]
		cx, cz = wx-(mx-w/2)/zooms[n], wz-(my-h/2)/zooms[n]
	}
	zi = n
}

func openMap() {
	open, dragging = true, false
	viewDim = max(0, min(len(dimNames)-1, client.Dimension()))
	recenter()
	client.OpenScreen()
}

func closeMap() {
	if open {
		open, dragging = false, false
		client.CloseScreen()
	}
}

// La touche du réglage : ni dans un écran du jeu, ni pendant la fenêtre d'une autre extension (on y écrit
// peut-être : aucune touche ne nous est alors arrivée), ni avec F3 ou Ctrl.
func actionAllowed() bool {
	if !sawKey {
		return false
	}
	if k, _ := client.Window(); k != "" {
		return false
	}
	if _, ctrl, _ := client.Modifiers(); ctrl || client.KeyDown("F3") {
		return false
	}
	return true
}

// arrow : la flèche du joueur, en (x, y), tournée vers son cap, agrandie k fois.
func arrow(x, y, heading, k float64, tip, body client.Color) {
	sin, cos := math.Sincos(heading * math.Pi / 180)
	pts := [4][2]float64{{0, -4.5}, {3.2, 3.5}, {0, 1.6}, {-3.2, 3.5}}
	var out [4][2]float64
	for i, p := range pts {
		out[i] = [2]float64{x + (p[0]*cos-p[1]*sin)*k, y + (p[0]*sin+p[1]*cos)*k}
	}
	client.Quad(out, [4]client.Color{tip, body, body, body})
}

// scaleBar : une longueur ronde, en blocs, qui fait au plus 90 points.
func scaleBar(zoom float64) int {
	n := 1
	for float64(n*2)*zoom <= 90 {
		n *= 2
	}
	return n
}

func draw() {
	hits = hits[:0]
	client.Above()
	w, h := client.Screen()
	here := client.Dimension()
	px, _, pz := client.PlayerPos()
	if tracking && viewDim == here {
		cx, cz = px, pz
	}
	if dragging {
		if left, _ := client.Buttons(); !left {
			dragging = false
		} else {
			mx, my := client.Mouse()
			cx, cz = dragCX-(mx-dragMX)/zooms[zi], dragCZ-(my-dragMY)/zooms[zi]
		}
	}
	zoom := zooms[zi]
	client.Rect(0, 0, w, h, ground)

	// La carte : une grille de mailles d'au moins deux points, de k × k cases de 2 × 2 blocs. Elle déborde de
	// l'écran de quelques mailles, alignée sur 8, pour ne se refaire qu'après un vrai déplacement.
	k := 1
	var gx, gz, cols, rows int
	var cell float64
	for {
		cell = 2 * zoom * float64(k)
		if cell >= 2 {
			vx0 := int(math.Floor((cx - w/2/zoom) / 2 / float64(k)))
			vz0 := int(math.Floor((cz - h/2/zoom) / 2 / float64(k)))
			vx1 := int(math.Ceil((cx + w/2/zoom) / 2 / float64(k)))
			vz1 := int(math.Ceil((cz + h/2/zoom) / 2 / float64(k)))
			gx, gz = floorDiv(vx0, 8)*8, floorDiv(vz0, 8)*8
			cols, rows = (floorDiv(vx1, 8)+1)*8-gx, (floorDiv(vz1, 8)+1)*8-gz
			if cols <= 512 && rows <= 512 && cols*rows <= 70000 {
				break
			}
		}
		k *= 2
	}
	rebuild(viewDim, gx, gz, cols, rows, k)
	sx := w/2 + (float64(gx*k*2)-cx)*zoom
	sy := h/2 + (float64(gz*k*2)-cz)*zoom
	client.Grid(sx, sy, cell, cell, cols, grid)

	// Les repères de la mini-carte.
	drawMarks(w, h, cx, cz, zoom, viewDim)

	// Le joueur.
	if viewDim == here {
		ax, ay := w/2+(px-cx)*zoom, h/2+(pz-cz)*zoom
		if ax > -8 && ax < w+8 && ay > -8 && ay < h+8 {
			heading, _ := client.Look()
			shadow := client.Black.Alpha(0.85)
			arrow(ax, ay, heading, 2, shadow, shadow)
			arrow(ax, ay, heading, 1.4, client.White, golden)
		}
	}

	// En haut : le titre, les mondes, le zoom, « Centrer », la fermeture.
	client.Rect(0, 0, w, 18, panel)
	client.Rect(0, 18, w, 1, edge)
	say(6, 5, "Carte du monde", golden)
	x := 14 + client.TextWidth("Carte du monde")
	for d, name := range dimNames {
		d := d
		bg := plain
		if d == viewDim {
			bg = chosen
		}
		x += button(x, 3, name, bg, func() {
			if viewDim != d {
				viewDim = d
				recenter()
			}
		}) + 2
	}
	bx := w - 18
	button(bx, 3, "×", plain, closeMap)
	bx -= client.TextWidth("Centrer") + 8 + 6
	button(bx, 3, "Centrer", plain, recenter)
	bx -= 14 + 4
	button(bx, 3, "+", plain, func() { zoomTo(zi+1, w, h) })
	bx -= 12 + 2
	button(bx, 3, "-", plain, func() { zoomTo(zi-1, w, h) })

	// En bas : les coordonnées sous la souris, l'échelle, la mémoire.
	client.Rect(0, h-14, w, 14, panel)
	client.Rect(0, h-15, w, 1, edge)
	mx, my := client.Mouse()
	if my > 18 && my < h-15 {
		wx, wz := math.Floor(cx+(mx-w/2)/zoom), math.Floor(cz+(my-h/2)/zoom)
		say(6, h-11, "X : "+strconv.Itoa(int(wx))+"   Z : "+strconv.Itoa(int(wz)), client.White)
	}
	n := scaleBar(zoom)
	lx := 130.0
	client.Rect(lx, h-7, float64(n)*zoom, 2, client.White)
	client.Rect(lx, h-10, 1, 5, client.White)
	client.Rect(lx+float64(n)*zoom-1, h-10, 1, 5, client.White)
	say(lx+float64(n)*zoom+5, h-11, strconv.Itoa(n)+" blocs", dim)
	note := "Mémoire : " + strconv.Itoa(used*100/budget) + " %"
	noteCol := dim
	switch {
	case len(pending) > 0:
		note = "Chargement de la carte..."
	case full:
		note, noteCol = "Mémoire pleine : le neuf n'est plus gardé", client.RGBA(1, 0.55, 0.45, 1)
	}
	say(w-6-client.TextWidth(note), h-11, note, noteCol)
	if perDim[viewDim] == 0 && len(pending) == 0 {
		t := "Rien d'exploré ici pour l'instant."
		say(math.Floor(w/2-client.TextWidth(t)/2), math.Floor(h/2)+20, t, dim)
	}
	help := "Glisser : déplacer - Molette : zoom - Échap : fermer"
	say(math.Floor(w/2-client.TextWidth(help)/2), 24, help, client.White.Alpha(0.6))
}

func init() {
	client.Start(func() {
		startRecording()
		client.OnKey(func(string) { sawKey = true })
		client.OnAction(func(key string) {
			if key != "carte" {
				return
			}
			if open {
				closeMap()
			} else if actionAllowed() {
				openMap()
			}
		})
		client.OnClick(func(x, y float64, b int) {
			for i := len(hits) - 1; i >= 0; i-- {
				if h := hits[i]; within(x, y, h.x, h.y, h.w, h.h) {
					h.do()
					return
				}
			}
			if b == 0 && open {
				dragging, tracking = true, false
				dragMX, dragMY, dragCX, dragCZ = x, y, cx, cz
			}
		})
		client.OnRelease(func(x, y float64, b int) {
			if b == 0 {
				dragging = false
			}
		})
		client.OnWheel(func(dy float64) {
			w, h := client.Screen()
			if dy > 0 {
				zoomTo(zi+1, w, h)
			} else if dy < 0 {
				zoomTo(zi-1, w, h)
			}
		})
		client.OnClose(func() { open, dragging = false, false })
		client.OnHUD(func() {
			defer func() { sawKey = false }()
			if open {
				draw()
			}
		})
	})
}
