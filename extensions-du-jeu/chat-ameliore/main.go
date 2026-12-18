// Chat amélioré : l'heure au bout de chaque ligne du chat, les lignes répétées regroupées, et l'historique du chat
// gardé d'une partie à l'autre, dans une fenêtre qu'on parcourt et où l'on cherche (Chat Patches, More Chat
// History).
//
// L'heure s'écrit au bout de la ligne, pas devant : le jeu reconnaît qui parle au début de la ligne (« <Ren> »),
// pour les têtes du chat, les joueurs masqués et le délai du chat.
//
// Une ligne déjà affichée ne se change plus : une ligne qui se répète est donc cachée, et quand elle cesse, une
// courte ligne dit combien de fois elle est revenue.
package main

import (
	"math"
	"strconv"
	"strings"
	"time"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	pw, ph   = 420.0, 250.0
	row      = 10.0
	maxBytes = 250000 // ce que garde la mémoire d'un monde pour l'historique (256 Ko par valeur au plus)
	kindPart = 9      // une entrée de l'historique qui marque le début d'une partie
	silence  = 30     // ticks sans répétition avant d'écrire le compte (1,5 s)
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
)

// Une ligne de l'historique : quand elle est arrivée (« 2026-12-18 20:32 »), sa nature, combien de fois, son texte.
type entry struct {
	at    string
	kind  int
	count int
	text  string
	rows  []string // le texte coupé à la largeur de la fenêtre (calculé à l'affichage)
}

var (
	place   string
	loaded  bool
	history []entry
	dirty   bool
	ticks   int

	// La dernière ligne reçue, et ses répétitions cachées qui n'ont pas encore été dites.
	lastText  string
	lastKind  int
	lastAt    time.Time
	repeats   int
	quietFor  int
	lastEntry = -1

	open    bool
	confirm bool // « Effacer » demande une seconde fois
	fresh   bool // la fenêtre vient de s'ouvrir, à cette image
	search  string
	scroll  int // entrées sautées depuis le bas
	frames  int
	sawKey  bool
	hits    []hit
)

type hit struct {
	x, y, w, h float64
	do         func()
}

// now : l'heure du joueur. Le bac à sable ne connaît que l'heure universelle : le réglage donne l'écart.
func now() time.Time {
	return time.Now().UTC().Add(time.Duration(client.Setting("fuseau")*60) * time.Minute)
}

func stamp(t time.Time) string {
	if client.Flag("secondes") {
		return t.Format("15:04:05")
	}
	return t.Format("15:04")
}

// clean retire les retours à la ligne et les tabulations, qui séparent les entrées gardées.
func clean(s string) string {
	return strings.Map(func(r rune) rune {
		if r == '\n' || r == '\r' || r == '\t' {
			return ' '
		}
		return r
	}, s)
}

// strip retire les codes de couleur (§a, §#rrggbb) et les événements (§{...§|, §}) d'une ligne.
func strip(s string) string {
	if !strings.ContainsRune(s, '§') {
		return s
	}
	var b strings.Builder
	r := []rune(s)
	for i := 0; i < len(r); i++ {
		if r[i] != '§' {
			b.WriteRune(r[i])
			continue
		}
		i++
		if i >= len(r) {
			break
		}
		switch r[i] {
		case '#':
			i += 6
		case '{':
			for i+1 < len(r) && !(r[i] == '§' && r[i+1] == '|') {
				i++
			}
			i++
		}
	}
	return b.String()
}

// excerpt : le début d'une ligne, pour la nommer.
func excerpt(s string) string {
	r := []rune(strip(s))
	if len(r) > 32 {
		return string(r[:30]) + "..."
	}
	return string(r)
}

// ------------------------------------------------------------------------------------------------ la mémoire

