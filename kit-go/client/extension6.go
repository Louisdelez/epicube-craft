package client

import "github.com/Louisdelez/epicube-craft/kit-go"

// La vague 5 du plan des extensions (docs/plan-extensions.md) : agir comme le joueur, lire et changer le chat,
// montrer des effets chez soi.
//
// Agir demande "actions": true dans extension.json : le joueur le voit avant de l'allumer. Un serveur peut le
// refuser (la règle extensions_agissantes) : ces appels rendent alors une erreur, CanAct est faux, et les
// extensions marquées "triche": true ne tournent plus. Les actions passent au rythme d'un joueur : vingt par
// seconde au plus, toutes extensions comprises (une ligne du chat en vaut dix) ; le serveur juge chacune comme
// si le joueur l'avait faite.

// Les gestes du joueur : Press et Hold.
const (
	GestureForward  = "avancer"
	GestureBack     = "reculer"
	GestureLeft     = "gauche"
	GestureRight    = "droite"
	GestureJump     = "sauter"
	GestureSprint   = "courir"
	GestureSneak    = "accroupir"
	GestureAttack   = "attaquer"
	GestureUse      = "utiliser"
	GestureDrop     = "jeter"
	GestureSwapHand = "mains"
)

// CanAct dit si l'extension peut agir ici (sa permission, et le serveur).
func CanAct() bool { return first(call(epicube.OpECanAct)).Truth() }

// InGame dit si le jeu a la souris : aucun menu, aucun écran du jeu ou d'extension, pas le chat. Une extension
// qui lit Buttons() pour agir en jeu (un clic droit) doit le vérifier.
func InGame() bool { return first(call(epicube.OpEInGame)).Truth() }

// MyName rend le nom du joueur.
func MyName() string { return first(call(epicube.OpEMyName)).Text() }

// Pending : les actions encore en file.
func Pending() int { return first(call(epicube.OpEPending)).Int() }

// Press fait un geste d'une image, comme une touche frappée ou un clic : il passe dans la file d'actions.
func Press(gesture string) { call(epicube.OpEPress, gesture) }

// Hold tient un geste pendant cette image (le redemander à chaque OnHUD tant qu'il dure), comme une touche
// tenue : avancer, sauter, utiliser (pêcher, manger, bander l'arc).
func Hold(gesture string) { call(epicube.OpEHold, gesture, true) }

// ClickSlot clique une case de l'écran ouvert ("slot:4", "cont:12", "grille:0", "resultat"...) : clic droit,
// Maj-clic.
func ClickSlot(slot string, right, shift bool) { call(epicube.OpEClickSlot, slot, right, shift) }

// SwapSlot échange une case de l'écran ouvert avec la case hotbar (0 à 8) de la barre rapide.
func SwapSlot(slot string, hotbar int) { call(epicube.OpESwapSlot, slot, hotbar) }

// SwapOffhand échange une case de l'écran ouvert avec la main gauche.
func SwapOffhand(slot string) { call(epicube.OpESwapSlot, slot, "main-gauche") }

// Select choisit la case 0 à 8 de la barre rapide.
func Select(i int) { call(epicube.OpESelect, i) }

// LookAt tourne le regard du joueur pour cette image : un cap (degrés, comme Look) et une inclinaison.
func LookAt(heading, pitch float64) { call(epicube.OpELookAt, heading, pitch) }

// Put pose l'objet tenu contre une face ("est", "ouest", "haut", "bas", "sud", "nord") du bloc en x, y, z, comme
// un clic droit sur cette face (il ouvre aussi un coffre, actionne un levier).
func Put(x, y, z float64, face string) { call(epicube.OpEPut, x, y, z, face) }

// Attack frappe une créature ou un joueur par son numéro (le serveur vérifie la portée).
func Attack(id int) { call(epicube.OpEAttack, id) }

// Say envoie une ligne dans le chat (une commande si elle commence par « / ») ; deux par seconde au plus.
func Say(text string) { call(epicube.OpESay, text) }

