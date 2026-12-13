// Bienvenue : un petit mod en Go. Il salue les joueurs et ajoute deux commandes.
//
// Construire : ./construire.sh (ou construire.bat sous Windows), qui fait mod.wasm. Il faut Go 1.24 ou plus.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(func() {
		server.OnJoin(func(p server.Player) {
			server.Say(p.Name + " vient d'arriver, bienvenue !")
		})

		server.Command("soin", "Rend toute sa vie", func(p server.Player, args string) string {
			p.SetHealth(20)
			return "Te voilà guéri."
		})

		server.Command("horloge", "Dit l'heure du monde", func(p server.Player, args string) string {
			h := int(math.Floor(server.Time()))
			text := strconv.Itoa(h)
			if h < 10 {
				text = "0" + text
			}
			return "Il est " + text + "h"
		})
	})
}
