// Troisième personne : une touche passe de la vue normale à la vue de derrière, puis à la vue d'épaule, et revient
// (Better Third Person, Shoulder Surfing, Leawind's Third Person). Tenir la touche du regard libre tourne la caméra
// autour du joueur sans le tourner (Freelook) ; lâchée, elle revient derrière lui en douceur. Avec la molette, tant
// que le regard libre est tenu, la caméra s'approche ou recule.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Les vues, dans l'ordre de la touche.
const (
	normal = iota
	behind
	shoulder
)

var names = [3]string{"Vue : normale", "Vue : derrière", "Vue : épaule"}

var (
	mode             int
	dist, side       float64 // la caméra telle qu'elle est, qui rattrape la vue voulue
	yawOff, pitchOff float64 // ce que le regard libre a tourné (degrés)
	far, near        float64 // les distances derrière et à l'épaule, que la molette change
	farSet, nearSet  float64 // les réglages d'où elles viennent : changés, ils reprennent la main
	wheel            bool    // la molette est gardée pour la distance
	note             string  // un mot au milieu de l'écran (la vue, la distance)
	noteLeft         float64 // ses secondes qui restent
)

// La durée de l'image, en secondes.
func frame() float64 {
	fps := client.FPS()
	if fps <= 1 {
		return 1.0 / 60
	}
	return math.Min(1/fps, 0.1)
}

// Un angle ramené entre -180 et 180 degrés.
func wrap(a float64) float64 {
	a = math.Mod(a+180, 360)
	if a < 0 {
		a += 360
	}
	return a - 180
}

func say(text string) { note, noteLeft = text, 1.5 }

// Les distances suivent leurs réglages, sauf ce que la molette en a fait depuis.
func distances() {
	if s := client.Setting("distance"); s != farSet {
		far, farSet = s, s
	}
	if s := client.Setting("distance_epaule"); s != nearSet {
		near, nearSet = s, s
	}
}

func blocks(d float64) string {
	return "Distance : " + strconv.FormatFloat(math.Round(d*2)/2, 'f', -1, 64) + " blocs"
}

func init() {
	client.Start(func() {
		client.HoldWheel(false)
		client.OnAction(func(key string) {
			// F3 + F4 est le sélecteur de mode de jeu : ce n'est pas pour nous.
			if key != "vue" || client.KeyDown("F3") {
				return
			}
			mode = (mode + 1) % 3
			say(names[mode])
		})
		client.OnScroll(func(dy float64) {
			if !wheel {
				return
			}
			step := -math.Max(-3, math.Min(3, dy)) * 0.5
			if mode == shoulder {
				near = math.Max(1, math.Min(12, near+step))
				say(blocks(near))
			} else {
				far = math.Max(1, math.Min(12, far+step))
				say(blocks(far))
			}
		})
		client.OnHUD(func() {
			dt := frame()
			distances()

			// Le regard libre : la souris tourne la caméra, plus le joueur.
			free := client.Pressed("regard") && (mode != normal || client.Flag("regard_normal"))
			if free {
				client.LockLook()
				mh, mp := client.MouseLook()
				_, pitch := client.Look()
				yawOff = wrap(yawOff + mh)
				pitchOff = math.Max(-89-pitch, math.Min(89-pitch, pitchOff+mp))
			} else {
				// Lâché : la caméra revient derrière le joueur.
				k := 1 - math.Exp(-dt*8)
				yawOff -= yawOff * k
				pitchOff -= pitchOff * k
				if math.Abs(yawOff) < 0.05 && math.Abs(pitchOff) < 0.05 {
					yawOff, pitchOff = 0, 0
				}
			}

			wantDist, wantSide := 0.0, 0.0
			switch {
			case mode == shoulder:
				wantDist, wantSide = near, client.Setting("epaule")/100
			case mode == behind || free || yawOff != 0 || pitchOff != 0:
				wantDist = far
			}
			k := 1.0
			if client.Flag("douce") {
				k = 1 - math.Exp(-dt*10)
			}
			dist += (wantDist - dist) * k
			side += (wantSide - side) * k

			if want := free && client.Flag("molette"); want != wheel {
				wheel = want
				client.HoldWheel(want)
			}

			// De retour à la vue normale : la caméra rentre dans la tête, puis rend la main au jeu.
			if mode == normal && !free && dist < 0.5 && math.Abs(yawOff) < 1 && math.Abs(pitchOff) < 1 {
				dist, side, yawOff, pitchOff = 0, 0, 0, 0
			} else {
				client.Orbit(dist, yawOff, pitchOff, side)
			}

			if noteLeft > 0 {
				noteLeft -= dt
				a := math.Min(1, noteLeft/0.4)
				w, h := client.Screen()
				x := math.Floor((w - client.TextWidth(note)) / 2)
				y := math.Floor(h/2) - 28
				client.Text(x+1, y+1, note, client.Black.Alpha(0.7*a))
				client.Text(x, y, note, client.White.Alpha(a))
			}
		})
	})
}
