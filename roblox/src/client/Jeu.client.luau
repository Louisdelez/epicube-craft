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
			Apparence.habiller(objet, t, objet:GetAttribute("r") :: number?)
			-- La couleur que le jeu donne a certaines faces (fil de reiseki selon sa charge).
			local teinte = objet:GetAttribute("teinte")
			if typeof(teinte) == "Color3" then
				(objet :: any).Color3 = teinte
			end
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
-- Le brouillard du jeu : il commence a 55 % de la vue et couvre tout 8 blocs avant son bout. La vue est celle
-- des parametres (4 a 12 morceaux), que la partie suit.
local VUE = 4 * 16
local function suivreLaVue()
	local v = moi:GetAttribute("EpicubeVue")
	VUE = (if typeof(v) == "number" then math.clamp(v, 4, 12) else 4) * 16
end
moi:GetAttributeChangedSignal("EpicubeVue"):Connect(suivreLaVue)
suivreLaVue()
Lighting.FogStart = VUE * 0.55 * T
Lighting.FogEnd = (VUE - 8) * T

-- Le ciel du jeu est un degrade, du zenith a l'horizon. Roblox ne peint son ciel qu'avec des images
-- envoyees : le degrade est calcule a quatre moments (lever, jour, coucher, nuit, voir l'outil
-- `ecrire_les_images_roblox`), et le ciel passe de l'un a l'autre avec l'heure.
local Images = require(ReplicatedStorage.Epicube:WaitForChild("Images"))
local function imageDuCiel(moment: string, part: string): string?
	local id = Images.ciel[moment][part]
	if id ~= 0 then
		return "rbxassetid://" .. id
	end
	return if RunService:IsStudio() then `rbxasset://textures/epicube/ciel-{moment}-{part}.png` else nil
end
local momentAffiche = ""
local function montrerCiel(moment: string)
	if moment == momentAffiche then
		return
	end
	local cote, dessus, dessous =
		imageDuCiel(moment, "cote"), imageDuCiel(moment, "dessus"), imageDuCiel(moment, "dessous")
	-- Sans images envoyees, le ciel de Roblox reste ; le reste de l'apparence n'en depend pas.
	if not (cote and dessus and dessous) then
		return
	end
	momentAffiche = moment
	ciel.SkyboxBk, ciel.SkyboxFt, ciel.SkyboxLf, ciel.SkyboxRt = cote, cote, cote, cote
	ciel.SkyboxUp, ciel.SkyboxDn = dessus, dessous
end

local function c3(r: number, g: number, b: number): Color3
	return Color3.new(r, g, b)
end
local heureRecue, quand = 0.25, os.clock()
ReplicatedStorage:GetAttributeChangedSignal("EpicubeHeure"):Connect(function()
	heureRecue, quand = ReplicatedStorage:GetAttribute("EpicubeHeure") or 0.25, os.clock()
end)
heureRecue = ReplicatedStorage:GetAttribute("EpicubeHeure") or 0.25

