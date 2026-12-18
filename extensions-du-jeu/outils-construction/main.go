// Outils de construction : des modes de pose (Tweakeroo, Effortless Building). F10 les fait défiler :
//
//   - ligne : Z marque le premier bloc, puis Z bâtit une ligne droite jusqu'au bloc visé, le long de l'axe où elle
//     est la plus longue ;
//   - mur : un rectangle debout, le long de l'axe le plus long ;
//   - sol : un rectangle à plat, à la hauteur du premier coin ;
//   - miroir : Z pose un plan à l'endroit où l'on se tient, dans l'axe du regard ; chaque bloc que le joueur pose est
//     posé aussi de l'autre côté (et dans les quatre quarts, sur les deux axes).
//
// Le premier coin et le second sont la case où irait un bloc posé sur la face visée ; sans bloc visé, le second
// suit le regard à la distance du premier. Les fantômes montrent la forme avant qu'elle se bâtisse. Les blocs se
// posent un à un avec le bloc tenu, au rythme d'un joueur : le serveur juge chacun, les cases trop loin sont
// laissées (et comptées), le monde est relu avant et après chaque pose.
//
// La main réapprovisionnée : quand la pile tenue s'épuise, une autre pile du même objet de la barre rapide est
// prise en main.
package main

import (
	"math"
	"sort"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	normal = iota
	ligne
	mur
	sol
	miroir
	modes
)

var modeNames = [modes]string{"normal", "ligne", "mur", "sol", "miroir"}

var (
	clock float64
	mode  int
	note  float64 // les secondes qui restent au nom du mode, en mode normal

	hasA bool // le premier coin est marqué
	a    cell

	hasPlane bool // le plan du miroir est posé
	plane    cell // la case qu'il coupe en deux
	flipX    bool // il retourne les x (sinon les z)
	watches  []watch

	lastSel, lastID, lastCount int
)

// watch est une case où le joueur pose un bloc : quand le bloc y paraît, il est posé aussi de l'autre côté du
// miroir.
type watch struct {
	at    cell
	word  string
	until float64
}

var (
	yellow = client.RGBA(1, 0.85, 0.3, 0.9)
	red    = client.RGBA(1, 0.3, 0.25, 0.9)
	cyan   = client.RGBA(0.35, 0.9, 1, 0.8)
)

// La durée de l'image, en secondes.
func frame() float64 {
	fps := client.FPS()
	if fps <= 1 {
		return 1.0 / 60
	}
	return math.Min(1/fps, 0.1)
}

