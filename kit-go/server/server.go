// Package server : ce qu'un mod fait dans le monde, et tout ce que fait un plugin. Le serveur exécute ce code ;
// les joueurs ne voient que ce qu'il change.
//
//	package main
//
//	import "github.com/Louisdelez/epicube-craft/kit-go/server"
//
//	func main() {}
//
//	func init() {
//		server.Start(func() {
//			server.OnJoin(func(p server.Player) { p.Tell("Bienvenue " + p.Name + " !") })
//			server.Command("soin", "Rend toute sa vie", func(p server.Player, args string) string {
//				p.SetHealth(20)
//				return "Te voilà guéri."
//			})
//		})
//	}
//
// Ce qui ajoute du contenu (blocs, objets, recettes, minerais, créatures) se déclare dans la fonction de Start,
// et n'est permis qu'aux mods : un plugin ne change que les règles et le déroulement des parties.
package server

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go"
)

type Val = epicube.Val

func call(op uint32, args ...any) []Val { return epicube.Call(op, args...) }

func first(v []Val) Val { return epicube.At(v, 0) }

// Start déclare ce que fait le mod (ou le plugin) au démarrage du serveur : on y déclare ses blocs, ses
// objets, ses commandes, et on y écoute les événements.
func Start(f func()) { epicube.OnStart("serveur", f) }

// Log écrit dans le journal du serveur.
func Log(text string) { call(epicube.OpLog, text) }

// ------------------------------------------------------------------------------------------------ joueurs

// Player est un joueur connecté.
type Player struct {
	ID   uint32
	Name string
}

func playerOf(a []Val) (Player, bool) {
	if len(a) >= 2 && a[0].Kind == epicube.Num && a[1].Kind == epicube.Str {
		return Player{ID: uint32(a[0].N), Name: a[1].S}, true
	}
	return Player{}, false
}

// Players rend les joueurs connectés.
func Players() []Player {
	v := call(epicube.OpPlayers)
	out := make([]Player, 0, len(v)/2)
	for i := 0; i+1 < len(v); i += 2 {
		out = append(out, Player{ID: uint32(v[i].N), Name: v[i+1].S})
	}
	return out
}

// Find rend le joueur connecté de ce pseudo.
func Find(name string) (Player, bool) {
	for _, p := range Players() {
		if p.Name == name {
			return p, true
		}
	}
	return Player{}, false
}

// Pos rend sa position ; ok est faux s'il est parti.
func (p Player) Pos() (x, y, z float64, ok bool) {
	v := call(epicube.OpPos, p.ID)
	if len(v) < 3 {
		return 0, 0, 0, false
	}
	return v[0].N, v[1].N, v[2].N, true
}

func (p Player) Teleport(x, y, z float64) bool { return first(call(epicube.OpTeleport, p.ID, x, y, z)).Truth() }

// Give lui donne n exemplaires d'un objet : son mot dans /donner, ou « mod:objet ».
func (p Player) Give(item string, n int) bool { return first(call(epicube.OpGive, p.ID, item, n)).Truth() }

// GiveEnchanted lui donne un objet enchanté.
func (p Player) GiveEnchanted(item, enchant string, level int) bool {
	return first(call(epicube.OpGive, p.ID, item, 1, enchant, level)).Truth()
}

// Tell écrit une ligne dans son chat.
func (p Player) Tell(text string) { call(epicube.OpTell, p.ID, text) }

// Info affiche un message au centre de son écran.
func (p Player) Info(text string) { call(epicube.OpInfo, p.ID, text) }

// Health rend sa vie (de 0 à 20).
func (p Player) Health() float64 { return first(call(epicube.OpHealth, p.ID)).Float() }

func (p Player) SetHealth(v float64) { call(epicube.OpSetHealth, p.ID, v) }

// Hunger rend sa faim (de 0 à 20).
func (p Player) Hunger() float64 { return first(call(epicube.OpHunger, p.ID)).Float() }

func (p Player) SetHunger(v float64) { call(epicube.OpSetHunger, p.ID, v) }

// Mode rend son mode de jeu : "survie", "creatif", "aventure" ou "spectateur".
func (p Player) Mode() string { return first(call(epicube.OpMode, p.ID)).Text() }

func (p Player) SetMode(mode string) { call(epicube.OpSetMode, p.ID, mode) }

func (p Player) Kick(reason string) { call(epicube.OpKick, p.ID, reason) }

