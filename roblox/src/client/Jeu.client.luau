-- Epicube Craft dans Roblox : ce que fait le joueur. Viser un bloc, le casser, en poser un, choisir une
-- case de sa barre, et envoyer une phrase toute faite. Tout passe par le serveur de l'experience, qui
-- verifie chaque geste avant de le transmettre a la partie.
local ContextActionService = game:GetService("ContextActionService")
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local TextChatService = game:GetService("TextChatService")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local Reglages = require(ReplicatedStorage:WaitForChild("Epicube"):WaitForChild("Reglages"))
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Geste = liens:WaitForChild("Geste") :: RemoteEvent
local Etat = liens:WaitForChild("Etat") :: RemoteEvent
local Choix = liens:WaitForChild("Choix") :: RemoteEvent
local T = Reglages.Bloc
local moi = Players.LocalPlayer
local monde = Workspace:WaitForChild("Monde")
local vivants = Workspace:WaitForChild("Vivants")
local Apparence = require(ReplicatedStorage.Epicube:WaitForChild("Apparence"))
local Textures = require(ReplicatedStorage.Epicube:WaitForChild("Textures"))

-- ---------------------------------------------------------------- les textures du jeu

-- Le serveur dit quelle tuile va sur chaque face ; l'image elle-meme est decoupee ici (voir Apparence).
local function habillerFace(objet: Instance)
	if objet:IsA("Texture") or objet:IsA("Decal") then
		local t = objet:GetAttribute("t")
		if typeof(t) == "number" then
			Apparence.habiller(objet, t)
		end
	end
end
monde.DescendantAdded:Connect(habillerFace)
for _, objet in monde:GetDescendants() do
	habillerFace(objet)
end

-- ---------------------------------------------------------------- le ciel et la lumiere

-- Calcules comme dans le jeu (client/src/lib.rs, a chaque image) : un ciel en degrade du zenith a
-- l'horizon, orange au coucher, bleu nuit la nuit ; une lumiere qui vient du ciel, sans ombres portees,
-- bleutee la nuit ; un brouillard couleur d'horizon ; des couleurs un peu plus vives (passe finale).
local Lighting = game:GetService("Lighting")
for _, ancien in Lighting:GetChildren() do
	if ancien:IsA("Sky") or ancien:IsA("Atmosphere") or ancien:IsA("PostEffect") or ancien:IsA("Clouds") then
		ancien:Destroy()
	end
end
local ciel = Instance.new("Sky")
do
	local Images = require(ReplicatedStorage.Epicube:WaitForChild("Images"))
	local studio = RunService:IsStudio()
	local function astre(id: number, tuile: number): string?
		if id ~= 0 then
			return "rbxassetid://" .. id
		end
		return if studio then "rbxasset://textures/epicube/t" .. tuile .. ".png" else nil
	end
	local soleil, lune = astre(Images.soleil, Textures.soleil), astre(Images.lune, Textures.lune)
	ciel.CelestialBodiesShown = soleil ~= nil and lune ~= nil
	ciel.SunTextureId = soleil or ""
	ciel.MoonTextureId = lune or ""
end
ciel.SunAngularSize = 7
ciel.MoonAngularSize = 4.5
ciel.StarCount = 1500
ciel.Parent = Lighting
local vif = Instance.new("ColorCorrectionEffect")
vif.Saturation = 0.08
vif.Parent = Lighting
Lighting.GlobalShadows = false
Lighting.Brightness = 0
Lighting.EnvironmentDiffuseScale = 0
Lighting.EnvironmentSpecularScale = 0
Lighting.ExposureCompensation = 0
Lighting.Ambient = Color3.new(0.04, 0.04, 0.04)
-- Le brouillard du jeu : il commence a 55 % de la vue et couvre tout 8 blocs avant son bout. La vue est ici
-- celle que le pont donne : trois morceaux autour du joueur.
local VUE = 3 * 16
Lighting.FogStart = VUE * 0.55 * T
Lighting.FogEnd = (VUE - 8) * T

-- Le ciel du jeu est une boite autour de la camera : uni sous l'horizon, en degrade sur les cotes
-- jusqu'a 0,55 de la distance, uni au-dessus. Ses six faces sont peintes ici, a chaque changement de
-- couleur ; une seule par image, comme Roblox le demande.
local AssetService = game:GetService("AssetService")
local COTE = 64
local faces: { any } = {}
do
	local ok = pcall(function()
		for k = 1, 3 do
			faces[k] = AssetService:CreateEditableImage({ Size = Vector2.new(COTE, COTE) })
		end
	end)
	if ok then
		local cote, dessus, dessous =
			Content.fromObject(faces[1]), Content.fromObject(faces[2]), Content.fromObject(faces[3])
		local s = ciel :: any
		s.SkyboxBackContent, s.SkyboxFrontContent, s.SkyboxLeftContent, s.SkyboxRightContent = cote, cote, cote, cote
		s.SkyboxUpContent, s.SkyboxDownContent = dessus, dessous
	else
		faces = {}
	end
