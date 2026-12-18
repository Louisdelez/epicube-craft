// Souris d'inventaire : la molette et la souris rangent plus vite dans les écrans du jeu (Mouse Tweaks, Item
// Scroller, Inventory Essentials).
//
//   - La molette vers le bas sur une pile en pousse un objet dans l'autre partie de l'écran (du coffre vers
//     l'inventaire, ou l'inverse ; sans coffre, du sac vers la barre rapide, ou l'inverse) ; vers le haut, elle en
//     tire un de l'autre partie. Avec Ctrl : toute la pile.
//   - Maj tenue, glisser le bouton gauche sur des cases les Maj-clique toutes.
//   - Tant que la souris est sur une pile, la molette n'est qu'à elle : le recueil ne défile pas.
//
// Un objet poussé un à un, c'est trois clics, comme à la main : prendre la pile, en poser un d'un clic droit,
// reposer le reste. Le serveur juge chacun ; l'extension relit les cases avant chaque nouveau cran.
package main

import (
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	run       suite
	origin    []string // les cases de la suite en cours, où reposer le curseur au besoin
	tries     int      // essais pour reposer le curseur
	acc       float64  // la molette pas encore comptée
	notches   int      // crans en attente : positif, pousser ; négatif, tirer
	notchAt   string   // la case où ils ont été donnés
	notchCtrl bool     // Ctrl était tenue : toute la pile
	held      bool     // la molette est gardée
	prevLeft  bool
	dragDone  map[string]bool // les cases déjà passées pendant le glisser
	dragTodo  []string        // celles qui attendent leur Maj-clic
	locks     = map[string]bool{}
	ticks     int
)

// parties : les deux parties de l'écran entre lesquelles passent les objets : le coffre et l'inventaire du joueur,
// ou, sans coffre, le sac et la barre rapide (comme le Maj-clic du jeu).
func parties(kind string) (a, b []string) {
	if r := rangement(kind); len(r) > 0 {
		return r, cases(0, 35)
	}
	return cases(9, 35), cases(0, 8)
}

func has(list []string, w string) bool {
	for _, x := range list {
		if x == w {
			return true
		}
	}
	return false
}

// autre : la partie où vont les objets de la case where ; nil si elle n'est dans aucune.
func autre(kind, where string) []string {
	a, b := parties(kind)
	switch {
	case has(a, where):
		return sans(b, locks)
	case has(b, where):
		return sans(a, locks)
	}
	return nil
}

// La bourse : la molette y choisit l'objet à reprendre (le jeu), on la lui laisse.
func bourse(it client.Sheet) bool {
	return strings.HasPrefix(strings.ToLower(it.Word), "kinchaku") || len(it.Contents) > 0
}

// pousser : un objet de la case h (toute la pile avec all) vers l'autre partie : sur une pile pareille pas pleine,
// sinon dans une case vide.
func pousser(h string, other []string, all bool) ([]clic, []string) {
	src, ok := client.SheetAt(h)
	if !ok {
		return nil, nil
	}
	if all {
		return []clic{maj(h)}, []string{h}
	}
	k := cle(src)
	t := ""
	there := lire(other)
	for _, c := range there {
		if c.ok && c.key == k && c.it.Count < c.it.MaxStack {
			t = c.where
			break
		}
	}
	if t == "" {
		for _, c := range there {
			if !c.ok {
				t = c.where
				break
			}
		}
	}
	if t == "" {
		dire("Plus de place de l'autre côté")
		return nil, nil
	}
	if src.Count == 1 {
		return []clic{gauche(h), gauche(t)}, []string{h, t}
	}
	return []clic{gauche(h), droit(t), gauche(h)}, []string{h, t}
}

// tirer : un objet pareil à celui de la case h (une pile entière avec all), pris dans l'autre partie, la plus petite
// pile d'abord.
func tirer(h string, other []string, all bool) ([]clic, []string) {
	dst, ok := client.SheetAt(h)
	if !ok || (!all && dst.Count >= dst.MaxStack) {
		return nil, nil
	}
	k := cle(dst)
	s, n := "", 0
	for _, c := range lire(other) {
		if c.ok && c.key == k && (s == "" || c.it.Count <= n) {
			s, n = c.where, c.it.Count
		}
	}
	if s == "" {
		return nil, nil
	}
	if all {
		return []clic{maj(s)}, []string{s}
	}
	if n == 1 {
		return []clic{gauche(s), gauche(h)}, []string{h, s}
	}
	return []clic{gauche(s), droit(h), gauche(s)}, []string{h, s}
}

