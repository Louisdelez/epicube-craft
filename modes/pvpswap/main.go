// PvPSwap (second jeu d'Epicube, de Trifcan, inspiré du Death Swap de SethBling : « le terrain se compose de
// différents modules où les joueurs sont régulièrement interchangés ») : chacun commence sur son île, avec du
// bois, de la pierre, du minerai et un coffre. On s'équipe comme on peut ; toutes les quarante secondes (réglable)
// tout le monde change d'île. Chaque adversaire vaincu laisse sa tête : s'en servir rend trois cœurs. Tomber dans
// le vide tue. Le dernier debout gagne.
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/minijeu"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

func serveur() {
	swap := int(server.SettingNum("echange", 40))   // secondes entre deux échanges
	heads := server.SettingBool("tete_tombe", true) // un vaincu laisse sa tête
	heal := server.SettingNum("soin_tete", 6)       // points de vie rendus par une tête
	server.RegisterItem(server.Item{ID: "tete", Name: "Tete de joueur", Stack: 16})

	// module bâtit l'île du joueur numéro i : un arbre, un rocher avec son minerai, un établi, un four, un coffre.
	module := func(g *minijeu.Game, i int) (int, int) {
		x, z := g.Ring(i, 26)
		server.Island(x, g.OY, z, 5, "herbe")
		server.Fill(x-3, g.OY+1, z-3, x-3, g.OY+4, z-3, "tronc_de_cedre")
		server.Fill(x-4, g.OY+5, z-4, x-2, g.OY+6, z-2, "feuilles")
		server.Fill(x+2, g.OY+1, z+2, x+4, g.OY+2, z+4, "pierre")
		server.SetBlock(x+3, g.OY+1, z+3, "minerai_de_fer")
		server.SetBlock(x+4, g.OY+2, z+3, "minerai_de_fer")
		server.SetBlock(x+2, g.OY+1, z+4, "minerai_de_charbon")
		server.SetBlock(x+3, g.OY+3, z+3, "etabli")
		server.SetBlock(x+2, g.OY+3, z+3, "fourneau_kamado")
		loot := []struct {
			item string
			n    int
		}{{"pomme", 2}, {"baton", 4}, {"fleche", 6}, {"cuir", 3}, {"lingot_de_fer", 2}, {"planches_de_hinoki", 12}}
		for range 3 {
			l := loot[g.Roll(len(loot))-1]
			server.Chest(x-2, g.OY+1, z+3, l.item, l.n)
		}
		return x, z
	}

	minijeu.New(minijeu.Def{
		ID: "pvpswap", Name: "PvPSwap",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Void:      20,
		Mode:      "survie",
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := module(g, i)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			p.Give("bokken", 1)
			p.Give("pioche_en_bois", 1)
			p.Give("onigiri", 4)
		},
		Death: func(g *minijeu.Game, p server.Player, killer string) bool {
			if x, y, z, ok := p.Pos(); ok && heads {
				server.DropItem("pvpswap:tete", 1, x, y+1, z)
			}
			return false
		},
		Second: func(g *minijeu.Game, clock int) {
			if swap-clock%swap == 5 {
				server.Announce("Echange dans 5 secondes !")
			}
			if clock%swap != 0 {
				return
			}
			// Tout le monde prend la place du suivant.
			type spot struct {
				x, y, z float64
				ok      bool
			}
			list := g.Players()
			at := make([]spot, len(list))
			for i, p := range list {
				x, y, z, ok := p.Pos()
				at[i] = spot{x, y, z, ok}
			}
			for i, p := range list {
				if to := at[(i+1)%len(list)]; to.ok {
					p.Teleport(to.x, to.y+0.2, to.z)
				}
			}
			server.Announce("Echange !")
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return strconv.Itoa(g.Count) + " en vie - echange dans " + strconv.Itoa(swap-g.Clock%swap) + " s"
		},
	})

	// Une tête se mange : elle rend de la vie.
	server.OnUse(func(p server.Player, item string) bool {
		if item != "pvpswap:tete" {
			return true
		}
		if p.Take(item, 1) {
			p.SetHealth(min(20, p.Health()+heal))
			p.Sound("mange", 0.9)
		}
		return false
	})
}

// countdown lit le compte à rebours choisi par l'hôte. Zéro (partir aussitôt) devient une seconde : la base des
// mini-jeux prend zéro pour « par défaut », et une seconde part au même moment.
func countdown() int { return max(1, int(server.SettingNum("compte_a_rebours", 15))) }

// L'état de la partie, en haut au milieu de l'écran.
func ecran() {
	text := ""
	client.OnMessage(func(name, data string) {
		if name == "etat" {
			text = data
		}
	})
	client.OnHUD(func() {
		if text == "" {
			return
		}
		w, _ := client.Screen()
		tw := client.TextWidth(text)
		client.Rect((w-tw)/2-5, 4, tw+10, 13, client.RGBA(0, 0, 0, 0.55))
		client.Text((w-tw)/2, 7, text, client.RGBA(1, 0.86, 0.36, 1))
	})
}
