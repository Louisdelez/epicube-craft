// Totem (d'après Epicube : « deux équipes s'affrontent dans le but de détruire le totem adverse ») : chaque
// base a son totem, une colonne de cinq blocs (réglable). On le défend, on bâtit, on va abattre celui d'en face à
// la hache. Le dernier bloc tombe : la partie est gagnée. On revient en jeu après chaque mort.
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

func abs(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

func serveur() {
	heightOf := int(server.SettingNum("hauteur_totem", 5)) // blocs du totem
	fur := int(server.SettingNum("blocs", 32))             // blocs de fourrure à chaque retour en jeu
	server.RegisterBlock(server.Block{ID: "totem", Name: "Totem", Hardness: 3, Tool: "hache", NoDrop: true})
	// left : les blocs qui restent à chaque totem ; placed : les blocs posés par les joueurs.
	left := [2]int{heightOf, heightOf}
	placed := map[[3]int]bool{}

	base := func(g *minijeu.Game, team int) (int, int) {
		if team == 1 {
			return g.OX - 22, g.OZ
		}
		return g.OX + 22, g.OZ
	}

	kit := func(p server.Player) {
		p.Give("katana_en_pierre", 1)
		p.Give("hache_ono_en_pierre", 1)
		if fur > 0 {
			p.Give("fourrure", fur)
		}
		p.Give("arc_yumi", 1)
		p.Give("fleche", 6)
		p.Give("onigiri", 3)
	}

	game := minijeu.New(minijeu.Def{
		ID: "totem", Name: "Totem",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Rouge", "Bleue"},
		Void:         16,
		Endless:      true,
		Mode:         "survie",
		Build: func(g *minijeu.Game) {
			left, placed = [2]int{heightOf, heightOf}, map[[3]int]bool{}
			server.Fill(g.OX-22, g.OY, g.OZ-2, g.OX+22, g.OY, g.OZ+2, "pierre_de_muraille")
			server.Island(g.OX, g.OY, g.OZ, 5, "herbe")
			for team := 1; team <= 2; team++ {
				bx, bz := base(g, team)
				server.Island(bx, g.OY, bz, 6, "herbe")
				server.Fill(bx, g.OY+1, bz, bx, g.OY+heightOf, bz, "totem:totem")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			bx, bz := base(g, team)
			p.SetHome(float64(bx)+0.5, float64(g.OY)+2, float64(bz)+3.5)
			p.Teleport(float64(bx)+0.5, float64(g.OY)+1.2, float64(bz)+3.5)
			kit(p)
		},
		Death:   func(g *minijeu.Game, p server.Player, killer string) bool { return true },
		Respawn: func(g *minijeu.Game, p server.Player) { kit(p) },
		Status: func(g *minijeu.Game, p server.Player) string {
			return "totem rouge " + strconv.Itoa(left[0]) + " / " + strconv.Itoa(heightOf) + " - totem bleu " + strconv.Itoa(left[1]) + " / " + strconv.Itoa(heightOf)
		},
	})

	// Seuls se cassent les blocs posés par les joueurs, et le totem adverse.
	server.OnBreak(func(p server.Player, x, y, z int, block string) bool {
		g := game
		if g.Phase != "jeu" {
			return false
		}
		if block == "totem:totem" {
			whose := 2
			if x < g.OX {
				whose = 1
			}
			if g.Team(p) == whose {
				p.Info("C'est votre totem !")
				return false
			}
			left[whose-1]--
			n := left[whose-1]
			s := ""
			if n > 1 {
				s = "s"
			}
			server.Announce("Le totem de l'equipe " + g.TeamName(whose) + " perd un bloc (" + strconv.Itoa(n) + " restant" + s + ").")
			if n <= 0 {
				g.Win("L'equipe " + g.TeamName(3-whose) + " abat le totem adverse et remporte la partie !")
			}
			return true
		}
		k := [3]int{x, y, z}
		if placed[k] {
			delete(placed, k)
			return true
		}
		return false
	})
	server.OnPlace(func(p server.Player, x, y, z int, block string) bool {
		g := game
		if g.Phase != "jeu" || abs(x-g.OX) > 32 || abs(z-g.OZ) > 14 || y > g.OY+12 || y < g.OY-8 {
			return false
		}
		placed[[3]int{x, y, z}] = true
		return true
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
