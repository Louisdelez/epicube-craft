// Plans en imprimante : pose toute seule les blocs qui manquent au plan posé par l'extension Plans, ceux qui sont à
// portée de main, les plus proches d'abord, en prenant dans la barre rapide la case qui tient le bon bloc
// (Litematica Printer). C'est une triche : un serveur peut la refuser.
//
// Elle lit le plan posé dans la mémoire de Plans (« ancre » : le fichier, le coin et la rotation) et le fichier du
// plan dans son dossier. Elle ne pose que des blocs, sans leur variante (l'orientation d'un escalier, d'une
// bûche) ; elle ne casse jamais un bloc faux. Le serveur juge chaque pose : un bloc qui n'est pas venu est réessayé
// un peu plus tard.
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"
	"time"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	maxSide   = 512
	maxBlocks = 250000
	budget    = 3 * time.Millisecond // le calcul d'un tick
	eye       = 1.62                 // la hauteur des yeux au-dessus des pieds
	retry     = 30                   // ticks avant de réessayer une case (1,5 s)
)

var (
	golden = client.RGBA(1, 0.82, 0.3, 1)
	dim    = client.RGBA(0.75, 0.75, 0.8, 1)
	good   = client.RGBA(0.45, 0.95, 0.5, 1)
	bad    = client.RGBA(1, 0.45, 0.4, 1)
)

// ------------------------------------------------------------------------------------------------ le plan

type plan struct {
	file       string
	sx, sy, sz int
	cells      map[int32]uint16 // la place depuis le coin (x | y<<9 | z<<18) : le mot du bloc
	words      []string
}

func pack(x, y, z int) int32 { return int32(x | y<<9 | z<<18) }

var (
	cur        *plan
	anchor     string // la dernière ancre lue
	placed     bool
	ax, ay, az int
	rot        int
	loading    *loader
	problem    string // pourquoi l'imprimante ne peut rien faire
)

// loader lit un fichier de plan quelques milliers de lignes à la fois.
type loader struct {
	text string
	pos  int
	line int
	p    *plan
	idx  map[string]uint16
}

func (l *loader) step(start time.Time) bool {
	p := l.p
	for k := 0; l.pos < len(l.text); k++ {
		if k%256 == 255 && time.Since(start) > budget {
			return true
		}
		end := strings.IndexByte(l.text[l.pos:], '\n')
		var s string
		if end < 0 {
			s, l.pos = l.text[l.pos:], len(l.text)
		} else {
			s, l.pos = l.text[l.pos:l.pos+end], l.pos+end+1
		}
		l.line++
		s = strings.TrimSpace(s)
		if s == "" || s[0] == '#' {
			continue
		}
		f := strings.Fields(s)
		switch {
		case f[0] == "plan-epicube":
		case f[0] == "taille" && len(f) == 4:
			a, e1 := strconv.Atoi(f[1])
			b, e2 := strconv.Atoi(f[2])
			c, e3 := strconv.Atoi(f[3])
			if e1 != nil || e2 != nil || e3 != nil || a < 1 || b < 1 || c < 1 || a > maxSide || b > maxSide || c > maxSide {
				return l.fail("taille illisible")
			}
			p.sx, p.sy, p.sz = max(p.sx, a), max(p.sy, b), max(p.sz, c)
		case len(f) == 4 || len(f) == 5:
			x, e1 := strconv.Atoi(f[0])
			y, e2 := strconv.Atoi(f[1])
			z, e3 := strconv.Atoi(f[2])
			if e1 != nil || e2 != nil || e3 != nil || x < 0 || y < 0 || z < 0 || x >= maxSide || y >= maxSide || z >= maxSide {
				return l.fail("ligne " + strconv.Itoa(l.line) + " illisible")
			}
			if f[3] == "air" {
				continue
			}
			if len(p.cells) >= maxBlocks {
				return l.fail("plus de " + strconv.Itoa(maxBlocks) + " blocs")
			}
			w, ok := l.idx[f[3]]
			if !ok {
				w = uint16(len(p.words))
				l.idx[f[3]] = w
				p.words = append(p.words, f[3])
			}
			p.cells[pack(x, y, z)] = w
			p.sx, p.sy, p.sz = max(p.sx, x+1), max(p.sy, y+1), max(p.sz, z+1)
		default:
			return l.fail("ligne " + strconv.Itoa(l.line) + " illisible")
		}
	}
	if len(p.cells) == 0 {
		return l.fail("aucun bloc")
	}
	cur, loading = p, nil
	return false
}

