// Commerce rapide : une offre d'un marchand répétée tant qu'on a de quoi payer (Bulk Villager Trading). La touche
// sur une offre la répète ; Maj + clic aussi (le clic fait le premier échange, l'extension les suivants). La touche
// encore, ou un clic, arrête.
//
// Un échange à la fois : l'extension attend que le serveur l'ait fait (ce qu'on porte a changé) avant de demander
// le suivant. Elle s'arrête quand l'offre est épuisée, quand il manque de quoi payer, et avant que l'inventaire
// plein ne fasse tomber l'objet reçu par terre.
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

var (
	offer    = -1 // l'offre répétée ; -1 : aucune
	done     int  // les échanges faits
	waiting  bool
	before   string
	last     string
	waited   int
	prevLeft bool
	startAt  int // le tick où la répétition a commencé
	ticks    int
)

// Une offre affichée : sa place dans l'écran (deux colonnes de cinq, à la place de la grille, au-dessus du sac).
type zone struct{ x, y, w, h float64 }

func offres() []zone {
	var bag client.SlotPos
	found := false
	for _, s := range client.Slots() {
		if s.Where == "slot:9" {
			bag, found = s, true
			break
		}
	}
	if !found {
		return nil
	}
	_, _, list, ok := client.Trades()
	if !ok {
		return nil
	}
	cell := bag.Size
	x0, yt := bag.X, bag.Y-5*cell-8*cell/18
	var out []zone
	for i := range min(len(list), 10) {
		out = append(out, zone{x0 + float64(i/5)*4.5*cell, yt + float64(i%5)*cell, 4 * cell, cell})
	}
	return out
}

// sous la souris : l'offre survolée, ou -1.
func survolee() int {
	mx, my := client.Mouse()
	for i, z := range offres() {
		if mx >= z.x && my >= z.y && mx < z.x+z.w && my < z.y+z.h {
			return i
		}
	}
	return -1
}

// La place pour un objet reçu : les cases vides et ce qui manque aux piles pareilles.
func place(out client.Stack) bool {
	sh, ok := client.SheetOf(out.ID, 0)
	if !ok {
		return true
	}
	room := 0
	for i := 0; i < 36; i++ {
		it, ok := client.Slot(i)
		switch {
		case !ok:
			room += sh.MaxStack
		case it.ID == out.ID && it.MaxWear == 0:
			room += max(0, sh.MaxStack-it.Count)
		}
	}
	return room >= out.Count
}

// Ce qu'on porte de ce que l'offre prend et donne, et si elle est épuisée.
func etat(o client.Offer) string {
	s := strconv.Itoa(client.CountOf(o.Cost.ID)) + "/" + strconv.Itoa(client.CountOf(o.Out.ID))
	if o.Cost2.ID != 0 {
		s += "/" + strconv.Itoa(client.CountOf(o.Cost2.ID))
	}
	if o.SoldOut {
		s += "/x"
	}
	return s
}

func finir(t string) {
	if t != "" {
		dire(t)
	}
	offer, waiting = -1, false
}

func commencer(i int) {
	if !client.CanAct() {
		dire("Ce serveur ne permet pas aux extensions d'agir")
		return
	}
	offer, done, waiting, startAt = i, 0, false, ticks
}

// pas : le serveur a-t-il répondu au dernier échange ? Puis le suivant, s'il se peut.
func pas() {
	_, _, list, ok := client.Trades()
	if !ok || offer >= len(list) {
		finir("")
		return
	}
	o := list[offer]
	if waiting {
		if client.Pending() > 0 {
			return
		}
		now := etat(o)
		waited++
		switch {
		case now != before && now == last:
			waiting = false
			done++
		case waited > 8+int(client.Ping()/25):
			if now == before {
				finir("Le marchand refuse")
				return
			}
			waiting = false
			done++
		default:
			last = now
			return
		}
	}
	limit := int(client.Setting("maximum"))
	switch {
	case o.SoldOut:
		finir("Offre épuisée (" + strconv.Itoa(done) + ")")
	case client.CountOf(o.Cost.ID) < o.Cost.Count || (o.Cost2.ID != 0 && client.CountOf(o.Cost2.ID) < o.Cost2.Count):
		finir("Plus de quoi payer (" + strconv.Itoa(done) + ")")
	case client.Flag("place") && !place(o.Out):
		finir("Inventaire plein (" + strconv.Itoa(done) + ")")
	case limit > 0 && done >= limit:
		finir(strconv.Itoa(done) + " échanges")
	default:
		before = etat(o)
		last, waited, waiting = before, 0, true
		client.Trade(offer)
	}
}

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key != "repeter" {
				return
			}
			if kind, _ := client.Window(); kind != "trade" {
				return
			}
			if offer >= 0 {
				finir("Arrêté (" + strconv.Itoa(done) + ")")
				return
			}
			if i := survolee(); i >= 0 {
				commencer(i)
			} else {
				dire("Survole une offre")
			}
		})

		client.OnTick(func() {
			ticks++
			noteTick()
			if offer < 0 {
				return
			}
			if kind, _ := client.Window(); kind != "trade" {
				finir("")
				return
			}
			pas()
		})

		client.OnWindowDraw(func() {
			left, _ := client.Buttons()
			click := left && !prevLeft
			prevLeft = left
			if kind, _ := client.Window(); kind != "trade" {
				return
			}
			zones := offres()
			if click {
				shift, _, _ := client.Modifiers()
				i := survolee()
				switch {
				case offer >= 0 && ticks-startAt > 2:
					// Un clic arrête la répétition (celui qui l'a lancée ne compte pas).
					finir("Arrêté (" + strconv.Itoa(done) + ")")
				case offer < 0 && shift && i >= 0 && client.Flag("maj_clic"):
					// Le clic du joueur fait le premier échange : on le compte comme le premier attendu.
					commencer(i)
					if _, _, list, ok := client.Trades(); ok && i < len(list) {
						o := list[i]
						before = etat(o)
						last, waited, waiting = before, 0, true
					}
				}
			}
			if offer >= 0 && offer < len(zones) {
				z := zones[offer]
				c := client.RGBA(1, 0.82, 0.3, 0.9)
				client.Rect(z.x, z.y, z.w, 1, c)
				client.Rect(z.x, z.y+z.h-1, z.w, 1, c)
				client.Rect(z.x, z.y, 1, z.h, c)
				client.Rect(z.x+z.w-1, z.y, 1, z.h, c)
				t := "x" + strconv.Itoa(done)
				tw := client.TextWidth(t)
				client.Rect(z.x+z.w-tw-5, z.y+1, tw+4, 10, client.Black.Alpha(0.7))
				client.Text(z.x+z.w-tw-3, z.y+2, t, client.RGBA(1, 0.82, 0.3, 1))
			}
			montrerNote(true)
		})
	})
}
