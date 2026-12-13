// SheepWars (le premier jeu d'Epicube, de Likaos : « deux équipes s'affrontent avec leurs arcs, épées... et
// moutons aux effets tous plus délirants les uns que les autres ») : deux navires face à face dans le ciel.
// Chacun a un arc, un sabre, une armure, et reçoit régulièrement un mouton : un clic droit le lance.
// Rouge : explosif. Rose : soigneur. Jaune : foudre. Blanc : abordage, il vous porte sur le pont ennemi.
// Pas de seconde vie : la dernière équipe à flot gagne. (Ici le mouton va de lui-même à l'ennemi le plus proche.)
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

// Les moutons : leur objet, et leur nom.
var sheep = [][2]string{
	{"mouton_explosif", "Mouton explosif"}, {"mouton_soigneur", "Mouton soigneur"},
	{"mouton_foudre", "Mouton foudre"}, {"mouton_abordage", "Mouton d'abordage"},
}

const prefix = "sheepwars:mouton_"

// fuse est un mouton explosif lancé : où il éclatera, et dans combien de secondes.
type fuse struct {
	x, y, z float64
	left    int
}

func serveur() {
	for _, s := range sheep {
		server.RegisterItem(server.Item{ID: s[0], Name: s[1], Stack: 8})
	}
	var fuses []fuse
	every := int(server.SettingNum("mouton_secondes", 12)) // secondes entre deux moutons reçus
	arrows := int(server.SettingNum("fleches", 24))
	firstSheep := server.SettingBool("mouton_depart", true) // un mouton explosif dès le départ

	deck := func(g *minijeu.Game, team int) (int, int) {
		if team == 1 {
			return g.OX - 14, g.OZ
		}
		return g.OX + 14, g.OZ
	}

	// L'ennemi le plus proche du joueur ; ok est faux s'il n'y en a pas.
	nearestEnemy := func(g *minijeu.Game, p server.Player) (foe server.Player, ok bool) {
		x, y, z, here := p.Pos()
		best := 0.0
		for _, o := range g.Players() {
			if g.Team(o) == g.Team(p) {
				continue
			}
			ox, oy, oz, there := o.Pos()
			if here && there {
				d := (ox-x)*(ox-x) + (oy-y)*(oy-y) + (oz-z)*(oz-z)
				if !ok || d < best {
					foe, best, ok = o, d, true
				}
			}
		}
		return foe, ok
	}

	game := minijeu.New(minijeu.Def{
		ID: "sheepwars", Name: "SheepWars",
		Min:          int(server.SettingNum("joueurs_min", 2)),
		Countdown:    countdown(),
		FriendlyFire: server.SettingBool("amis_frappent", false),
		Teams:        []string{"Rouge", "Bleue"},
		Void:         16,
		Build: func(g *minijeu.Game) {
			fuses = nil
			for team := 1; team <= 2; team++ {
				dx, dz := deck(g, team)
				// Le navire : un pont, un bastingage du côté du large, un mât.
				server.Fill(dx-4, g.OY, dz-9, dx+4, g.OY, dz+9, "planches_de_hinoki")
				server.Fill(dx-3, g.OY-1, dz-7, dx+3, g.OY-1, dz+7, "planches_de_hinoki")
				out := 4
				if team == 1 {
					out = -4
				}
				server.Fill(dx+out, g.OY+1, dz-9, dx+out, g.OY+1, dz+9, "tronc_de_cedre")
				server.Fill(dx, g.OY+1, dz, dx, g.OY+7, dz, "tronc_de_cedre")
				server.Fill(dx, g.OY+4, dz-3, dx, g.OY+7, dz+3, "fourrure")
			}
		},
		Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
			dx, dz := deck(g, team)
			p.Teleport(float64(dx)+0.5, float64(g.OY)+1.2, float64(dz+(i*3)%15-7)+0.5)
			p.Give("arc_yumi", 1)
			if arrows > 0 {
				p.Give("fleche", arrows)
			}
			p.Give("katana_en_pierre", 1)
			p.Give("cuirasse_do_de_bambou", 1)
			if firstSheep {
				p.Give("sheepwars:mouton_explosif", 1)
			}
		},
		Second: func(g *minijeu.Game, clock int) {
			// Les moutons explosifs lancés arrivent à destination.
			for k := len(fuses) - 1; k >= 0; k-- {
				f := &fuses[k]
				f.left--
				if f.left <= 0 {
					server.Explode(f.x, f.y, f.z, 2.5)
					fuses = append(fuses[:k], fuses[k+1:]...)
				}
			}
			if clock%every == 0 {
				for _, p := range g.Players() {
					p.Give("sheepwars:"+sheep[g.Roll(len(sheep))-1][0], 1)
				}
			}
		},
		Status: func(g *minijeu.Game, p server.Player) string {
			return "Rouge " + strconv.Itoa(g.Mates(1)) + " - Bleue " + strconv.Itoa(g.Mates(2)) + " - mouton dans " + strconv.Itoa(every-g.Clock%every) + " s"
		},
	})

	server.OnUse(func(p server.Player, item string) bool {
		g := game
		if !strings.HasPrefix(item, prefix) {
			return true
		}
		if g.Phase != "jeu" || !g.Alive(p) || !p.Take(item, 1) {
			return false
		}
		kind := item[len(prefix):]
		foe, found := nearestEnemy(g, p)
		p.Sound("clic", 0.8)
		switch {
		case kind == "soigneur":
			for _, o := range g.Players() {
				if g.Team(o) == g.Team(p) {
					o.SetHealth(min(20, o.Health()+6))
				}
			}
			p.Info("Votre equipe est soignee.")
		case !found:
			p.Info("Aucun ennemi a portee.")
		case kind == "explosif":
			x, y, z, _ := foe.Pos()
			fuses = append(fuses, fuse{x, y, z, 2})
			foe.Info("Un mouton explosif arrive !")
		case kind == "foudre":
			foe.Damage(5)
			x, y, z, _ := foe.Pos()
			server.SoundAt("explosion", x, y, z, 0.8)
			foe.Info("La foudre vous frappe !")
		case kind == "abordage":
			dx, dz := deck(g, g.Team(foe))
			p.Teleport(float64(dx)+0.5, float64(g.OY)+1.2, float64(dz)+0.5)
			p.Info("A l'abordage !")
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
