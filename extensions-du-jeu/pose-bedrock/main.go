// Pose façon Bedrock : un bloc en main, le clic droit dans le vide pose le bloc devant soi, au bord de ce sur quoi
// l'on marche (Bridging Mod, Reacharound, Pro Placer). En regardant en bas, il le pose sous ses pieds, au saut ou
// au-dessus du vide. Le clic tenu pose encore, au rythme réglé ; en pose en ligne, la direction et la hauteur du
// premier bloc tiennent tant que le clic dure (Accurate Block Placement) : on recule en ligne droite. Un fantôme
// montre où ira le bloc.
//
// Quand le joueur vise un bloc, l'extension ne fait rien : le clic droit du jeu pose déjà. Chaque pose passe par le
// serveur, qui juge la portée et le reste : l'extension relit le monde avant chacune.
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	clock   float64 // les secondes depuis le départ
	holding bool    // le clic droit (ou la touche) est tenu
	wait    float64 // les secondes avant la pose suivante
	lastPut cell    // la dernière case demandée au serveur, et quand
	lastAt  = -10.0

	// La pose en ligne : la hauteur, la direction (un pas d'une case) et la case de départ du premier bloc.
	lineY    int
	lineDir  cell
	lineFrom cell
	lineOn   bool
)

// La durée de l'image, en secondes.
func frame() float64 {
	fps := client.FPS()
	if fps <= 1 {
		return 1.0 / 60
	}
	return math.Min(1/fps, 0.1)
}

// feetLayer rend la couche des blocs sous les pieds : celle sur laquelle on marche, ou la première sous soi au
// saut.
func feetLayer(py float64) int { return int(math.Floor(py+0.001)) - 1 }

// cardinal rend le pas d'une case vers où l'on regarde (est, ouest, sud ou nord).
func cardinal(heading float64) cell {
	dx, dz := math.Sin(heading*math.Pi/180), -math.Cos(heading*math.Pi/180)
	if math.Abs(dx) >= math.Abs(dz) {
		if dx > 0 {
			return cell{1, 0, 0}
		}
		return cell{-1, 0, 0}
	}
	if dz > 0 {
		return cell{0, 0, 1}
	}
	return cell{0, 0, -1}
}

// columns rend les colonnes que traverse une demi-droite partie de (x, z) vers (dx, dz), sans la première : chaque
// colonne touche la précédente par une face.
func columns(x, z, dx, dz float64, n int) [][2]int {
	cx, cz := int(math.Floor(x)), int(math.Floor(z))
	sx, sz := 1, 1
	if dx < 0 {
		sx = -1
	}
	if dz < 0 {
		sz = -1
	}
	inf := math.Inf(1)
	tx, tz, ddx, ddz := inf, inf, inf, inf
	if dx != 0 {
		ddx = 1 / math.Abs(dx)
		edge := float64(cx)
		if sx > 0 {
			edge++
		}
		tx = (edge - x) / dx
	}
	if dz != 0 {
		ddz = 1 / math.Abs(dz)
		edge := float64(cz)
		if sz > 0 {
			edge++
		}
		tz = (edge - z) / dz
	}
	out := make([][2]int, 0, n)
	for len(out) < n {
		if tx < tz {
			cx += sx
			tx += ddx
		} else {
			cz += sz
			tz += ddz
		}
		out = append(out, [2]int{cx, cz})
	}
	return out
}

// spot est une pose possible : la case à remplir, et la face de l'appui contre laquelle poser.
type spot struct {
	at, on cell
	face   string
}

// along cherche la première case libre d'un chemin de cases ; la case d'avant sert d'appui si elle peut.
func along(path []cell, r float64) (spot, bool) {
	for i, c := range path {
		loaded, free, _ := state(c)
		if !loaded {
			return spot{}, false
		}
		if !free {
			continue
		}
		if !reach(c, r) {
			return spot{}, false
		}
		var pref *cell
		if i > 0 {
			pref = &path[i-1]
		}
		s, ok := support(c, pref)
		if !ok {
			return spot{}, false
		}
		return spot{c, s, faceTo(s, c)}, true
	}
	return spot{}, false
}

