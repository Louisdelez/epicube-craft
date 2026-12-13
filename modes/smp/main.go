// SMP (Survival Multiplayer) : la survie à plusieurs, dans un monde gardé d'une partie à l'autre. Le jeu reste celui
// de la survie ; le mode y ajoute ce qu'on trouve sur les serveurs SMP : un point de départ protégé, des maisons où
// revenir (/sethome, /home), la téléportation entre joueurs (/tpa), le retour sur les lieux de sa mort (/back), le
// choix de se battre ou non (/pvp), le vote pour passer la nuit (/dormir), de l'argent (/argent, /payer, /banque)
// et un hôtel des ventes (/ah).
package main

import (
	"math"
	"sort"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(serveur)
	client.Start(ecran)
}

type Player = server.Player

const ahPage = 8 // ventes par page dans la fenêtre

// Ce que l'hôte peut régler (mod.json, « reglages »).
var (
	spawnRadius float64 // blocs protégés autour du point de départ
	warmup      int     // secondes sans bouger avant une téléportation
	homesMax    int     // maisons par joueur
	tpaTime     int     // secondes pendant lesquelles une demande de téléportation tient
	startMoney  float64 // kobans offerts à l'arrivée
	startKit    bool    // pioche, hache et onigiris offerts à l'arrivée
	ahPerPlayer int     // ventes en cours par joueur
	ahMax       int     // ventes en cours en tout
	sleepShare  float64 // part des joueurs (en %) qui doit voter pour passer la nuit
	backAllowed bool    // /back ramène sur les lieux de sa mort
	pvpByChoice bool    // chacun peut renoncer au combat (/pvp non)
)

// ------------------------------------------------------------------------------------------------ outils

// num écrit un nombre comme le ferait le jeu : « 10 », « 2.5 ».
func num(v float64) string { return strconv.FormatFloat(v, 'f', -1, 64) }

func itoa(n int) string { return strconv.Itoa(n) }

// split découpe un texte, sans garder les morceaux vides.
func split(text string, sep string) []string {
	return strings.FieldsFunc(text, func(r rune) bool { return strings.ContainsRune(sep, r) })
}

// number lit un nombre ; ok est faux si ce n'en est pas un.
func number(text string) (float64, bool) {
	v, err := strconv.ParseFloat(strings.TrimSpace(text), 64)
	return v, err == nil
}

// whole lit un nombre arrondi vers le bas, 0 si ce n'en est pas un.
func whole(text string) int {
	v, _ := number(text)
	return int(math.Floor(v))
}

func at(list []string, i int) string {
	if i < len(list) {
		return list[i]
	}
	return ""
}

func stored(key string) string {
	v, _ := server.StoreGet(key)
	return v
}

func named(name string) (Player, bool) {
	for _, p := range server.Players() {
		if strings.ToLower(p.Name) == strings.ToLower(name) {
			return p, true
		}
	}
	return Player{}, false
}

// Un endroit où aller : x, y, z, et son monde (0 la surface).
type place struct {
	x, y, z float64
	dim     int
}

// ------------------------------------------------------------------------------------------------ mémoire

// Ce que le mode retient, enregistré avec le monde.
var spawn *place // le point de départ

// Argent : un compte en kobans par joueur, qui existe même quand il n'est pas là.
func money(name string) float64 {
	v, _ := number(stored("m:" + name))
	return v
}

func setMoney(name string, v float64) { server.StoreSet("m:"+name, num(math.Max(0, math.Floor(v)))) }

// Maisons : « nom=x,y,z,dimension » séparées par des points-virgules.
func homes(name string) map[string]place {
	out := map[string]place{}
	for _, h := range split(stored("h:"+name), ";") {
		label, rest, found := strings.Cut(h, "=")
		c := split(rest, ",")
		if !found || label == "" || rest == "" || len(c) != 4 {
			continue
		}
		x, _ := number(c[0])
		y, _ := number(c[1])
		z, _ := number(c[2])
		d, _ := number(c[3])
		out[label] = place{x, y, z, int(d)}
	}
	return out
}

func saveHomes(name string, list map[string]place) {
	parts := make([]string, 0, len(list))
	for label, h := range list {
		parts = append(parts, label+"="+num(h.x)+","+num(h.y)+","+num(h.z)+","+itoa(h.dim))
	}
	sort.Strings(parts)
	server.StoreSet("h:"+name, strings.Join(parts, ";"))
}

