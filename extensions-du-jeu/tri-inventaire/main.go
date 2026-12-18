// Tri de l'inventaire : une touche range le coffre ouvert, ou le sac (Inventory Profiles Next, Client Sort,
// Inventory Sorting). Les piles pareilles se rassemblent, puis tout se range par catégorie (l'ordre de
// l'inventaire créatif) ou par nom.
//
// Le tri se fait au curseur, comme à la main : prendre une pile, la poser, reprendre celle qui était là. Une
// suite de deux ou trois clics à la fois, un par tick ; après chacune, l'extension relit les cases et choisit la
// suivante d'après ce que le serveur a vraiment fait.
//
// Le réapprovisionnement : quand la pile tenue s'épuise (blocs posés, nourriture mangée, outil cassé), la case de
// la barre rapide qui tient la même chose est choisie. Remplir la case depuis le sac, comme dans Minecraft, n'est
// pas possible : le serveur refuse les clics dans l'inventaire tant qu'il n'est pas ouvert.
package main

import (
	"sort"
	"strings"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// Un tri en cours.
type travail struct {
	kind      string
	region    []string
	steps     int
	fails     int
	noStack   map[string]bool // les piles que le serveur a refusé d'empiler
	merging   string          // la case qui recevait la dernière fusion
	mergeKey  string
	mergeWant int // ce qu'elle devait tenir après
	recovered int
}

var (
	run    suite
	tri    *travail
	order  map[int]int // l'ordre de l'inventaire créatif
	ticks  int
	locked = map[string]bool{}

	// Le réapprovisionnement.
	lastSel  = -1
	lastItem client.Item
	lastHad  bool
)

// Sans accents ni majuscules, pour l'ordre alphabétique.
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
		case 'û', 'ù', 'ü', 'ū':
			r = 'u'
		case 'ç':
			r = 'c'
		}
		if unicode.IsLetter(r) || unicode.IsDigit(r) || r == ' ' {
			b.WriteRune(r)
		}
	}
	return b.String()
}

// rang : la place d'un objet dans l'ordre de l'inventaire créatif (lu une fois).
func rang(id int) int {
	if order == nil {
		order = map[int]int{}
		for i, it := range client.Items(-1) {
			if _, ok := order[it.ID]; !ok {
				order[it.ID] = i
			}
		}
	}
	if r, ok := order[id]; ok {
		return r
	}
	return 1<<20 + id
}

// avant dit si la pile a se range avant la pile b.
func avant(a, b lue, byName bool) bool {
	if a.ok != b.ok {
		return a.ok
	}
	if !a.ok {
		return false
	}
	if byName {
		if na, nb := fold(a.it.Name), fold(b.it.Name); na != nb {
			return na < nb
		}
	}
	if ra, rb := rang(a.it.ID), rang(b.it.ID); ra != rb {
		return ra < rb
	}
	if a.key != b.key {
		return a.key < b.key
	}
	return a.it.Count > b.it.Count
}

// pareil : la case tient ce qu'on veut à cette place (le même objet, autant).
func pareil(a, b lue) bool {
	if !a.ok || !b.ok {
		return a.ok == b.ok
	}
	return a.key == b.key && a.it.Count == b.it.Count
}

func finir(t string) {
	if t != "" {
		dire(t)
	}
	tri = nil
	run.stop()
}

// commencer : la touche. Le coffre ouvert, sauf si la souris est sur l'inventaire du joueur ; sans coffre, le sac
// (et la barre rapide, si on le veut).
func commencer() {
	if tri != nil {
		finir("Tri arrêté")
		return
	}
	kind, _ := client.Window()
	if kind == "" {
		return
	}
	if !client.CanAct() {
		dire("Ce serveur ne permet pas aux extensions d'agir")
		return
	}
	if _, ok := curseur(); ok {
		dire("Pose d'abord ce que tient la souris")
		return
	}
	locked = verrous()
	region := rangement(kind)
	if where, _, _, _, ok := client.Hover(); len(region) == 0 || (ok && strings.HasPrefix(where, "slot:")) {
		region = cases(9, 35)
		if client.Flag("barre") {
			region = cases(0, 35)
		}
	}
	region = sans(region, locked)
	if len(region) < 2 {
		return
	}
	tri = &travail{kind: kind, region: region, noStack: map[string]bool{}}
}