// ensure charge l'historique du monde où l'on joue, s'il a changé, et marque le début de la partie.
func ensure() {
	p := client.Place()
	if loaded && p == place {
		return
	}
	// Ce qui n'était pas encore gardé est perdu : la mémoire est déjà celle du nouveau monde (un quart de seconde au
	// plus, voir OnTick).
	place, loaded, dirty = p, true, false
	history = history[:0]
	lastText, repeats, lastEntry = "", 0, -1
	if v, ok := client.Load("historique"); ok {
		for _, l := range strings.Split(v, "\n") {
			f := strings.SplitN(l, "\t", 4)
			if len(f) != 4 {
				continue
			}
			k, e1 := strconv.Atoi(f[1])
			n, e2 := strconv.Atoi(f[2])
			if e1 != nil || e2 != nil {
				continue
			}
			history = append(history, entry{at: f[0], kind: k, count: max(1, n), text: f[3]})
		}
	}
	add(entry{at: now().Format("2006-01-02 15:04"), kind: kindPart, count: 1})
}

func add(e entry) {
	history = append(history, e)
	keep := int(client.Setting("lignes"))
	if keep < 10 {
		keep = 10
	}
	if over := len(history) - keep; over > 0 {
		history = append(history[:0], history[over:]...)
		lastEntry -= over
	}
	dirty = true
}

// save garde l'historique (les plus anciennes lignes partent si elles ne tiennent plus).
func save() {
	if !loaded || !dirty {
		return
	}
	dirty = false
	lines := make([]string, len(history))
	size := 0
	for i, e := range history {
		lines[i] = e.at + "\t" + strconv.Itoa(e.kind) + "\t" + strconv.Itoa(e.count) + "\t" + e.text
		size += len(lines[i]) + 1
	}
	from := 0
	for size > maxBytes && from < len(lines) {
		size -= len(lines[from]) + 1
		from++
	}
	client.Store("historique", strings.Join(lines[from:], "\n"))
}

// ------------------------------------------------------------------------------------------------ le chat

// flush dit combien de fois la dernière ligne s'est répétée, si elle l'a fait ; named : une autre ligne est déjà
// arrivée, on rappelle laquelle.
func flush(named bool) {
	if repeats == 0 {
		return
	}
	n := strconv.Itoa(repeats)
	fois := " fois de plus)"
	if named {
		client.Chat("§7(« " + excerpt(lastText) + " » répétée " + n + fois)
	} else {
		client.Chat("§7(ligne précédente répétée " + n + fois)
	}
	repeats = 0
}

func onChat(text string, kind int) {
	ensure()
	t := now()
	text = clean(text)
	if client.Flag("regrouper") && lastText != "" && text == lastText && kind == lastKind && t.Sub(lastAt) < time.Duration(client.Setting("fenetre"))*time.Second {
		client.ChatHide()
		repeats++
		quietFor = 0
		lastAt = t
		if lastEntry >= 0 && lastEntry < len(history) {
			history[lastEntry].count++
			history[lastEntry].rows = nil
			dirty = true
		}
		return
	}
	flush(true)
	lastText, lastKind, lastAt = text, kind, t
	add(entry{at: t.Format("2006-01-02 15:04"), kind: kind, count: 1, text: text})
	lastEntry = len(history) - 1
	if client.Flag("heure") {
		client.ChatRewrite(text + " §7[" + stamp(t) + "]")
	}
}

// ------------------------------------------------------------------------------------------------ la fenêtre

func area(x, y, w, h float64, do func()) { hits = append(hits, hit{x, y, w, h, do}) }