// ------------------------------------------------------------------------------------------------ téléportations

// Téléportations : on ne part qu'après quelques secondes sans bouger.
type trip struct {
	left int
	x, z float64 // d'où il part
	to   place
}

// Une demande de téléportation : qui la fait, et les secondes qu'elle tient encore.
type ask struct {
	from string
	left int
}

var (
	going  = map[string]*trip{} // pseudo -> son départ
	died   = map[string]place{} // pseudo -> où il est mort
	asks   = map[string]*ask{}  // pseudo du destinataire -> la demande
	noPvP  = map[string]bool{}  // pseudo -> il a renoncé au combat
	sleepy = map[string]bool{}  // pseudo -> il a voté pour passer la nuit
)

func travel(p Player, to place, text string) string {
	x, _, z, _ := p.Pos()
	going[p.Name] = &trip{warmup, x, z, to}
	return text + " dans " + itoa(warmup) + " secondes : ne bougez pas."
}

func nearSpawn(x, z float64) bool {
	return spawn != nil && math.Abs(x-spawn.x) <= spawnRadius && math.Abs(z-spawn.z) <= spawnRadius
}

func validLabel(label string) bool {
	if label == "" || len(label) > 16 {
		return false
	}
	for i := 0; i < len(label); i++ {
		c := label[i]
		if !(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '_') {
			return false
		}
	}
	return true
}

func homeLabel(args string) string {
	if args == "" {
		args = "maison"
	}
	return strings.ToLower(args)
}

