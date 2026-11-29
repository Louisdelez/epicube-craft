--!strict
-- L'ecran d'informations (F3), comme celui du jeu (hud.rs, draw_debug) : a gauche le jeu et le lieu, a
-- droite la vie et le reseau, en bas la duree des dernieres images. Ce que l'experience ne sait pas (graine,
-- biome, noms des autres joueurs) n'y figure pas.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Stats = game:GetService("Stats")
local GuiService = game:GetService("GuiService")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local moi = Players.LocalPlayer
local Reglages = require(ReplicatedStorage:WaitForChild("Epicube"):WaitForChild("Reglages"))
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local Touches = require(script.Parent:WaitForChild("Touches"))
local T = Reglages.Bloc

local gui = Instance.new("ScreenGui")
gui.Name = "EpicubeInfos"
gui.ResetOnSpawn = false
gui.IgnoreGuiInset = true
gui.DisplayOrder = 1
gui.Enabled = false
gui.Parent = moi:WaitForChild("PlayerGui")
local calque = Instance.new("Frame")
calque.BackgroundTransparency = 1
calque.Size = UDim2.fromScale(1, 1)
calque.Parent = gui

-- Les bordures des chunks (F6, lib.rs) : les quatre aretes jaunes du chunk ou l'on se trouve, et un cadre
-- bleu tous les 16 blocs de haut.
local bordures: Model? = nil
local function piece(parent: Instance, centre: Vector3, demi: Vector3, couleur: Color3)
	local p = Instance.new("Part")
	p.Anchored = true
	p.CanCollide = false
	p.CanQuery = false
	p.CanTouch = false
	p.CastShadow = false
	p.Material = Enum.Material.Neon
	p.Color = couleur
	p.Size = demi * 2 * T
	p.Position = centre
	p.Parent = parent
end
local ouChunk = ""
RunService.Heartbeat:Connect(function()
	local b = bordures
	local origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
	local perso = moi.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	if not b or typeof(origine) ~= "Vector3" or not racine then
		return
	end
	local p = racine.Position / T + origine
	local cx, cz = math.floor(p.X / 16) * 16, math.floor(p.Z / 16) * 16
	local milieu = math.floor(p.Y / 16) * 16 + 8
	local cle = `{cx},{cz},{milieu}`
	if cle == ouChunk then
		return
	end
	ouChunk = cle
	b:ClearAllChildren()
	local function versRoblox(x: number, y: number, z: number): Vector3
		return (Vector3.new(x, y, z) - origine) * T
	end
	for _, d in { { 0, 0 }, { 16, 0 }, { 0, 16 }, { 16, 16 } } do
		piece(b, versRoblox(cx + d[1], milieu, cz + d[2]), Vector3.new(0.04, 40, 0.04), Color3.fromRGB(255, 220, 60))
	end
	for k = -2, 3 do
		local y = milieu - 8 + k * 16
		for _, c in { { 8, 0, 8, 0.03 }, { 8, 16, 8, 0.03 }, { 0, 8, 0.03, 8 }, { 16, 8, 0.03, 8 } } do
			piece(b, versRoblox(cx + c[1], y, cz + c[2]), Vector3.new(c[3], 0.03, c[4]), Color3.fromRGB(90, 170, 255))
		end
	end
end)

UserInputService.InputBegan:Connect(function(entree, prise)
	if prise or moi:GetAttribute("EpicubeOptions") == true then
		return
	end
	if Touches.est("informations", entree.KeyCode) then
		gui.Enabled = not gui.Enabled
	elseif Touches.est("bordures", entree.KeyCode) then
		if bordures then
			bordures:Destroy()
			bordures = nil
		else
			local m = Instance.new("Model")
			m.Name = "EpicubeBordures"
			m.Parent = Workspace.CurrentCamera
			bordures = m
			ouChunk = ""
		end
	end
end)

local MODES = { [0] = "survie", [1] = "créatif", [2] = "aventure", [3] = "spectateur" }
local MONDES = { [0] = "Surface", [1] = "Yomi, le pays des morts", [2] = "Takamagahara, la plaine céleste" }
local FOND = { 0.07, 0.06, 0.13, 0.62 }

-- La duree des 120 dernieres images, en millisecondes.
local images: { number } = {}
local lisse = 60
local prochain = 0