func inside(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

func fold(s string) string {
	r := strings.NewReplacer("à", "a", "â", "a", "é", "e", "è", "e", "ê", "e", "ë", "e", "î", "i", "ï", "i", "ô", "o", "ù", "u", "û", "u", "ç", "c")
	return r.Replace(strings.ToLower(s))
}

func button(x, y float64, label string, do func()) float64 {
	w := client.TextWidth(label) + 8
	mx, my := client.Mouse()
	bg := client.RGBA(0.2, 0.18, 0.24, 1)
	if inside(mx, my, x, y, w, 12) {
		bg = client.RGBA(0.32, 0.3, 0.36, 1)
	}
	client.Rect(x, y, w, 12, bg)
	say(x+4, y+2, label, client.White)
	area(x, y, w, 12, do)
	return w
}

// wrap coupe un texte en lignes d'au plus w points, entre les mots quand c'est possible.
func wrap(text string, w float64) []string {
	if client.TextWidth(text) <= w {
		return []string{text}
	}
	var out []string
	r := []rune(text)
	for len(r) > 0 {
		// La plus longue tête qui tient, cherchée par dichotomie.
		lo, hi := 1, len(r)
		for lo < hi {
			mid := (lo + hi + 1) / 2
			if client.TextWidth(string(r[:mid])) <= w {
				lo = mid
			} else {
				hi = mid - 1
			}
		}
		cut := lo
		if cut < len(r) {
			for k := cut; k > cut/2; k-- {
				if r[k] == ' ' {
					cut = k
					break
				}
			}
		}
		out = append(out, string(r[:cut]))
		r = r[cut:]
		for len(r) > 0 && r[0] == ' ' {
			r = r[1:]
		}
	}
	return out
}

func color(kind int) client.Color {
	switch kind {
	case 1:
		return client.RGBA(1, 0.9, 0.5, 1)
	case 2:
		return client.RGBA(1, 0.45, 0.4, 1)
	case 3:
		return client.RGBA(0.78, 0.74, 1, 1)
	}
	return client.White
}

// day écrit une date « 2026-12-18 » à la française : « 18/12/2026 ».
func day(at string) string {
	if len(at) < 10 {
		return at
	}
	return at[8:10] + "/" + at[5:7] + "/" + at[0:4]
}

func clock(at string) string {
	if len(at) < 16 {
		return ""
	}
	return at[11:16]
}

func matches(e entry) bool {
	q := fold(strings.TrimSpace(search))
	return q == "" || e.kind == kindPart || strings.Contains(fold(strip(e.text)), q)
}

func openWindow() {
	ensure()
	open, scroll, confirm, fresh = true, 0, false, true
	for i := range history {
		history[i].rows = nil // la taille de l'interface a pu changer
	}
	client.OpenScreen()
}

func closeWindow() {
	if open {
		open = false
		client.CloseScreen()
	}
}

func draw() {
	hits = hits[:0]
	frames++
	w, h := client.Screen()
	client.Rect(0, 0, w, h, client.Black.Alpha(0.35))
	px, py := math.Floor((w-pw)/2), math.Floor((h-ph)/2)
	client.Rect(px-1, py-1, pw+2, ph+2, edge)
	client.Rect(px, py, pw, ph, panel)
	say(px+6, py+5, "Historique du chat", golden)
	button(px+pw-18, py+3, "×", closeWindow)
	// La recherche.
	sx := px + 6
	client.Rect(sx, py+18, 180, 12, client.Black.Alpha(0.6))
	caret := ""
	if (frames/30)%2 == 0 {
		caret = "_"
	}
	if search == "" {
		say(sx+3, py+20, "Chercher..."+caret, dim)
	} else {
		say(sx+3, py+20, search+caret, client.White)
	}
	label := "Effacer l'historique"
	if confirm {
		label = "Tout effacer ? Oui"
	}
	bx := px + pw - 6 - client.TextWidth(label) - 8
	button(bx, py+18, label, func() {
		if !confirm {
			confirm = true
			return
		}
		history = history[:0]
		lastEntry, dirty, scroll, confirm = -1, true, 0, false
		save()
	})
	// Les lignes, de la plus récente (en bas) à la plus ancienne.
	top, bottom := py+36, py+ph-6
	textX := px + 40
	textW := pw - 52
	list := make([]int, 0, len(history))
	lines := 0
	for i, e := range history {
		if matches(e) {
			list = append(list, i)
			if e.kind != kindPart {
				lines++
			}
		}
	}
	scroll = max(0, min(scroll, len(list)-1))
	y := bottom
	shown := 0
	for k := len(list) - 1 - scroll; k >= 0 && y > top; k-- {
		e := &history[list[k]]
		if e.kind == kindPart {
			y -= row + 4
			if y < top {
				break
			}
			t := "Partie du " + day(e.at) + " à " + clock(e.at)
			tw := client.TextWidth(t)
			mid := px + pw/2
			client.Rect(px+8, y+4, pw-16, 1, edge.Alpha(0.6))
			client.Rect(mid-tw/2-4, y, tw+8, row, panel)
			say(mid-tw/2, y+1, t, golden)
			shown++
			continue
		}
		if e.rows == nil {
			t := strip(e.text)
			if e.count > 1 {
				t += " (x" + strconv.Itoa(e.count) + ")"
			}
			e.rows = wrap(t, textW)
		}
		need := float64(len(e.rows)) * row
		if y-need < top && shown > 0 {
			break
		}
		y -= need
		say(px+8, y, clock(e.at), dim)
		for j, r := range e.rows {
			if y+float64(j)*row >= top {
				say(textX, y+float64(j)*row, r, color(e.kind))
			}
		}
		shown++
	}
	if lines == 0 {
		say(px+10, top, "Rien à montrer pour l'instant.", dim)
	}
	// La barre de défilement : où l'on est dans la liste.
	if n := len(list); n > shown && n > 0 {
		hgt := bottom - top
		pos := float64(n-scroll-shown) / float64(n)
		client.Rect(px+pw-4, top, 2, hgt, client.Black.Alpha(0.5))
		client.Rect(px+pw-4, top+hgt*math.Max(0, pos), 2, math.Max(6, hgt*float64(shown)/float64(n)), dim)
	}
}

// actionAllowed : la touche vient du jeu (pas d'une fenêtre d'une autre extension où l'on écrit), sans écran du
// jeu ouvert, ni Ctrl ni F3 (leurs combinaisons).
func actionAllowed() bool {
	if !sawKey {
		return false
	}
	if k, _ := client.Window(); k != "" {
		return false
	}
	if _, ctrl, _ := client.Modifiers(); ctrl || client.KeyDown("F3") {
		return false
	}
	return true
}

func init() {
	client.Start(func() {
		client.OnChat(onChat)
		client.OnTick(func() {
			ticks++
			if repeats > 0 {
				if quietFor++; quietFor >= silence {
					flush(false)
				}
			}
			if ticks%5 == 0 {
				if loaded && client.Place() != place {
					ensure()
				}
				save()
			}
		})
		client.OnKey(func(key string) {
			sawKey = true
			if open && key == "Backspace" {
				if r := []rune(search); len(r) > 0 {
					search = string(r[:len(r)-1])
					scroll = 0
				}
			}
		})
		client.OnAction(func(key string) {
			if key != "historique" {
				return
			}
			// Fenêtre ouverte, la touche sert à écrire dans la recherche : Échap la ferme.
			if !open && actionAllowed() {
				openWindow()
			}
		})
		client.OnText(func(t string) {
			if fresh {
				return // la lettre de la touche qui vient d'ouvrir la fenêtre
			}
			for _, r := range t {
				if unicode.IsPrint(r) && len([]rune(search)) < 32 {
					search += string(r)
				}
			}
			scroll = 0
		})
		client.OnWheel(func(dy float64) { scroll += int(math.Copysign(1, dy)) })
		client.OnClick(func(x, y float64, b int) {
			was := confirm
			confirm = false
			for i := len(hits) - 1; i >= 0; i-- {
				if h := hits[i]; inside(x, y, h.x, h.y, h.w, h.h) {
					confirm = was
					h.do()
					return
				}
			}
		})
		client.OnClose(func() { open = false })
		client.OnHUD(func() {
			defer func() { sawKey = false }()
			if open {
				draw()
			}
			fresh = false
		})
	})
}