func travelCommands() {
	server.Command("spawn", "Retourne au point de depart du monde", func(p Player, _ string) string {
		if spawn == nil {
			return "Le point de depart n'est pas encore connu."
		}
		if p.Dimension() != 0 {
			return "On ne rejoint le point de depart que depuis la surface."
		}
		return travel(p, *spawn, "Retour au point de depart")
	})

	server.Command("sethome", "Fixe une maison ici : /sethome [nom]", func(p Player, args string) string {
		label := homeLabel(args)
		if !validLabel(label) {
			return "Un nom de maison : lettres, chiffres, 16 au plus."
		}
		list := homes(p.Name)
		if _, ok := list[label]; !ok && len(list) >= homesMax {
			return "Vous avez deja " + itoa(homesMax) + " maisons : /delhome <nom> en retire une."
		}
		x, y, z, _ := p.Pos()
		list[label] = place{math.Floor(x) + 0.5, math.Floor(y*10) / 10, math.Floor(z) + 0.5, p.Dimension()}
		saveHomes(p.Name, list)
		return "Maison « " + label + " » fixee ici."
	})

	server.Command("home", "Retourne a une maison : /home [nom]", func(p Player, args string) string {
		label := homeLabel(args)
		h, ok := homes(p.Name)[label]
		if !ok {
			return "Vous n'avez pas de maison « " + label + " ». /homes les liste, /sethome en fixe une."
		}
		if h.dim != p.Dimension() {
			return "Cette maison est dans un autre monde : rejoignez-le d'abord."
		}
		return travel(p, h, "Retour a la maison « "+label+" »")
	})

	server.Command("delhome", "Retire une maison : /delhome <nom>", func(p Player, args string) string {
		list := homes(p.Name)
		label := strings.ToLower(args)
		if _, ok := list[label]; !ok {
			return "Vous n'avez pas de maison « " + label + " »."
		}
		delete(list, label)
		saveHomes(p.Name, list)
		return "Maison « " + label + " » retiree."
	})

	server.Command("homes", "Liste ses maisons", func(p Player, _ string) string {
		var names []string
		for label := range homes(p.Name) {
			names = append(names, label)
		}
		sort.Strings(names)
		if len(names) > 0 {
			return "Vos maisons : " + strings.Join(names, ", ")
		}
		return "Vous n'avez pas encore de maison : /sethome en fixe une."
	})

	server.Command("back", "Retourne la ou l'on est mort", func(p Player, _ string) string {
		if !backAllowed {
			return "Le retour sur les lieux de sa mort est desactive sur ce monde."
		}
		d, ok := died[p.Name]
		if !ok {
			return "Vous n'etes pas mort depuis votre arrivee."
		}
		if d.dim != p.Dimension() {
			return "Vous etes mort dans un autre monde."
		}
		delete(died, p.Name)
		return travel(p, d, "Retour sur les lieux de votre mort")
	})

	server.Command("tpa", "Demande a rejoindre un joueur : /tpa <joueur>", func(p Player, args string) string {
		other, ok := named(args)
		if !ok || other.Name == p.Name {
			return "Ce joueur n'est pas en ligne."
		}
		if other.Dimension() != p.Dimension() {
			return other.Name + " est dans un autre monde."
		}
		asks[other.Name] = &ask{from: p.Name, left: tpaTime}
		other.Tell(p.Name + " demande a vous rejoindre : /tpaccept ou /tpdeny.")
		return "Demande envoyee a " + other.Name + "."
	})

	server.Command("tpaccept", "Accepte la demande de teleportation recue", func(p Player, _ string) string {
		a := asks[p.Name]
		var who Player
		ok := false
		if a != nil {
			who, ok = named(a.from)
		}
		if !ok {
			return "Aucune demande en attente."
		}
		delete(asks, p.Name)
		x, y, z, _ := p.Pos()
		who.Tell(travel(who, place{x, y, z, 0}, p.Name+" accepte : depart"))
		return "Vous acceptez " + who.Name + "."
	})

	server.Command("tpdeny", "Refuse la demande de teleportation recue", func(p Player, _ string) string {
		a := asks[p.Name]
		if a == nil {
			return "Aucune demande en attente."
		}
		delete(asks, p.Name)
		if who, ok := named(a.from); ok {
			who.Tell(p.Name + " refuse votre demande.")
		}
		return "Demande refusee."
	})

	server.Command("pvp", "Accepte ou refuse le combat entre joueurs : /pvp oui ou /pvp non", func(p Player, args string) string {
		if !pvpByChoice {
			return "Sur ce monde, on ne choisit pas : les regles du combat sont les memes pour tous."
		}
		switch args {
		case "non":
			noPvP[p.Name] = true
		case "oui":
			delete(noPvP, p.Name)
		}
		if noPvP[p.Name] {
			server.StoreSet("pvp:"+p.Name, "non")
			return "Vous ne vous battez pas : personne ne peut vous frapper, et vous ne frappez personne."
		}
		server.StoreSet("pvp:"+p.Name, "")
		return "Vous acceptez le combat."
	})

	share := num(sleepShare) + " %"
	if sleepShare == 50 {
		share = "la moitie"
	}
	server.Command("dormir", "Vote pour passer la nuit (il faut "+share+" des joueurs)", func(p Player, _ string) string {
		if t := server.Time(); t > 6.5 && t < 19 {
			return "Il ne fait pas nuit."
		}
		sleepy[p.Name] = true
		everyone := server.Players()
		votes, total := 0, len(everyone)
		for _, o := range everyone {
			if sleepy[o.Name] {
				votes++
			}
		}
		if float64(votes*100) >= float64(total)*sleepShare {
			sleepy = map[string]bool{}
			server.SetTime(7)
			s := ""
			if votes > 1 {
				s = "s"
			}
			server.Say("La nuit passe : " + itoa(votes) + " joueur" + s + " sur " + itoa(total) + " ont vote.")
			return "Bonjour !"
		}
		server.Say(p.Name + " veut passer la nuit (" + itoa(votes) + " / " + num(math.Ceil(float64(total)*sleepShare/100)) + ") : /dormir pour voter.")
		return ""
	})

	server.Command("regles", "Rappelle ce que le mode ajoute a la survie", func(p Player, _ string) string {
		p.Tell("/spawn, /sethome [nom], /home [nom], /homes, /delhome <nom>, /back")
		p.Tell("/tpa <joueur>, /tpaccept, /tpdeny - /pvp oui|non - /dormir")
		p.Tell("/argent, /payer <joueur> <somme>, /banque deposer|retirer <kobans>")
		return "/ah ouvre l'hotel des ventes ; /ah vendre <prix> met en vente la pile que vous tenez."
	})
}

// ------------------------------------------------------------------------------------------------ argent

