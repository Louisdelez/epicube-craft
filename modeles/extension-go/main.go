// Une extension : elle dessine par-dessus le jeu, chez vous seulement. Le serveur n'en sait rien ; elle marche
// dans toutes les parties, en solo comme en ligne.
//
// Modifiez ce fichier, lancez construire.sh (ou construire.bat sous Windows) pour refaire extension.wasm, puis
// Paramètres -> Extensions -> Recharger (ou relancez la partie). Il faut Go (https://go.dev/dl/), version 1.24
// ou plus. Tout ce que l'on peut appeler est décrit dans docs/extensions.md.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// Une extension n'a pas de main : tout se déclare dans client.Start.
func main() {}

func two(v int) string {
	if v < 10 {
		return "0" + strconv.Itoa(v)
	}
	return strconv.Itoa(v)
}

func init() {
	client.Start(func() {
		// L'événement « hud » arrive à chaque image : on y dessine.
		client.OnHUD(func() {
			_, h := client.Screen()
			// L'heure du jeu, en bas à gauche, au-dessus du chat.
			t := client.GameTime()
			text := two(int(t)) + ":" + two(int(math.Mod(t, 1)*60))
			// Un réglage de l'extension (la roue à côté de son interrupteur), déclaré dans extension.json.
			if client.Flag("secondes") {
				text += ":" + two(int(math.Mod(t*3600, 60)))
			}
			client.Rect(2, h-44, client.TextWidth(text)+6, 11, client.Shadow)
			client.Text(5, h-42, text, client.RGBA(1, 0.92, 0.7, 1))
		})

		// Une touche enfoncée en jeu : son nom (« KeyK », « Digit1 », « F7 »...).
		client.OnKey(func(key string) {
			if key == "KeyK" {
				hp, maxHP := client.Health()
				client.Chat("Il me reste " + strconv.Itoa(int(hp)) + " points de vie sur " + strconv.Itoa(int(maxHP)) + ".")
			}
		})
	})
}
