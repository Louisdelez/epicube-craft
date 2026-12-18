// Touches de commandes : jusqu'à six touches, chacune envoie sa ligne dans le chat, un message ou une commande
// (Command Keys). Les touches se choisissent dans la roue de l'extension ; les lignes s'écrivent dans sa fenêtre
// (F12). {x}, {y} et {z} y deviennent la position du joueur.
//
// Les réglages ne gardent que des nombres et des touches : les lignes sont gardées dans le fichier lignes.txt de
// l'extension, le même pour tous les mondes, ou, si on le veut, dans la mémoire de chaque monde. Le jeu envoie deux
// lignes par seconde au plus, et le serveur juge chaque commande comme si le joueur l'avait tapée.
package main

import (
	"math"
	"strconv"
	"strings"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	count   = 6
	maxLine = 256
	file    = "lignes.txt"
	ww, wh  = 460.0, 180.0
	row     = 20.0
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
	plain  = client.RGBA(0.2, 0.18, 0.24, 1)
	green  = client.RGBA(0.18, 0.4, 0.22, 1)
	red    = client.RGBA(0.55, 0.15, 0.12, 1)
)

var (
	lines    [count]string
	loadedAt string // d'où viennent les lignes lues : le monde et le réglage
	open     bool
	editing  = -1 // la ligne qu'on écrit ; -1 : aucune
	buf      string
	frames   int
	hits     []hit
)

type hit struct {
	x, y, w, h float64
	do         func()
}

// ------------------------------------------------------------------------------------------------ les lignes

// source dit où sont les lignes : « fichier », ou le monde où l'on joue.
func source() string {
	if client.Flag("par_monde") {
		return "monde:" + client.Place()
	}
	return "fichier"
}

// load relit les lignes si l'endroit d'où elles viennent a changé (un autre monde, le réglage changé).
func load() {
	src := source()
	if src == loadedAt {
		return
	}
	loadedAt = src
	lines = [count]string{}
	if src == "fichier" {
		text, _ := client.ReadFile(file)
		for i, l := range strings.Split(text, "\n") {
			if i < count {
				lines[i] = strings.TrimRight(l, "\r")
			}
		}
		return
	}
	for i := range lines {
		lines[i], _ = client.Load("ligne" + strconv.Itoa(i+1))
	}
}

// save garde la ligne i là d'où viennent les lignes.
func save(i int) {
	if loadedAt == "fichier" {
		client.WriteFile(file, strings.Join(lines[:], "\n"))
		return
	}
	key := "ligne" + strconv.Itoa(i+1)
	if lines[i] == "" {
		client.Forget(key)
	} else {
		client.Store(key, lines[i])
	}
}

// fill remplace {x}, {y} et {z} par la case du joueur.
func fill(line string) string {
	if !strings.Contains(line, "{") {
		return line
	}
	x, y, z := client.PlayerPos()
	n := func(v float64) string { return strconv.Itoa(int(math.Floor(v))) }
	return strings.NewReplacer("{x}", n(x), "{y}", n(y), "{z}", n(z)).Replace(line)
}

