// PvP Faction : un monde de survie gardé d'une partie à l'autre, où les joueurs se regroupent en factions. Une
// faction revendique des terres, chunk par chunk : chez elle, elle seule bâtit, casse et ouvre les coffres. Ce
// qu'elle peut tenir dépend de sa puissance (son « power ») : chaque membre en apporte, en perd à chaque mort, en
// regagne avec le temps. Une faction qui tient plus de terres qu'elle n'a de puissance peut se les faire prendre.
// Les factions se déclarent alliées ou ennemies ; les explosifs, eux, ne respectent aucune frontière : c'est ainsi
// qu'on pille une base. Tout passe par la commande /f.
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

const nameMax = 16

// Ce que l'hôte peut régler (mod.json, « reglages »).
var (
	powerMax     float64 // puissance d'un joueur au plus
	powerStart   float64 // puissance d'un nouveau venu
	powerDeath   float64 // puissance perdue à chaque mort
	powerEvery   int     // secondes pour regagner un point de puissance, en jeu
	safeRadius   int     // la zone sûre fait (2 x safeRadius + 1) chunks de côté autour du point de départ
	homeDelay    int     // secondes d'attente, sans bouger, avant d'être ramené à la base
	friendlyFire bool    // membres et alliés peuvent se frapper
	allyAccess   bool    // les alliés ouvrent coffres et portes sur nos terres
)

// ------------------------------------------------------------------------------------------------ mémoire

// Une faction : son chef, ses membres, sa base, ses alliés, ses ennemis, ceux qu'elle a invités.
type faction struct {
	leader                            string
	members, allies, enemies, invites map[string]bool
	home                              *[3]float64
}

func newFaction(leader string) *faction {
	return &faction{leader: leader, members: map[string]bool{}, allies: map[string]bool{}, enemies: map[string]bool{}, invites: map[string]bool{}}
}

// Ce que le mod retient, enregistré avec le monde.
var (
	factions  = map[string]*faction{} // nom -> faction
	claims    = map[string]string{}   // "cx,cz" -> nom de la faction
	power     = map[string]float64{}  // pseudo -> puissance
	factionOf = map[string]string{}   // pseudo -> nom de sa faction
	spawn     *[2]int                 // chunk du point de départ : le centre de la zone sûre
)

// num écrit un nombre comme le ferait le jeu : « 10 », « 2.5 ».
func num(v float64) string { return strconv.FormatFloat(v, 'f', -1, 64) }

func itoa(n int) string { return strconv.Itoa(n) }

// split découpe un texte, sans garder les morceaux vides.
func split(text string, sep string) []string {
	return strings.FieldsFunc(text, func(r rune) bool { return strings.ContainsRune(sep, r) })
}

func number(text string) (float64, bool) {
	v, err := strconv.ParseFloat(strings.TrimSpace(text), 64)
	return v, err == nil
}

func keys[V any](m map[string]V) []string {
	out := make([]string, 0, len(m))
	for k := range m {
		out = append(out, k)
	}
	sort.Strings(out)
	return out
}

func stored(key string) string {
	v, _ := server.StoreGet(key)
	return v
}

func saveFaction(name string) {
	if f, ok := factions[name]; !ok {
		server.StoreSet("f:"+name, "")
	} else {
		home := "-"
		if f.home != nil {
			home = num(f.home[0]) + "," + num(f.home[1]) + "," + num(f.home[2])
		}
		server.StoreSet("f:"+name, strings.Join([]string{f.leader, home, strings.Join(keys(f.members), ","), strings.Join(keys(f.allies), ","), strings.Join(keys(f.enemies), ",")}, "|"))
	}
	server.StoreSet("factions", strings.Join(keys(factions), ";"))
}

func saveClaims(name string) {
	var mine []string
	for key, owner := range claims {
		if owner == name {
			mine = append(mine, key)
		}
	}
	sort.Strings(mine)
	server.StoreSet("c:"+name, strings.Join(mine, ";"))
}

