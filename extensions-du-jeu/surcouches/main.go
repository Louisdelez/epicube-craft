// Surcouches : ce qu'on ne voit pas, dessiné dans le monde. La lumière sur le dessus des blocs où une créature
// hostile peut naître, les bordures des chunks, et une ligne avec la position, la lumière et la contrée (MiniHUD,
// Lighty, More Overlays).
package main

import (
	"math"
	"strconv"
	"strings"
	"time"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	budget   = 3 * time.Millisecond // le calcul d'un tick
	maxFaces = 3000                 // faces dessinées au plus
	maxNums  = 120                  // chiffres écrits au plus
	above    = 8                    // la hauteur lue au-dessus et au-dessous des pieds
	below    = 9
)

var (
	red    = client.RGBA(1, 0.15, 0.1, 0.45)
	yellow = client.RGBA(1, 0.85, 0.1, 0.4)
	green  = client.RGBA(0.2, 1, 0.3, 0.25)
	golden = client.RGBA(1, 0.82, 0.3, 1)
)

var (
	passable = map[string]bool{}
	noFloor  = map[string]bool{}
)

// Un sol où une créature hostile peut naître, et la lumière juste au-dessus.
type spot struct {
	x, y, z    int32
	block, sky int8
}

var (
	lightOn     bool
	bordersOn   bool
	ready       bool // les réglages lus une première fois
	lastLight   bool // le réglage « lumiere » à la dernière lecture : quand le joueur le change, il l'emporte
	lastBorders bool

	cur  []spot // la dernière lecture complète, dessinée
	next []spot // celle en cours

	// La lecture en cours : autour de (cx, cy, cz), colonne par colonne.
	scanning   bool
	cols       [][2]int32
	col        int
	cx, cy, cz int
	started    = -10 // le tick où la lecture en cours a commencé
	ticks      int

	flash     string
	flashLeft int
)

// La colonne lue de haut en bas : les mots des blocs.
var column []string

func init() {
	for _, w := range strings.Fields(traversables) {
		passable[w] = true
	}
	for _, w := range strings.Fields(pasDeSol) {
		noFloor[w] = true
	}
}

// liquid : l'eau et la lave.
func liquid(w string) bool { return w == "eau" || w == "lave" }

// nameless : un bloc sans nom propre (« bloc_<n> » : ble, carotte, fil, tige...) ; presque tous se traversent.
func nameless(w string) bool { return strings.HasPrefix(w, "bloc_") }

func floor(w string) bool {
	return !passable[w] && !noFloor[w] && !liquid(w) && !nameless(w) && w != ""
}

// open : une créature peut s'y tenir.
func open(w string) bool { return (passable[w] || nameless(w)) && !liquid(w) }

func startScan() {
	px, py, pz := client.PlayerPos()
	cx, cy, cz = int(math.Floor(px)), int(math.Floor(py+0.01)), int(math.Floor(pz))
	r := int(client.Setting("rayon"))
	if r < 1 {
		r = 12
	}
	cols = cols[:0]
	for dz := -r; dz <= r; dz++ {
		for dx := -r; dx <= r; dx++ {
			if dx*dx+dz*dz <= r*r+r {
				cols = append(cols, [2]int32{int32(cx + dx), int32(cz + dz)})
			}
		}
	}
	col, next, scanning, started = 0, next[:0], true, ticks
}

// scan lit des colonnes pendant le temps d'un tick.
func scan(start time.Time) {
	top, bot := cy+above, cy-below
	for col < len(cols) {
		if time.Since(start) > budget {
			return
		}
		x, z := cols[col][0], cols[col][1]
		col++
		column = column[:0]
		loaded := true
		for y := top + 2; y >= bot; y-- {
			b, ok := client.Block(float64(x), float64(y), float64(z))
			if !ok {
				loaded = false
				break
			}
			column = append(column, b.Word)
		}
		if !loaded {
			continue
		}
		// column[0] est en top+2 ; le bloc en y est column[top+2-y].
		for y := top; y >= bot; y-- {
			i := top + 2 - y
			if !floor(column[i]) || !open(column[i-1]) || !open(column[i-2]) {
				continue
			}
			bl, sk, ok := client.LightAt(float64(x), float64(y+1), float64(z))
			if !ok {
				continue
			}
			next = append(next, spot{x, int32(y), z, int8(bl), int8(sk)})
		}
	}
	cur, next = next, cur
	scanning = false
}

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

func show(t string) { flash, flashLeft = t, 30 }

func drawLight() {
	px, py, pz := client.PlayerPos()
	head, pitch := client.Look()
	fx, fz := math.Sin(head*math.Pi/180), -math.Cos(head*math.Pi/180)
	cull := math.Abs(pitch) < 50
	safe, nums := client.Flag("surs"), client.Flag("chiffres")
	faces, written := 0, 0
	for _, s := range cur {
		if faces >= maxFaces {
			break
		}
		x, y, z := float64(s.x), float64(s.y), float64(s.z)
		vx, vz := x+0.5-px, z+0.5-pz
		if cull && vx*fx+vz*fz < -2 {
			continue
		}
		var c client.Color
		switch {
		case s.block > 0:
			if !safe {
				continue
			}
			c = green
		case s.sky <= 7:
			c = red // même en plein jour
		default:
			c = yellow // la nuit
		}
		client.WorldFace(x, y, z, "haut", c, false)
		faces++
		// Le chiffre de la lumière des blocs, tout près seulement.
		if nums && written < maxNums && vx*vx+vz*vz < 36 && math.Abs(y+1-py) < 4 {
			if sx, sy, _, ok := client.Project(x+0.5, y+1.02, z+0.5); ok && client.Visible(x+0.5, y+1.1, z+0.5) {
				t := strconv.Itoa(int(s.block))
				col := client.White
				if s.block == 0 {
					col = client.RGBA(1, 0.55, 0.45, 1)
				}
				say(math.Floor(sx-client.TextWidth(t)/2), math.Floor(sy-4), t, col)
				written++
			}
		}
	}
}