end
local zenithPeint, horizonPeint = Color3.new(), Color3.new()
local jamaisPeint = true
local prochaine = 1
local function proche(a: Color3, b: Color3): boolean
	return math.abs(a.R - b.R) + math.abs(a.G - b.G) + math.abs(a.B - b.B) < 0.01
end
local function peindre(zenith: Color3, horizon: Color3)
	if #faces == 0 then
		return
	end
	if prochaine == 1 and not jamaisPeint and proche(zenith, zenithPeint) and proche(horizon, horizonPeint) then
		return
	end
	if prochaine == 1 then
		zenithPeint, horizonPeint = zenith, horizon
		jamaisPeint = false
	end
	local pixels = buffer.create(COTE * COTE * 4)
	for y = 0, COTE - 1 do
		local c: Color3
		if prochaine == 2 then
			c = zenithPeint
		elseif prochaine == 3 then
			c = horizonPeint
		else
			-- Hauteur sur la face, de 1 en haut a -1 en bas, rapportee a la distance de la face.
			local h = 1 - 2 * (y + 0.5) / COTE
			c = if h <= 0 then horizonPeint else horizonPeint:Lerp(zenithPeint, math.min(h / 0.55, 1))
		end
		local r, g, b = math.floor(c.R * 255 + 0.5), math.floor(c.G * 255 + 0.5), math.floor(c.B * 255 + 0.5)
		for x = 0, COTE - 1 do
			local i = (y * COTE + x) * 4
			buffer.writeu8(pixels, i, r)
			buffer.writeu8(pixels, i + 1, g)
			buffer.writeu8(pixels, i + 2, b)
			buffer.writeu8(pixels, i + 3, 255)
		end
	end
	pcall(function()
		faces[prochaine]:WritePixelsBuffer(Vector2.zero, Vector2.new(COTE, COTE), pixels)
	end)
	prochaine = prochaine % 3 + 1
end

local function c3(r: number, g: number, b: number): Color3
	return Color3.new(r, g, b)
end
local heureRecue, quand = 0.25, os.clock()
ReplicatedStorage:GetAttributeChangedSignal("EpicubeHeure"):Connect(function()
	heureRecue, quand = ReplicatedStorage:GetAttribute("EpicubeHeure") or 0.25, os.clock()
end)
heureRecue = ReplicatedStorage:GetAttribute("EpicubeHeure") or 0.25

RunService.RenderStepped:Connect(function()
	-- Entre deux nouvelles de la partie, le temps passe : une journee dure dix minutes.
	local t = (heureRecue + (os.clock() - quand) / 600) % 1
	local sn = math.sin(t * 2 * math.pi)
	local jour = math.clamp(sn * 3 + 0.5, 0, 1)
	local crepuscule = 1 - math.min(math.abs(sn) * 4, 1)
	local zenith = c3(0.01, 0.015, 0.05):Lerp(c3(0.26, 0.50, 0.92), jour):Lerp(c3(0.5, 0.36, 0.5), crepuscule * 0.25)
	local horizon = c3(0.03, 0.05, 0.11):Lerp(c3(0.66, 0.82, 0.97), jour):Lerp(c3(0.98, 0.56, 0.28), crepuscule * 0.6)
	local teinte = c3(0.62, 0.72, 1.0):Lerp(c3(1.0, 0.98, 0.93), jour):Lerp(c3(1.0, 0.72, 0.5), crepuscule * 0.5)
	-- La lumiere du ciel en plein air, celle du jeu : 0,8 puissance 15 fois ce qui manque au jour.
	local force = 0.8 ^ (15 * (1 - (0.3 + 0.7 * jour)))
	Lighting.OutdoorAmbient = c3(teinte.R * force, teinte.G * force, teinte.B * force)
	Lighting.ClockTime = (t * 24 + 6) % 24
	Lighting.FogColor = horizon
	peindre(zenith, horizon)
end)

-- ---------------------------------------------------------------- viser

local cadre = Instance.new("SelectionBox")
cadre.LineThickness = 0.02
cadre.Color3 = Color3.new(0, 0, 0)
cadre.Transparency = 0.35
cadre.SurfaceTransparency = 1
local cible = Instance.new("Part")
cible.Anchored = true
cible.CanCollide = false
cible.CanQuery = false
cible.Transparency = 1
cible.Size = Vector3.new(T, T, T) * 1.01
cible.Parent = Workspace
cadre.Adornee = cible
cadre.Parent = cible

local filtre = RaycastParams.new()
filtre.FilterType = Enum.RaycastFilterType.Include
filtre.FilterDescendantsInstances = { monde, vivants }

