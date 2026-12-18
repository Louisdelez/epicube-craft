// Monstres du sommeil : quand le futon refuse (« Impossible de dormir : des monstres rôdent tout près »), les
// monstres qui en sont la cause s'entourent de rouge pendant quelques secondes, à travers les murs, avec leur nom
// et leur distance ; en haut, combien il en reste (Monsters in the Closet).
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	fond   = client.RGBA(0.05, 0.04, 0.08, 0.72)
	rouge  = client.RGBA(1, 0.2, 0.15, 1)
	rose   = client.RGBA(1, 0.6, 0.55, 1)
	vert   = client.RGBA(0.5, 1, 0.5, 1)
	trait  = client.RGBA(0.75, 0.12, 0.12, 0.9)
	trait2 = client.RGBA(0.42, 0.08, 0.08, 0.9)
)

// Ce que le serveur regarde autour du futon : 8 blocs de côté, 5 en hauteur.
const (
	cote    = 8.0
	hauteur = 5.0
)

var (
	ticks  int
	jusqua int     // jusqu'à quand (en ticks) on les montre ; 0 : rien
	temps  float64 // les secondes, pour le battement du rouge
)

func init() {
	client.Start(func() {
		client.OnInfo(func(text string) {
			if strings.Contains(text, "Impossible de dormir") {
				jusqua = ticks + int(client.Setting("duree")*20)
				periode = 0.1
				releve(cote*2+4, nil)
			}
		})
		client.OnTick(func() {
			ticks++
			if ticks < jusqua && ticks%2 == 0 {
				periode = 0.1
				releve(cote*2+4, nil)
			} else if ticks >= jusqua && len(suivies) > 0 {
				clear(suivies)
			}
		})
		client.OnHUD(func() {
			temps += avance()
			if ticks >= jusqua {
				return
			}
			px, py, pz := client.PlayerPos()
			type monstre struct {
				s       *suivie
				x, y, z float64
				d       float64
			}
			var list []monstre
			for _, s := range suivies {
				if s.Kind != "hostile" || s.HP == 0 {
					continue
				}
				x, y, z := s.pos()
				if math.Abs(x-px) > cote || math.Abs(z-pz) > cote || math.Abs(y-py) > hauteur {
					continue
				}
				list = append(list, monstre{s, x, y, z, math.Sqrt((x-px)*(x-px) + (y-py)*(y-py) + (z-pz)*(z-pz))})
			}
			sort.Slice(list, func(i, j int) bool { return list[i].d > list[j].d })
			// Le rouge bat doucement ; il bat plus vite dans les dernières secondes.
			reste := float64(jusqua-ticks) / 20
			vitesse := 4.0
			if reste < 3 {
				vitesse = 10
			}
			a := 0.7 + 0.3*math.Sin(temps*vitesse)
			etiquettes := client.Flag("etiquettes")
			for _, m := range list {
				half, h := taille(m.s.Word)
				client.WorldBox(m.x-half, m.y, m.z-half, m.x+half, m.y+h, m.z+half, rouge.Alpha(a), true)
				if !etiquettes {
					continue
				}
				sx, sy, d, ok := client.Project(m.x, m.y+h+0.35, m.z)
				if !ok {
					continue
				}
				etiquette(m.s.Name, m.d, sx, sy, d)
			}
			bandeau(len(list), reste)
		})
	})
}

// etiquette écrit le nom du monstre et sa distance au-dessus de lui.
func etiquette(nom string, dist, sx, sy, d float64) {
	e := math.Max(0.5, math.Min(1, 6/d))
	texte := nom + " - " + blocs(dist)
	tw := client.TextWidth(texte) * e
	th := math.Ceil(9 * e)
	x := math.Floor(sx - tw/2)
	y := math.Floor(sy - th)
	client.Rect(x-2, y-1, tw+4, th+1, fond)
	client.TextSize(x, y, e, texte, rose)
}

func blocs(d float64) string {
	n := int(math.Round(d))
	if n <= 1 {
		return strconv.Itoa(n) + " bloc"
	}
	return strconv.Itoa(n) + " blocs"
}

// bandeau dit en haut, au milieu, combien de monstres empêchent encore de dormir.
func bandeau(n int, reste float64) {
	var texte string
	col := rose
	switch n {
	case 0:
		texte, col = "Plus aucun monstre tout près", vert
	case 1:
		texte = "1 monstre empêche de dormir"
	default:
		texte = strconv.Itoa(n) + " monstres empêchent de dormir"
	}
	w, _ := client.Screen()
	tw := client.TextWidth(texte)
	bw := tw + 12
	x0 := math.Floor((w - bw) / 2)
	y0 := client.Taken().Top + 4
	client.Rect(x0, y0, bw, 15, fond)
	client.Rect(x0, y0, bw, 1, trait)
	client.Rect(x0, y0+14, bw, 1, trait2)
	client.Text(x0+6, y0+4, texte, col)
	// Le temps qui reste, en un trait qui se vide sous le bandeau.
	k := math.Max(0, math.Min(1, reste/math.Max(1, client.Setting("duree"))))
	client.Rect(x0, y0+15, math.Ceil(bw*k), 1, col.Alpha(0.6))
	client.Reserve("haut", y0+18, 0)
}