func load() {
	for _, name := range split(stored("factions"), ";") {
		// Les champs vides comptent : une faction sans allié peut avoir des ennemis.
		parts := strings.Split(stored("f:"+name), "|")
		if parts[0] == "" {
			continue
		}
		field := func(i int) string {
			if i < len(parts) {
				return parts[i]
			}
			return ""
		}
		f := newFaction(parts[0])
		if h := split(field(1), ","); len(h) == 3 {
			x, _ := number(h[0])
			y, _ := number(h[1])
			z, _ := number(h[2])
			f.home = &[3]float64{x, y, z}
		}
		for _, m := range split(field(2), ",") {
			f.members[m], factionOf[m] = true, name
		}
		for _, a := range split(field(3), ",") {
			f.allies[a] = true
		}
		for _, e := range split(field(4), ",") {
			f.enemies[e] = true
		}
		factions[name] = f
		for _, key := range split(stored("c:"+name), ";") {
			claims[key] = name
		}
	}
	if s := split(stored("spawn"), ","); len(s) == 2 {
		x, _ := number(s[0])
		z, _ := number(s[1])
		spawn = &[2]int{int(x), int(z)}
	}
}

// ------------------------------------------------------------------------------------------------ terres et puissance

func chunkOf(x, z float64) (int, int) { return int(math.Floor(x / 16)), int(math.Floor(z / 16)) }

func chunkKey(cx, cz int) string { return itoa(cx) + "," + itoa(cz) }

// here rend le chunk où se tient le joueur ; ok est faux si sa position est inconnue.
func here(p Player) (cx, cz int, key string, ok bool) {
	x, _, z, ok := p.Pos()
	if !ok {
		return 0, 0, "", false
	}
	cx, cz = chunkOf(x, z)
	return cx, cz, chunkKey(cx, cz), true
}

func safe(cx, cz int) bool {
	return spawn != nil && abs(cx-spawn[0]) <= safeRadius && abs(cz-spawn[1]) <= safeRadius
}

func abs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

func powerOf(name string) float64 {
	if _, ok := power[name]; !ok {
		v, ok := number(stored("p:" + name))
		if !ok {
			v = powerStart
		}
		power[name] = math.Min(powerMax, v)
	}
	return power[name]
}

func setPower(name string, value float64) {
	power[name] = math.Max(0, math.Min(powerMax, value))
	server.StoreSet("p:"+name, num(power[name]))
}

func factionPower(name string) float64 {
	total := 0.0
	for member := range factions[name].members {
		total += powerOf(member)
	}
	return total
}

func land(name string) int {
	n := 0
	for _, owner := range claims {
		if owner == name {
			n++
		}
	}
	return n
}

func size(name string) int { return len(factions[name].members) }

// Ce que deux factions sont l'une pour l'autre ("" : pas de faction).
func relation(a, b string) string {
	if a == "" || b == "" {
		return "neutre"
	}
	if a == b {
		return "membre"
	}
	fa, fb := factions[a], factions[b]
	if fa.enemies[b] || fb.enemies[a] {
		return "ennemi"
	}
	if fa.allies[b] && fb.allies[a] {
		return "allie"
	}
	return "neutre"
}

func territory(cx, cz int) string {
	if safe(cx, cz) {
		return "Zone sure"
	}
	if owner, ok := claims[chunkKey(cx, cz)]; ok {
		return "Terres de " + owner
	}
	return "Zone libre"
}

// Le joueur a-t-il le droit de toucher à ce bloc ? Sinon, pourquoi.
func allowed(p Player, x, z int) (bool, string) {
	cx, cz := chunkOf(float64(x), float64(z))
	if safe(cx, cz) {
		return false, "La zone sure ne se modifie pas."
	}
	if owner, ok := claims[chunkKey(cx, cz)]; ok && owner != factionOf[p.Name] {
		return false, "Ces terres sont a la faction " + owner + "."
	}
	return true, ""
}

func tellFaction(name, text string) {
	for _, p := range server.Players() {
		if factionOf[p.Name] == name {
			p.Tell(text)
		}
	}
}

