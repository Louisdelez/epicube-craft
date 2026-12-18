// Package client : ce qu'un mod fait à l'écran du joueur, et tout ce que fait une extension. Ce code tourne chez
// le joueur ; il dessine par-dessus le jeu, ouvre des fenêtres, joue des sons. Les mesures sont en points
// d'interface (l'écran en compte environ 640 × 360, voir Screen), les couleurs de 0 à 1.
//
//	func init() {
//		client.Start(func() {
//			client.OnHUD(func() {
//				w, _ := client.Screen()
//				client.Text(w/2-20, 4, "Bonjour", client.White)
//			})
//		})
//	}
//
// Les fonctions de extension.go (Game, Me, Held, Map...) ne répondent que dans une extension.
package client

import (
	"github.com/Louisdelez/epicube-craft/kit-go"
)

type Val = epicube.Val

func call(op uint32, args ...any) []Val { return epicube.Call(op, args...) }

func first(v []Val) Val { return epicube.At(v, 0) }

// Start déclare ce que fait le script quand il démarre chez le joueur : on y écoute les événements.
func Start(f func()) { epicube.OnStart("client", f) }

// Log écrit dans le journal du jeu.
func Log(text string) { call(epicube.OpCLog, text) }

// Color est une couleur : rouge, vert, bleu, opacité, de 0 à 1.
type Color struct{ R, G, B, A float64 }

// RGBA fait une couleur.
func RGBA(r, g, b, a float64) Color { return Color{r, g, b, a} }

// Alpha rend la même couleur avec une autre opacité.
func (c Color) Alpha(a float64) Color { return Color{c.R, c.G, c.B, a} }

var (
	White  = Color{1, 1, 1, 1}
	Black  = Color{0, 0, 0, 1}
	Shadow = Color{0, 0, 0, 0.45} // le fond des cadres du jeu
	Gold   = Color{0.95, 0.75, 0.2, 1}
	Red    = Color{1, 0.35, 0.3, 1}
	Green  = Color{0.5, 1, 0.5, 1}
)

// ------------------------------------------------------------------------------------------------ événements

// On écoute un événement par son nom, avec ses valeurs brutes.
func On(event string, f func(a []Val) bool) { epicube.On(event, f) }

// OnHUD : à chaque image ; c'est là qu'on dessine.
func OnHUD(f func()) {
	On("hud", func([]Val) bool {
		f()
		return true
	})
}

