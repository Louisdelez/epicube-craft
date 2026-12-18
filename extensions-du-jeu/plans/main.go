// Plans de construction : une construction enregistrée en plan, puis replacée ailleurs en blocs fantômes ; ce qui
// manque se dessine en transparence, ce qui est faux en rouge, et la fenêtre dit les matériaux qui manquent
// (Litematica).
//
// Un plan est un fichier texte du dossier de l'extension (extensions-donnees/plans/fichiers), à partager :
//
//	plan-epicube 1
//	taille 5 4 7
//	0 0 0 pierre
//	1 0 0 planches_de_hinoki
//	2 1 0 escalier_de_pierre 3
//
// La deuxième ligne donne la taille (x, y, z) ; chaque ligne suivante un bloc qui n'est pas de l'air : sa place
// depuis le coin nord-ouest du bas (dx, dy, dz), son mot, et sa variante quand elle n'est pas 0. Les lignes qui
// commencent par « # » sont des commentaires.
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	pw, ph    = 404.0, 262.0
	row       = 12.0
	maxVolume = 1000000 // blocs lus au plus pour enregistrer une sélection
	maxBlocks = 250000  // blocs d'un plan au plus
	maxSide   = 512
	budget    = 3 * time.Millisecond // le calcul d'un tick
	maxWrong  = 400                  // blocs faux dessinés au plus
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
	good   = client.RGBA(0.45, 0.95, 0.5, 1)
	bad    = client.RGBA(1, 0.4, 0.35, 1)
	cyan   = client.RGBA(0.35, 0.85, 1, 1)
)

// ------------------------------------------------------------------------------------------------ le plan

// Plan est un plan chargé : sa taille et ses blocs (sans l'air).
type Plan struct {
	file       string
	sx, sy, sz int
	dx, dy, dz []int16
	word       []uint16 // la place du mot dans words
	words      []string
	need       []int // blocs de chaque mot
}

func (p *Plan) intern(w string, idx map[string]uint16) uint16 {
	if i, ok := idx[w]; ok {
		return i
	}
	i := uint16(len(p.words))
	idx[w] = i
	p.words = append(p.words, w)
	p.need = append(p.need, 0)
	return i
}

var (
	plan *Plan

	placed     bool
	ax, ay, az int
	rot        int // quarts de tour dans le sens des aiguilles d'une montre, vu du ciel
	wx, wy, wz []int32
	status     []uint8 // 0 pas encore vu, 1 juste, 2 manquant, 3 faux
	rr         int     // le prochain bloc à revoir, à tour de rôle
	near       []int32 // les blocs pas justes les plus proches du joueur : revus d'abord, et dessinés
	nearRR     int
	dist       []uint16
	have       []int  // blocs justes de chaque mot
	ghostOK    []int8 // le jeu sait-il dessiner ce mot en fantôme : 0 pas encore essayé, 1 oui, -1 non
	nMissing   int
	nWrong     int
	nRight     int
	ticks      int
	dirty      bool
)

// La taille du plan une fois tourné.
func size() (int, int, int) {
	if rot%2 == 1 {
		return plan.sz, plan.sy, plan.sx
	}
	return plan.sx, plan.sy, plan.sz
}

// place calcule où tombe chaque bloc du plan dans le monde, et remet les comparaisons à zéro.
func place() {
	n := len(plan.dx)
	wx, wy, wz = resize(wx, n), resize(wy, n), resize(wz, n)
	status = make([]uint8, n)
	sx, sz := plan.sx, plan.sz
	for i := 0; i < n; i++ {
		x, z := int(plan.dx[i]), int(plan.dz[i])
		switch rot {
		case 1:
			x, z = sz-1-z, x
		case 2:
			x, z = sx-1-x, sz-1-z
		case 3:
			x, z = z, sx-1-x
		}
		wx[i], wy[i], wz[i] = int32(ax+x), int32(ay+int(plan.dy[i])), int32(az+z)
	}
	have = make([]int, len(plan.words))
	if len(ghostOK) != len(plan.words) {
		ghostOK = make([]int8, len(plan.words))
	}
	placed, rr, nearRR, dirty = true, 0, 0, true
	nMissing, nWrong, nRight = 0, 0, 0
	saveAnchor()
}

func resize(s []int32, n int) []int32 {
	if cap(s) >= n {
		return s[:n]
	}
	return make([]int32, n)
}

