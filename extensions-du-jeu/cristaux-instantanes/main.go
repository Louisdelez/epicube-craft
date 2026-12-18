// Cristaux et toro instantanés : un cristal reiseki frappé disparaît tout de suite chez soi, sans attendre que le
// serveur le dise (Marlow's Crystal Optimizer) ; une touche pose un toro de rappel contre le bloc visé, le charge
// d'un bloc de braise et le fait exploser (Hero's Anchor Optimizer). C'est une triche : un serveur peut la refuser.
//
// Le cristal n'est caché que le temps de la réponse du serveur : s'il n'a pas éclaté (trop loin, protégé), il
// revient. Le toro se fait pas à pas, et chaque pas attend que le serveur ait posé, puis chargé le toro : si l'un
// d'eux ne vient pas, la touche s'arrête là. Dans le Yomi, le toro garde le point de réapparition au lieu
// d'exploser : la touche le pose et le charge seulement.
package main

import (
	"math"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	crystal = "reiseki"        // le mot du cristal (l'EndCrystal)
	anchorW = "toro_de_rappel" // le toro de rappel (le respawn anchor), bloc et objet
	emberW  = "bloc_de_braise" // ce qui le charge
	wait    = 30               // ticks qu'on attend le serveur à chaque pas (1,5 s)
)

var (
	golden = client.RGBA(1, 0.82, 0.3, 1)
	dim    = client.RGBA(0.75, 0.75, 0.8, 1)
	bad    = client.RGBA(1, 0.45, 0.4, 1)
)

var (
	catalog map[string]int
	ticks   int
	sawKey  bool
	note    string
	noteCol client.Color
	noteFor int

	// Le toro en cours : où, à quel pas, depuis quand, et la case tenue avant (rendue à la fin).
	phase      int // 0 rien, 1 posé (on attend le serveur), 2 chargé (on attend), 3 exploser
	ax, ay, az int
	face       string
	since      int
	orig       int
)

func itemID(word string) (int, bool) {
	if catalog == nil {
		catalog = map[string]int{}
		for _, it := range client.Items(-1) {
			if _, ok := catalog[it.Word]; !ok {
				catalog[it.Word] = it.ID
			}
		}
	}
	id, ok := catalog[word]
	return id, ok
}

// slotOf : la case de la barre rapide qui tient cet objet ; -1 sinon.
func slotOf(word string) int {
	id, ok := itemID(word)
	if !ok {
		return -1
	}
	sel := client.Selected()
	if it, ok := client.Slot(sel); ok && it.ID == id && it.Count > 0 {
		return sel
	}
	for i := 0; i < 9; i++ {
		if it, ok := client.Slot(i); ok && it.ID == id && it.Count > 0 {
			return i
		}
	}
	return -1
}

// handSlot : une case qui ne tient ni braise ni toro, pour faire exploser (la case de départ d'abord).
func handSlot() int {
	ember, _ := itemID(emberW)
	anchor, _ := itemID(anchorW)
	ok := func(i int) bool {
		it, has := client.Slot(i)
		return !has || it.Count == 0 || (it.ID != ember && it.ID != anchor)
	}
	if orig >= 0 && orig < 9 && ok(orig) {
		return orig
	}
	for i := 0; i < 9; i++ {
		if ok(i) {
			return i
		}
	}
	return -1
}

func tell(t string, c client.Color) {
	note, noteCol, noteFor = t, c, 50
}

func finish(t string, c client.Color) {
	if t != "" {
		tell(t, c)
	}
	if phase != 0 && orig >= 0 && orig < 9 && client.Selected() != orig {
		client.Select(orig)
	}
	phase = 0
}

// faceDir : où se trouve la case posée par rapport au bloc cliqué.
func faceDir(f string) (int, int, int) {
	switch f {
	case "est":
		return 1, 0, 0
	case "ouest":
		return -1, 0, 0
	case "haut":
		return 0, 1, 0
	case "bas":
		return 0, -1, 0
	case "sud":
		return 0, 0, 1
	case "nord":
		return 0, 0, -1
	}
	return 0, 1, 0
}

func charge() int {
	b, ok := client.Block(float64(ax), float64(ay), float64(az))
	if !ok || b.Word != anchorW {
		return -1
	}
	return b.Meta & 7
}

