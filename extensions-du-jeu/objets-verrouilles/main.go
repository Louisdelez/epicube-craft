// Objets verrouillés : une case de l'inventaire verrouillée ne se prend, ne se jette ni ne s'échange plus par
// erreur (ItemLocks). La touche sur une case d'un écran du jeu la verrouille ou la libère ; hors des écrans, elle
// le fait pour la case tenue de la barre rapide. Un cadenas se dessine sur les cases verrouillées.
//
// Ce sont les cases qui sont verrouillées, pas les objets : ce qui est posé dans une case verrouillée y reste. Les
// verrous sont gardés pour chaque monde.
package main

import (
	"sort"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	locked = map[string]bool{}
	place  = "\x00" // le monde dont les verrous sont lus
)

// Le cadenas, 5 × 6 : l'anse d'argent, le corps d'or, le trou de la serrure.
var padlock = []byte{
	0, 1, 1, 1, 0,
	1, 0, 0, 0, 1,
	1, 0, 0, 0, 1,
	2, 2, 2, 2, 2,
	2, 2, 3, 2, 2,
	2, 2, 2, 2, 2,
}

var (
	padColors [30]client.Color
	padShadow [30]client.Color
)

func init() {
	ink := []client.Color{{}, client.RGBA(0.82, 0.84, 0.88, 1), client.RGBA(0.95, 0.75, 0.2, 1), client.RGBA(0.25, 0.16, 0.08, 1)}
	for i, v := range padlock {
		padColors[i] = ink[v]
		if v != 0 {
			padShadow[i] = client.Black.Alpha(0.6)
		}
	}
}

// cadenas dessine le cadenas, son coin haut gauche en x, y, de p points par pixel.
func cadenas(x, y, p float64) {
	client.Grid(x+p, y+p, p, p, 5, padShadow[:])
	client.Grid(x, y, p, p, 5, padColors[:])
}

// verrouillable : les cases du joueur (barre rapide, sac) et la main gauche.
func verrouillable(w string) bool {
	if w == "main-gauche" {
		return true
	}
	if !strings.HasPrefix(w, "slot:") {
		return false
	}
	i, err := strconv.Atoi(w[5:])
	return err == nil && i >= 0 && i < 36
}

// charger relit les verrous en changeant de monde.
func charger() {
	p := client.Place()
	if p == place {
		return
	}
	place = p
	locked = map[string]bool{}
	if v, ok := client.Load("verrous"); ok {
		for _, w := range strings.Split(v, ",") {
			if verrouillable(w) {
				locked[w] = true
			}
		}
	}
}

func garder() {
	var list []string
	for w := range locked {
		list = append(list, w)
	}
	sort.Strings(list)
	if len(list) == 0 {
		client.Forget("verrous")
		return
	}
	client.Store("verrous", strings.Join(list, ","))
}

func basculer() {
	where := ""
	if kind, _ := client.Window(); kind != "" {
		w, _, _, _, ok := client.Hover()
		if !ok {
			return
		}
		where = w
	} else {
		where = "slot:" + strconv.Itoa(client.Selected())
	}
	if !verrouillable(where) {
		return
	}
	if !client.CanAct() {
		dire("Ce serveur ne permet pas aux extensions d'agir")
		return
	}
	if locked[where] {
		delete(locked, where)
		dire("Case libérée")
	} else {
		locked[where] = true
		dire("Case verrouillée")
	}
	garder()
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key == "verrouiller" {
				charger()
				basculer()
			}
		})

		client.OnTick(func() {
			noteTick()
			charger()
		})

		client.OnHUD(func() {
			charger()
			if len(locked) == 0 || !client.CanAct() {
				if kind, _ := client.Window(); kind == "" {
					client.Above()
					montrerNote(false)
				}
				return
			}
			// Les verrous valent pour une image : on les redemande à chacune.
			for w := range locked {
				client.Lock(w)
			}
			kind, _ := client.Window()
			if kind != "" {
				return
			}
			client.Above()
			montrerNote(false)
			if !client.Flag("barre") || client.GameMode() == 3 {
				return
			}
			// La barre rapide du jeu : neuf cases de 20 points, au milieu en bas ; ce que dit la taille de
			// l'extension la met à son échelle.
			t := client.Setting("taille")
			if t <= 0 {
				t = 1
			}
			w, h := client.Screen()
			bx, by := w/2-90/t, h-23/t
			for i := 0; i < 9; i++ {
				if locked["slot:"+strconv.Itoa(i)] {
					cadenas(bx+(float64(i)*20+19)/t-6.5, by+1/t+0.5, 1)
				}
			}
		})

		client.OnWindowDraw(func() {
			montrerNote(true)
			if len(locked) == 0 || !client.CanAct() {
				return
			}
			for _, s := range client.Slots() {
				if locked[s.Where] {
					p := max(1, s.Size/18)
					cadenas(s.X+s.Size-6*p, s.Y+p, p)
				}
			}
		})

		client.OnTooltip(func(where string) {
			if !locked[where] || !client.Flag("infobulle") {
				return
			}
			line := "§7Case verrouillée"
			if shown, _ := client.KeyName("verrouiller"); shown != "" {
				line += " (" + shown + " pour la libérer)"
			}
			client.Tip(line)
		})
	})
}
