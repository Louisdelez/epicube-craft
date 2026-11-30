--!strict
-- Les menus du jeu (client/src/menu.rs), a l'identique : l'ecran-titre (vagues seigaiha, grand soleil rouge,
-- petales de cerisier), « Jouer » (les modes a gauche, leurs parties a droite), la pause, et les parametres
-- avec leurs pages Son, Performances et Controles. Memes places, memes tailles, memes couleurs, memes mots.
-- Ce que Roblox garde pour lui (plein ecran, synchro, resolution) se montre en gris ; ce qui n'existe pas dans
-- l'experience (skin dessine, mods, micro, amis, creer une partie) n'y est pas, comme dans le navigateur.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local UserInputService = game:GetService("UserInputService")
local GuiService = game:GetService("GuiService")
local Workspace = game:GetService("Workspace")

local moi = Players.LocalPlayer
local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local Bruits = require(script.Parent:WaitForChild("Bruits"))
local Touches = require(script.Parent:WaitForChild("Touches"))
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Etat = liens:WaitForChild("Etat") :: RemoteEvent
local Choix = liens:WaitForChild("Choix") :: RemoteEvent
local Geste = liens:WaitForChild("Geste") :: RemoteEvent

local BLANC = { 1, 1, 1, 1 }
local GRIS = { 0.72, 0.74, 0.8, 1 }
local OR = { 1, 0.86, 0.36, 1 }
local DORE = { 0.85, 0.65, 0.16, 1 }
-- Les lettres du fond des menus (shared::blocks::t::SEIGAIHA).
local SEIGAIHA = 174

-- ---------------------------------------------------------------- les reglages

-- Les reglages, leurs valeurs de depart (settings.rs). Chacun est un attribut du joueur, que les autres
-- scripts lisent ; le serveur les garde d'une visite a l'autre.
local DEFAUT: { [string]: any } = {
	-- 4 morceaux au depart (le plus petit du jeu) : Roblox dessine chaque face en piece, et 8 morceaux
	-- font tomber l'image sous 20 par seconde. Chacun monte la vue dans les parametres.
	EpicubeVue = 4,
	EpicubeChamp = 70,
	EpicubeSensibilite = 1,
	EpicubeInterface = 0,
	EpicubeNuages = true,
	EpicubeBalancement = true,
	EpicubeEncre = true,
	EpicubeVolGeneral = 1,
	EpicubeVolMusique = 0.6,
	EpicubeVolBruitages = 1,
	EpicubeVolAmbiance = 0.7,
	EpicubeTouches = "",
}
for nom, v in DEFAUT do
	if moi:GetAttribute(nom) == nil then
		moi:SetAttribute(nom, v)
	end
end

local function valeur(nom: string): any
	local v = moi:GetAttribute(nom)
	if v == nil then
		return DEFAUT[nom]
	end
	return v
end

-- Garde les reglages chez le serveur, un instant apres le dernier changement.
local envoi = 0
local function garder()
	envoi += 1
	local moiEnvoi = envoi
	-- Le serveur n'en garde qu'un envoi toutes les cinq secondes.
	task.delay(6, function()
		if moiEnvoi == envoi then
			local t = {}
			for nom in DEFAUT do
				t[nom] = valeur(nom)
			end
			Choix:FireServer("reglages", t)
		end
	end)
end
for nom in DEFAUT do
	moi:GetAttributeChangedSignal(nom):Connect(garder)
end

local function regler(nom: string, v: any)
	if moi:GetAttribute(nom) ~= v then
		moi:SetAttribute(nom, v)
	end
end

-- La sensibilite de la souris, et la distance de vue, que la partie suit.
local function appliquerSensibilite()
	UserInputService.MouseDeltaSensitivity = valeur("EpicubeSensibilite")
end
moi:GetAttributeChangedSignal("EpicubeSensibilite"):Connect(appliquerSensibilite)
appliquerSensibilite()
local function envoyerVue()
	Geste:FireServer("vue", valeur("EpicubeVue"))
end
moi:GetAttributeChangedSignal("EpicubeVue"):Connect(envoyerVue)
-- A l'arrivee dans une partie (elle donne alors le mode de jeu), la partie apprend la distance choisie.
moi:GetAttributeChangedSignal("EpicubeMode"):Connect(function()
	task.delay(1, envoyerVue)
end)

-- ---------------------------------------------------------------- l'etat des menus

-- nil : on joue. Sinon « titre », « jouer », « pause » ou « parametres ».
local ecranMenu: string? = nil
-- Dans les parametres : la page (nil, « son », « perf », « controles ») et d'ou l'on vient.
local page: string? = nil
local depuisPause = false
-- L'action qui attend sa nouvelle touche (page des controles).
local attendTouche: number? = nil
-- La liste des parties, telle que le serveur la donne, et son numero.
local vue: { any }? = nil
local numeroListe = 0
local modeChoisi: string? = nil
local pageListe = 0
local defileModes = 0
local recherche = { mode = "", partie = "" }
local champ = 0
local etatListe: string? = nil
local erreur: string? = nil
local debut = os.clock()

local gui = Instance.new("ScreenGui")
gui.Name = "EpicubeMenus"
gui.ResetOnSpawn = false
gui.IgnoreGuiInset = true
gui.DisplayOrder = 6
gui.Parent = moi:WaitForChild("PlayerGui")
local function couche(z: number): Frame
	local f = Instance.new("Frame")
	f.BackgroundTransparency = 1
	f.Size = UDim2.fromScale(1, 1)
	f.ZIndex = z
	f.Parent = gui
	return f
end
local fond = couche(1)
local petales = couche(2)
local calque = couche(3)
local saisies = couche(4)
local bouton = couche(5)