func named(name string) (Player, bool) {
	for _, p := range server.Players() {
		if strings.ToLower(p.Name) == strings.ToLower(name) {
			return p, true
		}
	}
	return Player{}, false
}

// ------------------------------------------------------------------------------------------------ la commande /f

var help = []string{
	"/f creer <nom> : fonde une faction",
	"/f inviter <joueur>, /f rejoindre <faction>, /f quitter, /f exclure <joueur>",
	"/f claim : revendique le chunk ou l'on se tient ; /f unclaim : le rend",
	"/f sethome, /f home : la base de la faction",
	"/f allie <faction>, /f ennemi <faction>, /f neutre <faction>",
	"/f info [faction], /f liste, /f carte, /f power",
	"/f chef <joueur> : passe le commandement ; /f dissoudre",
	"/f c <message> : parle a sa faction",
}

// Une sous-commande de /f : le joueur, le mot qui suit ("" s'il n'y en a pas), et tout le reste de la ligne.
type subCommand func(p Player, arg, rest string) string

var sub map[string]subCommand // rempli au démarrage (subCommands)

// Les retours à la base en cours : pseudo -> secondes restantes, et d'où il est parti.
type trip struct {
	left int
	x, z float64
}

var going = map[string]*trip{}

func subCommands() map[string]subCommand {
	return map[string]subCommand{
		"aide": func(p Player, _, _ string) string {
			for _, line := range help {
				p.Tell(line)
			}
			return "Puissance : " + num(powerMax) + " au plus par joueur, " + num(powerDeath) + " perdus a chaque mort, 1 regagne toutes les " + itoa(powerEvery/60) + " minutes."
		},
		"creer":     create,
		"inviter":   invite,
		"rejoindre": join,
		"quitter":   leave,
		"exclure":   exclude,
		"chef":      chief,
		"dissoudre": func(p Player, _, _ string) string {
			mine := factionOf[p.Name]
			if mine == "" || factions[mine].leader != p.Name {
				return "Seul le chef dissout la faction."
			}
			disband(mine)
			return "Faction dissoute."
		},
		"claim":   claim,
		"unclaim": unclaim,
		"sethome": sethome,
		"home": func(p Player, _, _ string) string {
			mine := factionOf[p.Name]
			if mine == "" || factions[mine].home == nil {
				return "Votre faction n'a pas de base (/f sethome)."
			}
			x, _, z, _ := p.Pos()
			going[p.Name] = &trip{homeDelay, x, z}
			return "Retour a la base dans " + itoa(homeDelay) + " secondes : ne bougez pas."
		},
		"allie":  func(p Player, other, _ string) string { return setRelation(p, other, "allie") },
		"ennemi": func(p Player, other, _ string) string { return setRelation(p, other, "ennemi") },
		"neutre": func(p Player, other, _ string) string { return setRelation(p, other, "neutre") },
		"info":   info,
		"liste":  list,
		"power": func(p Player, _, _ string) string {
			mine := factionOf[p.Name]
			text := "Votre puissance : " + num(powerOf(p.Name)) + " / " + num(powerMax)
			if mine != "" {
				text += " - faction : " + num(factionPower(mine)) + " pour " + itoa(land(mine)) + " terres"
			}
			return text
		},
		"carte": carte,
		"c": func(p Player, _, rest string) string {
			mine := factionOf[p.Name]
			if mine == "" {
				return "Vous n'avez pas de faction."
			}
			if rest == "" {
				return "/f c <message>"
			}
			tellFaction(mine, "["+mine+"] "+p.Name+" : "+rest)
			return ""
		},
	}
}

func validName(name string) bool {
	if len(name) < 3 || len(name) > nameMax {
		return false
	}
	for i := 0; i < len(name); i++ {
		c := name[i]
		if !(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '_') {
			return false
		}
	}
	return true
}