func moneyCommands() {
	server.Command("argent", "Dit combien de kobans on a en banque", func(p Player, _ string) string {
		return "Vous avez " + num(money(p.Name)) + " kobans en banque."
	})

	server.Command("payer", "Donne de l'argent a un joueur : /payer <joueur> <somme>", func(p Player, args string) string {
		w := split(args, " ")
		other, ok := named(at(w, 0))
		sum := float64(whole(at(w, 1)))
		if !ok || other.Name == p.Name {
			return "Ce joueur n'est pas en ligne."
		}
		if sum < 1 || sum > money(p.Name) {
			return "Somme invalide : vous avez " + num(money(p.Name)) + " kobans."
		}
		setMoney(p.Name, money(p.Name)-sum)
		setMoney(other.Name, money(other.Name)+sum)
		other.Tell(p.Name + " vous donne " + num(sum) + " kobans.")
		return "Vous donnez " + num(sum) + " kobans a " + other.Name + "."
	})

	// La banque change les pièces (l'objet koban) en argent de compte, et l'inverse.
	server.Command("banque", "Change des kobans en argent : /banque deposer <n> ou /banque retirer <n>", func(p Player, args string) string {
		w := split(args, " ")
		n := whole(at(w, 1))
		switch at(w, 0) {
		case "deposer":
			if n < 1 {
				n = p.Count("koban")
			}
			if n < 1 || !p.Take("koban", n) {
				return "Vous n'avez pas ces kobans sur vous."
			}
			setMoney(p.Name, money(p.Name)+float64(n))
			return itoa(n) + " kobans deposes : " + num(money(p.Name)) + " en banque."
		case "retirer":
			if n < 1 || float64(n) > money(p.Name) || n > 640 {
				return "Somme invalide : vous avez " + num(money(p.Name)) + " kobans en banque."
			}
			setMoney(p.Name, money(p.Name)-float64(n))
			p.Give("koban", n)
			return itoa(n) + " kobans retires : " + num(money(p.Name)) + " en banque."
		}
		return "/banque deposer <n> ou /banque retirer <n>. Vous avez " + num(money(p.Name)) + " kobans en banque."
	})
}

// ------------------------------------------------------------------------------------------------ hôtel des ventes

// L'hôtel des ventes : chacun y met des piles en vente, tout le monde peut les acheter.
type sale struct {
	id     int
	seller string
	price  float64
	token  string // la pile entière (Player.TakeHeld)
	item   string
	n      int
}

var (
	sales  []sale
	nextID = 1
)

func saveSales() {
	parts := make([]string, 0, len(sales))
	for _, s := range sales {
		parts = append(parts, strings.Join([]string{itoa(s.id), s.seller, num(s.price), s.token}, "|"))
	}
	server.StoreSet("ah", strings.Join(parts, ";"))
	server.StoreSet("ah:next", itoa(nextID))
}

func loadSales() {
	if v, ok := number(stored("ah:next")); ok {
		nextID = int(v)
	}
	for _, line := range split(stored("ah"), ";") {
		f := split(line, "|")
		if len(f) != 4 {
			continue
		}
		t := split(f[3], "*")
		if len(t) != 4 {
			continue
		}
		id, _ := number(f[0])
		price, _ := number(f[2])
		n, _ := number(t[1])
		sales = append(sales, sale{id: int(id), seller: f[1], price: price, token: f[3], item: t[0], n: int(n)})
	}
}

// Envoie au script d'écran la page demandée : le solde, puis une vente par ligne.
func show(p Player, page int) {
	pages := max(1, (len(sales)+ahPage-1)/ahPage)
	page = max(1, min(pages, page))
	lines := []string{itoa(page) + "/" + itoa(pages) + "/" + num(money(p.Name)) + "/" + itoa(len(sales))}
	for k := (page-1)*ahPage + 1; k <= min(len(sales), page*ahPage); k++ {
		s := sales[len(sales)-k] // les plus récentes d'abord
		mine := "0"
		if s.seller == p.Name {
			mine = "1"
		}
		lines = append(lines, strings.Join([]string{itoa(s.id), s.item, itoa(s.n), num(s.price), s.seller, mine}, "|"))
	}
	p.Send("ah", strings.Join(lines, "\n"))
}

func find(id int) int {
	for k, s := range sales {
		if s.id == id {
			return k
		}
	}
	return -1
}