-- Tant qu'un menu est ouvert, la souris est libre : un bouton « modal » invisible le demande a Roblox.
local libere = Instance.new("TextButton")
libere.BackgroundTransparency = 1
libere.Text = ""
libere.Size = UDim2.fromScale(1, 1)
libere.Modal = true
libere.Visible = false
libere.AutoButtonColor = false
libere.Parent = fond

local function taille(): Vector2
	local camera = Workspace.CurrentCamera
	return if camera then camera.ViewportSize else Vector2.new(1280, 720)
end

local function vider(f: Instance)
	for _, e in f:GetChildren() do
		if e ~= libere then
			e:Destroy()
		end
	end
end

local function zone(parent: Instance, x: number, y: number, l: number, h: number): TextButton
	local z = Instance.new("TextButton")
	z.BackgroundTransparency = 1
	z.Text = ""
	z.Position = UDim2.fromOffset(math.floor(x), math.floor(y))
	z.Size = UDim2.fromOffset(math.floor(l), math.floor(h))
	z.ZIndex = 5
	z.Parent = parent
	return z
end

local function clic()
	Bruits.jouer("clic", nil, 0.6)
end

-- Le texte centre dans un rectangle (menu.rs, label).
local function etiquette(x: number, y: number, l: number, h: number, s: number, texte: string, c: { number })
	Ecran.texte(calque, math.floor(x + (l - Ecran.largeur(texte, s)) / 2), math.floor(y + (h - 8 * s) / 2), s, texte, c)
end

-- Sans accents ni majuscules, pour chercher (shared::commands::plain).
local function simple(t: string): string
	t = string.lower(t)
	for de, a in
		{
			["à"] = "a",
			["â"] = "a",
			["ä"] = "a",
			["À"] = "a",
			["é"] = "e",
			["è"] = "e",
			["ê"] = "e",
			["ë"] = "e",
			["É"] = "e",
			["î"] = "i",
			["ï"] = "i",
			["ô"] = "o",
			["ö"] = "o",
			["ù"] = "u",
			["û"] = "u",
			["ü"] = "u",
			["ç"] = "c",
		}
	do
		t = string.gsub(t, de, a)
	end
	return t
end

local dessiner: () -> ()
-- La liste des modes, ou la molette la fait defiler : x, y, largeur, hauteur, et le plus loin ou aller.
local zoneModes: { number }? = nil

local function ouvrir(quoi: string?)
	ecranMenu = quoi
	page = nil
	attendTouche = nil
	champ = 0
	dessiner()
end

-- ---------------------------------------------------------------- les champs de saisie