func create(p Player, name, _ string) string {
	if mine := factionOf[p.Name]; mine != "" {
		return "Vous etes deja dans la faction " + mine + "."
	}
	if !validName(name) {
		return "Un nom de 3 a " + itoa(nameMax) + " lettres, chiffres ou tirets bas."
	}
	for other := range factions {
		if strings.ToLower(other) == strings.ToLower(name) {
			return "Une faction porte deja ce nom."
		}
	}
	f := newFaction(p.Name)
	f.members[p.Name] = true
	factions[name] = f
	factionOf[p.Name] = name
	saveFaction(name)
	server.Say(p.Name + " fonde la faction " + name + ".")
	return "Faction " + name + " fondee. /f claim revendique le chunk ou vous etes."
}

func invite(p Player, who, _ string) string {
	mine := factionOf[p.Name]
	if mine == "" {
		return "Vous n'avez pas de faction."
	}
	guest, ok := named(who)
	if who == "" || !ok {
		return "Ce joueur n'est pas en ligne."
	}
	if factionOf[guest.Name] != "" {
		return guest.Name + " a deja une faction."
	}
	factions[mine].invites[guest.Name] = true
	guest.Tell(p.Name + " vous invite dans la faction " + mine + " : /f rejoindre " + mine)
	return guest.Name + " est invite."
}

func join(p Player, name, _ string) string {
	if factionOf[p.Name] != "" {
		return "Quittez d'abord votre faction (/f quitter)."
	}
	f, ok := factions[name]
	if !ok {
		return "Cette faction n'existe pas."
	}
	if !f.invites[p.Name] {
		return "Il faut y avoir ete invite."
	}
	delete(f.invites, p.Name)
	f.members[p.Name], factionOf[p.Name] = true, name
	saveFaction(name)
	tellFaction(name, p.Name+" rejoint la faction.")
	return "Bienvenue dans la faction " + name + "."
}

func disband(name string) {
	for key, owner := range claims {
		if owner == name {
			delete(claims, key)
		}
	}
	for member := range factions[name].members {
		delete(factionOf, member)
	}
	for _, f := range factions {
		delete(f.allies, name)
		delete(f.enemies, name)
	}
	delete(factions, name)
	saveFaction(name)
	saveClaims(name)
	server.Say("La faction " + name + " est dissoute.")
}

func leave(p Player, _, _ string) string {
	mine := factionOf[p.Name]
	if mine == "" {
		return "Vous n'avez pas de faction."
	}
	f := factions[mine]
	if f.leader == p.Name {
		if size(mine) > 1 {
			return "Le chef passe d'abord le commandement (/f chef <joueur>) ou dissout la faction (/f dissoudre)."
		}
		disband(mine)
		return "Vous etiez le dernier : la faction est dissoute."
	}
	delete(f.members, p.Name)
	delete(factionOf, p.Name)
	saveFaction(mine)
	tellFaction(mine, p.Name+" quitte la faction.")
	return "Vous quittez la faction " + mine + "."
}

func exclude(p Player, who, _ string) string {
	mine := factionOf[p.Name]
	if mine == "" || factions[mine].leader != p.Name {
		return "Seul le chef exclut un membre."
	}
	if who == "" || !factions[mine].members[who] || who == p.Name {
		return "Ce joueur n'est pas un autre membre de votre faction."
	}
	delete(factions[mine].members, who)
	delete(factionOf, who)
	saveFaction(mine)
	tellFaction(mine, who+" est exclu de la faction.")
	return who + " est exclu."
}

func chief(p Player, who, _ string) string {
	mine := factionOf[p.Name]
	if mine == "" || factions[mine].leader != p.Name {
		return "Seul le chef passe le commandement."
	}
	if who == "" || !factions[mine].members[who] {
		return "Ce joueur n'est pas de votre faction."
	}
	factions[mine].leader = who
	saveFaction(mine)
	tellFaction(mine, who+" est le nouveau chef de la faction.")
	return "Commandement passe a " + who + "."
}