// send envoie la ligne i.
func send(i int) {
	load()
	line := strings.TrimSpace(lines[i])
	if line == "" {
		client.Chat("Touches de commandes : la ligne " + strconv.Itoa(i+1) + " est vide (" + keyLabel("fenetre") + " pour l'écrire).")
		return
	}
	if !client.CanAct() {
		client.Chat("Touches de commandes : ce serveur refuse les extensions qui agissent.")
		return
	}
	// Deux lignes par seconde au plus : au-delà, on ne remplit pas la file.
	if client.Pending() > 20 {
		client.Chat("Touches de commandes : trop d'actions en attente, la ligne n'est pas partie.")
		return
	}
	line = fill(line)
	client.Say(line)
	if client.Flag("rappel") {
		client.Chat("> " + line)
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

// ------------------------------------------------------------------------------------------------ la fenêtre

func openWindow() {
	load()
	open, editing, buf = true, -1, ""
	client.OpenScreen()
}

func closeWindow() {
	commit()
	if open {
		open = false
		client.CloseScreen()
	}
}

// commit garde la ligne qu'on écrit.
func commit() {
	if editing < 0 {
		return
	}
	i := editing
	editing = -1
	text := strings.TrimSpace(buf)
	buf = ""
	if text != lines[i] {
		lines[i] = text
		save(i)
	}
}

func edit(i int) {
	commit()
	editing, buf = i, lines[i]
}

func within(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

func area(x, y, w, h float64, do func()) { hits = append(hits, hit{x, y, w, h, do}) }

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

// rbutton dessine un bouton qui finit en x ; il rend son bord gauche.
func rbutton(x, y float64, label string, bg client.Color, do func()) float64 {
	w := client.TextWidth(label) + 8
	x -= w
	mx, my := client.Mouse()
	if within(mx, my, x, y, w, 12) {
		bg = client.RGBA(bg.R+0.12, bg.G+0.12, bg.B+0.12, 1)
	}
	client.Rect(x, y, w, 12, bg)
	say(x+4, y+2, label, client.White)
	area(x, y, w, 12, do)
	return x
}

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

func draw() {
	frames++
	hits = hits[:0]
	client.Above()
	w, h := client.Screen()
	client.Rect(0, 0, w, h, client.Black.Alpha(0.35))
	x0, y0 := math.Floor((w-ww)/2), math.Floor((h-wh)/2)
	client.Rect(x0-1, y0-1, ww+2, wh+2, edge)
	client.Rect(x0, y0, ww, wh, panel)
	say(x0+6, y0+5, "Touches de commandes", golden)
	where := "pour tous les mondes"
	if loadedAt != "fichier" {
		where = "pour ce monde"
	}
	say(x0+12+client.TextWidth("Touches de commandes"), y0+5, where, dim)
	rbutton(x0+ww-4, y0+3, "×", plain, closeWindow)

	top := y0 + 24
	for i := 0; i < count; i++ {
		y := top + float64(i)*row
		if i%2 == 0 {
			client.Rect(x0+4, y-3, ww-8, row, client.White.Alpha(0.04))
		}
		key := keyLabel("touche" + strconv.Itoa(i+1))
		kc := client.White
		if key == "aucune" {
			kc = dim
		}
		say(x0+10, y+2, fitText(key, 70), kc)
		// Les boutons, de droite à gauche, puis le champ.
		bx := x0 + ww - 8
		bx = rbutton(bx, y, "Effacer", red, func() {
			if editing == i {
				editing, buf = -1, ""
			}
			if lines[i] != "" {
				lines[i] = ""
				save(i)
			}
		}) - 3
		bx = rbutton(bx, y, "Envoyer", green, func() {
			commit()
			send(i)
		}) - 6
		fx, fw := x0+86, bx-(x0+86)
		client.Rect(fx, y-1, fw, 14, client.Black.Alpha(0.55))
		if editing == i {
			client.Rect(fx, y-1, fw, 1, golden)
			caret := ""
			if (frames/30)%2 == 0 {
				caret = "_"
			}
			say(fx+4, y+2, tailText(buf, fw-14)+caret, client.White)
		} else if lines[i] == "" {
			say(fx+4, y+2, "cliquer pour écrire une ligne", dim.Alpha(0.6))
		} else {
			say(fx+4, y+2, fitText(lines[i], fw-8), client.White)
		}
		area(fx, y-1, fw, 14, func() { edit(i) })
	}
	hy := top + count*row + 4
	say(x0+10, hy, "Une ligne qui commence par / est une commande ; {x} {y} {z} : votre position.", dim)
	say(x0+10, hy+12, "Les touches se choisissent dans la roue de l'extension (Paramètres, Extensions).", dim)
	hint := "Entrée : garder la ligne, Tab : la suivante"
	if editing < 0 {
		hint = strconv.Itoa(len([]rune(strings.Join(lines[:], "")))) + " caractères"
	}
	say(x0+10, hy+24, hint, dim)
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key == "fenetre" && open {
				closeWindow()
				return
			}
			// Seulement en jeu : pas dans sa fenêtre, ni dans un écran du jeu.
			if w, _ := client.Window(); open || w != "" {
				return
			}
			if key == "fenetre" {
				openWindow()
				return
			}
			if n, ok := strings.CutPrefix(key, "touche"); ok {
				if i, err := strconv.Atoi(n); err == nil && i >= 1 && i <= count {
					send(i - 1)
				}
			}
		})
		client.OnKey(func(key string) {
			if !open || editing < 0 {
				return
			}
			switch key {
			case "Backspace":
				if r := []rune(buf); len(r) > 0 {
					buf = string(r[:len(r)-1])
				}
			case "Enter", "NumpadEnter":
				commit()
			case "Tab":
				edit((editing + 1) % count)
			}
		})
		client.OnText(func(t string) {
			if !open || editing < 0 {
				return
			}
			for _, r := range t {
				if unicode.IsPrint(r) && len([]rune(buf)) < maxLine {
					buf += string(r)
				}
			}
		})
		client.OnClick(func(x, y float64, b int) {
			if !open {
				return
			}
			for i := len(hits) - 1; i >= 0; i-- {
				if h := hits[i]; within(x, y, h.x, h.y, h.w, h.h) {
					h.do()
					return
				}
			}
			commit()
		})
		client.OnClose(func() {
			commit()
			open = false
		})
		client.OnHUD(func() {
			if !open {
				return
			}
			load()
			draw()
		})
	})
}