// Send envoie un message au côté écran de ce mod, chez ce joueur (client.OnMessage). Pas pour un plugin.
func (p Player) Send(name, data string) { call(epicube.OpSend, p.ID, name, data) }

func (p Player) Online() bool { return first(call(epicube.OpOnline, p.ID)).Truth() }

// Count rend combien il porte de cet objet.
func (p Player) Count(item string) int { return first(call(epicube.OpCount, p.ID, item)).Int() }

// Take lui prend n exemplaires d'un objet ; faux, et rien n'est pris, s'il n'en a pas assez.
func (p Player) Take(item string, n int) bool { return first(call(epicube.OpTake, p.ID, item, n)).Truth() }

// Held rend l'objet qu'il tient ("" : main vide).
func (p Player) Held() string { return first(call(epicube.OpHeld, p.ID)).Text() }

// Dimension rend le numéro de son monde : 0 la surface, 1 Yomi, 2 Takamagahara, plus loin ceux des pays et des mods.
func (p Player) Dimension() int { return first(call(epicube.OpDimension, p.ID)).Int() }

// World rend le nom de son monde : « surface », « yomi », « takama », « mod:monde ».
func (p Player) World() string {
	v := call(epicube.OpDimension, p.ID)
	if len(v) < 2 {
		return ""
	}
	return v[1].Text()
}

// Travel l'envoie dans un monde, à l'endroit qui répond au sien ; il garde tout ce qu'il porte.
func (p Player) Travel(world string) bool { return first(call(epicube.OpTravel, p.ID, world)).Truth() }

// TravelTo l'envoie à un endroit précis d'un monde.
func (p Player) TravelTo(world string, x, y, z float64) bool {
	return first(call(epicube.OpTravel, p.ID, world, x, y, z)).Truth()
}

// Sound lui fait entendre un bruitage : un son du jeu, ou « mod:fichier ».
func (p Player) Sound(name string, volume float64) { call(epicube.OpSound, p.ID, name, volume) }

// Damage lui retire de la vie, sans que son armure n'y change rien.
func (p Player) Damage(amount float64) { call(epicube.OpDamage, p.ID, amount) }

// SetHome fixe l'endroit où il revient après sa mort.
func (p Player) SetHome(x, y, z float64) { call(epicube.OpSetHome, p.ID, x, y, z) }

// Clear vide son inventaire et retire son armure.
func (p Player) Clear() { call(epicube.OpClear, p.ID) }

// Enchant enchante l'objet qu'il tient (« tranchant », « solidite »...).
func (p Player) Enchant(name string, level int) bool {
	return first(call(epicube.OpEnchant, p.ID, name, level)).Truth()
}

// TakeHeld lui prend la pile qu'il tient : son nom, son nombre, et un jeton qui la décrit entière (usure et
// enchantements compris), à rendre tel quel à GiveStack.
func (p Player) TakeHeld() (item string, n int, token string, ok bool) {
	v := call(epicube.OpTakeHeld, p.ID)
	if len(v) < 3 {
		return "", 0, "", false
	}
	return v[0].S, v[1].Int(), v[2].S, true
}

// GiveStack lui rend une pile décrite par un jeton de TakeHeld.
func (p Player) GiveStack(token string) bool { return first(call(epicube.OpGiveStack, p.ID, token)).Truth() }

// IsOp : opérateur du serveur, ou hôte de la partie.
func (p Player) IsOp() bool { return first(call(epicube.OpIsOp, p.ID)).Truth() }

// ------------------------------------------------------------------------------------------------ tous

// Say écrit une ligne dans le chat de tous.
func Say(text string) { call(epicube.OpSay, text) }

// Announce affiche un message au centre de l'écran de tous.
func Announce(text string) { call(epicube.OpInfo, nil, text) }

// SetRule change une règle de la partie : "pvp" (combat entre joueurs), "regen" (la vie remonte seule),
// "mobs" (les créatures naissent d'elles-mêmes).
func SetRule(name string, on bool) { call(epicube.OpRule, name, on) }

// ------------------------------------------------------------------------------------------------ événements

// On écoute un événement par son nom, avec ses valeurs brutes (voir epicube.On).
func On(event string, f func(a []Val) bool) { epicube.On(event, f) }

func word(a []Val, i int) string { return epicube.At(a, i).Text() }

func cell(a []Val, i int) (int, int, int) {
	return epicube.At(a, i).Int(), epicube.At(a, i+1).Int(), epicube.At(a, i+2).Int()
}

