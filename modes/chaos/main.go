// Chaos : une arène, un équipement de départ, et toutes les quinze secondes (réglable) un événement qui tombe sur
// tout le monde : armes, échange de places, explosion, soin, coup de froid... Le dernier en vie gagne.
package main

import (
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/minijeu"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

// event est un événement : ce qui est annoncé, et ce qu'il fait.
type event struct {
	text string
	run  func(g *minijeu.Game)
}

func serveur() {
	events := []event{
		{"Pluie d'armes : chacun recoit une arme.", func(g *minijeu.Game) {
			arms := []string{"katana_en_fer", "hache_ono_en_pierre", "naginata", "dague_tanto", "massue_tetsubo", "lance_yari"}
			for _, p := range g.Players() {
				p.Give(arms[g.Roll(len(arms))-1], 1)
			}
		}},
		{"Echange : tout le monde change de place !", func(g *minijeu.Game) {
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
					p.Teleport(to.x, to.y, to.z)
				}
			}
		}},
		{"Explosion au centre !", func(g *minijeu.Game) {
			server.Explode(float64(g.OX)+0.5, float64(g.OY)+2, float64(g.OZ)+0.5, 3)
		}},
		{"Soin : tout le monde retrouve sa vie.", func(g *minijeu.Game) {
			for _, p := range g.Players() {
				p.SetHealth(20)
			}
		}},
		{"Coup de froid : deux coeurs en moins.", func(g *minijeu.Game) {
			for _, p := range g.Players() {
				p.Damage(4)
			}
		}},
		{"Archers : un arc et des fleches pour tous.", func(g *minijeu.Game) {
			for _, p := range g.Players() {
				p.Give("arc_yumi", 1)
				p.Give("fleche", 6)
			}
		}},
		{"Cuirasses : une armure de fer pour tous.", func(g *minijeu.Game) {
			for _, p := range g.Players() {
				p.Give("cuirasse_do_de_fer", 1)
			}
		}},
		{"Festin : de quoi manger.", func(g *minijeu.Game) {
			for _, p := range g.Players() {
				p.Give("viande_cuite", 3)
			}
		}},
	}

	// Toutes les combien de secondes tombe un événement.
	every := int(server.SettingNum("intervalle", 15))
	// L'hôte peut retirer les événements qui blessent (explosion, coup de froid).
	if !server.SettingBool("evenements_degats", true) {
		kept := events[:0]
		for _, e := range events {
			if !strings.HasPrefix(e.text, "Explosion") && !strings.HasPrefix(e.text, "Coup de froid") {
				kept = append(kept, e)
			}
		}
		events = kept
	}

	minijeu.New(minijeu.Def{
		ID: "chaos", Name: "Chaos",
		Min:       int(server.SettingNum("joueurs_min", 2)),
		Countdown: countdown(),
		Build: func(g *minijeu.Game) {
			server.Fill(g.OX-12, g.OY, g.OZ-12, g.OX+12, g.OY, g.OZ+12, "tuiles_kawara")
			for _, w := range [][4]int{{-12, -12, 12, -12}, {-12, 12, 12, 12}, {-12, -12, -12, 12}, {12, -12, 12, 12}} {
				server.Fill(g.OX+w[0], g.OY+1, g.OZ+w[1], g.OX+w[2], g.OY+4, g.OZ+w[3], "obsidienne")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 9)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			p.Give("bokken", 1)
			p.Give("onigiri", 3)
		},
		Second: func(g *minijeu.Game, clock int) {
			if clock%every != 0 {
				return
			}
			e := events[g.Roll(len(events))-1]
			server.Announce(e.text)
			e.run(g)
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return strconv.Itoa(g.Count) + " en vie - evenement dans " + strconv.Itoa(every-g.Clock%every) + " s"
		},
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