func abs(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

func sign(v int) int {
	switch {
	case v > 0:
		return 1
	case v < 0:
		return -1
	}
	return 0
}

// aimCell rend la case où irait un bloc posé sur la face visée.
func aimCell() (cell, bool) {
	t, ok := client.Target()
	if !ok || t.Kind != "bloc" {
		return cell{}, false
	}
	c := cell{int(math.Round(t.X)), int(math.Round(t.Y)), int(math.Round(t.Z))}
	return c.add(faceDir(t.Face)), true
}

// endCell rend le second coin : la case visée, ou, sans bloc visé, le point du regard à la distance du premier
// coin (sur le plan du premier coin pour un sol).
func endCell() (cell, bool) {
	if c, ok := aimCell(); ok {
		return c, true
	}
	if !hasA {
		return cell{}, false
	}
	ex, ey, ez := eye()
	d := look()
	if mode == sol && math.Abs(d[1]) > 1e-3 {
		t := (float64(a[1]) + 0.5 - ey) / d[1]
		if t > 0 && t < 48 {
			return cellAt(ex+d[0]*t, float64(a[1])+0.5, ez+d[2]*t), true
		}
	}
	ax, ay, az := float64(a[0])+0.5-ex, float64(a[1])+0.5-ey, float64(a[2])+0.5-ez
	t := math.Sqrt(ax*ax + ay*ay + az*az)
	return cellAt(ex+d[0]*t, ey+d[1]*t, ez+d[2]*t), true
}

// span rend les valeurs de lo à hi, dans l'ordre.
func span(lo, hi int) (int, int) {
	if lo > hi {
		return hi, lo
	}
	return lo, hi
}

// shape rend les cases de la forme du mode entre a et b ; over dit qu'elle passe le maximum (elle est alors
// coupée).
func shape(a, b cell, limit int) (cells []cell, over bool) {
	add := func(c cell) bool {
		if len(cells) >= limit {
			over = true
			return false
		}
		cells = append(cells, c)
		return true
	}
	d := cell{b[0] - a[0], b[1] - a[1], b[2] - a[2]}
	contour := client.Flag("contour")
	switch mode {
	case ligne:
		k := 0
		for i := 1; i < 3; i++ {
			if abs(d[i]) > abs(d[k]) {
				k = i
			}
		}
		step := cell{}
		step[k] = sign(d[k])
		c := a
		for i := 0; i <= abs(d[k]); i++ {
			if !add(c) {
				break
			}
			c = c.add(step)
		}
	case mur, sol:
		// Les deux axes du rectangle : u (x ou z) et v (y pour un mur, z pour un sol).
		u, v := 0, 1
		if mode == mur && abs(d[2]) > abs(d[0]) {
			u = 2
		}
		if mode == sol {
			v = 2
		}
		u0, u1 := span(a[u], b[u])
		v0, v1 := span(a[v], b[v])
		for j := v0; j <= v1; j++ {
			for i := u0; i <= u1; i++ {
				if contour && i != u0 && i != u1 && j != v0 && j != v1 {
					continue
				}
				c := a
				c[u], c[v] = i, j
				if !add(c) {
					return
				}
			}
		}
	}
	return
}

// mirrored rend les cases miroir d'une case (sans elle-même).
func mirrored(c cell) []cell {
	fx := func(c cell) cell { return cell{2*plane[0] - c[0], c[1], c[2]} }
	fz := func(c cell) cell { return cell{c[0], c[1], 2*plane[2] - c[2]} }
	var out []cell
	if flipX || client.Flag("double") {
		out = append(out, fx(c))
	}
	if !flipX || client.Flag("double") {
		out = append(out, fz(c))
	}
	if client.Flag("double") {
		out = append(out, fz(fx(c)))
	}
	kept := out[:0]
	for _, m := range out {
		if m != c {
			kept = append(kept, m)
		}
	}
	return kept
}

// ------------------------------------------------------------------------------------------------ les touches

func onPoint() {
	switch mode {
	case normal:
		client.Chat("Outils de construction : " + keyLabel("mode") + " choisit un mode (ligne, mur, sol, miroir).")
	case miroir:
		px, py, pz := client.PlayerPos()
		plane = cellAt(px, py, pz)
		d := look()
		// Le plan suit le regard : ce qui est à gauche se pose aussi à droite.
		flipX = math.Abs(d[2]) >= math.Abs(d[0])
		hasPlane, watches = true, nil
	default:
		if !hasA {
			c, ok := aimCell()
			if !ok {
				client.Chat("Outils de construction : visez un bloc pour marquer le premier coin.")
				return
			}
			a, hasA = c, true
			return
		}
		b, ok := endCell()
		if !ok {
			return
		}
		if _, isBlock := heldBlock(); !isBlock {
			client.Chat("Outils de construction : prenez en main le bloc à poser.")
			return
		}
		if !client.CanAct() {
			client.Chat("Outils de construction : ce serveur refuse les extensions qui agissent.")
			return
		}
		limit := int(client.Setting("maximum"))
		cells, over := shape(a, b, limit)
		if over {
			client.Chat("Outils de construction : la forme passe " + strconv.Itoa(limit) + " blocs (réglage « Blocs par forme »).")
			return
		}
		// D'abord le bas, puis du premier coin vers le second : chaque bloc trouve un appui dans les précédents.
		start := a
		sort.SliceStable(cells, func(i, j int) bool {
			if cells[i][1] != cells[j][1] {
				return cells[i][1] < cells[j][1]
			}
			di := abs(cells[i][0]-start[0]) + abs(cells[i][2]-start[2])
			dj := abs(cells[j][0]-start[0]) + abs(cells[j][2]-start[2])
			return di < dj
		})
		startJob(cells)
		hasA = false
	}
}

func onCancel() {
	switch {
	case job != nil:
		stopJob("annulée")
	case hasA:
		hasA = false
	case hasPlane:
		hasPlane, watches = false, nil
	}
}

// keyLabel rend le nom de la touche d'un réglage, ou « aucune ».
func keyLabel(setting string) string {
	shown, code := client.KeyName(setting)
	if code == "" {
		return "aucune"
	}
	return shown
}

// ------------------------------------------------------------------------------------------------ chaque image

// restock : la pile tenue vient de s'épuiser, une autre pile du même objet de la barre rapide la remplace.
func restock() {
	sel := client.Selected()
	it, ok := client.Held()
	if client.Flag("reappro") && job == nil && sel == lastSel && lastID != 0 && lastCount <= 2 && !ok && clock >= selectWait {
		if w, _ := client.Window(); w == "" && client.CanAct() && client.GameMode() != 3 {
			refill(lastID)
		}
	}
	lastSel, lastID, lastCount = sel, 0, 0
	if ok {
		lastID, lastCount = it.ID, it.Count
	}
}

// watchMirror suit les blocs que pose le joueur, pour les poser aussi de l'autre côté du plan.
func watchMirror(word string, isBlock bool) {
	// Le clic droit sur une face, un bloc en main : la case où il devrait paraître.
	if _, right := client.Buttons(); right && isBlock {
		if w, _ := client.Window(); w == "" {
			if c, ok := aimCell(); ok {
				if loaded, free, _ := state(c); loaded && free {
					known := false
					for _, w := range watches {
						known = known || w.at == c
					}
					if !known && len(watches) < 32 {
						watches = append(watches, watch{c, word, clock + 1})
					}
				}
			}
		}
	}
	kept := watches[:0]
	for _, w := range watches {
		b, ok := client.Block(float64(w.at[0]), float64(w.at[1]), float64(w.at[2]))
		switch {
		case ok && b.Word == w.word:
			if client.CanAct() {
				startJob(mirrored(w.at))
			}
		case clock < w.until:
			kept = append(kept, w)
		}
	}
	watches = kept
}

// drawPlane dessine le plan du miroir autour du joueur.
func drawPlane() {
	_, py, _ := client.PlayerPos()
	y0, y1 := math.Floor(py)-1, math.Floor(py)+5
	draw := func(alongX bool) {
		// Le plan coupe la case plane en deux : il passe par son milieu.
		if alongX {
			z := float64(plane[2]) + 0.5
			x0, x1 := float64(plane[0])-6, float64(plane[0])+7
			for _, x := range []float64{x0, float64(plane[0]) + 0.5, x1} {
				client.WorldLine(x, y0, z, x, y1, z, cyan, false)
			}
			client.WorldLine(x0, y0, z, x1, y0, z, cyan, false)
			client.WorldLine(x0, y1, z, x1, y1, z, cyan, false)
			return
		}
		x := float64(plane[0]) + 0.5
		z0, z1 := float64(plane[2])-6, float64(plane[2])+7
		for _, z := range []float64{z0, float64(plane[2]) + 0.5, z1} {
			client.WorldLine(x, y0, z, x, y1, z, cyan, false)
		}
		client.WorldLine(x, y0, z0, x, y0, z1, cyan, false)
		client.WorldLine(x, y1, z0, x, y1, z1, cyan, false)
	}
	// Retourner les x, c'est un plan x constant, qui s'étend le long des z.
	if flipX || client.Flag("double") {
		draw(false)
	}
	if !flipX || client.Flag("double") {
		draw(true)
	}
}

// preview dessine la forme à bâtir ; elle rend ce qu'il faut en dire.
func preview(word string, isBlock bool) string {
	name := modeNames[mode]
	if !hasA {
		if c, ok := aimCell(); ok {
			x, y, z := float64(c[0]), float64(c[1]), float64(c[2])
			client.WorldBox(x, y, z, x+1, y+1, z+1, yellow, false)
		}
		return name + " : " + keyLabel("point") + " marque le premier coin"
	}
	ax, ay, az := float64(a[0]), float64(a[1]), float64(a[2])
	client.WorldBox(ax, ay, az, ax+1, ay+1, az+1, client.White.Alpha(0.9), true)
	b, ok := endCell()
	if !ok {
		return name + " : visez le second coin"
	}
	limit := int(client.Setting("maximum"))
	cells, over := shape(a, b, limit)
	lo, hi := a, a
	free := 0
	ghosts := client.Flag("fantomes") && isBlock
	for _, c := range cells {
		for k := 0; k < 3; k++ {
			lo[k], hi[k] = min(lo[k], c[k]), max(hi[k], c[k])
		}
		if loaded, isFree, _ := state(c); loaded && isFree {
			free++
			if ghosts && free <= 400 {
				client.Ghost(float64(c[0]), float64(c[1]), float64(c[2]), word, 0.3)
			}
		}
	}
	col := yellow
	if over {
		col = red
	}
	client.WorldBox(float64(lo[0]), float64(lo[1]), float64(lo[2]), float64(hi[0]+1), float64(hi[1]+1), float64(hi[2]+1), col, true)
	if over {
		return name + " : plus de " + strconv.Itoa(limit) + " blocs"
	}
	msg := name + " : " + strconv.Itoa(free) + " bloc(s), " + keyLabel("point") + " pour bâtir"
	if it, ok := client.Held(); ok && isBlock && client.GameMode() != 1 {
		if have := client.CountOf(it.ID); have < free {
			msg += " (vous en avez " + strconv.Itoa(have) + ")"
		}
	}
	return msg
}

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.6))
	client.Text(x, y, t, c)
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			// Seulement en jeu : dans un écran du jeu, ces touches sont à lui.
			if w, _ := client.Window(); w != "" {
				return
			}
			switch key {
			case "mode":
				mode = (mode + 1) % modes
				hasA, note = false, 2
			case "point":
				onPoint()
			case "annuler":
				onCancel()
			}
		})
		client.OnHUD(func() {
			dt := frame()
			clock += dt
			note = math.Max(0, note-dt)
			restock()
			runJob()
			word, isBlock := heldBlock()

			label := ""
			switch mode {
			case normal:
				if note > 0 {
					label = "Construction : normal"
				}
			case miroir:
				if hasPlane {
					drawPlane()
					watchMirror(word, isBlock)
					label = "miroir : chaque bloc posé l'est aussi en face"
					if c, ok := aimCell(); ok && isBlock && client.Flag("fantomes") {
						for _, m := range mirrored(c) {
							if loaded, free, _ := state(m); loaded && free {
								client.Ghost(float64(m[0]), float64(m[1]), float64(m[2]), word, 0.3)
							}
						}
					}
				} else {
					label = "miroir : " + keyLabel("point") + " pose le plan là où vous êtes"
				}
				label = "Construction, " + label
			default:
				label = "Construction, " + preview(word, isBlock)
			}
			if job != nil {
				label = "Construction : " + strconv.Itoa(job.placed) + " posé(s), " + strconv.Itoa(len(job.todo)+len(job.flying)) + " à poser"
				if job.far > 0 {
					label += ", " + strconv.Itoa(job.far) + " trop loin"
				}
			}
			if label == "" {
				return
			}
			w, h := client.Screen()
			say(math.Floor((w-client.TextWidth(label))/2), math.Floor(h/2)+16, label, client.RGBA(1, 0.92, 0.7, 0.95))
		})
	})
}
