--!strict
-- Les ecrans des modes livres avec le jeu (Bed Wars, Sky Wars, UHC...) : leurs scripts (modes/<id>/client.lua)
-- tournent ici tels quels, avec les memes fonctions que dans le jeu (client/src/mods.rs) : on, send, draw,
-- screen, sound. Le pont ne fait passer que les messages des modes livres, reconnus a leur empreinte, et
-- remplace les noms des joueurs par des noms neutres. Rien de libre ne repart : `send` n'envoie que des mots
-- courts, et `chat` ne fait rien.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local moi = Players.LocalPlayer
local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Objets = require(Epicube:WaitForChild("Objets"))
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local Bruits = require(script.Parent:WaitForChild("Bruits"))
local dossier = script.Parent:WaitForChild("Modes")
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Etat = liens:WaitForChild("Etat") :: RemoteEvent
local Geste = liens:WaitForChild("Geste") :: RemoteEvent
local T = Reglages.Bloc

-- Le jeu limite ce qu'un script dessine a chaque image.
local MAX = 512

local gui = Instance.new("ScreenGui")
gui.Name = "EpicubeModes"
gui.ResetOnSpawn = false
gui.IgnoreGuiInset = true
gui.DisplayOrder = 1
gui.Parent = moi:WaitForChild("PlayerGui")
local calque = Instance.new("Frame")
calque.BackgroundTransparency = 1
calque.Size = UDim2.fromScale(1, 1)
calque.Parent = gui
-- Une fenetre de mode ouverte libere la souris : un bouton « modal » invisible le demande a Roblox.
local libere = Instance.new("TextButton")
libere.BackgroundTransparency = 1
libere.Text = ""
libere.Size = UDim2.fromScale(1, 1)
libere.Modal = true
libere.Visible = false
libere.Parent = gui

type Script = {
	id: string,
	ecoute: { [string]: { (...any) -> () } },
	ouvert: boolean,
	traces: { { any } },
}
local scripts: { [string]: Script } = {}
local s = 1

local function taille(): Vector2
	local camera = Workspace.CurrentCamera
	return if camera then camera.ViewportSize else Vector2.new(1280, 720)
end

local function emettre(sc: Script, evenement: string, ...: any)
	for _, fn in sc.ecoute[evenement] or {} do
		local ok, erreur = pcall(fn, ...)
		if not ok then
			warn(`Epicube Craft : ecran du mode {sc.id} :`, erreur)
		end
	end
end

local function demarrer(id: string)
	if scripts[id] then
		return
	end
	local module = dossier:FindFirstChild(id)
	if not module or not module:IsA("ModuleScript") then
		return
	end
	local sc: Script = { id = id, ecoute = {}, ouvert = false, traces = {} }
	local function on(evenement: any, fn: any)
		if typeof(evenement) == "string" and typeof(fn) == "function" then
			sc.ecoute[evenement] = sc.ecoute[evenement] or {}
			table.insert(sc.ecoute[evenement], fn)
		end
	end
	local function send(nom: any, donnee: any)
		Geste:FireServer("mod", { id, string.sub(tostring(nom), 1, 32), string.sub(tostring(donnee or ""), 1, 32) })
	end
	local function couleur(r: any, g: any, b: any, a: any): { number }
		return { tonumber(r) or 1, tonumber(g) or 1, tonumber(b) or 1, tonumber(a) or 1 }
	end
	local draw = {
		text = function(x: any, y: any, texte: any, r: any, g: any, b: any, a: any)
			if #sc.traces < MAX then
				table.insert(
					sc.traces,
					{
						"t",
						tonumber(x) or 0,
						tonumber(y) or 0,
						string.sub(tostring(texte), 1, 200),
						couleur(r, g, b, a),
					}
				)
			end
		end,
		rect = function(x: any, y: any, l: any, h: any, r: any, g: any, b: any, a: any)
			if #sc.traces < MAX then
				table.insert(
					sc.traces,
					{ "r", tonumber(x) or 0, tonumber(y) or 0, tonumber(l) or 0, tonumber(h) or 0, couleur(r, g, b, a) }
				)
			end
		end,
		screen = function(): (number, number)
			local t = taille()
			return t.X / s, t.Y / s
		end,
		text_width = function(texte: any): number
			return Ecran.largeur(tostring(texte), 1)
		end,
		-- Les images propres aux mods ne sont pas dans l'experience.
		image = function() end,
		icon = function(x: any, y: any, cote: any, mot: any)
			local objet = Objets.cles[tostring(mot)]
			if objet and #sc.traces < MAX then
				table.insert(sc.traces, { "i", tonumber(x) or 0, tonumber(y) or 0, tonumber(cote) or 16, objet })
			end
		end,
	}
	local screen = {
		open = function()
			sc.ouvert = true
		end,
		close = function()
			sc.ouvert = false
		end,
		mouse = function(): (number, number)
			local m = UserInputService:GetMouseLocation()
			return m.X / s, m.Y / s
		end,
	}
	local sound = {
		play = function(nom: any, volume: any)
			Bruits.jouer(tostring(nom), nil, math.clamp(tonumber(volume) or 1, 0, 2))
		end,
	}
	local player = {
		pos = function(): (number, number, number)
			local origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
			local perso = moi.Character
			local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
			if typeof(origine) ~= "Vector3" or not racine then
				return 0, 0, 0
			end
			local p = racine.Position / T + origine
			return p.X, p.Y, p.Z
		end,
	}
	-- Pas de texte libre : le chat et les traces du script ne vont nulle part.
	local function chat() end
	local function print() end
	local ok, erreur = pcall(function()
		(require(module) :: any)(on, send, draw, screen, sound, player, chat, print)
	end)
	if not ok then
		warn(`Epicube Craft : ecran du mode {id} :`, erreur)
		return
	end
	scripts[id] = sc
