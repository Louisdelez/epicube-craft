--!strict
-- Les touches du jeu (client/src/controls.rs) : une par action, dans le meme ordre, avec les memes noms et
-- les memes touches de depart. On les change dans Parametres > Controles ; le choix est un attribut du joueur
-- (EpicubeTouches), garde d'une visite a l'autre avec les autres reglages.
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")

local moi = Players.LocalPlayer
local Touches = {}

-- { nom, titre, touche de depart, possible sur Roblox }. Pas de micro ni de barre des amis dans l'experience :
-- aucune voix ni aucun nom ne passent.
Touches.TABLE = {
	{ "avancer", "Avancer", "W", true },
	{ "reculer", "Reculer", "S", true },
	{ "gauche", "Aller à gauche", "A", true },
	{ "droite", "Aller à droite", "D", true },
	{ "sauter", "Sauter, nager, monter en vol", "Space", true },
	{ "courir", "Courir", "LeftShift", true },
	{ "descendre", "S'accroupir, descendre en vol", "LeftControl", true },
	{ "inventaire", "Inventaire", "E", true },
	{ "jeter", "Jeter l'objet tenu", "Q", true },
	{ "chat", "Ouvrir le chat", "T", true },
	{ "parler", "Parler au micro", "V", false },
	{ "informations", "Informations à l'écran", "F3", true },
	{ "mode", "Changer de mode de jeu", "F4", true },
	{ "bordures", "Bordures des chunks", "F6", true },
	{ "amis", "Barre des amis", "O", false },
	{ "vue", "Changer de vue", "F5", true },
	{ "case1", "Barre rapide : case 1", "One", true },
	{ "case2", "Barre rapide : case 2", "Two", true },
	{ "case3", "Barre rapide : case 3", "Three", true },
	{ "case4", "Barre rapide : case 4", "Four", true },
	{ "case5", "Barre rapide : case 5", "Five", true },
	{ "case6", "Barre rapide : case 6", "Six", true },
	{ "case7", "Barre rapide : case 7", "Seven", true },
	{ "case8", "Barre rapide : case 8", "Eight", true },
	{ "case9", "Barre rapide : case 9", "Nine", true },
}
Touches.COMPTE = #Touches.TABLE

local index: { [string]: number } = {}
for i, t in Touches.TABLE do
	index[t[1]] = i
end

-- Les touches choisies, lues dans l'attribut : « nom=Touche;nom=Touche ».
local choisies: { [string]: Enum.KeyCode } = {}
local function lire()
	choisies = {}
	local texte = moi:GetAttribute("EpicubeTouches")
	if typeof(texte) ~= "string" then
		return
	end
	for nom, touche in string.gmatch(texte, "(%w+)=(%w+)") do
		local ok, code = pcall(function()
			return (Enum.KeyCode :: any)[touche]
		end)
		if index[nom] and ok and code then
			choisies[nom] = code
		end
	end
end
lire()
moi:GetAttributeChangedSignal("EpicubeTouches"):Connect(lire)

local function ecrire()
	local morceaux = {}
	for _, t in Touches.TABLE do
		local c = choisies[t[1]]
		if c then
			table.insert(morceaux, `{t[1]}={c.Name}`)
		end
	end
	moi:SetAttribute("EpicubeTouches", table.concat(morceaux, ";"))
end

-- La touche d'une action.
function Touches.de(nom: string): Enum.KeyCode
	local c = choisies[nom]
	if c then
		return c
	end
	local i = index[nom]
	return if i then (Enum.KeyCode :: any)[Touches.TABLE[i][3]] else (Enum.KeyCode :: any).Unknown
end

-- Cette touche est-elle celle de l'action ?
function Touches.est(nom: string, code: Enum.KeyCode): boolean
	return code.Value ~= 0 and Touches.de(nom) == code
end

-- La touche de l'action est-elle enfoncee ?
function Touches.tenue(nom: string): boolean
	return UserInputService:IsKeyDown(Touches.de(nom))
end

-- Le nom d'une touche, comme le jeu l'ecrit (controls.rs, key_name).
local NOMS: { [string]: string } = {
	Space = "Espace",
	Tab = "Tab",
	CapsLock = "Verr. maj",
	LeftShift = "Maj gauche",
	RightShift = "Maj droite",
	LeftControl = "Ctrl gauche",
	RightControl = "Ctrl droite",
	LeftAlt = "Alt gauche",
	RightAlt = "Alt droite",
	Up = "Flèche haut",
	Down = "Flèche bas",
	Left = "Flèche gauche",
	Right = "Flèche droite",
	Insert = "Inser",
	Delete = "Suppr",
	Home = "Début",
	End = "Fin",
	PageUp = "Page haut",
	PageDown = "Page bas",
	Return = "Entrée",
	Backspace = "Retour arr.",
	Zero = "0",
	One = "1",
	Two = "2",
	Three = "3",
	Four = "4",
	Five = "5",
	Six = "6",
	Seven = "7",
	Eight = "8",
	Nine = "9",
}
function Touches.nomDe(code: Enum.KeyCode): string
	local n = code.Name
	if NOMS[n] then
		return NOMS[n]
	end
	local pave = string.match(n, "^Keypad(.+)$")
	if pave then
		return "Pavé " .. (NOMS[pave] or pave)
	end
	return n
end

function Touches.affichee(i: number): string
	return Touches.nomDe(Touches.de(Touches.TABLE[i][1]))
end

-- Une touche donnee a deux actions (le jeu l'ecrit en rouge).
function Touches.conflit(i: number): boolean
	local c = Touches.de(Touches.TABLE[i][1])
	for j, t in Touches.TABLE do
		if j ~= i and t[4] and Touches.de(t[1]) == c then
			return true
		end
	end
	return false
end

-- Les touches que l'on peut donner a une action : pas Echap ni « / », que Roblox garde pour lui.
function Touches.permise(code: Enum.KeyCode): boolean
	return code.Value ~= 0 and code ~= Enum.KeyCode.Escape and code ~= Enum.KeyCode.Slash and code.Value < 1000 -- le clavier ; pas la manette
end

function Touches.changer(i: number, code: Enum.KeyCode)
	local t = Touches.TABLE[i]
	if code.Name == t[3] then
		choisies[t[1]] = nil
	else
		choisies[t[1]] = code
	end
	ecrire()
end

function Touches.reinitialiser()
	choisies = {}
	ecrire()
end

return Touches
