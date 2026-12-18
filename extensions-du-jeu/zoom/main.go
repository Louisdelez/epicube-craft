// Zoom : tenir une touche rapproche la vue en douceur (Zoomify, Ok Zoomer, Zume, Just Zoom, Camera Utils). Tant
// qu'on zoome, la molette change le zoom au lieu de la case de la barre rapide ; « x4 » s'écrit un instant sous le
// viseur. En bascule, la touche allume et éteint le zoom. Les bords de l'écran s'assombrissent un peu, comme dans
// une lunette.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Le zoom le plus faible que donne la molette.
const lowest = 1.25

var (
	toggled bool    // en bascule : le zoom est allumé
	wasOn   bool    // le zoom était demandé à l'image d'avant
	level   float64 // le zoom voulu (4 : quatre fois plus près)
	shown   float64 // le zoom à l'écran, qui rattrape level en douceur
	p       float64 // l'avancée de la transition, de 0 (vue normale) à 1 (zoomé)
	wheel   bool    // la molette est gardée pour le zoom
	note    float64 // les secondes qui restent à « x4 » sous le viseur
)

// La durée de l'image, en secondes.
func frame() float64 {
	fps := client.FPS()
	if fps <= 1 {
		return 1.0 / 60
	}
	return math.Min(1/fps, 0.1)
}

// Le zoom écrit court : « x4 », « x2.5 », « x12 ».
func label(z float64) string {
	if z >= 10 || math.Abs(z-math.Round(z)) < 0.05 {
		return "x" + strconv.Itoa(int(math.Round(z)))
	}
	return "x" + strconv.FormatFloat(z, 'f', 1, 64)
}

// Un anneau dégradé entre deux rectangles rentrés de in0 et in1 points dans l'écran, d'opacité a0 dehors et a1
// dedans.
func ring(w, h, in0, in1, a0, a1 float64) {
	o := client.Black.Alpha(a0)
	i := client.Black.Alpha(a1)
	x0, y0, x1, y1 := in0, in0, w-in0, h-in0
	u0, v0, u1, v1 := in1, in1, w-in1, h-in1
	client.Quad([4][2]float64{{x0, y0}, {x1, y0}, {u1, v0}, {u0, v0}}, [4]client.Color{o, o, i, i})
	client.Quad([4][2]float64{{x1, y0}, {x1, y1}, {u1, v1}, {u1, v0}}, [4]client.Color{o, o, i, i})
	client.Quad([4][2]float64{{x1, y1}, {x0, y1}, {u0, v1}, {u1, v1}}, [4]client.Color{o, o, i, i})
	client.Quad([4][2]float64{{x0, y1}, {x0, y0}, {u0, v0}, {u0, v1}}, [4]client.Color{o, o, i, i})
}

// Les bords assombris, d'opacité a au plus.
func vignette(a float64) {
	w, h := client.Screen()
	r := math.Min(w, h) * 0.3
	// Deux anneaux : l'ombre tombe vite près du bord, puis s'efface doucement.
	ring(w, h, 0, r*0.4, a, a*0.4)
	ring(w, h, r*0.4, r, a*0.4, 0)
}

func init() {
	client.Start(func() {
		client.HoldWheel(false)
		client.OnAction(func(key string) {
			if key == "zoom" && client.Flag("bascule") {
				toggled = !toggled
			}
		})
		client.OnScroll(func(dy float64) {
			if !wheel {
				return
			}
			// Un cran : 25 % de plus ou de moins ; un pavé tactile donne des fractions de cran.
			level *= math.Pow(1.25, math.Max(-3, math.Min(3, dy)))
			level = math.Max(lowest, math.Min(client.Setting("maximum"), level))
			note = 1.5
		})
		client.OnHUD(func() {
			dt := frame()
			on := client.Pressed("zoom")
			if client.Flag("bascule") {
				on = toggled
			} else {
				toggled = false
			}
			// Le zoom repart de son niveau de départ, sauf s'il faut garder le dernier.
			if on && !wasOn && (level == 0 || !client.Flag("garder")) {
				level = client.Setting("niveau")
				if p == 0 {
					shown = level
				}
			}
			wasOn = on
			if level == 0 {
				level = client.Setting("niveau")
			}
			level = math.Max(lowest, math.Min(client.Setting("maximum"), level))
			if shown < lowest {
				shown = level
			}

			// La transition : la vue se rapproche et revient en douceur.
			dur := client.Setting("transition") / 1000
			target := 0.0
			if on {
				target = 1
			}
			if dur <= 0 {
				p = target
				shown = level
			} else {
				step := dt / dur
				if p < target {
					p = math.Min(target, p+step)
				} else {
					p = math.Max(target, p-step)
				}
				// Le zoom de la molette se rattrape aussi en douceur (en proportion : de x2 à x4 comme de x8 à x16).
				k := 1 - math.Exp(-dt*14)
				shown = math.Exp(math.Log(shown) + (math.Log(level)-math.Log(shown))*k)
			}

			if want := on && client.Flag("molette"); want != wheel {
				wheel = want
				client.HoldWheel(want)
			}
			note = math.Max(0, note-dt)
			if p <= 0 {
				return
			}
			e := p * p * (3 - 2*p)
			client.Zoom(math.Pow(shown, -e))

			if client.Flag("vignette") {
				vignette(0.38 * e)
			}
			if note > 0 && on && client.Flag("indicateur") {
				a := math.Min(1, note/0.4)
				t := label(level)
				w, h := client.Screen()
				x := math.Floor((w - client.TextWidth(t)) / 2)
				y := math.Floor(h/2) + 12
				client.Text(x+1, y+1, t, client.Black.Alpha(0.7*a))
				client.Text(x, y, t, client.White.Alpha(a))
			}
		})
	})
}