end

local function ouvert(): boolean
	for _, sc in scripts do
		if sc.ouvert then
			return true
		end
	end
	return false
end

local function fermer()
	for _, sc in scripts do
		if sc.ouvert then
			sc.ouvert = false
			emettre(sc, "close")
		end
	end
end

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any, c: any)
	if quoi == "modes" then
		-- Les modes de la partie : ceux d'avant s'arretent, les nouveaux demarrent.
		local voulus: { [string]: boolean } = {}
		for _, id in (if typeof(a) == "table" then a else {}) do
			if typeof(id) == "string" then
				voulus[id] = true
			end
		end
		for id in scripts do
			if not voulus[id] then
				scripts[id] = nil
			end
		end
		for id in voulus do
			demarrer(id)
		end
	elseif quoi == "modMsg" then
		local sc = typeof(a) == "string" and scripts[a]
		if sc and typeof(b) == "string" and typeof(c) == "string" then
			emettre(sc, "message", b, c)
		end
	end
end)

-- Un clic dans une fenetre de mode, en points d'interface (0 gauche, 1 droit) ; Echap la ferme.
UserInputService.InputBegan:Connect(function(entree)
	if not ouvert() then
		return
	end
	local bouton = if entree.UserInputType == Enum.UserInputType.MouseButton1
			or entree.UserInputType == Enum.UserInputType.Touch
		then 0
		elseif entree.UserInputType == Enum.UserInputType.MouseButton2 then 1
		else nil
	if bouton then
		local m = if entree.UserInputType == Enum.UserInputType.Touch
			then Vector2.new(entree.Position.X, entree.Position.Y)
			else UserInputService:GetMouseLocation()
		for _, sc in scripts do
			if sc.ouvert then
				emettre(sc, "click", m.X / s, m.Y / s, bouton)
			end
		end
	elseif entree.KeyCode == Enum.KeyCode.Escape or entree.KeyCode == Enum.KeyCode.ButtonB then
		fermer()
	end
end)

-- A chaque image, chaque script dessine ; l'ecran ne se refait que si le dessin a change.
local dernier = ""
RunService.RenderStepped:Connect(function()
	s = Ecran.echelle(taille())
	local morceaux = {}
	local tous: { { any } } = {}
	for _, sc in scripts do
		sc.traces = {}
		emettre(sc, "hud")
		for _, t in sc.traces do
			table.insert(tous, t)
			for k = 1, #t do
				local v = t[k]
				table.insert(morceaux, if typeof(v) == "table" then table.concat(v, ",") else tostring(v))
			end
			table.insert(morceaux, ";")
		end
	end
	local libre = ouvert()
	libere.Visible = libre
	if (moi:GetAttribute("EpicubeEcranMod") == true) ~= libre then
		moi:SetAttribute("EpicubeEcranMod", libre)
	end
	local cle = tostring(s) .. table.concat(morceaux, " ")
	if cle == dernier then
		return
	end
	dernier = cle
	calque:ClearAllChildren()
	for _, t in tous do
		local x, y = math.floor(t[2] * s), math.floor(t[3] * s)
		if t[1] == "r" then
			Ecran.rect(calque, x, y, math.floor(t[4] * s), math.floor(t[5] * s), t[6])
		elseif t[1] == "t" then
			Ecran.texte(calque, x, y, s, t[4], t[5])
		elseif t[1] == "i" then
			Ecran.objet(calque, x, y, math.floor(t[4] * s), { t[5], 1 })
		end
	end
end)
