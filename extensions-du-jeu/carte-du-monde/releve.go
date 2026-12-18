// Le relevé du terrain exploré : toutes les deux secondes, les colonnes autour du joueur vues du ciel (MapRaw),
// une couleur par case de 2 × 2 blocs, ombrée par le relief comme les cartes, sur 16 niveaux par teinte. Les cases
// sont rangées par région de 32 × 32 blocs (16 × 16 cases), gardées dans la mémoire du monde (Store) :
//
//	« r:<monde>:<rx>:<rz> » -> 256 cases, rangée après rangée (le nord en premier). Une case : deux signes de
//	l'alphabet (64 signes, 12 bits : 4 pour le rouge, 4 pour le vert, 4 pour le bleu), « .. » pas vue ;
//	« ~ » suivi d'un signe n (1 à 64 : n + 1 fois) répète la case qui suit.
//
// La mémoire d'une extension fait 2 Mo par monde : passé le budget (ou 8 000 régions, ce que Keys sait rendre), les
// régions nouvelles ne sont plus gardées (elles restent sur la carte le temps de la partie).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

const (
	scanW = 128       // la largeur relevée, en blocs (64 cases)
	scanD = scanW + 2 // une rangée de cases de plus au nord, pour l'ombre de la première
	// Le budget de la mémoire : 2 Mo, moins une marge.
	budget  = 2<<20 - 48*1024
	maxKeys = 8000
	// Les rythmes, en ticks (vingt par seconde).
	scanEvery   = 40
	flushEvery  = 200
	loadPerTick = 150
)

const alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_"

var alphaIndex = func() (t [256]int8) {
	for i := range t {
		t[i] = -1
	}
	for i := 0; i < len(alphabet); i++ {
		t[alphabet[i]] = int8(i)
	}
	return
}()

// rkey : une région, par monde.
type rkey struct{ dim, rx, rz int }

// region : 16 × 16 cases ; 0 : pas vue, sinon 0x8000 | rrrrggggbbbb.
type region struct {
	cells  [256]uint16
	dirty  bool // changée depuis la dernière fois qu'elle a été gardée
	stored bool // sa clé est dans la mémoire
	size   int  // ce qu'elle y prend (clé et valeur)
}

var (
	regions  = map[rkey]*region{}
	perDim   = map[int]int{} // le nombre de régions de chaque monde
	version  int             // change à chaque case qui change : la carte se redessine
	place    string          // le monde dont les régions sont chargées
	pending  []string        // les clés qui restent à charger
	used     int             // les octets pris dans la mémoire
	keyCount int
	full     bool // la mémoire est pleine : les régions nouvelles ne sont plus gardées
	ticks    int
)

// colors : les 4 096 couleurs des cases, une fois pour toutes.
var colors = func() (t [4096]client.Color) {
	for i := range t {
		t[i] = client.RGBA(float64(i>>8&15)/15, float64(i>>4&15)/15, float64(i&15)/15, 1)
	}
	return
}()

func keyOf(k rkey) string {
	return "r:" + strconv.Itoa(k.dim) + ":" + strconv.Itoa(k.rx) + ":" + strconv.Itoa(k.rz)
}

func parseKey(s string) (rkey, bool) {
	f := strings.Split(s, ":")
	if len(f) != 4 || f[0] != "r" {
		return rkey{}, false
	}
	d, e1 := strconv.Atoi(f[1])
	x, e2 := strconv.Atoi(f[2])
	z, e3 := strconv.Atoi(f[3])
	return rkey{d, x, z}, e1 == nil && e2 == nil && e3 == nil
}

// encode écrit les cases d'une région (voir en tête du fichier).
func encode(r *region) string {
	b := make([]byte, 0, 160)
	cell := func(v uint16) {
		if v == 0 {
			b = append(b, '.', '.')
		} else {
			b = append(b, alphabet[v>>6&63], alphabet[v&63])
		}
	}
	for i := 0; i < 256; {
		j := i + 1
		for j < 256 && j-i < 64 && r.cells[j] == r.cells[i] {
			j++
		}
		if n := j - i; n >= 3 {
			b = append(b, '~', alphabet[n-1])
			cell(r.cells[i])
		} else {
			for ; i < j; i++ {
				cell(r.cells[i])
			}
		}
		i = j
	}
	return string(b)
}

// decode lit ce qu'écrit encode ; faux si le texte est abîmé.
func decode(s string, out *[256]uint16) bool {
	i, n := 0, 0
	for i < len(s) && n < 256 {
		run := 1
		if s[i] == '~' {
			if i+1 >= len(s) || alphaIndex[s[i+1]] < 0 {
				return false
			}
			run = int(alphaIndex[s[i+1]]) + 1
			i += 2
		}
		if i+2 > len(s) {
			return false
		}
		var v uint16
		if s[i] != '.' {
			a, c := alphaIndex[s[i]], alphaIndex[s[i+1]]
			if a < 0 || c < 0 {
				return false
			}
			v = 0x8000 | uint16(a)<<6 | uint16(c)
		}
		i += 2
		for ; run > 0 && n < 256; run-- {
			out[n] = v
			n++
		}
	}
	return n == 256
}

// save garde une valeur ; faux si le jeu la refuse.
func save(key, value string) (ok bool) {
	defer func() {
		if recover() != nil {
			ok = false
		}
	}()
	client.Store(key, value)
	return true
}