func buy(p Player, id int) string {
	k := find(id)
	if k < 0 {
		return "Cette vente n'existe plus."
	}
	s := sales[k]
	if s.seller == p.Name {
		// Sa propre vente : on la retire, l'objet revient.
		sales = append(sales[:k], sales[k+1:]...)
		saveSales()
		p.GiveStack(s.token)
		return "Vente retiree : l'objet vous est rendu."
	}
	if money(p.Name) < s.price {
		return "Il vous manque " + num(s.price-money(p.Name)) + " kobans."
	}
	sales = append(sales[:k], sales[k+1:]...)
	saveSales()
	setMoney(p.Name, money(p.Name)-s.price)
	setMoney(s.seller, money(s.seller)+s.price)
	p.GiveStack(s.token)
	if seller, ok := named(s.seller); ok {
		seller.Tell(p.Name + " achete votre " + s.item + " : +" + num(s.price) + " kobans.")
	}
	return "Achete : " + itoa(s.n) + " x " + s.item + " pour " + num(s.price) + " kobans."
}

func auctionHouse() {
	loadSales()

	server.Command("ah", "Hotel des ventes : /ah l'ouvre, /ah vendre <prix> met en vente la pile tenue", func(p Player, args string) string {
		w := split(args, " ")
		switch at(w, 0) {
		case "vendre":
			price := whole(at(w, 1))
			if price < 1 || price > 1000000 {
				return "/ah vendre <prix> : un prix de 1 a 1 000 000 kobans."
			}
			mine := 0
			for _, s := range sales {
				if s.seller == p.Name {
					mine++
				}
			}
			if mine >= ahPerPlayer {
				return "Vous avez deja " + itoa(ahPerPlayer) + " ventes en cours."
			}
			if len(sales) >= ahMax {
				return "L'hotel des ventes est plein."
			}
			item, n, token, ok := p.TakeHeld()
			if !ok {
				return "Tenez en main ce que vous voulez vendre."
			}
			sales = append(sales, sale{id: nextID, seller: p.Name, price: float64(price), token: token, item: item, n: n})
			nextID++
			saveSales()
			server.Say(p.Name + " met en vente " + itoa(n) + " x " + item + " pour " + itoa(price) + " kobans (/ah).")
			return "Mis en vente."
		case "acheter":
			id := 0
			if v, ok := number(at(w, 1)); ok && v == math.Floor(v) {
				id = int(v)
			}
			return buy(p, id)
		}
		show(p, 1)
		return ""
	})

	server.OnMessage(func(p Player, name, data string) {
		switch name {
		case "ah_page":
			page := 1
			if v, ok := number(data); ok {
				page = int(math.Floor(v))
			}
			show(p, page)
		case "ah_acheter":
			id, page := 0, 1
			if a, b, ok := strings.Cut(data, "/"); ok && digits(a) && digits(b) {
				id, page = whole(a), whole(b)
			}
			p.Send("ah_note", buy(p, id))
			show(p, page)
		}
	})
}

// digits : le texte n'est fait que de chiffres (au moins un).
func digits(text string) bool {
	if text == "" {
		return false
	}
	for i := 0; i < len(text); i++ {
		if text[i] < '0' || text[i] > '9' {
			return false
		}
	}
	return true
}

// ------------------------------------------------------------------------------------------------ côté serveur

