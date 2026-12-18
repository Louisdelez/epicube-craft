// Recettes : la liste de tous les objets, leurs recettes et leurs usages, dans une fenêtre à part (JEI, REI, EMI).
// R ouvre la liste ; sur un objet d'un écran du jeu, R montre ses recettes et U ses usages.
package main

import (
	"math"
	"strconv"
	"strings"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	pw, ph = 330.0, 224.0
	cell   = 18.0
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	well   = client.RGBA(1, 1, 1, 0.07)
	hot    = client.RGBA(1, 1, 1, 0.22)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
)

// Un objet à regarder : ses recettes, ou ses usages.
type target struct {
	id, variant int
	uses        bool
}

var (
	open     bool
	browsing = true // la liste ; sinon les recettes de `cur`
	cur      target
	history  []target
	recipes  []client.Recipe
	page     int
	pages    [][2]int

	search   string
	tab      = -1
	tabs     []string
	items    []client.ItemName
	shown    []client.ItemName
	scroll   int
	favorite = map[target]bool{}
	favs     []target

	frames int
	hits   []hit
)

// Une zone cliquable de la dernière image.
type hit struct {
	x, y, w, h float64
	do         func(button int)
}

func area(x, y, w, h float64, do func(int)) { hits = append(hits, hit{x, y, w, h, do}) }