-- Le bloc vise et la case libre devant lui, en blocs comptes depuis l'origine de Roblox ; ou la creature visee.
local function viser(): (Vector3?, Vector3?, number?, number?)
	local camera = Workspace.CurrentCamera
	local perso = moi.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	if not camera or not racine then
		return nil, nil, nil
	end
	-- A la souris, on vise sous le curseur ; au doigt ou a la manette, au milieu de l'ecran.
	local point = camera.ViewportSize / 2
	if UserInputService.MouseEnabled and UserInputService:GetLastInputType() ~= Enum.UserInputType.Touch then
		point = UserInputService:GetMouseLocation()
	end
	local rayon = camera:ViewportPointToRay(point.X, point.Y)
	local touche = Workspace:Raycast(rayon.Origin, rayon.Direction * 400, filtre)
	if not touche then
		return nil, nil, nil
	end
	if (touche.Position - racine.Position).Magnitude > (Reglages.Portee + 1.5) * T then
		return nil, nil, nil
	end
	local creature = touche.Instance:GetAttribute("EpicubeCreature")
	if creature then
		return nil, nil, creature, nil
	end
	local autre = touche.Instance:GetAttribute("EpicubeJoueur")
	if autre then
		return nil, nil, nil, autre
	end
	local dedans = touche.Position - touche.Normal * (T * 0.05)
	local devant = touche.Position + touche.Normal * (T * 0.05)
	local function enBlocs(p: Vector3): Vector3
		return Vector3.new(math.floor(p.X / T), math.floor(p.Y / T), math.floor(p.Z / T))
	end
	return enBlocs(dedans), enBlocs(devant), nil
end

RunService.RenderStepped:Connect(function()
	local bloc = viser()
	if bloc then
		cible.Position = (bloc + Vector3.new(0.5, 0.5, 0.5)) * T
		cadre.Visible = true
	else
		cadre.Visible = false
	end
end)

-- Casser demande du temps, comme partout ailleurs : tant que le bouton reste enfonce, on redemande le bloc
-- vise quatre fois par seconde, et la partie le casse quand la duree y est. Un coup, lui, part a l'appui.
local enfonce = false
local dernier = 0

local function casser(_, etat: Enum.UserInputState)
	if etat == Enum.UserInputState.Begin then
		enfonce = true
		dernier = os.clock()
		local bloc, _, creature, autre = viser()
		if creature then
			Geste:FireServer("frappe", creature)
		elseif autre then
			Geste:FireServer("tape", autre)
		elseif bloc then
			Geste:FireServer("creuse", bloc)
		end
	elseif etat == Enum.UserInputState.End or etat == Enum.UserInputState.Cancel then
		enfonce = false
	end
	return Enum.ContextActionResult.Pass
end

RunService.Heartbeat:Connect(function()
	if not enfonce or os.clock() - dernier < 0.25 then
		return
	end
	dernier = os.clock()
	local bloc = viser()
	if bloc then
		Geste:FireServer("creuse", bloc)
	end
end)

local function poser(_, etat: Enum.UserInputState)
	if etat ~= Enum.UserInputState.Begin then
		return Enum.ContextActionResult.Pass
	end
	local bloc, devant = viser()
	if bloc and devant then
		Geste:FireServer("pose", bloc, devant)
	end
	return Enum.ContextActionResult.Pass
end

ContextActionService:BindAction("EpicubeCasser", casser, true, Enum.UserInputType.MouseButton1, Enum.KeyCode.ButtonR2)
ContextActionService:BindAction("EpicubePoser", poser, true, Enum.UserInputType.MouseButton2, Enum.KeyCode.ButtonL2)
ContextActionService:SetTitle("EpicubeCasser", "Casser")
ContextActionService:SetTitle("EpicubePoser", "Poser")

-- ---------------------------------------------------------------- l'ecran : barre rapide, sac, recettes, phrases

local Objets = require(ReplicatedStorage.Epicube:WaitForChild("Objets"))
local SOMBRE = Color3.fromRGB(18, 18, 26)
local CASE = Color3.fromRGB(40, 40, 54)
local OR = Color3.fromRGB(255, 220, 110)
local ROUGE = Color3.fromRGB(180, 52, 44)

local ecran = Instance.new("ScreenGui")
ecran.Name = "Epicube"
ecran.ResetOnSpawn = false
ecran.Parent = moi:WaitForChild("PlayerGui")

-- Le contenu du sac (36 cases : les neuf premieres sont la barre rapide) et ce que tient le curseur.
local sac: { any } = table.create(36, 0)
local tenu: any = 0
local choisie = 1
-- 0 : rien d'ouvert ; 1 : le sac ; 2 : l'etabli.
local fenetre = 0

