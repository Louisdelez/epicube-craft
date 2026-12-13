// Barre de vie : la vie sous le viseur, et un avertissement quand l'outil tenu est presque usé.
//
// Construire : ./construire.sh (ou construire.bat sous Windows), qui fait extension.wasm. Il faut Go 1.24 ou plus.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

func init() {
	client.Start(func() {
		// L'avertissement d'usure : le réglage de l'extension (sa roue), et la touche J pour la partie en cours.
		hidden := false

		client.OnHUD(func() {
			w, h := client.Screen()
			hp, maxHP := client.Health()
			k := math.Max(0, math.Min(1, hp/maxHP))

			// La barre, sous le viseur.
			x, y, l := w/2-20, h/2+14, 40.0
			client.Rect(x-1, y-1, l+2, 5, client.Black.Alpha(0.6))
			client.Rect(x, y, l*k, 3, client.RGBA(1-k, 0.2+0.7*k, 0.2, 0.9))
			text := strconv.Itoa(int(hp+0.5)) + " / " + strconv.Itoa(int(maxHP))
			client.Text(w/2-client.TextWidth(text)/2, y+6, text, client.White.Alpha(0.8))

			// L'outil tenu : son icône et un avertissement quand il lui reste moins de 10 %.
			it, ok := client.Held()
			if !client.Flag("alerte") || hidden || !ok || it.MaxWear == 0 || float64(it.Wear) >= float64(it.MaxWear)*0.1 {
				return
			}
			msg := it.Name + " va casser : " + strconv.Itoa(it.Wear) + " coups"
			tw := client.TextWidth(msg)
			mx := w/2 - tw/2
			client.Rect(mx-22, h-92, tw+26, 18, client.RGBA(0.4, 0, 0, 0.6))
			client.IconID(mx-20, h-91, 16, it.ID)
			client.Text(mx, h-87, msg, client.RGBA(1, 0.6, 0.5, 1))
		})

		// La touche J montre ou cache l'avertissement.
		client.OnKey(func(key string) {
			if key != "KeyJ" {
				return
			}
			hidden = !hidden
			if hidden {
				client.Chat("Avertissement d'usure : non")
			} else {
				client.Chat("Avertissement d'usure : oui")
			}
		})
	})
}
