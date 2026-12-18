// Les points de passage de la mini-carte (Xaero's Minimap) : une touche en pose un là où l'on est, la mort laisse
// le sien. Ils se voient sur la carte, ou sur son bord (une flèche) quand ils sont plus loin, et dans le monde : une
// balise et leur nom avec la distance. Une autre touche ouvre leur liste (montrer, cacher, renommer, effacer).
//
// Ils sont gardés monde par monde (Store) : « pp:<n> » -> « x y z monde couleur visible nom », « mort » ->
// « x y z monde visible », « compteur » -> le prochain numéro.
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// point est un point de passage ; n vaut 0 pour celui de la mort.
type point struct {
	n       int
	x, y, z int
	dim     int
	color   int // dans la palette
	shown   bool
	name    string
}

// Douze couleurs bien distinctes, prises l'une après l'autre.
var palette = [...]client.Color{
	client.RGBA(0.95, 0.25, 0.2, 1),
	client.RGBA(1, 0.6, 0.15, 1),
	client.RGBA(1, 0.9, 0.2, 1),
	client.RGBA(0.55, 0.95, 0.25, 1),
	client.RGBA(0.15, 0.75, 0.35, 1),
	client.RGBA(0.2, 0.9, 0.9, 1),
	client.RGBA(0.35, 0.65, 1, 1),
	client.RGBA(0.3, 0.35, 0.95, 1),
	client.RGBA(0.65, 0.35, 0.95, 1),
	client.RGBA(0.95, 0.35, 0.85, 1),
	client.RGBA(1, 0.65, 0.75, 1),
	client.RGBA(0.95, 0.95, 0.95, 1),
}

// La couleur du point de la mort.
var deathColor = client.RGBA(0.85, 0.82, 0.78, 1)

var dimNames = [...]string{"Surface", "Yomi", "Takamagahara"}

func dimName(d int) string {
	if d >= 0 && d < len(dimNames) {
		return dimNames[d]
	}
	return "Monde " + strconv.Itoa(d)
}

var (
	place    string // le monde dont les points sont chargés
	loaded   bool
	points   []point // par numéro
	death    point
	hasDeath bool
	counter  = 1 // le prochain numéro
	// Une touche est arrivée depuis la dernière image : sans elle, la touche d'un réglage tombe pendant que la
	// fenêtre d'une autre extension a le clavier (on y écrit peut-être), et on ne fait rien.
	sawKey bool
	ticks  int
)

// ensure charge les points du monde où l'on joue, s'il a changé.
func ensure() {
	p := client.Place()
	if p == "" || (loaded && p == place) {
		return
	}
	// Un autre monde : le nom en cours n'est pas gardé (il irait dans la mémoire de celui-ci).
	editing, editBuf = -1, ""
	if listOpen {
		listOpen = false
		client.CloseScreen()
	}
	place, loaded = p, true
	points, hasDeath, counter = points[:0], false, 1
	for _, k := range client.Keys("pp:") {
		n, err := strconv.Atoi(k[3:])
		if err != nil || n <= 0 {
			continue
		}
		if v, ok := client.Load(k); ok {
			if pt, ok := parsePoint(n, v); ok {
				points = append(points, pt)
				counter = max(counter, n+1)
			}
		}
	}
	sort.Slice(points, func(i, j int) bool { return points[i].n < points[j].n })
	if v, ok := client.Load("mort"); ok {
		if f := strings.Fields(v); len(f) >= 5 {
			death = point{x: atoi(f[0]), y: atoi(f[1]), z: atoi(f[2]), dim: atoi(f[3]), shown: f[4] != "0", name: "Dernière mort"}
			hasDeath = true
		}
	}
	if v, ok := client.Load("compteur"); ok {
		counter = max(counter, atoi(v))
	}
}

func atoi(s string) int {
	n, _ := strconv.Atoi(strings.TrimSpace(s))
	return n
}

func parsePoint(n int, v string) (point, bool) {
	f := strings.SplitN(v, " ", 7)
	if len(f) < 7 {
		return point{}, false
	}
	return point{n: n, x: atoi(f[0]), y: atoi(f[1]), z: atoi(f[2]), dim: atoi(f[3]), color: max(atoi(f[4]), 0) % len(palette), shown: f[5] != "0", name: f[6]}, true
}

func bit(b bool) string {
	if b {
		return "1"
	}
	return "0"
}