-- L'oeil est-il sous l'eau ? (lib.rs : le bloc ou se trouve l'oeil.)
local dansLeMonde = OverlapParams.new()
dansLeMonde.FilterType = Enum.RaycastFilterType.Include
dansLeMonde.FilterDescendantsInstances = { monde }
local function sousLEau(oeil: Vector3): boolean
	for _, piece in Workspace:GetPartBoundsInBox(CFrame.new(oeil), Vector3.one * 0.05, dansLeMonde) do
		if piece:GetAttribute("b") == Textures.blocs.eau then
			return true
		end
	end
	return false
end
local sousEau = false

RunService.RenderStepped:Connect(function()
	-- Entre deux nouvelles de la partie, le temps passe : une journee dure dix minutes.
	local t = (heureRecue + (os.clock() - quand) / 600) % 1
	local sn = math.sin(t * 2 * math.pi)
	local jour = math.clamp(sn * 3 + 0.5, 0, 1)
	local crepuscule = 1 - math.min(math.abs(sn) * 4, 1)
	local horizon = c3(0.03, 0.05, 0.11):Lerp(c3(0.66, 0.82, 0.97), jour):Lerp(c3(0.98, 0.56, 0.28), crepuscule * 0.6)
	local teinte = c3(0.62, 0.72, 1.0):Lerp(c3(1.0, 0.98, 0.93), jour):Lerp(c3(1.0, 0.72, 0.5), crepuscule * 0.5)
	local clarte, ambiante = 0.3 + 0.7 * jour, 0.04
	local debut, fin = VUE * 0.55 * T, (VUE - 8) * T
	-- Le moment du ciel : lever et coucher le temps que le ciel change de couleur, jour ou nuit sinon.
	local moment = if crepuscule > 0.5
		then (if math.cos(t * 2 * math.pi) > 0 then "lever" else "coucher")
		elseif sn > 0 then "jour"
		else "nuit"
	local dim = moi:GetAttribute("EpicubeDim") or 0
	if dim == 1 then
		-- Yomi : ni ciel ni jour, une lueur rouge permanente, un brouillard serre.
		horizon, clarte, ambiante, moment = c3(0.24, 0.06, 0.03), 0, 0.16, "yomi"
		debut, fin = 12 * T, math.min(VUE - 8, 90) * T
	elseif dim == 2 then
		-- Takamagahara : un crepuscule violet fige.
		horizon, teinte, clarte, ambiante, moment = c3(0.10, 0.05, 0.16), c3(0.82, 0.74, 1.0), 0.8, 0.10, "takamagahara"
	end
	local camera = Workspace.CurrentCamera
	sousEau = camera ~= nil and sousLEau(camera.CFrame.Position)
	if moi:GetAttribute("EpicubeSousEau") ~= sousEau then
		moi:SetAttribute("EpicubeSousEau", sousEau)
	end
	if sousEau then
		horizon, moment = c3(0.06, 0.2, 0.5), "eau"
		debut, fin = 1 * T, 24 * T
	end
	-- La lumiere du ciel en plein air, celle du jeu : 0,8 puissance 15 fois ce qui manque au jour.
	local force = 0.8 ^ (15 * (1 - clarte))
	local r, g, b = teinte.R * force, teinte.G * force, teinte.B * force
	-- Les aplats de celluloid du jeu (shader.wgsl, shade) : l'intensite arrondie au sixieme, aux trois quarts ;
	-- la nuit en devient plus claire de moitie. Jamais sous la lueur ambiante.
	local pic = math.max(r, g, b, 0.001)
	local k = 0.25 + 0.75 * (math.floor(pic * 6 + 0.5) / 6) / pic
	r, g, b = math.max(r * k, ambiante), math.max(g * k, ambiante), math.max(b * k, ambiante)
	Lighting.OutdoorAmbient = c3(math.min(r, 1), math.min(g, 1), math.min(b, 1))
	Lighting.Ambient = c3(ambiante, ambiante, ambiante)
	Lighting.ClockTime = (t * 24 + 6) % 24
	Lighting.FogColor = horizon
	Lighting.FogStart, Lighting.FogEnd = debut, fin
	-- Les astres : le soleil et la lune a la surface seulement, les etoiles aussi a Takamagahara.
	ciel.CelestialBodiesShown = dim == 0 and not sousEau and ciel.SunTextureId ~= ""
	ciel.StarCount = if sousEau or dim == 1 then 0 else 1500
	montrerCiel(moment)
end)

-- ---------------------------------------------------------------- viser

-- Le cadre du bloc vise, celui du jeu (lib.rs, push_outline) : douze baguettes presque noires, a peine plus
-- grandes que le bloc.
local cadre = Instance.new("Model")
cadre.Name = "EpicubeCadre"
local baguettes: { { any } } = {}
for axe = 1, 3 do
	for _, ab in { { -1, -1 }, { -1, 1 }, { 1, -1 }, { 1, 1 } } do
		local b = Instance.new("Part")
		b.Anchored = true
		b.CanCollide = false
		b.CanQuery = false
		b.CanTouch = false
		b.CastShadow = false
		b.Material = Enum.Material.SmoothPlastic
		b.Color = Color3.fromRGB(12, 12, 12)
		local cote = { 0.012, 0.012, 0.012 }
		cote[axe] = 1.004
		b.Size = Vector3.new(cote[1], cote[2], cote[3]) * T
		local decale = { 0, 0, 0 }
		decale[axe % 3 + 1] = ab[1] * 0.502
		decale[(axe + 1) % 3 + 1] = ab[2] * 0.502
		b.Parent = cadre
		table.insert(baguettes, { b, Vector3.new(decale[1], decale[2], decale[3]) * T })
	end
end
-- Les fissures du bloc que l'on casse : une boite a peine plus grande que lui, ses six faces fissurees.
local fissure = Instance.new("Part")
fissure.Name = "EpicubeFissure"
fissure.Anchored = true
fissure.CanCollide = false
fissure.CanQuery = false
fissure.CanTouch = false
fissure.CastShadow = false
fissure.Transparency = 1
fissure.Size = Vector3.one * 1.006 * T
for _, face in Enum.NormalId:GetEnumItems() do
	local tex = Instance.new("Texture")
	tex.Face = face
	tex.StudsPerTileU, tex.StudsPerTileV = 1.006 * T, 1.006 * T
	tex.Parent = fissure
end
local fissureMontree = -1
local function montrerFissure(bloc: Vector3?, frac: number?)
	local etape = if bloc and frac then math.min(math.floor(frac * 4), 3) else -1
	if etape < 0 then
		fissure.Parent = nil
		fissureMontree = -1
		return
	end
	fissure.Position = ((bloc :: Vector3) + Vector3.new(0.5, 0.5, 0.5)) * T
	if etape ~= fissureMontree then
		fissureMontree = etape
		for _, tex in fissure:GetChildren() do
			tex:SetAttribute("t", Textures.fissures + etape)
			habillerFace(tex)
		end
	end
	fissure.Parent = Workspace
end

local filtre = RaycastParams.new()
filtre.FilterType = Enum.RaycastFilterType.Include
filtre.FilterDescendantsInstances = { monde, vivants }

-- Le bloc vise et la case libre devant lui, en blocs comptes depuis l'origine de Roblox ; ou la creature visee.
local function viser(): (Vector3?, Vector3?, number?, number?, number?)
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
	-- Les etres d'un autre monde (surface, Yomi, Takamagahara) ne se voient pas ici : le regard les traverse.
	local maDim = moi:GetAttribute("EpicubeDim") or 0
	local depart, reste = rayon.Origin, 400
	local touche = Workspace:Raycast(depart, rayon.Direction * reste, filtre)
	for _ = 1, 6 do
		if not touche or (touche.Instance:GetAttribute("EpicubeDim") or maDim) == maDim then
			break
		end
		reste -= (touche.Position - depart).Magnitude + 0.05
		depart = touche.Position + rayon.Direction * 0.05
		touche = if reste > 0 then Workspace:Raycast(depart, rayon.Direction * reste, filtre) else nil
	end
	if not touche or (touche.Instance:GetAttribute("EpicubeDim") or maDim) ~= maDim then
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
	-- Le bloc lui-meme, pour la duree du minage.
	return enBlocs(dedans), enBlocs(devant), nil, nil, touche.Instance:GetAttribute("b")
end

RunService.RenderStepped:Connect(function()
	local bloc = viser()
	if bloc then
		local centre = (bloc + Vector3.new(0.5, 0.5, 0.5)) * T
		for _, b in baguettes do
			b[1].CFrame = CFrame.new(centre + b[2])
		end
		cadre.Parent = Workspace
	else
		cadre.Parent = nil
	end
end)

-- Casser demande du temps, comme partout ailleurs : tant que le bouton reste enfonce, on redemande le bloc
-- vise quatre fois par seconde, et la partie le casse quand la duree y est. Un coup, lui, part a l'appui.
local enfonce = false
-- Le temps depuis le dernier coup porte : la jauge sous le viseur se remplit a la cadence de l'arme.
local depuisCoup = 10
local brandi = false

local function casser(_, etat: Enum.UserInputState)
	if etat == Enum.UserInputState.Begin then
		enfonce = true
		-- Le coup de bras, que son propre corps montre aussi.
		moi:SetAttribute("EpicubeCoup", (moi:GetAttribute("EpicubeCoup") or 0) + 1)
		local bloc, _, creature, autre = viser()
		-- Une lame siffle quand on la brandit (voir plus bas).
		brandi = true
		-- Bouclier leve : on ne frappe pas.
		if moi:GetAttribute("EpicubeGarde") == true then
			return Enum.ContextActionResult.Pass
		end
		if creature and depuisCoup > 0.12 then
			Geste:FireServer("frappe", creature, moi:GetAttribute("EpicubeCourt") == true)
			depuisCoup = 0
		elseif autre and depuisCoup > 0.12 then
			Geste:FireServer("tape", autre)
			depuisCoup = 0
		elseif not bloc and not creature and not autre then
			-- Un coup dans le vide : l'arme doit quand meme revenir en garde.
			Geste:FireServer("rate")
			depuisCoup = 0
		end
	elseif etat == Enum.UserInputState.End or etat == Enum.UserInputState.Cancel then
		enfonce = false
	end
	return Enum.ContextActionResult.Pass
end

-- Le clic droit, comme dans le jeu (lib.rs) : l'arc se tend tant qu'on le tient, une arme de jet part a
-- l'appui, le bouclier se leve ; sinon, une creature propose ce qu'elle a (echanges, chariot), et le reste du
-- temps on pose, on mange, on boit, on enfile, quatre fois par seconde tant que le bouton reste enfonce.
local droitEnfonce, droitAppui = false, false
local function poser(_, etat: Enum.UserInputState)
	if etat == Enum.UserInputState.Begin then
		droitEnfonce, droitAppui = true, true
	elseif etat == Enum.UserInputState.End or etat == Enum.UserInputState.Cancel then
		droitEnfonce = false
	end
	return Enum.ContextActionResult.Pass
end

ContextActionService:BindAction("EpicubeCasser", casser, true, Enum.UserInputType.MouseButton1, Enum.KeyCode.ButtonR2)
ContextActionService:BindAction("EpicubePoser", poser, true, Enum.UserInputType.MouseButton2, Enum.KeyCode.ButtonL2)
-- Au doigt, les memes boutons que le jeu (touch.rs) : Frapper, Utiliser.
ContextActionService:SetTitle("EpicubeCasser", "Frapper")
ContextActionService:SetTitle("EpicubePoser", "Utiliser")

-- ---------------------------------------------------------------- l'ecran, dessine comme celui du jeu

-- Barre rapide, coeurs, onigiris, viseur, nom de l'objet tenu, fenetre du sac et des recettes : memes
-- dimensions, memes couleurs, meme police que client/src/hud.rs. Une unite d'interface vaut `s` pixels.
local Objets = require(ReplicatedStorage.Epicube:WaitForChild("Objets"))
local Modeles = require(ReplicatedStorage.Epicube:WaitForChild("Modeles"))
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local Bruits = require(script.Parent:WaitForChild("Bruits"))
local Touches = require(script.Parent:WaitForChild("Touches"))
local Partage = require(script.Parent:WaitForChild("Partage"))
local B = Ecran.BLANC

-- La vie et la barre d'objets de Roblox laissent la place a celles du jeu.
pcall(function()
	local StarterGui = game:GetService("StarterGui")
	StarterGui:SetCoreGuiEnabled(Enum.CoreGuiType.Health, false)
	StarterGui:SetCoreGuiEnabled(Enum.CoreGuiType.Backpack, false)
end)
-- Pas de fenetre de chat ni de champ de texte libre : le jeu parle par ses phrases toutes faites (bouton
-- « Phrases »), qui s'affichent en bulles au-dessus des tetes.
task.spawn(function()
	for _, nom in { "ChatWindowConfiguration", "ChatInputBarConfiguration" } do
		local config = TextChatService:WaitForChild(nom, 30)
		if config then
			(config :: any).Enabled = false
		end
	end
end)

local ecran = Instance.new("ScreenGui")
ecran.Name = "Epicube"
ecran.ResetOnSpawn = false
ecran.IgnoreGuiInset = true
ecran.Parent = moi:WaitForChild("PlayerGui")
local function calque(nom: string, ordre: number): Frame
	local f = Instance.new("Frame")
	f.Name = nom
	f.BackgroundTransparency = 1
	f.Size = UDim2.fromScale(1, 1)
	f.ZIndex = ordre
	f.Parent = ecran
	return f
end
local calqueHud = calque("Hud", 1)
local calqueFenetre = calque("Fenetre", 2)
local calqueCurseur = calque("Curseur", 3)

-- Le contenu du sac (36 cases : les neuf premieres sont la barre rapide) et ce que tient le curseur.
local sac: { any } = table.create(36, 0)
local tenu: any = 0
local choisie = 1
-- 0 : rien d'ouvert ; 1 : le sac ; 2 : l'etabli.
local fenetre = 0
local faim = 20
local nomJusqua = 0
-- L'armure portee, la grille de fabrication et sa sortie, le conteneur ouvert (four, coffre), les offres du
-- marchand et de l'autel, l'enclume, l'experience et le mode de jeu (1 : creatif, 3 : spectateur).
local armure: { any } = table.create(4, 0)
local grille: { any } = table.create(9, 0)
local sortie: any = 0
local contenu: { any } = table.create(27, 0)
local flamme, cuisson = 0, 0
local marchand: { any } = {}
local offres: { any } = {}
local etageres = 0
local forge: any = 0
local niveau, progres = 0, 0
local mode = 0
local extreme = false
local mondeAffiche = -1
local avisTexte: string? = "Connexion à la partie..."
-- Un message au milieu de l'ecran, et jusqu'a quand (hud.rs, info) ; l'avancement du minage ; le bouclier
-- abattu, et jusqu'a quand.
local message: { any }? = nil
-- La tension de l'arc, en secondes.
local tension = 0
local minageFrac: number? = nil
local bouclierJusqua = 0

local function taille(): Vector2
	local camera = Workspace.CurrentCamera
	return if camera then camera.ViewportSize else Vector2.new(1280, 720)
end
local function nomDe(id: number): string
	local info = Objets.objets[id]
	return if info then info.nom else "Objet"
end

local function vider(f: Instance)
	for _, enfant in f:GetChildren() do
		enfant:Destroy()
	end
end

-- Une zone cliquable, invisible.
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

-- Case en creux (hud.rs, slot) : bord sombre en haut a gauche.
local function case(parent: Instance, x: number, y: number, cote: number, s: number, vive: boolean)
	Ecran.biseau(
		parent,
		x,
		y,
		cote,
		cote,
		s,
		if vive then Ecran.CASE_VIVE else Ecran.CASE,
		Ecran.PANNEAU_SOMBRE,
		Ecran.PANNEAU_CLAIR
	)
end

local choisir: (number) -> ()

local function dessinerHud()
	vider(calqueHud)
	local t = taille()
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	local vie = (moi:GetAttribute("EpicubeVie") or 20) :: number
	local mort = vie <= 0 and avisTexte == nil
	local cx, cy = math.floor(w / 2), math.floor(h / 2)
	-- Viseur : croix blanche cernee de noir, au milieu de l'ecran quand la souris y est tenue.
	if UserInputService.MouseBehavior == Enum.MouseBehavior.LockCenter and not mort then
		for _, c in { { s, { 0, 0, 0, 0.5 } }, { 0, { 1, 1, 1, 0.9 } } } do
			local o = c[1]
			Ecran.rect(calqueHud, cx - 5 * s + o, cy - 0.5 * s + o, 10 * s, s, c[2])
			Ecran.rect(calqueHud, cx - 0.5 * s + o, cy - 5 * s + o, s, 10 * s, c[2])
		end
	end
	-- La jauge sous le viseur : la recharge de l'arme, ou le bouclier abattu qui attend d'etre releve.
	local enMain = sac[choisie]
	local idEnMain = if typeof(enMain) == "table" then enMain[1] else nil
	local jauge: number? = nil
	if tension > 0 then
		-- L'arc tendu : la force du tir (items::draw_power).
		local k = math.clamp(tension, 0, 1)
		jauge = (k * k + 2 * k) / 3
	elseif bouclierJusqua > os.clock() and idEnMain == Modeles.bouclier then
		jauge = 1 - (bouclierJusqua - os.clock()) / 5
	else
		local cadence = (idEnMain and Objets.cadence[idEnMain]) or 4
		local k = depuisCoup * cadence
		if cadence < 3.9 and k < 1 then
			jauge = k
		end
	end
	if jauge and not mort then
		local gx, gy = cx - 8 * s, cy + 8 * s
		Ecran.rect(calqueHud, gx - s, gy - s, 18 * s, 4 * s, { 0.07, 0.06, 0.13, 0.8 })
		local plein = jauge >= 0.92
		Ecran.rect(
			calqueHud,
			gx,
			gy,
			math.floor(16 * math.clamp(jauge, 0, 1)) * s,
			2 * s,
			if plein then { 0.91, 0.73, 0.23, 1 } else { 0.9, 0.9, 0.95, 1 }
		)
	end
	-- L'avancement du minage, sous le viseur.
	if minageFrac then
		Ecran.rect(calqueHud, w / 2 - 12 * s, h / 2 + 9 * s, 24 * s, 3 * s, { 0, 0, 0, 0.6 })
		Ecran.rect(calqueHud, w / 2 - 12 * s, h / 2 + 9 * s, 24 * s * minageFrac, 3 * s, B)
	end
	-- La barre de vie du boss, en haut de l'ecran.
	local boss = moi:GetAttribute("EpicubeBoss")
	if typeof(boss) == "number" then
		local bw, bh = math.floor(w * 0.4), 5 * s
		local x, y = math.floor((w - bw) / 2), 16 * s
		-- Le Ryujin en mauve, Orochi en rouge sang.
		local orochi = moi:GetAttribute("EpicubeBossGenre") == 112
		local titre = if orochi then "Orochi, le serpent aux trois têtes" else "Ryûjin, dragon de Takamagahara"
		Ecran.texte(
			calqueHud,
			(w - Ecran.largeur(titre, s)) / 2,
			y - 11 * s,
			s,
			titre,
			if orochi then { 1, 0.55, 0.5, 1 } else { 0.9, 0.6, 1, 1 }
		)
		Ecran.biseau(
			calqueHud,
			x - s,
			y - s,
			bw + 2 * s,
			bh + 2 * s,
			s,
			{ 0, 0, 0, 0.7 },
			Ecran.PANNEAU_SOMBRE,
			Ecran.PANNEAU_CLAIR
		)
		Ecran.rect(
			calqueHud,
			x,
			y,
			bw * math.clamp(boss, 0, 1),
			bh,
			if orochi then { 0.75, 0.12, 0.2, 1 } else { 0.72, 0.25, 0.9, 1 }
		)
	end
	-- La barre du raid : rouge, sous celle du boss s'il y en a un.
	local raid = moi:GetAttribute("EpicubeRaid")
	if typeof(raid) == "number" then
		local bw, bh = math.floor(w * 0.4), 5 * s
		local x, y = math.floor((w - bw) / 2), if typeof(boss) == "number" then 36 * s else 16 * s
		local titre = moi:GetAttribute("EpicubeRaidTitre")
		titre = if typeof(titre) == "string" then titre else "Raid des nobushi"
		Ecran.texte(calqueHud, (w - Ecran.largeur(titre, s)) / 2, y - 11 * s, s, titre, { 1, 0.55, 0.5, 1 })
		Ecran.biseau(
			calqueHud,
			x - s,
			y - s,
			bw + 2 * s,
			bh + 2 * s,
			s,
			{ 0, 0, 0, 0.7 },
			Ecran.PANNEAU_SOMBRE,
			Ecran.PANNEAU_CLAIR
		)
		Ecran.rect(calqueHud, x, y, bw * math.clamp(raid, 0, 1), bh, { 0.85, 0.18, 0.2, 1 })
	end
	-- Le message du milieu de l'ecran (entree dans un monde...), qui s'efface en sa derniere seconde.
	local function messages()
		if message and os.clock() < message[2] then
			local a = math.min(message[2] - os.clock(), 1)
			local tw = Ecran.largeur(message[1], s)
			Ecran.rect(calqueHud, (w - tw) / 2 - 4 * s, h * 0.25 - 3 * s, tw + 8 * s, 14 * s, { 0, 0, 0, 0.4 * a })
			Ecran.texte(calqueHud, (w - tw) / 2, h * 0.25, s, message[1], { 1, 0.95, 0.6, a })
		end
	end
	-- L'ecran de mort du jeu : une bande rouge, « Vous etes mort », et de quoi renaitre (Entree, ou un appui).
	local function fin()
		if not mort then
			return
		end
		local s2 = s * 2
		local titre = "Vous êtes mort"
		local suite = if extreme
			then "Mode extrême : Entrée pour continuer en spectateur"
			else "Appuyez sur Entrée pour réapparaître"
		local haut = h / 2 - 30 * s
		Ecran.rect(calqueHud, 0, haut, w, 28 * s + 22 * s, { 0.45, 0, 0, 0.55 })
		Ecran.texte(calqueHud, (w - Ecran.largeur(titre, s2)) / 2, haut + 8 * s, s2, titre, B)
		Ecran.texte(
			calqueHud,
			(w - Ecran.largeur(suite, s)) / 2,
			haut + 12 * s + 22 * s,
			s,
			suite,
			{ 0.9, 0.9, 0.9, 1 }
		)
		zone(calqueHud, 0, haut, w, 50 * s).Activated:Connect(function()
			Geste:FireServer("renait")
		end)
	end
	-- Un spectateur n'a ni barre rapide, ni vie, ni faim.
	if mode == 3 then
		messages()
		fin()
		return
	end
	-- Barre rapide.
	local cellule = 20 * s
	local bx, by = math.floor((w - 9 * cellule) / 2), h - cellule - 3 * s
	Ecran.biseau(
		calqueHud,
		bx - 2 * s,
		by - 2 * s,
		9 * cellule + 4 * s,
		cellule + 4 * s,
		s,
		{ 0.1, 0.1, 0.13, 0.75 },
		Ecran.PANNEAU_CLAIR,
		Ecran.PANNEAU_SOMBRE
	)
	for i = 1, 9 do
		local x = bx + (i - 1) * cellule
		case(calqueHud, x + s, by + s, cellule - 2 * s, s, false)
		local c = sac[i]
		if typeof(c) == "table" then
			Ecran.objet(calqueHud, x + 2 * s, by + 2 * s, 16 * s, c)
		end
		zone(calqueHud, x, by, cellule, cellule).Activated:Connect(function()
			choisir(i)
		end)
	end
	-- Case choisie : cadre clair par-dessus.
	local sx = bx + (choisie - 1) * cellule
	local clair = { 1, 0.95, 0.7, 1 }
	Ecran.rect(calqueHud, sx - s, by - s, cellule + 2 * s, 2 * s, clair)
	Ecran.rect(calqueHud, sx - s, by + cellule - s, cellule + 2 * s, 2 * s, clair)
	Ecran.rect(calqueHud, sx - s, by - s, 2 * s, cellule + 2 * s, clair)
	Ecran.rect(calqueHud, sx + cellule - s, by - s, 2 * s, cellule + 2 * s, clair)
	-- Vie a gauche, faim a droite : dix icones de deux points chacune.
	local iy = by - 12 * s
	local hud = Textures.hud
	local effets = (moi:GetAttribute("EpicubeEffets") or 0) :: number
	-- Experience : une barre fine au-dessus de la barre rapide, et le niveau en son milieu.
	local mortel = mode ~= 1 and mode ~= 3
	if mortel and (niveau > 0 or progres > 0) then
		local xw, xy = 9 * cellule, by - 5 * s
		Ecran.rect(calqueHud, bx, xy, xw, 2 * s, { 0.05, 0.08, 0.05, 0.8 })
		Ecran.rect(calqueHud, bx, xy, math.floor(xw * math.clamp(progres, 0, 1)), 2 * s, { 0.5, 1, 0.3, 1 })
		if niveau > 0 then
			local texte = tostring(niveau)
			local tx = math.floor(bx + (xw - Ecran.largeur(texte, s)) / 2)
			Ecran.texte(calqueHud, tx + s, xy - 7 * s, s, texte, { 0, 0, 0, 0.8 })
			Ecran.texte(calqueHud, tx, xy - 8 * s, s, texte, { 0.5, 1, 0.3, 1 })
		end
	end
	-- L'armure au-dessus de la vie, seulement quand on en porte.
	local points = 0
	for _, c in armure do
		if typeof(c) == "table" then
			local o = Objets.objets[c[1]]
			points += if o then o.armure else 0
		end
	end
	if points > 0 and mortel then
		for i = 0, 9 do
			local x = bx + i * 8 * s
			Ecran.hud(calqueHud, x, iy - 10 * s, s, hud.armureVide, 0, 9, B)
			local plein = math.clamp((points - i * 2) / 2, 0, 1)
			if plein > 0 then
				Ecran.hud(calqueHud, x, iy - 10 * s, s, hud.armure, 0, if plein < 1 then 5 else 9, B)
			end
		end
	end
	-- Un createur ou un spectateur n'a ni vie ni faim.
	for i = 0, if mortel then 9 else -1 do
		local x = bx + i * 8 * s
		-- Les coeurs tremblent quand la vie est basse.
		local tremble = if vie <= 6 then math.floor(math.sin(os.clock() * 14 + i * 1.7) * s + 0.5) else 0
		Ecran.hud(calqueHud, x, iy + tremble, s, hud.coeurVide, 0, 9, B)
		local plein = math.clamp((vie - i * 2) / 2, 0, 1)
		if plein > 0 then
			-- Empoisonne : des coeurs verts. Mode extreme : des coeurs sombres, il n'y en aura pas d'autres.
			local teinte = if bit32.btest(effets, 1)
				then { 0.55, 0.85, 0.3, 1 }
				elseif extreme then { 0.72, 0.42, 0.62, 1 }
				else B
			Ecran.hud(calqueHud, x, iy + tremble, s, hud.coeur, 0, if plein < 1 then 5 else 9, teinte)
		end
		local fx = bx + 9 * cellule - 8 * s - i * 8 * s
		Ecran.hud(calqueHud, fx, iy, s, hud.onigiriVide, 0, 9, B)
		local rassasie = math.clamp((faim - i * 2) / 2, 0, 1)
		if rassasie > 0 then
			-- Nausee : les onigiris verdissent.
			local teinte = if bit32.btest(effets, 2) then { 0.7, 0.85, 0.4, 1 } else B
			if rassasie < 1 then
				Ecran.hud(calqueHud, fx, iy, s, hud.onigiri, 4, 5, teinte)
			else
				Ecran.hud(calqueHud, fx, iy, s, hud.onigiri, 0, 9, teinte)
			end
		end
	end
	-- Les bulles d'air sous l'eau, au-dessus des onigiris.
	local air = (moi:GetAttribute("EpicubeAir") or 10) :: number
	if air < 10 and mortel then
		for i = 0, math.max(math.ceil(air), 0) - 1 do
			Ecran.hud(calqueHud, bx + 9 * cellule - 8 * s - i * 8 * s, iy - 10 * s, s, hud.bulle, 0, 9, B)
		end
	end
	-- Le nom de l'objet tenu, un instant apres l'avoir pris en main.
	local tenuEnMain = sac[choisie]
	if typeof(tenuEnMain) == "table" and os.clock() < nomJusqua then
		local nom = nomDe(tenuEnMain[1])
		local a = math.min(nomJusqua - os.clock(), 1)
		Ecran.texte(calqueHud, (w - Ecran.largeur(nom, s)) / 2, iy - 14 * s, s, nom, { 1, 1, 1, a })
	end
	-- Un message en haut de l'ecran (partie en cours de connexion, partie fermee).
	if avisTexte then
		local l = Ecran.largeur(avisTexte, s) + 12 * s
		Ecran.biseau(
			calqueHud,
			(w - l) / 2,
			14 * s,
			l,
			14 * s,
			s,
			Ecran.PANNEAU,
			Ecran.PANNEAU_CLAIR,
			Ecran.PANNEAU_SOMBRE
		)
		Ecran.texte(calqueHud, (w - l) / 2 + 6 * s, 17 * s, s, avisTexte, Ecran.TITRE)
	end
	messages()
	fin()
end

-- Ce qui bouge a l'ecran (le nom de l'objet tenu qui s'efface, les coeurs qui tremblent, les jauges, le
-- message du milieu) : on redessine le HUD vingt fois par seconde, le temps qu'il faut.
local dernierDessin = 0
RunService.Heartbeat:Connect(function(dt)
	depuisCoup += dt
	local maintenant = os.clock()
	local vie = (moi:GetAttribute("EpicubeVie") or 20) :: number
	local enMain = sac[choisie]
	local cadence = if typeof(enMain) == "table" then Objets.cadence[enMain[1]] or 4 else 4
	local vivant = (nomJusqua > 0 and maintenant < nomJusqua + 0.1 and maintenant > nomJusqua - 1)
		or (vie > 0 and vie <= 6 and mode ~= 1 and mode ~= 3)
		or minageFrac ~= nil
		or (cadence < 3.9 and depuisCoup * cadence < 1.1)
		or bouclierJusqua > maintenant - 0.1
		or tension > 0
		or (message ~= nil and maintenant < message[2] + 0.1)
	if vivant and maintenant - dernierDessin > 0.05 then
		dernierDessin = maintenant
		dessinerHud()
	end
end)

