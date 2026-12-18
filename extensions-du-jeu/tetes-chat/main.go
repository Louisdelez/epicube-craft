// Têtes dans le chat : le visage de qui parle devant ses lignes du chat (Chat Heads). Le jeu le dessine, avec le
// chapeau de son apparence ; l'extension le demande à chaque image.
package main

import "github.com/Louisdelez/epicube-craft/kit-go/client"

func main() {}

func init() {
	client.Start(func() {
		client.OnHUD(client.ChatHeads)
	})
}