// start : la touche du toro. Le bloc visé est un toro : on le charge ; sinon on en pose un contre lui.
func start() {
	if phase != 0 {
		return
	}
	if !client.CanAct() {
		tell("Refusé par ce serveur.", bad)
		return
	}
	if client.State().Sneaking {
		// Accroupi, le clic droit poserait la braise au lieu de charger le toro.
		tell("Pas accroupi : le toro ne se chargerait pas.", bad)
		return
	}
	t, ok := client.Target()
	if !ok || t.Kind != "bloc" {
		tell("Visez un bloc.", bad)
		return
	}
	orig = client.Selected()
	since = ticks
	if t.Word == anchorW {
		ax, ay, az, face = int(math.Floor(t.X)), int(math.Floor(t.Y)), int(math.Floor(t.Z)), t.Face
		phase = 1
		return
	}
	s := slotOf(anchorW)
	if s < 0 {
		tell("Pas de toro de rappel dans la barre rapide.", bad)
		return
	}
	dx, dy, dz := faceDir(t.Face)
	ax, ay, az = int(math.Floor(t.X))+dx, int(math.Floor(t.Y))+dy, int(math.Floor(t.Z))+dz
	face = t.Face
	if s != orig {
		client.Select(s)
	}
	client.Put(t.X, t.Y, t.Z, t.Face)
	phase = 1
}

// step mène le toro pas à pas, en attendant chaque fois ce que dit le serveur.
func step() {
	if phase == 0 || client.Pending() > 0 {
		return
	}
	if w, _ := client.Window(); w != "" {
		finish("Arrêté : un écran s'est ouvert.", bad)
		return
	}
	c := charge()
	switch phase {
	case 1: // le toro est-il là ? le charger
		if c < 0 {
			if ticks-since > wait {
				finish("Le toro n'a pas été posé.", bad)
			}
			return
		}
		if c > 0 {
			phase, since = 3, ticks
			return
		}
		s := slotOf(emberW)
		if s < 0 {
			finish("Pas de bloc de braise dans la barre rapide.", bad)
			return
		}
		if s != client.Selected() {
			client.Select(s)
		}
		client.Put(float64(ax), float64(ay), float64(az), "haut")
		phase, since = 2, ticks
	case 2: // la charge est-elle venue ?
		if c > 0 {
			phase, since = 3, ticks
			return
		}
		if c < 0 || ticks-since > wait {
			finish("Le toro n'a pas été chargé.", bad)
		}
	case 3: // le faire exploser, hors du Yomi
		if c < 0 {
			finish("", dim) // il n'est plus là
			return
		}
		if client.Dimension() == 1 {
			finish("Dans le Yomi, le toro garde la réapparition.", dim)
			return
		}
		if !client.Flag("exploser") {
			finish("Toro chargé.", golden)
			return
		}
		if client.State().Sneaking {
			finish("Pas accroupi : le toro n'exploserait pas.", bad)
			return
		}
		s := handSlot()
		if s < 0 {
			finish("Aucune case libre de braise pour le faire exploser.", bad)
			return
		}
		if s != client.Selected() {
			client.Select(s)
		}
		client.Put(float64(ax), float64(ay), float64(az), "haut")
		phase, since = 4, ticks
	case 4: // l'explosion est-elle venue ?
		if c < 0 {
			finish("", dim)
		} else if ticks-since > wait {
			finish("Le toro n'a pas explosé.", bad)
		}
	}
}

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
		// Un cristal frappé : caché et rougi tout de suite ; le serveur dira s'il a éclaté.
		client.OnHit(func(t client.Aim) {
			if !client.Flag("cristaux") || !strings.EqualFold(t.Word, crystal) || !client.CanAct() {
				return
			}
			client.HideEntity(t.ID, client.Setting("cacher"))
			client.LocalHit(t.ID)
		})
		client.OnKey(func(string) { sawKey = true })
		client.OnAction(func(k string) {
			if k == "toro" && actionAllowed() {
				start()
			}
		})
		client.OnTick(func() {
			ticks++
			if noteFor > 0 {
				noteFor--
			}
			step()
		})
		client.OnHUD(func() {
			defer func() { sawKey = false }()
			if noteFor <= 0 {
				return
			}
			w, h := client.Screen()
			c := noteCol.Alpha(math.Min(1, float64(noteFor)/15))
			tw := client.TextWidth(note) * 0.75
			x, y := math.Floor((w-tw)/2), math.Floor(h/2)+14
			client.TextSize(x+0.75, y+0.75, 0.75, note, client.Black.Alpha(0.7*c.A))
			client.TextSize(x, y, 0.75, note, c)
		})
	})
}