choisir = function(i: number)
	-- Changer d'arme la remet en garde (lib.rs, select).
	if i ~= choisie then
		depuisCoup = 0
	end
	choisie = i
	nomJusqua = os.clock() + 2.5
	Geste:FireServer("case", i - 1)
	dessinerHud()
end

-- Une info-bulle (hud.rs) : un cadre violet sombre, la premiere ligne en blanc.
local bulle: Frame? = nil
local function montrerBulle(lignes: { string })
	if bulle then
		bulle:Destroy()
		bulle = nil
	end
	if #lignes == 0 then
		return
	end
	local s = Ecran.echelle(taille())
	local tw = 0
	for _, l in lignes do
		tw = math.max(tw, Ecran.largeur(l, s))
	end
	tw += 8 * s
	local th = #lignes * 10 * s + 6 * s
	local boite = Instance.new("Frame")
	boite.BackgroundTransparency = 1
	boite.Size = UDim2.fromOffset(tw, th)
	boite.Parent = calqueCurseur
	Ecran.biseau(boite, 0, 0, tw, th, s, { 0.06, 0.03, 0.12, 0.96 }, { 0.36, 0.2, 0.62, 1 }, { 0.16, 0.08, 0.3, 1 })
	for i, l in lignes do
		Ecran.texte(boite, 4 * s, 4 * s + (i - 1) * 10 * s, s, l, if i == 1 then B else { 0.75, 0.75, 0.8, 1 })
	end
	bulle = boite
