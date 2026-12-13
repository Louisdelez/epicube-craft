// IceRunner (d'après Epicube : « créez-vous un passage vers la plateforme centrale, que votre équipe devra
// tenir jusqu'à la fin de son compteur ») : deux îles de part et d'autre d'un plateau. On bâtit un pont de
// glace, on prend le plateau : tant qu'une équipe y est la plus nombreuse, son compteur descend. À zéro,
// elle gagne. On revient en jeu après chaque mort. (Ici la glace se pose à la main : pas de boules de neige.)
package main

import (
	"math"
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
	hold := int(server.SettingNum("tenir", 60)) // secondes à tenir le plateau
	ice := int(server.SettingNum("glace", 48))  // blocs de glace à chaque retour en jeu
	left := [2]int{hold, hold}                  // le compteur de chaque équipe

	kit := func(p server.Player) {
		p.Give("glace", ice)
		p.Give("katana_en_pierre", 1)
		p.Give("onigiri", 3)
	}

	base := func(g *minijeu.Game, team int) (int, int) {
		if team == 1 {
			return g.OX - 22, g.OZ
		}
		return g.OX + 22, g.OZ
	}

	minijeu.New(minijeu.Def{
		ID: "icerunner", Name: "IceRunner",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Rouge", "Bleue"},
		Void:         18,
		Endless:      true,
		Mode:         "survie",
		Build: func(g *minijeu.Game) {
			left = [2]int{hold, hold}
			server.Island(g.OX, g.OY, g.OZ, 4, "tuiles_kawara")
			for team := 1; team <= 2; team++ {
				bx, bz := base(g, team)
				server.Island(bx, g.OY, bz, 4, "neige")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			bx, bz := base(g, team)
			p.SetHome(float64(bx)+0.5, float64(g.OY)+2, float64(bz)+0.5)
			p.Teleport(float64(bx)+0.5, float64(g.OY)+1.2, float64(bz+(i*2)%5-2)+0.5)
			kit(p)
		},
		Death:   func(g *minijeu.Game, p server.Player, killer string) bool { return true },
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Second: func(g *minijeu.Game, clock int) {
			// Qui est sur le plateau, équipe par équipe.
			var on [2]int
			for _, p := range g.Players() {
				x, y, z, ok := p.Pos()
				if ok && math.Abs(x-float64(g.OX)-0.5) <= 4.5 && math.Abs(z-float64(g.OZ)-0.5) <= 4.5 && y >= float64(g.OY)+0.5 {
					on[g.Team(p)-1]++
				}
			}
			holder := 0
			if on[0] > on[1] {
				holder = 1
			} else if on[1] > on[0] {
				holder = 2
			}
			if holder > 0 {
				left[holder-1]--
				if left[holder-1] <= 0 {
					g.Win("L'equipe " + g.TeamName(holder) + " a tenu le plateau : elle remporte IceRunner !")
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return "Rouge " + strconv.Itoa(left[0]) + " s - Bleue " + strconv.Itoa(left[1]) + " s"
		},
	})

	// On ne pose et ne casse que de la glace.
	server.OnPlace(func(p server.Player, x, y, z int, block string) bool { return block == "glace" })
	server.OnBreak(func(p server.Player, x, y, z int, block string) bool { return block == "glace" })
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
