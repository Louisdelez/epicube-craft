// Écran d'informations : quand F3 est ouvert, l'écran du jeu laisse la place à des modules en couleur, chaque
// valeur de sa teinte (BetterF3).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	head  = client.RGBA(0.95, 0.75, 0.3, 1)
	label = client.RGBA(0.72, 0.74, 0.8, 1)
	xCol  = client.RGBA(1, 0.45, 0.4, 1)
	yCol  = client.RGBA(0.5, 1, 0.5, 1)
	zCol  = client.RGBA(0.45, 0.7, 1, 1)
	value = client.White
)

// Un morceau de ligne : son texte et sa couleur.
type part struct {
	text string
	col  client.Color
}

type line []part

func f1(v float64) string { return strconv.FormatFloat(v, 'f', 1, 64) }
func f3(v float64) string { return strconv.FormatFloat(v, 'f', 3, 64) }
func itoa(v int) string   { return strconv.Itoa(v) }

func facing(cap float64) string {
	names := []string{"nord (-Z)", "est (+X)", "sud (+Z)", "ouest (-X)"}
	return names[int(math.Mod(cap+45+360, 360)/90)%4]
}

var worlds = []string{"Surface", "Yomi", "Takamagahara"}
var modes = []string{"Survie", "Créatif", "Aventure", "Spectateur"}

// Dessine un module : son titre, puis ses lignes ; rend la hauteur prise.
func module(x, y float64, title string, lines []line) float64 {
	w := client.TextWidth(title)
	for _, l := range lines {
		lw := 0.0
		for _, p := range l {
			lw += client.TextWidth(p.text)
		}
		w = math.Max(w, lw)
	}
	h := float64(len(lines))*10 + 14
	client.Rect(x, y, w+8, h, client.Black.Alpha(0.5))
	client.Rect(x, y, 2, h, head)
	client.Text(x+5, y+3, title, head)
	for k, l := range lines {
		px := x + 5
		for _, p := range l {
			client.Text(px, y+14+float64(k)*10, p.text, p.col)
			px += client.TextWidth(p.text)
		}
	}
	return h + 3
}

func grade(v, good, fair float64, high bool) client.Color {
	if !high {
		v, good, fair = -v, -good, -fair
	}
	switch {
	case v >= good:
		return client.RGBA(0.5, 1, 0.5, 1)
	case v >= fair:
		return client.RGBA(1, 0.9, 0.4, 1)
	}
	return client.RGBA(1, 0.45, 0.4, 1)
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			if !client.Debug() {
				return
			}
			client.Hide("f3")
			fps, ping := client.FPS(), client.Ping()
			x, y, z := client.PlayerPos()
			cap, pitch := client.Look()
			bx, by, bz := int(math.Floor(x)), int(math.Floor(y)), int(math.Floor(z))
			cx, cz := bx>>4, bz>>4
			top := 2.0
			top += module(2, top, "Performances", []line{
				{{"Images : ", label}, {itoa(int(fps)) + " par seconde", grade(fps, 50, 25, true)}},
				{{"Latence : ", label}, {itoa(int(ping)) + " ms", grade(ping, 80, 200, false)}},
			})
			top += module(2, top, "Position", []line{
				{{"XYZ : ", label}, {f3(x) + " ", xCol}, {f3(y) + " ", yCol}, {f3(z), zCol}},
				{{"Bloc : ", label}, {itoa(bx) + " ", xCol}, {itoa(by) + " ", yCol}, {itoa(bz), zCol}},
				{{"Tronçon : ", label}, {itoa(cx) + " ", xCol}, {itoa(cz), zCol}, {"  (" + itoa(bx&15) + ", " + itoa(bz&15) + ")", label}},
				{{"Regard : ", label}, {facing(cap), value}, {" " + f1(cap) + "° / " + f1(pitch) + "°", label}},
			})
			if client.Flag("monde") {
				l := []line{
					{{"Monde : ", label}, {worlds[min(max(client.Dimension(), 0), 2)], value}},
					{{"Contrée : ", label}, {client.Biome(), client.RGBA(0.6, 0.95, 0.75, 1)}},
				}
				if blk, sky, ok := client.Light(); ok {
					l = append(l, line{{"Lumière : ", label}, {itoa(blk) + " des blocs", client.RGBA(1, 0.85, 0.45, 1)}, {", " + itoa(sky) + " du ciel", client.RGBA(0.6, 0.8, 1, 1)}})
				}
				h := client.GameTime()
				hh, mm := int(h), int((h-math.Floor(h))*60)
				l = append(l, line{{"Heure : ", label}, {itoa(hh) + "h" + strconv.Itoa(mm/10) + strconv.Itoa(mm%10), value}})
				top += module(2, top, "Monde", l)
			}
			w, _ := client.Screen()
			// À droite, sous le bouton « Amis » ; les notifications se rangent dessous.
			right := 30.0
			place := func(title string, lines []line) {
				// À droite : on mesure d'abord, puis on dessine contre le bord.
				ww := client.TextWidth(title)
				for _, l := range lines {
					lw := 0.0
					for _, p := range l {
						lw += client.TextWidth(p.text)
					}
					ww = math.Max(ww, lw)
				}
				right += module(w-ww-10, right, title, lines)
			}
			if client.Flag("visee") {
				if t, ok := client.Target(); ok {
					l := []line{{{t.Name, value}}}
					if t.Kind == "bloc" {
						l = append(l, line{{"À : ", label}, {itoa(int(t.X)) + " ", xCol}, {itoa(int(t.Y)) + " ", yCol}, {itoa(int(t.Z)), zCol}})
						l = append(l, line{{"Face : ", label}, {t.Face, value}, {"  meta " + itoa(t.Meta), label}})
						l = append(l, line{{"Mot : ", label}, {t.Word, label}})
					} else {
						l = append(l, line{{"Sorte : ", label}, {t.Kind + " (" + t.Word + ")", value}})
						if t.MaxHP > 0 {
							l = append(l, line{{"Vie : ", label}, {f1(t.HP) + " / " + f1(t.MaxHP), client.RGBA(1, 0.5, 0.5, 1)}})
						}
					}
					place("Visée", l)
				}
			}
			if client.Flag("joueur") {
				vx, vy, vz := client.Motion()
				speed := math.Hypot(vx, vz)
				hp, maxHP := client.Health()
				lvl, prog := client.XP()
				armor, tough := client.ArmorPoints()
				l := []line{
					{{"Mode : ", label}, {modes[min(max(client.GameMode(), 0), 3)], value}},
					{{"Vitesse : ", label}, {f1(speed) + " blocs/s", value}, {"  vertical " + f1(vy), label}},
					{{"Vie : ", label}, {f1(hp) + " / " + f1(maxHP), client.RGBA(1, 0.5, 0.5, 1)}, {"  faim " + itoa(int(client.Food())), client.RGBA(0.95, 0.75, 0.4, 1)}},
					{{"Armure : ", label}, {f1(armor), value}, {"  robustesse " + f1(tough), label}},
					{{"Expérience : ", label}, {"niveau " + itoa(lvl), client.RGBA(0.6, 1, 0.35, 1)}, {" (" + itoa(int(prog*100)) + " %)", label}},
				}
				place("Joueur", l)
			}
			if right > 30 {
				client.Reserve("notifications", right+2, 0)
			}
		})
	})
}
