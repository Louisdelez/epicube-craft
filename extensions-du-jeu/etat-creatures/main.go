// État des créatures : au-dessus de la créature que l'on combat (celle qu'on vise ou qu'on vient de frapper) et
// des créatures blessées autour, leur vie en chiffres ; chaque coup fait monter les points perdus, en rouge, qui
// s'élèvent et s'effacent, et chaque soin les points rendus, en vert (TslatEntityStatus).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	fond   = client.RGBA(0.05, 0.04, 0.08, 0.7)
	creux  = client.RGBA(0.18, 0.05, 0.05, 0.9)
	rouge  = client.RGBA(0.9, 0.15, 0.15, 1)
	degat  = client.RGBA(1, 0.3, 0.25, 1)
	soin   = client.RGBA(0.4, 1, 0.45, 1)
	gris   = client.RGBA(0.8, 0.82, 0.86, 1)
	jaune  = client.RGBA(1, 0.85, 0.35, 1)
	contre = client.RGBA(0.25, 0, 0, 1)
)

// Un petit cœur de 7 × 6 points, rangée par rangée.
var coeur = [6]string{
	".XX.XX.",
	"XXXXXXX",
	"XXXXXXX",
	".XXXXX.",
	"..XXX..",
	"...X...",
}

func dessineCoeur(x, y, p float64, c client.Color) {
	for r, ligne := range coeur {
		debut := -1
		for i := 0; i <= len(ligne); i++ {
			plein := i < len(ligne) && ligne[i] == 'X'
			if plein && debut < 0 {
				debut = i
			}
			if !plein && debut >= 0 {
				client.Rect(x+float64(debut)*p, y+float64(r)*p, float64(i-debut)*p, p, c)
				debut = -1
			}
		}
	}
}

func nombre(v float64) string {
	if math.Abs(v-math.Round(v)) < 0.05 {
		return strconv.Itoa(int(math.Round(v)))
	}
	return strconv.FormatFloat(v, 'f', 1, 64)
}

// Un chiffre qui monte au-dessus d'une créature et s'efface.
type chiffre struct {
	x, y, z  float64
	texte    string
	col      client.Color
	age      float64 // en secondes
	qui      cle
	verifier bool // à cacher si la créature n'est pas en vue (relu à la première image)
}

var (
	chiffres []chiffre
	ticks    int
	tirage   uint32 = 7
	// La vie de chaque créature au relevé d'avant, et sa vie maximale.
	avant = map[cle][2]float64{}
	// La créature que l'on combat, et jusqu'à quand (en ticks).
	adversaire cle
	jusqua     int
	vues       = map[cle]bool{}
	images     int
)

// hasard rend un nombre de -1 à 1, pour écarter un peu les chiffres les uns des autres.
func hasard() float64 {
	tirage = tirage*1664525 + 1013904223
	return float64(tirage>>8)/float64(1<<23) - 1
}

const most = 48

func creature(kind string) bool { return kind == "hostile" || kind == "creature" }

func init() {
	client.Start(func() {
		client.OnHit(func(t client.Aim) {
			if creature(t.Kind) {
				adversaire, jusqua = cle{t.Kind, t.ID}, ticks+120
			}
		})
		client.OnTick(func() {
			ticks++
			if t, ok := client.Target(); ok && creature(t.Kind) {
				k := cle{t.Kind, t.ID}
				if k != adversaire || jusqua < ticks+40 {
					adversaire, jusqua = k, ticks+40
				}
			}
			if ticks%2 != 0 {
				return
			}
			periode = 0.1
			releve(client.Setting("portee"), func(s *suivie) {
				k := cle{s.Kind, s.ID}
				delete(avant, k)
				delete(vues, k)
			})
			soins := client.Flag("soins")
			for k, s := range suivies {
				if !creature(s.Kind) || s.HP < 0 || s.MaxHP <= 0 {
					continue
				}
				v, ok := avant[k]
				avant[k] = [2]float64{s.HP, s.MaxHP}
				// Une créature qui vient d'arriver : le serveur peut encore dire sa vraie vie (elle paraît pleine
				// jusque-là) ; ce n'est pas un coup.
				if !ok || s.releves < 6 || v[1] != s.MaxHP {
					continue
				}
				d := s.HP - v[0]
				if math.Abs(d) < 0.05 || d > 0 && !soins {
					continue
				}
				_, h := taille(s.Word)
				x, y, z := s.pos()
				c := chiffre{x: x + hasard()*0.3, y: y + h + 0.1, z: z + hasard()*0.3, qui: k, verifier: true}
				if d < 0 {
					c.texte, c.col = "-"+nombre(-d), degat
				} else {
					c.texte, c.col = "+"+nombre(d), soin
				}
				chiffres = append(chiffres, c)
				if len(chiffres) > most {
					chiffres = chiffres[len(chiffres)-most:]
				}
			}
		})
		client.OnHUD(func() {
			dt := avance()
			images++
			murs := client.Flag("murs")
			blesses := client.Flag("blesses")
			portee := client.Setting("portee")
			// La vie au-dessus de l'adversaire et des blessés.
			for k, s := range suivies {
				combat := k == adversaire && ticks < jusqua
				if !creature(s.Kind) || s.HP < 0 || s.MaxHP <= 0 || sansVie[s.Word] {
					continue
				}
				if !combat && !(blesses && s.HP < s.MaxHP && s.HP > 0) {
					continue
				}
				x, y, z := s.pos()
				_, h := taille(s.Word)
				sx, sy, d, ok := client.Project(x, y+h+0.25, z)
				if !ok || d > portee+2 || d < 0.5 {
					continue
				}
				if !murs && !combat && !enVue(k, s, x, y, z, h) {
					continue
				}
				etat(s, sx, sy, d, combat)
			}
			// Les chiffres qui montent.
			duree := math.Max(0.3, client.Setting("duree"))
			garde := chiffres[:0]
			for _, c := range chiffres {
				c.age += dt
				if c.age >= duree {
					continue
				}
				if c.verifier {
					c.verifier = false
					if !murs && !client.Visible(c.x, c.y-0.3, c.z) {
						continue
					}
				}
				garde = append(garde, c)
				monte(c, duree)
			}
			chiffres = garde
		})
	})
}