// suivant : relit les cases et choisit la suite de clics qui avance le tri ; faux quand il est fini.
func suivant() bool {
	t := tri
	// La souris tient quelque chose (un clic refusé) : on le repose d'abord.
	if _, ok := curseur(); ok {
		t.recovered++
		c, ok := rendre(append(append([]string{}, t.region...), cases(0, 35)...))
		if !ok || t.recovered > 3 {
			finir("Plus de place pour ce que tient la souris")
			return false
		}
		run.start([]clic{c}, []string{c.where})
		return true
	}
	here := lire(t.region)

	// D'abord, les piles pareilles se rassemblent : la seconde sur la première.
	for i := range here {
		a := here[i]
		if !a.ok || a.it.Count >= a.it.MaxStack || t.noStack[a.key] {
			continue
		}
		for j := i + 1; j < len(here); j++ {
			b := here[j]
			if !b.ok || b.key != a.key {
				continue
			}
			cl := []clic{gauche(b.where), gauche(a.where)}
			if a.it.Count+b.it.Count > a.it.MaxStack {
				cl = append(cl, gauche(b.where))
			}
			t.merging, t.mergeKey, t.mergeWant = a.where, a.key, min(a.it.Count+b.it.Count, a.it.MaxStack)
			run.start(cl, []string{a.where, b.where})
			return true
		}
	}
	t.merging = ""

	// Puis chaque place reçoit ce qui doit y être, échangé avec ce qui y est.
	want := append([]lue{}, here...)
	byName := client.Flag("nom")
	sort.SliceStable(want, func(i, j int) bool { return avant(want[i], want[j], byName) })
	for p := range here {
		if pareil(here[p], want[p]) {
			continue
		}
		for q := p + 1; q < len(here); q++ {
			if !pareil(here[q], want[p]) {
				continue
			}
			cl := []clic{gauche(here[q].where), gauche(here[p].where)}
			if here[p].ok {
				cl = append(cl, gauche(here[q].where))
			}
			run.start(cl, []string{here[p].where, here[q].where})
			return true
		}
		// Ce qui devait venir ici n'est plus nulle part : quelque chose a bougé sans nous.
		finir("Tri interrompu")
		return false
	}
	return false
}

// remettre : la pile tenue vient de s'épuiser ; la barre rapide en a-t-elle d'autres ?
func remettre() {
	if !client.Flag("reappro") {
		lastSel = -1
		return
	}
	kind, _ := client.Window()
	sel := client.Selected()
	it, ok := client.Slot(sel)
	if kind != "" {
		lastSel = -1
		return
	}
	// Une pile jetée d'un coup (Ctrl+Q) ne compte pas : seulement les derniers objets, ou un outil qui casse.
	if sel == lastSel && lastHad && !ok && (lastItem.Count <= 3 || lastItem.MaxWear > 0) && client.CanAct() {
		best := -1
		for d := 1; d < 9 && best < 0; d++ {
			for _, k := range []int{sel + d, sel - d} {
				if k < 0 || k > 8 {
					continue
				}
				if o, ok := client.Slot(k); ok && o.ID == lastItem.ID && o.Name == lastItem.Name {
					best = k
					break
				}
			}
		}
		if best >= 0 {
			client.Select(best)
		}
	}
	lastSel, lastItem, lastHad = sel, it, ok
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key == "trier" {
				commencer()
			}
		})

		client.OnTick(func() {
			ticks++
			noteTick()
			remettre()
			if tri == nil {
				return
			}
			if kind, _ := client.Window(); kind != tri.kind {
				finir("")
				return
			}
			// Le joueur clique pendant le tri : il reprend la main.
			if l, r := client.Buttons(); l || r {
				finir("Tri interrompu")
				return
			}
			if run.active {
				done, changed := run.tick()
				if !done {
					return
				}
				if !changed {
					tri.fails++
					if tri.fails >= 3 {
						finir("Le serveur refuse ce tri")
						return
					}
				}
				// Une fusion qui n'a pas donné le compte : ces piles ne s'empilent pas (ce qui ne se lit pas les
				// sépare) ; elles ont été échangées à la place.
				if tri.merging != "" {
					if it, ok := client.SheetAt(tri.merging); !ok || it.Count != tri.mergeWant {
						tri.noStack[tri.mergeKey] = true
					}
				}
			}
			tri.steps++
			if tri.steps > 800 {
				finir("Tri trop long, arrêté")
				return
			}
			if !suivant() && tri != nil {
				finir("Trié")
			}
		})

		client.OnWindowDraw(func() { montrerNote(true) })
		client.OnHUD(func() {
			if kind, _ := client.Window(); kind == "" {
				client.Above()
				montrerNote(false)
			}
		})
	})
}
