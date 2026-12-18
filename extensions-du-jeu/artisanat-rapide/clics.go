// Les suites de clics dans un écran du jeu, partagées par les extensions qui rangent l'inventaire (le même fichier
// dans souris-inventaire, tri-inventaire et artisanat-rapide).
//
// Le serveur est seul juge : un clic n'est jamais tenu pour fait. Une suite part à un clic par tick, puis on attend
// que les cases regardées aient changé et ne bougent plus (la réponse du serveur est arrivée) ; ensuite seulement on
// relit l'inventaire pour choisir la suite suivante.
package main

import (
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// Un clic sur une case : gauche, droit (la moitié, ou un seul objet posé), ou Maj-clic (vers l'autre partie).
type clic struct {
	where        string
	right, shift bool
}

func gauche(w string) clic { return clic{where: w} }
func droit(w string) clic  { return clic{where: w, right: true} }
func maj(w string) clic    { return clic{where: w, shift: true} }

// Une suite de clics en cours.
type suite struct {
	clics  []clic
	sent   int
	watch  []string
	before string // les cases regardées et le curseur, avant le premier clic
	last   string // à la dernière lecture
	waited int    // ticks d'attente depuis le dernier clic
	active bool
}

// cle rend ce qui distingue une pile d'une autre qui ne s'empilerait pas avec elle : le genre, le remède d'une
// fiole, l'usure, le nom (donné à l'enclume) et les enchantements. Ce qui ne se lit pas (le contenu d'une bourse,
// un ezu) ne s'y voit pas : le serveur le dira, en refusant d'empiler.
func cle(it client.Sheet) string {
	var b strings.Builder
	b.WriteString(strconv.Itoa(it.ID))
	b.WriteByte('/')
	b.WriteString(strconv.Itoa(it.Potion))
	b.WriteByte('/')
	b.WriteString(strconv.Itoa(it.Durability))
	b.WriteByte('/')
	b.WriteString(it.Name)
	for _, e := range it.Enchants {
		b.WriteByte('/')
		b.WriteString(e.Name)
		b.WriteString(strconv.Itoa(e.Level))
	}
	return b.String()
}

// etat : des cases et le curseur, en une chaîne (pour voir que le serveur a répondu).
func etat(where []string) string {
	var b strings.Builder
	for i := 0; i <= len(where); i++ {
		w := "curseur"
		if i < len(where) {
			w = where[i]
		}
		if it, ok := client.SheetAt(w); ok {
			b.WriteString(cle(it))
			b.WriteByte('*')
			b.WriteString(strconv.Itoa(it.Count))
		}
		b.WriteByte(';')
	}
	return b.String()
}

// Combien de ticks attendre la réponse du serveur : un peu plus que l'aller-retour.
func patience() int {
	t := 8 + int(client.Ping()/25)
	if t > 80 {
		t = 80
	}
	return t
}

// start lance une suite ; watch : les cases qu'elle doit changer.
func (s *suite) start(clics []clic, watch []string) {
	*s = suite{clics: clics, watch: watch, before: etat(watch), active: true}
	s.last = s.before
}

// stop oublie les clics pas encore partis (ceux déjà partis, le serveur les jugera).
func (s *suite) stop() { s.active = false }

// tick envoie le clic suivant, ou attend la réponse. done : la suite est finie ; changed : le serveur a bien changé
// les cases regardées.
func (s *suite) tick() (done, changed bool) {
	if !s.active {
		return true, false
	}
	if s.sent < len(s.clics) {
		if client.Pending() > 2 {
			return false, false
		}
		c := s.clics[s.sent]
		client.ClickSlot(c.where, c.right, c.shift)
		s.sent++
		return false, false
	}
	if client.Pending() > 0 {
		return false, false
	}
	now := etat(s.watch)
	s.waited++
	if now != s.before && now == s.last {
		s.active = false
		return true, true
	}
	s.last = now
	if s.waited > patience() {
		s.active = false
		return true, now != s.before
	}
	return false, false
}

// Une case lue : son nom, et son objet s'il y en a un.
type lue struct {
	where string
	it    client.Sheet
	ok    bool
	key   string
}

func lire(where []string) []lue {
	out := make([]lue, len(where))
	for i, w := range where {
		it, ok := client.SheetAt(w)
		out[i] = lue{where: w, it: it, ok: ok}
		if ok {
			out[i].key = cle(it)
		}
	}
	return out
}

// curseur rend ce que tient la souris.
func curseur() (client.Sheet, bool) { return client.SheetAt("curseur") }

// rendre : la souris tient encore quelque chose ; le clic qui le repose dans une des cases (la même pile pas
// pleine d'abord, puis une case vide ; pas une case verrouillée). ok faux : aucune ne le prend.
func rendre(places []string) (clic, bool) {
	cur, ok := curseur()
	if !ok {
		return clic{}, false
	}
	k := cle(cur)
	cases := lire(sans(places, verrous()))
	for _, c := range cases {
		if c.ok && c.key == k && c.it.Count < c.it.MaxStack {
			return gauche(c.where), true
		}
	}
	for _, c := range cases {
		if !c.ok {
			return gauche(c.where), true
		}
	}
	return clic{}, false
}

// Les cases du joueur : first à last compris ("slot:9" à "slot:35" : le sac).
func cases(first, last int) []string {
	out := make([]string, 0, last-first+1)
	for i := first; i <= last; i++ {
		out = append(out, "slot:"+strconv.Itoa(i))
	}
	return out
}

// rangement : les cases du coffre (ou de la malle) de l'écran ouvert, sans la selle ni la parure d'une monture ; vide
// pour les autres écrans (four, alambic, établi...).
func rangement(kind string) []string {
	first := 0
	switch kind {
	case "chest", "bigchest", "dispenser", "hopper":
	case "pack", "llama":
		first = 2
	default:
		return nil
	}
	var out []string
	for _, s := range client.Slots() {
		if !strings.HasPrefix(s.Where, "cont:") {
			continue
		}
		if i, err := strconv.Atoi(s.Where[5:]); err == nil && i >= first {
			out = append(out, s.Where)
		}
	}
	return out
}

// verrous : les cases que verrouille l'extension « Objets verrouillés » dans ce monde ; ses clics n'y passent pas,
// on les laisse de côté.
func verrous() map[string]bool {
	out := map[string]bool{}
	v, ok := client.LoadOf("objets-verrouilles", "verrous")
	if !ok {
		return out
	}
	for _, w := range strings.Split(v, ",") {
		if w != "" {
			out[w] = true
		}
	}
	return out
}

// sans retire des cases celles d'un ensemble.
func sans(where []string, out map[string]bool) []string {
	if len(out) == 0 {
		return where
	}
	keep := where[:0:0]
	for _, w := range where {
		if !out[w] {
			keep = append(keep, w)
		}
	}
	return keep
}

// ------------------------------------------------------------------------------------------------ un mot

var (
	note     string
	noteLeft float64 // ses secondes qui restent
)

// dire montre un mot quelques secondes : au-dessus de l'écran du jeu ouvert, sinon en haut de l'écran.
func dire(t string) { note, noteLeft = t, 2.5 }

// noteTick : dans OnTick.
func noteTick() {
	if noteLeft > 0 {
		noteLeft -= 0.05
	}
}

// montrerNote : dans OnWindowDraw (window vrai) et dans OnHUD (sans écran du jeu).
func montrerNote(window bool) {
	if noteLeft <= 0 || note == "" {
		return
	}
	w, h := client.Screen()
	x, y := w/2, h*0.22
	if window {
		top, left, right := 1e9, 1e9, -1e9
		for _, s := range client.Slots() {
			top = min(top, s.Y)
			left = min(left, s.X)
			right = max(right, s.X+s.Size)
		}
		if top == 1e9 {
			return
		}
		x, y = (left+right)/2, top-34
		if y < 2 {
			y = 2
		}
	}
	a := min(1, noteLeft/0.4)
	tw := client.TextWidth(note)
	client.Rect(x-tw/2-4, y-3, tw+8, 14, client.Black.Alpha(0.7*a))
	client.Text(x-tw/2, y, note, client.White.Alpha(a))
}
