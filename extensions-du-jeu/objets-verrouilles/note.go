// Un mot montré quelques secondes au joueur.
package main

import "github.com/Louisdelez/epicube-craft/kit-go/client"

// ------------------------------------------------------------------------------------------------ un mot

var (
	note     string
	noteLeft float64 // ses secondes qui restent
)

// dire montre un mot quelques secondes : au-dessus de l'écran du jeu ouvert, sinon en haut de l'écran.
func dire(t string) { note, noteLeft = t, 2.5 }

// noteTick : dans OnTick.
func noteTick() {
	if noteLeft > 0 {
		noteLeft -= 0.05
	}
}

// montrerNote : dans OnWindowDraw (window vrai) et dans OnHUD (sans écran du jeu).
func montrerNote(window bool) {
	if noteLeft <= 0 || note == "" {
		return
	}
	w, h := client.Screen()
	x, y := w/2, h*0.22
	if window {
		top, left, right := 1e9, 1e9, -1e9
		for _, s := range client.Slots() {
			top = min(top, s.Y)
			left = min(left, s.X)
			right = max(right, s.X+s.Size)
		}
		if top == 1e9 {
			return
		}
		x, y = (left+right)/2, top-34
		if y < 2 {
			y = 2
		}
	}
	a := min(1, noteLeft/0.4)
	tw := client.TextWidth(note)
	client.Rect(x-tw/2-4, y-3, tw+8, 14, client.Black.Alpha(0.7*a))
	client.Text(x-tw/2, y, note, client.White.Alpha(a))
}
