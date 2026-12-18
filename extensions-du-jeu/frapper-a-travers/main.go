// Frapper à travers : l'herbe, les fleurs et les autres plantes basses n'arrêtent plus les coups portés aux
// créatures (Cut Through, SwingThrough). Le jeu le fait pour une image quand on le lui demande : l'extension le
// redemande à chacune. Un serveur qui refuse les extensions qui agissent la laisse sans effet.
package main

import "github.com/Louisdelez/epicube-craft/kit-go/client"

func main() {}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			if client.CanAct() {
				client.ThroughPlants()
			}
		})
	})
}