// plan cherche où poser le bloc.
func plan() (spot, bool) {
	px, py, pz := client.PlayerPos()
	heading, pitch := client.Look()
	r := client.Setting("portee")
	y := feetLayer(py)
	feet := cell{int(math.Floor(px)), y, int(math.Floor(pz))}

	// En regardant en bas : sous ses pieds, si c'est vide.
	if client.Flag("dessous") && pitch <= -55 {
		if loaded, free, _ := state(feet); loaded && free {
			if s, ok := support(feet, &cell{feet[0], y - 1, feet[2]}); ok && reach(feet, r) {
				return spot{feet, s, faceTo(s, feet)}, true
			}
		}
	}
	if pitch > 0 && !(holding && lineOn) {
		return spot{}, false
	}

	// La pose en ligne : tout droit depuis le premier bloc, à sa hauteur.
	if holding && lineOn {
		// La case de la ligne à hauteur du joueur, puis les suivantes.
		k := 0
		if lineDir[0] != 0 {
			k = (feet[0] - lineFrom[0]) * lineDir[0]
		} else {
			k = (feet[2] - lineFrom[2]) * lineDir[2]
		}
		k = max(k-1, 0)
		path := make([]cell, 0, 6)
		for i := k; i < k+6; i++ {
			path = append(path, cell{lineFrom[0] + lineDir[0]*i, lineY, lineFrom[2] + lineDir[2]*i})
		}
		return along(path, r)
	}

	// Devant soi : les colonnes que traverse le regard, à la couche sous les pieds.
	h := heading * math.Pi / 180
	path := []cell{feet}
	for _, c := range columns(px, pz, math.Sin(h), -math.Cos(h), 4) {
		path = append(path, cell{c[0], y, c[1]})
	}
	return along(path, r)
}

func reset() {
	holding, lineOn = false, false
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			dt := frame()
			clock += dt
			if !client.CanAct() {
				reset()
				return
			}
			// Seulement en jeu : ni écran du jeu, ni chat ouvert.
			if w, _ := client.Window(); w != "" {
				reset()
				return
			}
			if _, open := client.ChatInput(); open {
				reset()
				return
			}
			word, isBlock := heldBlock()
			if !isBlock {
				reset()
				return
			}
			// Le clic droit ne compte que si le jeu a la souris (pas dans un menu ni une fenêtre).
			_, right := client.Buttons()
			want := (right && client.Flag("clic") && client.InGame()) || client.Pressed("touche")
			if !want {
				reset()
			}
			// Un bloc visé : le clic droit du jeu s'en charge.
			if _, aimed := client.Target(); aimed {
				return
			}
			if want && !holding {
				holding, wait = true, 0
			}
			s, ok := plan()
			if !ok {
				return
			}
			if client.Flag("fantome") {
				x, y, z := float64(s.at[0]), float64(s.at[1]), float64(s.at[2])
				client.Ghost(x, y, z, word, 0.4)
				client.WorldBox(x, y, z, x+1, y+1, z+1, client.White.Alpha(0.5), false)
			}
			if !holding {
				return
			}
			wait -= dt
			if wait > 0 || client.Pending() > 2 {
				return
			}
			// La même case vient d'être demandée : on attend que le serveur réponde.
			if s.at == lastPut && clock-lastAt < 0.5 {
				return
			}
			if client.Flag("ligne") && !lineOn {
				heading, _ := client.Look()
				lineY, lineDir, lineFrom, lineOn = s.at[1], cardinal(heading), s.at, true
			}
			client.Put(float64(s.on[0]), float64(s.on[1]), float64(s.on[2]), s.face)
			lastPut, lastAt = s.at, clock
			wait = 1 / math.Max(1, client.Setting("cadence"))
		})
	})
}