// Les cases que l'on peut Maj-cliquer en glissant (pas la sortie de l'établi : elle fabriquerait tout).
func glissable(w string) bool {
	return strings.HasPrefix(w, "slot:") || strings.HasPrefix(w, "cont:") || strings.HasPrefix(w, "grille:")
}

// La suite finie : si la souris tient encore quelque chose (un clic refusé), on le repose.
func apres() {
	if _, ok := curseur(); !ok {
		tries = 0
		return
	}
	if tries >= 2 {
		dire("La souris tient encore des objets")
		tries = 0
		return
	}
	tries++
	c, ok := rendre(append(origin, cases(0, 35)...))
	if !ok {
		dire("Plus de place pour ce que tient la souris")
		return
	}
	run.start([]clic{c}, []string{c.where})
}

func init() {
	client.Start(func() {
		client.OnScroll(func(dy float64) {
			if !client.Flag("molette") || !client.CanAct() {
				return
			}
			kind, _ := client.Window()
			if kind == "" {
				return
			}
			where, _, _, _, ok := client.Hover()
			if !ok || autre(kind, where) == nil || locks[where] {
				return
			}
			if it, ok := client.SheetAt(where); !ok || bourse(it) {
				return
			}
			if where != notchAt {
				notches, acc, notchAt = 0, 0, where
			}
			if client.Flag("inverser") {
				dy = -dy
			}
			acc += dy
			for acc >= 1 {
				acc--
				notches--
			}
			for acc <= -1 {
				acc++
				notches++
			}
			notches = max(-16, min(16, notches))
			_, ctrl, _ := client.Modifiers()
			notchCtrl = ctrl && client.Flag("ctrl")
		})

		client.OnTick(func() {
			ticks++
			noteTick()
			if ticks%20 == 1 {
				locks = verrous()
			}
			kind, _ := client.Window()
			if kind == "" {
				run.stop()
				notches, dragTodo = 0, nil
				return
			}
			if run.active {
				// Le joueur clique : on le laisse faire, sans envoyer la suite.
				if l, r := client.Buttons(); (l || r) && run.sent < len(run.clics) {
					run.stop()
					return
				}
				if done, _ := run.tick(); done {
					apres()
				}
				return
			}
			if notches == 0 {
				return
			}
			where, _, _, _, ok := client.Hover()
			l, r := client.Buttons()
			_, holding := curseur()
			if !ok || where != notchAt || l || r || holding || !client.CanAct() {
				notches = 0
				return
			}
			other := autre(kind, where)
			if other == nil {
				notches = 0
				return
			}
			var cl []clic
			var watch []string
			if notches > 0 {
				cl, watch = pousser(where, other, notchCtrl)
				notches--
			} else {
				cl, watch = tirer(where, other, notchCtrl)
				notches++
			}
			if cl == nil {
				notches = 0
				return
			}
			origin = append([]string{where}, other...)
			run.start(cl, watch)
		})

		client.OnHUD(func() {
			kind, _ := client.Window()
			left, _ := client.Buttons()
			act := kind != "" && client.CanAct()

			// La molette gardée tant que la souris est sur une pile qu'elle déplacerait.
			want := false
			where, _, _, _, hovering := client.Hover()
			if act && hovering && client.Flag("molette") && client.Flag("garder") && autre(kind, where) != nil {
				if it, ok := client.SheetAt(where); ok && !bourse(it) {
					want = true
				}
			}
			if want != held {
				client.HoldWheel(want)
				held = want
			}

			// Maj et glisser : chaque case survolée part de l'autre côté.
			if !act || !client.Flag("glisser") {
				prevLeft, dragDone = left, nil
				return
			}
			shift, _, _ := client.Modifiers()
			if left && !prevLeft {
				dragDone = map[string]bool{}
				if hovering {
					dragDone[where] = true // le jeu a déjà fait ce clic-là
				}
			}
			if left && dragDone != nil && shift && hovering && !dragDone[where] && glissable(where) && !locks[where] {
				dragDone[where] = true
				_, item := client.SheetAt(where)
				_, holding := curseur()
				if item && !holding {
					dragTodo = append(dragTodo, where)
				}
			}
			if !left {
				dragDone = nil
			}
			prevLeft = left
			for len(dragTodo) > 0 && client.Pending() < 4 && !run.active {
				client.ClickSlot(dragTodo[0], false, true)
				dragTodo = dragTodo[1:]
			}
		})

		client.OnWindowDraw(func() { montrerNote(true) })
	})
}