func claim(p Player, _, _ string) string {
	mine := factionOf[p.Name]
	if mine == "" {
		return "Il faut une faction pour revendiquer des terres (/f creer <nom>)."
	}
	cx, cz, key, ok := here(p)
	if !ok {
		return "Position inconnue."
	}
	if safe(cx, cz) {
		return "La zone sure n'appartient a personne."
	}
	owner := claims[key]
	if owner == mine {
		return "Ce chunk est deja a vous."
	}
	if float64(land(mine)+1) > factionPower(mine) {
		return "Pas assez de puissance : " + itoa(land(mine)) + " terres pour " + num(factionPower(mine)) + " de puissance."
	}
	if owner != "" {
		// Une faction qui tient plus de terres qu'elle n'a de puissance peut se les faire prendre.
		if float64(land(owner)) <= factionPower(owner) {
			return "Ces terres sont a " + owner + ", qui a la puissance de les tenir."
		}
		if relation(mine, owner) == "allie" {
			return "On ne prend pas les terres d'un allie."
		}
		tellFaction(owner, "La faction "+mine+" vous prend des terres en "+itoa(cx)+", "+itoa(cz)+" !")
		if home := factions[owner].home; home != nil {
			if hx, hz := chunkOf(home[0], home[2]); hx == cx && hz == cz {
				factions[owner].home = nil
				saveFaction(owner)
			}
		}
	}
	claims[key] = mine
	saveClaims(mine)
	if owner != "" {
		saveClaims(owner)
	}
	tellFaction(mine, p.Name+" revendique le chunk "+itoa(cx)+", "+itoa(cz)+" ("+itoa(land(mine))+" / "+num(factionPower(mine))+").")
	return "Chunk revendique."
}

func unclaim(p Player, _, _ string) string {
	mine := factionOf[p.Name]
	_, _, key, ok := here(p)
	if mine == "" || !ok || claims[key] != mine {
		return "Ce chunk n'est pas a votre faction."
	}
	delete(claims, key)
	saveClaims(mine)
	return "Chunk rendu."
}

func sethome(p Player, _, _ string) string {
	mine := factionOf[p.Name]
	_, _, key, ok := here(p)
	if mine == "" || !ok || claims[key] != mine {
		return "La base se place sur vos terres."
	}
	x, y, z, _ := p.Pos()
	factions[mine].home = &[3]float64{math.Floor(x) + 0.5, math.Floor(y*10) / 10, math.Floor(z) + 0.5}
	saveFaction(mine)
	tellFaction(mine, p.Name+" fixe la base de la faction ici.")
	return "Base fixee."
}

func setRelation(p Player, other, kind string) string {
	mine := factionOf[p.Name]
	if mine == "" || factions[mine].leader != p.Name {
		return "Seul le chef decide des relations."
	}
	if _, ok := factions[other]; other == "" || !ok || other == mine {
		return "Cette faction n'existe pas."
	}
	f := factions[mine]
	delete(f.allies, other)
	delete(f.enemies, other)
	switch kind {
	case "allie":
		f.allies[other] = true
	case "ennemi":
		f.enemies[other] = true
	}
	saveFaction(mine)
	now := relation(mine, other)
	if kind == "allie" && now != "allie" {
		tellFaction(other, "La faction "+mine+" vous propose une alliance : /f allie "+mine)
		return "Alliance proposee a " + other + " : elle doit l'accepter."
	}
	server.Say("Les factions " + mine + " et " + other + " sont desormais : " + now + ".")
	return "Relation avec " + other + " : " + now + "."
}

func info(p Player, name, _ string) string {
	if name == "" {
		name = factionOf[p.Name]
	}
	f, ok := factions[name]
	if name == "" || !ok {
		return "Faction inconnue. /f liste les montre toutes."
	}
	p.Tell("Faction " + name + " - chef : " + f.leader + " - " + itoa(size(name)) + " membre(s) : " + strings.Join(keys(f.members), ", "))
	p.Tell("Terres : " + itoa(land(name)) + " - puissance : " + num(factionPower(name)) + " / " + num(float64(size(name))*powerMax))
	var allies, enemies []string
	for _, other := range keys(factions) {
		switch relation(name, other) {
		case "allie":
			allies = append(allies, other)
		case "ennemi":
			enemies = append(enemies, other)
		}
	}
	return "Allies : " + orNone(allies) + " - ennemis : " + orNone(enemies)
}