func saveAnchor() {
	if !placed || plan == nil {
		client.Forget("ancre")
		return
	}
	client.Store("ancre", plan.file+" "+strconv.Itoa(ax)+" "+strconv.Itoa(ay)+" "+strconv.Itoa(az)+" "+strconv.Itoa(rot))
}

// Les mots que rend Block pour l'air, l'eau et la lave.
const airWord = "air"

// isAir : un bloc qu'un plan ne garde pas.
func isAir(w string) bool { return w == airWord || w == "" }

// empty : ce qui ne compte pas comme un bloc posé ; on peut y construire.
func empty(w string) bool { return isAir(w) || w == "eau" || w == "lave" }

// judge compare un bloc du plan à celui du monde.
func judge(i int) uint8 {
	b, ok := client.Block(float64(wx[i]), float64(wy[i]), float64(wz[i]))
	if !ok {
		return 0
	}
	if b.Word == plan.words[plan.word[i]] {
		return 1
	}
	if empty(b.Word) {
		return 2
	}
	return 3
}

// compare revoit des blocs pendant le temps d'un tick : ceux tout près d'abord, puis tous, à tour de rôle.
func compare(start time.Time) {
	n := len(status)
	if n == 0 {
		return
	}
	half := budget / 2
	for k := 0; k < len(near) && k < 1500; k++ {
		if k%32 == 31 && time.Since(start) > half {
			break
		}
		nearRR = (nearRR + 1) % len(near)
		i := near[nearRR]
		status[i] = judge(int(i))
	}
	for k := 0; k < n && k < 4000; k++ {
		if k%32 == 31 && time.Since(start) > budget {
			break
		}
		rr = (rr + 1) % n
		status[rr] = judge(rr)
	}
}

// rebuild retient les blocs pas justes les plus proches du joueur, et refait les comptes.
func rebuild() {
	n := len(status)
	px, py, pz := client.PlayerPos()
	limit := int(client.Setting("fantomes")) + maxWrong
	if cap(dist) < n {
		dist = make([]uint16, n)
	}
	dist = dist[:n]
	var counts [513]int
	for k := range have {
		have[k] = 0
	}
	nMissing, nWrong, nRight = 0, 0, 0
	for i := 0; i < n; i++ {
		switch status[i] {
		case 1:
			have[plan.word[i]]++
			nRight++
			dist[i] = 0xffff
			continue
		case 2:
			nMissing++
		case 3:
			nWrong++
		}
		ddx, ddy, ddz := float64(wx[i])+0.5-px, float64(wy[i])+0.5-py, float64(wz[i])+0.5-pz
		d := int(math.Sqrt(ddx*ddx + ddy*ddy + ddz*ddz))
		if d > 512 {
			d = 512
		}
		dist[i] = uint16(d)
		counts[d]++
	}
	// La distance en deçà de laquelle on garde tout.
	thr, sum := 513, 0
	for d := 0; d <= 512; d++ {
		if sum+counts[d] > limit {
			thr = d
			break
		}
		sum += counts[d]
	}
	near = near[:0]
	extra := limit - sum
	for i := 0; i < n; i++ {
		d := int(dist[i])
		if d == 0xffff {
			continue
		}
		if d < thr {
			near = append(near, int32(i))
		} else if d == thr && extra > 0 {
			near = append(near, int32(i))
			extra--
		}
	}
	// Les plus proches d'abord : quand il faut couper, ce sont les plus loin qui manquent.
	sort.Slice(near, func(a, b int) bool { return dist[near[a]] < dist[near[b]] })
	if nearRR >= len(near) {
		nearRR = 0
	}
}

// ------------------------------------------------------------------------------------------------ lire un plan

// loader lit un fichier de plan quelques milliers de lignes à la fois.
type loader struct {
	text  string
	pos   int
	p     *Plan
	idx   map[string]uint16
	line  int
	then  func()
	sized bool
}

var loading *loader

func startLoad(file string, then func()) {
	text, ok := client.ReadFile(file)
	if !ok {
		say("Fichier introuvable : "+file, bad)
		return
	}
	loading = &loader{text: text, p: &Plan{file: file}, idx: map[string]uint16{}, then: then}
	say("Lecture de "+file+"...", dim)
}

