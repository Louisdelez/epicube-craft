// Outils de chat : des filtres qui cachent les lignes où passent certains mots, des alertes (un son, un bandeau,
// le mot surligné) quand on écrit votre nom ou un mot choisi, des raccourcis d'émoticônes dans ce qu'on tape
// (« :sourire: » devient « ^_^ »), et une calculatrice : « =2+3*4 » montre le résultat, un « = » de plus au bout
// le met à la place du calcul (Chat Tools, Emoji Type, CalcMod).
//
// Les listes de mots sont gardées dans le fichier listes.txt du dossier de l'extension (le même pour tous les
// mondes et tous les serveurs) : une ligne « cacher <mot> » ou « alerte <mot> », et « nom <votre nom> ».
package main

import (
	"math"
	"strconv"
	"strings"
	"unicode"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

const (
	pw, ph  = 380.0, 230.0
	row     = 12.0
	maxWord = 32
	maxList = 64
)

var (
	panel  = client.RGBA(0.08, 0.07, 0.1, 0.96)
	edge   = client.RGBA(0.55, 0.38, 0.2, 1)
	dim    = client.RGBA(0.62, 0.62, 0.66, 1)
	golden = client.RGBA(1, 0.82, 0.3, 1)
	bad    = client.RGBA(1, 0.45, 0.4, 1)
	good   = client.RGBA(0.45, 0.95, 0.5, 1)
)

// ------------------------------------------------------------------------------------------------ les listes

var (
	hidden  []string // mots qui cachent une ligne
	alerts  []string // mots qui alertent
	myName  string   // appris en lisant ses propres messages, ou en solo
	loaded  bool
	nameSet bool // le nom vient du fichier ou d'un message : on ne le réapprend plus
)

func load() {
	loaded = true
	text, ok := client.ReadFile("listes.txt")
	if !ok {
		return
	}
	for _, l := range strings.Split(text, "\n") {
		l = strings.TrimSpace(l)
		kind, word, found := strings.Cut(l, " ")
		word = strings.TrimSpace(word)
		if !found || word == "" {
			continue
		}
		switch kind {
		case "cacher":
			hidden = appendWord(hidden, word)
		case "alerte":
			alerts = appendWord(alerts, word)
		case "nom":
			myName, nameSet = word, true
		}
	}
}

func save() {
	var b strings.Builder
	b.WriteString("# Outils de chat : « cacher <mot> », « alerte <mot> », « nom <votre nom> ».\n")
	if myName != "" {
		b.WriteString("nom " + myName + "\n")
	}
	for _, w := range hidden {
		b.WriteString("cacher " + w + "\n")
	}
	for _, w := range alerts {
		b.WriteString("alerte " + w + "\n")
	}
	client.WriteFile("listes.txt", b.String())
}

func appendWord(list []string, w string) []string {
	w = strings.TrimSpace(w)
	if w == "" || len(list) >= maxList {
		return list
	}
	for _, x := range list {
		if fold(x) == fold(w) {
			return list
		}
	}
	return append(list, w)
}

// fold : minuscules, sans accents, pour comparer des mots.
func fold(s string) string {
	r := strings.NewReplacer("à", "a", "â", "a", "ä", "a", "é", "e", "è", "e", "ê", "e", "ë", "e", "î", "i", "ï", "i", "ô", "o", "ö", "o", "ō", "o", "ù", "u", "û", "u", "ü", "u", "ū", "u", "ç", "c")
	return r.Replace(strings.ToLower(s))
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

// ------------------------------------------------------------------------------------------------ le chat reçu

// sender : qui a écrit la ligne, pour un message de joueur (« <Ren> ... », « * Ren ... », « Ren vous chuchote : »).
func sender(text string, kind int) string {
	switch kind {
	case 0:
		if rest, ok := strings.CutPrefix(text, "<"); ok {
			if n, _, ok := strings.Cut(rest, ">"); ok {
				return n
			}
		}
		if rest, ok := strings.CutPrefix(text, "* "); ok {
			n, _, _ := strings.Cut(rest, " ")
			return n
		}
	case 3:
		if n, _, ok := strings.Cut(text, " vous chuchote : "); ok {
			return n
		}
	}
	return ""
}

// body : ce qu'un joueur a écrit, sans son nom.
func body(text string, kind int) string {
	if kind == 0 && strings.HasPrefix(text, "<") {
		if _, rest, ok := strings.Cut(text, "> "); ok {
			return rest
		}
	}
	if kind == 3 {
		if _, rest, ok := strings.Cut(text, " vous chuchote : "); ok {
			return rest
		}
	}
	return text
}

// containsWord : le mot paraît-il dans la ligne (sans tenir compte des majuscules ni des accents) ?
func containsWord(line, word string) bool {
	w := fold(word)
	return w != "" && strings.Contains(fold(line), w)
}

// highlight surligne chaque mot trouvé (seulement dans une ligne sans codes de couleur : on ne les casse pas).
func highlight(text string, words []string) string {
	if strings.ContainsRune(text, '§') {
		return text
	}
	r := []rune(text)
	lower := []rune(fold(text))
	if len(lower) != len(r) {
		return text // une lettre qui change de longueur en minuscule : on ne s'y risque pas
	}
	mark := make([]bool, len(r))
	for _, w := range words {
		fw := []rune(fold(w))
		if len(fw) == 0 {
			continue
		}
		for i := 0; i+len(fw) <= len(lower); i++ {
			if string(lower[i:i+len(fw)]) == string(fw) {
				for k := i; k < i+len(fw); k++ {
					mark[k] = true
				}
			}
		}
	}
	var b strings.Builder
	on := false
	for i, c := range r {
		if mark[i] != on {
			on = mark[i]
			if on {
				b.WriteString("§6")
			} else {
				b.WriteString("§r")
			}
		}
		b.WriteRune(c)
	}
	if on {
		b.WriteString("§r")
	}
	return b.String()
}

var (
	// Ce que le joueur vient d'envoyer : quand sa ligne revient, on apprend son nom.
	typed    string
	wasOpen  bool
	sent     string
	sentTick int
	ticks    int

	// Le bandeau d'une alerte.
	banner     string
	bannerLeft int
)

func onChat(text string, kind int) {
	if !loaded {
		load()
	}
	from := sender(text, kind)
	plain := strip(text)
	// Votre propre message revient : c'est votre nom.
	if !nameSet && kind == 0 && from != "" && sent != "" && ticks-sentTick < 200 && strings.TrimSpace(body(plain, kind)) == sent {
		myName, nameSet = from, true
		save()
	}
	mine := from != "" && myName != "" && strings.EqualFold(from, myName)
	if client.Flag("filtres") && !mine {
		for _, w := range hidden {
			if containsWord(plain, w) {
				client.ChatHide()
				return
			}
		}
	}
	if !client.Flag("alertes") || mine || kind == 2 {
		return
	}
	words := append([]string(nil), alerts...)
	// Votre nom ne compte que dans les messages des joueurs (pas dans « Ren a rejoint la partie »).
	if client.Flag("nom") && myName != "" && (kind == 0 || kind == 3) {
		words = append(words, myName)
	}
	// On cherche dans ce qui est écrit, pas dans le nom de celui qui écrit.
	said := body(plain, kind)
	hit := false
	for _, w := range words {
		if containsWord(said, w) {
			hit = true
			break
		}
	}
	if !hit {
		return
	}
	if client.Flag("son") {
		client.Sound("exploit", client.Setting("volume")/100)
	}
	if client.Flag("bandeau") {
		banner, bannerLeft = plain, 80
	}
	if from != "" && !strings.ContainsRune(text, '§') {
		prefix := text[:len(text)-len(body(text, kind))]
		client.ChatRewrite(prefix + highlight(body(text, kind), words))
	} else {
		client.ChatRewrite(highlight(text, words))
	}
}

// ------------------------------------------------------------------------------------------------ émoticônes

// Les raccourcis : seulement des signes que la police du jeu sait écrire (le Latin-1 et le japonais).
var emojis = []struct{ code, out string }{
	{"sourire", "^_^"}, {"smile", "^_^"},
	{"content", "(^o^)"}, {"happy", "(^o^)"},
	{"rire", "XD"}, {"lol", "XD"}, {"mdr", "XD"},
	{"clin", "^_-"}, {"wink", "^_-"},
	{"triste", "(T_T)"}, {"sad", "(T_T)"},
	{"pleure", "(;_;)"}, {"cry", "(;_;)"},
	{"colere", "(>_<)"}, {"angry", "(>_<)"},
	{"surpris", "(°o°)"}, {"wow", "(°o°)"},
	{"bof", "¯\\_(ツ)_/¯"}, {"shrug", "¯\\_(ツ)_/¯"},
	{"salut", "ヽ(^o^)ノ"}, {"coucou", "ヽ(^o^)ノ"}, {"hi", "ヽ(^o^)ノ"},
	{"dodo", "(-_-)zzZ"}, {"sleep", "(-_-)zzZ"},
	{"neutre", "(-_-)"}, {"meh", "(-_-)"},
	{"bisou", "(^3^)"}, {"kiss", "(^3^)"},
	{"coeur", "<3"}, {"heart", "<3"},
	{"chat", "(=^.^=)"}, {"neko", "(=^.^=)"},
	{"table", "(ノ°o°)ノ"}, {"flip", "(ノ°o°)ノ"},
	{"merci", "ありがとう"}, {"arigato", "ありがとう"},
	{"ok", "了解"}, {"gg", "GG !"},
	{"kanpai", "乾杯"}, {"sante", "乾杯"},
	{"rire-jp", "笑"}, {"amour", "愛"}, {"feu", "火"}, {"eau", "水"}, {"sakura", "桜"},
	{"ninja", "忍"}, {"oni", "鬼"}, {"kami", "神"}, {"neige", "雪"}, {"lune", "月"}, {"etoile", "星"},
	{"yen", "¥"}, {"degre", "°"}, {"fois", "×"}, {"plusmoins", "±"},
}

func emojiOf(code string) (string, bool) {
	code = strings.ToLower(code)
	for _, e := range emojis {
		if e.code == code {
			return e.out, true
		}
	}
	return "", false
}

// replaceEmojis remplace chaque « :code: » connu ; changed est vrai s'il y en avait un.
func replaceEmojis(s string) (string, bool) {
	if strings.Count(s, ":") < 2 {
		return s, false
	}
	var b strings.Builder
	changed := false
	for {
		i := strings.IndexByte(s, ':')
		if i < 0 {
			b.WriteString(s)
			break
		}
		j := strings.IndexByte(s[i+1:], ':')
		if j < 0 {
			b.WriteString(s)
			break
		}
		code := s[i+1 : i+1+j]
		if out, ok := emojiOf(code); ok && code != "" {
			b.WriteString(s[:i])
			b.WriteString(out)
			s = s[i+2+j:]
			changed = true
			continue
		}
		// Pas un raccourci : le premier « : » reste, le second peut en ouvrir un autre.
		b.WriteString(s[:i+1])
		s = s[i+1:]
	}
	return b.String(), changed
}

// pending : le raccourci que l'on est en train de taper au bout de la ligne (« :sou »), et ceux qui commencent ainsi.
func pending(s string) []string {
	i := strings.LastIndexByte(s, ':')
	if i < 0 || i == len(s)-1 {
		return nil
	}
	start := strings.ToLower(s[i+1:])
	for _, r := range start {
		if !(r >= 'a' && r <= 'z' || r == '-') {
			return nil
		}
	}
	// Le « : » doit ouvrir un mot (début de ligne ou après une espace).
	if i > 0 && s[i-1] != ' ' {
		return nil
	}
	var out []string
	for _, e := range emojis {
		if strings.HasPrefix(e.code, start) {
			out = append(out, ":"+e.code+": "+e.out)
			if len(out) == 6 {
				break
			}
		}
	}
	return out
}

// ------------------------------------------------------------------------------------------------ calculatrice

type parser struct {
	s     []rune
	i     int
	err   bool
	comma bool // le calcul écrit les décimales avec une virgule : le résultat aussi
}

func (p *parser) space() {
	for p.i < len(p.s) && p.s[p.i] == ' ' {
		p.i++
	}
}

func (p *parser) peek() rune {
	p.space()
	if p.i < len(p.s) {
		return p.s[p.i]
	}
	return 0
}

func (p *parser) expr() float64 {
	v := p.term()
	for {
		switch p.peek() {
		case '+':
			p.i++
			v += p.term()
		case '-':
			p.i++
			v -= p.term()
		default:
			return v
		}
	}
}

func (p *parser) term() float64 {
	v := p.power()
	for {
		switch p.peek() {
		case '*', 'x', '×':
			p.i++
			v *= p.power()
		case '/', '÷', ':':
			p.i++
			d := p.power()
			if d == 0 {
				p.err = true
				return 0
			}
			v /= d
		case '%':
			p.i++
			d := p.power()
			if d == 0 {
				p.err = true
				return 0
			}
			v = math.Mod(v, d)
		default:
			return v
		}
	}
}

func (p *parser) power() float64 {
	v := p.unary()
	if p.peek() == '^' {
		p.i++
		v = math.Pow(v, p.power())
	}
	return v
}

func (p *parser) unary() float64 {
	switch p.peek() {
	case '-':
		p.i++
		return -p.unary()
	case '+':
		p.i++
		return p.unary()
	}
	return p.atom()
}

var funcs = map[string]func(float64) float64{
	"racine": math.Sqrt, "sqrt": math.Sqrt, "abs": math.Abs,
	"arrondi": math.Round, "round": math.Round, "plancher": math.Floor, "floor": math.Floor, "plafond": math.Ceil, "ceil": math.Ceil,
	"sin": func(d float64) float64 { return math.Sin(d * math.Pi / 180) },
	"cos": func(d float64) float64 { return math.Cos(d * math.Pi / 180) },
	"tan": func(d float64) float64 { return math.Tan(d * math.Pi / 180) },
	"log": math.Log10, "ln": math.Log,
}

func (p *parser) atom() float64 {
	c := p.peek()
	switch {
	case c == '(':
		p.i++
		v := p.expr()
		if p.peek() != ')' {
			p.err = true
			return 0
		}
		p.i++
		return v
	case c >= '0' && c <= '9' || c == '.' || c == ',':
		start := p.i
		for p.i < len(p.s) && (p.s[p.i] >= '0' && p.s[p.i] <= '9' || p.s[p.i] == '.' || p.s[p.i] == ',') {
			if p.s[p.i] == ',' {
				p.comma = true
			}
			p.i++
		}
		v, err := strconv.ParseFloat(strings.ReplaceAll(string(p.s[start:p.i]), ",", "."), 64)
		if err != nil {
			p.err = true
			return 0
		}
		// « 3s » : trois piles de 64.
		if p.i < len(p.s) && p.s[p.i] == 's' && (p.i+1 == len(p.s) || !unicode.IsLetter(p.s[p.i+1])) {
			p.i++
			v *= 64
		}
		return v
	case unicode.IsLetter(c):
		start := p.i
		for p.i < len(p.s) && unicode.IsLetter(p.s[p.i]) {
			p.i++
		}
		name := strings.ToLower(string(p.s[start:p.i]))
		switch name {
		case "pi":
			return math.Pi
		case "e":
			return math.E
		}
		f, ok := funcs[name]
		if !ok || p.peek() != '(' {
			p.err = true
			return 0
		}
		return f(p.atom())
	}
	p.err = true
	return 0
}

// calc rend le résultat d'un calcul, écrit comme il faut, et les piles de 64 qu'il fait.
func calc(expr string) (string, string, bool) {
	p := &parser{s: []rune(expr)}
	v := p.expr()
	p.space()
	if p.err || p.i != len(p.s) || math.IsNaN(v) || math.IsInf(v, 0) {
		return "", "", false
	}
	v = math.Round(v*1e9) / 1e9
	out := strconv.FormatFloat(v, 'f', -1, 64)
	if math.Abs(v) >= 1e15 {
		out = strconv.FormatFloat(v, 'g', 10, 64)
	}
	if p.comma {
		out = strings.Replace(out, ".", ",", 1)
	}
	stacks := ""
	if v == math.Trunc(v) && v >= 64 && v < 1e9 {
		n := int64(v)
		stacks = strconv.FormatInt(n/64, 10) + " piles"
		if n%64 != 0 {
			stacks += " + " + strconv.FormatInt(n%64, 10)
		}
	}
	return out, stacks, true
}

// ------------------------------------------------------------------------------------------------ la saisie

// hint : ce qu'on montre au-dessus de la saisie du chat.
var hint []string

func input() {
	hint = hint[:0]
	text, ok := client.ChatInput()
	if !ok {
		if wasOpen && strings.TrimSpace(typed) != "" {
			sent, sentTick = strings.TrimSpace(typed), ticks
		}
		wasOpen, typed = false, ""
		return
	}
	wasOpen, typed = true, text
	if client.Flag("emojis") {
		if out, changed := replaceEmojis(text); changed {
			client.SetChatInput(out)
			typed = out
			return
		}
		if client.Flag("suggestions") {
			hint = append(hint, pending(text)...)
		}
	}
	if client.Flag("calcul") && strings.HasPrefix(strings.TrimSpace(text), "=") {
		expr := strings.TrimPrefix(strings.TrimSpace(text), "=")
		replace := strings.HasSuffix(expr, "=")
		expr = strings.TrimSuffix(expr, "=")
		if strings.TrimSpace(expr) == "" {
			return
		}
		out, stacks, ok := calc(expr)
		switch {
		case ok && replace:
			client.SetChatInput(out)
			typed = out
		case ok:
			line := "= " + out
			if stacks != "" {
				line += "  (" + stacks + ")"
			}
			hint = append(hint, line, "§7un « = » au bout : le résultat à la place")
		default:
			hint = append(hint, "§7calcul incomplet")
		}
	}
}

func drawHint() {
	if len(hint) == 0 {
		return
	}
	w, h := client.Screen()
	bw := 0.0
	for _, l := range hint {
		bw = math.Max(bw, client.TextWidth(strip(l)))
	}
	bw += 8
	bh := float64(len(hint))*10 + 4
	x, y := w-bw-4, h-18-bh
	client.Above()
	client.Rect(x, y, bw, bh, client.Black.Alpha(0.75))
	client.Rect(x, y, 1, bh, golden)
	for i, l := range hint {
		c := client.White
		if strings.HasPrefix(l, "§7") {
			l, c = l[len("§7"):], dim
		} else if strings.HasPrefix(l, "= ") {
			c = golden
		}
		client.Text(x+4, y+3+float64(i)*10, l, c)
	}
}

func drawBanner() {
	if bannerLeft <= 0 {
		return
	}
	w, h := client.Screen()
	a := math.Min(1, float64(bannerLeft)/15)
	t := banner
	for client.TextWidth(t) > w*0.7 && len([]rune(t)) > 4 {
		r := []rune(t)
		t = string(r[:len(r)-5]) + "..."
	}
	tw := client.TextWidth(t)
	x, y := math.Floor((w-tw)/2), math.Floor(h*0.2)
	client.Above()
	client.Rect(x-6, y-4, tw+12, 16, client.Black.Alpha(0.7*a))
	client.Rect(x-6, y-4, tw+12, 1, golden.Alpha(a))
	client.Rect(x-6, y+11, tw+12, 1, golden.Alpha(a))
	client.Text(x, y, t, client.White.Alpha(a))
}

// ------------------------------------------------------------------------------------------------ la fenêtre

var (
	open   bool
	focus  int // 0 la liste des mots cachés, 1 celle des alertes
	field  [2]string
	scroll [2]int
	frames int
	sawKey bool
	hits   []hit
)

type hit struct {
	x, y, w, h float64
	do         func()
}

func area(x, y, w, h float64, do func()) { hits = append(hits, hit{x, y, w, h, do}) }

func inside(mx, my, x, y, w, h float64) bool { return mx >= x && my >= y && mx < x+w && my < y+h }

func say(x, y float64, t string, c client.Color) {
	client.Text(x+1, y+1, t, client.Black.Alpha(0.7))
	client.Text(x, y, t, c)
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

func commit(i int) {
	w := strings.TrimSpace(field[i])
	if w == "" {
		return
	}
	if i == 0 {
		hidden = appendWord(hidden, w)
	} else {
		alerts = appendWord(alerts, w)
	}
	field[i] = ""
	save()
}

func column(i int, x, y, cw, bottom float64, title string, list *[]string) {
	say(x, y, title, golden)
	y += 14
	// Le champ où l'on tape un mot ; un clic le choisit.
	client.Rect(x, y, cw-44, 12, client.Black.Alpha(0.6))
	if focus == i {
		client.Rect(x, y+11, cw-44, 1, golden)
	}
	caret := ""
	if focus == i && (frames/30)%2 == 0 {
		caret = "_"
	}
	if field[i] == "" && focus != i {
		say(x+3, y+2, "Un mot...", dim)
	} else {
		say(x+3, y+2, field[i]+caret, client.White)
	}
	area(x, y, cw-44, 12, func() { focus = i })
	button(x+cw-40, y, "Ajouter", func() { commit(i) })
	y += 18
	rows := int((bottom - y) / row)
	if rows < 1 {
		rows = 1
	}
	scroll[i] = max(0, min(scroll[i], len(*list)-rows))
	if len(*list) == 0 {
		say(x+2, y, "(aucun)", dim)
	}
	for k := scroll[i]; k < len(*list) && k < scroll[i]+rows; k++ {
		k := k
		yy := y + float64(k-scroll[i])*row
		say(x+2, yy, (*list)[k], client.White)
		button(x+cw-16, yy-1, "×", func() {
			*list = append((*list)[:k], (*list)[k+1:]...)
			save()
		})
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
	say(px+6, py+5, "Outils de chat", golden)
	button(px+pw-18, py+3, "×", closeWindow)
	name := "Votre nom : pas encore connu (il s'apprend au premier message envoyé)"
	if myName != "" {
		name = "Votre nom : " + myName
	}
	say(px+6, py+20, name, dim)
	if myName != "" {
		button(px+pw-6-client.TextWidth("Oublier")-8, py+18, "Oublier", func() {
			myName, nameSet = "", false
			save()
		})
	}
	cw := (pw - 18) / 2
	column(0, px+6, py+38, cw, py+ph-6, "Cacher les lignes avec", &hidden)
	column(1, px+12+cw, py+38, cw, py+ph-6, "M'alerter pour", &alerts)
}

func openWindow() {
	if !loaded {
		load()
	}
	open, focus = true, 0
	client.OpenScreen()
}

func closeWindow() {
	if open {
		open = false
		client.CloseScreen()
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
		client.OnChat(onChat)
		client.OnTick(func() {
			ticks++
			if bannerLeft > 0 {
				bannerLeft--
			}
			// En solo, le seul joueur de la partie est soi.
			if !nameSet && ticks%40 == 0 {
				if !loaded {
					load()
				}
				if p := client.Players(); len(p) == 1 && !nameSet && myName != p[0].Name {
					myName = p[0].Name
				}
			}
		})
		client.OnKey(func(key string) {
			sawKey = true
			if !open {
				return
			}
			switch key {
			case "Backspace":
				if r := []rune(field[focus]); len(r) > 0 {
					field[focus] = string(r[:len(r)-1])
				}
			case "Enter", "NumpadEnter":
				commit(focus)
			case "Tab":
				focus = 1 - focus
			}
		})
		client.OnAction(func(key string) {
			if key != "fenetre" {
				return
			}
			if open {
				closeWindow()
			} else if actionAllowed() {
				openWindow()
			}
		})
		client.OnText(func(t string) {
			for _, r := range t {
				if unicode.IsPrint(r) && len([]rune(field[focus])) < maxWord {
					field[focus] += string(r)
				}
			}
		})
		client.OnWheel(func(dy float64) {
			mx, _ := client.Mouse()
			w, _ := client.Screen()
			i := 0
			if mx > w/2 {
				i = 1
			}
			scroll[i] -= int(math.Copysign(1, dy))
		})
		client.OnClick(func(x, y float64, b int) {
			for i := len(hits) - 1; i >= 0; i-- {
				if h := hits[i]; inside(x, y, h.x, h.y, h.w, h.h) {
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
				return
			}
			input()
			drawHint()
			drawBanner()
		})
	})
}