func orNone(list []string) string {
	if len(list) == 0 {
		return "aucun"
	}
	return strings.Join(list, ", ")
}

func list(p Player, _, _ string) string {
	names := keys(factions)
	if len(names) == 0 {
		return "Aucune faction pour le moment : /f creer <nom>."
	}
	for _, name := range names {
		p.Tell(name + " - " + itoa(size(name)) + " membre(s) - terres " + itoa(land(name)) + " - puissance " + num(factionPower(name)))
	}
	return itoa(len(names)) + " faction(s)."
}

// Les chunks alentour : + vous, # les vôtres, A un allié, X un ennemi, o une autre faction, S la zone sûre.
func carte(p Player, _, _ string) string {
	cx, cz, _, ok := here(p)
	if !ok {
		return "Position inconnue."
	}
	mine := factionOf[p.Name]
	for dz := -4; dz <= 4; dz++ {
		line := ""
		for dx := -6; dx <= 6; dx++ {
			sign := "-"
			owner, claimed := claims[chunkKey(cx+dx, cz+dz)]
			switch {
			case dx == 0 && dz == 0:
				sign = "+"
			case safe(cx+dx, cz+dz):
				sign = "S"
			case claimed:
				switch relation(mine, owner) {
				case "membre":
					sign = "#"
				case "allie":
					sign = "A"
				case "ennemi":
					sign = "X"
				default:
					sign = "o"
				}
			}
			line += sign + " "
		}
		p.Tell(line)
	}
	return "+ vous   # vos terres   A allie   X ennemi   o autre faction   S zone sure"
}

// ------------------------------------------------------------------------------------------------ côté serveur

