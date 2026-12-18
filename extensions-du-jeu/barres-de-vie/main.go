// Barres de vie : au-dessus des créatures autour de soi, une barre de vie qui se vide du vert au rouge, avec leur
// nom et leurs points si on le veut. Plus la créature est loin, plus la barre est petite ; une créature cachée
// derrière des blocs n'a pas de barre, sauf si l'on veut les voir à travers les murs (Neat, Health Indicators).
package main

import (
	"math"
	"sort"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	fond   = client.RGBA(0.05, 0.04, 0.08, 0.7)
	creux  = client.RGBA(0.18, 0.05, 0.05, 0.9)
	gris   = client.RGBA(0.78, 0.8, 0.85, 1)
	hostil = client.RGBA(1, 0.55, 0.5, 1)
)

// couleur rend la couleur de la barre : vert plein, jaune à moitié, rouge vers la fin.
func couleur(k float64) client.Color {
	k = math.Max(0, math.Min(1, k))
	if k > 0.5 {
		t := (k - 0.5) * 2
		return client.RGBA(1-0.65*t, 0.85+0.1*t, 0.2, 1)
	}
	t := k * 2
	return client.RGBA(0.95, 0.15+0.7*t, 0.15, 1)
}

func nombre(v float64) string {
	if v == math.Floor(v) {
		return strconv.Itoa(int(v))
	}
	return strconv.FormatFloat(v, 'f', 1, 64)
}

// Ce qu'on a vu de chaque créature : cachée ou non, relu toutes les quelques images.
var (
	vues   = map[cle]bool{}
	images int
	ticks  int
)

// Une barre à dessiner à cette image.
type barre struct {
	s         *suivie
	sx, sy, d float64
}

func init() {
	client.Start(func() {
		client.OnTick(func() {
			ticks++
			// Dix relevés par seconde : assez pour suivre, sans tout relire à chaque tick.
			if ticks%2 == 0 {
				periode = 0.1
				releve(client.Setting("portee"), func(s *suivie) { delete(vues, cle{s.Kind, s.ID}) })
			}
		})
		client.OnHUD(func() {
			avance()
			images++
			portee := client.Setting("portee")
			murs := client.Flag("murs")
			pleine := client.Flag("pleine")
			hostiles := client.Flag("hostiles")
			px, py, pz := client.PlayerPos()
			var list []barre
			for k, s := range suivies {
				if s.Kind != "hostile" && s.Kind != "creature" || s.HP < 0 || s.MaxHP <= 0 || sansVie[s.Word] {
					continue
				}
				if hostiles && s.Kind != "hostile" || !pleine && s.HP >= s.MaxHP {
					continue
				}
				x, y, z := s.pos()
				if math.Abs(x-px)+math.Abs(y-py)+math.Abs(z-pz) > portee*1.8 {
					continue
				}
				_, h := taille(s.Word)
				sx, sy, d, ok := client.Project(x, y+h+0.3, z)
				if !ok || d > portee+2 || d < 0.5 {
					continue
				}
				if !murs {
					// Relue toutes les trois images, chacune à son tour.
					v, connu := vues[k]
					if !connu || (images+s.ID)%3 == 0 {
						v = client.Visible(x, y+h*0.85, z) || client.Visible(x, y+h*0.4, z)
						vues[k] = v
					}
					if !v {
						continue
					}
				}
				list = append(list, barre{s, sx, sy, d})
			}
			// Les plus loin d'abord : les plus proches passent par-dessus.
			sort.Slice(list, func(i, j int) bool { return list[i].d > list[j].d })
			noms, chiffres := client.Flag("noms"), client.Flag("chiffres")
			for _, b := range list {
				dessine(b, noms, chiffres)
			}
		})
	})
}

func dessine(b barre, noms, chiffres bool) {
	s := b.s
	// L'échelle : 1 à cinq blocs, de moins en moins plus loin.
	e := math.Max(0.25, math.Min(1.2, 5/b.d))
	bw := math.Max(10, math.Round(40*e))
	bh := math.Max(2, math.Round(4*e))
	x0 := math.Floor(b.sx - bw/2)
	y0 := math.Floor(b.sy - bh)
	k := math.Max(0, math.Min(1, s.HP/s.MaxHP))
	client.Rect(x0-1, y0-1, bw+2, bh+2, fond)
	client.Rect(x0, y0, bw, bh, creux)
	client.Rect(x0, y0, math.Ceil(bw*k), bh, couleur(k))
	// Un reflet en haut de la barre, pour le relief.
	if bh >= 3 {
		client.Rect(x0, y0, math.Ceil(bw*k), 1, client.White.Alpha(0.25))
	}
	// Le nom et les points au-dessus, en plus petit de loin ; trop loin, on ne les écrit plus.
	ts := math.Max(0.5, math.Min(1, e))
	if e < 0.4 || !noms && !chiffres {
		return
	}
	var nom, pts string
	if noms {
		nom = s.Name
	}
	if chiffres {
		pts = nombre(math.Ceil(s.HP*2)/2) + "/" + nombre(s.MaxHP)
		if nom != "" {
			pts = " " + pts
		}
	}
	nw, pw := client.TextWidth(nom)*ts, client.TextWidth(pts)*ts
	tw := nw + pw
	th := math.Ceil(9 * ts)
	tx := math.Floor(b.sx - tw/2)
	ty := y0 - 2 - th
	client.Rect(tx-2, ty-1, tw+4, th+1, fond)
	col := client.White
	if s.Kind == "hostile" {
		col = hostil
	}
	if nom != "" {
		client.TextSize(tx, ty, ts, nom, col)
	}
	if pts != "" {
		client.TextSize(tx+nw, ty, ts, pts, gris)
	}
}