RunService.RenderStepped:Connect(function(dt)
	table.insert(images, dt * 1000)
	if #images > 120 then
		table.remove(images, 1)
	end
	lisse += ((if dt > 0 then 1 / dt else 60) - lisse) * 0.05
	if not gui.Enabled or os.clock() < prochain then
		return
	end
	prochain = os.clock() + 0.25
	calque:ClearAllChildren()
	local camera = Workspace.CurrentCamera
	local t = if camera then camera.ViewportSize else Vector2.new(1280, 720)
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	local pire = 0
	for _, ms in images do
		pire = math.max(pire, ms)
	end
	local origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
	local perso = moi.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	local humain = perso and perso:FindFirstChildOfClass("Humanoid")
	local p = Vector3.zero
	if typeof(origine) == "Vector3" and racine and humain then
		p = (racine.Position - Vector3.new(0, humain.HipHeight + racine.Size.Y / 2, 0)) / T + origine
	end
	local bx, by, bz = math.floor(p.X), math.floor(p.Y), math.floor(p.Z)
	local regard = if camera then camera.CFrame.LookVector else Vector3.zAxis
	local lacet = math.atan2(regard.X, regard.Z)
	local sx, sz = math.sin(lacet), math.cos(lacet)
	local cap = if math.abs(sz) >= math.abs(sx)
		then (if sz > 0 then "sud (+Z)" else "nord (-Z)")
		elseif sx > 0 then "est (+X)"
		else "ouest (-X)"
	local heures = ((ReplicatedStorage:GetAttribute("EpicubeHeure") or 0.25) * 24 + 6) % 24
	local monde = Workspace:FindFirstChild("Monde")
	local vivants = Workspace:FindFirstChild("Vivants")
	local mode = (moi:GetAttribute("EpicubeMode") or 0) :: number
	local gauche = {
		string.format("Epicube Craft - %.0f images/s (%.1f ms, pire %.1f ms)", lisse, images[#images] or 0, pire),
		string.format("Rendu : Roblox - %d x %d", w, h),
		string.format("Pièces du monde : %d", if monde then #monde:GetDescendants() else 0),
		`Partie : {MODES[mode] or "survie"}`,
		`Entités : {if vivants then #vivants:GetChildren() else 0} créatures et joueurs`,
		"",
		MONDES[moi:GetAttribute("EpicubeDim") or 0] or "Surface",
		string.format("XYZ : %.3f / %.3f / %.3f", p.X, p.Y, p.Z),
		string.format("Bloc : %d %d %d  (dans le chunk : %d %d)", bx, by, bz, bx % 16, bz % 16),
		string.format("Chunk : %d %d", bx // 16, bz // 16),
		string.format(
			"Regard : %s - lacet %.1f, tangage %.1f",
			cap,
			math.deg(lacet) % 360,
			math.deg(math.asin(math.clamp(regard.Y, -1, 1)))
		),
		string.format("Heure : %02d:%02d", math.floor(heures), math.floor((heures % 1) * 60)),
	}
	local effets = (moi:GetAttribute("EpicubeEffets") or 0) :: number
	local droite = {
		string.format("Ping : %.1f ms", moi:GetNetworkPing() * 1000),
		string.format("Réseau : %.0f Ko/s reçus", Stats.DataReceiveKbps),
		"",
		string.format(
			"Vie %.0f / 20 - faim %.0f / 20",
			moi:GetAttribute("EpicubeVie") or 20,
			moi:GetAttribute("EpicubeFaim") or 20
		),
	}
	if effets ~= 0 then
		local e = {}
		if bit32.btest(effets, 1) then
			table.insert(e, "poison")
		end
		if bit32.btest(effets, 2) then
			table.insert(e, "nausée")
		end
		table.insert(droite, "Effets : " .. table.concat(e, ", "))
	end
	table.insert(droite, "")
	table.insert(droite, `{Touches.nomDe(Touches.de("informations"))} infos - {Touches.nomDe(Touches.de("vue"))} vue`)
	-- Chaque ligne sur son bandeau sombre, pour rester lisible sur tous les fonds. A gauche, sous les boutons
	-- de Roblox ; a droite, sous le bouton de pause.
	local hautGauche = GuiService:GetGuiInset().Y
	local hautDroite = 28 * s
	for i, l in gauche do
		if l ~= "" then
			local y = hautGauche + (3 + (i - 1) * 10) * s
			Ecran.rect(calque, 2 * s, y, Ecran.largeur(l, s) + 4 * s, 10 * s, FOND)
			Ecran.texte(calque, 4 * s, y + s, s, l, Ecran.BLANC)
		end
	end
	for i, l in droite do
		if l ~= "" then
			local y, tw = hautDroite + (3 + (i - 1) * 10) * s, Ecran.largeur(l, s)
			Ecran.rect(calque, w - tw - 6 * s, y, tw + 4 * s, 10 * s, FOND)
			Ecran.texte(calque, w - tw - 4 * s, y + s, s, l, Ecran.BLANC)
		end
	end
	-- Une barre par image : verte sous 16,7 ms (60 images/s), jaune jusqu'a 33 ms, rouge au-dela.
	local gx, gh = 4 * s, 30 * s
	local gy = h - 6 * s - gh
	Ecran.rect(calque, gx - 2 * s, gy - 2 * s, 124 * s, gh + 4 * s, FOND)
	for i, ms in images do
		local barre = math.ceil(math.min(ms / 33.4, 1) * gh / s) * s
		local c = if ms <= 16.8
			then { 0.35, 0.85, 0.4, 1 }
			elseif ms <= 33.4 then { 0.95, 0.8, 0.25, 1 }
			else { 0.9, 0.25, 0.2, 1 }
		Ecran.rect(calque, gx + (i - 1) * s, gy + gh - barre, s, barre, c)
	end
	Ecran.rect(calque, gx, gy + gh / 2, 120 * s, 1, { 1, 1, 1, 0.5 })
	Ecran.texte(calque, gx + 124 * s, gy + gh / 2 - 4 * s, s, "16,7 ms", Ecran.BLANC)
end)