func serveur() {
	powerMax = server.SettingNum("power_max", 10)
	powerStart = math.Min(powerMax, server.SettingNum("power_depart", 10))
	powerDeath = server.SettingNum("power_mort", 4)
	powerEvery = int(server.SettingNum("power_minutes", 5) * 60)
	safeRadius = int(server.SettingNum("zone_sure", 1))
	homeDelay = int(server.SettingNum("delai_base", 5))
	friendlyFire = server.SettingBool("amis_frappent", false)
	allyAccess = server.SettingBool("allies_ouvrent", true)

	server.SetRule("pvp", server.SettingBool("pvp", true))
	if !server.SettingBool("mobs", true) {
		server.SetRule("mobs", false)
	}
	if !server.SettingBool("regen", true) {
		server.SetRule("regen", false)
	}

	load()
	sub = subCommands()

	server.Command("f", "Factions : /f aide pour tout savoir", func(p Player, args string) string {
		words := split(args, " ")
		name, arg := "aide", ""
		if len(words) > 0 {
			name = words[0]
		}
		if len(words) > 1 {
			arg = words[1]
		}
		fn, ok := sub[name]
		if !ok {
			return "Commande inconnue : /f " + name + ". Tapez /f aide."
		}
		rest := ""
		if len(args) > len(name)+1 {
			rest = args[len(name)+1:]
		}
		return fn(p, arg, rest)
	})

	// La vie du monde.
	server.OnJoin(func(p Player) {
		p.SetMode("survie")
		if spawn == nil {
			// Le premier joueur arrive au point de départ du monde : la zone sûre s'étend autour.
			if x, _, z, ok := p.Pos(); ok {
				cx, cz := chunkOf(x, z)
				spawn = &[2]int{cx, cz}
				server.StoreSet("spawn", itoa(cx)+","+itoa(cz))
			}
		}
		if mine := factionOf[p.Name]; mine != "" {
			p.Tell("Faction " + mine + " - /f aide pour les commandes.")
		} else {
			p.Tell("Bienvenue ! /f creer <nom> fonde votre faction, /f aide dit tout.")
		}
	})

	guard := func(p Player, x, _, z int, _ string) bool {
		if ok, why := allowed(p, x, z); !ok {
			p.Info(why)
			return false
		}
		return true
	}
	server.OnBreak(guard)
	server.OnPlace(guard)
	// Chez les autres, on n'ouvre ni coffre ni porte et l'on n'actionne rien.
	server.OnInteract(func(p Player, x, _, z int, _ string) bool {
		cx, cz := chunkOf(float64(x), float64(z))
		owner, ok := claims[chunkKey(cx, cz)]
		if ok && owner != factionOf[p.Name] && !(allyAccess && relation(factionOf[p.Name], owner) == "allie") {
			p.Info("Ces terres sont a la faction " + owner + ".")
			return false
		}
		return true
	})

	// Pas de coup entre membres ou alliés, ni dans la zone sûre.
	server.OnHit(func(p Player, victim string) bool {
		r := relation(factionOf[p.Name], factionOf[victim])
		if !friendlyFire && (r == "membre" || r == "allie") {
			p.Info(victim + " est de votre camp.")
			return false
		}
		cx, cz, _, here1 := here(p)
		var ox, oz int
		here2 := false
		if other, ok := named(victim); ok {
			ox, oz, _, here2 = here(other)
		}
		if (here1 && safe(cx, cz)) || (here2 && safe(ox, oz)) {
			p.Info("On ne se bat pas dans la zone sure.")
			return false
		}
		return true
	})

	server.OnDeath(func(p Player, killer string) {
		setPower(p.Name, powerOf(p.Name)-powerDeath)
		p.Tell("Vous perdez " + num(powerDeath) + " de puissance (" + num(powerOf(p.Name)) + " / " + num(powerMax) + ").")
		if mine := factionOf[p.Name]; mine != "" && float64(land(mine)) > factionPower(mine) {
			tellFaction(mine, "Attention : la faction tient "+itoa(land(mine))+" terres pour "+num(factionPower(mine))+" de puissance. On peut vous en prendre !")
		}
	})

	ticks, where, online := 0, map[string]string{}, map[string]int{}
	server.OnTick(func() {
		ticks++
		if ticks%20 != 0 {
			return
		}
		for _, p := range server.Players() {
			cx, cz, _, ok := here(p)
			if !ok {
				continue
			}
			// On prévient le joueur quand il change de territoire.
			now := territory(cx, cz)
			if before, seen := where[p.Name]; before != now {
				if seen {
					p.Info("~ " + now + " ~")
				}
				where[p.Name] = now
			}
			// La puissance revient avec le temps passé en jeu.
			online[p.Name]++
			if online[p.Name] >= powerEvery {
				online[p.Name] = 0
				if powerOf(p.Name) < powerMax {
					setPower(p.Name, powerOf(p.Name)+1)
					p.Tell("Votre puissance remonte : " + num(powerOf(p.Name)) + " / " + num(powerMax) + ".")
				}
			}
			// Retour à la base : il faut être resté sur place.
			if t := going[p.Name]; t != nil {
				x, _, z, _ := p.Pos()
				if math.Abs(x-t.x) > 0.5 || math.Abs(z-t.z) > 0.5 {
					delete(going, p.Name)
					p.Info("Vous avez bouge : retour annule.")
				} else {
					t.left--
					if t.left <= 0 {
						delete(going, p.Name)
						if f := factions[factionOf[p.Name]]; f != nil && f.home != nil {
							p.Teleport(f.home[0], f.home[1]+0.2, f.home[2])
						}
					}
				}
			}
			head := "Sans faction (/f creer)"
			if mine := factionOf[p.Name]; mine != "" {
				head = mine + " - terres " + itoa(land(mine)) + " / " + num(factionPower(mine))
			}
			p.Send("etat", head+" - puissance "+num(powerOf(p.Name))+" / "+num(powerMax)+" - "+now)
		}
	})
}

// ------------------------------------------------------------------------------------------------ côté écran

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