// OnJoin : un joueur arrive.
func OnJoin(f func(p Player)) {
	On("join", func(a []Val) bool {
		if p, ok := playerOf(a); ok {
			f(p)
		}
		return true
	})
}

// OnLeave : un joueur part.
func OnLeave(f func(p Player)) {
	On("leave", func(a []Val) bool {
		if p, ok := playerOf(a); ok {
			f(p)
		}
		return true
	})
}

// OnChat : un joueur écrit. Rendre false : le message n'est pas diffusé.
func OnChat(f func(p Player, text string) bool) {
	On("chat", func(a []Val) bool {
		p, ok := playerOf(a)
		return !ok || f(p, word(a, 2))
	})
}

// OnBreak : un joueur casse un bloc. Rendre false : le bloc reste.
func OnBreak(f func(p Player, x, y, z int, block string) bool) {
	On("break", func(a []Val) bool {
		p, ok := playerOf(a)
		x, y, z := cell(a, 2)
		return !ok || f(p, x, y, z, word(a, 5))
	})
}

// OnPlace : un joueur pose un bloc. Rendre false : il n'est pas posé.
func OnPlace(f func(p Player, x, y, z int, block string) bool) {
	On("place", func(a []Val) bool {
		p, ok := playerOf(a)
		x, y, z := cell(a, 2)
		return !ok || f(p, x, y, z, word(a, 5))
	})
}

// OnInteract : clic droit sur un bloc. Rendre false : le jeu n'en fait rien.
func OnInteract(f func(p Player, x, y, z int, block string) bool) {
	On("interact", func(a []Val) bool {
		p, ok := playerOf(a)
		x, y, z := cell(a, 2)
		return !ok || f(p, x, y, z, word(a, 5))
	})
}

// OnUse : clic droit en tenant un objet. Rendre false : le jeu n'en fait rien.
func OnUse(f func(p Player, item string) bool) {
	On("use", func(a []Val) bool {
		p, ok := playerOf(a)
		return !ok || f(p, word(a, 2))
	})
}

// OnHit : un joueur en frappe un autre (son pseudo). Rendre false : le coup n'est pas porté.
func OnHit(f func(p Player, victim string) bool) {
	On("hit", func(a []Val) bool {
		p, ok := playerOf(a)
		return !ok || f(p, word(a, 2))
	})
}

// OnDeath : un joueur meurt ; killer : le pseudo de qui l'a tué, ou "".
func OnDeath(f func(p Player, killer string)) {
	On("death", func(a []Val) bool {
		if p, ok := playerOf(a); ok {
			f(p, word(a, 2))
		}
		return true
	})
}

// OnRespawn : un joueur revient après sa mort.
func OnRespawn(f func(p Player)) {
	On("respawn", func(a []Val) bool {
		if p, ok := playerOf(a); ok {
			f(p)
		}
		return true
	})
}

// OnMobDeath : une créature meurt (« cerf », « oni », « mod:golem »...), et où.
func OnMobDeath(f func(mob string, x, y, z float64)) {
	On("mob_death", func(a []Val) bool {
		f(word(a, 0), epicube.At(a, 1).Float(), epicube.At(a, 2).Float(), epicube.At(a, 3).Float())
		return true
	})
}

// OnMessage : un message du côté écran de ce mod (client.Send).
func OnMessage(f func(p Player, name, data string)) {
	On("message", func(a []Val) bool {
		if p, ok := playerOf(a); ok {
			f(p, word(a, 2), word(a, 3))
		}
		return true
	})
}

// OnTick : vingt fois par seconde.
func OnTick(f func()) {
	On("tick", func([]Val) bool {
		f()
		return true
	})
}

// Emit lance un événement à tous les mods et plugins qui l'écoutent (et à soi-même) ; name a la forme
// « auteur:evenement ». Il est livré une fois l'appel en cours fini.
func Emit(name, data string) { call(epicube.OpEmit, name, data) }

// OnEvent écoute un événement lancé par un mod ou un plugin (Emit) : son texte, et l'identifiant de qui l'a lancé.
func OnEvent(name string, f func(data, from string)) {
	On(name, func(a []Val) bool {
		f(word(a, 0), word(a, 1))
		return true
	})
}

// Command déclare la commande /name. La fonction reçoit le joueur et le reste de la ligne ; ce qu'elle rend lui
// est affiché.
func Command(name, help string, f func(p Player, args string) string) {
	full := first(call(epicube.OpCommand, name, help)).Text()
	if full == "" {
		full = name
	}
	epicube.AddCommand(full, func(a []Val) string {
		p, ok := playerOf(a)
		if !ok {
			return ""
		}
		return f(p, word(a, 2))
	})
}