func (l *loader) fail(why string) bool {
	problem = l.p.file + " : " + why
	loading, cur = nil, nil
	return false
}

// readAnchor relit le plan posé par Plans ; force : relire aussi le fichier.
func readAnchor(force bool) {
	v, ok := client.LoadOf("plans", "ancre")
	if !ok {
		placed, anchor = false, ""
		problem = "aucun plan posé (extension Plans)"
		return
	}
	if v == anchor && !force {
		return
	}
	anchor = v
	// Le nom du fichier, puis le coin et la rotation (le nom d'un fichier déposé à la main peut avoir des espaces).
	f := strings.Fields(v)
	if len(f) < 5 {
		placed = false
		return
	}
	file := strings.Join(f[:len(f)-4], " ")
	n := make([]int, 4)
	for i := range n {
		k, err := strconv.Atoi(f[len(f)-4+i])
		if err != nil {
			placed = false
			return
		}
		n[i] = k
	}
	ax, ay, az, rot = n[0], n[1], n[2], ((n[3]%4)+4)%4
	placed, problem = true, ""
	if cur == nil || cur.file != file || force {
		text, ok := client.ReadFileOf("plans", file)
		if !ok {
			problem = "fichier introuvable : " + file
			cur = nil
			return
		}
		loading = &loader{text: text, p: &plan{file: file, cells: map[int32]uint16{}}, idx: map[string]uint16{}}
	}
}

// local : la place dans le plan d'une case du monde (la rotation de Plans, à l'envers) ; ok faux hors du plan.
func local(x, y, z int) (int32, bool) {
	dx, dy, dz := x-ax, y-ay, z-az
	sx, sz := cur.sx, cur.sz
	var lx, lz int
	switch rot {
	case 1:
		lx, lz = dz, sz-1-dx
	case 2:
		lx, lz = sx-1-dx, sz-1-dz
	case 3:
		lx, lz = sx-1-dz, dx
	default:
		lx, lz = dx, dz
	}
	if lx < 0 || dy < 0 || lz < 0 || lx >= cur.sx || dy >= cur.sy || lz >= cur.sz {
		return 0, false
	}
	return pack(lx, dy, lz), true
}

// ------------------------------------------------------------------------------------------------ poser

// empty : on peut y poser (l'air, l'eau, la lave).
func empty(w string) bool { return w == "air" || w == "" || w == "eau" || w == "lave" }

// Les blocs dont on se sert d'un clic droit : on ne pose pas contre eux (on les ouvrirait). Un mot de la liste
// commence le mot du bloc ou l'une de ses parties (« porte_sugi », « tansu_akagane », « coffre_tansu »). La liste
// n'est pas complète : le réglage « accroupi » pose contre tous.
var useful = []string{"coffre", "tansu", "taru", "jubako", "porte", "trappe", "kido", "levier", "sceau", "fourneau",
	"kamado", "etabli", "enclume", "meule", "alambic", "metier", "distributeur", "lanceur", "tremie", "cadran",
	"irori", "tatara", "ishikiri", "kajiba", "shodana", "kendai", "bonsho", "hachi", "haniwa", "kagami", "hinagata",
	"kumiki", "daiza", "autel", "toro", "futon", "goza", "kanban", "ema", "tana", "taiko", "relais", "balance", "fil",
	"bougie", "ezudai", "shinbitsu", "hoko", "akari", "kensa", "chikuonki", "rail"}

