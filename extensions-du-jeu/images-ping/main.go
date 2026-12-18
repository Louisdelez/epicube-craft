// Images par seconde et ping : en haut à gauche, les images par seconde et la latence avec le serveur ; si on le
// veut, celle de chaque joueur de la partie dessous.
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

// La couleur d'une mesure : verte si bonne, jaune si moyenne, rouge si mauvaise.
func grade(good bool, fair bool) client.Color {
	switch {
	case good:
		return client.RGBA(0.5, 1, 0.5, 1)
	case fair:
		return client.RGBA(1, 0.9, 0.4, 1)
	}
	return client.RGBA(1, 0.45, 0.4, 1)
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			// L'écran d'informations (F3) les montre déjà.
			if client.Debug() {
				return
			}
			fps, ping := client.FPS(), client.Ping()
			a := strconv.Itoa(int(fps)) + " FPS"
			b := strconv.Itoa(int(ping)) + " ms"
			wa, wb, gap := client.TextWidth(a), client.TextWidth(b), 8.0
			showPing := client.Flag("ping")
			w := wa + 8
			if showPing {
				w += gap + wb
			}
			client.Rect(2, 2, w, 12, client.Shadow)
			client.Text(6, 4, a, grade(fps >= 50, fps >= 25))
			if showPing {
				client.Rect(6+wa+gap/2, 5, 1, 6, client.White.Alpha(0.3))
				client.Text(6+wa+gap, 4, b, grade(ping <= 80, ping <= 200))
			}
			bottom := 14.0
			// Le ping des autres joueurs, sous le sien (Better Ping Display).
			if client.Flag("joueurs") {
				for _, p := range client.Players() {
					line := p.Name + "  " + strconv.Itoa(p.Ping) + " ms"
					lw := client.TextWidth(line)
					client.Rect(2, 2+bottom, lw+8, 11, client.Shadow)
					client.Text(6, 4+bottom, p.Name, client.White)
					client.Text(6+client.TextWidth(p.Name+"  "), 4+bottom, strconv.Itoa(p.Ping)+" ms", grade(p.Ping <= 80, p.Ping <= 200))
					bottom += 11
					w = max(w, lw+8)
				}
			}
			client.Reserve("haut-gauche", bottom, w+2)
		})
	})
}
