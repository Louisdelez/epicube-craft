// Objets ramassés : à droite, au-dessus de l'équipement, chaque objet ramassé s'affiche quelques secondes : son
// icône, « + 3 Riz », et ce que l'on en porte en tout. Deux ramassages du même objet se cumulent (Pick Up Notifier).
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

type note struct {
	id    int
	name  string
	count int
	at    float64 // l'heure (en ticks) du dernier ramassage
}

var (
	notes []note
	ticks float64
)

const most = 8

func init() {
	client.Start(func() {
		client.OnTick(func() { ticks++ })
		client.OnPickup(func(p client.Pickup) {
			for i := range notes {
				if notes[i].id == p.ID {
					notes[i].count += p.Count
					notes[i].at = ticks
					// Le dernier ramassé remonte en bas de la liste.
					n := notes[i]
					notes = append(append(notes[:i:i], notes[i+1:]...), n)
					return
				}
			}
			notes = append(notes, note{id: p.ID, name: p.Name, count: p.Count, at: ticks})
			if len(notes) > most {
				notes = notes[len(notes)-most:]
			}
		})
		client.OnHUD(func() {
			life := client.Setting("duree") * 20
			kept := notes[:0]
			for _, n := range notes {
				if ticks-n.at < life {
					kept = append(kept, n)
				}
			}
			notes = kept
			if len(notes) == 0 {
				return
			}
			w, h := client.Screen()
			// Au-dessus du coin en bas à droite, sous les notifications.
			y := h - 60 - float64(len(notes))*18
			for _, n := range notes {
				left := life - (ticks - n.at)
				a := math.Min(1, left/20)
				text := "+ " + strconv.Itoa(n.count) + " " + n.name
				if client.Flag("total") {
					text += "  (" + strconv.Itoa(client.CountOf(n.id)) + ")"
				}
				tw := client.TextWidth(text)
				x := w - tw - 26
				// Il glisse depuis le bord en arrivant.
				x += math.Max(0, 6-(ticks-n.at)) * 8
				client.Rect(x-3, y, tw+28, 17, client.Black.Alpha(0.45*a))
				client.IconID(w-21, y, 16, n.id)
				client.Text(x, y+5, text, client.White.Alpha(a))
				y += 18
			}
		})
	})
}
