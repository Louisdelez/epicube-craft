// Objets qui disparaissent : un objet resté au sol disparaît au bout de cinq minutes. Passé un seuil, il clignote
// dans un cadre qui va du jaune au rouge, de plus en plus vite, avec les secondes qui lui restent au-dessus
// (ClearDespawn).
package main

import (
	"math"
	"sort"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Un objet au sol disparaît à cet âge, en secondes.
const vie = 300.0

// Les cadres dessinés au plus, et les secondes écrites au plus (les plus proches).
const (
	mostCadres = 160
	mostTextes = 40
)

var (
	fond  = client.RGBA(0.05, 0.04, 0.08, 0.7)
	ticks int
	temps float64
	// Ce qu'on a vu de chaque objet : caché ou non, relu toutes les quelques images.
	vues   = map[cle]bool{}
	images int
)

// teinte va du jaune (k = 1, du temps devant lui) au rouge (k = 0, il va disparaître).
func teinte(k float64) client.Color {
	return client.RGBA(1, 0.2+0.65*k, 0.15+0.05*k, 1)
}

type objet struct {
	s       *suivie
	x, y, z float64
	reste   float64 // les secondes avant qu'il disparaisse
	d       float64 // sa distance au joueur
}

func init() {
	client.Start(func() {
		client.OnTick(func() {
			ticks++
			// Quatre relevés par seconde : un objet au sol bouge peu.
			if ticks%5 == 0 {
				periode = 0.25
				releve(client.Setting("portee"), func(s *suivie) { delete(vues, cle{s.Kind, s.ID}) })
			}
		})
		client.OnHUD(func() {
			temps += avance()
			images++
			seuil := math.Min(client.Setting("seuil"), vie-5)
			portee := client.Setting("portee")
			px, py, pz := client.PlayerPos()
			var list []objet
			for _, s := range suivies {
				if s.Kind != "objet" || s.Age < 0 {
					continue
				}
				// Entre deux relevés, il vieillit avec l'image (pas au-delà d'un relevé manqué : le jeu en pause).
				age := s.Age + math.Min(depuis, periode*2)
				if age < seuil || age >= vie {
					continue
				}
				x, y, z := s.pos()
				d := math.Sqrt((x-px)*(x-px) + (y-py)*(y-py) + (z-pz)*(z-pz))
				if d > portee {
					continue
				}
				list = append(list, objet{s, x, y, z, vie - age, d})
			}
			if len(list) == 0 {
				return
			}
			sort.Slice(list, func(i, j int) bool { return list[i].d < list[j].d })
			if len(list) > mostCadres {
				list = list[:mostCadres]
			}
			murs := client.Flag("murs")
			secondes, noms := client.Flag("secondes"), client.Flag("noms")
			for i, o := range list {
				k := math.Max(0, math.Min(1, o.reste/(vie-seuil)))
				// Une seconde de battement au seuil, un cinquième de seconde à la fin.
				p := 0.2 + 0.8*k
				allume := math.Mod(temps, p) < p*0.6
				col := teinte(k)
				if allume {
					client.WorldBox(o.x-0.2, o.y-0.02, o.z-0.2, o.x+0.2, o.y+0.42, o.z+0.2, col, murs)
				}
				if i >= mostTextes || !secondes && !noms {
					continue
				}
				sx, sy, d, ok := client.Project(o.x, o.y+0.6, o.z)
				if !ok || d > 32 {
					continue
				}
				if !murs && !enVue(o) {
					continue
				}
				var texte string
				if noms {
					texte = o.s.Name
				}
				if secondes {
					if texte != "" {
						texte += " - "
					}
					texte += strconv.Itoa(int(math.Ceil(o.reste))) + " s"
				}
				// Les secondes battent avec le cadre, à moitié effacées quand il s'éteint.
				a := 1.0
				if !allume {
					a = 0.55
				}
				etiquette(texte, sx, sy, d, col.Alpha(a))
			}
		})
	})
}

// enVue dit si rien de plein ne cache l'objet (relu toutes les quatre images, chacun à son tour).
func enVue(o objet) bool {
	k := cle{o.s.Kind, o.s.ID}
	v, connu := vues[k]
	if !connu || (images+o.s.ID)%4 == 0 {
		v = client.Visible(o.x, o.y+0.25, o.z)
		vues[k] = v
	}
	return v
}

func etiquette(texte string, sx, sy, d float64, col client.Color) {
	e := math.Max(0.5, math.Min(1, 5/d))
	tw := client.TextWidth(texte) * e
	th := math.Ceil(9 * e)
	x := math.Floor(sx - tw/2)
	y := math.Floor(sy - th)
	client.Rect(x-2, y-1, tw+4, th+1, fond.Alpha(fond.A*col.A))
	client.TextSize(x, y, e, texte, col)
}