// step lit des lignes pendant le temps d'un tick ; rend faux quand c'est fini.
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
			continue
		case f[0] == "taille" && len(f) == 4:
			a, e1 := strconv.Atoi(f[1])
			b, e2 := strconv.Atoi(f[2])
			c, e3 := strconv.Atoi(f[3])
			if e1 != nil || e2 != nil || e3 != nil || a < 1 || b < 1 || c < 1 || a > maxSide || b > maxSide || c > maxSide {
				return l.fail("taille illisible")
			}
			p.sx, p.sy, p.sz, l.sized = a, b, c, true
		case len(f) == 4 || len(f) == 5:
			x, e1 := strconv.Atoi(f[0])
			y, e2 := strconv.Atoi(f[1])
			z, e3 := strconv.Atoi(f[2])
			if e1 != nil || e2 != nil || e3 != nil || x < 0 || y < 0 || z < 0 || x >= maxSide || y >= maxSide || z >= maxSide {
				return l.fail("ligne " + strconv.Itoa(l.line) + " illisible")
			}
			if isAir(f[3]) {
				continue
			}
			if len(p.dx) >= maxBlocks {
				return l.fail("plus de " + strconv.Itoa(maxBlocks) + " blocs")
			}
			w := p.intern(f[3], l.idx)
			p.dx, p.dy, p.dz = append(p.dx, int16(x)), append(p.dy, int16(y)), append(p.dz, int16(z))
			p.word = append(p.word, w)
			p.need[w]++
			p.sx, p.sy, p.sz = max(p.sx, x+1), max(p.sy, y+1), max(p.sz, z+1)
		default:
			return l.fail("ligne " + strconv.Itoa(l.line) + " illisible")
		}
	}
	if len(p.dx) == 0 {
		return l.fail("aucun bloc")
	}
	plan, placed = p, false
	near, status, ghostOK = near[:0], nil, nil
	loading = nil
	say("Plan chargé : "+p.file+" ("+count(len(p.dx))+" blocs)", good)
	if l.then != nil {
		l.then()
	} else {
		saveAnchor() // un autre plan : celui qui était posé ne l'est plus
	}
	return false
}

func (l *loader) fail(why string) bool {
	say(l.p.file+" : "+why, bad)
	loading = nil
	return false
}

// ------------------------------------------------------------------------------------------------ enregistrer

// saver lit la sélection quelques milliers de blocs à la fois, puis écrit le plan.
type saver struct {
	file                   string
	x0, y0, z0, sx, sy, sz int
	i, total, n            int
	b                      strings.Builder
}

var saving *saver

func (s *saver) step(start time.Time) bool {
	for k := 0; s.i < s.total; k++ {
		if k%32 == 31 && time.Since(start) > budget {
			return true
		}
		x := s.i % s.sx
		z := (s.i / s.sx) % s.sz
		y := s.i / (s.sx * s.sz)
		s.i++
		b, ok := client.Block(float64(s.x0+x), float64(s.y0+y), float64(s.z0+z))
		if !ok {
			say("Une partie de la sélection n'est pas chargée : approchez-vous.", bad)
			saving = nil
			return false
		}
		if isAir(b.Word) {
			continue
		}
		if s.n++; s.n > maxBlocks {
			say("Trop de blocs (plus de "+count(maxBlocks)+").", bad)
			saving = nil
			return false
		}
		s.b.WriteString(strconv.Itoa(x))
		s.b.WriteByte(' ')
		s.b.WriteString(strconv.Itoa(y))
		s.b.WriteByte(' ')
		s.b.WriteString(strconv.Itoa(z))
		s.b.WriteByte(' ')
		s.b.WriteString(b.Word)
		if b.Meta != 0 {
			s.b.WriteByte(' ')
			s.b.WriteString(strconv.Itoa(b.Meta))
		}
		s.b.WriteByte('\n')
	}
	saving = nil
	if s.n == 0 {
		say("La sélection est vide : rien que de l'air.", bad)
		return false
	}
	head := "plan-epicube 1\ntaille " + strconv.Itoa(s.sx) + " " + strconv.Itoa(s.sy) + " " + strconv.Itoa(s.sz) + "\n"
	client.WriteFile(s.file, head+s.b.String())
	files = client.Files()
	say("Enregistré : "+s.file+" ("+count(s.n)+" blocs)", good)
	return false
}

// fileName fait un nom de fichier sage : minuscules, chiffres, « - », « _ », « . », et « .txt » au bout.
func fileName(s string) string {
	s = fold(strings.TrimSpace(s))
	var b strings.Builder
	for _, r := range s {
		switch {
		case r >= 'a' && r <= 'z', r >= '0' && r <= '9', r == '-', r == '_', r == '.':
			b.WriteRune(r)
		case r == ' ':
			b.WriteByte('-')
		}
	}
	out := strings.Trim(b.String(), ".")
	out = strings.TrimSuffix(out, ".txt")
	if out == "" {
		out = "plan"
	}
	return out + ".txt"
}