func serveur() {
	spawnRadius = server.SettingNum("spawn_rayon", 16)
	warmup = int(server.SettingNum("delai_teleport", 4))
	homesMax = int(server.SettingNum("maisons", 3))
	tpaTime = int(server.SettingNum("tpa_secondes", 60))
	startMoney = server.SettingNum("argent_depart", 100)
	startKit = server.SettingBool("kit", true)
	ahPerPlayer = int(server.SettingNum("ventes_par_joueur", 6))
	ahMax = int(server.SettingNum("ventes_max", 120))
	sleepShare = server.SettingNum("nuit_pourcent", 50)
	backAllowed = server.SettingBool("retour_mort", true)
	pvpByChoice = server.SettingBool("pvp_au_choix", true)

	server.SetRule("pvp", server.SettingBool("pvp", true))
	if !server.SettingBool("mobs", true) {
		server.SetRule("mobs", false)
	}
	if !server.SettingBool("regen", true) {
		server.SetRule("regen", false)
	}

	if s := split(stored("spawn"), ","); len(s) == 3 {
		x, _ := number(s[0])
		y, _ := number(s[1])
		z, _ := number(s[2])
		spawn = &place{x, y, z, 0}
	}

	travelCommands()
	moneyCommands()
	auctionHouse()

	// La vie du monde.
	server.OnJoin(func(p Player) {
		p.SetMode("survie")
		if spawn == nil {
			if x, y, z, ok := p.Pos(); ok {
				spawn = &place{math.Floor(x) + 0.5, y, math.Floor(z) + 0.5, 0}
				server.StoreSet("spawn", num(spawn.x)+","+num(spawn.y)+","+num(spawn.z))
			}
		}
		if pvpByChoice && stored("pvp:"+p.Name) == "non" {
			noPvP[p.Name] = true
		} else {
			delete(noPvP, p.Name)
		}
		// La première fois : de quoi commencer, et un peu d'argent.
		if stored("vu:"+p.Name) != "1" {
			server.StoreSet("vu:"+p.Name, "1")
			setMoney(p.Name, startMoney)
			if startKit {
				p.Give("pioche_en_pierre", 1)
				p.Give("hache_ono_en_pierre", 1)
				p.Give("onigiri", 8)
			}
			server.Say("Bienvenue a " + p.Name + ", qui rejoint le SMP pour la premiere fois !")
		}
		p.Tell("SMP : /regles liste les commandes. Vous avez " + num(money(p.Name)) + " kobans en banque.")
	})

	server.OnLeave(func(p Player) {
		delete(going, p.Name)
		delete(asks, p.Name)
		delete(sleepy, p.Name)
	})

	server.OnDeath(func(p Player, _ string) {
		if x, y, z, ok := p.Pos(); ok {
			died[p.Name] = place{x, y, z, p.Dimension()}
			p.Tell("Vous etes mort en " + itoa(server.Floor(x)) + ", " + itoa(server.Floor(y)) + ", " + itoa(server.Floor(z)) + " : /back vous y ramene.")
		}
	})

	// Le point de départ est protégé : on n'y casse rien, on n'y pose rien, on ne s'y bat pas.
	guard := func(p Player, x, _, z int, _ string) bool {
		if nearSpawn(float64(x), float64(z)) {
			p.Info("Le point de depart est protege.")
			return false
		}
		return true
	}
	server.OnBreak(guard)
	server.OnPlace(guard)

	server.OnHit(func(p Player, victim string) bool {
		if noPvP[p.Name] || noPvP[victim] {
			if noPvP[p.Name] {
				p.Info("Vous avez renonce au combat (/pvp oui).")
			} else {
				p.Info(victim + " ne se bat pas.")
			}
			return false
		}
		if x, _, z, ok := p.Pos(); ok && nearSpawn(x, z) {
			p.Info("On ne se bat pas au point de depart.")
			return false
		}
		return true
	})

	ticks := 0
	server.OnTick(func() {
		ticks++
		if ticks%20 != 0 {
			return
		}
		for name, a := range asks {
			a.left--
			if a.left <= 0 {
				delete(asks, name)
			}
		}
		// Le jour revenu, les votes de la nuit sont oubliés.
		if t := server.Time(); t > 7 && t < 19 {
			sleepy = map[string]bool{}
		}
		for _, p := range server.Players() {
			t := going[p.Name]
			if t == nil {
				continue
			}
			if x, _, z, ok := p.Pos(); ok && (math.Abs(x-t.x) > 0.5 || math.Abs(z-t.z) > 0.5) {
				delete(going, p.Name)
				p.Info("Vous avez bouge : teleportation annulee.")
			} else {
				t.left--
				if t.left <= 0 {
					delete(going, p.Name)
					p.Teleport(t.to.x, t.to.y+0.2, t.to.z)
				}
			}
		}
	})
}

// ------------------------------------------------------------------------------------------------ côté écran

// La fenêtre de l'hôtel des ventes.
const winW, winH = 300.0, 226.0

// Une vente telle que l'affiche la fenêtre.
type row struct {
	id, n, price int
	item, seller string
	mine         bool
}