-- Deux champs de recherche (modes, parties). Le texte ne quitte jamais l'appareil : il trie la liste.
local champs: { [number]: TextBox } = {}
for id = 1, 2 do
	local b = Instance.new("TextBox")
	b.BackgroundTransparency = 1
	b.TextTransparency = 1
	b.Text = ""
	b.ClearTextOnFocus = false
	b.TextEditable = true
	b.Visible = false
	b.ZIndex = 6
	b.Parent = saisies
	b.Focused:Connect(function()
		champ = id
		dessiner()
	end)
	b.FocusLost:Connect(function()
		if champ == id then
			champ = 0
		end
		dessiner()
	end)
	b:GetPropertyChangedSignal("Text"):Connect(function()
		local max = if id == 1 then 16 else 20
		if utf8.len(b.Text) and (utf8.len(b.Text) :: number) > max then
			b.Text = string.sub(b.Text, 1, (utf8.offset(b.Text, max + 1) or (#b.Text + 1)) - 1)
			return
		end
		local cle = if id == 1 then "mode" else "partie"
		if recherche[cle] ~= b.Text then
			recherche[cle] = b.Text
			if id == 2 then
				pageListe = 0
			end
			dessiner()
		end
	end)
	champs[id] = b
end
local curseurs: { Frame } = {}

-- Un champ (menu.rs, field) : un creux sombre, bord bleu quand il a la main, le texte et son curseur.
local function champDe(id: number, x: number, y: number, l: number, h: number, s: number, texte: string)
	local actif = champ == id
	Ecran.biseau(
		calque,
		x,
		y,
		l,
		h,
		s,
		{ 0.05, 0.05, 0.07, 1 },
		{ 0.02, 0.02, 0.03, 1 },
		if actif then { 0.55, 0.68, 0.9, 1 } else { 0.36, 0.37, 0.44, 1 }
	)
	Ecran.texte(calque, x + 5 * s, math.floor(y + (h - 8 * s) / 2), s, texte, BLANC)
	if actif then
		local c =
			Ecran.texte(calque, x + 5 * s + Ecran.largeur(texte, s), math.floor(y + (h - 8 * s) / 2), s, "_", BLANC)
		table.insert(curseurs, c)
	end
	local b = champs[id]
	b.Position = UDim2.fromOffset(math.floor(x), math.floor(y))
	b.Size = UDim2.fromOffset(math.floor(l), math.floor(h))
	b.Visible = true
end
-- Le curseur clignote deux fois par seconde.
task.spawn(function()
	while true do
		task.wait(0.5)
		local montre = math.floor((os.clock() - debut) * 2) % 2 == 0
		for _, c in curseurs do
			if c.Parent then
				c.Visible = montre
			end
		end
	end
end)

-- ---------------------------------------------------------------- curseurs et interrupteurs

local tire: { nom: string, x: number, l: number, de: number, a: number, pas: number }? = nil

-- Un curseur (menu.rs, slider) : fond en creux, part remplie, poignee fine, texte au milieu.
local function glissiere(
	x: number,
	y: number,
	l: number,
	h: number,
	s: number,
	texte: string,
	part: number,
	nom: string,
	de: number,
	a: number,
	pas: number
)
	Ecran.biseau(calque, x, y, l, h, s, { 0.12, 0.12, 0.15, 1 }, { 0.06, 0.06, 0.08, 1 }, { 0.36, 0.37, 0.44, 1 })
	Ecran.rect(calque, x + s, y + s, (l - 2 * s) * part, h - 2 * s, { 0.2, 0.3, 0.46, 1 })
	Ecran.rect(calque, x + 4 * s + (l - 8 * s) * part - 1.5 * s, y + s, 3 * s, h - 2 * s, { 0.62, 0.74, 0.95, 1 })
	etiquette(x, y, l, h, s, texte, BLANC)
	local z = zone(calque, x, y, l, h)
	z.MouseButton1Down:Connect(function(mx)
		tire = { nom = nom, x = x + 4 * s, l = l - 8 * s, de = de, a = a, pas = pas }
		local k = math.clamp((mx - x - 4 * s) / (l - 8 * s), 0, 1)
		regler(nom, math.round((de + (a - de) * k) / pas) * pas)
		dessiner()
	end)
end

local function bascule(x: number, y: number, l: number, h: number, s: number, texte: string, nom: string)
	local oui = valeur(nom) == true
	Ecran.bouton(calque, x, y, l, h, s, `{texte} : {if oui then "oui" else "non"}`, function()
		regler(nom, not oui)
		dessiner()
	end)
end

UserInputService.InputChanged:Connect(function(entree)
	local c = tire
	if
		c
		and (
			entree.UserInputType == Enum.UserInputType.MouseMovement
			or entree.UserInputType == Enum.UserInputType.Touch
		)
	then
		local k = math.clamp((entree.Position.X - c.x) / c.l, 0, 1)
		local v = math.round((c.de + (c.a - c.de) * k) / c.pas) * c.pas
		if moi:GetAttribute(c.nom) ~= v then
			regler(c.nom, v)
			dessiner()
		end
	end
end)
UserInputService.InputChanged:Connect(function(entree)
	local z = zoneModes
	if ecranMenu == "jouer" and z and entree.UserInputType == Enum.UserInputType.MouseWheel then
		local m = UserInputService:GetMouseLocation()
		if m.X >= z[1] and m.X < z[1] + z[3] and m.Y >= z[2] and m.Y < z[2] + z[4] then
			defileModes = math.clamp(defileModes - math.sign(entree.Position.Z) * 2, 0, z[5])
			dessiner()
		end
	end
end)
UserInputService.InputEnded:Connect(function(entree)
	if entree.UserInputType == Enum.UserInputType.MouseButton1 or entree.UserInputType == Enum.UserInputType.Touch then
		tire = nil
	end
end)

-- ---------------------------------------------------------------- le fond : vagues, soleil, petales

-- Le hasard du jeu (shared::util::hash), en entiers de 32 bits.
local function mul(a: number, b: number): number
	local lo, hi = b % 65536, b // 65536
	return (a * lo + ((a * hi) % 65536) * 65536) % 4294967296
end
local function hash(x: number, y: number, z: number, graine: number): number
	local h = bit32.bxor(
		graine,
		mul(x % 4294967296, 0x85EBCA6B),
		mul(y % 4294967296, 0xC2B2AE35),
		mul(z % 4294967296, 0x27D4EB2F)
	)
	h = bit32.bxor(h, bit32.rshift(h, 15))
	h = mul(h, 0x2C1B3C6D)
	h = bit32.bxor(h, bit32.rshift(h, 12))
	h = mul(h, 0x297A2D39)
	h = bit32.bxor(h, bit32.rshift(h, 15))
	return h
end

local PETALES: { { Frame } } = {}
for _ = 1, 30 do
	local a = Instance.new("Frame")
	a.BorderSizePixel = 0
	a.BackgroundColor3 = Color3.new(0.957, 0.714, 0.784)
	a.Parent = petales
	local b = Instance.new("Frame")
	b.BorderSizePixel = 0
	b.BackgroundColor3 = Color3.new(0.984, 0.851, 0.89)
	b.Parent = petales
	table.insert(PETALES, { a, b })
end
local alea: { { number } } = {}
for i = 0, 29 do
	local r = {}
	for k = 0, 4 do
		r[k + 1] = bit32.band(hash(i, k, 0, 808), 0xFFFF) / 65535
	end
	alea[i + 1] = r
end

-- Le fond des menus hors partie ; en partie, un voile sombre sur le jeu.
local function horsPartie(): boolean
	return ecranMenu == "titre" or ecranMenu == "jouer" or (ecranMenu == "parametres" and not depuisPause)
end

RunService.RenderStepped:Connect(function()
	local montre = ecranMenu ~= nil and horsPartie()
	petales.Visible = montre
	if not montre then
		return
	end
	local t = taille()
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	local temps = os.clock() - debut
	for i, p in PETALES do
		local r = alea[i]
		local chute = 10 + r[3] * 14
		local x = math.floor(
			((r[1] * w + temps * (6 + r[4] * 8) * s + math.sin(temps * 1.3 + r[5] * 6) * 6 * s) % w) / s
		) * s
		local y = math.floor(((r[2] * h + temps * chute * s) % h) / s) * s
		p[1].Position = UDim2.fromOffset(x, y)
		p[1].Size = UDim2.fromOffset(2 * s, 2 * s)
		p[2].Position = UDim2.fromOffset(x + 2 * s, y + s)
		p[2].Size = UDim2.fromOffset(s, s)
	end
end)

-- ---------------------------------------------------------------- les ecrans

local function nomDuMode(n: number): (string, string)
	local m = Reglages.Modes[n + 1]
	if m then
		return m[1], m[2]
	end
	return "autre", Reglages.AutreMode
end

-- Le ping vers la partie : quatre barres (browser.rs, bars).
local function barres(ms: number): number
	return if ms < 60 then 4 elseif ms < 120 then 3 elseif ms < 220 then 2 else 1
end

local function dessinerTitre(w: number, h: number, s: number, x: number, bw: number, bh: number, gap: number)
	local titre = "EPICUBE CRAFT"
	Ecran.titre(
		calque,
		math.floor((w - Ecran.largeur(titre, 5 * s)) / 2),
		math.floor(h * 0.16),
		5 * s,
		5 * s / 3,
		titre,
		OR
	)
	local y = math.floor(h * 0.44)
	Ecran.bouton(calque, x, y, bw, bh, s, "Jouer", function()
		ecranMenu = "jouer"
		erreur = nil
		Choix:FireServer("menu")
		dessiner()
	end)
	y += bh + gap
	Ecran.bouton(calque, x, y, bw, bh, s, "Paramètres", function()
		depuisPause = false
		ouvrir("parametres")
	end)
	-- Sous quel compte on joue ; la version du jeu.
	local qui = `Compte : {moi.DisplayName}`
	Ecran.texte(calque, w - Ecran.largeur(qui, s) - 4 * s, h - 12 * s, s, qui, GRIS)
	Ecran.texte(calque, 4 * s, h - 12 * s, s, "Epicube Craft 0.17", GRIS)
end

local function dessinerJouer(w: number, h: number, s: number, bh: number)
	local titre = "Jouer"
	Ecran.titre(calque, math.floor((w - Ecran.largeur(titre, 3 * s)) / 2), math.floor(h * 0.03), 3 * s, s, titre, OR)
	local sw, mw, top = 150 * s, 440 * s, math.floor(h * 0.03) + 40 * s
	local sx = math.floor((w - sw - mw - 8 * s) / 2)
	local mx = sx + sw + 8 * s
	local bas = h - 22 * s
	local cadre = { { 0.07, 0.07, 0.1, 0.9 }, { 0.04, 0.04, 0.06, 1 }, { 0.3, 0.31, 0.38, 1 } }
	Ecran.biseau(calque, sx, top, sw, bas - top, s, cadre[1], cadre[2], cadre[3])
	Ecran.biseau(calque, mx, top, mw, bas - top, s, cadre[1], cadre[2], cadre[3])
	local ix, iw = sx + 6 * s, sw - 12 * s
	-- Les modes de jeu et le nombre de leurs parties ouvertes.
	local liste = vue or {}
	local compte: { [string]: number } = {}
	for _, p in liste do
		local id = nomDuMode(p.mode)
		compte[id] = (compte[id] or 0) + 1
	end
	local modes: { { string } } = {}
	for _, m in Reglages.Modes do
		table.insert(modes, { m[1], m[2] })
	end
	if compte.autre then
		table.insert(modes, { "autre", Reglages.AutreMode })
	end
	local connu = false
	for _, m in modes do
		connu = connu or m[1] == modeChoisi
	end
	if not connu then
		modeChoisi = modes[1][1]
	end
	-- Recherche parmi les modes.
	champDe(1, ix, top + 6 * s, iw, bh, s, recherche.mode)
	if recherche.mode == "" and champ ~= 1 then
		Ecran.texte(calque, ix + 5 * s, top + 12 * s, s, "Rechercher un mode", GRIS)
	end
	local voulu = simple((string.gsub(recherche.mode, "^%s*(.-)%s*$", "%1")))
	local nomChoisi = ""
	for _, m in modes do
		if m[1] == modeChoisi then
			nomChoisi = m[2]
		end
	end
	local gardes = {}
	for _, m in modes do
		if voulu == "" or string.find(simple(m[2]), voulu, 1, true) then
			table.insert(gardes, m)
		end
	end
	local y = top + 12 * s + bh
	local place = math.max(1, math.floor((bas - 32 * s - y) / (bh + 2 * s)))
	local plus = math.max(0, #gardes - place)
	defileModes = math.clamp(defileModes, 0, plus)
	if plus > 0 then
		local piste = place * (bh + 2 * s) - 2 * s
		local poignee = math.max(piste * place / #gardes, 8 * s)
		Ecran.rect(calque, ix + iw + s, y, 2 * s, piste, { 0.1, 0.1, 0.14, 1 })
		Ecran.rect(calque, ix + iw + s, y + (piste - poignee) * defileModes / plus, 2 * s, poignee, DORE)
	end
	-- La molette fait defiler la liste des modes.
	zoneModes = { ix, y, iw, place * (bh + 2 * s), plus }
	for k = defileModes + 1, math.min(#gardes, defileModes + place) do
		local m = gardes[k]
		local choisi = m[1] == modeChoisi
		local f = Ecran.rect(calque, ix, y, iw, bh, if choisi then DORE else { 0.14, 0.14, 0.19, 1 })
		Ecran.texte(calque, ix + 5 * s, y + 6 * s, s, m[2], BLANC)
		local n = tostring(compte[m[1]] or 0)
		Ecran.texte(calque, ix + iw - 5 * s - Ecran.largeur(n, s), y + 6 * s, s, n, if choisi then BLANC else GRIS)
		local z = zone(calque, ix, y, iw, bh)
		if not choisi then
			z.MouseEnter:Connect(function()
				f.BackgroundColor3 = Color3.new(0.3, 0.3, 0.4)
			end)
			z.MouseLeave:Connect(function()
				f.BackgroundColor3 = Color3.new(0.14, 0.14, 0.19)
			end)
		end
		z.Activated:Connect(function()
			clic()
			modeChoisi = m[1]
			pageListe = 0
			dessiner()
		end)
		y += bh + 2 * s
	end
	Ecran.bouton(calque, ix, bas - 26 * s, iw, bh, s, "Retour", function()
		ouvrir("titre")
	end)
	-- Les parties du mode choisi.
	local lx, lw = mx + 6 * s, mw - 12 * s
	local tete = top + 6 * s
	local rangs: { any } = {}
	for i, p in liste do
		local id, nom = nomDuMode(p.mode)
		local nomPartie = `{nom} {i}`
		local voulue = simple(recherche.partie)
		if id == modeChoisi and (voulue == "" or string.find(simple(nomPartie), voulue, 1, true)) then
			table.insert(rangs, { i = i, p = p, nom = nomPartie })
		end
	end
	Ecran.texte(calque, lx, tete + 6 * s, s, `{nomChoisi} : {#rangs} partie{if #rangs > 1 then "s" else ""}`, OR)
	-- La recherche, a sa place du jeu (a gauche de l'interrupteur « Privee », absent ici comme dans le navigateur).
	local tw = Ecran.largeur("Privée", s) + 5 * s + 22 * s
	local xRecherche = lx + lw - bh - 8 * s - tw - 8 * s - 150 * s
	champDe(2, xRecherche, tete, 150 * s, bh, s, recherche.partie)
	if recherche.partie == "" and champ ~= 2 then
		Ecran.texte(calque, xRecherche + 5 * s, tete + 6 * s, s, "Rechercher une partie", GRIS)
	end
	local y3, rh = tete + bh + 6 * s, 26 * s
	local parPage = math.max(1, math.floor((bas - 28 * s - y3) / (rh + 2 * s)))
	local pages = math.max(1, math.ceil(#rangs / parPage))
	pageListe = math.min(pageListe, pages - 1)
	local avis = etatListe
		or (
			if vue == nil
				then "Recherche des parties en ligne..."
				elseif #rangs == 0 then "Aucune partie pour le moment."
				else nil
		)
	if avis then
		Ecran.texte(calque, math.floor(mx + (mw - Ecran.largeur(avis, s)) / 2), y3 + 40 * s, s, avis, GRIS)
	end
	local ms = math.floor(moi:GetNetworkPing() * 1000 + 0.5)
	for k = 1, math.min(parPage, #rangs - pageListe * parPage) do
		local r = rangs[pageListe * parPage + k]
		local p = r.p
		local yy = y3 + (k - 1) * (rh + 2 * s)
		local f = Ecran.rect(calque, lx, yy, lw, rh, { 0.12, 0.12, 0.16, 1 })
		local z = zone(calque, lx, yy, lw, rh)
		z.ZIndex = 1
		z.MouseEnter:Connect(function()
			f.BackgroundColor3 = Color3.new(0.2, 0.2, 0.28)
		end)
		z.MouseLeave:Connect(function()
			f.BackgroundColor3 = Color3.new(0.12, 0.12, 0.16)
		end)
		Ecran.texte(calque, lx + 6 * s, yy + 4 * s, s, r.nom, BLANC)
		local apropos = if p.ici then "Vous y êtes" elseif p.places == 0 then "Partie d'essai" else ""
		Ecran.texte(calque, lx + 6 * s, yy + 15 * s, s, apropos, if p.ici then OR else GRIS)
		local plein = p.places > 0 and p.joueurs >= p.places
		local nombre = `{p.joueurs} / {if p.places > 0 then tostring(p.places) else "-"}`
		Ecran.texte(
			calque,
			lx + lw - 84 * s - Ecran.largeur(nombre, s),
			yy + 9 * s,
			s,
			nombre,
			if plein then { 1, 0.5, 0.5, 1 } else BLANC
		)
		-- Le ping : quatre barres, vertes selon sa qualite, et les millisecondes.
		local allumees = barres(ms)
		local px = lx + lw - 190 * s
		for b = 0, 3 do
			local hb = (3 + 3 * b) * s
			Ecran.rect(
				calque,
				px + b * 4 * s,
				yy + 19 * s - hb,
				3 * s,
				hb,
				if b < allumees then { 0.3, 0.86, 0.36, 1 } else { 0.26, 0.26, 0.32, 1 }
			)
		end
		Ecran.texte(calque, px + 19 * s, yy + 9 * s, s, `{ms} ms`, BLANC)
		Ecran.bouton(
			calque,
			lx + lw - 76 * s,
			yy + 3 * s,
			72 * s,
			bh,
			s,
			if plein then "Complet" else "Rejoindre",
			function()
				if not plein then
					etatListe = "Connexion à la partie..."
					erreur = nil
					Choix:FireServer("partie", numeroListe, r.i)
					dessiner()
				end
			end
		)
	end
	if pages > 1 then
		local by = bas - 24 * s
		Ecran.bouton(calque, lx, by, 80 * s, bh, s, "Précédent", function()
			pageListe = math.max(0, pageListe - 1)
			dessiner()
		end)
		Ecran.bouton(calque, lx + lw - 80 * s, by, 80 * s, bh, s, "Suivant", function()
			pageListe = math.min(pages - 1, pageListe + 1)
			dessiner()
		end)
		etiquette(lx, by, lw, bh, s, `{pageListe + 1} / {pages}`, GRIS)
	end
end

local function dessinerPause(w: number, h: number, s: number, x: number, bw: number, bh: number, gap: number)
	local titre = "Pause"
	Ecran.titre(calque, math.floor((w - Ecran.largeur(titre, 3 * s)) / 2), math.floor(h * 0.14), 3 * s, s, titre, OR)
	local y = math.floor(h * 0.34)
	Ecran.bouton(calque, x, y, bw, bh, s, "Reprendre", function()
		ouvrir(nil)
	end)
	y += bh + gap
	Ecran.bouton(calque, x, y, bw, bh, s, "Paramètres", function()
		depuisPause = true
		ouvrir("parametres")
	end)
	y += bh + gap
	-- Les regles de la partie : la difficulte, et le mode de jeu si le monde l'autorise (lib.rs, cycle_mode).
	local mode = (moi:GetAttribute("EpicubeMode") or 0) :: number
	local extreme = moi:GetAttribute("EpicubeExtreme") == true
	local NOMS = { [0] = "Survie", [1] = "Créatif", [2] = "Aventure", [3] = "Spectateur" }
	local DIFF = { [0] = "Paisible", [1] = "Facile", [2] = "Normale", [3] = "Difficile" }
	Ecran.bouton(calque, x, y, bw, bh, s, `Mode de jeu : {NOMS[math.clamp(mode, 0, 3)]}`, function()
		if extreme then
			moi:SetAttribute("EpicubeInfo", "")
			moi:SetAttribute("EpicubeInfo", "Mode extrême : on ne change pas de mode de jeu")
		elseif moi:GetAttribute("EpicubeTriche") ~= true then
			moi:SetAttribute("EpicubeInfo", "")
			moi:SetAttribute("EpicubeInfo", "Ce monde n'autorise pas à changer de mode de jeu")
		else
			Geste:FireServer("modejeu", (mode + 1) % 4)
		end
	end)
	y += bh + gap
	local difficulte = (moi:GetAttribute("EpicubeDifficulte") or 2) :: number
	Ecran.bouton(calque, x, y, bw, bh, s, `Difficulté : {DIFF[math.clamp(difficulte, 0, 3)]}`, function()
		if not extreme then
			Geste:FireServer("difficulte", (difficulte + 1) % 4)
		end
	end)
	y += bh + gap
	Ecran.bouton(calque, x, y, bw, bh, s, "Se déconnecter", function()
		-- On sort de la partie et l'on revient a l'ecran-titre, comme dans le jeu.
		Choix:FireServer("quitte")
		erreur = nil
		ouvrir("titre")
	end)
end

local function dessinerParametres(w: number, h: number, s: number, x: number, bw: number, bh: number, gap: number)
	local titre = if page == "controles" then "Contrôles" else "Paramètres"
	Ecran.titre(calque, math.floor((w - Ecran.largeur(titre, 3 * s)) / 2), math.floor(h * 0.06), 3 * s, s, titre, OR)
	local cw = 190 * s
	local x1, x2 = math.floor(w / 2 - cw - 3 * s), math.floor(w / 2 + 3 * s)
	local y0 = math.floor(h * 0.06) + 40 * s
	local function rang(k: number): number
		return y0 + k * (bh + gap)
	end
	local xm = math.floor(w / 2 - cw / 2)
	if page == "son" then
		for k, r in
			{
				{ "EpicubeVolGeneral", "Volume général" },
				{ "EpicubeVolMusique", "Musique" },
				{ "EpicubeVolBruitages", "Bruitages" },
				{ "EpicubeVolAmbiance", "Ambiance" },
			}
		do
			local v = valeur(r[1]) :: number
			glissiere(xm, rang(k - 1), cw, bh, s, `{r[2]} : {math.round(v * 100)} %`, v, r[1], 0, 1, 0.05)
		end
		Ecran.bouton(calque, x, rang(10), bw, bh, s, "Retour", function()
			page = nil
			dessiner()
		end)
		return
	end
	if page == "perf" then
		Ecran.grise(calque, xm, rang(0), cw, bh, s, "Résolution : Roblox")
		Ecran.grise(calque, xm, rang(1), cw, bh, s, "Images par seconde : Roblox")
		Ecran.grise(calque, xm, rang(2), cw, bh, s, "Synchro verticale : Roblox")
		local vueChoisie = valeur("EpicubeVue") :: number
		glissiere(
			xm,
			rang(3),
			cw,
			bh,
			s,
			`Distance de vue : {vueChoisie} chunks`,
			(vueChoisie - 4) / 8,
			"EpicubeVue",
			4,
			12,
			1
		)
		Ecran.bouton(calque, x, rang(4) + 12 * s, bw, bh, s, "Retour", function()
			page = nil
			dessiner()
		end)
		return
	end
	if page == "controles" then
		-- Une touche par action, que l'on change d'un clic puis d'une touche.
		local rh, kw = 17 * s, 78 * s
		local colw = 232 * s
		local cols = { math.floor(w / 2 - colw - 6 * s), math.floor(w / 2 + 6 * s) }
		local parCol = math.ceil(Touches.COMPTE / 2)
		local haut = y0 - 8 * s
		for i, t in Touches.TABLE do
			local cx = cols[(i - 1) // parCol + 1]
			local y = haut + ((i - 1) % parCol) * (rh + 2 * s)
			Ecran.rect(calque, cx, y, colw, rh, { 0.07, 0.07, 0.1, 0.85 })
			Ecran.texte(calque, cx + 5 * s, y + 4.5 * s, s, t[2], BLANC)
			local attend = attendTouche == i
			local kx = cx + colw - kw - 2 * s
			local f = Ecran.rect(calque, kx, y + s, kw, rh - 2 * s, if attend then DORE else { 0.2, 0.2, 0.27, 1 })
			local texte, couleur
			if not t[4] then
				-- Ni micro ni amis dans l'experience.
				texte, couleur = "-", GRIS
			elseif attend then
				texte, couleur = "> ? <", BLANC
			elseif Touches.conflit(i) then
				texte, couleur = Touches.affichee(i), { 1, 0.45, 0.45, 1 }
			else
				texte, couleur = Touches.affichee(i), BLANC
			end
			etiquette(kx, y + s, kw, rh - 2 * s, s, texte, couleur)
			if t[4] then
				local z = zone(calque, kx, y + s, kw, rh - 2 * s)
				if not attend then
					z.MouseEnter:Connect(function()
						f.BackgroundColor3 = Color3.new(0.36, 0.37, 0.48)
					end)
					z.MouseLeave:Connect(function()
						f.BackgroundColor3 = Color3.new(0.2, 0.2, 0.27)
					end)
				end
				z.Activated:Connect(function()
					clic()
					attendTouche = if attend then nil else i
					dessiner()
				end)
			end
		end
		local by = haut + parCol * (rh + 2 * s) + 4 * s
		local note = if attendTouche then "Appuyez sur la nouvelle touche" else ""
		Ecran.texte(calque, math.floor((w - Ecran.largeur(note, s)) / 2), by, s, note, GRIS)
		local moitie = math.floor(bw / 2 - 2 * s)
		Ecran.bouton(calque, x, by + 12 * s, moitie, bh, s, "Réinitialiser", function()
			Touches.reinitialiser()
			attendTouche = nil
			dessiner()
		end)
		Ecran.bouton(calque, x + bw - moitie, by + 12 * s, moitie, bh, s, "Retour", function()
			page = nil
			attendTouche = nil
			dessiner()
		end)
		return
	end
	-- La page principale, en deux colonnes.
	local moitie = math.floor(cw / 2 - 2 * s)
	Ecran.bouton(calque, x2, rang(5) + 12 * s, moitie, bh, s, "Son", function()
		page = "son"
		dessiner()
	end)
	Ecran.bouton(calque, x2 + cw - moitie, rang(5) + 12 * s, moitie, bh, s, "Performances", function()
		page = "perf"
		dessiner()
	end)
	local vueChoisie = valeur("EpicubeVue") :: number
	glissiere(
		x1,
		rang(0),
		cw,
		bh,
		s,
		`Distance de vue : {vueChoisie} chunks`,
		(vueChoisie - 4) / 8,
		"EpicubeVue",
		4,
		12,
		1
	)
	local champVue = valeur("EpicubeChamp") :: number
	glissiere(x1, rang(1), cw, bh, s, `Champ de vision : {champVue}`, (champVue - 50) / 60, "EpicubeChamp", 50, 110, 1)
	local sens = valeur("EpicubeSensibilite") :: number
	glissiere(
		x1,
		rang(2),
		cw,
		bh,
		s,
		`Sensibilité : {math.round(sens * 100)} %`,
		(sens - 0.2) / 2.8,
		"EpicubeSensibilite",
		0.2,
		3,
		0.05
	)
	local echelle = valeur("EpicubeInterface") :: number
	glissiere(
		x1,
		rang(3),
		cw,
		bh,
		s,
		`Taille de l'interface : {if echelle == 0 then "auto" else "x" .. echelle}`,
		echelle / 4,
		"EpicubeInterface",
		0,
		4,
		1
	)
	Ecran.grise(calque, x2, rang(0), cw, bh, s, "Synchro verticale : Roblox")
	Ecran.grise(calque, x2, rang(1), cw, bh, s, "Plein écran : Roblox")
	bascule(x2, rang(2), cw, bh, s, "Nuages", "EpicubeNuages")
	bascule(x2, rang(3), cw, bh, s, "Balancement de la caméra", "EpicubeBalancement")
	bascule(x2, rang(4), cw, bh, s, "Contours à l'encre", "EpicubeEncre")
	if not depuisPause then
		-- Le compte : celui de Roblox, que l'on ne change pas ici.
		local fy = rang(5) + 12 * s
		Ecran.texte(calque, x1, fy - 10 * s, s, "Compte", GRIS)
		Ecran.biseau(
			calque,
			x1,
			fy,
			cw,
			bh,
			s,
			{ 0.05, 0.05, 0.07, 1 },
			{ 0.02, 0.02, 0.03, 1 },
			{ 0.36, 0.37, 0.44, 1 }
		)
		Ecran.texte(calque, x1 + 5 * s, math.floor(fy + (bh - 8 * s) / 2), s, moi.DisplayName, BLANC)
	end
	Ecran.bouton(calque, x1, rang(6) + 12 * s, cw, bh, s, "Contrôles", function()
		page = "controles"
		dessiner()
	end)
	local ry = rang(8) + 14 * s
	Ecran.bouton(calque, x, ry + bh + 18 * s, bw, bh, s, "Retour", function()
		ouvrir(if depuisPause then "pause" else "titre")
	end)
end

-- Le bouton de pause, en haut a droite (le « II » des commandes tactiles du jeu).
local function dessinerBouton(s: number, w: number)
	vider(bouton)
	if ecranMenu ~= nil or (moi:GetAttribute("EpicubeVie") or 20) <= 0 then
		return
	end
	local bh = 20 * s
	Ecran.bouton(bouton, w - bh - 6 * s, 6 * s, bh, bh, s, "II", function()
		ouvrir("pause")
	end)
end

local listeRoblox: boolean? = nil
dessiner = function()
	vider(fond)
	vider(calque)
	curseurs = {}
	zoneModes = nil
	for _, b in champs do
		b.Visible = false
	end
	local t = taille()
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	dessinerBouton(s, w)
	local ouvert = ecranMenu ~= nil
	libere.Visible = ouvert
	if (moi:GetAttribute("EpicubeOptions") == true) ~= ouvert then
		moi:SetAttribute("EpicubeOptions", ouvert)
	end
	-- La liste des joueurs de Roblox, en haut a droite, couvrirait les boutons « Rejoindre » : elle se
	-- range tant qu'un menu du jeu occupe l'ecran.
	if listeRoblox ~= not ouvert then
		listeRoblox = not ouvert
		pcall(function()
			game:GetService("StarterGui"):SetCoreGuiEnabled(Enum.CoreGuiType.PlayerList, not ouvert)
		end)
	end
	if not ouvert then
		for _, b in champs do
			b:ReleaseFocus()
		end
		return
	end
	if horsPartie() then
		Bruits.humeur("menu")
		Ecran.rect(fond, 0, 0, w, h, { 0.05, 0.06, 0.12, 1 })
		Ecran.motif(fond, SEIGAIHA, 32 * s)
		Ecran.disque(fond, math.floor(w / 2), math.floor(h * 0.27), 62 * s, 2 * s, { 0.784, 0.22, 0.165, 1 })
	else
		Ecran.rect(fond, 0, 0, w, h, { 0, 0, 0.02, 0.62 })
	end
	local bw, bh, gap = 200 * s, 20 * s, 4 * s
	local x = math.floor((w - bw) / 2)
	if ecranMenu == "titre" then
		dessinerTitre(w, h, s, x, bw, bh, gap)
	elseif ecranMenu == "jouer" then
		dessinerJouer(w, h, s, bh)
	elseif ecranMenu == "pause" then
		dessinerPause(w, h, s, x, bw, bh, gap)
	elseif ecranMenu == "parametres" then
		dessinerParametres(w, h, s, x, bw, bh, gap)
	end
	-- Un echec en bas de l'ecran, sur un bandeau rouge.
	if erreur then
		local tw = Ecran.largeur(erreur, s)
		local haut = h - 30 * s
		Ecran.rect(calque, (w - tw) / 2 - 4 * s, haut, tw + 8 * s, 3 * s + 11 * s, { 0.4, 0, 0, 0.85 })
		Ecran.texte(calque, (w - tw) / 2, haut + 3 * s, s, erreur, BLANC)
	end
end

-- ---------------------------------------------------------------- clavier, serveur

UserInputService.InputBegan:Connect(function(entree, prise)
	-- La touche attendue par une action (page des controles).
	if attendTouche and entree.UserInputType == Enum.UserInputType.Keyboard then
		if Touches.permise(entree.KeyCode) then
			Touches.changer(attendTouche, entree.KeyCode)
			attendTouche = nil
			dessiner()
		end
		return
	end
	if prise then
		return
	end
	if entree.KeyCode == Enum.KeyCode.Escape or entree.KeyCode == Enum.KeyCode.ButtonB then
		-- Echap revient en arriere, comme dans le jeu.
		if ecranMenu == "parametres" then
			if page then
				page = nil
				dessiner()
			else
				ouvrir(if depuisPause then "pause" else "titre")
			end
		elseif ecranMenu == "pause" then
			ouvrir(nil)
		elseif ecranMenu == "jouer" then
			ouvrir("titre")
		end
	elseif ecranMenu == nil and Touches.est("mode", entree.KeyCode) then
		-- F4 : le mode de jeu suivant, si le monde l'autorise.
		local mode = (moi:GetAttribute("EpicubeMode") or 0) :: number
		if moi:GetAttribute("EpicubeExtreme") == true then
			moi:SetAttribute("EpicubeInfo", "")
			moi:SetAttribute("EpicubeInfo", "Mode extrême : on ne change pas de mode de jeu")
		elseif moi:GetAttribute("EpicubeTriche") ~= true then
			moi:SetAttribute("EpicubeInfo", "")
			moi:SetAttribute("EpicubeInfo", "Ce monde n'autorise pas à changer de mode de jeu")
		else
			Geste:FireServer("modejeu", (mode + 1) % 4)
		end
	end
end)

-- Echap ouvre le menu de Roblox : en le refermant, on trouve la pause du jeu.
GuiService.MenuOpened:Connect(function()
	if ecranMenu == nil and ReplicatedStorage:GetAttribute("EpicubeOrigine") ~= nil then
		ouvrir("pause")
	end
end)

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any)
	if quoi == "menu" then
		if a == true then
			if ecranMenu ~= "jouer" then
				ecranMenu = "titre"
				page = nil
			end
		elseif a == false then
			-- Dans la partie choisie.
			etatListe, erreur = nil, nil
			ecranMenu, page = nil, nil
		elseif a == "depart" then
			etatListe = "En route vers la partie..."
		elseif a == "echec" then
			etatListe = nil
			erreur = "Impossible de rejoindre cette partie pour l'instant."
		elseif a == "fin" then
			etatListe = nil
			erreur = "Cette partie est terminée."
			ecranMenu, page = "titre", nil
		end
		dessiner()
	elseif quoi == "parties" then
		vue, numeroListe = a, b
		if etatListe ~= "En route vers la partie..." then
			etatListe = nil
		end
		if ecranMenu == "jouer" then
			dessiner()
		end
	elseif quoi == "reglages" and typeof(a) == "table" then
		for nom, defaut in DEFAUT do
			local v = a[nom]
			if typeof(v) == typeof(defaut) then
				moi:SetAttribute(nom, v)
			end
		end
		dessiner()
	end
end)

-- La pause et le reste suivent ce qui change.
for _, nom in { "EpicubeMode", "EpicubeDifficulte", "EpicubeExtreme", "EpicubeInterface", "EpicubeTouches" } do
	moi:GetAttributeChangedSignal(nom):Connect(function()
		if ecranMenu ~= nil then
			dessiner()
		end
	end)
end
moi:GetAttributeChangedSignal("EpicubeVie"):Connect(function()
	local t = taille()
	dessinerBouton(Ecran.echelle(t), t.X)
end)
if Workspace.CurrentCamera then
	Workspace.CurrentCamera:GetPropertyChangedSignal("ViewportSize"):Connect(function()
		dessiner()
	end)
end
-- Le ping des parties se met a jour avec la liste.
dessiner()
