// Ce que l'extension lit du monde : les cases libres et pleines, les faces, la portée, le bloc tenu, le corps du
// joueur.
package main

import (
	"math"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// cell est une case du monde.
type cell [3]int

func cellAt(x, y, z float64) cell {
	return cell{int(math.Floor(x)), int(math.Floor(y)), int(math.Floor(z))}
}

func (c cell) add(d cell) cell { return cell{c[0] + d[0], c[1] + d[1], c[2] + d[2]} }

// Les six voisins d'une case, dans l'ordre où on les essaie comme appui : dessous d'abord, puis les côtés, puis
// dessus.
var around = []cell{{0, -1, 0}, {1, 0, 0}, {-1, 0, 0}, {0, 0, 1}, {0, 0, -1}, {0, 1, 0}}

// faceTo rend la face de la case a tournée vers sa voisine b (comme Put l'attend).
func faceTo(a, b cell) string {
	switch {
	case b[0] > a[0]:
		return "est"
	case b[0] < a[0]:
		return "ouest"
	case b[1] > a[1]:
		return "haut"
	case b[1] < a[1]:
		return "bas"
	case b[2] > a[2]:
		return "sud"
	}
	return "nord"
}

// state dit d'une case : chargée, libre (l'air, l'eau, la lave : un bloc s'y pose), et son mot.
func state(c cell) (loaded, free bool, word string) {
	b, ok := client.Block(float64(c[0]), float64(c[1]), float64(c[2]))
	if !ok {
		return false, false, ""
	}
	switch b.Word {
	case "air", "eau", "lave":
		return true, true, b.Word
	}
	return true, false, b.Word
}

// Les blocs qui s'utilisent d'un clic droit (ils s'ouvriraient au lieu de recevoir le bloc) : rangements, fours,
// établis, portes, leviers, panneaux, futons... Le jeu ne dit pas quels blocs s'utilisent : la liste suit leurs noms.
var busyParts = []string{"coffre", "tansu", "jubako", "karakuri", "tremie", "alambic", "fourneau", "tatara", "gril_",
	"etabli", "ishikiri", "kajiba", "shodana", "kendai", "bonsho", "levier", "sceau", "tambour", "relais", "balance",
	"compost", "porte", "age_buta", "portillon", "kanban", "futon", "tokonoma", "ezudai", "etagere", "tama_du"}

func busy(word string) bool {
	if word == "taru" || word == "kama" || word == "ema" || strings.HasPrefix(word, "taru_") || strings.HasPrefix(word, "ema_") {
		return true
	}
	for _, p := range busyParts {
		if strings.Contains(word, p) {
			return true
		}
	}
	return false
}

// support rend une case pleine contre laquelle poser dans c (d'abord pref, si elle va) ; ok est faux s'il n'y en a
// pas, ou si la partie du monde n'est pas chargée.
func support(c cell, pref *cell) (cell, bool) {
	try := func(s cell) bool {
		loaded, free, word := state(s)
		return loaded && !free && !busy(word)
	}
	if pref != nil && try(*pref) {
		return *pref, true
	}
	for _, d := range around {
		if s := c.add(d); try(s) {
			return s, true
		}
	}
	return cell{}, false
}

// eye rend la position de l'œil du joueur.
func eye() (x, y, z float64) {
	px, py, pz := client.PlayerPos()
	h := 1.62
	if client.State().Sneaking {
		h = 1.32
	}
	return px, py + h, pz
}

// reach dit si le centre de la case est à portée de l'œil.
func reach(c cell, r float64) bool {
	ex, ey, ez := eye()
	dx, dy, dz := float64(c[0])+0.5-ex, float64(c[1])+0.5-ey, float64(c[2])+0.5-ez
	return dx*dx+dy*dy+dz*dz <= r*r
}

// tryGhost essaie de dessiner un mot en fantôme, loin sous le monde : le jeu refuse un mot qu'il ne connaît pas
// (un objet qui n'est pas un bloc).
func tryGhost(word string) (ok bool) {
	defer func() {
		if recover() != nil {
			ok = false
		}
	}()
	client.Ghost(0, -4096, 0, word, 0.05)
	return true
}

// Les objets déjà essayés : leur mot de bloc, ou "" s'ils ne se posent pas.
var blockOf = map[int]string{}

// heldBlock rend le mot du bloc tenu en main ; ok est faux si l'objet tenu n'est pas un bloc.
func heldBlock() (string, bool) {
	it, ok := client.Held()
	if !ok || it.Count <= 0 {
		return "", false
	}
	if w, seen := blockOf[it.ID]; seen {
		return w, w != ""
	}
	sh, ok := client.SheetAt("main")
	w := ""
	if ok && sh.Word != "" && sh.Tool == "" && sh.ArmorPiece == 0 && tryGhost(sh.Word) {
		w = sh.Word
	}
	blockOf[it.ID] = w
	return w, w != ""
}

// inPlayer dit si la case touche le corps du joueur (un bloc ne s'y pose pas).
func inPlayer(c cell) bool {
	px, py, pz := client.PlayerPos()
	x, y, z := float64(c[0]), float64(c[1]), float64(c[2])
	return px+0.3 > x && px-0.3 < x+1 && pz+0.3 > z && pz-0.3 < z+1 && py < y+1 && py+1.8 > y
}

// look rend la direction du regard, de longueur 1.
func look() [3]float64 {
	heading, pitch := client.Look()
	h, p := heading*math.Pi/180, pitch*math.Pi/180
	return [3]float64{math.Sin(h) * math.Cos(p), math.Sin(p), -math.Cos(h) * math.Cos(p)}
}

// faceDir rend le pas d'une case vers une face.
func faceDir(face string) cell {
	switch face {
	case "est":
		return cell{1, 0, 0}
	case "ouest":
		return cell{-1, 0, 0}
	case "haut":
		return cell{0, 1, 0}
	case "bas":
		return cell{0, -1, 0}
	case "sud":
		return cell{0, 0, 1}
	}
	return cell{0, 0, -1}
}
