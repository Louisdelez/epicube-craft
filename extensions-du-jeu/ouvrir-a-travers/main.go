// Ouvrir à travers : en visant un panneau (kanban, ema) ou une entité accrochée (tokonoma, kakejiku) posé sur un
// rangement, une touche ouvre le rangement de derrière (ClickThrough Plus). Le clic droit sur un panneau l'écrit et
// sur une tokonoma tourne l'objet exposé : le jeu ne laisse pas une extension annuler ce clic, alors c'est une
// touche ; sur un kakejiku, que le clic droit ne change pas, le clic droit ouvre aussi.
//
// Le rangement est la première case pleine que traverse le regard derrière ce que l'on vise. L'extension demande au
// serveur de l'ouvrir comme d'un clic droit sur sa face ; s'il ne s'ouvre pas (trop loin, protégé), elle le dit.
package main

import (
	"math"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// La portée jusqu'au centre du rangement : celle du serveur est de 7 blocs depuis l'œil.
const reachMax = 6.5

type cell [3]int

var (
	clock     float64
	asked     float64 // l'instant où l'on a demandé d'ouvrir ; 0 : rien en attente
	askedName string
	wasRight  bool
)

// La durée de l'image, en secondes.
func frame() float64 {
	fps := client.FPS()
	if fps <= 1 {
		return 1.0 / 60
	}
	return math.Min(1/fps, 0.1)
}

func sign(word string) bool {
	return strings.HasPrefix(word, "kanban") || word == "ema" || strings.HasPrefix(word, "ema_")
}

func hanging(word string) bool {
	return word == "kakejiku" || word == "tokonoma" || word == "hotaru_tokonoma"
}

// Les rangements et les blocs à fenêtre qu'on ouvre ainsi, par leur mot.
var openParts = []string{"coffre", "tansu", "jubako", "distributeur_karakuri", "lanceur_karakuri", "artisan_karakuri",
	"tremie", "alambic", "fourneau", "tatara", "gril_shichirin"}

func container(word string) bool {
	if word == "taru" || strings.HasPrefix(word, "taru_") {
		return true
	}
	for _, p := range openParts {
		if strings.Contains(word, p) {
			return true
		}
	}
	return false
}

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

// eye rend la position de l'œil du joueur.
func eye() [3]float64 {
	px, py, pz := client.PlayerPos()
	h := 1.62
	if client.State().Sneaking {
		h = 1.32
	}
	return [3]float64{px, py + h, pz}
}

// ray rend les cases que traverse le regard depuis l'œil, sur dist blocs, dans l'ordre.
func ray(dist float64) []cell {
	o := eye()
	heading, pitch := client.Look()
	hr, pr := heading*math.Pi/180, pitch*math.Pi/180
	d := [3]float64{math.Sin(hr) * math.Cos(pr), math.Sin(pr), -math.Cos(hr) * math.Cos(pr)}
	var c cell
	var step cell
	var tMax, tDelta [3]float64
	for k := 0; k < 3; k++ {
		c[k] = int(math.Floor(o[k]))
		switch {
		case d[k] > 0:
			step[k], tDelta[k], tMax[k] = 1, 1/d[k], (float64(c[k])+1-o[k])/d[k]
		case d[k] < 0:
			step[k], tDelta[k], tMax[k] = -1, -1/d[k], (float64(c[k])-o[k])/d[k]
		default:
			tDelta[k], tMax[k] = math.Inf(1), math.Inf(1)
		}
	}
	out := []cell{c}
	for len(out) < 32 {
		k := 0
		if tMax[1] < tMax[k] {
			k = 1
		}
		if tMax[2] < tMax[k] {
			k = 2
		}
		if tMax[k] > dist {
			break
		}
		c[k] += step[k]
		tMax[k] += tDelta[k]
		out = append(out, c)
	}
	return out
}

// behind cherche le rangement derrière ce que l'on vise : sa case, la face par où le regard y entre, son nom.
func behind() (at cell, face, name string, ok bool) {
	t, aimed := client.Target()
	if !aimed {
		return
	}
	isSign := t.Kind == "bloc" && sign(t.Word)
	if !isSign && !(t.Kind != "bloc" && t.Kind != "joueur" && hanging(t.Word)) {
		return
	}
	path := ray(reachMax + 1)
	for i, c := range path {
		b, loaded := client.Block(float64(c[0]), float64(c[1]), float64(c[2]))
		if !loaded {
			return
		}
		// Le vide, et les panneaux eux-mêmes : on regarde à travers.
		if b.Word == "air" || b.Word == "eau" || b.Word == "lave" || sign(b.Word) {
			continue
		}
		if !container(b.Word) || i == 0 {
			return
		}
		e := eye()
		dx, dy, dz := float64(c[0])+0.5-e[0], float64(c[1])+0.5-e[1], float64(c[2])+0.5-e[2]
		if dx*dx+dy*dy+dz*dz > reachMax*reachMax {
			return
		}
		return c, faceTo(c, path[i-1]), b.Name, true
	}
	return
}

// open demande au serveur d'ouvrir le rangement derrière ce que l'on vise ; faux s'il n'y en a pas.
func open() bool {
	if !client.CanAct() {
		return false
	}
	if w, _ := client.Window(); w != "" {
		return false
	}
	at, face, name, ok := behind()
	if !ok || client.Pending() > 4 {
		return false
	}
	// Accroupi, le clic droit poserait l'objet tenu contre le rangement au lieu de l'ouvrir.
	if client.State().Sneaking {
		client.Chat("Ouvrir à travers : relevez-vous d'abord (accroupi, le rangement ne s'ouvre pas).")
		return false
	}
	client.Put(float64(at[0]), float64(at[1]), float64(at[2]), face)
	asked, askedName = clock, name
	return true
}

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.6))
	client.Text(x, y, t, c)
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key == "ouvrir" {
				open()
			}
		})
		client.OnScreen(func(name string) {
			if name != "" && name != "chat" {
				asked = 0
			}
		})
		client.OnHUD(func() {
			clock += frame()
			// Le serveur n'a pas ouvert le rangement : on le dit, sans redemander.
			if asked > 0 && clock-asked > 1.5 {
				asked = 0
				client.Chat("« " + askedName + " » ne s'est pas ouvert : trop loin, ou le serveur l'a refusé.")
			}
			_, right := client.Buttons()
			click := right && !wasRight
			wasRight = right
			if !client.CanAct() {
				return
			}
			if _, open := client.ChatInput(); open {
				return
			}
			if w, _ := client.Window(); w != "" {
				return
			}
			_, _, name, ok := behind()
			if !ok {
				return
			}
			// Le clic droit sur un kakejiku, que le jeu laisse sans effet.
			if click && client.Flag("clic") {
				if t, aimed := client.Target(); aimed && t.Word == "kakejiku" {
					open()
					return
				}
			}
			if !client.Flag("indice") {
				return
			}
			shown, code := client.KeyName("ouvrir")
			if code == "" {
				return
			}
			w, h := client.Screen()
			t := shown + " : ouvrir " + name
			say(math.Floor((w-client.TextWidth(t))/2), math.Floor(h/2)+14, t, client.RGBA(1, 0.88, 0.55, 0.95))
		})
	})
}
