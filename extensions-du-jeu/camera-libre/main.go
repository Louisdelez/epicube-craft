// Caméra libre : une touche détache la caméra des yeux du joueur, qui s'arrête là où il est (Freecam). Elle vole
// avec les touches de déplacement (leur place sur le clavier : ZQSD en AZERTY, WASD en QWERTY), monte avec Espace,
// descend avec Maj, va plus vite avec Ctrl, et passe à travers les blocs : c'est une triche. La même touche la
// ramène ; la mort ou un changement de monde aussi.
package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	on            bool
	x, y, z       float64 // la caméra
	vx, vy, vz    float64 // sa vitesse, en blocs par seconde
	heading, tilt float64 // son regard (degrés), qui rattrape aim en douceur si on le veut
	aimH, aimP    float64 // le regard que donne la souris
	dim           int     // le monde où elle s'est détachée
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

func axis(plus, minus string) float64 {
	v := 0.0
	if client.KeyDown(plus) {
		v++
	}
	if client.KeyDown(minus) {
		v--
	}
	return v
}

// Le nom de la touche du réglage, "" s'il n'en a pas.
func keyName() string {
	shown, code := client.KeyName("touche")
	if code == "" {
		return ""
	}
	return shown
}

// Détache la caméra aux yeux du joueur, regard compris.
func start() {
	px, py, pz := client.PlayerPos()
	x, y, z = px, py+1.62, pz
	vx, vy, vz = 0, 0, 0
	aimH, aimP = client.Look()
	heading, tilt = aimH, aimP
	dim = client.Dimension()
	on = true
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key != "touche" {
				return
			}
			if on {
				on = false
			} else {
				start()
			}
		})
		client.OnHUD(func() {
			if !on {
				return
			}
			if hp, _ := client.Health(); hp <= 0 || client.Dimension() != dim {
				on = false
				return
			}
			dt := frame()
			client.Freeze()

			// Le regard : la souris tourne la caméra (le joueur ne bouge plus).
			mh, mp := client.MouseLook()
			aimH = wrap(aimH + mh)
			aimP = math.Max(-89, math.Min(89, aimP+mp))
			if client.Flag("regard_doux") {
				k := 1 - math.Exp(-dt*12)
				heading = wrap(heading + wrap(aimH-heading)*k)
				tilt += (aimP - tilt) * k
			} else {
				heading, tilt = aimH, aimP
			}

			// Le déplacement, d'après les touches par leur place sur le clavier.
			fwd := axis("KeyW", "KeyS")
			right := axis("KeyD", "KeyA")
			up := axis("Space", "ShiftLeft")
			h, p := heading*math.Pi/180, tilt*math.Pi/180
			// Le nord est vers -z, l'est vers +x (comme Look).
			fx, fy, fz := math.Sin(h), 0.0, -math.Cos(h)
			if client.Flag("suivre") {
				fx, fy, fz = fx*math.Cos(p), math.Sin(p), fz*math.Cos(p)
			}
			rx, rz := math.Cos(h), math.Sin(h)
			wx := fx*fwd + rx*right
			wy := fy*fwd + up
			wz := fz*fwd + rz*right
			if n := math.Sqrt(wx*wx + wy*wy + wz*wz); n > 1 {
				wx, wy, wz = wx/n, wy/n, wz/n
			}
			// Un écran du jeu ouvert : les touches vont à lui, la caméra ralentit et s'arrête.
			if kind, _ := client.Window(); kind != "" {
				wx, wy, wz = 0, 0, 0
			}
			speed := client.Setting("vitesse")
			if client.KeyDown("ControlLeft") {
				speed *= client.Setting("rapide")
			}
			wx, wy, wz = wx*speed, wy*speed, wz*speed

			// La douceur : la vitesse rattrape celle des touches, vite (0) ou lentement (1).
			soft := client.Setting("douceur")
			if soft <= 0 {
				vx, vy, vz = wx, wy, wz
			} else {
				k := 1 - math.Exp(-dt*(40-37*soft))
				vx += (wx - vx) * k
				vy += (wy - vy) * k
				vz += (wz - vz) * k
			}
			x += vx * dt
			y += vy * dt
			z += vz * dt
			y = math.Max(-512, math.Min(1024, y))
			client.FreeCam(x, y, z, heading, tilt)

			// Le viseur ne vise plus rien : c'est le joueur, là-bas, qui viserait.
			client.Hide("viseur")
			if client.Flag("rappel") {
				t := "Caméra libre"
				if k := keyName(); k != "" {
					t += " - " + k + " pour revenir"
				}
				w, _ := client.Screen()
				top := client.Taken().Top
				tx := math.Floor((w - client.TextWidth(t)) / 2)
				client.Rect(tx-3, top+2, client.TextWidth(t)+6, 12, client.Shadow)
				client.Text(tx, top+4, t, client.RGBA(1, 0.85, 0.45, 1))
				client.Reserve("haut", top+16, 0)
			}
		})
	})
}
