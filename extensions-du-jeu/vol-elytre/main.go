// Vol d'élytre : en vol plané, l'image penche dans les virages, comme un avion qui incline ses ailes (Do a Barrel
// Roll). Plus le joueur tourne vite, plus elle penche ; elle revient à plat en ligne droite et à l'atterrissage.
//
// En pilotage façon avion, la souris ne tourne plus la tête : de gauche à droite elle fait rouler, de haut en bas
// elle cabre ou pique, dans le repère des ailes. Ailes inclinées, le vol tourne de lui-même, et tirer sur la souris
// serre le virage. Le regard se donne au jeu à chaque image (il faut que le serveur accepte les extensions qui
// agissent) ; sans cela, seul le roulis de l'image reste.
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	roll     float64 // le roulis à l'écran, en degrés (positif : l'aile droite descend)
	rate     float64 // la vitesse de virage, en degrés par seconde, lissée
	lastH    float64
	hasLast  bool
	flipped  bool // la touche a inversé le réglage « avion »
	flying   bool // le pilotage façon avion tient le regard
	planeH   float64
	planeP   float64
	planeRol float64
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

func clamp(v, lo, hi float64) float64 { return math.Max(lo, math.Min(hi, v)) }

// ease rapproche v de target, d'autant plus vite que la douceur est faible.
func ease(v, target, dt float64) float64 {
	k := 2 + (100-client.Setting("douceur"))/100*18
	return v + (target-v)*(1-math.Exp(-dt*k))
}

// plane dit si le pilotage façon avion est voulu.
func plane() bool { return client.Flag("avion") != flipped }

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key != "bascule" {
				return
			}
			flipped = !flipped
			if plane() {
				client.Chat("Vol d'élytre : pilotage façon avion.")
			} else {
				client.Chat("Vol d'élytre : pilotage ordinaire.")
			}
		})
		client.OnHUD(func() {
			dt := frame()
			heading, pitch := client.Look()
			st := client.State()
			gliding := st.Gliding && !st.OnGround
			limit := client.Setting("maximum")

			// La vitesse de virage, d'une image à l'autre.
			if hasLast {
				turn := wrap(heading-lastH) / dt
				rate += (turn - rate) * (1 - math.Exp(-dt*10))
			}
			lastH, hasLast = heading, true

			switch {
			case gliding && plane() && client.CanAct():
				if !flying {
					flying = true
					planeH, planeP, planeRol = heading, pitch, roll
				}
				client.LockLook()
				mh, mp := client.MouseLook()
				planeRol = clamp(planeRol+mh, -limit, limit)
				if client.Flag("stabiliser") && math.Abs(mh) < 0.01 {
					planeRol *= math.Exp(-dt * 0.8)
				}
				r := planeRol * math.Pi / 180
				// Tirer sur la souris cabre dans le repère des ailes : ailes inclinées, cela serre le virage.
				planeP = clamp(planeP+mp*math.Cos(r), -89, 89)
				planeH += mp*math.Sin(r) + client.Setting("virage")*math.Sin(r)*dt
				planeH = math.Mod(planeH+360, 360)
				client.LookAt(planeH, planeP)
				roll = planeRol
			case gliding:
				flying = false
				target := clamp(rate*0.3*client.Setting("force")/100, -limit, limit)
				roll = ease(roll, target, dt)
			default:
				flying = false
				roll = ease(roll, 0, dt)
			}
			if math.Abs(roll) < 0.05 {
				roll = 0
				return
			}
			client.Roll(roll)
		})
	})
}