// OnKey : une touche enfoncée en jeu (« KeyG », « Digit1 », « F6 »...).
func OnKey(f func(key string)) {
	On("key", func(a []Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// OnMessage : un message du côté serveur de ce mod (Player.Send). Pas pour une extension.
func OnMessage(f func(name, data string)) {
	On("message", func(a []Val) bool {
		f(epicube.At(a, 0).Text(), epicube.At(a, 1).Text())
		return true
	})
}

// OnClick : un clic dans la fenêtre du mod (OpenScreen) ; bouton 0 gauche, 1 droit.
func OnClick(f func(x, y float64, button int)) {
	On("click", func(a []Val) bool {
		f(epicube.At(a, 0).Float(), epicube.At(a, 1).Float(), epicube.At(a, 2).Int())
		return true
	})
}

// OnText : du texte tapé pendant que la fenêtre du mod est ouverte.
func OnText(f func(text string)) {
	On("text", func(a []Val) bool {
		f(epicube.At(a, 0).Text())
		return true
	})
}

// OnClose : la fenêtre du mod vient d'être fermée par Échap.
func OnClose(f func()) {
	On("close", func([]Val) bool {
		f()
		return true
	})
}

// ------------------------------------------------------------------------------------------------ actions

// Send envoie un message au côté serveur de ce mod (server.OnMessage). Pas pour une extension.
func Send(name, data string) { call(epicube.OpCSend, name, data) }

// Chat écrit une ligne dans le chat du joueur, sans l'envoyer.
func Chat(text string) { call(epicube.OpCChat, text) }

// Pos rend la position du joueur.
func Pos() (x, y, z float64) {
	v := call(epicube.OpCPos)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float(), epicube.At(v, 2).Float()
}

// Sound joue un bruitage : un son du jeu, ou « mod:fichier ».
func Sound(name string, volume float64) { call(epicube.OpCSound, name, volume) }

// OpenScreen ouvre la fenêtre du mod : la souris est libérée, les clics arrivent par OnClick.
func OpenScreen() { call(epicube.OpCOpen) }

// CloseScreen ferme la fenêtre du mod.
func CloseScreen() { call(epicube.OpCClose) }

// Mouse rend la position de la souris.
func Mouse() (x, y float64) {
	v := call(epicube.OpCMouse)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// ------------------------------------------------------------------------------------------------ dessin

// Screen rend la largeur et la hauteur de l'écran, en points.
func Screen() (w, h float64) {
	v := call(epicube.OpCScreen)
	return epicube.At(v, 0).Float(), epicube.At(v, 1).Float()
}

// Text écrit à l'écran (le haut du texte en y ; une ligne fait 8 points).
func Text(x, y float64, text string, c Color) { call(epicube.OpCText, x, y, text, c.R, c.G, c.B, c.A) }

// TextSize écrit un texte plus grand (ou plus petit) : size 1 pour la taille ordinaire, de 0,5 à 4. Sa largeur
// est TextWidth(text) * size.
func TextSize(x, y, size float64, text string, c Color) {
	call(epicube.OpCText, x, y, text, c.R, c.G, c.B, c.A, size)
}

// TextWidth rend la largeur d'un texte.
func TextWidth(text string) float64 { return first(call(epicube.OpCTextWidth, text)).Float() }

// Rect peint un rectangle.
func Rect(x, y, w, h float64, c Color) { call(epicube.OpCRect, x, y, w, h, c.R, c.G, c.B, c.A) }

// Image dessine une image du dossier textures du mod, étirée dans un rectangle et teintée.
func Image(x, y, w, h float64, file string, c Color) {
	call(epicube.OpCImage, x, y, w, h, file, c.R, c.G, c.B, c.A)
}

// Icon dessine l'icône d'un objet ou d'un bloc, par son mot (« diamant », « mod:gemme »).
func Icon(x, y, size float64, item string) { call(epicube.OpCIcon, x, y, size, item) }

// IconID dessine l'icône d'un objet par son numéro (celui que rendent Held et Armor).
func IconID(x, y, size float64, id int) { call(epicube.OpCIcon, x, y, size, id) }

// Quad peint un quadrilatère : quatre coins dans l'ordre, et une couleur par coin.
func Quad(pts [4][2]float64, cols [4]Color) {
	args := make([]any, 0, 24)
	for _, p := range pts {
		args = append(args, p[0], p[1])
	}
	for _, c := range cols {
		args = append(args, c.R, c.G, c.B, c.A)
	}
	call(epicube.OpCQuad, args...)
}

// Grid peint une grille de cases en un seul appel : le coin, la taille d'une case, le nombre de colonnes, et les
// couleurs rangée après rangée. Les cases voisines de la même couleur sont fondues : c'est ainsi qu'on dessine une
// carte ou une image calculée.
func Grid(x, y, cw, ch float64, cols int, colors []Color) {
	// Les memes couleurs qu'a l'appel d'avant (une carte qui n'a pas change) : le texte deja fait resert.
	if !sameColors(colors, gridColors) {
		const hex = "0123456789abcdef"
		buf := make([]byte, 0, len(colors)*8)
		for _, c := range colors {
			for _, v := range [4]float64{c.R, c.G, c.B, c.A} {
				b := byte(min(max(v, 0), 1)*255 + 0.5)
				buf = append(buf, hex[b>>4], hex[b&15])
			}
		}
		gridColors = append(gridColors[:0], colors...)
		gridHex = string(buf)
	}
	call(epicube.OpCGrid, x, y, cw, ch, cols, gridHex)
}

// La derniere grille envoyee et son texte.
var (
	gridColors []Color
	gridHex    string
)

func sameColors(a, b []Color) bool {
	if len(a) != len(b) || len(a) == 0 {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}