local function nouvelleCase(parent: Instance, taille: number): (TextButton, Frame, TextLabel)
	local bouton = Instance.new("TextButton")
	bouton.Size = UDim2.fromOffset(taille, taille)
	bouton.BackgroundColor3 = CASE
	bouton.BorderSizePixel = 0
	bouton.Text = ""
	bouton.AutoButtonColor = false
	bouton.Parent = parent
	local pastille = Instance.new("Frame")
	pastille.AnchorPoint = Vector2.new(0.5, 0.5)
	pastille.Position = UDim2.fromScale(0.5, 0.5)
	pastille.Size = UDim2.fromScale(0.62, 0.62)
	pastille.BorderSizePixel = 0
	pastille.Visible = false
	pastille.Parent = bouton
	-- L'icone de l'objet, celle du jeu ; la pastille de couleur ne se voit que si l'image manque.
	local icone = Instance.new("ImageLabel")
	icone.Name = "Icone"
	icone.Size = UDim2.fromScale(1.3, 1.3)
	icone.AnchorPoint = Vector2.new(0.5, 0.5)
	icone.Position = UDim2.fromScale(0.5, 0.5)
	icone.BackgroundTransparency = 1
	icone.ResampleMode = Enum.ResamplerMode.Pixelated
	icone.Visible = false
	icone.Parent = pastille
	local nombre = Instance.new("TextLabel")
	nombre.BackgroundTransparency = 1
	nombre.Size = UDim2.new(1, -3, 1, -2)
	nombre.TextXAlignment = Enum.TextXAlignment.Right
	nombre.TextYAlignment = Enum.TextYAlignment.Bottom
	nombre.Font = Enum.Font.GothamBold
	nombre.TextSize = 13
	nombre.TextColor3 = Color3.new(1, 1, 1)
	nombre.TextStrokeTransparency = 0.3
	nombre.Text = ""
	nombre.Parent = bouton
	return bouton, pastille, nombre
end

local function remplir(pastille: Frame, nombre: TextLabel, contenu: any)
	if typeof(contenu) == "table" then
		local info = Objets.objets[contenu[1]]
		pastille.BackgroundColor3 = if info then info.couleur else Color3.fromRGB(190, 190, 200)
		pastille.Visible = true
		local icone = pastille:FindFirstChild("Icone") :: ImageLabel?
		if icone then
			local tuile = Textures.icones[contenu[1]]
			icone.Visible = tuile ~= nil and Apparence.habiller(icone, tuile)
			pastille.BackgroundTransparency = if icone.Visible then 1 else 0
		end
		nombre.Text = if contenu[2] > 1 then tostring(contenu[2]) else ""
	else
		pastille.Visible = false
		nombre.Text = ""
	end
end

local function nomDe(contenu: any): string
	if typeof(contenu) ~= "table" then
		return ""
	end
	local info = Objets.objets[contenu[1]]
	return if info then info.nom else "Objet"
end

-- La barre rapide, en bas de l'ecran, et le nom de l'objet tenu.
local barre = Instance.new("Frame")
barre.AnchorPoint = Vector2.new(0.5, 1)
barre.Position = UDim2.new(0.5, 0, 1, -10)
barre.Size = UDim2.fromOffset(9 * 46 + 4, 50)
barre.BackgroundColor3 = SOMBRE
barre.BackgroundTransparency = 0.25
barre.BorderSizePixel = 0
barre.Parent = ecran
local nomTenu = Instance.new("TextLabel")
nomTenu.AnchorPoint = Vector2.new(0.5, 1)
nomTenu.Position = UDim2.new(0.5, 0, 1, -64)
nomTenu.Size = UDim2.fromOffset(300, 20)
nomTenu.BackgroundTransparency = 1
nomTenu.Font = Enum.Font.GothamBold
nomTenu.TextSize = 15
nomTenu.TextColor3 = Color3.new(1, 1, 1)
nomTenu.TextStrokeTransparency = 0.4
nomTenu.Text = ""
nomTenu.Parent = ecran

local rapides = {}
for i = 1, 9 do
	local bouton, pastille, nombre = nouvelleCase(barre, 42)
	bouton.Position = UDim2.fromOffset(4 + (i - 1) * 46, 4)
	local tour = Instance.new("UIStroke")
	tour.Color = OR
	tour.Thickness = 2
	tour.Enabled = i == 1
	tour.Parent = bouton
	rapides[i] = { bouton = bouton, pastille = pastille, nombre = nombre, tour = tour }
end

local function choisir(i: number)
	choisie = i
	for k, c in rapides do
		c.tour.Enabled = k == i
	end
	nomTenu.Text = nomDe(sac[i])
	Geste:FireServer("case", i - 1)
end
for i, c in rapides do
	c.bouton.Activated:Connect(function()
		choisir(i)
	end)
end

-- Le sac : ses vingt-sept cases, la barre rapide en dessous, et a droite ce que l'on peut fabriquer.
local panneau = Instance.new("Frame")
panneau.AnchorPoint = Vector2.new(0.5, 0.5)
panneau.Position = UDim2.fromScale(0.5, 0.45)
panneau.Size = UDim2.fromOffset(9 * 46 + 16 + 230, 4 * 46 + 60)
panneau.BackgroundColor3 = SOMBRE
panneau.BackgroundTransparency = 0.05
panneau.BorderSizePixel = 0
panneau.Visible = false
panneau.Parent = ecran
local titre = Instance.new("TextLabel")
titre.Position = UDim2.fromOffset(10, 6)
titre.Size = UDim2.fromOffset(300, 22)
titre.BackgroundTransparency = 1
titre.Font = Enum.Font.GothamBold
titre.TextSize = 17
titre.TextXAlignment = Enum.TextXAlignment.Left
titre.TextColor3 = OR
titre.Text = "Sac"
titre.Parent = panneau
local survol = Instance.new("TextLabel")
survol.Position = UDim2.fromOffset(120, 6)
survol.Size = UDim2.fromOffset(9 * 46 - 112, 22)
survol.BackgroundTransparency = 1
survol.Font = Enum.Font.Gotham
survol.TextSize = 14
survol.TextXAlignment = Enum.TextXAlignment.Right
survol.TextColor3 = Color3.new(1, 1, 1)
survol.Text = ""
survol.Parent = panneau

