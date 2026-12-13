// Survivor (d'après le jeu d'Unreal852 sur Epicube, réadaptation du mode Zombie de Black Ops 2) : tous
// ensemble dans une arène, contre des manches d'oni de plus en plus nombreuses. Qui tombe revient à la
// manche suivante, si quelqu'un a tenu jusque-là. Dix manches (réglable), et c'est gagné ; tout le monde à terre,
// c'est perdu.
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
	waves := int(server.SettingNum("manches", 10))         // manches à tenir pour gagner
	brk := int(server.SettingNum("pause", 8))              // secondes entre deux manches
	oniFirst := int(server.SettingNum("oni_depart", 3))    // oni de base à chaque manche
	oniMore := int(server.SettingNum("oni_par_manche", 2)) // oni en plus par manche
	wave, remaining, pause := 0, 0, 5
	down := map[string]bool{} // qui est à terre

	kit := func(p server.Player) {
		p.Give("katana_en_pierre", 1)
		p.Give("arc_yumi", 1)
		p.Give("fleche", 16)
		p.Give("onigiri", 4)
	}

	sendWave := func(g *minijeu.Game) {
		wave++
		n := oniFirst + wave*oniMore
		remaining = n
		for k := 1; k <= n; k++ {
			a := float64(k) / float64(n) * 2 * math.Pi
			server.Spawn("oni", float64(g.OX)+math.Cos(a)*11+0.5, float64(g.OY)+1.5, float64(g.OZ)+math.Sin(a)*11+0.5)
		}
		server.Announce("Manche " + strconv.Itoa(wave) + " : " + strconv.Itoa(n) + " oni !")
		// Ceux qui étaient à terre reviennent, et tout le monde reçoit de quoi tenir.
		for _, p := range g.Players() {
			if down[p.Name] {
				delete(down, p.Name)
				p.SetMode("aventure")
				p.SetHealth(20)
				p.Teleport(float64(g.OX)+0.5, float64(g.OY)+1.2, float64(g.OZ)+0.5)
				kit(p)
			}
			p.Give("fleche", 6)
			p.Give("onigiri", 1)
			switch wave {
			case 3:
				p.Give("katana_en_fer", 1)
			case 5:
				p.Give("cuirasse_do_de_fer", 1)
			case 7:
				p.Give("casque_kabuto_de_fer", 1)
			}
		}
	}

	game := minijeu.New(minijeu.Def{
		ID: "survivor", Name: "Survivor",
		Min:       int(server.SettingNum("joueurs_min", 1)),
		Countdown: countdown(),
		NoPvP:     true,
		Endless:   true,
		Build: func(g *minijeu.Game) {
			wave, remaining, pause, down = 0, 0, 5, map[string]bool{}
			server.Fill(g.OX-14, g.OY, g.OZ-14, g.OX+14, g.OY, g.OZ+14, "pierre_de_muraille")
			for _, w := range [][4]int{{-14, -14, 14, -14}, {-14, 14, 14, 14}, {-14, -14, -14, 14}, {14, -14, 14, 14}} {
				server.Fill(g.OX+w[0], g.OY+1, g.OZ+w[1], g.OX+w[2], g.OY+5, g.OZ+w[3], "obsidienne")
			}
			server.Fill(g.OX-1, g.OY+1, g.OZ-1, g.OX+1, g.OY+1, g.OZ+1, "tuiles_kawara")
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			x, z := g.Ring(i, 3)
			p.SetHome(float64(g.OX)+0.5, float64(g.OY)+8, float64(g.OZ)+0.5)
			p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
			kit(p)
		},
		Start: func(g *minijeu.Game) { server.SetTime(23) },
		Death: func(g *minijeu.Game, p server.Player, killer string) bool {
			down[p.Name] = true
			return true
		},
		Respawn: func(g *minijeu.Game, p server.Player) {
			p.SetMode("spectateur")
			p.Teleport(float64(g.OX)+0.5, float64(g.OY)+8, float64(g.OZ)+0.5)
		},
		Second: func(g *minijeu.Game, clock int) {
			up := 0
			for _, p := range g.Players() {
				if !down[p.Name] {
					up++
				}
			}
			if up == 0 {
				g.Win("Les oni ont eu raison de vous a la manche " + strconv.Itoa(wave) + ".")
				return
			}
			if remaining > 0 {
				return
			}
			if wave >= waves {
				g.Win(strconv.Itoa(waves) + " manches tenues : vous avez repousse les oni !")
				return
			}
			pause--
			if pause <= 0 {
				sendWave(g)
				pause = brk
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return "manche " + strconv.Itoa(wave) + " / " + strconv.Itoa(waves) + " - " + strconv.Itoa(max(0, remaining)) + " oni"
		},
	})

	server.OnMobDeath(func(mob string, x, y, z float64) {
		if game.Phase == "jeu" {
			remaining--
		}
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