func usable(w string) bool {
	for _, u := range useful {
		if strings.HasPrefix(w, u) || strings.Contains(w, "_"+u) {
			return true
		}
	}
	return false
}

// Les faces, dans l'ordre où l'on préfère poser : sur le dessus du bloc du dessous, puis contre les côtés, puis
// sous celui du dessus. dir : où se trouve la case posée par rapport au bloc cliqué.
var faces = []struct {
	name string
	dir  [3]int
}{
	{"haut", [3]int{0, 1, 0}}, {"est", [3]int{1, 0, 0}}, {"ouest", [3]int{-1, 0, 0}},
	{"sud", [3]int{0, 0, 1}}, {"nord", [3]int{0, 0, -1}}, {"bas", [3]int{0, -1, 0}},
}

var (
	on         bool
	credit     float64
	tried      = map[int64]int{}
	ticks      int
	catalog    map[string]int // le mot d'un objet : son numéro
	nearby     int            // blocs qui manquent à portée
	lacking    string         // un bloc qui manque à portée, que la barre rapide n'a pas
	sneakUntil int            // s'accroupir jusqu'à ce tick
	idle       int            // ticks à attendre avant de chercher de nouveau
	sawKey     bool
)

func key(x, y, z int) int64 { return int64(x+1<<24)<<36 | int64(y+1024)<<24 | int64(z+1<<23) }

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

// inPlayer : la case touche-t-elle le joueur (ou un autre joueur) ?
func inPlayer(x, y, z int, px, py, pz float64) bool {
	fx, fy, fz := float64(x), float64(y), float64(z)
	return fx < px+0.3 && fx+1 > px-0.3 && fy < py+1.8 && fy+1 > py && fz < pz+0.3 && fz+1 > pz-0.3
}

type cand struct {
	x, y, z int
	word    string
	d       float64
}

// step pose le bloc qui manque le plus près, s'il y en a un qu'on peut poser.
func step(start time.Time) {
	nearby, lacking = 0, ""
	if cur == nil || !placed {
		return
	}
	px, py, pz := client.PlayerPos()
	ex, ey, ez := px, py+eye, pz
	r := client.Setting("portee")
	others := []client.Entity{}
	for _, e := range client.Entities(r + 3) {
		if e.Kind == "joueur" {
			others = append(others, e)
		}
	}
	// Ce que tient la barre rapide.
	var bar [9]int
	for i := range bar {
		bar[i] = -1
		if it, ok := client.Slot(i); ok && it.Count > 0 {
			bar[i] = it.ID
		}
	}
	sel := client.Selected()
	var list []cand
	ri := int(math.Ceil(r))
	for dy := -ri; dy <= ri; dy++ {
		for dz := -ri; dz <= ri; dz++ {
			for dx := -ri; dx <= ri; dx++ {
				x, y, z := int(math.Floor(ex))+dx, int(math.Floor(ey))+dy, int(math.Floor(ez))+dz
				cx, cy, cz := float64(x)+0.5-ex, float64(y)+0.5-ey, float64(z)+0.5-ez
				d := math.Sqrt(cx*cx + cy*cy + cz*cz)
				if d > r {
					continue
				}
				l, ok := local(x, y, z)
				if !ok {
					continue
				}
				w, ok := cur.cells[l]
				if !ok {
					continue
				}
				list = append(list, cand{x, y, z, cur.words[w], d})
			}
		}
	}
	sort.Slice(list, func(a, b int) bool { return list[a].d < list[b].d })
	sneak := client.Flag("accroupi")
	done := false
	for k, c := range list {
		if k%16 == 15 && time.Since(start) > budget {
			break
		}
		if empty(c.word) {
			continue // le plan veut de l'eau ou de la lave : pas un bloc à poser
		}
		b, ok := client.Block(float64(c.x), float64(c.y), float64(c.z))
		if !ok || !empty(b.Word) {
			continue // pas chargé, déjà juste, ou faux (on ne casse rien)
		}
		nearby++
		if done {
			continue
		}
		if t, ok := tried[key(c.x, c.y, c.z)]; ok && ticks-t < retry {
			continue
		}
		if inPlayer(c.x, c.y, c.z, px, py, pz) {
			continue
		}
		blocked := false
		for _, o := range others {
			if inPlayer(c.x, c.y, c.z, o.X, o.Y, o.Z) {
				blocked = true
				break
			}
		}
		if blocked {
			continue
		}
		id, ok := itemID(c.word)
		if !ok {
			continue
		}
		slot := -1
		if sel >= 0 && sel < 9 && bar[sel] == id {
			slot = sel
		} else {
			for i, v := range bar {
				if v == id {
					slot = i
					break
				}
			}
		}
		if slot < 0 {
			if lacking == "" {
				lacking = c.word
			}
			continue
		}
		// Un bloc voisin contre lequel poser.
		for _, f := range faces {
			nx, ny, nz := c.x-f.dir[0], c.y-f.dir[1], c.z-f.dir[2]
			nb, ok := client.Block(float64(nx), float64(ny), float64(nz))
			if !ok || empty(nb.Word) || (!sneak && usable(nb.Word)) {
				continue
			}
			done = true
			if sneak {
				// Accroupi d'abord (voir OnHUD) : la pose attend que le jeu le soit.
				sneakUntil = ticks + 20
				if !client.State().Sneaking {
					break
				}
			}
			if slot != sel {
				client.Select(slot)
			}
			client.Put(float64(nx), float64(ny), float64(nz), f.name)
			tried[key(c.x, c.y, c.z)] = ticks
			credit--
			break
		}
	}
	if !done {
		idle = 5 // rien à poser : on regarde moins souvent
	}
}

