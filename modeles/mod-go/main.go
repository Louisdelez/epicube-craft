// Mon mod : un modèle de mod en Go, ses deux côtés dans un seul programme.
//
//   - côté serveur (server.Start) : un minerai d'ambre semé dans le monde, sa gemme, une recette, une cuisson, une
//     commande, et le compte des minerais cassés par chaque joueur, gardé avec le monde ;
//   - côté écran (client.Start) : ce compte affiché en haut à gauche, chez chaque joueur.
//
// Le serveur envoie le mod (mod.json, mod.wasm, textures, sons) aux joueurs qui le rejoignent : ils n'ont rien à
// installer. Construire : ./construire.sh (ou construire.bat sous Windows), qui fait mod.wasm. Il faut Go 1.24 ou
// plus. Tout ce que l'on peut appeler est décrit dans docs/mods.md.
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

// Un mod n'a pas de main : tout se déclare dans server.Start et client.Start.
func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

// ------------------------------------------------------------------------------------------------ serveur

func serveur() {
	// Le contenu se déclare au démarrage. Les noms deviennent « mon-mod:minerai », « mon-mod:ambre ».
	minerai := server.RegisterBlock(server.Block{ID: "minerai", Name: "Minerai d'ambre", Hardness: 3, Tool: "pioche", Drop: "ambre"})
	ambre := server.RegisterItem(server.Item{ID: "ambre", Name: "Ambre", Texture: "ambre.png"})
	server.Shaped("torche", 4, []string{"A", "B"}, map[rune]string{'A': ambre, 'B': "baton"})
	server.Smelt(minerai, ambre)
	server.AddOre(server.Ore{Block: minerai, Veins: 6, Size: 5, MinY: 8, MaxY: 70})

	// Chaque minerai cassé est compté, gardé avec le monde, et montré à l'écran du joueur.
	server.OnBreak(func(p server.Player, x, y, z int, block string) bool {
		if block != minerai {
			return true
		}
		n := compte(p) + 1
		server.StoreSet("mines:"+p.Name, strconv.Itoa(n))
		p.Send("mines", strconv.Itoa(n))
		// Un réglage que l'hôte choisit (mod.json, « reglages ») : de l'ambre en plus.
		if bonus := int(server.SettingNum("recompense", 0)); bonus > 0 {
			p.Give(ambre, bonus)
		}
		return true
	})

	// À son arrivée, le joueur retrouve son compte à l'écran.
	server.OnJoin(func(p server.Player) {
		p.Send("mines", strconv.Itoa(compte(p)))
	})

	server.Command("ambre", "Dit combien de minerais d'ambre vous avez cassés", func(p server.Player, args string) string {
		return strconv.Itoa(compte(p)) + " minerais d'ambre cassés."
	})
}

// compte rend le nombre de minerais cassés par ce joueur.
func compte(p server.Player) int {
	v, _ := server.StoreGet("mines:" + p.Name)
	n, _ := strconv.Atoi(v)
	return n
}

// ------------------------------------------------------------------------------------------------ écran

func ecran() {
	mines := 0
	// Les messages du côté serveur (Player.Send).
	client.OnMessage(func(name, data string) {
		if name == "mines" {
			mines, _ = strconv.Atoi(data)
		}
	})
	// À chaque image : l'icône de l'ambre et le compte, en haut à gauche, sous le compteur d'images.
	client.OnHUD(func() {
		if mines == 0 {
			return
		}
		text := strconv.Itoa(mines)
		client.Rect(2, 18, client.TextWidth(text)+22, 14, client.Shadow)
		client.Icon(4, 19, 12, "mon-mod:ambre")
		client.Text(19, 21, text, client.Gold)
	})
}