local cases = {}
for case = 0, 35 do
	local bouton, pastille, nombre = nouvelleCase(panneau, 42)
	-- En haut les cases du sac (9 a 35), en bas la barre rapide (0 a 8), un peu detachee.
	local rang = if case < 9 then 3 else (case - 9) // 9
	local colonne = case % 9
	bouton.Position = UDim2.fromOffset(8 + colonne * 46, 34 + rang * 46 + (if case < 9 then 8 else 0))
	cases[case] = { bouton = bouton, pastille = pastille, nombre = nombre }
	bouton.MouseEnter:Connect(function()
		survol.Text = nomDe(sac[case + 1])
	end)
	-- Un clic prend ou pose la pile ; un clic droit, la moitie ou un seul.
	bouton.MouseButton1Click:Connect(function()
		Geste:FireServer("clic", case, false)
	end)
	bouton.MouseButton2Click:Connect(function()
		Geste:FireServer("clic", case, true)
	end)
end

local recettes = Instance.new("ScrollingFrame")
recettes.Position = UDim2.fromOffset(9 * 46 + 16, 34)
recettes.Size = UDim2.fromOffset(222, 4 * 46 + 16)
recettes.BackgroundColor3 = Color3.fromRGB(12, 12, 18)
recettes.BorderSizePixel = 0
recettes.ScrollBarThickness = 6
recettes.CanvasSize = UDim2.fromOffset(0, 0)
recettes.Parent = panneau
local titreRecettes = Instance.new("TextLabel")
titreRecettes.Position = UDim2.fromOffset(9 * 46 + 16, 6)
titreRecettes.Size = UDim2.fromOffset(222, 22)
titreRecettes.BackgroundTransparency = 1
titreRecettes.Font = Enum.Font.GothamBold
titreRecettes.TextSize = 15
titreRecettes.TextXAlignment = Enum.TextXAlignment.Left
titreRecettes.TextColor3 = OR
titreRecettes.Text = "Fabriquer"
titreRecettes.Parent = panneau

-- Ce que tient le curseur, pres du pointeur.
local main = Instance.new("Frame")
main.Size = UDim2.fromOffset(26, 26)
main.AnchorPoint = Vector2.new(0.5, 0.5)
main.BorderSizePixel = 0
main.Visible = false
main.ZIndex = 10
main.Parent = ecran

local function compter(): { [number]: number }
	local total = {}
	for _, contenu in sac do
		if typeof(contenu) == "table" then
			total[contenu[1]] = (total[contenu[1]] or 0) + contenu[2]
		end
	end
	return total
end

-- Les recettes dont on a les ingredients. Sans etabli, seulement celles qui tiennent dans 2 x 2 cases.
local function listerRecettes()
	for _, enfant in recettes:GetChildren() do
		enfant:Destroy()
	end
	if fenetre == 0 then
		return
	end
	local total = compter()
	local rang = 0
	for index, recette in Objets.recettes do
		local possible = fenetre == 2 or not recette.grand
		if possible then
			for _, besoin in recette.faut do
				if (total[besoin[1]] or 0) < besoin[2] then
					possible = false
					break
				end
			end
		end
		if possible then
			local info = Objets.objets[recette.sortie]
			local ligne = Instance.new("TextButton")
			ligne.Position = UDim2.fromOffset(3, 3 + rang * 30)
			ligne.Size = UDim2.new(1, -12, 0, 27)
			ligne.BackgroundColor3 = CASE
			ligne.BorderSizePixel = 0
			ligne.Font = Enum.Font.Gotham
			ligne.TextSize = 14
			ligne.TextXAlignment = Enum.TextXAlignment.Left
			ligne.TextColor3 = Color3.new(1, 1, 1)
			ligne.Text = (if info then info.nom else "Objet")
				.. (if recette.nombre > 1 then "  ×" .. recette.nombre else "")
			ligne.Parent = recettes
			-- Le nom commence apres la pastille de couleur.
			local marge = Instance.new("UIPadding")
			marge.PaddingLeft = UDim.new(0, 30)
			marge.Parent = ligne
			local pastille = Instance.new("Frame")
			pastille.Position = UDim2.fromOffset(-25, 5)
			pastille.Size = UDim2.fromOffset(17, 17)
			pastille.BorderSizePixel = 0
			pastille.BackgroundColor3 = if info then info.couleur else Color3.fromRGB(190, 190, 200)
			pastille.Parent = ligne
			local tuile = Textures.icones[recette.sortie]
			if tuile then
				local icone = Instance.new("ImageLabel")
				icone.Size = UDim2.fromOffset(23, 23)
				icone.Position = UDim2.fromOffset(-3, -3)
				icone.BackgroundTransparency = 1
				icone.ResampleMode = Enum.ResamplerMode.Pixelated
				icone.Parent = pastille
				if Apparence.habiller(icone, tuile) then
					pastille.BackgroundTransparency = 1
				else
					icone:Destroy()
				end
			end
			ligne.Activated:Connect(function()
				Geste:FireServer("fabrique", index)
			end)
			rang += 1
		end
	end
	recettes.CanvasSize = UDim2.fromOffset(0, rang * 30 + 6)
