// Mon plugin : un modèle de plugin en Go. Un plugin ne vit que sur le serveur : les joueurs n'ont rien à
// installer et ne le reçoivent pas. Il change les règles et le déroulement (accueil, chat, commandes,
// événements), mais n'ajoute ni bloc, ni objet, ni écran : c'est le rôle d'un mod.
//
// Il se range dans le dossier plugins du serveur (le dossier, ou son archive .zip). Sa configuration,
// config.json, est recopiée au premier lancement dans plugins/config/mon-plugin.json, où l'administrateur la
// change sans toucher au plugin. Construire : ./construire.sh (ou construire.bat sous Windows), qui fait
// plugin.wasm. Il faut Go 1.24 ou plus. Tout ce que l'on peut appeler est décrit dans docs/plugins.md.
package main

import (
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

// Un plugin n'a pas de main : tout se déclare dans server.Start.
func main() {}

func init() {
	server.Start(func() {
		// La configuration se lit au démarrage (et se relit à chaque lancement du serveur).
		accueil := server.ConfigText("accueil", "Bienvenue, {joueur} !")
		var interdits []string
		for _, mot := range server.ConfigList("mots_interdits") {
			interdits = append(interdits, strings.ToLower(mot))
		}
		opsSeulement := server.ConfigBool("annonce_ops_seulement", true)

		server.OnJoin(func(p server.Player) {
			p.Tell(strings.ReplaceAll(accueil, "{joueur}", p.Name))
		})

		// Rendre false : le message n'est pas diffusé.
		server.OnChat(func(p server.Player, text string) bool {
			low := strings.ToLower(text)
			for _, mot := range interdits {
				if mot != "" && strings.Contains(low, mot) {
					p.Tell("Ce mot n'est pas permis ici.")
					return false
				}
			}
			return true
		})

		server.Command("annonce", "Affiche un message au centre de l'écran de tous", func(p server.Player, args string) string {
			if opsSeulement && !p.IsOp() {
				return "Réservé aux opérateurs."
			}
			if strings.TrimSpace(args) == "" {
				return "Usage : /annonce <message>"
			}
			server.Announce(args)
			// Les autres mods et plugins peuvent l'écouter (server.OnEvent).
			server.Emit("mon-plugin:annonce", args)
			return ""
		})
	})
}
