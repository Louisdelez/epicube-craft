// Le programme des essais du jeu (cargo test) : un mod, ou un plugin, dont le comportement se choisit par la
// clé « essai » de son config.json. Il passe par toutes les fonctions du kit que les essais vérifient.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go"
	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

// Ce que calcule le rôle « calcul » (gardé pour que le calcul ne soit pas retiré).
var sink uint64

// refused : l'appel a été refusé par le jeu ; rend son message.
func refused(f func()) (msg string) {
	defer func() {
		if r := recover(); r != nil {
			if e, ok := r.(epicube.Failure); ok {
				msg = string(e)
			} else {
				panic(r)
			}
		}
	}()
	f()
	return ""
}

func init() {
	server.Start(func() {
		role := server.ConfigText("essai", "")
		// « calcul:N » : chaque tick fait N milliers de tours de calcul sans rendre la main.
		if k, ok := strings.CutPrefix(role, "calcul:"); ok {
			n, _ := strconv.Atoi(k)
			server.OnTick(func() {
				for i := 0; i < n*1000; i++ {
					sink = sink*31 + uint64(i)
				}
			})
			return
		}
		switch role {
		case "evenements":
			evenements()
		case "boucle":
			// Un script qui ne rend jamais la main, et une commande qui panique.
			server.OnTick(func() {
				for {
				}
			})
			server.Command("boum", "", func(server.Player, string) string { panic("aie") })
		case "curieux":
			// Un script ne peut pas sortir de son bac à sable : ni fichiers, ni variables du système.
			if _, err := os.ReadFile("/etc/hosts"); err == nil {
				panic("le script lit les fichiers")
			}
			if os.Getenv("HOME") != "" || len(os.Args) > 1 {
				panic("le script voit le système")
			}
		case "objets":
			objets()
		case "creatures":
			creatures()
		case "monde":
			monde()
		case "bus":
			// Lance un événement à tous les mods et plugins.
			server.Command("crier", "", func(p server.Player, args string) string {
				server.Emit("essai:cri", p.Name+" "+args)
				return ""
			})
		case "plugin":
			plugin()
		}
	})

	client.Start(func() {
		seen := "rien"
		client.OnMessage(func(name, data string) { seen = name + ":" + data })
		client.OnKey(func(key string) { client.Send("touche", key) })
		client.OnHUD(func() {
			w, _ := client.Screen()
			client.Rect(0, 0, w, 10, client.Black.Alpha(0.5))
			client.Text(2, 1, seen, client.White)
			if _, y, _ := client.Pos(); y == 70 {
				client.Chat("en haut")
			}
		})
	})
}

func evenements() {
	rubis := server.RegisterBlock(server.Block{ID: "rubis", Name: "Bloc de rubis", Texture: "rubis.png", Hardness: 2, Light: 9, Tool: "pioche"})
	server.OnJoin(func(p server.Player) { p.Tell("Bienvenue " + p.Name) })
	server.OnChat(func(p server.Player, text string) bool { return text != "secret" })
	server.OnBreak(func(p server.Player, x, y, z int, block string) bool { return block != "pierre" })
	server.OnMessage(func(p server.Player, name, data string) { p.Send("echo", name+"="+data) })
	server.Command("rubis", "Donne un bloc de rubis", func(p server.Player, args string) string {
		p.Give(rubis, 3)
		server.SetBlock(8, 100, 8, rubis)
		server.StoreSet("dernier", p.Name)
		return "ok " + args + " " + server.BlockAt(8, 100, 8)
	})
}