end

local function afficher()
	for i, c in rapides do
		remplir(c.pastille, c.nombre, sac[i])
	end
	for case, c in cases do
		remplir(c.pastille, c.nombre, sac[case + 1])
	end
	nomTenu.Text = nomDe(sac[choisie])
	if typeof(tenu) == "table" then
		local info = Objets.objets[tenu[1]]
		main.BackgroundColor3 = if info then info.couleur else Color3.fromRGB(190, 190, 200)
	end
	main.Visible = typeof(tenu) == "table" and fenetre ~= 0
	listerRecettes()
end

local function ouvrirFenetre(n: number)
	fenetre = n
	panneau.Visible = n ~= 0
	titre.Text = if n == 2 then "Établi" else "Sac"
	titreRecettes.Text = if n == 2 then "Fabriquer (établi)" else "Fabriquer"
	afficher()
end

local function basculerSac()
	if fenetre == 0 then
		Geste:FireServer("sac")
	else
		Geste:FireServer("ferme")
		ouvrirFenetre(0)
	end
end

local boutonSac = Instance.new("TextButton")
boutonSac.AnchorPoint = Vector2.new(1, 1)
boutonSac.Position = UDim2.new(1, -10, 1, -10)
boutonSac.Size = UDim2.fromOffset(90, 36)
boutonSac.BackgroundColor3 = ROUGE
boutonSac.BorderSizePixel = 0
boutonSac.Font = Enum.Font.GothamBold
boutonSac.TextSize = 15
boutonSac.TextColor3 = Color3.new(1, 1, 1)
boutonSac.Text = "Sac"
boutonSac.Parent = ecran
boutonSac.Activated:Connect(basculerSac)

RunService.RenderStepped:Connect(function()
	if main.Visible then
		local p = UserInputService:GetMouseLocation()
		main.Position = UDim2.fromOffset(p.X + 14, p.Y - 22)
	end
end)

local chiffres = {
	Enum.KeyCode.One,
	Enum.KeyCode.Two,
	Enum.KeyCode.Three,
	Enum.KeyCode.Four,
	Enum.KeyCode.Five,
	Enum.KeyCode.Six,
	Enum.KeyCode.Seven,
	Enum.KeyCode.Eight,
	Enum.KeyCode.Nine,
}
UserInputService.InputBegan:Connect(function(entree, prise)
	if prise then
		return
	end
	local i = table.find(chiffres, entree.KeyCode)
	if i then
		choisir(i)
	elseif entree.KeyCode == Enum.KeyCode.ButtonR1 then
		choisir(choisie % 9 + 1)
	elseif entree.KeyCode == Enum.KeyCode.ButtonL1 then
		choisir((choisie - 2) % 9 + 1)
	elseif entree.KeyCode == Enum.KeyCode.E or entree.KeyCode == Enum.KeyCode.ButtonY then
		basculerSac()
	elseif entree.KeyCode == Enum.KeyCode.Q then
		Geste:FireServer("jette")
	end
end)

-- Les phrases toutes faites : un bouton, puis la liste. Le bouton n'existe que si Roblox permet au joueur de discuter.
local ouvrir = Instance.new("TextButton")
ouvrir.AnchorPoint = Vector2.new(0, 1)
ouvrir.Position = UDim2.new(0, 10, 1, -10)
ouvrir.Size = UDim2.fromOffset(110, 36)
ouvrir.BackgroundColor3 = ROUGE
ouvrir.BorderSizePixel = 0
ouvrir.Font = Enum.Font.GothamBold
ouvrir.TextSize = 15
ouvrir.TextColor3 = Color3.new(1, 1, 1)
ouvrir.Text = "Phrases"
ouvrir.Visible = false
ouvrir.Parent = ecran

