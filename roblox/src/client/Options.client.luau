--!strict
-- Les reglages du jeu qui ont un sens dans Roblox (menu.rs, ecran des reglages) : champ de vision, taille de
-- l'interface, balancement de la camera, contours a l'encre, et les quatre volumes. La distance de vue, la
-- synchro, le plein ecran et le micro restent ceux de Roblox. Chaque reglage est un attribut du joueur
-- (Epicube*), que les autres scripts lisent ; le serveur les garde d'une visite a l'autre.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local moi = Players.LocalPlayer
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Etat = liens:WaitForChild("Etat") :: RemoteEvent
local Choix = liens:WaitForChild("Choix") :: RemoteEvent

-- Les reglages, leurs valeurs par defaut (settings.rs) et leurs bornes.
local DEFAUT: { [string]: any } = {
	EpicubeChamp = 70,
	EpicubeInterface = 0,
	EpicubeBalancement = true,
	EpicubeEncre = true,
	EpicubeVolGeneral = 1,
	EpicubeVolMusique = 0.6,
	EpicubeVolBruitages = 1,
	EpicubeVolAmbiance = 0.7,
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

local gui = Instance.new("ScreenGui")
gui.Name = "EpicubeReglages"
gui.ResetOnSpawn = false
gui.IgnoreGuiInset = true
gui.DisplayOrder = 2
gui.Parent = moi:WaitForChild("PlayerGui")
local calque = Instance.new("Frame")
calque.BackgroundTransparency = 1
calque.Size = UDim2.fromScale(1, 1)
calque.Parent = gui

local ouvert, pageSon = false, false
local tire: { nom: string, x: number, l: number, de: number, a: number, pas: number }? = nil
local dessiner: () -> ()

local function taille(): Vector2
	local camera = Workspace.CurrentCamera
	return if camera then camera.ViewportSize else Vector2.new(1280, 720)
end

-- Garde les reglages chez le serveur, un instant apres le dernier changement.
local envoi = 0
local function garder()
	envoi += 1
	local moiEnvoi = envoi
	task.delay(2, function()
		if moiEnvoi == envoi then
			local t = {}
			for nom in DEFAUT do
				t[nom] = valeur(nom)
			end
			Choix:FireServer("reglages", t)
		end
	end)
end

local function regler(nom: string, v: any)
	if moi:GetAttribute(nom) ~= v then
		moi:SetAttribute(nom, v)
		garder()
	end
end

-- Un curseur (menu.rs, slider) : fond en creux, part remplie, poignee fine, texte au milieu.
local function curseur(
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
	Ecran.texte(
		calque,
		x + math.floor((l - Ecran.largeur(texte, s)) / 2),
		y + math.floor((h - 8 * s) / 2),
		s,
		texte,
		Ecran.BLANC
	)
	local zone = Instance.new("TextButton")
	zone.BackgroundTransparency = 1
	zone.Text = ""
	zone.Position = UDim2.fromOffset(math.floor(x), math.floor(y))
	zone.Size = UDim2.fromOffset(math.floor(l), math.floor(h))
	zone.ZIndex = 5
	zone.Parent = calque
	zone.MouseButton1Down:Connect(function(mx)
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

dessiner = function()
	calque:ClearAllChildren()
	local t = taille()
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	local bh, bw = 20 * s, 56 * s
	-- Le bouton, sous « Parties ».
	Ecran.bouton(calque, w - bw - 6 * s, 6 * s + bh + 4 * s, bw, bh, s, "Réglages", function()
		ouvert = not ouvert
		pageSon = false
		moi:SetAttribute("EpicubeOptions", ouvert)
		dessiner()
	end)
	if not ouvert then
		return
	end
	-- La souris est liberee tant que la fenetre est ouverte.
	local libere = Instance.new("TextButton")
	libere.BackgroundTransparency = 0.45
	libere.BackgroundColor3 = Color3.new(0, 0, 0.02)
	libere.BorderSizePixel = 0
	libere.Text = ""
	libere.Size = UDim2.fromScale(1, 1)
	libere.Modal = true
	libere.AutoButtonColor = false
	libere.Parent = calque
	local cw = 150 * s
	local pas = bh + 6 * s
	local haut = (if pageSon then 6 else 5) * pas + 30 * s
	local x0, y0 = math.floor((w - cw) / 2), math.floor((h - haut) / 2)
	Ecran.biseau(
		calque,
		x0 - 10 * s,
		y0 - 10 * s,
		cw + 20 * s,
		haut + 10 * s,
		s,
		Ecran.PANNEAU,
		Ecran.PANNEAU_CLAIR,
		Ecran.PANNEAU_SOMBRE
	)
	local titre = if pageSon then "Son" else "Réglages"
	Ecran.texte(calque, x0 + math.floor((cw - Ecran.largeur(titre, s)) / 2), y0, s, titre, Ecran.TITRE)
	local y = y0 + 14 * s
	if pageSon then
		for _, r in
			{
				{ "EpicubeVolGeneral", "Volume général" },
				{ "EpicubeVolMusique", "Musique" },
				{ "EpicubeVolBruitages", "Bruitages" },
				{ "EpicubeVolAmbiance", "Ambiance" },
			}
		do
			local v = valeur(r[1]) :: number
			curseur(x0, y, cw, bh, s, `{r[2]} : {math.round(v * 100)} %`, v, r[1], 0, 1, 0.05)
			y += pas
		end
		Ecran.bouton(calque, x0, y + 6 * s, cw, bh, s, "Retour", function()
			pageSon = false
			dessiner()
		end)
	else
		local champ = valeur("EpicubeChamp") :: number
		curseur(x0, y, cw, bh, s, `Champ de vision : {champ}`, (champ - 50) / 60, "EpicubeChamp", 50, 110, 1)
		y += pas
		local echelle = valeur("EpicubeInterface") :: number
		curseur(
			x0,
			y,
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
		y += pas
		bascule(x0, y, cw, bh, s, "Balancement de la caméra", "EpicubeBalancement")
		y += pas
		bascule(x0, y, cw, bh, s, "Contours à l'encre", "EpicubeEncre")
		y += pas
		local moitie = math.floor(cw / 2 - 2 * s)
		Ecran.bouton(calque, x0, y + 6 * s, moitie, bh, s, "Son", function()
			pageSon = true
			dessiner()
		end)
		Ecran.bouton(calque, x0 + cw - moitie, y + 6 * s, moitie, bh, s, "Terminé", function()
			ouvert = false
			moi:SetAttribute("EpicubeOptions", false)
			dessiner()
		end)
	end
end

-- Faire glisser un curseur.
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
UserInputService.InputEnded:Connect(function(entree)
	if entree.UserInputType == Enum.UserInputType.MouseButton1 or entree.UserInputType == Enum.UserInputType.Touch then
		tire = nil
	end
end)
UserInputService.InputBegan:Connect(function(entree)
	if ouvert and (entree.KeyCode == Enum.KeyCode.Escape or entree.KeyCode == Enum.KeyCode.ButtonB) then
		ouvert = false
		moi:SetAttribute("EpicubeOptions", false)
		dessiner()
	end
end)

-- Les reglages gardes d'une visite a l'autre.
Etat.OnClientEvent:Connect(function(quoi: string, a: any)
	if quoi == "reglages" and typeof(a) == "table" then
		for nom, defaut in DEFAUT do
			local v = a[nom]
			if typeof(v) == typeof(defaut) then
				moi:SetAttribute(nom, v)
			end
		end
		dessiner()
	end
end)

if Workspace.CurrentCamera then
	Workspace.CurrentCamera:GetPropertyChangedSignal("ViewportSize"):Connect(dessiner)
end
moi:GetAttributeChangedSignal("EpicubeInterface"):Connect(dessiner)
dessiner()
