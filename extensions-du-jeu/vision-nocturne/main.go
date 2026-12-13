// Vision nocturne : on voit comme en plein jour, la nuit et sous terre. La touche N l'éteint et la rallume.
package main

import "github.com/Louisdelez/epicube-craft/kit-go/client"

func main() {}

func init() {
	client.Start(func() {
		client.OnHUD(func() { client.NightVision(client.Setting("intensite")) })
	})
}