end

local function compter(): { [number]: number }
	local total = {}
	for _, pile in sac do
		if typeof(pile) == "table" then
			total[pile[1]] = (total[pile[1]] or 0) + pile[2]
		end
	end
	return total
end

-- Ce que l'on a d'un ingredient de recette : un objet, ou tous ceux de sa famille (n'importe quelles planches,
-- n'importe quel tronc...).
local function possede(total: { [number]: number }, besoin: number): number
	local famille = Objets.familles[besoin]
	if not famille then
		return total[besoin] or 0
	end
	local n = 0
	for _, membre in famille.membres do
		n += total[membre] or 0
	end
	return n
end
local function nomDuBesoin(besoin: number): string
	local famille = Objets.familles[besoin]
	return if famille then famille.nom else nomDe(besoin)
end

local RCOLS = 7
local TITRES = { "Inventaire", "Établi", "Four", "Coffre", "Marchand", "Autel d'enchantement", "Enclume" }
TITRES[11] = "Grand tansu"
-- Ce qui paie l'autel d'enchantement : le gunjo (le lapis-lazuli de Minecraft).
local GUNJO = Objets.cles["gunjo"] or 0

-- Les lignes d'une info-bulle pour une pile : son nom, ses enchantements, ce qu'elle protege.
local function bulleDe(c: { any }): { string }
	local lignes = { nomDe(c[1]) }
	if typeof(c[4]) == "table" then
		for _, e in c[4] do
			local noms = Objets.enchantements[e[1]]
			if noms then
				table.insert(lignes, "  " .. (noms[e[2]] or noms[1]))
			end
		end
	end
	local info = Objets.objets[c[1]]
	if info and info.armure > 0 then
		table.insert(
			lignes,
			if info.robustesse > 0
				then `Armure +{info.armure}, robustesse +{info.robustesse}`
				else `Armure +{info.armure}`
		)
	end
	return lignes
end

local function payer(niveaux: number): boolean
	return mode == 1 or niveau >= niveaux
end

local function dessinerFenetre()
	vider(calqueFenetre)
	montrerBulle({})
	if fenetre == 0 then
		return
	end
	local t = taille()
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	local cellule = 18 * s
	Ecran.rect(calqueFenetre, 0, 0, w, h, { 0, 0, 0.02, 0.55 }).Active = true
	-- La disposition du jeu (hud.rs, layout).
	local creatif = fenetre == 1 and mode == 1
	local liste = {}
	if not creatif and (fenetre == 1 or fenetre == 2) then
		for index, r in Objets.recettes do
			if fenetre == 2 or not r.grand then
				table.insert(liste, index)
			end
		end
	end
	local rangs = if fenetre == 1 then 4 elseif fenetre == 11 then 6 elseif fenetre == 5 then 5 else 3
	local pw, ph = 9 * cellule + 16 * s, (4 + rangs) * cellule + 38 * s
	local rw = if #liste == 0 and not creatif then 0 else RCOLS * cellule + 12 * s + 4 * s
	local px, py = math.floor((w - pw - rw) / 2), math.floor((h - ph) / 2)
	local x0, yt = px + 8 * s, py + 18 * s
	Ecran.biseau(calqueFenetre, px, py, pw, ph, s, Ecran.PANNEAU, Ecran.PANNEAU_CLAIR, Ecran.PANNEAU_SOMBRE)
	Ecran.texte(calqueFenetre, px + 8 * s, py + 6 * s, s, TITRES[fenetre] or "", Ecran.TITRE)

	-- Une case : son contenu, son survol, ses clics. `genre` et `n` disent laquelle a la partie.
	local function caseDe(genre: string, n: number, x: number, y: number, c: any, silhouette: number?)
		case(calqueFenetre, x + s, y + s, cellule - 2 * s, s, false)
		if typeof(c) == "table" then
			Ecran.objet(calqueFenetre, x + s, y + s, cellule - 2 * s, c)
		elseif silhouette then
			-- Case d'equipement vide : la silhouette de la piece attendue.
			Ecran.icone(calqueFenetre, x + s, y + s, cellule - 2 * s, silhouette, { 0, 0, 0, 0.28 })
		end
		local z = zone(calqueFenetre, x, y, cellule, cellule)
		local survol: Frame? = nil
		z.MouseButton1Click:Connect(function()
			Bruits.jouer("case", nil, 0.5)
			local maj = UserInputService:IsKeyDown(Enum.KeyCode.LeftShift)
				or UserInputService:IsKeyDown(Enum.KeyCode.RightShift)
			Geste:FireServer("clic", { genre, n, false, maj })
		end)
		z.MouseButton2Click:Connect(function()
			Bruits.jouer("case", nil, 0.5)
			Geste:FireServer("clic", { genre, n, true, false })
		end)
		z.MouseEnter:Connect(function()
			survol = Ecran.rect(calqueFenetre, x + s, y + s, cellule - 2 * s, cellule - 2 * s, { 1, 1, 1, 0.12 })
			if typeof(c) == "table" and typeof(tenu) ~= "table" then
				montrerBulle(bulleDe(c))
			end
		end)
		z.MouseLeave:Connect(function()
			if survol then
				survol:Destroy()
			end
			montrerBulle({})
		end)
	end

	if fenetre == 1 then
		for _, i in { 0, 1, 3, 4 } do
			caseDe("grille", i, x0 + (4.5 + i % 3) * cellule, yt + (1 + i // 3) * cellule, grille[i + 1])
		end
		caseDe("sortie", 0, x0 + 7.5 * cellule, yt + 1.5 * cellule, sortie)
		for i = 0, 3 do
			caseDe("armure", i, x0, yt + i * cellule, armure[i + 1], 388 + i)
		end
		Ecran.texte(calqueFenetre, x0 + 6.6 * cellule, yt + 1.5 * cellule + 5 * s, s, "=>", B)
		-- Le personnage en volume, avec sa tenue, entre l'armure et la grille (hud.rs, draw_doll).
		local moiCorps = Workspace:FindFirstChild("EpicubeCorps") and Workspace.EpicubeCorps:FindFirstChild("Moi")
		local perso = moi.Character
		local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
		if moiCorps and racine then
			local vue = Instance.new("ViewportFrame")
			vue.BackgroundTransparency = 1
			vue.Position = UDim2.fromOffset(x0 + cellule + 2 * s, yt + s)
			vue.Size = UDim2.fromOffset(3 * cellule - 2 * s, 4 * cellule - 2 * s)
			vue.Ambient = Color3.new(0.75, 0.75, 0.75)
			vue.LightColor = Color3.new(1, 1, 1)
			vue.LightDirection = Vector3.new(-0.3, -1, -0.6)
			vue.Parent = calqueFenetre
			local copie = moiCorps:Clone()
			for _, x in copie:GetDescendants() do
				if x:IsA("Highlight") then
					x:Destroy()
				elseif x:IsA("BasePart") or x:IsA("Decal") then
					-- En vue subjective, le corps est efface du monde ; pas de sa copie.
					(x :: any).LocalTransparencyModifier = 0
				end
			end
			copie.Parent = vue
			local centre = racine.Position - Vector3.new(0, 0.3 * T, 0)
			local cam = Instance.new("Camera")
			cam.FieldOfView = 30
			cam.CFrame = CFrame.lookAt(centre + racine.CFrame.LookVector * 4.4 * T + Vector3.new(0, 0.3 * T, 0), centre)
			cam.Parent = vue
			vue.CurrentCamera = cam
		end
	elseif fenetre == 2 then
		for i = 0, 8 do
			caseDe("grille", i, x0 + (1.5 + i % 3) * cellule, yt + (i // 3) * cellule, grille[i + 1])
		end
		caseDe("sortie", 0, x0 + 6.5 * cellule, yt + cellule, sortie)
		Ecran.texte(calqueFenetre, x0 + 5 * cellule, yt + cellule + 5 * s, s, "=>", B)
	elseif fenetre == 3 then
		caseDe("contenu", 0, x0 + 2.5 * cellule, yt, contenu[1])
		caseDe("contenu", 1, x0 + 2.5 * cellule, yt + 2 * cellule, contenu[2])
		caseDe("contenu", 2, x0 + 6 * cellule, yt + cellule, contenu[3])
		-- Flamme restante, puis avancement de la cuisson.
		local fx, fy = x0 + 2.5 * cellule + 4 * s, yt + cellule + 3 * s
		Ecran.rect(calqueFenetre, fx, fy, 10 * s, 12 * s, Ecran.PANNEAU_SOMBRE)
		local haut = 12 * s * math.clamp(flamme, 0, 1)
		local feu = Ecran.rect(calqueFenetre, fx, fy + 12 * s - haut, 10 * s, haut, { 1, 1, 1, 1 })
		local degrade = Instance.new("UIGradient")
		degrade.Rotation = 90
		degrade.Color = ColorSequence.new(Color3.new(1, 0.85, 0.2), Color3.new(0.95, 0.3, 0.05))
		degrade.Parent = feu
		local bx2, by2 = x0 + 4 * cellule, yt + cellule + 7 * s
		Ecran.rect(calqueFenetre, bx2, by2, 1.6 * cellule, 4 * s, Ecran.PANNEAU_SOMBRE)
		Ecran.rect(calqueFenetre, bx2, by2, 1.6 * cellule * math.clamp(cuisson, 0, 1), 4 * s, { 0.92, 0.92, 0.92, 1 })
	elseif fenetre == 4 or fenetre == 11 then
		-- Le coffre, et le tansu double (onze) : six rangees.
		for i = 0, if fenetre == 11 then 53 else 26 do
			caseDe("contenu", i, x0 + (i % 9) * cellule, yt + (i // 9) * cellule, contenu[i + 1])
		end
	elseif fenetre == 5 then
		-- Les offres du marchand (deux colonnes de cinq) : ce qu'il demande, une fleche, ce qu'il donne. Vert si l'on
		-- peut payer ; une croix rouge si l'offre est epuisee.
		local total = compter()
		for i, offre in marchand do
			local k = i - 1
			local x, y = x0 + (k // 5) * 4.5 * cellule, yt + (k % 5) * cellule
			local prix, donne, second, epuisee = offre[1], offre[2], offre[3], offre[4] == true
			local ok = not epuisee
				and typeof(prix) == "table"
				and (total[prix[1]] or 0) >= prix[2]
				and (typeof(second) ~= "table" or (total[second[1]] or 0) >= second[2])
			local function peindre(survol: boolean): Frame
				local f = Instance.new("Frame")
				f.BackgroundTransparency = 1
				f.Size = UDim2.fromScale(1, 1)
				f.Parent = calqueFenetre
				local fond = if ok
					then (if survol then { 0.30, 0.66, 0.38, 1 } else { 0.20, 0.44, 0.26, 1 })
					elseif survol then Ecran.CASE_VIVE
					else Ecran.CASE
				Ecran.biseau(
					f,
					x + s,
					y + s,
					4 * cellule - 2 * s,
					cellule - 2 * s,
					s,
					fond,
					Ecran.PANNEAU_SOMBRE,
					Ecran.PANNEAU_CLAIR
				)
				if typeof(prix) == "table" then
					Ecran.objet(f, x + 2 * s, y + s, cellule - 2 * s, prix)
				end
				if typeof(second) == "table" then
					Ecran.objet(f, x + 0.95 * cellule, y + s, cellule - 2 * s, second)
				end
				Ecran.texte(
					f,
					x + 1.95 * cellule,
					y + 5 * s,
					s,
					if epuisee then "X" else "=>",
					if epuisee then { 0.95, 0.2, 0.2, 1 } else B
				)
				if typeof(donne) == "table" then
					Ecran.objet(f, x + 2.9 * cellule, y + s, cellule - 2 * s, donne)
				end
				return f
			end
			local dessin = peindre(false)
			local z = zone(calqueFenetre, x, y, 4 * cellule, cellule)
			z.MouseEnter:Connect(function()
				dessin:Destroy()
				dessin = peindre(true)
				if typeof(donne) == "table" and typeof(prix) == "table" then
					montrerBulle({
						`{nomDe(donne[1])} x{donne[2]}`,
						`  contre {prix[2]} {nomDe(prix[1])} ({total[prix[1]] or 0})`,
					})
				end
			end)
			z.MouseLeave:Connect(function()
				dessin:Destroy()
				dessin = peindre(false)
				montrerBulle({})
			end)
			z.Activated:Connect(function()
				Bruits.jouer("pieces", nil, 0.7)
				Geste:FireServer("echange", k)
			end)
		end
	elseif fenetre == 6 then
		caseDe("grille", 0, x0 + 0.5 * cellule, yt + 0.3 * cellule, grille[1])
		caseDe("grille", 1, x0 + 0.5 * cellule, yt + 1.6 * cellule, grille[2], GUNJO)
		local ox, oy0, bw, bh = px + 8 * s + 2 * cellule, py + 18 * s, pw - 16 * s - 2 * cellule, cellule - 2 * s
		if #offres == 0 then
			local objet = grille[1]
			local note = if typeof(objet) == "table"
					and typeof(objet[4]) == "table"
					and #objet[4] > 0
				then "Déjà enchanté"
				else "Posez un objet"
			Ecran.texte(calqueFenetre, ox + 4 * s, oy0 + 6 * s, s, note, { 0.7, 0.72, 0.8, 1 })
		end
		local gunjo = if typeof(grille[2]) == "table" and grille[2][1] == GUNJO then grille[2][2] else 0
		for i, o in offres do
			local oy = oy0 + (i - 1) * (bh + 2 * s)
			local ok = payer(o[1]) and (mode == 1 or gunjo >= i)
			local function peindre(survol: boolean): Frame
				local f = Instance.new("Frame")
				f.BackgroundTransparency = 1
				f.Size = UDim2.fromScale(1, 1)
				f.Parent = calqueFenetre
				local fond = if ok
					then (if survol then { 0.42, 0.3, 0.66, 1 } else { 0.3, 0.22, 0.48, 1 })
					else { 0.16, 0.15, 0.2, 1 }
				Ecran.biseau(f, ox, oy, bw, bh, s, fond, Ecran.PANNEAU_CLAIR, Ecran.PANNEAU_SOMBRE)
				local noms = Objets.enchantements[o[2]]
				local encre = if ok then B else { 0.55, 0.56, 0.62, 1 }
				Ecran.texte(
					f,
					ox + 4 * s,
					oy + 4 * s,
					s,
					(if noms then noms[o[3]] or noms[1] else "?") .. " ...",
					encre
				)
				local prix = `niv. {o[1]}  -{i}`
				Ecran.texte(
					f,
					ox + bw - Ecran.largeur(prix, s) - 4 * s,
					oy + 4 * s,
					s,
					prix,
					if ok then { 0.6, 1, 0.5, 1 } else { 1, 0.5, 0.5, 1 }
				)
				return f
			end
			local dessin = peindre(false)
			local z = zone(calqueFenetre, ox, oy, bw, bh)
			z.MouseEnter:Connect(function()
				dessin:Destroy()
				dessin = peindre(ok)
			end)
			z.MouseLeave:Connect(function()
				dessin:Destroy()
				dessin = peindre(false)
			end)
			z.Activated:Connect(function()
				if ok then
					Geste:FireServer("enchante", i - 1)
				end
			end)
		end
		local biblio = `Bibliothèques : {etageres} / 15`
		Ecran.texte(
			calqueFenetre,
			px + pw - Ecran.largeur(biblio, s) - 8 * s,
			py + 6 * s,
			s,
			biblio,
			{ 0.7, 0.72, 0.8, 1 }
		)
	elseif fenetre == 7 then
		caseDe("grille", 0, x0 + cellule, yt + 0.2 * cellule, grille[1])
		caseDe("grille", 1, x0 + 3 * cellule, yt + 0.2 * cellule, grille[2])
		Ecran.texte(calqueFenetre, x0 + 2.2 * cellule, yt + 0.2 * cellule + 5 * s, s, "+", B)
		local fx, fy, bw, bh = px + 8 * s + 5 * cellule, py + 18 * s + 0.2 * cellule, 3.5 * cellule, cellule
		if typeof(forge) == "table" then
			local cout = forge[1]
			local ok = payer(cout)
			local function peindre(survol: boolean): Frame
				local f = Instance.new("Frame")
				f.BackgroundTransparency = 1
				f.Size = UDim2.fromScale(1, 1)
				f.Parent = calqueFenetre
				local fond = if ok
					then (if survol then { 0.30, 0.66, 0.38, 1 } else { 0.22, 0.5, 0.3, 1 })
					else { 0.16, 0.15, 0.2, 1 }
				Ecran.biseau(f, fx, fy, bw, bh, s, fond, Ecran.PANNEAU_CLAIR, Ecran.PANNEAU_SOMBRE)
				local texte = `Forger : niv. {cout}`
				Ecran.texte(
					f,
					fx + math.floor((bw - Ecran.largeur(texte, s)) / 2),
					fy + 5 * s,
					s,
					texte,
					if ok then B else { 1, 0.5, 0.5, 1 }
				)
				return f
			end
			local dessin = peindre(false)
			local z = zone(calqueFenetre, fx, fy, bw, bh)
			z.MouseEnter:Connect(function()
				dessin:Destroy()
				dessin = peindre(ok)
			end)
			z.MouseLeave:Connect(function()
				dessin:Destroy()
				dessin = peindre(false)
			end)
			z.Activated:Connect(function()
				if ok then
					Geste:FireServer("forge")
				end
			end)
			-- Ce que l'on obtiendra, sur deux colonnes, sous les cases.
			for k, e in forge[2] or {} do
				if k > 6 then
					break
				end
				local noms = Objets.enchantements[e[1]]
				local ligne = if noms then noms[e[2]] or noms[1] else "?"
				Ecran.texte(
					calqueFenetre,
					x0 + cellule + ((k - 1) // 3) * 4.2 * cellule,
					yt + 1.4 * cellule + ((k - 1) % 3) * 9 * s,
					s,
					ligne,
					{ 0.8, 0.66, 1, 1 }
				)
			end
		else
			Ecran.texte(calqueFenetre, fx, fy + 5 * s, s, "Deux objets pareils", { 0.7, 0.72, 0.8, 1 })
		end
	end

	-- Le sac et la barre rapide, sous la partie propre a la fenetre.
	local yi = yt + rangs * cellule + 8 * s
	for i = 9, 35 do
		local k = i - 9
		caseDe("sac", i, x0 + (k % 9) * cellule, yi + (k // 9) * cellule, sac[i + 1])
	end
	for i = 0, 8 do
		caseDe("sac", i, x0 + i * cellule, yi + 3 * cellule + 4 * s, sac[i + 1])
	end

	-- A droite : les recettes (verte si l'on a de quoi la faire), ou tous les objets en mode creatif.
	if rw == 0 then
		return
	end
	local rx = px + pw + 4 * s
	Ecran.biseau(calqueFenetre, rx, py, rw - 4 * s, ph, s, Ecran.PANNEAU, Ecran.PANNEAU_CLAIR, Ecran.PANNEAU_SOMBRE)
	Ecran.texte(
		calqueFenetre,
		rx + 6 * s,
		py + 6 * s,
		s,
		if creatif then "Tous les objets" else "Recettes",
		Ecran.TITRE
	)
	local defile = Instance.new("ScrollingFrame")
	defile.BackgroundTransparency = 1
	defile.BorderSizePixel = 0
	defile.ScrollBarThickness = s * 2
	defile.Position = UDim2.fromOffset(rx + 6 * s, py + 18 * s)
	defile.Size = UDim2.fromOffset(RCOLS * cellule + 2 * s, ph - 22 * s)
	defile.Parent = calqueFenetre
	if creatif then
		defile.CanvasSize = UDim2.fromOffset(0, math.ceil(#Objets.palette / RCOLS) * cellule)
		for k, id in Objets.palette do
			local x, y = ((k - 1) % RCOLS) * cellule, ((k - 1) // RCOLS) * cellule
			case(defile, x + s, y + s, cellule - 2 * s, s, false)
			Ecran.icone(defile, x + s, y + s, cellule - 2 * s, id)
			local z = zone(defile, x, y, cellule, cellule)
			z.MouseEnter:Connect(function()
				montrerBulle({ nomDe(id) })
			end)
			z.MouseLeave:Connect(function()
				montrerBulle({})
			end)
			z.Activated:Connect(function()
				-- Curseur vide : on prend une pile de l'objet. Curseur plein : on le jette.
				Bruits.jouer("case", nil, 0.5)
				Geste:FireServer("prend", if typeof(tenu) == "table" then 0 else id)
			end)
		end
		return
	end
	defile.CanvasSize = UDim2.fromOffset(0, math.ceil(#liste / RCOLS) * cellule)
	local total = compter()
	for k, index in liste do
		local r = Objets.recettes[index]
		local x, y = ((k - 1) % RCOLS) * cellule, ((k - 1) // RCOLS) * cellule
		local ok = true
		for _, besoin in r.faut do
			if possede(total, besoin[1]) < besoin[2] then
				ok = false
			end
		end
		local function peindre(survol: boolean)
			local fond = if ok
				then (if survol then { 0.30, 0.66, 0.38, 1 } else { 0.20, 0.44, 0.26, 1 })
				elseif survol then Ecran.CASE_VIVE
				else Ecran.CASE
			local f = Instance.new("Frame")
			f.BackgroundTransparency = 1
			f.Size = UDim2.fromScale(1, 1)
			f.Parent = defile
			Ecran.biseau(
				f,
				x + s,
				y + s,
				cellule - 2 * s,
				cellule - 2 * s,
				s,
				fond,
				Ecran.PANNEAU_SOMBRE,
				Ecran.PANNEAU_CLAIR
			)
			local a = if ok then 1 else 0.4
			Ecran.icone(f, x + s, y + s, cellule - 2 * s, r.sortie, { a, a, a, 1 })
			return f
		end
		local dessin = peindre(false)
		local z = zone(defile, x, y, cellule, cellule)
		z.MouseEnter:Connect(function()
			dessin:Destroy()
			dessin = peindre(true)
			local lignes = { nomDe(r.sortie) .. (if r.nombre > 1 then " x" .. r.nombre else "") }
			for _, besoin in r.faut do
				table.insert(lignes, `  {besoin[2]} {nomDuBesoin(besoin[1])} ({possede(total, besoin[1])})`)
			end
			if r.grand then
				table.insert(lignes, "  (établi)")
			end
			montrerBulle(lignes)
		end)
		z.MouseLeave:Connect(function()
			dessin:Destroy()
			dessin = peindre(false)
			montrerBulle({})
		end)
		z.Activated:Connect(function()
			Bruits.jouer("fabrique", nil, 0.5)
			Geste:FireServer("fabrique", index)
		end)
	end
end

-- Ce que tient le curseur, et l'info-bulle, suivent la souris.
local main: Frame? = nil
local function dessinerMain()
	if main then
		main:Destroy()
		main = nil
	end
	if typeof(tenu) == "table" and fenetre ~= 0 then
		local s = Ecran.echelle(taille())
		local f = Instance.new("Frame")
		f.BackgroundTransparency = 1
		f.Size = UDim2.fromOffset(16 * s, 16 * s)
		f.Parent = calqueCurseur
		Ecran.objet(f, 0, 0, 16 * s, tenu)
		main = f
	end
end
RunService.RenderStepped:Connect(function()
	local p = UserInputService:GetMouseLocation()
	local s = Ecran.echelle(taille())
	if main then
		main.Position = UDim2.fromOffset(p.X - 8 * s, p.Y - 8 * s)
	end
	if bulle then
		local t = taille()
		local l, h = bulle.AbsoluteSize.X, bulle.AbsoluteSize.Y
		bulle.Position = UDim2.fromOffset(math.min(p.X + 12 * s, t.X - l), math.clamp(p.Y - 4 * s, 0, t.Y - h))
	end
end)

local function afficher()
	-- Une fenetre ouverte libere la souris : on ne bouge plus (comme dans le jeu).
	moi:SetAttribute("EpicubeMenu", fenetre ~= 0)
	dessinerHud()
	dessinerFenetre()
	dessinerMain()
end

local function ouvrirFenetre(n: number)
	if (n == 0) ~= (fenetre == 0) then
		Bruits.jouer(if n == 0 then "ferme" else "ouvre", nil, 0.6)
	end
	fenetre = n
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

local ouvrirPhrases: () -> ()
UserInputService.InputBegan:Connect(function(entree, prise)
	if prise then
		return
	end
	-- Mort : Entree (ou A, ou Start a la manette) fait renaitre.
	if (moi:GetAttribute("EpicubeVie") or 20) <= 0 then
		if
			entree.KeyCode == Enum.KeyCode.Return
			or entree.KeyCode == Enum.KeyCode.KeypadEnter
			or entree.KeyCode == Enum.KeyCode.ButtonA
			or entree.KeyCode == Enum.KeyCode.ButtonStart
		then
			Geste:FireServer("renait")
		end
		return
	end
	local i = nil
	for k = 1, 9 do
		if Touches.est("case" .. k, entree.KeyCode) then
			i = k
		end
	end
	if i then
		choisir(i)
	elseif entree.KeyCode == Enum.KeyCode.ButtonR1 then
		choisir(choisie % 9 + 1)
	elseif entree.KeyCode == Enum.KeyCode.ButtonL1 then
		choisir((choisie - 2) % 9 + 1)
	elseif
		Touches.est("inventaire", entree.KeyCode)
		or entree.KeyCode == Enum.KeyCode.ButtonY
		or (entree.KeyCode == Enum.KeyCode.Escape and fenetre ~= 0)
	then
		basculerSac()
	elseif Touches.est("jeter", entree.KeyCode) then
		Geste:FireServer("jette")
	elseif Touches.est("chat", entree.KeyCode) and fenetre == 0 and moi:GetAttribute("EpicubeParle") == true then
		-- La touche du chat ouvre les phrases toutes faites.
		ouvrirPhrases()
	end
end)
-- La molette fait defiler la barre rapide, comme dans le jeu.
UserInputService.InputChanged:Connect(function(entree, prise)
	if
		not prise
		and fenetre == 0
		and entree.UserInputType == Enum.UserInputType.MouseWheel
		and UserInputService:IsKeyDown(Enum.KeyCode.LeftShift)
	then
		choisir((choisie - 1 - math.sign(entree.Position.Z)) % 9 + 1)
	end
end)

-- Les boutons a l'ecran (pour le doigt et la manette, comme les boutons tactiles du jeu) : Sac, Phrases,
-- Parties. Les phrases n'existent que si Roblox permet au joueur de discuter.
local calqueBoutons = calque("Boutons", 1)
local phrasesOuvertes = false
local dessinerBoutons: () -> ()
ouvrirPhrases = function()
	phrasesOuvertes = not phrasesOuvertes
	dessinerBoutons()
end
dessinerBoutons = function()
	vider(calqueBoutons)
	local t = taille()
	local s = Ecran.echelle(t)
	local w, h = t.X, t.Y
	local bh, bw = 20 * s, 56 * s
	Ecran.bouton(calqueBoutons, w - bw - 6 * s, h - bh - 6 * s, bw, bh, s, "Sac", basculerSac)
	if moi:GetAttribute("EpicubeParle") == true then
		Ecran.bouton(calqueBoutons, 6 * s, h - bh - 6 * s, bw, bh, s, "Phrases", function()
			phrasesOuvertes = not phrasesOuvertes
			dessinerBoutons()
		end)
		if phrasesOuvertes then
			local lh = 14 * s
			local lw = 90 * s
			local y0 = h - bh - 10 * s - #Reglages.Phrases * lh
			Ecran.biseau(
				calqueBoutons,
				6 * s,
				y0 - 2 * s,
				lw,
				#Reglages.Phrases * lh + 4 * s,
				s,
				Ecran.PANNEAU,
				Ecran.PANNEAU_CLAIR,
				Ecran.PANNEAU_SOMBRE
			)
			for i, phrase in Reglages.Phrases do
				local y = y0 + (i - 1) * lh
				local fond = Ecran.rect(calqueBoutons, 8 * s, y, lw - 4 * s, lh - s, Ecran.CASE)
				Ecran.texte(calqueBoutons, 12 * s, y + 3 * s, s, phrase, B)
				local z = zone(calqueBoutons, 8 * s, y, lw - 4 * s, lh - s)
				z.MouseEnter:Connect(function()
					fond.BackgroundColor3 = Color3.new(Ecran.CASE_VIVE[1], Ecran.CASE_VIVE[2], Ecran.CASE_VIVE[3])
				end)
				z.MouseLeave:Connect(function()
					fond.BackgroundColor3 = Color3.new(Ecran.CASE[1], Ecran.CASE[2], Ecran.CASE[3])
				end)
				z.Activated:Connect(function()
					phrasesOuvertes = false
					dessinerBoutons()
					Geste:FireServer("dit", i)
				end)
			end
		end
	end
end
moi:GetAttributeChangedSignal("EpicubeParle"):Connect(dessinerBoutons)

-- La vie suit celle du personnage ; tout se redessine a la taille de l'ecran.
-- La vie, l'air, les effets et le boss, tels que la partie les donne (voir le serveur, « h ») ; un coup recu
-- s'entend.
local vieAvant = 20
moi:GetAttributeChangedSignal("EpicubeVie"):Connect(function()
	local vie = (moi:GetAttribute("EpicubeVie") or 20) :: number
	if vie < vieAvant - 0.01 then
		Bruits.jouer("blessure", nil, 0.9)
	end
	vieAvant = vie
	dessinerHud()
end)
for _, nom in { "EpicubeAir", "EpicubeEffets", "EpicubeBoss", "EpicubeRaid", "EpicubeRaidTitre" } do
	moi:GetAttributeChangedSignal(nom):Connect(function()
		dessinerHud()
	end)
end
local function suivrePersonnage(_perso: Model)
	dessinerHud()
end
moi.CharacterAdded:Connect(suivrePersonnage)
if moi.Character then
	task.spawn(suivrePersonnage, moi.Character)
end
local function redessiner()
	afficher()
	dessinerBoutons()
end
if Workspace.CurrentCamera then
	Workspace.CurrentCamera:GetPropertyChangedSignal("ViewportSize"):Connect(redessiner)
end
UserInputService:GetPropertyChangedSignal("MouseBehavior"):Connect(dessinerHud)
-- La taille de l'interface, choisie dans les reglages.
moi:GetAttributeChangedSignal("EpicubeInterface"):Connect(redessiner)

-- ---------------------------------------------------------------- l'avis au milieu de l'ecran

-- L'ecran-titre, la liste des parties, la pause et les parametres sont dans Menus.client.

local function avis(texte: string?)
	avisTexte = texte
	dessinerHud()
end

-- Un menu s'ouvre (pause, parametres) : la fenetre ouverte se ferme, comme Echap dans le jeu.
moi:GetAttributeChangedSignal("EpicubeOptions"):Connect(function()
	if moi:GetAttribute("EpicubeOptions") == true and fenetre ~= 0 then
		ouvrirFenetre(0)
	end
end)
-- Un message du menu au milieu de l'ecran (« Ce monde n'autorise pas... »).
moi:GetAttributeChangedSignal("EpicubeInfo"):Connect(function()
	local texte = moi:GetAttribute("EpicubeInfo")
	if typeof(texte) == "string" and texte ~= "" then
		message = { texte, os.clock() + 3 }
		dessinerHud()
	end
end)

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any, c: any, d: any)
	if quoi == "menu" then
		if a == true then
			ouvrirFenetre(0)
		elseif a == false then
			if avisTexte then
				avis("Connexion à la partie...")
			end
		elseif a == "fin" then
			avis("Cette partie est terminée.")
		end
	elseif quoi == "sac" then
		avisTexte = nil
		-- Un objet de plus dans le sac, sans l'avoir pris a la souris : on l'a ramasse.
		local function total(piles: { any }): number
			local n = 0
			for _, x in piles do
				if typeof(x) == "table" then
					n += x[2]
				end
			end
			return n
		end
		if fenetre == 0 and typeof(a) == "table" and total(a) > total(sac) then
			Bruits.jouer("ramasse", nil, 0.6)
		end
		local avant = sac[choisie]
		sac = a
		tenu = b
		local apres = sac[choisie]
		if typeof(apres) == "table" and (typeof(avant) ~= "table" or avant[1] ~= apres[1]) then
			nomJusqua = os.clock() + 2.5
		end
		-- La robe de plumes, dans le sac ou portee, fait planer (Mouvement.client).
		local robe = false
		for _, x in sac do
			if typeof(x) == "table" and x[1] == 373 then
				robe = true
			end
		end
		if typeof(c) == "table" then
			for _, x in c.armure or {} do
				if typeof(x) == "table" and x[1] == 373 then
					robe = true
				end
			end
		end
		moi:SetAttribute("EpicubeObjet373", robe)
		if typeof(c) == "table" then
			armure = c.armure or armure
			grille = c.grille or grille
			sortie = c.sortie or 0
			forge = c.forge or 0
		end
		afficher()
	elseif quoi == "contenu" then
		contenu, flamme, cuisson = a, tonumber(b) or 0, tonumber(c) or 0
		dessinerFenetre()
	elseif quoi == "marchand" then
		marchand = a
		dessinerFenetre()
	elseif quoi == "offres" then
		offres, etageres = a, tonumber(b) or 0
		dessinerFenetre()
	elseif quoi == "xp" then
		niveau, progres = tonumber(a) or 0, tonumber(b) or 0
		dessinerHud()
	elseif quoi == "mode" then
		mode = tonumber(a) or 0
		extreme = b == true
		moi:SetAttribute("EpicubeMode", mode)
		-- Pour le menu pause : le mode extreme, la difficulte, et si le monde laisse changer de mode.
		moi:SetAttribute("EpicubeExtreme", extreme)
		moi:SetAttribute("EpicubeDifficulte", tonumber(c) or 2)
		moi:SetAttribute("EpicubeTriche", d == true)
		afficher()
	elseif quoi == "monde" then
		-- Un autre monde : le gong, et son nom au milieu de l'ecran (lib.rs).
		local dim = tonumber(a) or 0
		if dim ~= mondeAffiche then
			if mondeAffiche ~= -1 then
				Bruits.jouer("gong", nil, 0.9)
				local nom = ({ "la surface", "Yomi, le pays des morts", "Takamagahara, la plaine celeste" })[math.min(
					dim,
					2
				) + 1]
				message = { "Vous entrez dans " .. nom, os.clock() + 4 }
			end
			mondeAffiche = dim
		end
	elseif quoi == "bouclierBrise" then
		bouclierJusqua = os.clock() + (tonumber(a) or 0)
	elseif quoi == "faim" then
		faim = tonumber(a) or faim
		moi:SetAttribute("EpicubeFaim", faim)
		dessinerHud()
	elseif quoi == "fenetre" then
		ouvrirFenetre(a)
	elseif quoi == "bulle" then
		-- Une phrase toute faite au-dessus de celui qui la dit : le texte vient de l'experience, pas du reseau.
		local phrase = Reglages.Phrases[b]
		if phrase and typeof(a) == "Instance" and a:IsA("BasePart") then
			TextChatService:DisplayBubble(a, phrase)
		end
	elseif quoi == "son" then
		-- Un son de la partie : casse ou pose d'un bloc, son de la partie, coup recu par une creature ou un
		-- joueur, son d'un mod.
		if a == "bloc" then
			Bruits.bloc(c, d, b)
		elseif a == "partie" then
			Bruits.partie(c, d, b)
		elseif a == "creature" then
			Bruits.jouer("frappe", b, 0.9)
			Bruits.voix(c, b, 1)
		elseif a == "frappe" then
			Bruits.jouer("frappe", b, 0.9)
		elseif a == "nom" and typeof(c) == "string" then
			Bruits.jouer(c, b, math.clamp(tonumber(d) or 1, 0, 2))
		end
	elseif quoi == "ferme" then
		avis("La partie s'est fermée. Nouvel essai...")
		ouvrirFenetre(0)
	end
end)

redessiner()

-- Le serveur sait si ce joueur doit choisir sa partie : on le lui demande une fois pret.
Choix:FireServer("bonjour")

-- ---------------------------------------------------------------- les pas, les ambiances, la musique

-- Comme dans le jeu (lib.rs, sound_frame) : un pas par demi-balancement, sur la matiere foulee ; les
-- boucles d'ambiance selon le ciel au-dessus de la tete, l'heure et la hauteur.
local Sons = require(ReplicatedStorage.Epicube:WaitForChild("Sons"))
local foulee = 0
local dernierePlace: Vector3? = nil
local ecoute, pres = 0, { 0, 0, 0 }
local sondeBas = RaycastParams.new()
sondeBas.FilterType = Enum.RaycastFilterType.Include
sondeBas.FilterDescendantsInstances = { monde }
local sondeHaut = RaycastParams.new()
sondeHaut.FilterType = Enum.RaycastFilterType.Include
sondeHaut.FilterDescendantsInstances = { monde }
RunService.Heartbeat:Connect(function()
	local perso = moi.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	local humain = perso and perso:FindFirstChildOfClass("Humanoid")
	if not racine or not humain then
		return
	end
	local dim = moi:GetAttribute("EpicubeDim") or 0
	-- La musique du lieu : la mort, le boss, puis celle du monde (audio::Mood).
	if (moi:GetAttribute("EpicubeVie") or 20) <= 0 then
		Bruits.humeur("mort")
	elseif moi:GetAttribute("EpicubeOptions") ~= true then
		Bruits.humeur(
			if moi:GetAttribute("EpicubeBoss") ~= nil then "boss" else ({ "jour", "yomi", "ciel" })[dim + 1] or "jour"
		)
	end
	local ici = racine.Position
	if dernierePlace and moi:GetAttribute("EpicubeAuSol") == true and not racine.Anchored then
		local d = Vector3.new(ici.X - dernierePlace.X, 0, ici.Z - dernierePlace.Z).Magnitude / T
		if d < 2 then
			-- Le pas du jeu : 2,2 radians de balancement par bloc, un pas par demi-tour.
			local avant = math.floor(foulee / math.pi)
			foulee += d * 2.2
			if math.floor(foulee / math.pi) ~= avant then
				local sol = Workspace:Raycast(
					ici,
					Vector3.new(0, -(humain.HipHeight + racine.Size.Y / 2 + 0.6 * T), 0),
					sondeBas
				)
				local b = sol and sol.Instance:GetAttribute("b")
				local m = if typeof(b) == "number" then Sons.matieres[b] else nil
				if m then
					Bruits.jouer("pas_" .. m[1], nil, 0.45)
				end
			end
		end
	end
	dernierePlace = ici
	-- Le ciel au-dessus : en plein air, sous un toit, ou au fond d'une grotte.
	local tete = ici + Vector3.new(0, 1.6 * T, 0)
	local toit = Workspace:Raycast(tete, Vector3.new(0, 40 * T, 0), sondeHaut)
	local ouvert = if toit then 0 else 1
	local heure = (ReplicatedStorage:GetAttribute("EpicubeHeure") or 0.25) :: number
	local nuit = math.sin(heure * 2 * math.pi) < 0
	local origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
	local hauteur = if typeof(origine) == "Vector3" then ici.Y / T + origine.Y else 64
	-- Le vent se leve au-dessus de 170 blocs, comme dans le jeu.
	local haut = math.clamp((hauteur - 170) / 60, 0, 1)
	local surface = dim == 0 and not sousEau
	Bruits.ambiance("jour", if surface and ouvert > 0 and not nuit then 0.7 else 0)
	Bruits.ambiance("nuit", if surface and ouvert > 0 and nuit then 0.6 else 0)
	Bruits.ambiance("grotte", if surface and ouvert == 0 and hauteur < 60 then 0.7 else 0)
	Bruits.ambiance("vent", if dim == 2 then 0.7 elseif surface then haut * ouvert * 0.8 else 0)
	Bruits.ambiance("yomi", if dim == 1 then 0.8 else 0)
	Bruits.ambiance("sous_eau", if sousEau then 0.8 else 0)
	-- Feu, eau et lave les plus proches, ecoutes deux fois par seconde (lib.rs).
	ecoute -= 1 / 60
	if ecoute <= 0 then
		ecoute = 0.5
		local TB = Textures.blocs
		local loin = { math.huge, math.huge, math.huge }
		for _, piece in Workspace:GetPartBoundsInBox(CFrame.new(tete), Vector3.new(15, 9, 15) * T, dansLeMonde) do
			local b = piece:GetAttribute("b")
			local k = if b == TB.torche
					or b == TB.irori
					or b == TB.braise
					or b == TB.onibi
				then 1
				elseif (b == TB.four or b == TB.fumoir or b == TB.tatara) and bit32.btest(
					piece:GetAttribute("m") or 0,
					1
				) then 1
				elseif b == TB.eau then 2
				elseif b == TB.lave then 3
				else nil
			if k then
				-- Le point de la piece le plus proche de l'oeil (une piece peut couvrir plusieurs blocs).
				local p = piece.CFrame:PointToObjectSpace(tete)
				local h = piece.Size / 2
				local proche = piece.CFrame:PointToWorldSpace(
					Vector3.new(math.clamp(p.X, -h.X, h.X), math.clamp(p.Y, -h.Y, h.Y), math.clamp(p.Z, -h.Z, h.Z))
				)
				loin[k] = math.min(loin[k], (proche - tete).Magnitude / T)
			end
		end
		pres = {
			math.max(1 - loin[1] / 6, 0) * 0.8,
			math.max(1 - loin[2] / 8, 0) * 0.5,
			math.max(1 - loin[3] / 8, 0) * 0.8,
		}
	end
	Bruits.ambiance("feu", if sousEau then 0 else pres[1])
	Bruits.ambiance("eau", if sousEau then 0 else pres[2])
	Bruits.ambiance("lave", pres[3])
end)

-- ---------------------------------------------------------------- le minage

-- La duree pour casser un bloc (items::break_time_with) : sa durete, l'outil qui lui convient, la pioche
-- qu'il demande, l'efficacite de l'outil.
local EFFICACITE = 3
local function efficaciteDe(c: any): number
	if typeof(c) == "table" and typeof(c[4]) == "table" then
		for _, e in c[4] do
			if e[1] == EFFICACITE then
				return e[2]
			end
		end
	end
	return 0
end
local function tempsDeMinage(b: number, objet: number?, efficacite: number): number?
	local m = Objets.minage[b]
	if not m or m[1] < 0 then
		return nil
	end
	local durete, meilleur, pioche = m[1], m[2], m[3]
	local outil = if objet then Objets.outils[objet] else nil
	local juste = outil ~= nil and meilleur >= 0 and outil[1] == meilleur
	local bonus = if juste and efficacite > 0 then efficacite ^ 2 + 1 else 0
	local mult = 1
	if juste then
		mult = (outil :: any)[3]
	elseif (objet == Objets.ciseaux.id and Objets.ciseaux.blocs[b]) or (outil and outil[1] == 3 and Objets.lame[b]) then
		-- Les ciseaux coupent net feuillage et fourrure ; une lame tranche le bambou.
		mult = 15
	end
	mult += bonus
	local recolte = pioche < 0 or (outil ~= nil and outil[1] == 0 and outil[4] >= pioche)
	return if recolte then durete * 1.5 / mult else durete * 5
end

-- Tant que le bouton reste enfonce sur un bloc, le temps s'ajoute ; le bras frappe en rythme, le bloc
-- resonne, les fissures se creusent ; le bloc n'est demande a la partie qu'une fois le temps ecoule.
local minage: { pos: Vector3, prog: number }? = nil
local rythme, resonne, repos = 0, 0, 0
RunService.Heartbeat:Connect(function(dt)
	repos -= dt
	minageFrac = nil
	local bloc, _, creature, autre, b = nil, nil, nil, nil, nil
	if
		enfonce
		and fenetre == 0
		and moi:GetAttribute("EpicubeEcranMod") ~= true
		and moi:GetAttribute("EpicubeOptions") ~= true
		and (moi:GetAttribute("EpicubeVie") or 20) > 0
	then
		bloc, _, creature, autre, b = viser()
	end
	local temps: number? = nil
	if bloc and not creature and not autre and typeof(b) == "number" then
		if mode == 1 then
			-- Creatif : tout casse d'un coup. Aventure et spectateur : rien ne se casse.
			temps = 0
		elseif mode == 0 then
			local c = sac[choisie]
			temps = tempsDeMinage(b, if typeof(c) == "table" then c[1] else nil, efficaciteDe(c))
		end
	end
	if not bloc or not temps then
		minage = nil
		montrerFissure(nil, nil)
		return
	end
	local prog = if minage and minage.pos == bloc then minage.prog + dt else 0
	rythme -= dt
	if rythme <= 0 then
		rythme = 0.3
		moi:SetAttribute("EpicubeCoup", (moi:GetAttribute("EpicubeCoup") or 0) + 1)
	end
	resonne -= dt
	if resonne <= 0 then
		resonne = 0.26
		local m = Sons.matieres[b :: number]
		if m then
			Bruits.jouer("coup_" .. m[2], (bloc + Vector3.new(0.5, 0.5, 0.5)) * T, 0.7)
		end
	end
	if prog >= temps and repos <= 0 then
		Geste:FireServer("creuse", bloc)
		minage = nil
		repos = 0.22
		montrerFissure(nil, nil)
	else
		minage = { pos = bloc, prog = prog }
		if temps > 0 then
			minageFrac = math.min(prog / temps, 1)
		end
		montrerFissure(bloc, minageFrac)
	end
end)

-- ---------------------------------------------------------------- le clic droit, la frappe maintenue

local YUMI, YARI, KUNAI = Modeles.arc, 366, 370
local attente, vise, garde = 0, false, false
RunService.Heartbeat:Connect(function(dt)
	attente -= dt
	local appui = droitAppui
	droitAppui = false
	local libre = fenetre == 0
		and moi:GetAttribute("EpicubeEcranMod") ~= true
		and moi:GetAttribute("EpicubeOptions") ~= true
		and (moi:GetAttribute("EpicubeVie") or 20) > 0
	local c = sac[choisie]
	local enMain = if typeof(c) == "table" then c[1] else nil
	local aDistance = enMain == YUMI or enMain == YARI or enMain == KUNAI or enMain == Modeles.bouclier
	if brandi then
		brandi = false
		if enMain and Objets.lames[enMain] then
			Bruits.jouer("lame", nil, 0.5)
		end
	end
	if enMain == YUMI then
		if droitEnfonce and libre then
			tension += dt
		elseif tension > 0 then
			Geste:FireServer("tire", math.min(tension, 1))
			tension = 0
			moi:SetAttribute("EpicubeCoup", (moi:GetAttribute("EpicubeCoup") or 0) + 1)
		end
	else
		tension = 0
		if (enMain == YARI or enMain == KUNAI) and appui and libre and attente <= 0 then
			attente = 0.35
			moi:SetAttribute("EpicubeCoup", (moi:GetAttribute("EpicubeCoup") or 0) + 1)
			Geste:FireServer("tire", 1)
		end
	end
	-- Ce que la main a l'ecran doit montrer (Main.client).
	Partage.enMain = enMain or 0
	Partage.tension = tension
	Partage.depuisCoup = depuisCoup
	-- Viser a l'arc et lever le bouclier : la partie le sait, et son propre corps le montre.
	if (tension > 0) ~= vise then
		vise = tension > 0
		moi:SetAttribute("EpicubeVise", vise)
		Geste:FireServer("vise", vise)
	end
	local leve = enMain == Modeles.bouclier and droitEnfonce and libre and bouclierJusqua <= os.clock()
	if leve ~= garde then
		garde = leve
		moi:SetAttribute("EpicubeGarde", garde)
		Geste:FireServer("garde", garde)
	end
	if not libre then
		return
	end
	local bloc, devant, creature, autre = viser()
	-- La frappe maintenue : un nouveau coup des que l'arme est revenue en garde.
	if enfonce and not garde and (creature or autre) then
		local cadence = (enMain and Objets.cadence[enMain]) or 4
		if depuisCoup >= 1 / cadence then
			depuisCoup = 0
			moi:SetAttribute("EpicubeCoup", (moi:GetAttribute("EpicubeCoup") or 0) + 1)
			if creature then
				Geste:FireServer("frappe", creature, moi:GetAttribute("EpicubeCourt") == true)
			else
				Geste:FireServer("tape", autre)
			end
		end
	end
	if aDistance then
		return
	end
	if creature then
		if appui then
			Geste:FireServer("interagit", creature)
		end
		return
	end
	if (appui or droitEnfonce) and attente <= 0 then
		attente = 0.25
		moi:SetAttribute("EpicubeCoup", (moi:GetAttribute("EpicubeCoup") or 0) + 1)
		if bloc and devant then
			Geste:FireServer("pose", bloc, devant)
		else
			Geste:FireServer("utilise")
		end
	end
end)
