package client

import "github.com/Louisdelez/epicube-craft/kit-go"

// La vague 3 du plan des extensions (docs/plan-extensions.md) : ce qu'une extension garde d'une partie à l'autre,
// ses touches, et ce qu'elle dessine dans le monde.

// ------------------------------------------------------------------------------------------------ mémoire

// Load rend ce que l'extension a gardé sous cette clé dans le monde où l'on joue (ok faux : rien).
func Load(key string) (value string, ok bool) {
	v := first(call(epicube.OpELoad, key))
	return v.Text(), v.Kind == epicube.Str
}

// Store garde une valeur sous une clé, dans le monde où l'on joue (chaque monde, chaque serveur a sa mémoire).
// Elle s'écrit sur le disque toute seule. 96 octets par clé, 256 Ko par valeur, 2 Mo par monde au plus.
func Store(key, value string) { call(epicube.OpEStore, key, value) }

// Forget efface une clé.
func Forget(key string) { call(epicube.OpEStore, key) }

// Keys rend les clés gardées qui commencent par prefix ("" : toutes), par ordre alphabétique.
func Keys(prefix string) []string {
	v := call(epicube.OpEKeys, prefix)
	out := make([]string, len(v))
	for i, k := range v {
		out[i] = k.Text()
	}
	return out
}

// Place rend le monde où l'on joue : « solo-<monde> », « partie-<monde> » ou « serveur-<adresse> ».
func Place() string { return first(call(epicube.OpEPlace)).Text() }

// Files rend les fichiers du dossier de l'extension (extensions-donnees/<extension>/fichiers), où le joueur
// dépose et reprend des fichiers (des plans, une carte exportée).
func Files() []string {
	v := call(epicube.OpEFiles)
	out := make([]string, len(v))
	for i, k := range v {
		out[i] = k.Text()
	}
	return out
}

// ReadFile lit un fichier de ce dossier (8 Mo au plus) ; ok est faux s'il n'existe pas.
func ReadFile(name string) (text string, ok bool) {
	v := first(call(epicube.OpEReadFile, name))
	return v.Text(), v.Kind == epicube.Str
}

// WriteFile écrit un fichier dans ce dossier. Le nom : minuscules, chiffres, « . », « _ » et « - ».
func WriteFile(name, text string) { call(epicube.OpEWriteFile, name, text) }

// OpenFiles ouvre ce dossier dans le gestionnaire de fichiers du joueur.
func OpenFiles() { call(epicube.OpEOpenFiles) }

// ------------------------------------------------------------------------------------------------ touches

// OnAction : la touche d'un réglage « touche » vient d'être enfoncée en jeu ; key est la clé du réglage. Le
// joueur change la touche dans la roue de l'extension. Dans extension.json :
// {"cle": "zoom", "nom": "Zoomer", "type": "touche", "defaut": "KeyC"}.
func OnAction(f func(key string)) {
	On("action", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// OnActionUp : la touche de ce réglage vient d'être lâchée.
func OnActionUp(f func(key string)) {
	On("action-up", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// Pressed dit si la touche de ce réglage « touche » est tenue.
func Pressed(key string) bool { return first(call(epicube.OpEPressed, key)).Truth() }

// KeyDown dit si une touche est tenue en jeu, par son nom (KeyC, Space, ShiftLeft, F7...).
func KeyDown(name string) bool { return first(call(epicube.OpEKeyDown, name)).Truth() }

// Modifiers dit si Maj, Ctrl et Alt sont tenues.
func Modifiers() (shift, ctrl, alt bool) {
	v := call(epicube.OpEModifiers)
	return epicube.At(v, 0).Truth(), epicube.At(v, 1).Truth(), epicube.At(v, 2).Truth()
}

// OnScroll : la molette en jeu (hors des fenêtres) ; positif vers le haut.
func OnScroll(f func(dy float64)) {
	On("scroll", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Float())
		return true
	})
}

// HoldWheel garde la molette pour l'extension (un zoom) : tant que c'est vrai, elle ne change plus la case de la
// barre rapide.
func HoldWheel(on bool) { call(epicube.OpEHoldWheel, on) }

// OnInfo : un message du serveur au-dessus de la barre rapide (« Impossible de dormir : des monstres rôdent tout
// près »).
func OnInfo(f func(text string)) {
	On("info", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// ------------------------------------------------------------------------------------------------ dans le monde

// Project place à l'écran un point du monde : sa position en points (comme Text et Rect) et sa distance à l'œil.
// ok est faux s'il est derrière la caméra. À appeler dans OnHUD.
func Project(x, y, z float64) (sx, sy, dist float64, ok bool) {
	v := call(epicube.OpEProject, x, y, z)
	if len(v) < 3 {
		return 0, 0, 0, false
	}
	return v[0].Float(), v[1].Float(), v[2].Float(), true
}

// Visible dit si rien de plein ne cache ce point (le bloc où il se trouve ne compte pas).
func Visible(x, y, z float64) bool { return first(call(epicube.OpEVisible, x, y, z)).Truth() }

// WorldBox dessine dans le monde les arêtes d'une boîte, d'un coin à l'autre ; through : visible à travers les
// blocs. Les dessins dans le monde se refont à chaque image, dans OnHUD.
func WorldBox(x1, y1, z1, x2, y2, z2 float64, c Color, through bool) {
	call(epicube.OpEWBox, x1, y1, z1, x2, y2, z2, c.R, c.G, c.B, c.A, through)
}

// WorldLine dessine un trait dans le monde.
func WorldLine(x1, y1, z1, x2, y2, z2 float64, c Color, through bool) {
	call(epicube.OpEWLine, x1, y1, z1, x2, y2, z2, c.R, c.G, c.B, c.A, through)
}

// WorldFace colore une face du bloc en x, y, z : "haut", "bas", "nord", "sud", "est" ou "ouest".
func WorldFace(x, y, z float64, face string, c Color, through bool) {
	call(epicube.OpEWFace, x, y, z, face, c.R, c.G, c.B, c.A, through)
}

// Ghost dessine un bloc fantôme (par son mot : "pierre", "planches_de_hinoki"...), d'opacité alpha (0,05 à 1).
func Ghost(x, y, z float64, block string, alpha float64) {
	call(epicube.OpEWGhost, x, y, z, block, alpha)
}