// save garde une valeur ; faux si le jeu la refuse (sa mémoire est pleine).
func save(key, value string) (ok bool) {
	defer func() {
		if recover() != nil {
			ok = false
		}
	}()
	client.Store(key, value)
	return true
}

func savePoint(p point) {
	save("pp:"+strconv.Itoa(p.n), coords(p)+" "+strconv.Itoa(p.dim)+" "+strconv.Itoa(p.color)+" "+bit(p.shown)+" "+p.name)
}

func saveDeath() {
	if !hasDeath {
		client.Forget("mort")
		return
	}
	save("mort", coords(death)+" "+strconv.Itoa(death.dim)+" "+bit(death.shown))
}

func coords(p point) string {
	return strconv.Itoa(p.x) + " " + strconv.Itoa(p.y) + " " + strconv.Itoa(p.z)
}

func colorOf(p point) client.Color {
	if p.n == 0 {
		return deathColor
	}
	return palette[p.color%len(palette)]
}

// addHere pose un point là où est le joueur.
func addHere() {
	ensure()
	if !loaded {
		return
	}
	px, py, pz := client.PlayerPos()
	n := counter
	counter++
	p := point{n: n, x: int(math.Floor(px)), y: int(math.Floor(py)), z: int(math.Floor(pz)), dim: client.Dimension(), color: (n - 1) % len(palette), shown: true, name: "Point " + strconv.Itoa(n)}
	points = append(points, p)
	savePoint(p)
	save("compteur", strconv.Itoa(counter))
	client.Chat(p.name + " posé en " + coords(p) + ".")
}

// visible rend les points à montrer dans ce monde-ci, celui de la mort d'abord.
func visible(dim int) []point {
	out := make([]point, 0, len(points)+1)
	if hasDeath && death.shown && death.dim == dim {
		out = append(out, death)
	}
	for _, p := range points {
		if p.shown && p.dim == dim {
			out = append(out, p)
		}
	}
	return out
}

// La touche d'un réglage : ni dans un écran du jeu, ni pendant la fenêtre d'une autre extension, ni avec F3 (ses
// combinaisons) ou Ctrl (le narrateur).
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

func startPoints() {
	client.OnKey(func(key string) {
		sawKey = true
		if listOpen {
			listKey(key)
		}
	})
	client.OnAction(func(key string) {
		switch key {
		case "ajouter":
			if !listOpen && actionAllowed() {
				addHere()
			}
		case "liste":
			if listOpen {
				if editing < 0 {
					closeList()
				}
			} else if actionAllowed() {
				ensure()
				if loaded {
					openList()
				}
			}
		}
	})
	client.OnDeath(func(string) {
		ensure()
		if !loaded {
			return
		}
		px, py, pz := client.PlayerPos()
		death = point{x: int(math.Floor(px)), y: int(math.Floor(py)), z: int(math.Floor(pz)), dim: client.Dimension(), shown: true, name: "Dernière mort"}
		hasDeath = true
		saveDeath()
	})
	client.OnTick(func() {
		ticks++
		if ticks%20 == 1 {
			ensure()
		}
	})
	startList()
}

// ------------------------------------------------------------------------------------------------ sur la carte

// pointsOnMap dessine les points sur la mini-carte : dedans, un carré de leur couleur (une croix pour la mort) ;
// plus loin, une flèche sur le bord, tournée vers eux.
func pointsOnMap(x0, y0 float64, half int, cell, px, pz float64) {
	cx, cy := x0+float64(half)*cell, y0+float64(half)*cell
	h := float64(half) - 1
	for _, p := range visible(client.Dimension()) {
		dx, dz := float64(p.x)+0.5-px, float64(p.z)+0.5-pz
		if math.Abs(dx) < h && math.Abs(dz) < h {
			mx, my := cx+dx*cell, cy+dz*cell
			if p.n == 0 {
				cross(mx, my, 3, 1.3, client.Black.Alpha(0.85))
				cross(mx, my, 2.3, 0.6, deathColor)
			} else {
				client.Rect(math.Floor(mx-2.5), math.Floor(my-2.5), 5, 5, client.Black.Alpha(0.85))
				client.Rect(math.Floor(mx-1.5), math.Floor(my-1.5), 3, 3, colorOf(p))
			}
			continue
		}
		far := math.Max(math.Abs(dx), math.Abs(dz))
		s := (h*cell - 3) / far
		ex, ey := cx+dx*s, cy+dz*s
		l := math.Hypot(dx, dz)
		ux, uy := dx/l, dz/l
		edgeArrow(ex, ey, ux, uy, 1.5, client.Black.Alpha(0.85))
		edgeArrow(ex, ey, ux, uy, 1, colorOf(p))
	}
}