func startSave() {
	if !has1 || !has2 {
		say("Marquez d'abord les deux coins.", bad)
		return
	}
	x0, y0, z0 := min(c1[0], c2[0]), min(c1[1], c2[1]), min(c1[2], c2[2])
	sx, sy, sz := abs(c1[0]-c2[0])+1, abs(c1[1]-c2[1])+1, abs(c1[2]-c2[2])+1
	if sx > maxSide || sy > maxSide || sz > maxSide || sx*sy*sz > maxVolume {
		say("Sélection trop grande ("+count(maxVolume)+" blocs au plus).", bad)
		return
	}
	saving = &saver{file: fileName(name), x0: x0, y0: y0, z0: z0, sx: sx, sy: sy, sz: sz, total: sx * sy * sz}
	say("Enregistrement...", dim)
}

func abs(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

// ------------------------------------------------------------------------------------------------ fenêtre

var (
	open   bool
	tab    int // 0 sélection, 1 plans, 2 matériaux
	scroll int
	frames int
	hits   []hit
	name   = "maison"
	files  []string
	msg    string
	msgCol client.Color
	msgAt  int

	c1, c2     [3]int
	has1, has2 bool

	where   string // le monde où l'on joue
	catalog map[string]client.ItemName
)

type hit struct {
	x, y, w, h float64
	do         func()
}

func area(x, y, w, h float64, do func()) { hits = append(hits, hit{x, y, w, h, do}) }

func inside(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

func say(t string, c client.Color) { msg, msgCol, msgAt = t, c, frames }

func text(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
}

func right(x, y float64, t string, c client.Color) { text(x-client.TextWidth(t), y, t, c) }

func fold(s string) string {
	r := strings.NewReplacer("à", "a", "â", "a", "é", "e", "è", "e", "ê", "e", "ë", "e", "î", "i", "ï", "i", "ô", "o", "ō", "o", "ù", "u", "û", "u", "ū", "u", "ç", "c")
	return r.Replace(strings.ToLower(s))
}

// Un nombre lisible : 12 345.
func count(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + " " + s[i:]
	}
	return s
}

func button(x, y float64, label string, on bool, do func()) float64 {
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
	text(x+4, y+2, label, client.White)
	area(x, y, w, 12, do)
	return w
}

// cut raccourcit un texte à une largeur.
func cut(s string, w float64) string {
	if client.TextWidth(s) <= w {
		return s
	}
	r := []rune(s)
	for len(r) > 1 && client.TextWidth(string(r)+"...") > w {
		r = r[:len(r)-1]
	}
	return string(r) + "..."
}

func pos(c [3]int) string {
	return strconv.Itoa(c[0]) + " " + strconv.Itoa(c[1]) + " " + strconv.Itoa(c[2])
}

func feet() [3]int {
	x, y, z := client.PlayerPos()
	return [3]int{int(math.Floor(x)), int(math.Floor(y + 0.01)), int(math.Floor(z))}
}

func aimed() ([3]int, bool) {
	t, ok := client.Target()
	if !ok || t.Kind != "bloc" {
		say("Visez un bloc avant d'ouvrir la fenêtre.", bad)
		return [3]int{}, false
	}
	return [3]int{int(math.Floor(t.X)), int(math.Floor(t.Y)), int(math.Floor(t.Z))}, true
}

func saveCorners() {
	v := ""
	if has1 {
		v += "1 " + pos(c1) + " "
	}
	if has2 {
		v += "2 " + pos(c2)
	}
	if v == "" {
		client.Forget("coins")
	} else {
		client.Store("coins", strings.TrimSpace(v))
	}
}

func loadCorners() {
	has1, has2 = false, false
	v, ok := client.Load("coins")
	if !ok {
		return
	}
	f := strings.Fields(v)
	for i := 0; i+3 < len(f); i += 4 {
		var c [3]int
		okAll := true
		for k := 0; k < 3; k++ {
			n, err := strconv.Atoi(f[i+1+k])
			c[k], okAll = n, okAll && err == nil
		}
		if !okAll {
			continue
		}
		switch f[i] {
		case "1":
			c1, has1 = c, true
		case "2":
			c2, has2 = c, true
		}
	}
}

// arrive : on entre dans un monde ; on reprend sa sélection et le plan qui y était posé.
func arrive() {
	placed = false
	near = near[:0]
	loadCorners()
	v, ok := client.Load("ancre")
	if !ok {
		return
	}
	// Le nom du fichier, puis le coin et la rotation (le nom d'un fichier déposé à la main peut avoir des espaces).
	f := strings.Fields(v)
	if len(f) < 5 {
		return
	}
	file := strings.Join(f[:len(f)-4], " ")
	n := make([]int, 4)
	for i := range n {
		k, err := strconv.Atoi(f[len(f)-4+i])
		if err != nil {
			return
		}
		n[i] = k
	}
	set := func() {
		ax, ay, az, rot = n[0], n[1], n[2], ((n[3]%4)+4)%4
		place()
	}
	if plan != nil && plan.file == file {
		set()
		return
	}
	startLoad(file, set)
}

func items() map[string]client.ItemName {
	if catalog == nil {
		catalog = map[string]client.ItemName{}
		for _, it := range client.Items(-1) {
			if _, ok := catalog[it.Word]; !ok {
				catalog[it.Word] = it
			}
		}
	}
	return catalog
}

func move(x, y, z int) {
	if plan == nil || !placed {
		return
	}
	ax, ay, az = ax+x, ay+y, az+z
	place()
}

// La fenêtre, onglet par onglet.
func drawSelection(px, py float64) {
	y := py + 38
	corner := func(label string, c *[3]int, has *bool) {
		t := label + " : -"
		if *has {
			t = label + " : " + pos(*c)
		}
		text(px+10, y+2, t, client.White)
		x := px + 170
		x += button(x, y, "Bloc visé", false, func() {
			if p, ok := aimed(); ok {
				*c, *has = p, true
				saveCorners()
			}
		}) + 4
		button(x, y, "Mes pieds", false, func() {
			*c, *has = feet(), true
			saveCorners()
		})
		y += 16
	}
	corner("Coin 1", &c1, &has1)
	corner("Coin 2", &c2, &has2)
	if has1 && has2 {
		sx, sy, sz := abs(c1[0]-c2[0])+1, abs(c1[1]-c2[1])+1, abs(c1[2]-c2[2])+1
		text(px+10, y+2, "Taille : "+strconv.Itoa(sx)+" x "+strconv.Itoa(sy)+" x "+strconv.Itoa(sz)+" ("+count(sx*sy*sz)+" blocs)", dim)
	}
	y += 20
	text(px+10, y+2, "Nom du plan :", client.White)
	fx := px + 90
	client.Rect(fx, y, 150, 12, client.Black.Alpha(0.6))
	caret := ""
	if (frames/30)%2 == 0 {
		caret = "_"
	}
	text(fx+3, y+2, name+caret, client.White)
	right(fx+150, y+16, fileName(name), dim)
	button(fx+156, y, "Enregistrer", false, startSave)
	y += 32
	button(px+10, y, "Effacer la sélection", false, func() {
		has1, has2 = false, false
		saveCorners()
	})
	y += 24
	if saving != nil {
		k := float64(saving.i) / float64(max(1, saving.total))
		text(px+10, y, "Enregistrement... "+strconv.Itoa(int(k*100))+" %", golden)
		bar(px+10, y+12, pw-20, k)
		y += 24
	}
	text(px+10, y, "Bloc visé : le bloc que l'on regardait en ouvrant la fenêtre.", dim)
	text(px+10, y+11, "Mes pieds : la case où l'on se tient.", dim)
	text(px+10, y+22, "La sélection se dessine dans le monde ; elle est gardée par monde.", dim)
}

func bar(x, y, w, k float64) {
	k = math.Max(0, math.Min(1, k))
	client.Rect(x, y, w, 5, client.Black.Alpha(0.6))
	c := golden
	if k >= 1 {
		c = good
	}
	client.Rect(x, y, math.Floor(w*k), 5, c)
}

func drawPlans(px, py float64) {
	lx, ly, lw := px+6, py+36, 180.0
	rows := 14
	client.Rect(lx, ly-2, lw, float64(rows)*row+4, client.Black.Alpha(0.35))
	list := make([]string, 0, len(files))
	for _, f := range files {
		if strings.HasSuffix(f, ".txt") {
			list = append(list, f)
		}
	}
	sort.Strings(list)
	scroll = max(0, min(scroll, len(list)-rows))
	if len(list) == 0 {
		text(lx+4, ly+2, "Aucun plan pour l'instant.", dim)
	}
	mx, my := client.Mouse()
	for k := scroll; k < len(list) && k < scroll+rows; k++ {
		f := list[k]
		y := ly + float64(k-scroll)*row
		c := client.White
		if plan != nil && plan.file == f {
			c = golden
		}
		if inside(mx, my, lx, y, lw, row) {
			client.Rect(lx, y-1, lw, row, client.White.Alpha(0.08))
		}
		text(lx+4, y+1, cut(f, lw-8), c)
		area(lx, y-1, lw, row, func() {
			if loading != nil {
				return
			}
			// Le même plan, relu (on a pu modifier son fichier) : il reste où il était.
			if plan != nil && plan.file == f && placed {
				startLoad(f, place)
				return
			}
			startLoad(f, nil)
		})
	}
	by := ly + float64(rows)*row + 8
	x := lx
	x += button(x, by, "Ouvrir le dossier", false, client.OpenFiles) + 4
	button(x, by, "Actualiser", false, func() { files = client.Files() })

	rx := px + 196
	y := py + 36
	if loading != nil {
		text(rx, y, "Lecture du plan... "+strconv.Itoa(loading.pos*100/max(1, len(loading.text)))+" %", golden)
		return
	}
	if plan == nil {
		text(rx, y, "Choisissez un plan dans la liste.", dim)
		text(rx, y+12, "Pour en partager un, déposez son", dim)
		text(rx, y+24, "fichier dans le dossier des plans.", dim)
		return
	}
	text(rx, y, cut(plan.file, pw-206), golden)
	sx, sy, sz := size()
	text(rx, y+12, "Taille : "+strconv.Itoa(sx)+" x "+strconv.Itoa(sy)+" x "+strconv.Itoa(sz)+"   Blocs : "+count(len(plan.dx)), dim)
	y += 30
	x = rx
	x += button(x, y, "Placer à mes pieds", false, func() {
		f := feet()
		ax, ay, az = f[0], f[1], f[2]
		place()
	}) + 4
	if placed {
		button(x, y, "Retirer", false, func() {
			placed = false
			near = near[:0]
			saveAnchor()
		})
	}
	if !placed {
		text(rx, y+20, "Le plan n'est pas posé dans ce monde.", dim)
		return
	}
	y += 18
	text(rx, y+2, "Coin : "+pos([3]int{ax, ay, az})+"   Rotation : "+strconv.Itoa(rot*90)+"°", client.White)
	y += 16
	for _, a := range []struct {
		label      string
		dx, dy, dz int
	}{{"X", 1, 0, 0}, {"Y", 0, 1, 0}, {"Z", 0, 0, 1}} {
		a := a
		text(rx, y+2, a.label, golden)
		xx := rx + 10
		xx += button(xx, y, "-1", false, func() { move(-a.dx, -a.dy, -a.dz) }) + 2
		button(xx, y, "+1", false, func() { move(a.dx, a.dy, a.dz) })
		y += 14
	}
	button(rx+70, y-42, "Tourner de 90°", false, func() {
		rot = (rot + 1) % 4
		place()
	})
	y += 6
	k := 0.0
	if len(status) > 0 {
		k = float64(nRight) / float64(len(status))
	}
	text(rx, y, "Avancement : "+strconv.Itoa(int(math.Floor(k*100)))+" %", client.White)
	bar(rx, y+11, pw-206, k)
	y += 20
	text(rx, y, "Manquants : "+count(nMissing), dim)
	text(rx, y+11, "Faux : "+count(nWrong), bad)
	if seen := nRight + nMissing + nWrong; seen < len(status) {
		text(rx, y+22, "Pas encore vus : "+count(len(status)-seen), dim)
	}
}

func drawMaterials(px, py float64) {
	if plan == nil {
		text(px+10, py+40, "Chargez d'abord un plan (onglet Plans).", dim)
		return
	}
	y := py + 36
	k := 0.0
	if placed && len(status) > 0 {
		k = float64(nRight) / float64(len(status))
	}
	if placed {
		text(px+10, y, "Avancement : "+strconv.Itoa(int(math.Floor(k*100)))+" %", client.White)
		bar(px+120, y+2, pw-130, k)
	} else {
		text(px+10, y, "Plan pas posé : tout ce qu'il faut pour le construire.", dim)
	}
	y += 14
	cols := [3]float64{px + pw - 150, px + pw - 80, px + pw - 12}
	text(px+10, y, "Bloc", dim)
	right(cols[0], y, "Total", dim)
	right(cols[1], y, "Il manque", dim)
	right(cols[2], y, "Porté", dim)
	y += 12
	type line struct {
		w             int
		need, missing int
	}
	lines := make([]line, 0, len(plan.words))
	for w := range plan.words {
		m := plan.need[w]
		if placed && w < len(have) {
			m -= have[w]
		}
		lines = append(lines, line{w, plan.need[w], m})
	}
	sort.Slice(lines, func(a, b int) bool {
		if (lines[a].missing == 0) != (lines[b].missing == 0) {
			return lines[a].missing != 0
		}
		if lines[a].need != lines[b].need {
			return lines[a].need > lines[b].need
		}
		return plan.words[lines[a].w] < plan.words[lines[b].w]
	})
	rows := int((ph - (y - py) - 18) / row)
	scroll = max(0, min(scroll, len(lines)-rows))
	cat := items()
	for i := scroll; i < len(lines) && i < scroll+rows; i++ {
		l := lines[i]
		ly := y + float64(i-scroll)*row
		if i%2 == 0 {
			client.Rect(px+4, ly-2, pw-8, row, client.White.Alpha(0.04))
		}
		word := plan.words[l.w]
		label, carried := word, -1
		if it, ok := cat[word]; ok {
			client.IconID(px+8, ly-1, 10, it.ID)
			label = it.Name
			carried = client.CountOf(it.ID)
		}
		text(px+21, ly, cut(label, cols[0]-px-80), client.White)
		right(cols[0], ly, count(l.need), dim)
		if l.missing <= 0 {
			right(cols[1], ly, "ok", good)
		} else {
			right(cols[1], ly, count(l.missing), golden)
		}
		if carried >= 0 {
			c := client.White
			if l.missing > 0 {
				c = bad
				if carried >= l.missing {
					c = good
				}
			}
			right(cols[2], ly, count(carried), c)
		} else {
			right(cols[2], ly, "-", dim)
		}
	}
	if len(lines) > rows {
		hgt := float64(rows) * row
		client.Rect(px+pw-4, y-2, 2, hgt, client.Black.Alpha(0.5))
		client.Rect(px+pw-4, y-2+hgt*float64(scroll)/float64(len(lines)), 2, math.Max(6, hgt*float64(rows)/float64(len(lines))), dim)
	}
}

// ------------------------------------------------------------------------------------------------ dans le monde

// tryGhost essaie de dessiner un mot en fantôme, loin sous le monde : le jeu refuse un mot qu'il ne connaît pas.
func tryGhost(word string) (ok bool) {
	defer func() {
		if recover() != nil {
			ok = false
		}
	}()
	client.Ghost(0, -4096, 0, word, 0.05)
	return true
}

func drawWorld() {
	through := client.Flag("travers")
	// La sélection : ses coins, et la boîte entre eux.
	if has1 {
		client.WorldBox(float64(c1[0]), float64(c1[1]), float64(c1[2]), float64(c1[0]+1), float64(c1[1]+1), float64(c1[2]+1), good, true)
	}
	if has2 {
		client.WorldBox(float64(c2[0]), float64(c2[1]), float64(c2[2]), float64(c2[0]+1), float64(c2[1]+1), float64(c2[2]+1), cyan, true)
	}
	if has1 && has2 {
		client.WorldBox(float64(min(c1[0], c2[0])), float64(min(c1[1], c2[1])), float64(min(c1[2], c2[2])),
			float64(max(c1[0], c2[0])+1), float64(max(c1[1], c2[1])+1), float64(max(c1[2], c2[2])+1), golden, true)
	}
	if plan == nil || !placed {
		return
	}
	sx, sy, sz := size()
	client.WorldBox(float64(ax), float64(ay), float64(az), float64(ax+sx), float64(ay+sy), float64(az+sz), cyan.Alpha(0.9), through)
	for w, v := range ghostOK {
		if v == 0 {
			ghostOK[w] = -1
			// « bloc » se dessinerait en eau, quoi qu'il soit : un cadre bleu à la place.
			if !empty(plan.words[w]) && tryGhost(plan.words[w]) {
				ghostOK[w] = 1
			}
		}
	}
	// Ce qui est derrière le joueur ne se voit pas : on ne le dessine pas (sauf quand il regarde au-dessus ou
	// au-dessous de lui).
	px, _, pz := client.PlayerPos()
	head, pitch := client.Look()
	fx, fz := math.Sin(head*math.Pi/180), -math.Cos(head*math.Pi/180)
	cull := math.Abs(pitch) < 50
	ghosts, maxGhosts := 0, int(client.Setting("fantomes"))
	alpha := client.Setting("opacite") / 100
	wrong, showWrong := 0, client.Flag("faux")
	red := bad.Alpha(0.9)
	for _, i := range near {
		st := status[i]
		if st != 2 && st != 3 {
			continue
		}
		x, y, z := float64(wx[i]), float64(wy[i]), float64(wz[i])
		if cull {
			vx, vz := x+0.5-px, z+0.5-pz
			if vx*fx+vz*fz < -2 {
				continue
			}
		}
		if st == 2 {
			if ghosts >= maxGhosts {
				continue
			}
			ghosts++
			if ghostOK[plan.word[i]] == 1 {
				client.Ghost(x, y, z, plan.words[plan.word[i]], alpha)
			} else {
				client.WorldBox(x+0.1, y+0.1, z+0.1, x+0.9, y+0.9, z+0.9, cyan.Alpha(0.8), false)
			}
		} else if showWrong && wrong < maxWrong {
			wrong++
			client.WorldBox(x-0.01, y-0.01, z-0.01, x+1.01, y+1.01, z+1.01, red, false)
		}
	}
}

// ------------------------------------------------------------------------------------------------ le programme

func init() {
	client.Start(func() {
		client.OnAction(func(key string) {
			if key != "touche" || open {
				return
			}
			if k, _ := client.Window(); k != "" {
				return
			}
			client.OpenScreen()
			open = true
			files = client.Files()
		})
		client.OnKey(func(key string) {
			if !open || tab != 0 {
				return
			}
			switch key {
			case "Backspace":
				if r := []rune(name); len(r) > 0 {
					name = string(r[:len(r)-1])
				}
			case "Enter", "NumpadEnter":
				if saving == nil {
					startSave()
				}
			}
		})
		client.OnText(func(t string) {
			if tab != 0 {
				return
			}
			for _, r := range t {
				if unicode.IsPrint(r) && len([]rune(name)) < 32 {
					name += string(r)
				}
			}
		})
		client.OnWheel(func(dy float64) { scroll -= int(math.Copysign(2, dy)) })
		client.OnClick(func(x, y float64, b int) {
			for i := len(hits) - 1; i >= 0; i-- {
				if h := hits[i]; inside(x, y, h.x, h.y, h.w, h.h) {
					h.do()
					return
				}
			}
		})
		client.OnClose(func() { open = false })
		client.OnTick(func() {
			start := time.Now()
			if p := client.Place(); p != where && p != "" {
				where = p
				arrive()
			}
			ticks++
			if loading != nil {
				loading.step(start)
				return
			}
			if saving != nil {
				saving.step(start)
				return
			}
			if plan == nil || !placed {
				return
			}
			if dirty || ticks%10 == 0 {
				dirty = false
				rebuild()
			}
			compare(start)
		})
		client.OnHUD(func() {
			frames++
			drawWorld()
			if !open {
				return
			}
			hits = hits[:0]
			w, h := client.Screen()
			client.Rect(0, 0, w, h, client.Black.Alpha(0.35))
			px, py := math.Floor((w-pw)/2), math.Floor((h-ph)/2)
			client.Rect(px-1, py-1, pw+2, ph+2, edge)
			client.Rect(px, py, pw, ph, panel)
			text(px+6, py+5, "Plans de construction", golden)
			button(px+pw-18, py+3, "×", false, func() {
				client.CloseScreen()
				open = false
			})
			x := px + 6
			for i, label := range []string{"Sélection", "Plans", "Matériaux"} {
				i := i
				x += button(x, py+18, label, tab == i, func() {
					if tab != i {
						tab, scroll = i, 0
						if i == 1 {
							files = client.Files()
						}
					}
				}) + 2
			}
			switch tab {
			case 0:
				drawSelection(px, py)
			case 1:
				drawPlans(px, py)
			case 2:
				drawMaterials(px, py)
			}
			// Le dernier message, une dizaine de secondes.
			if msg != "" && frames-msgAt < 600 {
				client.Rect(px, py+ph-14, pw, 14, client.Black.Alpha(0.5))
				text(px+6, py+ph-11, cut(msg, pw-12), msgCol)
			}
		})
	})
}