// enVue dit si la créature n'est pas cachée par des blocs (relu toutes les trois images, chacune à son tour).
func enVue(k cle, s *suivie, x, y, z, h float64) bool {
	v, connu := vues[k]
	if !connu || (images+s.ID)%3 == 0 {
		v = client.Visible(x, y+h*0.85, z) || client.Visible(x, y+h*0.4, z)
		vues[k] = v
	}
	return v
}

// etat dessine la vie d'une créature au-dessus d'elle ; l'adversaire a son nom et une barre en plus.
func etat(s *suivie, sx, sy, d float64, combat bool) {
	e := math.Max(0.3, math.Min(1.1, 5/d))
	ts := math.Max(0.5, math.Min(1, e))
	p := math.Max(1, math.Round(e))
	pts := nombre(math.Max(0, s.HP)) + "/" + nombre(s.MaxHP)
	pw := client.TextWidth(pts) * ts
	th := math.Ceil(9 * ts)
	w := 7*p + 2 + pw
	x0 := math.Floor(sx - w/2)
	y0 := math.Floor(sy - th)
	k := math.Max(0, math.Min(1, s.HP/s.MaxHP))
	if combat {
		// Une barre sous les chiffres, et le nom au-dessus.
		bw := math.Max(w, math.Round(40*e))
		bx := math.Floor(sx - bw/2)
		client.Rect(bx-1, y0, bw+2, 4, fond)
		client.Rect(bx, y0+1, bw, 2, creux)
		client.Rect(bx, y0+1, math.Ceil(bw*k), 2, rouge)
		y0 -= th + 2
		if e >= 0.4 {
			nw := client.TextWidth(s.Name) * ts
			nx := math.Floor(sx - nw/2)
			client.Rect(nx-2, y0-th-2, nw+4, th+1, fond)
			client.TextSize(nx, y0-th-1, ts, s.Name, jaune)
		}
	}
	client.Rect(x0-2, y0-1, w+4, th+1, fond)
	hy := y0 + math.Floor((th-6*p)/2)
	dessineCoeur(x0+p, hy+p, p, contre)
	dessineCoeur(x0, hy, p, rouge)
	col := gris
	if k <= 0.25 {
		col = degat
	}
	client.TextSize(x0+7*p+2, y0, ts, pts, col)
}

// monte dessine un chiffre : il s'élève d'un bloc pendant sa durée, grossit un instant puis s'efface.
func monte(c chiffre, duree float64) {
	t := c.age / duree
	sx, sy, d, ok := client.Project(c.x, c.y+t*1.0, c.z)
	if !ok || d < 0.3 {
		return
	}
	e := math.Max(0.5, math.Min(1.6, 6/d))
	if t < 0.15 {
		e *= 1 + (0.15-t)*2
	}
	e = math.Min(e, 2)
	a := 1.0
	if t > 0.55 {
		a = 1 - (t-0.55)/0.45
	}
	tw := client.TextWidth(c.texte) * e
	x := math.Floor(sx - tw/2)
	y := math.Floor(sy - 9*e)
	// Une ombre d'un point, pour se lire sur le ciel comme sur la pierre.
	o := math.Max(1, math.Round(e))
	client.TextSize(x+o, y+o, e, c.texte, client.Black.Alpha(0.6*a))
	client.TextSize(x, y, e, c.texte, c.col.Alpha(a))
}