func drawBorders() {
	px, py, pz := client.PlayerPos()
	ccx, ccz := int(math.Floor(px/16)), int(math.Floor(pz/16))
	y0, y1 := math.Floor(py)-48, math.Floor(py)+48
	corner := client.RGBA(1, 0.25, 0.2, 0.9)
	wall := client.RGBA(1, 0.85, 0.2, 0.55)
	other := client.RGBA(0.3, 0.55, 1, 0.7)
	// Les coins des chunks voisins.
	for i := -2; i <= 3; i++ {
		for k := -2; k <= 3; k++ {
			x, z := float64((ccx+i)*16), float64((ccz+k)*16)
			c := other
			if (i == 0 || i == 1) && (k == 0 || k == 1) {
				c = corner
			}
			client.WorldLine(x, y0, z, x, y1, z, c, false)
		}
	}
	// Les murs du chunk où l'on est : un trait tous les quatre blocs, en long et en hauteur.
	x0, z0 := float64(ccx*16), float64(ccz*16)
	for d := 4.0; d < 16; d += 4 {
		client.WorldLine(x0+d, y0, z0, x0+d, y1, z0, wall, false)
		client.WorldLine(x0+d, y0, z0+16, x0+d, y1, z0+16, wall, false)
		client.WorldLine(x0, y0, z0+d, x0, y1, z0+d, wall, false)
		client.WorldLine(x0+16, y0, z0+d, x0+16, y1, z0+d, wall, false)
	}
	base := math.Floor(py/4) * 4
	for y := base - 16; y <= base+16; y += 4 {
		client.WorldLine(x0, y, z0, x0+16, y, z0, wall, false)
		client.WorldLine(x0, y, z0+16, x0+16, y, z0+16, wall, false)
		client.WorldLine(x0, y, z0, x0, y, z0+16, wall, false)
		client.WorldLine(x0+16, y, z0, x0+16, y, z0+16, wall, false)
	}
}

func drawLine() {
	if client.Debug() {
		return
	}
	px, py, pz := client.PlayerPos()
	bx, by, bz := math.Floor(px), math.Floor(py+0.01), math.Floor(pz)
	t := "XYZ : " + strconv.Itoa(int(bx)) + " " + strconv.Itoa(int(by)) + " " + strconv.Itoa(int(bz))
	if bl, sk, ok := client.LightAt(bx, by, bz); ok {
		t += "   Lumière : " + strconv.Itoa(bl) + " (ciel " + strconv.Itoa(sk) + ")"
	}
	if b := client.Biome(); b != "" {
		t += "   " + b
	}
	top := client.Taken().TopLeft
	w := client.TextWidth(t) + 8
	client.Rect(2, top+2, w, 12, client.Shadow)
	client.Text(6, top+4, t, client.White)
	client.Reserve("haut-gauche", top+14, w+2)
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			switch key {
			case "touche":
				lightOn = !lightOn
				if lightOn {
					show("Niveaux de lumière : affichés")
				} else {
					show("Niveaux de lumière : cachés")
				}
			case "touche_bordures":
				bordersOn = !bordersOn
				if bordersOn {
					show("Bordures des chunks : affichées")
				} else {
					show("Bordures des chunks : cachées")
				}
			}
		})
		client.OnTick(func() {
			start := time.Now()
			ticks++
			if flashLeft > 0 {
				flashLeft--
			}
			// Le réglage l'emporte quand le joueur le change ; la touche, entre deux.
			if l := client.Flag("lumiere"); !ready || l != lastLight {
				lightOn, lastLight = l, l
			}
			if b := client.Flag("bordures"); !ready || b != lastBorders {
				bordersOn, lastBorders = b, b
			}
			ready = true
			if !lightOn {
				cur, scanning = cur[:0], false
				return
			}
			if !scanning {
				if ticks-started < 10 {
					return
				}
				startScan()
			}
			scan(start)
		})
		client.OnHUD(func() {
			if lightOn {
				drawLight()
			}
			if bordersOn {
				drawBorders()
			}
			if client.Flag("coordonnees") {
				drawLine()
			}
			if flashLeft > 0 && flash != "" {
				w, _ := client.Screen()
				y := client.Taken().Top + 6
				a := math.Min(1, float64(flashLeft)/10)
				tw := client.TextWidth(flash)
				client.Rect(math.Floor((w-tw)/2)-4, y-2, tw+8, 12, client.Shadow.Alpha(0.45*a))
				say(math.Floor((w-tw)/2), y, flash, golden.Alpha(a))
			}
		})
	})
}