// Trade accepte l'offre numéro i du marchand avec qui l'on commerce.
func Trade(i int) { call(epicube.OpETrade, i) }

// Craft fabrique une recette (son numéro, comme Recipes) depuis l'inventaire ; fill la met plutôt dans la grille de
// l'écran ouvert, all : autant que possible.
func Craft(recipe int, fill, all bool) { call(epicube.OpECraft, recipe, fill, all) }

// Lock verrouille une case pour cette image ("slot:3") : elle ne se prend, ne se jette ni ne s'échange plus.
func Lock(slot string) { call(epicube.OpELock, slot) }

// WalkInScreens laisse marcher pendant cette image avec un écran du jeu ouvert (pas le chat).
func WalkInScreens() { call(epicube.OpEWalk) }

// ThroughPlants : pendant cette image, l'herbe et les fleurs n'arrêtent plus les coups portés aux créatures.
func ThroughPlants() { call(epicube.OpEThroughPlants) }

// -------------------------------------------------------------------------------------------------------- chat

// OnChat : une ligne arrive dans le chat (kind : 0 un joueur, puis les natures du jeu). Pendant l'appel, ChatRewrite
// la change et ChatHide la cache.
func OnChat(f func(text string, kind int)) {
	On("chat", func(a []epicube.Val) bool {
		f(epicube.At(a, 0).Text(), epicube.At(a, 1).Int())
		return true
	})
}

// ChatRewrite remplace la ligne en cours (seulement dans OnChat).
func ChatRewrite(text string) { call(epicube.OpEChatRewrite, text) }

// ChatHide cache la ligne en cours (seulement dans OnChat).
func ChatHide() { call(epicube.OpEChatHide) }

// ChatInput rend ce que le joueur tape ; ok est faux quand le chat est fermé.
func ChatInput() (text string, ok bool) {
	v := first(call(epicube.OpEChatInput))
	return v.Text(), !v.IsNil()
}

// SetChatInput remplace ce que le joueur tape (le chat ouvert).
func SetChatInput(text string) { call(epicube.OpESetChatInput, text) }

// ChatHeads montre pendant cette image le visage de qui parle devant ses lignes.
func ChatHeads() { call(epicube.OpEChatHeads) }

// ------------------------------------------------------------------------------------------- effets chez soi

// HideEntity cache une créature chez soi pendant secs secondes (5 au plus), le temps que le serveur dise ce
// qu'elle devient.
func HideEntity(id int, secs float64) { call(epicube.OpEHideEntity, id, secs) }

// LocalHit fait rougir une créature tout de suite, avant la réponse du serveur.
func LocalHit(id int) { call(epicube.OpELocalHit, id) }

// KeyName rend le nom de la touche d'un réglage « touche » (sa place sur le clavier), et le nom qu'attend KeyDown.
func KeyName(setting string) (shown, code string) {
	v := call(epicube.OpEKeyName, setting)
	return epicube.At(v, 0).Text(), epicube.At(v, 1).Text()
}

// ------------------------------------------------------------------------------- lire une autre extension

// LoadOf lit la mémoire (dans ce monde) d'une autre extension, nommée dans "lit" de son extension.json.
func LoadOf(ext, key string) (string, bool) {
	v := first(call(epicube.OpELoadOf, ext, key))
	return v.Text(), !v.IsNil()
}

// FilesOf : les fichiers du dossier d'une autre extension nommée dans "lit".
func FilesOf(ext string) []string {
	var out []string
	for _, v := range call(epicube.OpEFilesOf, ext) {
		out = append(out, v.Text())
	}
	return out
}

// ReadFileOf lit un fichier du dossier d'une autre extension nommée dans "lit".
func ReadFileOf(ext, name string) (string, bool) {
	v := first(call(epicube.OpEReadFileOf, ext, name))
	return v.Text(), !v.IsNil()
}