func inside(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

// ------------------------------------------------------------------------------------------------ texte

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

// Sans accents ni majuscules, pour chercher.
func fold(s string) string {
	var b strings.Builder
	for _, r := range strings.ToLower(s) {
		switch r {
		case 'à', 'â', 'ä', 'ā':
			r = 'a'
		case 'é', 'è', 'ê', 'ë', 'ē':
			r = 'e'
		case 'î', 'ï', 'ī':
			r = 'i'
		case 'ô', 'ö', 'ō':
			r = 'o'
		case 'ù', 'û', 'ü', 'ū':
			r = 'u'
		case 'ç':
			r = 'c'
		}
		b.WriteRune(r)
	}
	return b.String()
}

func button(x, y float64, label string, on bool, do func(int)) float64 {
	w := client.TextWidth(label) + 8
	mx, my := client.Mouse()
	bg := client.RGBA(0.2, 0.18, 0.24, 1)
	if on {
		bg = client.RGBA(0.45, 0.3, 0.15, 1)
	}
	if inside(mx, my, x, y, w, 12) {
		bg = client.RGBA(bg.R+0.12, bg.G+0.12, bg.B+0.12, 1)
	}
	client.Rect(x, y, w, 12, bg)
	say(x+4, y+2, label, client.White)
	area(x, y, w, 12, do)
	return w
}

// L'info-bulle de nos propres icônes.
func bubble(lines ...string) {
	mx, my := client.Mouse()
	sw, sh := client.Screen()
	w := 0.0
	for _, l := range lines {
		w = math.Max(w, client.TextWidth(l))
	}
	h := float64(len(lines))*10 + 4
	x, y := math.Min(mx+10, sw-w-8), math.Max(2, math.Min(my-14, sh-h-2))
	client.Rect(x-1, y-1, w+8, h+2, client.RGBA(0.25, 0.1, 0.45, 1))
	client.Rect(x, y, w+6, h, client.RGBA(0.06, 0.03, 0.08, 0.96))
	for i, l := range lines {
		c := client.White
		if i > 0 {
			c = dim
		}
		say(x+3, y+3+float64(i)*10, l, c)
	}
}

// ------------------------------------------------------------------------------------------------ données

func name(id, variant int) string {
	if it, ok := client.SheetOf(id, variant); ok {
		return it.Name
	}
	return "?"
}

func refilter() {
	q := fold(strings.TrimSpace(search))
	shown = shown[:0]
	if q == "" && tab < 0 {
		for _, f := range favs {
			shown = append(shown, client.ItemName{ID: f.id, Word: "", Name: name(f.id, f.variant)})
		}
	}
	for _, it := range items {
		if q == "" || strings.Contains(fold(it.Name), q) || strings.Contains(it.Word, q) {
			shown = append(shown, it)
		}
	}
	scroll = 0
}

func setTab(t int) {
	tab = t
	items = client.Items(tab)
	refilter()
}

// Montre les recettes (ou les usages) d'un objet ; `back` faux quand on revient en arrière.
func show(t target, push bool) {
	if push && !browsing {
		history = append(history, cur)
	}
	browsing = false
	cur = t
	if t.uses {
		recipes = client.UsesOfID(t.id, t.variant)
	} else {
		recipes = client.RecipesForID(t.id, t.variant)
	}
	if !client.Flag("inconnues") {
		kept := recipes[:0]
		for _, r := range recipes {
			if r.Known {
				kept = append(kept, r)
			}
		}
		recipes = kept
	}
	page = 0
	paginate()
}

func back() {
	if browsing {
		return
	}
	if len(history) == 0 {
		browsing = true
		return
	}
	t := history[len(history)-1]
	history = history[:len(history)-1]
	show(t, false)
}

func height(r client.Recipe) float64 { return 12 + math.Max(float64(r.H), 1)*cell + 6 }

// Les recettes par page, autant qu'il en tient.
func paginate() {
	pages = pages[:0]
	room := ph - 40
	start, used := 0, 0.0
	for i, r := range recipes {
		h := height(r)
		if i > start && used+h > room {
			pages = append(pages, [2]int{start, i})
			start, used = i, 0
		}
		used += h
	}
	if len(recipes) > 0 {
		pages = append(pages, [2]int{start, len(recipes)})
	}
}

func toggleFavorite() {
	t := target{id: cur.id, variant: cur.variant}
	if favorite[t] {
		delete(favorite, t)
		for i, f := range favs {
			if f == t {
				favs = append(favs[:i], favs[i+1:]...)
				break
			}
		}
	} else {
		favorite[t] = true
		favs = append(favs, t)
	}
}

func openAt(t *target) {
	if !open {
		client.OpenScreen()
		open = true
		history = history[:0]
	}
	if tabs == nil {
		tabs = client.Tabs()
		setTab(-1)
	}
	if t != nil {
		browsing = true
		show(*t, false)
	} else {
		browsing = true
		refilter()
	}
}

// ------------------------------------------------------------------------------------------------ dessin

var kinds = map[string]string{"artisanat": "Artisanat", "cuisson": "Cuisson", "alambic": "Alambic", "tailleur": "Tailleur de pierre", "forge": "Forge"}

// Une icône cliquable : clic gauche ses recettes, clic droit ses usages.
func slot(x, y float64, s client.Stack, tip *[]string) {
	client.Rect(x, y, cell-1, cell-1, well)
	if s.ID == 0 {
		return
	}
	client.IconID(x+0.5, y+0.5, 16, s.ID)
	if s.Count > 1 {
		t := strconv.Itoa(s.Count)
		tw := client.TextWidth(t)
		say(x+cell-tw-1, y+cell-9, t, client.White)
	}
	mx, my := client.Mouse()
	if inside(mx, my, x, y, cell-1, cell-1) {
		client.Rect(x, y, cell-1, cell-1, hot)
		*tip = []string{name(s.ID, s.Variant), "clic gauche : recettes, droit : usages"}
	}
	area(x, y, cell-1, cell-1, func(b int) { show(target{s.ID, s.Variant, b == 1}, true) })
}

func drawList(px, py float64, tip *[]string) {
	// La recherche, puis l'onglet.
	client.Rect(px+6, py+18, 170, 12, client.Black.Alpha(0.6))
	caret := ""
	if (frames/30)%2 == 0 {
		caret = "_"
	}
	if search == "" {
		say(px+9, py+20, "Chercher..."+caret, dim)
	} else {
		say(px+9, py+20, search+caret, client.White)
	}
	label := "Tous les objets"
	if tab >= 0 && tab < len(tabs) {
		label = tabs[tab]
	}
	x := px + 182
	x += button(x, py+18, "<", false, func(int) { setTab(max(tab-1, -1)) }) + 2
	tw := client.TextWidth(label)
	say(x+(110-tw)/2, py+20, label, golden)
	button(x+112, py+18, ">", false, func(int) {
		if tab+1 < len(tabs) {
			setTab(tab + 1)
		}
	})
	cols, rows := 17, 10
	gx, gy := px+(pw-float64(cols)*cell)/2, py+34
	maxScroll := max(0, (len(shown)+cols-1)/cols-rows)
	scroll = max(0, min(scroll, maxScroll))
	mx, my := client.Mouse()
	for i := scroll * cols; i < len(shown) && i < (scroll+rows)*cols; i++ {
		k := i - scroll*cols
		x, y := gx+float64(k%cols)*cell, gy+float64(k/cols)*cell
		it := shown[i]
		client.Rect(x, y, cell-1, cell-1, well)
		client.IconID(x+0.5, y+0.5, 16, it.ID)
		fav := it.Word == "" // les favoris passent en tête, sans mot
		if fav {
			client.Rect(x+cell-4, y+1, 2, 2, golden)
		}
		if inside(mx, my, x, y, cell-1, cell-1) {
			client.Rect(x, y, cell-1, cell-1, hot)
			*tip = []string{it.Name, "clic gauche : recettes, droit : usages"}
		}
		id := it.ID
		variant := 0
		if fav && i < len(favs) {
			variant = favs[i].variant
		}
		area(x, y, cell-1, cell-1, func(b int) { show(target{id, variant, b == 1}, true) })
	}
	if len(shown) == 0 {
		say(gx, gy+4, "Aucun objet ne porte ce nom.", dim)
	}
	if maxScroll > 0 {
		h := float64(rows) * cell
		client.Rect(px+pw-6, gy, 3, h, client.Black.Alpha(0.5))
		client.Rect(px+pw-6, gy+h*float64(scroll)/float64(maxScroll+rows), 3, math.Max(6, h*float64(rows)/float64(maxScroll+rows)), dim)
	}
}

func drawRecipes(px, py float64, tip *[]string) {
	x := px + 6
	x += button(x, py+18, "< Retour", false, func(int) { back() }) + 4
	x += button(x, py+18, "Recettes", !cur.uses, func(int) { show(target{cur.id, cur.variant, false}, true) }) + 2
	x += button(x, py+18, "Usages", cur.uses, func(int) { show(target{cur.id, cur.variant, true}, true) }) + 4
	fav := "+ Favori"
	if favorite[target{id: cur.id, variant: cur.variant}] {
		fav = "- Favori"
	}
	button(x, py+18, fav, favorite[target{id: cur.id, variant: cur.variant}], func(int) { toggleFavorite() })
	if len(pages) > 1 {
		label := strconv.Itoa(page+1) + "/" + strconv.Itoa(len(pages))
		rx := px + pw - 6
		rx -= client.TextWidth(">") + 8
		button(rx, py+18, ">", false, func(int) { page = min(page+1, len(pages)-1) })
		rx -= client.TextWidth(label) + 4
		say(rx, py+20, label, client.White)
		rx -= client.TextWidth("<") + 12
		button(rx, py+18, "<", false, func(int) { page = max(page-1, 0) })
	}
	y := py + 36
	if len(recipes) == 0 {
		if cur.uses {
			say(px+10, y, "Cet objet n'entre dans aucune recette.", dim)
		} else {
			say(px+10, y, "Aucune recette : cet objet se trouve, se récolte ou s'échange.", dim)
		}
		return
	}
	page = max(0, min(page, len(pages)-1))
	for _, r := range recipes[pages[page][0]:pages[page][1]] {
		head := kinds[r.Kind]
		if head == "" {
			head = r.Kind
		}
		say(px+10, y, head, golden)
		if !r.Known {
			say(px+14+client.TextWidth(head), y, "(pas encore apprise)", dim)
		}
		gy := y + 11
		gx := px + 16
		w := max(r.W, 1)
		for i, c := range r.Cells {
			slot(gx+float64(i%w)*cell, gy+float64(i/w)*cell, c, tip)
		}
		ax := gx + float64(w)*cell + 8
		my := gy + (math.Max(float64(r.H), 1)*cell-cell)/2
		arrow(ax, my+5)
		slot(ax+14, my, r.Out, tip)
		y += height(r)
	}
}

// Une flèche de 10 × 7, de l'entrée vers ce qui sort.
func arrow(x, y float64) {
	client.Rect(x, y+3, 7, 1, client.White)
	for k := 0.0; k < 4; k++ {
		client.Rect(x+6+k, y+k, 1, 7-2*k, client.White)
	}
}

func init() {
	client.Start(func() {
		client.OnKey(func(key string) {
			if open {
				switch key {
				case "Backspace":
					if browsing {
						if r := []rune(search); len(r) > 0 {
							search = string(r[:len(r)-1])
							refilter()
						}
					} else {
						back()
					}
				case "ArrowRight", "PageDown":
					page++
				case "ArrowLeft", "PageUp":
					page = max(0, page-1)
				}
				return
			}
			if key != "KeyR" && key != "KeyU" {
				return
			}
			// Sur un objet d'un écran du jeu : ses recettes, ou ses usages.
			if k, _ := client.Window(); k != "" {
				if it, ok := client.SheetAt("survol"); ok {
					openAt(&target{it.ID, max(it.Potion, 0), key == "KeyU"})
					return
				}
			}
			if key == "KeyR" {
				openAt(nil)
			}
		})
		client.OnText(func(t string) {
			if !open || !browsing {
				return
			}
			for _, r := range t {
				if unicode.IsPrint(r) && len([]rune(search)) < 24 {
					search += string(r)
				}
			}
			refilter()
		})
		client.OnWheel(func(dy float64) {
			if browsing {
				scroll -= int(math.Copysign(1, dy))
			} else if dy < 0 {
				page = min(page+1, len(pages)-1)
			} else {
				page = max(page-1, 0)
			}
		})
		client.OnClick(func(x, y float64, b int) {
			for i := len(hits) - 1; i >= 0; i-- {
				h := hits[i]
				if inside(x, y, h.x, h.y, h.w, h.h) {
					h.do(b)
					return
				}
			}
		})
		client.OnClose(func() { open = false })
		client.OnHUD(func() {
			if !open {
				return
			}
			frames++
			hits = hits[:0]
			w, h := client.Screen()
			client.Rect(0, 0, w, h, client.Black.Alpha(0.35))
			px, py := math.Floor((w-pw)/2), math.Floor((h-ph)/2)
			client.Rect(px-1, py-1, pw+2, ph+2, edge)
			client.Rect(px, py, pw, ph, panel)
			title := "Recettes"
			if !browsing {
				what := "Recettes de "
				if cur.uses {
					what = "Usages de "
				}
				title = what + name(cur.id, cur.variant)
			}
			say(px+6, py+5, title, golden)
			button(px+pw-18, py+3, "×", false, func(int) {
				client.CloseScreen()
				open = false
			})
			var tip []string
			if browsing {
				drawList(px, py, &tip)
			} else {
				drawRecipes(px, py, &tip)
			}
			if tip != nil {
				bubble(tip...)
			}
		})
	})
}
