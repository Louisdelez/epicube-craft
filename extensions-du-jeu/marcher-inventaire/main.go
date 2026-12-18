// Marcher inventaire ouvert : les touches de déplacement font encore marcher, sauter et courir quand un écran du
// jeu est ouvert (InvMove). Pas dans le chat, ni là où l'on écrit : l'enclume (le nom), et, si on le veut, la
// recherche de l'inventaire créatif.
package main

import "github.com/Louisdelez/epicube-craft/kit-go/client"

func main() {}

// Les écrans du jeu, par famille, chacune sous son interrupteur.
var familles = map[string]string{
	"inventory":   "inventaire",
	"chest":       "rangements",
	"bigchest":    "rangements",
	"dispenser":   "rangements",
	"hopper":      "rangements",
	"crafter":     "rangements",
	"table":       "ateliers",
	"furnace":     "ateliers",
	"brewing":     "ateliers",
	"enchant":     "ateliers",
	"grindstone":  "ateliers",
	"loom":        "ateliers",
	"stonecutter": "ateliers",
	"smithing":    "ateliers",
	"cartography": "ateliers",
	"beacon":      "ateliers",
	"anvil":       "enclume",
	"trade":       "marchands",
	"mount":       "montures",
	"pack":        "montures",
	"llama":       "montures",
	"camel":       "montures",
}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			kind, _ := client.Window()
			fam, ok := familles[kind]
			if !ok || !client.Flag(fam) || !client.CanAct() {
				return
			}
			// En créatif, l'inventaire a une recherche où l'on écrit : les lettres y feraient aussi marcher.
			if kind == "inventory" && client.GameMode() == 1 && !client.Flag("creatif") {
				return
			}
			client.WalkInScreens()
		})
	})
}
