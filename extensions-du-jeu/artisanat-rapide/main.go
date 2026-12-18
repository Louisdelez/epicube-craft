// Artisanat rapide : des boutons à côté de la grille d'artisanat, et leurs touches (Crafting Tweaks).
//
//   - Tourner : la grille tourne d'un quart de tour, dans le sens des aiguilles d'une montre.
//   - Équilibrer : chaque objet se répartit à parts égales entre les cases qui le tiennent déjà.
//   - Vider : tout ce qui est dans la grille repart dans l'inventaire.
//   - Tout fabriquer : autant que possible, vers l'inventaire (un Maj-clic sur le résultat).
//
// À l'établi et dans l'inventaire. Les objets se déplacent au curseur, comme à la main ; après chaque petite suite
// de clics, l'extension relit la grille et choisit la suivante d'après ce que le serveur a vraiment fait.
package main

import (
	"sort"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Un travail en cours sur la grille.
type travail struct {
	what      string
	kind      string
	grid      []string          // les cases de la grille
	want      map[string]string // tourner : ce que chaque case doit tenir (sa clé ; vide : rien)
	steps     int
	fails     int
	recovered int
}

var (
	run      suite
	job      *travail
	prevLeft bool
)

// Les petites images des boutons, 7 × 7.
var (
	iconTurn = []byte{
		0, 0, 1, 1, 1, 0, 0,
		0, 1, 0, 0, 0, 1, 0,
		1, 0, 0, 0, 1, 1, 1,
		1, 0, 0, 0, 0, 1, 0,
		1, 0, 0, 0, 0, 0, 0,
		0, 1, 0, 0, 0, 1, 0,
		0, 0, 1, 1, 1, 0, 0,
	}
	iconSpread = []byte{
		1, 1, 1, 1, 1, 1, 1,
		0, 0, 0, 0, 0, 0, 0,
		0, 1, 0, 1, 0, 1, 0,
		0, 1, 0, 1, 0, 1, 0,
		0, 1, 0, 1, 0, 1, 0,
		0, 1, 0, 1, 0, 1, 0,
		1, 1, 1, 1, 1, 1, 1,
	}
	iconClear = []byte{
		1, 0, 0, 0, 0, 0, 1,
		0, 1, 0, 0, 0, 1, 0,
		0, 0, 1, 0, 1, 0, 0,
		0, 0, 0, 1, 0, 0, 0,
		0, 0, 1, 0, 1, 0, 0,
		0, 1, 0, 0, 0, 1, 0,
		1, 0, 0, 0, 0, 0, 1,
	}
	iconAll = []byte{
		0, 0, 0, 1, 0, 0, 0,
		0, 0, 0, 1, 0, 0, 0,
		0, 0, 0, 1, 0, 0, 0,
		1, 0, 0, 1, 0, 0, 1,
		0, 1, 0, 1, 0, 1, 0,
		0, 0, 1, 1, 1, 0, 0,
		0, 0, 0, 1, 0, 0, 0,
	}
)

// Un bouton dessiné à côté de la grille.
type bouton struct {
	x, y, s float64
	what    string
	icon    []byte
	label   string
}

var labels = map[string]string{
	"tourner":    "Tourner la grille",
	"equilibrer": "Équilibrer la grille",
	"vider":      "Vider la grille",
	"tout":       "Tout fabriquer",
}

// grille : les cases de la grille de l'écran ouvert, leur côté (3 à l'établi, 2 dans l'inventaire), et la case du
// résultat (sa position) ; ok faux ailleurs.
func grille() (cells []client.SlotPos, side int, out client.SlotPos, ok bool) {
	kind, _ := client.Window()
	switch kind {
	case "table":
		side = 3
	case "inventory":
		side = 2
	default:
		return nil, 0, out, false
	}
	for _, s := range client.Slots() {
		switch {
		case strings.HasPrefix(s.Where, "grille:"):
			cells = append(cells, s)
		case s.Where == "resultat":
			out = s
		}
	}
	return cells, side, out, len(cells) > 0 && out.Where != ""
}

// Les boutons de l'écran ouvert : à gauche de la grille de l'établi, au-dessus de celle de l'inventaire (à sa
// gauche, il y a le personnage) ; « tout fabriquer » sous le résultat. Tous dans le cadre de l'écran, là où un clic
// ne fait rien d'autre.
func boutons() []bouton {
	cells, side, out, ok := grille()
	if !ok || !client.Flag("boutons") {
		return nil
	}
	gx, gy, size := 1e9, 1e9, cells[0].Size
	for _, c := range cells {
		gx, gy = min(gx, c.X), min(gy, c.Y)
	}
	bs := size * 0.72
	what := []string{"tourner", "equilibrer", "vider"}
	icons := [][]byte{iconTurn, iconSpread, iconClear}
	var out2 []bouton
	for i, w := range what {
		b := bouton{s: bs, what: w, icon: icons[i], label: labels[w]}
		if side == 3 {
			b.x, b.y = gx-bs-size*0.3, gy+float64(i)*size+(size-bs)/2
		} else {
			b.x, b.y = gx+float64(i)*(bs+2), gy-bs-2
		}
		out2 = append(out2, b)
	}
	out2 = append(out2, bouton{x: out.X + (out.Size-bs)/2, y: out.Y + out.Size + 3, s: bs, what: "tout", icon: iconAll, label: labels["tout"]})
	return out2
}

func finir(t string) {
	if t != "" {
		dire(t)
	}
	job = nil
	run.stop()
}

// commencer un travail sur la grille.
func commencer(what string) {
	if job != nil {
		finir("Arrêté")
		return
	}
	cells, side, _, ok := grille()
	if !ok {
		return
	}
	if !client.CanAct() {
		dire("Ce serveur ne permet pas aux extensions d'agir")
		return
	}
	if _, holding := curseur(); holding {
		dire("Pose d'abord ce que tient la souris")
		return
	}
	kind, _ := client.Window()
	t := &travail{what: what, kind: kind}
	for _, c := range cells {
		t.grid = append(t.grid, c.Where)
	}
	if what == "tourner" {
		// Ce qui est en (r, c) va en (c, côté-1-r).
		t.want = map[string]string{}
		for _, c := range lire(t.grid) {
			i, _ := strconv.Atoi(c.where[7:])
			r, col := i/3, i%3
			to := "grille:" + strconv.Itoa(col*3+side-1-r)
			t.want[to] = c.key
		}
	}
	job = t
}

// tourner : la première case qui n'a pas ce qu'elle doit tenir l'échange avec une case qui le tient (et n'est pas
// encore à sa place). Les deux tiennent des choses différentes : le clic échange, il n'empile jamais.
func tourner(t *travail, here []lue) bool {
	at := map[string]lue{}
	for _, c := range here {
		at[c.where] = c
	}
	for _, p := range here {
		want := t.want[p.where]
		if p.key == want {
			continue
		}
		for _, q := range here {
			if q.where == p.where || q.key == t.want[q.where] {
				continue
			}
			if (want != "" && q.key == want) || (want == "" && t.want[q.where] == p.key) {
				var cl []clic
				switch {
				case !q.ok:
					cl = []clic{gauche(p.where), gauche(q.where)}
				case !p.ok:
					cl = []clic{gauche(q.where), gauche(p.where)}
				default:
					cl = []clic{gauche(q.where), gauche(p.where), gauche(q.where)}
				}
				run.start(cl, []string{p.where, q.where})
				return true
			}
		}
	}
	return false
}

// equilibrer : pour chaque objet, autant dans chacune de ses cases (le reste aux cases qui en ont le plus). La case
// qui en a trop donne, d'un clic droit par objet, à celle qui en manque le plus.
func equilibrer(here []lue) bool {
	groups := map[string][]lue{}
	var keys []string
	for _, c := range here {
		if !c.ok || c.it.MaxStack <= 1 {
			continue
		}
		if _, seen := groups[c.key]; !seen {
			keys = append(keys, c.key)
		}
		groups[c.key] = append(groups[c.key], c)
	}
	for _, k := range keys {
		g := groups[k]
		total := 0
		for _, c := range g {
			total += c.it.Count
		}
		if len(g) < 2 || total < len(g) {
			continue
		}
		sort.SliceStable(g, func(i, j int) bool { return g[i].it.Count > g[j].it.Count })
		src, dst, give, need := -1, -1, 0, 0
		for i, c := range g {
			target := total / len(g)
			if i < total%len(g) {
				target++
			}
			if d := c.it.Count - target; d > give {
				src, give = i, d
			} else if -d > need {
				dst, need = i, -d
			}
		}
		if src < 0 || dst < 0 {
			continue
		}
		m := min(give, need, 32)
		cl := []clic{gauche(g[src].where)}
		for range m {
			cl = append(cl, droit(g[dst].where))
		}
		cl = append(cl, gauche(g[src].where))
		run.start(cl, []string{g[src].where, g[dst].where})
		return true
	}
	return false
}

// suivant : relit la grille et lance la suite de clics suivante ; faux quand le travail est fini.
func suivant() bool {
	t := job
	if _, holding := curseur(); holding {
		t.recovered++
		c, ok := rendre(append(append([]string{}, t.grid...), cases(0, 35)...))
		if !ok || t.recovered > 3 {
			finir("Plus de place pour ce que tient la souris")
			return false
		}
		run.start([]clic{c}, []string{c.where})
		return true
	}
	here := lire(t.grid)
	switch t.what {
	case "tout":
		if t.steps > 1 {
			return false
		}
		if _, ok := client.SheetAt("resultat"); !ok {
			finir("Rien à fabriquer")
			return false
		}
		run.start([]clic{maj("resultat")}, append(append([]string{}, t.grid...), "resultat"))
		return true
	case "vider":
		for _, c := range here {
			if c.ok {
				run.start([]clic{maj(c.where)}, []string{c.where})
				return true
			}
		}
		return false
	case "tourner":
		return tourner(t, here)
	case "equilibrer":
		return equilibrer(here)
	}
	return false
}

func dessiner() {
	bs := boutons()
	mx, my := client.Mouse()
	left, _ := client.Buttons()
	click := left && !prevLeft
	prevLeft = left
	var hovered bouton
	for _, b := range bs {
		over := mx >= b.x && my >= b.y && mx < b.x+b.s && my < b.y+b.s
		bg := client.RGBA(0.16, 0.14, 0.2, 0.95)
		if over {
			bg = client.RGBA(0.36, 0.3, 0.44, 1)
		}
		if job != nil && job.what == b.what {
			bg = client.RGBA(0.55, 0.38, 0.2, 1)
		}
		client.Rect(b.x-1, b.y-1, b.s+2, b.s+2, client.Black.Alpha(0.6))
		client.Rect(b.x, b.y, b.s, b.s, bg)
		px := b.s / 9
		cols := make([]client.Color, len(b.icon))
		for i, v := range b.icon {
			if v == 1 {
				cols[i] = client.RGBA(0.95, 0.92, 0.85, 1)
			}
		}
		client.Grid(b.x+px, b.y+px, px, px, 7, cols)
		if over {
			hovered = b
		}
	}
	if hovered.what == "" {
		return
	}
	// Son nom et sa touche, près de la souris.
	label := hovered.label
	if shown, _ := client.KeyName(hovered.what); shown != "" {
		label += " (" + shown + ")"
	}
	tw := client.TextWidth(label)
	client.Rect(mx+8, my-14, tw+6, 12, client.Black.Alpha(0.85))
	client.Text(mx+11, my-12, label, client.White)
	if click {
		commencer(hovered.what)
	}
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if _, ok := labels[key]; ok {
				if _, _, _, here := grille(); here {
					commencer(key)
				}
			}
		})

		client.OnTick(func() {
			noteTick()
			if job == nil {
				return
			}
			if kind, _ := client.Window(); kind != job.kind {
				finir("")
				return
			}
			if run.active {
				done, changed := run.tick()
				if !done {
					return
				}
				if !changed {
					job.fails++
					if job.what == "vider" {
						finir("Plus de place dans l'inventaire")
						return
					}
					if job.fails >= 3 {
						finir("Le serveur refuse")
						return
					}
				}
			}
			job.steps++
			if job.steps > 200 {
				finir("Arrêté")
				return
			}
			if !suivant() && job != nil {
				finir("")
			}
		})

		client.OnWindowDraw(func() {
			dessiner()
			montrerNote(true)
		})
	})
}