local liste = Instance.new("Frame")
liste.AnchorPoint = Vector2.new(0, 1)
liste.Position = UDim2.new(0, 10, 1, -52)
liste.Size = UDim2.fromOffset(170, #Reglages.Phrases * 30 + 6)
liste.BackgroundColor3 = SOMBRE
liste.BackgroundTransparency = 0.1
liste.BorderSizePixel = 0
liste.Visible = false
liste.Parent = ecran
for i, phrase in Reglages.Phrases do
	local ligne = Instance.new("TextButton")
	ligne.Position = UDim2.fromOffset(3, 3 + (i - 1) * 30)
	ligne.Size = UDim2.new(1, -6, 0, 27)
	ligne.BackgroundColor3 = CASE
	ligne.BorderSizePixel = 0
	ligne.Font = Enum.Font.Gotham
	ligne.TextSize = 14
	ligne.TextColor3 = Color3.new(1, 1, 1)
	ligne.Text = phrase
	ligne.Parent = liste
	ligne.Activated:Connect(function()
		liste.Visible = false
		Geste:FireServer("dit", i)
	end)
end
ouvrir.Activated:Connect(function()
	liste.Visible = not liste.Visible
end)

local function permission()
	ouvrir.Visible = moi:GetAttribute("EpicubeParle") == true
	if not ouvrir.Visible then
		liste.Visible = false
	end
end
moi:GetAttributeChangedSignal("EpicubeParle"):Connect(permission)
permission()

-- Un message tant que la partie n'est pas jointe.
local avis = Instance.new("TextLabel")
avis.AnchorPoint = Vector2.new(0.5, 0)
avis.Position = UDim2.new(0.5, 0, 0, 12)
avis.Size = UDim2.fromOffset(420, 34)
avis.BackgroundColor3 = SOMBRE
avis.BackgroundTransparency = 0.2
avis.BorderSizePixel = 0
avis.Font = Enum.Font.GothamBold
avis.TextSize = 15
avis.TextColor3 = Color3.new(1, 1, 1)
avis.Text = "Connexion à la partie…"
avis.Parent = ecran

-- ---------------------------------------------------------------- le choix de la partie

-- Les parties ouvertes, sur toutes les plateformes : leur mode et leur affluence. Leurs noms, ecrits par
-- leurs hotes, ne viennent pas jusqu'ici.
local choixEcran = Instance.new("ScreenGui")
choixEcran.Name = "EpicubeParties"
choixEcran.ResetOnSpawn = false
choixEcran.DisplayOrder = 10
choixEcran.Parent = moi:WaitForChild("PlayerGui")

local voile = Instance.new("Frame")
voile.Size = UDim2.fromScale(1, 1)
voile.BackgroundColor3 = Color3.new(0, 0, 0)
voile.BackgroundTransparency = 0.35
voile.BorderSizePixel = 0
voile.Active = true
voile.Visible = false
voile.Parent = choixEcran

local carte = Instance.new("Frame")
carte.AnchorPoint = Vector2.new(0.5, 0.5)
carte.Position = UDim2.fromScale(0.5, 0.5)
carte.Size = UDim2.fromOffset(480, 430)
carte.BackgroundColor3 = SOMBRE
carte.BorderSizePixel = 0
carte.Parent = voile
local carteTaille = Instance.new("UISizeConstraint")
carteTaille.MaxSize = Vector2.new(480, 430)
carteTaille.Parent = carte
-- Sur un petit ecran, la carte se serre.
local function ajuster()
	local camera = Workspace.CurrentCamera
	local largeur = if camera then camera.ViewportSize.X else 480
	carte.Size = UDim2.fromOffset(math.min(480, largeur - 20), 430)
end
ajuster()
if Workspace.CurrentCamera then
	Workspace.CurrentCamera:GetPropertyChangedSignal("ViewportSize"):Connect(ajuster)
end

local function texte(
	parent: Instance,
	x: number,
	y: number,
	l: number,
	h: number,
	taille: number,
	gras: boolean,
	contenu: string
): TextLabel
	local t = Instance.new("TextLabel")
	t.Position = UDim2.fromOffset(x, y)
	t.Size = if l > 0 then UDim2.fromOffset(l, h) else UDim2.new(1, l - x, 0, h)
	t.BackgroundTransparency = 1
	t.Font = if gras then Enum.Font.GothamBold else Enum.Font.Gotham
	t.TextSize = taille
	t.TextColor3 = Color3.new(1, 1, 1)
	t.TextXAlignment = Enum.TextXAlignment.Left
	t.TextWrapped = true
	t.Text = contenu
	t.Parent = parent
	return t
end

local choixTitre = texte(carte, 16, 12, -16, 28, 22, true, "Choisir une partie")
choixTitre.TextColor3 = OR
texte(
	carte,
	16,
	42,
	-16,
	36,
	14,
	false,
	"Les parties ouvertes d'Epicube Craft, sur ordinateur, mobile, navigateur, télévision et Roblox."
)

local fermerChoix = Instance.new("TextButton")
fermerChoix.AnchorPoint = Vector2.new(1, 0)
fermerChoix.Position = UDim2.new(1, -10, 0, 10)
fermerChoix.Size = UDim2.fromOffset(30, 30)
fermerChoix.BackgroundColor3 = CASE
fermerChoix.BorderSizePixel = 0
fermerChoix.Font = Enum.Font.GothamBold
fermerChoix.TextSize = 18
fermerChoix.TextColor3 = Color3.new(1, 1, 1)
fermerChoix.Text = "×"
fermerChoix.Visible = false
fermerChoix.Parent = carte
fermerChoix.Activated:Connect(function()
	Choix:FireServer("ferme")
end)

local lignes = Instance.new("ScrollingFrame")
lignes.Position = UDim2.fromOffset(12, 86)
lignes.Size = UDim2.new(1, -24, 0, 290)
lignes.BackgroundColor3 = Color3.fromRGB(12, 12, 18)
lignes.BorderSizePixel = 0
lignes.ScrollBarThickness = 6
lignes.CanvasSize = UDim2.fromOffset(0, 0)
lignes.Parent = carte

local choixAvis = texte(carte, 16, 384, -16, 36, 14, false, "Recherche des parties…")
choixAvis.TextColor3 = Color3.fromRGB(200, 200, 215)

local function nomDuMode(n: number): string
	local m = Reglages.Modes[n + 1]
	return if m then m[2] else Reglages.AutreMode
end

local function montrerParties(vue: { any }, numero: number)
	for _, enfant in lignes:GetChildren() do
		enfant:Destroy()
	end
	for i, p in vue do
		local ligne = Instance.new("TextButton")
		ligne.Position = UDim2.fromOffset(4, 4 + (i - 1) * 50)
		ligne.Size = UDim2.new(1, -14, 0, 46)
		ligne.BackgroundColor3 = if p.ici then Color3.fromRGB(60, 52, 30) else CASE
		ligne.BorderSizePixel = 0
		ligne.AutoButtonColor = true
		ligne.Text = ""
		ligne.Parent = lignes
		texte(ligne, 12, 4, 0, 20, 15, true, "Partie " .. i .. "  ·  " .. nomDuMode(p.mode)).Size =
			UDim2.new(1, -24, 0, 20)
		local affluence = if p.places > 0 then p.joueurs .. " / " .. p.places .. " joueurs" else "Partie d'essai"
		local bas =
			texte(ligne, 12, 24, 0, 18, 13, false, if p.ici then affluence .. "  ·  Vous y êtes" else affluence)
		bas.Size = UDim2.new(1, -24, 0, 18)
		bas.TextColor3 = if p.ici then OR else Color3.fromRGB(190, 190, 205)
		ligne.Activated:Connect(function()
			choixAvis.Text = "Connexion à la partie…"
			Choix:FireServer("partie", numero, i)
		end)
	end
	lignes.CanvasSize = UDim2.fromOffset(0, #vue * 50 + 8)
	choixAvis.Text = if #vue == 0
		then "Aucune partie ouverte pour l'instant. La liste se met à jour toute seule."
		else "Touchez une partie pour la rejoindre."
end

-- Un bouton pour changer de partie en cours de jeu.
local boutonParties = Instance.new("TextButton")
boutonParties.AnchorPoint = Vector2.new(1, 0)
boutonParties.Position = UDim2.new(1, -10, 0, 12)
boutonParties.Size = UDim2.fromOffset(110, 34)
boutonParties.BackgroundColor3 = ROUGE
boutonParties.BorderSizePixel = 0
boutonParties.Font = Enum.Font.GothamBold
boutonParties.TextSize = 15
boutonParties.TextColor3 = Color3.new(1, 1, 1)
boutonParties.Text = "Parties"
boutonParties.Parent = ecran
boutonParties.Activated:Connect(function()
	Choix:FireServer("menu")
end)

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any)
	if quoi == "menu" then
		if a == true then
			voile.Visible = true
			fermerChoix.Visible = b == true
			ouvrirFenetre(0)
		elseif a == false then
			voile.Visible = false
			avis.Text = "Connexion à la partie…"
		elseif a == "depart" then
			choixAvis.Text = "En route vers la partie…"
		elseif a == "echec" then
			choixAvis.Text = "Impossible de rejoindre cette partie pour l'instant. Essayez-en une autre."
		elseif a == "fin" then
			voile.Visible = true
			fermerChoix.Visible = false
			choixAvis.Text = "Cette partie est terminée. Choisissez-en une autre."
			avis.Text = "Cette partie est terminée."
		end
	elseif quoi == "parties" then
		montrerParties(a, b)
	elseif quoi == "sac" then
		avis.Visible = false
		sac = a
		tenu = b
		afficher()
	elseif quoi == "fenetre" then
		ouvrirFenetre(a)
	elseif quoi == "bulle" then
		-- Une phrase toute faite au-dessus de celui qui la dit : le texte vient de l'experience, pas du reseau.
		local phrase = Reglages.Phrases[b]
		if phrase and typeof(a) == "Instance" and a:IsA("BasePart") then
			TextChatService:DisplayBubble(a, phrase)
		end
	elseif quoi == "ferme" then
		avis.Text = "La partie s'est fermée. Nouvel essai…"
		avis.Visible = true
		ouvrirFenetre(0)
	end
end)

-- Le serveur sait si ce joueur doit choisir sa partie : on le lui demande une fois pret.
Choix:FireServer("bonjour")