// ------------------------------------------------------------------------------------------------ le HUD

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

func drawStatus() {
	if !on || !client.Flag("indicateur") {
		return
	}
	y := math.Max(4, client.Taken().TopLeft+4)
	x := 4.0
	say(x, y, "Imprimante : en marche", golden)
	y += 10
	var t string
	c := dim
	switch {
	case !client.CanAct():
		t, c = "ce serveur refuse les extensions qui agissent", bad
	case loading != nil:
		t = "lecture du plan..."
	case problem != "":
		t, c = problem, bad
	case cur == nil:
		t = "aucun plan"
	case nearby == 0:
		t, c = "rien à poser à portée", good
	default:
		t = strconv.Itoa(nearby) + " à poser à portée"
		if lacking != "" {
			t += " ; pas dans la barre : " + lacking
		}
	}
	client.TextSize(x, y, 0.75, t, c)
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
		client.OnKey(func(string) { sawKey = true })
		client.OnAction(func(k string) {
			if k != "imprimer" || !actionAllowed() {
				return
			}
			on = !on
			credit = 0
			if on {
				readAnchor(true)
				client.Chat("§6Imprimante en marche.")
			} else {
				client.Chat("§7Imprimante arrêtée.")
			}
		})
		client.OnTick(func() {
			ticks++
			start := time.Now()
			if loading != nil {
				if !loading.step(start) {
					credit = 0
				}
				return
			}
			if !on {
				return
			}
			if ticks%20 == 0 {
				readAnchor(false)
				for k, t := range tried {
					if ticks-t > retry*4 {
						delete(tried, k)
					}
				}
			}
			if !client.CanAct() {
				return
			}
			if w, _ := client.Window(); w != "" {
				return
			}
			if m := client.GameMode(); m == 2 || m == 3 {
				return
			}
			credit = math.Min(1, credit+client.Setting("vitesse")/20)
			if idle > 0 {
				idle--
				return
			}
			if credit >= 1 && client.Pending() < 4 {
				step(start)
			}
		})
		client.OnHUD(func() {
			defer func() { sawKey = false }()
			// Accroupi pendant qu'on pose : le clic droit pose contre un coffre ou une porte au lieu de l'ouvrir.
			if on && client.Flag("accroupi") && ticks < sneakUntil {
				client.Hold(client.GestureSneak)
			}
			drawStatus()
		})
	})
}
