// UHC Run : l'UHC en accéléré. Les règles sont celles de l'UHC (la vie ne remonte pas toute seule, pomme dorée et
// tête pour se soigner, zone qui rétrécit), mais tout va plus vite : on part avec des outils de fer, le combat
// s'ouvre après une minute, et la zone, plus petite, se referme en cinq minutes.
package main

import (
	"math"
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go"
	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

const (
	id    = "uhcrun"  // l'identifiant du mode, devant ses objets (« uhcrun:tete »)
	title = "UHC Run" // son nom, dans les messages
)

// Réglages de l'hôte, lus au démarrage.
var (
	minPlayers int     // joueurs qu'il faut pour lancer
	countdown  int     // secondes entre « assez de joueurs » et le départ
	grace      int     // secondes sans combat entre joueurs, au début
	zoneStart  int     // demi-côté de la zone au départ, en blocs
	zoneEnd    int     // demi-côté de la zone à la fin
	shrink     int     // secondes que met la zone à rétrécir
	sting      float64 // vie perdue par seconde hors de la zone (le double à la mort subite)
	kit        string  // ce que chacun reçoit au départ : aucun, nourriture ou fer
	regen      bool    // la vie remonte-t-elle toute seule ?
	healApple  float64 // vie rendue par la pomme dorée (deux points = un cœur)
	healHead   float64 // vie rendue par la tête d'un vaincu
	headDrops  bool    // le vaincu laisse-t-il sa tête ?
	craftApple bool    // la pomme dorée se fabrique-t-elle ?
)

// État de la partie.
var (
	phase        = "attente" // attente, jeu, fin
	clock, ticks int
	wait         int
	cx, cz       int // centre de la zone
	alive        = map[string]bool{}
	count        int
	kills        = map[string]int{}
	startedWith  int
)

func zone() float64 {
	k := math.Min(1, math.Max(0, float64(clock-grace)/float64(shrink)))
	return float64(zoneStart) + float64(zoneEnd-zoneStart)*k
}

// clockText écrit des secondes en minutes : « 3:07 ».
func clockText(s int) string {
	sec := itoa(s % 60)
	if len(sec) < 2 {
		sec = "0" + sec
	}
	return itoa(s/60) + ":" + sec
}

func plural(n int, word string) string {
	if n > 1 {
		return word + "s"
	}
	return word
}

func status(p server.Player) string {
	switch phase {
	case "attente":
		n := len(server.Players())
		if n < minPlayers {
			return title + " - en attente de joueurs (" + itoa(n) + "/" + itoa(minPlayers) + ")"
		}
		return title + " - depart dans " + itoa(wait) + " s"
	case "jeu":
		text := title + " " + clockText(clock) + " - " + itoa(count) + " en vie - zone " + floor(zone()) + " blocs"
		if clock < grace {
			text += " - combat dans " + itoa(grace-clock) + " s"
		}
		if x, _, z, ok := p.Pos(); ok && alive[p.Name] {
			// À quelle distance du bord de la zone se trouve le joueur.
			edge := floor(zone() - math.Max(math.Abs(x-float64(cx)), math.Abs(z-float64(cz))))
			k := kills[p.Name]
			text += " - bord a " + edge + " - " + itoa(k) + " " + plural(k, "victoire")
		}
		return text
	}
	return title + " - partie terminee"
}

func start() {
	list := server.Players()
	if len(list) == 0 {
		return
	}
	x, _, z, _ := list[0].Pos()
	cx, cz = int(math.Floor(x)), int(math.Floor(z))
	alive, count, kills = map[string]bool{}, 0, map[string]int{}
	for i, p := range list {
		// Les joueurs sont répartis en cercle, loin les uns des autres.
		a := float64(i) / float64(len(list)) * 2 * math.Pi
		px := cx + int(math.Floor(math.Cos(a)*float64(zoneStart)*0.7))
		pz := cz + int(math.Floor(math.Sin(a)*float64(zoneStart)*0.7))
		py := top(px, pz, 150)
		p.Clear()
		p.SetMode("survie")
		p.SetHealth(20)
		p.SetHunger(20)
		p.Teleport(float64(px)+0.5, float64(py)+1.5, float64(pz)+0.5)
		// Équipement de départ, au choix de l'hôte (d'ordinaire, tout va plus vite : on part avec des outils de fer
		// et de quoi manger).
		switch kit {
		case "nourriture":
			p.Give("onigiri", 3)
		case "fer":
			p.Give("pioche_en_fer", 1)
			p.Give("hache_ono_en_fer", 1)
			p.Give("pelle_en_fer", 1)
			p.Give("viande_cuite", 8)
			p.Give("pomme", 2)
		}
		alive[p.Name] = true
		count++
	}
	startedWith = count
	phase, clock = "jeu", 0
	server.SetTime(7)
	server.Announce(title + " : c'est parti ! Combat dans " + itoa(grace) + " secondes.")
	if !regen {
		server.Say("La vie ne remonte pas toute seule : seules la pomme doree et la tete d'un adversaire la rendent.")
	}
	server.Say("La zone fait " + itoa(zoneStart) + " blocs autour de " + itoa(cx) + ", " + itoa(cz) + " et va retrecir jusqu'a " + itoa(zoneEnd) + ".")
}

func finish() {
	phase = "fin"
	server.SetRule("pvp", false)
	winner := ""
	for name := range alive {
		winner = name
	}
	if winner != "" {
		n := kills[winner]
		server.Announce(winner + " remporte l'" + title + " !")
		server.Say(winner + " remporte l'" + title + " avec " + itoa(n) + " " + plural(n, "victoire") + " !")
	} else {
		server.Announce(title + " termine : personne n'a survecu.")
	}
}

func out(name, why string) {
	if phase == "jeu" && alive[name] {
		delete(alive, name)
		count--
		server.Say(name + " est elimine" + why + ". Il reste " + itoa(count) + " " + plural(count, "joueur") + ".")
		if count <= 1 && startedWith > 1 {
			finish()
		}
	}
}

func serveur() {
	minPlayers = int(server.SettingNum("joueurs_min", 2))
	countdown = int(server.SettingNum("compte_a_rebours", 20))
	grace = int(server.SettingNum("grace", 60))
	zoneStart = int(server.SettingNum("zone_depart", 150))
	zoneEnd = int(server.SettingNum("zone_fin", 24))
	shrink = int(server.SettingNum("zone_minutes", 5) * 60)
	sting = server.SettingNum("degats_zone", 1)
	kit = server.SettingText("kit", "fer")
	regen = server.SettingBool("regen", false)
	healApple = server.SettingNum("soin_pomme", 8)
	healHead = server.SettingNum("soin_tete", 4)
	headDrops = server.SettingBool("tete_tombe", true)
	craftApple = server.SettingBool("pomme_fabricable", true)
	wait = countdown

	// La pomme dorée se fabrique (une pomme entourée d'or) ; la tête tombe d'un joueur vaincu.
	server.RegisterItem(server.Item{ID: "pomme_doree", Name: "Pomme doree", Stack: 16})
	server.RegisterItem(server.Item{ID: "tete", Name: "Tete de joueur", Stack: 16})
	if craftApple {
		server.Shaped("pomme_doree", 1, []string{"GGG", "GPG", "GGG"}, map[rune]string{'G': "lingot_d_or", 'P': "pomme"})
		server.Shaped("pomme_doree", 2, []string{"GGG", "GTG", "GGG"}, map[rune]string{'G': "lingot_d_or", 'T': "tete"})
	}

	server.SetRule("regen", regen)
	server.SetRule("pvp", false)

	server.OnJoin(func(p server.Player) {
		if phase == "attente" {
			p.SetMode("aventure")
			p.Tell("Bienvenue dans l'" + title + " ! La partie commence des que " + itoa(minPlayers) + " joueurs sont la.")
		} else {
			// Arrivé en cours de partie : on regarde.
			p.SetMode("spectateur")
			p.Tell("La partie est en cours : vous la regardez en spectateur.")
		}
	})

	server.OnLeave(func(p server.Player) { out(p.Name, " (parti)") })

	server.OnDeath(func(p server.Player, killer string) {
		if phase == "jeu" && alive[p.Name] {
			// Le vaincu laisse sa tête : son vainqueur y gagnera de la vie.
			x, y, z, ok := p.Pos()
			if ok && headDrops {
				server.DropItem(id+":tete", 1, x, y+1, z)
			}
			if killer != "" {
				kills[killer]++
			}
			if !ok {
				x, y, z = float64(cx), 100, float64(cz)
			}
			server.SoundAt("explosion", x, y, z, 0.6)
		}
		if killer != "" {
			out(p.Name, " par "+killer)
		} else {
			out(p.Name, "")
		}
	})

	// Pas de seconde vie : on revient en spectateur.
	server.OnRespawn(func(p server.Player) {
		if phase != "attente" {
			p.SetMode("spectateur")
		}
	})

	// La pomme dorée rend quatre cœurs, la tête deux (réglables) : c'est la seule façon de se soigner.
	server.OnUse(func(p server.Player, item string) bool {
		var heal float64
		switch item {
		case id + ":pomme_doree":
			heal = healApple
		case id + ":tete":
			heal = healHead
		default:
			return true
		}
		if p.Health() >= 20 {
			p.Info("Vous etes deja en pleine forme.")
			return false
		}
		if p.Take(item, 1) {
			p.SetHealth(math.Min(20, p.Health()+heal))
			p.Sound("mange", 0.9)
		}
		return false
	})

	server.OnTick(func() {
		ticks++
		if ticks%20 != 0 {
			return
		}
		list := server.Players()
		switch phase {
		case "attente":
			if len(list) >= minPlayers {
				wait--
				if wait <= 0 {
					start()
				} else if wait <= 5 || wait%5 == 0 {
					server.Announce("Depart dans " + itoa(wait) + " s")
				}
			} else {
				wait = countdown
			}
		case "jeu":
			clock++
			if clock == grace-10 {
				server.Announce("Le combat s'ouvre dans 10 secondes.")
			}
			if clock == grace {
				server.SetRule("pvp", true)
				server.Announce("Le combat entre joueurs est ouvert ! La zone commence a retrecir.")
			}
			if clock == grace+shrink {
				server.Announce("Mort subite : la zone ne fait plus que " + itoa(zoneEnd) + " blocs.")
			}
			r := zone()
			// Hors de la zone, on perd de la vie : un demi-cœur par seconde (réglable), le double à la mort subite.
			hurt := sting
			if clock >= grace+shrink {
				hurt = 2 * sting
			}
			for _, p := range list {
				if alive[p.Name] {
					if x, _, z, ok := p.Pos(); ok && (math.Abs(x-float64(cx)) > r || math.Abs(z-float64(cz)) > r) {
						p.Damage(hurt)
						p.Info("Hors de la zone ! Revenez vers " + itoa(cx) + ", " + itoa(cz) + ".")
					}
				}
			}
			if clock%120 == 0 {
				server.Say("Zone : " + floor(r) + " blocs autour de " + itoa(cx) + ", " + itoa(cz) + ". " + itoa(count) + " en vie.")
			}
		}
		for _, p := range list {
			p.Send("etat", status(p))
		}
	})

	server.Command(id, "Lance l'UHC sans attendre (avec « demarrer »), ou dit ou en est la partie", func(p server.Player, args string) string {
		if args == "demarrer" && phase == "attente" {
			start()
			return "UHC lance."
		}
		return status(p)
	})
}

// top rend la hauteur du sol à cet endroit, ou def si la colonne est vide (server.Top rendrait 0).
func top(x, z, def int) int {
	v := epicube.At(epicube.Call(epicube.OpTop, x, z), 0)
	if v.IsNil() {
		return def
	}
	return v.Int()
}

func itoa(n int) string { return strconv.Itoa(n) }

// floor écrit un nombre arrondi vers le bas.
func floor(v float64) string { return itoa(int(math.Floor(v))) }

// ecran : l'état de la partie, en haut au milieu.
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