func ecran() {
	open, note := false, ""
	page, pages, purse, total := 1, 1, 0, 0
	var rows []row

	// La place de la ligne i (de 1).
	rowAt := func(i int) (x, y, w, h float64) {
		sw, sh := client.Screen()
		return (sw-winW)/2 + 8, (sh-winH)/2 + 24 + float64(i-1)*21, winW - 16, 19
	}
	arrows := func() (x, y float64) {
		sw, sh := client.Screen()
		return (sw-winW)/2 + 8, (sh-winH)/2 + winH - 34
	}
	atoi := func(s string) int { n, _ := strconv.Atoi(s); return n }

	client.OnMessage(func(name, data string) {
		switch name {
		case "ah":
			rows = nil
			first := true
			for _, line := range strings.Split(data, "\n") {
				if line == "" {
					continue
				}
				if first {
					f := strings.Split(line, "/")
					page, pages, purse, total = 1, 1, 0, 0
					if len(f) == 4 && digits(f[0]) && digits(f[1]) && digits(f[2]) && digits(f[3]) {
						page, pages, purse, total = atoi(f[0]), atoi(f[1]), atoi(f[2]), atoi(f[3])
					}
					first = false
					continue
				}
				f := strings.Split(line, "|")
				if len(f) == 6 && digits(f[0]) && f[1] != "" && digits(f[2]) && digits(f[3]) && f[4] != "" && len(f[5]) == 1 && digits(f[5]) {
					rows = append(rows, row{id: atoi(f[0]), item: f[1], n: atoi(f[2]), price: atoi(f[3]), seller: f[4], mine: f[5] == "1"})
				}
			}
			if !open {
				open, note = true, ""
				client.OpenScreen()
			}
		case "ah_note":
			note = data
		}
	})

	client.OnClose(func() { open = false })

	client.OnClick(func(x, y float64, button int) {
		if !open || button != 0 {
			return
		}
		for i, r := range rows {
			rx, ry, rw, rh := rowAt(i + 1)
			if x >= rx && x < rx+rw && y >= ry && y < ry+rh {
				client.Send("ah_acheter", itoa(r.id)+"/"+itoa(page))
			}
		}
		ax, ay := arrows()
		if y >= ay && y < ay+14 {
			if x >= ax && x < ax+60 && page > 1 {
				client.Send("ah_page", itoa(page-1))
			}
			if x >= ax+64 && x < ax+124 && page < pages {
				client.Send("ah_page", itoa(page+1))
			}
		}
	})

	grey := client.RGBA(0.72, 0.74, 0.8, 1)
	green := client.RGBA(0.6, 1, 0.6, 1)
	plain := client.RGBA(0.2, 0.18, 0.26, 0.9)
	client.OnHUD(func() {
		if !open {
			return
		}
		sw, sh := client.Screen()
		x, y := (sw-winW)/2, (sh-winH)/2
		client.Rect(x-1, y-1, winW+2, winH+2, client.RGBA(0.3, 0.2, 0.05, 1))
		client.Rect(x, y, winW, winH, client.RGBA(0.09, 0.08, 0.12, 0.96))
		client.Text(x+8, y+8, "Hotel des ventes", client.RGBA(1, 0.86, 0.36, 1))
		money := itoa(purse) + " kobans"
		client.Text(x+winW-8-client.TextWidth(money), y+8, money, green)
		mx, my := client.Mouse()
		if len(rows) == 0 {
			client.Text(x+8, y+30, "Rien en vente. /ah vendre <prix> met en vente la pile que vous tenez.", grey)
		}
		for i, r := range rows {
			rx, ry, rw, rh := rowAt(i + 1)
			if mx >= rx && mx < rx+rw && my >= ry && my < ry+rh {
				client.Rect(rx, ry, rw, rh, client.RGBA(0.85, 0.65, 0.16, 0.9))
			} else {
				client.Rect(rx, ry, rw, rh, plain)
			}
			client.Icon(rx+3, ry+2, 15, r.item)
			client.Text(rx+23, ry+6, itoa(r.n)+" x "+strings.ReplaceAll(r.item, "_", " "), client.White)
			right := itoa(r.price) + " kobans - " + r.seller
			if r.mine {
				right = "retirer"
			}
			client.Text(rx+rw-client.TextWidth(right)-6, ry+6, right, client.RGBA(0.8, 0.82, 0.9, 1))
		}
		ax, ay := arrows()
		client.Rect(ax, ay, 60, 14, plain)
		client.Text(ax+8, ay+3, "Precedent", client.White)
		client.Rect(ax+64, ay, 60, 14, plain)
		client.Text(ax+76, ay+3, "Suivant", client.White)
		client.Text(ax+132, ay+3, "page "+itoa(page)+" / "+itoa(pages)+" - "+itoa(total)+" vente(s)", grey)
		client.Text(x+8, y+winH-14, note, green)
		client.Text(x+winW-8-client.TextWidth("Echap : fermer"), y+winH-14, "Echap : fermer", grey)
	})
}