// follow suit le monde où l'on joue : un autre monde, et la carte se recharge (peu à peu, pendant les ticks).
func follow() bool {
	p := client.Place()
	if p == "" {
		return false
	}
	if p != place {
		place = p
		regions, perDim = map[rkey]*region{}, map[int]int{}
		used, keyCount, full = 0, 0, false
		pending = client.Keys("r:")
		version++
	}
	return true
}

// loadSome charge quelques régions gardées.
func loadSome() {
	for n := 0; n < loadPerTick && len(pending) > 0; n++ {
		k := pending[len(pending)-1]
		pending = pending[:len(pending)-1]
		rk, ok := parseKey(k)
		if !ok {
			continue
		}
		v, ok := client.Load(k)
		if !ok {
			continue
		}
		r := &region{stored: true, size: len(k) + len(v)}
		if !decode(v, &r.cells) {
			// Abîmée : elle sera réécrite si on repasse par là.
			r.cells = [256]uint16{}
		}
		regions[rk] = r
		perDim[rk.dim]++
		used += r.size
		keyCount++
	}
	if used >= budget || keyCount >= maxKeys {
		full = true
	}
	version++
}

// La dernière région touchée, pour ne pas la chercher à chaque case.
var (
	lastKey = rkey{rx: math.MinInt}
	lastReg *region
)

func put(dim, cx, cz int, v uint16) {
	k := rkey{dim, cx >> 4, cz >> 4}
	if k != lastKey || lastReg == nil {
		lastKey, lastReg = k, regions[k]
		if lastReg == nil {
			lastReg = &region{}
			regions[k] = lastReg
			perDim[dim]++
		}
	}
	i := (cz&15)*16 + (cx & 15)
	if lastReg.cells[i] != v {
		lastReg.cells[i] = v
		lastReg.dirty = true
		version++
	}
}

func hexAt(s string, i, n int) int {
	v := 0
	for k := i; k < i+n; k++ {
		c := s[k]
		switch {
		case c >= '0' && c <= '9':
			v = v<<4 | int(c-'0')
		case c >= 'a' && c <= 'f':
			v = v<<4 | int(c-'a'+10)
		case c >= 'A' && c <= 'F':
			v = v<<4 | int(c-'A'+10)
		}
	}
	return v
}

// quant ramène une couleur (0 à 255), éclaircie ou assombrie de k, sur 4 bits par teinte.
func quant(r, g, b int, k float64) uint16 {
	q := func(v int) uint16 { return uint16(math.Min(float64(v)*k, 255)/17 + 0.5) }
	return 0x8000 | q(r)<<8 | q(g)<<4 | q(b)
}

// scan relève le terrain autour du joueur. Sous terre (sauf dans le Yomi, tout entier sous un plafond), rien : on
// ne voit pas la surface, et relire la carte autrement que la mini-carte lui ferait tout relire.
func scan() {
	dim := client.Dimension()
	c := math.MinInt
	if ceiling, cave := client.Cave(); cave {
		if dim != 1 {
			return
		}
		c = ceiling
	}
	px, _, pz := client.PlayerPos()
	x0 := (int(math.Floor(px)) - scanW/2) &^ 1
	z0 := (int(math.Floor(pz))-scanW/2)&^1 - 2
	raw := client.MapRaw(x0, z0, scanW, scanD, c)
	if len(raw) < scanW*scanD*10 {
		return
	}
	const cw, cd = scanW / 2, scanD / 2
	var prev [cw]float64
	var known [cw]bool
	lastReg = nil
	for j := 0; j < cd; j++ {
		for i := 0; i < cw; i++ {
			sum, n := 0, 0
			var r, g, b int
			for _, o := range [4][2]int{{0, 0}, {1, 0}, {0, 1}, {1, 1}} {
				k := ((2*j+o[1])*scanW + 2*i + o[0]) * 10
				if raw[k] == '-' {
					continue
				}
				if n == 0 {
					r, g, b = hexAt(raw, k, 2), hexAt(raw, k+2, 2), hexAt(raw, k+4, 2)
				}
				sum += hexAt(raw, k+6, 4) - 64
				n++
			}
			if n == 0 {
				known[i] = false
				continue
			}
			h := float64(sum) / float64(n)
			if j > 0 {
				k := 1.0
				if known[i] {
					if d := h - prev[i]; d > 0.5 {
						k = 1.12
					} else if d < -0.5 {
						k = 0.82
					}
				}
				put(dim, x0/2+i, z0/2+j, quant(r, g, b, k))
			}
			prev[i], known[i] = h, true
		}
	}
}

// flush garde les régions changées, tant que le budget le permet.
func flush() {
	for k, r := range regions {
		if !r.dirty {
			continue
		}
		r.dirty = false
		if !r.stored && keyCount >= maxKeys {
			full = true
			continue
		}
		key, val := keyOf(k), encode(r)
		size := len(key) + len(val)
		if used-r.size+size > budget {
			full = true
			continue
		}
		if save(key, val) {
			used += size - r.size
			r.size = size
			if !r.stored {
				keyCount++
			}
			r.stored = true
		}
	}
}

func startRecording() {
	client.OnTick(func() {
		ticks++
		if !follow() {
			return
		}
		if len(pending) > 0 {
			loadSome()
			return
		}
		if ticks%scanEvery == 0 {
			scan()
		}
		if ticks%flushEvery == 0 {
			flush()
		}
	})
}
