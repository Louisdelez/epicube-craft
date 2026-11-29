-- Epicube Craft dans Roblox : les corps, tels que le jeu les dessine. Chaque creature a son modele du jeu,
-- chaque joueur celui du joueur avec le skin par defaut, ses membres se balancent en marchant comme dans
-- le jeu (client/src/lib.rs, push_model). Les personnages Roblox prennent eux aussi l'apparence d'un
-- joueur du jeu : tout le monde a la meme allure, quelle que soit sa plateforme.
--
-- Le serveur ne place que des boites invisibles (pour viser et suivre) ; les corps sont construits et
-- animes ici, chez chaque joueur.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Modeles = require(Epicube:WaitForChild("Modeles"))
local Apparence = require(Epicube:WaitForChild("Apparence"))
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local Bruits = require(script.Parent:WaitForChild("Bruits"))
local T = Reglages.Bloc
local vivants = Workspace:WaitForChild("Vivants")

-- Faces dans l'ordre du jeu (+X, -X, +Y, -Y, +Z, -Z), et leur ombre (mesh::SHADE).
local FACES = {
	Enum.NormalId.Right,
	Enum.NormalId.Left,
	Enum.NormalId.Top,
	Enum.NormalId.Bottom,
	Enum.NormalId.Back,
	Enum.NormalId.Front,
}
local OMBRE = { 204 / 255, 204 / 255, 1, 128 / 255, 166 / 255, 166 / 255 }

local dossier = Instance.new("Folder")
dossier.Name = "EpicubeCorps"
dossier.Parent = Workspace

type Piece = { partie: BasePart, c: Vector3, pivot: Vector3, rot: CFrame, l: number }
type Corps = {
	pieces: { Piece },
	k: number,
	-- Pieds et orientation du corps, ou nil quand il n'existe plus.
	suivre: () -> CFrame?,
	-- Pas de marche, et ce qu'il gagne par bloc parcouru.
	pas: number,
	cadence: number,
	dernier: Vector3?,
	-- Le corps du joueur lui-meme : on le cache quand la camera est dans sa tete.
	moi: boolean,
	-- Une creature : son genre, et le temps avant qu'elle donne de la voix.
	genre: number?,
	voix: number,
}
local actifs: { [any]: Corps } = {}
local LOIN = CFrame.new(0, -10000, 0)

local function vec(t: { number }): Vector3
	return Vector3.new(t[1], t[2], t[3])
end

local function construire(def: { any }, k: number): { Piece }
	local pieces = {}
	for _, d in def do
		local partie = Instance.new("Part")
		partie.Anchored = true
		partie.CanCollide = false
		partie.CanQuery = false
		partie.CanTouch = false
		partie.CastShadow = false
		partie.Material = Enum.Material.SmoothPlastic
		partie.Size = (vec(d.h) * 2 * k * T):Max(Vector3.one * 0.02)
		partie.Transparency = 1
		for f = 1, 6 do
			local r = d.f[f]
			local image = Apparence.face(r[1], r[2], r[3], r[4], r[5], r[6])
			if image then
				local decal = Instance.new("Decal")
				decal.Face = FACES[f]
				decal.Color3 = Color3.new(OMBRE[f], OMBRE[f], OMBRE[f])
				decal.TextureContent = image
				decal.Parent = partie
			else
				-- Sans images, une boite grise : le corps garde sa forme.
				partie.Transparency = 0
				partie.Color = Color3.fromRGB(150, 140, 160)
			end
		end
		partie.Parent = dossier
		-- Meme ordre que Blockbench et le jeu : z, puis y, puis x.
		local r = d.r
		local rot = CFrame.Angles(0, 0, math.rad(r[3]))
			* CFrame.Angles(0, math.rad(r[2]), 0)
			* CFrame.Angles(math.rad(r[1]), 0, 0)
		table.insert(pieces, { partie = partie, c = vec(d.c), pivot = vec(d.p), rot = rot, l = d.l })
	end
	return pieces
end

local function ajouter(cle: any, def: { any }, cadence: number, suivre: () -> CFrame?, moi: boolean)
	if actifs[cle] or not def then
		return
	end
	actifs[cle] = {
		pieces = construire(def, 1),
		k = 1,
		suivre = suivre,
		pas = 0,
		cadence = cadence,
		dernier = nil,
		moi = moi,
		genre = nil,
		voix = 7 + 16 * math.random(),
	}
end

-- Le nom au-dessus de la tete, dessine comme dans le jeu, au-dessus de la piece `sur`.
local etiquettes: { [any]: BillboardGui } = {}
local function etiqueter(cle: any, sur: BasePart, hauteur: number, nom: string, plateforme: number)
	if etiquettes[cle] then
		etiquettes[cle]:Destroy()
	end
	local camera = Workspace.CurrentCamera
	local s = Ecran.echelle(if camera then camera.ViewportSize else Vector2.new(1280, 720))
	local panneau = Instance.new("BillboardGui")
	panneau.AlwaysOnTop = true
	panneau.MaxDistance = 40 * T
	panneau.LightInfluence = 0
	panneau.Adornee = sur
	panneau.StudsOffsetWorldSpace = Vector3.new(0, hauteur, 0)
	local dedans = Instance.new("Frame")
	dedans.BackgroundTransparency = 1
	dedans.Size = UDim2.fromScale(1, 1)
	dedans.Parent = panneau
	local taille = Ecran.etiquette(dedans, s, nom, plateforme)
	panneau.Size = UDim2.fromOffset(taille.X, taille.Y)
	panneau.Parent = dossier
	etiquettes[cle] = panneau
end

local function retirer(cle: any)
	local c = actifs[cle]
	if c then
		for _, p in c.pieces do
			p.partie:Destroy()
		end
		actifs[cle] = nil
	end
	if etiquettes[cle] then
		etiquettes[cle]:Destroy()
		etiquettes[cle] = nil
	end
