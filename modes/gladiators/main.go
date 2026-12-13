// Gladiators : deux équipes face à face dans une arène fermée. Une manche se joue sans retour en jeu :
// l'équipe qui reste debout la remporte. Tout le monde revient à la manche suivante ; la première équipe
// à trois manches (réglable) gagne.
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
	goal := int(server.SettingNum("manches", 3)) // manches à gagner
	brk := int(server.SettingNum("pause", 4))    // secondes entre deux manches
	// wins : manches gagnées par équipe ; down : qui est tombé pendant la manche.
	var wins [2]int
	down := map[string]bool{}
	round, pause := 1, 0

	kit := func(p server.Player) {
		p.Clear()
		p.Give("katana_en_fer", 1)
		p.Give("bouclier_tate", 1)
		p.Give("casque_kabuto_de_fer", 1)
		p.Give("cuirasse_do_de_fer", 1)
		p.Give("viande_cuite", 2)
	}

	place := func(g *minijeu.Game, p server.Player, k int) {
		side := 1
		if g.Team(p) == 1 {
			side = -1
		}
		p.SetMode("aventure")
		p.SetHealth(20)
		p.Teleport(float64(g.OX+side*9)+0.5, float64(g.OY)+1.2, float64(g.OZ+(k*3)%13-6)+0.5)
		kit(p)
	}

	standing := func(g *minijeu.Game, team int) int {
		n := 0
		for _, p := range g.Players() {
			if g.Team(p) == team && !down[p.Name] {
				n++
			}
		}
		return n
	}

	minijeu.New(minijeu.Def{
		ID: "gladiators", Name: "Gladiators",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Rouge", "Bleue"},
		Endless:      true,
		Build: func(g *minijeu.Game) {
			wins, down, round, pause = [2]int{}, map[string]bool{}, 1, 0
			server.Fill(g.OX-12, g.OY, g.OZ-9, g.OX+12, g.OY, g.OZ+9, "sable")
			for _, w := range [][4]int{{-12, -9, 12, -9}, {-12, 9, 12, 9}, {-12, -9, -12, 9}, {12, -9, 12, 9}} {
				server.Fill(g.OX+w[0], g.OY+1, g.OZ+w[1], g.OX+w[2], g.OY+5, g.OZ+w[3], "pierre_de_muraille")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			p.SetHome(float64(g.OX)+0.5, float64(g.OY)+8, float64(g.OZ)+0.5)
			place(g, p, i)
		},
		Death: func(g *minijeu.Game, p server.Player, killer string) bool {
			down[p.Name] = true
			return true
		},
		// Tombé pendant la manche : on la regarde d'en haut jusqu'à la suivante.
		Respawn: func(g *minijeu.Game, p server.Player) {
			p.SetMode("spectateur")
			p.Teleport(float64(g.OX)+0.5, float64(g.OY)+8, float64(g.OZ)+0.5)
		},
		Second: func(g *minijeu.Game, clock int) {
			if pause > 0 {
				pause--
				if pause == 0 {
					down, round = map[string]bool{}, round+1
					for k, p := range g.Players() {
						place(g, p, k+1)
					}
					server.Announce("Manche " + strconv.Itoa(round) + " !")
				}
				return
			}
			a, b := standing(g, 1), standing(g, 2)
			if a > 0 && b > 0 {
				return
			}
			won := 2
			if a > 0 {
				won = 1
			}
			wins[won-1]++
			if wins[won-1] >= goal {
				g.Win("L'equipe " + g.TeamName(won) + " remporte les Gladiators " + strconv.Itoa(wins[0]) + " a " + strconv.Itoa(wins[1]) + " !")
			} else {
				server.Announce("Manche pour l'equipe " + g.TeamName(won) + " (" + strconv.Itoa(wins[0]) + " - " + strconv.Itoa(wins[1]) + ")")
				pause = brk
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return "manche " + strconv.Itoa(round) + " - Rouge " + strconv.Itoa(wins[0]) + " / Bleue " + strconv.Itoa(wins[1])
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
