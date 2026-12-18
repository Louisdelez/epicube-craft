package main

import (
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// Les repères de la mini-carte (sa mémoire, lue grâce à "lit" dans extension.json) : relus toutes les deux
// secondes, montrés sur la carte du monde qu'on regarde.

type mark struct {
	x, z  float64
	dim   int
	color int
	name  string
}

var (
	marks     []mark
	marksRead = -1000
	frames    int
)

// Les couleurs de la mini-carte, dans le même ordre.
var markColors = [...]client.Color{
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

func readMarks() {
	marks = marks[:0]
	last := 0
	if v, ok := client.LoadOf("mini-carte", "compteur"); ok {
		last, _ = strconv.Atoi(strings.TrimSpace(v))
	}
	for n := 1; n <= last && n <= 500; n++ {
		v, ok := client.LoadOf("mini-carte", "pp:"+strconv.Itoa(n))
		if !ok {
			continue
		}
		f := strings.SplitN(v, " ", 7)
		if len(f) < 7 || f[5] == "0" {
			continue
		}
		num := func(s string) int { i, _ := strconv.Atoi(s); return i }
		marks = append(marks, mark{x: float64(num(f[0])) + 0.5, z: float64(num(f[2])) + 0.5, dim: num(f[3]), color: max(num(f[4]), 0) % len(markColors), name: f[6]})
	}
	if v, ok := client.LoadOf("mini-carte", "mort"); ok {
		if f := strings.Fields(v); len(f) >= 5 && f[4] != "0" {
			num := func(s string) int { i, _ := strconv.Atoi(s); return i }
			marks = append(marks, mark{x: float64(num(f[0])) + 0.5, z: float64(num(f[2])) + 0.5, dim: num(f[3]), color: -1, name: "Dernière mort"})
		}
	}
}

// drawMarks dessine les repères du monde regardé ; (cx, cz) au centre de l'écran, zoom points par bloc.
func drawMarks(w, h, cx, cz, zoom float64, dim int) {
	frames++
	if frames-marksRead >= 120 {
		marksRead = frames
		func() {
			// La mini-carte éteinte ou absente : pas de repères, sans erreur.
			defer func() { _ = recover() }()
			readMarks()
		}()
	}
	for _, m := range marks {
		if m.dim != dim {
			continue
		}
		x, y := w/2+(m.x-cx)*zoom, h/2+(m.z-cz)*zoom
		if x < -40 || x > w+40 || y < -12 || y > h+12 {
			continue
		}
		c := client.RGBA(0.85, 0.85, 0.85, 1)
		if m.color >= 0 {
			c = markColors[m.color]
		}
		client.Rect(x-3, y-3, 6, 6, client.Black.Alpha(0.8))
		client.Rect(x-2, y-2, 4, 4, c)
		say(x+5, y-4, m.name, client.White)
	}
}
