// Pêche automatique : quand un poisson mord à la ligne, la canne se relève toute seule, puis se relance après un
// court délai (XPlus Autofish). C'est une triche : un serveur peut la refuser.
//
// Elle ne pêche qu'une canne à pêche en main : si le joueur prend autre chose, elle s'arrête. Quand la canne se
// casse (la case tenue se vide), elle peut prendre une autre canne de la barre rapide ; elle peut aussi s'arrêter
// avant qu'une canne usée ne casse. Elle ne voit pas si la ligne est lancée : elle répond seulement aux touches.
package main

import (
	"math"
	"math/rand"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const worn = 2 // l'usure qui reste en deçà de laquelle une canne est épargnée

var (
	dim    = client.RGBA(0.75, 0.75, 0.8, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
	bad    = client.RGBA(1, 0.45, 0.4, 1)
)

var (
	rod     = -1 // le numéro de la canne à pêche ; -1 : pas encore trouvé
	looked  int
	ticks   int
	reelAt  = -1 // le tick où relever la ligne
	castAt  = -1 // le tick où la relancer
	rodSlot = -1 // la case de la barre rapide qui tenait la canne
	bites   int  // touches depuis le début de la partie
	note    string
	noteFor int
)

// fold : minuscules, sans accents, pour chercher un nom.
func fold(s string) string {
	r := strings.NewReplacer("à", "a", "â", "a", "é", "e", "è", "e", "ê", "e", "ç", "c")
	return r.Replace(strings.ToLower(s))
}

// find cherche la canne à pêche parmi les objets du jeu.
func find() {
	for _, it := range client.Items(-1) {
		if it.Word == "canne_a_peche" {
			rod = it.ID
			return
		}
	}
	for _, it := range client.Items(-1) {
		if strings.Contains(fold(it.Name), "canne a peche") {
			rod = it.ID
			return
		}
	}
}

// holding : le joueur tient-il une canne, et assez solide ?
func holding() (ok, sturdy bool) {
	it, has := client.Held()
	if !has || rod < 0 || it.ID != rod {
		return false, false
	}
	return true, it.MaxWear == 0 || it.Wear > worn || !client.Flag("epargner")
}

// otherRod : une autre canne de la barre rapide, assez solide ; -1 s'il n'y en a pas.
func otherRod() int {
	sel := client.Selected()
	for i := 0; i < 9; i++ {
		if i == sel {
			continue
		}
		it, ok := client.Slot(i)
		if ok && it.ID == rod && (it.MaxWear == 0 || it.Wear > worn || !client.Flag("epargner")) {
			return i
		}
	}
	return -1
}

// later : un délai en ticks, avec un peu de hasard (pour ne pas pêcher comme une horloge).
func later(ms float64) int {
	j := client.Setting("hasard") / 100
	ms *= 1 + (rand.Float64()*2-1)*j
	return int(math.Max(1, math.Round(ms/50)))
}

func tell(t string) {
	note, noteFor = t, 60
}

func stop(why string) {
	reelAt, castAt = -1, -1
	if why != "" {
		tell(why)
	}
}

func tick() {
	ticks++
	if noteFor > 0 {
		noteFor--
	}
	if rod < 0 {
		if looked%100 == 0 {
			find()
		}
		looked++
		return
	}
	if reelAt >= 0 && ticks >= reelAt {
		reelAt = -1
		if ok, _ := holding(); !ok {
			stop("")
			return
		}
		if w, _ := client.Window(); w != "" {
			stop("")
			return
		}
		client.Press(client.GestureUse) // relever la ligne
		castAt = ticks + later(client.Setting("relancer")*1000)
	}
	if castAt >= 0 && ticks >= castAt {
		castAt = -1
		// Un écran ouvert (l'inventaire, le chat) : on attend qu'il se ferme.
		if w, _ := client.Window(); w != "" {
			castAt = ticks + 10
			return
		}
		ok, sturdy := holding()
		switch {
		case ok && sturdy:
			client.Press(client.GestureUse) // relancer
		case ok || (client.Selected() == rodSlot && emptySlot(rodSlot)):
			// La canne est usée, ou vient de casser : une autre, si l'on veut.
			if !client.Flag("changer") {
				stop("Pêche arrêtée : la canne est usée ou cassée.")
				return
			}
			if i := otherRod(); i >= 0 {
				client.Select(i)
				rodSlot = i
				castAt = ticks + 6
				tell("Une autre canne.")
			} else {
				stop("Pêche arrêtée : plus d'autre canne dans la barre rapide.")
			}
		default:
			stop("") // le joueur tient autre chose : on s'arrête
		}
	}
}

func emptySlot(i int) bool {
	if i < 0 || i > 8 {
		return false
	}
	it, ok := client.Slot(i)
	return !ok || it.Count == 0
}

func say(x, y float64, t string, c client.Color) {
	client.TextSize(x+0.75, y+0.75, 0.75, t, client.Black.Alpha(0.7*c.A))
	client.TextSize(x, y, 0.75, t, c)
}

func hud() {
	if !client.Flag("indicateur") {
		return
	}
	ok, _ := holding()
	if !ok && noteFor == 0 {
		return
	}
	w, h := client.Screen()
	t, c := "Pêche automatique", golden
	switch {
	case !client.CanAct():
		t, c = "Pêche automatique : refusée par ce serveur", bad
	case noteFor > 0:
		t, c = note, dim.Alpha(math.Min(1, float64(noteFor)/15))
	case bites > 0:
		t += " - " + strconv.Itoa(bites) + " touche"
		if bites > 1 {
			t += "s"
		}
	}
	tw := client.TextWidth(t) * 0.75
	say(math.Floor((w-tw)/2), math.Floor(h/2)+14, t, c)
}

func init() {
	client.Start(func() {
		client.OnBite(func() {
			if !client.CanAct() {
				return
			}
			if ok, _ := holding(); !ok {
				return
			}
			bites++
			rodSlot = client.Selected()
			castAt = -1
			reelAt = ticks + later(client.Setting("reaction"))
		})
		client.OnTick(tick)
		client.OnHUD(hud)
	})
}