// ------------------------------------------------------------------------------------------------ mods et plugins

// Loaded rend la version d'un mod ou d'un plugin chargé sur ce serveur ; ok est faux s'il n'y est pas.
func Loaded(id string) (version string, ok bool) {
	v := first(call(epicube.OpLoaded, id))
	return v.Text(), v.Kind == epicube.Str
}

// LoadedAll rend tous les mods et plugins chargés : identifiant -> version.
func LoadedAll() map[string]string {
	v := call(epicube.OpLoaded)
	out := map[string]string{}
	for i := 0; i+1 < len(v); i += 2 {
		out[v[i].S] = v[i+1].S
	}
	return out
}

// ------------------------------------------------------------------------------------------------ mémoire, réglages

// StoreGet lit la mémoire du mod, enregistrée avec le monde.
func StoreGet(key string) (string, bool) {
	v := first(call(epicube.OpStoreGet, key))
	return v.Text(), v.Kind == epicube.Str
}

// StoreSet écrit dans la mémoire du mod (1024 clés, 64 Ko par valeur).
func StoreSet(key, value string) { call(epicube.OpStoreSet, key, value) }

// StoreDelete efface une clé de la mémoire du mod.
func StoreDelete(key string) { call(epicube.OpStoreSet, key, nil) }

// Setting rend un réglage choisi par l'hôte (les « reglages » du mod.json) ; ok est faux s'il a gardé la valeur
// par défaut.
func Setting(key string) (string, bool) { return StoreGet("reglage." + key) }

// SettingBool rend un réglage oui/non, sinon def.
func SettingBool(key string, def bool) bool {
	v, ok := Setting(key)
	if !ok {
		return def
	}
	return v == "oui" || v == "1" || v == "true"
}

// SettingNum rend un réglage nombre, sinon def.
func SettingNum(key string, def float64) float64 {
	v, ok := Setting(key)
	if !ok {
		return def
	}
	n, err := strconv.ParseFloat(strings.TrimSpace(v), 64)
	if err != nil {
		return def
	}
	return n
}

// SettingText rend un réglage texte ou choix, sinon def.
func SettingText(key, def string) string {
	if v, ok := Setting(key); ok {
		return v
	}
	return def
}

// Config rend une valeur du fichier de configuration : le config.json du mod ou du plugin, recouvert par celui de
// l'administrateur (plugins/config/<id>.json ou mods/config/<id>.json, créé au premier lancement).
func Config(key string) Val { return first(call(epicube.OpConfig, key)) }

// ConfigText rend une valeur texte de la configuration, sinon def.
func ConfigText(key, def string) string {
	v := Config(key)
	switch v.Kind {
	case epicube.Str:
		return v.S
	case epicube.Num:
		return strconv.FormatFloat(v.N, 'f', -1, 64)
	case epicube.Bool:
		return strconv.FormatBool(v.B)
	}
	return def
}

// ConfigNum rend une valeur nombre de la configuration, sinon def.
func ConfigNum(key string, def float64) float64 {
	v := Config(key)
	if v.Kind == epicube.Num {
		return v.N
	}
	if n, err := strconv.ParseFloat(v.Text(), 64); err == nil {
		return n
	}
	return def
}

// ConfigBool rend une valeur oui/non de la configuration, sinon def.
func ConfigBool(key string, def bool) bool {
	v := Config(key)
	switch v.Kind {
	case epicube.Bool:
		return v.B
	case epicube.Num:
		return v.N != 0
	case epicube.Str:
		return v.S == "oui" || v.S == "true" || v.S == "1"
	}
	return def
}

// ConfigList rend une liste de la configuration (["a", "b"] ou [1, 2]), ses éléments en texte ; nil si la clé
// manque ou n'est pas une liste.
func ConfigList(key string) []string {
	v := Config(key)
	if v.Kind != epicube.Str {
		return nil
	}
	return jsonList(v.S)
}

// ConfigJSON rend une valeur de la configuration telle qu'elle est écrite dans le fichier (un objet, une liste),
// à lire avec encoding/json.
func ConfigJSON(key string) string {
	v := Config(key)
	switch v.Kind {
	case epicube.Str:
		if strings.HasPrefix(v.S, "[") || strings.HasPrefix(v.S, "{") {
			return v.S
		}
		return strconv.Quote(v.S)
	case epicube.Num:
		return strconv.FormatFloat(v.N, 'f', -1, 64)
	case epicube.Bool:
		return strconv.FormatBool(v.B)
	}
	return "null"
}