end

-- Pieds et orientation : le modele regarde vers +z, la ou regarde la piece qu'il suit.
local function repere(pieds: Vector3, regard: Vector3): CFrame
	return CFrame.new(pieds) * CFrame.Angles(0, math.atan2(regard.X, regard.Z), 0)
end

-- Les boites que place le serveur : creatures et joueurs des autres plateformes.
local function surVivant(objet: Instance)
	if not objet:IsA("BasePart") then
		return
	end
	local genre = objet:GetAttribute("EpicubeGenre")
	local joueur = objet:GetAttribute("EpicubeJoueur")
	local def = if typeof(genre) == "number"
		then Modeles.creatures[genre]
		elseif joueur ~= nil then Modeles.joueur
		else nil
	if not def then
		return
	end
	local boite = objet :: BasePart
	ajouter(boite, def, if joueur ~= nil then 2.2 else 3.0, function()
		if not boite.Parent then
			return nil
		end
		return repere(boite.Position - Vector3.new(0, boite.Size.Y / 2, 0), boite.CFrame.LookVector)
	end, false)
	if actifs[boite] and typeof(genre) == "number" then
		actifs[boite].genre = genre
	end
	local nom = boite:GetAttribute("EpicubeNom")
	if typeof(nom) == "string" then
		etiqueter(boite, boite, boite.Size.Y / 2 + 0.5 * T, nom, tonumber(boite:GetAttribute("EpicubePlateforme")) or 0)
	end
	boite.AncestryChanged:Connect(function()
		if not boite:IsDescendantOf(Workspace) then
			retirer(boite)
		end
	end)
end
vivants.DescendantAdded:Connect(surVivant)
for _, objet in vivants:GetDescendants() do
	surVivant(objet)
end

-- Les personnages Roblox : leur avatar s'efface (chez ce joueur seulement), le joueur du jeu prend sa place.
local function cacher(objet: Instance)
	if objet:IsA("BasePart") or objet:IsA("Decal") then
		(objet :: any).Transparency = 1
	end
end
local function surPersonnage(joueur: Player, perso: Model)
	retirer(joueur)
	for _, objet in perso:GetDescendants() do
		cacher(objet)
	end
	perso.DescendantAdded:Connect(cacher)
	local racine = perso:WaitForChild("HumanoidRootPart", 10) :: BasePart?
	local humain = perso:FindFirstChildOfClass("Humanoid")
	if not racine or not humain then
		return
	end
	-- Le nom Roblox, avec le logo de Roblox, comme le jeu montre les joueurs ; pas le sien.
	humain.DisplayDistanceType = Enum.HumanoidDisplayDistanceType.None
	if joueur ~= Players.LocalPlayer then
		etiqueter(joueur, racine, 1.94 * T - humain.HipHeight - racine.Size.Y / 2 + 0.5 * T, joueur.DisplayName, 4)
	end
	ajouter(joueur, Modeles.joueur, 2.2, function()
		if not racine.Parent or perso ~= joueur.Character then
			return nil
		end
		return repere(
			racine.Position - Vector3.new(0, humain.HipHeight + racine.Size.Y / 2, 0),
			racine.CFrame.LookVector
		)
	end, joueur == Players.LocalPlayer)
end
local function surJoueur(joueur: Player)
	joueur.CharacterAdded:Connect(function(perso)
		surPersonnage(joueur, perso)
	end)
	if joueur.Character then
		task.spawn(surPersonnage, joueur, joueur.Character)
	end
end
Players.PlayerAdded:Connect(surJoueur)
for _, joueur in Players:GetPlayers() do
	surJoueur(joueur)
end
Players.PlayerRemoving:Connect(retirer)

-- A chaque image, chaque corps suit ce qu'il represente et balance ses membres.
RunService.RenderStepped:Connect(function()
	local camera = Workspace.CurrentCamera
	local parties, reperes = {}, {}
	for cle, c in actifs do
		local base = c.suivre()
		if not base then
			retirer(cle)
			continue
		end
		local pieds = base.Position
		if c.dernier then
			local d = Vector3.new(pieds.X - c.dernier.X, 0, pieds.Z - c.dernier.Z).Magnitude / T
			-- Un saut (teleportation) ne fait pas marcher.
			if d < 2 then
				c.pas += d * c.cadence
			end
		end
		c.dernier = pieds
		-- Une creature donne de la voix de temps en temps, quand on est assez pres (lib.rs).
		if c.genre then
			c.voix -= 1 / 60
			if c.voix <= 0 then
				c.voix = 7 + 16 * math.random()
				if camera and (camera.CFrame.Position - pieds).Magnitude < 20 * T then
					Bruits.voix(c.genre, pieds + Vector3.new(0, 0.5 * T, 0), 0)
				end
			end
		end
		local balance = math.sin(c.pas) * 0.6
		local cache = c.moi
			and camera
			and (camera.CFrame.Position - (pieds + Vector3.new(0, 1.6 * T, 0))).Magnitude < 1.2 * T
		for _, p in c.pieces do
			local q = p.rot
			if p.l ~= 0 then
				q = CFrame.Angles(balance * p.l, 0, 0) * q
			end
			local centre = p.pivot + q:VectorToWorldSpace(p.c - p.pivot)
			table.insert(parties, p.partie)
			-- La camera dans la tete du joueur : son propre corps s'ecarte, il ne cache pas la vue.
			table.insert(reperes, if cache then LOIN else base * CFrame.new(centre * c.k * T) * q)
		end
	end
	if #parties > 0 then
		Workspace:BulkMoveTo(parties, reperes, Enum.BulkMoveMode.FireCFrameChanged)
	end
end)