// edgeArrow : une flèche en (x, y), pointée vers (ux, uy), agrandie k fois.
func edgeArrow(x, y, ux, uy, k float64, c client.Color) {
	vx, vy := -uy, ux
	at := func(a, b float64) [2]float64 { return [2]float64{x + (ux*a+vx*b)*k, y + (uy*a+vy*b)*k} }
	client.Quad([4][2]float64{at(2.6, 0), at(-2.2, 2.4), at(-1, 0), at(-2.2, -2.4)}, [4]client.Color{c, c, c, c})
}

// cross : deux barres en X autour de (x, y), de demi-longueur r et de demi-épaisseur t.
func cross(x, y, r, t float64, c client.Color) {
	for _, d := range [2][2]float64{{1, 1}, {1, -1}} {
		dx, dy := d[0]*r, d[1]*r
		nx, ny := -d[1]*t, d[0]*t
		client.Quad([4][2]float64{{x - dx + nx, y - dy + ny}, {x + dx + nx, y + dy + ny}, {x + dx - nx, y + dy - ny}, {x - dx - nx, y - dy - ny}}, [4]client.Color{c, c, c, c})
	}
}

// ------------------------------------------------------------------------------------------------ dans le monde

// Au-delà de cette distance, la balise se dessine dans sa direction, à cette distance (plus loin, le monde ne se
// dessine plus et elle serait coupée).
const beaconNear = 96.0

type beacon struct {
	p    point
	d    float64
	x, z float64
}

// beacons dessine dans le monde la balise de chaque point de ce monde-ci, et son nom avec la distance.
func beacons(px, py, pz float64) {
	if !client.Flag("balises") || !loaded {
		return
	}
	limit := client.Setting("distance")
	list := make([]beacon, 0, 16)
	for _, p := range visible(client.Dimension()) {
		wx, wy, wz := float64(p.x)+0.5, float64(p.y), float64(p.z)+0.5
		d := math.Sqrt((wx-px)*(wx-px) + (wy-py)*(wy-py) + (wz-pz)*(wz-pz))
		if d <= limit {
			list = append(list, beacon{p, d, wx, wz})
		}
	}
	// Les plus loin d'abord : les noms proches passent par-dessus. Soixante-quatre au plus.
	sort.Slice(list, func(i, j int) bool { return list[i].d > list[j].d })
	if len(list) > 64 {
		list = list[len(list)-64:]
	}
	w, hgt := client.Screen()
	for _, s := range list {
		p, c := s.p, colorOf(s.p)
		wy := float64(p.y)
		dx, dz := s.x-px, s.z-pz
		if hz := math.Hypot(dx, dz); hz > beaconNear {
			bx, bz := px+dx/hz*beaconNear, pz+dz/hz*beaconNear
			client.WorldLine(bx, py-48, bz, bx, py+160, bz, c.Alpha(0.75), true)
		} else {
			client.WorldLine(s.x, wy, s.z, s.x, math.Max(wy, py)+160, s.z, c.Alpha(0.8), true)
			if s.d < 48 {
				client.WorldBox(s.x-0.5, wy, s.z-0.5, s.x+0.5, wy+1, s.z+0.5, c.Alpha(0.9), true)
			}
		}
		if s.d < 1.5 {
			continue
		}
		sx, sy, _, ok := client.Project(s.x, wy+2.2, s.z)
		if !ok || sx < -60 || sx > w+60 || sy < -30 || sy > hgt+30 {
			continue
		}
		dist := strconv.Itoa(int(math.Round(s.d))) + " m"
		tw := math.Max(client.TextWidth(p.name), client.TextWidth(dist))
		bx, by := math.Floor(sx-tw/2-4), math.Floor(sy-10)
		client.Rect(bx, by, tw+8, 20, client.Black.Alpha(0.5))
		client.Rect(bx, by, 2, 20, c)
		client.Text(math.Floor(sx-client.TextWidth(p.name)/2+1), by+2, p.name, client.White)
		client.Text(math.Floor(sx-client.TextWidth(dist)/2+1), by+11, dist, client.RGBA(0.78, 0.78, 0.82, 1))
	}
}