// jsonList lit une liste JSON de textes, nombres ou booléens (sans listes ni objets dedans).
func jsonList(s string) []string {
	s = strings.TrimSpace(s)
	if !strings.HasPrefix(s, "[") || !strings.HasSuffix(s, "]") {
		return nil
	}
	s = strings.TrimSpace(s[1 : len(s)-1])
	out := []string{}
	for s != "" {
		var item string
		if s[0] == '"' {
			// La fin du texte : le premier guillemet qui n'est pas échappé.
			end := 1
			for end < len(s) && s[end] != '"' {
				if s[end] == '\\' {
					end++
				}
				end++
			}
			if end >= len(s) {
				return out
			}
			item, _ = strconv.Unquote(s[:end+1])
			s = s[end+1:]
		} else {
			end := strings.IndexByte(s, ',')
			if end < 0 {
				end = len(s)
			}
			item = strings.TrimSpace(s[:end])
			s = s[end:]
		}
		out = append(out, item)
		s = strings.TrimSpace(s)
		s = strings.TrimSpace(strings.TrimPrefix(s, ","))
	}
	return out
}

// ConfigKeys rend les clés du fichier de configuration.
func ConfigKeys() []string {
	var out []string
	for _, v := range call(epicube.OpConfig) {
		out = append(out, v.Text())
	}
	return out
}

// ------------------------------------------------------------------------------------------------ monde

// Le monde est celui du joueur de l'événement en cours (la surface, dans OnTick). Il se charge de lui-même là où
// le script lit ou écrit.

// BlockAt rend le nom du bloc à cet endroit ("air" s'il est vide).
func BlockAt(x, y, z int) string { return first(call(epicube.OpGetBlock, x, y, z)).Text() }

// SetBlock pose un bloc (« air » le retire).
func SetBlock(x, y, z int, block string) bool {
	return first(call(epicube.OpSetBlock, x, y, z, block)).Truth()
}

// Fill remplit un pavé du même bloc (200 000 blocs au plus) ; rend le nombre de blocs posés.
func Fill(x1, y1, z1, x2, y2, z2 int, block string) int {
	return first(call(epicube.OpFill, x1, y1, z1, x2, y2, z2, block)).Int()
}

// Top rend la hauteur du bloc plein le plus haut de la colonne : sous l'eau, celle du fond.
func Top(x, z int) int { return first(call(epicube.OpTop, x, z)).Int() }

// Time rend l'heure du jour, de 0 à 24.
func Time() float64 { return first(call(epicube.OpTime)).Float() }

func SetTime(hour float64) { call(epicube.OpSetTime, hour) }

// Spawn fait naître une créature du jeu (« cerf », « oni »...) ou d'un mod (« mod:golem »).
func Spawn(mob string, x, y, z float64) bool { return first(call(epicube.OpSpawn, mob, x, y, z)).Truth() }

// DropItem laisse tomber des objets.
func DropItem(item string, n int, x, y, z float64) { call(epicube.OpDrop, item, n, x, y, z) }

// Explode fait une explosion (puissance de 0,5 à 8).
func Explode(x, y, z, power float64) { call(epicube.OpExplode, x, y, z, power) }

// SoundAt fait entendre un bruitage autour d'un endroit.
func SoundAt(name string, x, y, z, volume float64) { call(epicube.OpSound, nil, name, volume, x, y, z) }

// Chest range des objets dans le coffre posé là (il est posé s'il n'y en a pas), dans une case libre au hasard.
func Chest(x, y, z int, item string, n int) bool {
	return first(call(epicube.OpChest, x, y, z, item, n)).Truth()
}

// Island bâtit une île ronde dans le ciel : un plateau et un socle qui s'effile vers le bas.
func Island(x, y, z, r int, block string) {
	if block == "" {
		block = "pierre"
	}
	for d := 0; d <= min(3, r); d++ {
		b := "pierre"
		if d == 0 {
			b = block
		}
		Fill(x-r+d, y-d, z-r+d, x+r-d, y-d, z+r-d, b)
	}
}

// Floor arrondit vers le bas, comme le font les positions de blocs.
func Floor(v float64) int { return int(math.Floor(v)) }