func objets() {
	server.RegisterBlock(server.Block{ID: "minerai", Name: "Minerai de rubis", Texture: "a.png", Hardness: 3, Tool: "pioche", Drop: "gemme"})
	gemme := server.RegisterItem(server.Item{ID: "gemme", Name: "Rubis", Texture: "a.png", Stack: 16})
	pioche := server.RegisterItem(server.Item{ID: "pioche", Name: "Pioche de rubis", Texture: "a.png", Durability: 900, Tool: "pioche", Tier: 3})
	server.RegisterItem(server.Item{ID: "tarte", Name: "Tarte", Texture: "a.png", Food: 6, Saturation: 4})
	server.RegisterItem(server.Item{ID: "epee", Name: "Lame de rubis", Texture: "a.png", Durability: 500, Damage: 11})
	server.Shaped(pioche, 1, []string{"GGG", " B ", " B "}, map[rune]string{'G': gemme, 'B': "baton"})
	server.Shaped("essai:gemme", 4, []string{"M"}, map[rune]string{'M': "minerai"})
	server.Smelt("minerai", "gemme")
	server.AddOre(server.Ore{Block: "minerai", Veins: 20, Size: 8, MinY: 5, MaxY: 60})
	server.OnUse(func(p server.Player, item string) bool {
		if item == "essai:tarte" {
			p.Tell("miam")
			return false
		}
		return true
	})
	server.OnInteract(func(p server.Player, x, y, z int, block string) bool {
		if block == "essai:minerai" {
			p.Tell("joli")
			return false
		}
		return true
	})
	server.OnMobDeath(func(mob string, x, y, z float64) { server.Say("fin de " + mob) })
	server.Command("sac", "", func(p server.Player, args string) string {
		before := p.Count(gemme)
		took := p.Take(gemme, 2)
		return strconv.Itoa(before) + " " + strconv.FormatBool(took) + " " + strconv.Itoa(p.Count(gemme)) + " " + p.Held()
	})
}

func creatures() {
	server.RegisterItem(server.Item{ID: "coeur", Name: "Coeur de golem", Texture: "a.png"})
	golem := server.RegisterMob(server.Mob{ID: "golem", Name: "Golem", Base: "oni", Health: 60, Damage: 8, Scale: 1.5,
		Color: [3]float64{0.5, 0.5, 1}, Loot: []server.Loot{{Item: "coeur", Min: 2, Max: 2}}})
	server.RegisterMob(server.Mob{ID: "cerf-blanc", Base: "cerf", Rarity: 1})
	server.OnMobDeath(func(mob string, x, y, z float64) { server.Say("mort : " + mob) })
	server.Command("golem", "", func(p server.Player, args string) string {
		x, y, z, _ := p.Pos()
		return strconv.FormatBool(server.Spawn(golem, x, y, z))
	})
}

// Un plugin : il change les règles et le déroulement, sans contenu ni écran.
// Un monde plat à trois couches, sans jour ni lit, avec son minerai ; une commande y mène et en revient.
func monde() {
	rubis := server.RegisterBlock(server.Block{ID: "rubis", Name: "Bloc de rubis", Texture: "a.png", Hardness: 2})
	plaine := server.RegisterWorld(server.World{
		ID: "plaine", Name: "Plaine rouge", NoDay: true, NoWeather: true, NoBeds: true,
		Layers: []server.Layer{{Block: "roche_mere"}, {Block: "pierre", Thickness: 30}, {Block: rubis}},
	})
	server.Command("plaine", "", func(p server.Player, args string) string {
		if args == "retour" {
			return fmt.Sprint(p.Travel("surface"), " ", p.World())
		}
		return fmt.Sprint(p.TravelTo("plaine", 8.5, 40, 8.5), " ", p.World() == plaine)
	})
}

func plugin() {
	block := refused(func() { server.RegisterBlock(server.Block{ID: "interdit"}) })
	server.OnJoin(func(p server.Player) {
		send := refused(func() { p.Send("a", "b") })
		p.Tell("bloc refusé : " + strconv.FormatBool(block != "") + ", écran refusé : " + strconv.FormatBool(send != ""))
		p.Tell("salut : " + server.ConfigText("salut", "?") + ", op : " + strconv.FormatBool(p.IsOp()))
	})
	server.OnEvent("essai:cri", func(data, from string) { server.Say("entendu « " + data + " » de " + from) })
	server.Command("quelversion", "", func(p server.Player, args string) string {
		v, ok := server.Loaded("crieur")
		return "crieur " + v + " " + strconv.FormatBool(ok)
	})
}
