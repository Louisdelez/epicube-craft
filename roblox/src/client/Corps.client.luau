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
local Ecran = require(script.Parent:WaitForChild("Ecran"))
local Bruits = require(script.Parent:WaitForChild("Bruits"))
local Pieces = require(script.Parent:WaitForChild("Pieces"))
local T = Reglages.Bloc
local vivants = Workspace:WaitForChild("Vivants")

local dossier = Instance.new("Folder")
dossier.Name = "EpicubeCorps"
dossier.Parent = Workspace

type Piece = { partie: BasePart, c: Vector3, pivot: Vector3, rot: CFrame, l: number }
-- L'objet tenu : ses pieces, a sa taille, et comment il se tient (lib.rs, push_person).
type Tenu = { pieces: { Piece }, id: number, taille: number }
type Corps = {
	pieces: { Piece },
	-- Le modele qui regroupe ses pieces (pour le trait d'encre), sa tenue, ses plaques d'armure, son objet.
	modele: Model,
	tenue: (() -> string?)?,
	porte: string,
	cache: boolean?,
	-- Dans un autre monde que ce joueur : il ne se voit pas.
	ailleurs: boolean?,
	armure: { Piece },
	objet: Tenu?,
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
	-- Ou lire ses gestes (attributs Epicube*) : la boite du serveur, ou le joueur Roblox.
	source: Instance?,
	joueur: boolean,
	-- Posture du joueur : accroupi (de 0 a 1), dernier coup de bras, rougeur d'un coup recu.
	accroupi: number,
	coups: number,
	depuisCoup: number,
	blessures: number,
	rouge: number,
	rougi: boolean,
	-- La teinte d'une creature de mode (blanc sinon).
	teinte: { number }?,
	vitesse: number,
	-- Le corps du dragon : ses anneaux, et les places qu'ils suivent.
	anneaux: { BasePart },
	trace: { Vector3 },
}
local actifs: { [any]: Corps } = {}
local colorer: (Corps) -> ()

local function vec(t: { number }): Vector3
	return Vector3.new(t[1], t[2], t[3])
end

local construire = Pieces.construire

-- Le trait d'encre du jeu (post.wgsl) autour des creatures et des joueurs : un contour sombre.
local ENCRE = Color3.new(0.07, 0.05, 0.13)

local function ajouter(
	cle: any,
	def: { any },
	cadence: number,
	suivre: () -> CFrame?,
	moi: boolean,
	tenue: (() -> string?)?
)
	if actifs[cle] or not def then
		return
	end
	local modele = Instance.new("Model")
	-- Le corps du joueur lui-meme : l'inventaire en montre une copie (Jeu.client).
	modele.Name = if moi then "Moi" else "Corps"
	modele.Parent = dossier
	local trait = Instance.new("Highlight")
	trait.FillTransparency = 1
	trait.OutlineColor = ENCRE
	trait.OutlineTransparency = 0.15
	trait.DepthMode = Enum.HighlightDepthMode.Occluded
	trait.Enabled = false
	trait.Parent = modele
	actifs[cle] = {
		source = nil,
		joueur = def == Modeles.joueur,
		accroupi = 0,
		coups = 0,
		depuisCoup = 10,
		blessures = 0,
		rouge = 0,
		rougi = false,
		vitesse = 0,
		anneaux = {},
		trace = {},
		modele = modele,
		tenue = tenue,
		porte = "",
		armure = {},
		objet = nil,
		pieces = construire(def, 1, modele),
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
		c.modele:Destroy()
		actifs[cle] = nil
	end
	if etiquettes[cle] then
		etiquettes[cle]:Destroy()
		etiquettes[cle] = nil
	end
end

-- La tenue a change : les plaques d'armure (lib.rs, gear_boxes) et l'objet en main (items3d).
local function habiller(c: Corps, tenue: string)
	c.porte = tenue
	for _, p in c.armure do
		p.partie:Destroy()
	end
	c.armure = {}
	if c.objet then
		for _, p in c.objet.pieces do
			p.partie:Destroy()
		end
		c.objet = nil
	end
	local n = {}
	for x in string.gmatch(tenue, "%d+") do
		table.insert(n, tonumber(x))
	end
	for i = 1, 4 do
		local piece = Modeles.armures[n[i] or 0]
		if piece then
			for _, b in piece.plaques do
				local partie = Instance.new("Part")
				partie.Anchored = true
				partie.CanCollide = false
				partie.CanQuery = false
				partie.CanTouch = false
				partie.CastShadow = false
				partie.Material = Enum.Material.SmoothPlastic
				partie.Color = Color3.fromRGB(b.k[1], b.k[2], b.k[3])
				partie.Size = (vec(b.h) * 2 * T):Max(Vector3.one * 0.02)
				partie.Parent = c.modele
				-- Une plaque de jambe se balance autour de la hanche, comme la jambe qu'elle couvre.
				local centre = vec(b.c)
				table.insert(c.armure, {
					partie = partie,
					c = centre,
					pivot = Vector3.new(centre.X, 0.76, 0),
					rot = CFrame.identity,
					l = b.l,
				})
			end
		end
	end
	local id = n[5] or 0
	local def = Modeles.objets[id]
	if id ~= 0 and def then
		local taille = if id == Modeles.bouclier
			then 0.7
			elseif id == Modeles.arc then 0.75
			elseif Modeles.poses[id] == 1 then 0.6
			else 0.26
		c.objet = { pieces = construire(def, taille, c.modele, "objets"), id = id, taille = taille }
	end
	-- La camera dans sa tete : les pieces neuves s'effacent comme le reste du corps (Main.client montre
	-- l'objet tenu en bas a droite de l'ecran).
	if c.cache then
		for _, x in c.modele:GetDescendants() do
			if x:IsA("BasePart") or x:IsA("Decal") then
				(x :: any).LocalTransparencyModifier = 1
			end
		end
	end
end

-- Pieds et orientation : le modele regarde vers +z, la ou regarde la piece qu'il suit.
local function repere(pieds: Vector3, regard: Vector3): CFrame
	return CFrame.new(pieds) * CFrame.Angles(0, math.atan2(regard.X, regard.Z), 0)
end

-- Les couleurs d'un corps : l'ombre de chaque face, la teinte d'une creature de mode ou du bois d'une barque, la
-- rougeur d'un coup.
local BLANC = { 1, 1, 1 }
colorer = function(c: Corps)
	local t = c.teinte or BLANC
	local r = if c.rougi then 110 / 255 else 1
	for _, x in c.modele:GetDescendants() do
		if x:IsA("Decal") then
			local o = x:GetAttribute("o") or x.Color3.R
			x:SetAttribute("o", o)
			-- Ce qu'un vehicule porte (la malle d'une barque) garde ses couleurs.
			local u = if x.Parent and x.Parent:GetAttribute("brut") == true then BLANC else t
			x.Color3 = Color3.new(o * u[1], o * r * u[2], o * r * u[3])
		end
	end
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
	-- La barque de bambou est un radeau (son etat dit son essence).
	local radeau = Modeles.barques and Modeles.barques.radeau
	if
		radeau
		and typeof(genre) == "number"
		and Modeles.barques.genres[genre]
		and tonumber(objet:GetAttribute("EpicubeEtat")) == radeau.essence
	then
		def = Modeles.creatures[radeau.modele] or def
	end
	if not def then
		return
	end
	local boite = objet :: BasePart
	ajouter(
		boite,
		def,
		if joueur ~= nil then 2.2 else 3.0,
		function()
			if not boite.Parent then
				return nil
			end
			return repere(boite.Position - Vector3.new(0, boite.Size.Y / 2, 0), boite.CFrame.LookVector)
		end,
		false,
		if joueur ~= nil
			then function()
				return boite:GetAttribute("EpicubeTenue") :: string?
			end
			else nil
	)
	local c = actifs[boite]
	if c then
		c.source = boite
		if typeof(genre) == "number" then
			c.genre = genre
			-- Un chariot ou une barque derives : le bloc qu'ils portent (coffre, entonnoir, poudre, four), aux
			-- tuiles des blocs du monde ; il suit le vehicule comme une plaque d'armure.
			local charge = Modeles.charges and Modeles.charges[genre]
			if charge then
				for _, b in charge.boites do
					local p = Pieces.bloc(charge.bloc, 0, b.c, b.h, c.modele)
					if p then
						p.partie:SetAttribute("brut", true)
						table.insert(c.armure, p)
					end
				end
			end
			-- Une barque : son modele est peint en bois clair, que l'on teinte du bois de son essence (son etat).
			local bois = Modeles.barques
			if bois and bois.genres[genre] then
				local function boiser()
					local teinte = bois.teintes[tonumber(boite:GetAttribute("EpicubeEtat")) or 0]
					if teinte then
						c.teinte = teinte
						colorer(c)
					end
				end
				boiser()
				boite:GetAttributeChangedSignal("EpicubeEtat"):Connect(boiser)
			end
			-- Un petit : le meme modele, a 0,55. Une creature d'un mode : a sa taille et a sa teinte.
			local k = if boite:GetAttribute("EpicubePetit") == true then 0.55 else 1
			local allure = boite:GetAttribute("EpicubeAllure")
			local note = allure and ReplicatedStorage:GetAttribute("EpicubeAllure" .. tostring(allure))
			if typeof(note) == "string" then
				local taille, r, g, b = string.match(note, "^([%d%.]+),(%d+),(%d+),(%d+)$")
				if taille then
					k *= tonumber(taille) :: number
					c.teinte =
						{ (tonumber(r) :: number) / 255, (tonumber(g) :: number) / 255, (tonumber(b) :: number) / 255 }
					colorer(c)
				end
			end
			if k ~= 1 then
				c.k = k
				for _, piece in c.pieces do
					piece.partie.Size *= k
				end
			end
			-- La lanterne hantee luit dans le noir ; le Braisier brille de lui-meme.
			if genre == 7 or genre == 9 then
				local lueur = Instance.new("PointLight")
				lueur.Color = if genre == 7 then Color3.new(1, 0.85, 0.62) else Color3.new(1, 0.6, 0.3)
				lueur.Range = 8 * T
				lueur.Brightness = if genre == 7 then 1.2 else 2
				lueur.Parent = c.pieces[1].partie
			end
		end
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
	ajouter(
		joueur,
		Modeles.joueur,
		2.2,
		function()
			if not racine.Parent or perso ~= joueur.Character then
				return nil
			end
			return repere(
				racine.Position - Vector3.new(0, humain.HipHeight + racine.Size.Y / 2, 0),
				racine.CFrame.LookVector
			)
		end,
		joueur == Players.LocalPlayer,
		function()
			return joueur:GetAttribute("EpicubeTenue") :: string?
		end
	)
	if actifs[joueur] then
		actifs[joueur].source = joueur
	end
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
RunService.RenderStepped:Connect(function(dt)
	local camera = Workspace.CurrentCamera
	local parties, reperes = {}, {}
	local maDim = Players.LocalPlayer:GetAttribute("EpicubeDim") or 0
	for cle, c in actifs do
		local base = c.suivre()
		if not base then
			retirer(cle)
			continue
		end
		-- Un etre d'un autre monde (la surface, Yomi, Takamagahara) : ce joueur ne le voit pas.
		local src0: any = c.source
		local ailleurs = src0 ~= nil and not c.moi and (src0:GetAttribute("EpicubeDim") or 0) ~= maDim
		if ailleurs ~= (c.ailleurs == true) then
			c.ailleurs = ailleurs
			c.modele.Parent = if ailleurs then nil else dossier
			if etiquettes[cle] then
				etiquettes[cle].Enabled = not ailleurs
			end
		end
		if ailleurs then
			continue
		end
		local pieds = base.Position
		if c.dernier then
			local d = Vector3.new(pieds.X - c.dernier.X, 0, pieds.Z - c.dernier.Z).Magnitude / T
			-- Un saut (teleportation) ne fait pas marcher.
			if d < 2 then
				c.pas += d * c.cadence
				-- L'allure, en blocs par seconde : les membres balancent d'autant (push_person).
				c.vitesse += ((if dt > 0 then d / dt else 0) - c.vitesse) * math.min(dt * 8, 1)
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
		if c.tenue then
			local tenue = c.tenue() or ""
			if tenue ~= c.porte then
				habiller(c, tenue)
			end
		end
		local src = c.source
		local function attribut(nom: string): any
			-- Son propre corps : accroupi tel que le calcule le mouvement (Mouvement.client).
			if c.moi and nom == "EpicubeAccroupi" then
				nom = "EpicubeAccroupiCorps"
			end
			return if src then src:GetAttribute(nom) else nil
		end
		-- Les coups recus : le corps rougit 0,3 s (lib.rs).
		local blessures = attribut("EpicubeBlesse") or 0
		if blessures ~= c.blessures then
			c.blessures = blessures
			c.rouge = 0.3
		end
		c.rouge = math.max(c.rouge - dt, 0)
		if (c.rouge > 0) ~= c.rougi then
			c.rougi = c.rouge > 0
			colorer(c)
		end
		-- La posture (lib.rs, push_person et Stance) : allure, accroupi, regard, garde, arc, coup de bras.
		local foulee = math.sin(c.pas) * 0.6
		local accroupi, tangage, garde, vise, frappe = 0, 0, false, false, 0
		if c.joueur then
			foulee *= math.clamp(c.vitesse / 4.3, 0, 1.35)
			c.accroupi += ((if attribut("EpicubeAccroupi") == true then 1 else 0) - c.accroupi) * math.min(dt * 10, 1)
			accroupi = c.accroupi
			tangage = attribut("EpicubeTangage") or 0
			garde = attribut("EpicubeGarde") == true
			vise = attribut("EpicubeVise") == true
			local coups = attribut("EpicubeCoup") or 0
			if coups ~= c.coups then
				c.coups = coups
				c.depuisCoup = 0
			end
			c.depuisCoup += dt
			-- Le coup de bras dure 0,3 s.
			if c.depuisCoup < 0.3 then
				frappe = math.sin(math.sqrt(c.depuisCoup / 0.3) * math.pi)
			end
		end
		local niveau = -(1.5 + math.clamp(tangage, -1.2, 1.2))
		local brasD: CFrame? = nil
		if vise then
			brasD = CFrame.Angles(niveau, 0, 0)
		elseif garde then
			brasD = CFrame.Angles(0, -0.5, 0) * CFrame.Angles(-1.15, 0, 0)
		elseif frappe > 0 then
			brasD = CFrame.Angles(0, 0, 0.2 * frappe) * CFrame.Angles(-(0.3 + 1.5 * frappe), 0, 0)
		end
		local brasG: CFrame? = if vise then CFrame.Angles(0, -0.45, 0) * CFrame.Angles(niveau, 0, 0) else nil
		local souffle = os.clock()
		-- Rotation d'un membre autour de son attache (Stance::limb).
		local function membre(l: number, pivot: Vector3): CFrame
			if pivot.Y > 1.2 then
				local force = if pivot.X < 0 then brasD else brasG
				if force then
					return force
				end
				local ecart = math.sign(pivot.X) * (0.05 + 0.03 * math.sin(souffle * 1.8))
				return CFrame.Angles(0, 0, ecart) * CFrame.Angles(foulee * l, 0, 0)
			end
			return CFrame.Angles(foulee * l, 0, 0)
		end
		-- Le haut du corps (Stance::upper) : la tete suit le regard, le buste se penche accroupi.
		local function haut(centre: Vector3, q: CFrame, tete: boolean): (Vector3, CFrame)
			if tete then
				local cou = Vector3.new(0, 1.5, 0)
				local regard = CFrame.Angles(-math.clamp(tangage, -1.1, 1.1) - 0.3 * accroupi, 0, 0)
				centre, q = cou + regard:VectorToWorldSpace(centre - cou), regard * q
			end
			if accroupi > 0.001 and centre.Y > 0.8 then
				local hanche = Vector3.new(0, 0.78, 0)
				local penche = CFrame.Angles(0.38 * accroupi, 0, 0)
				centre, q = hanche + penche:VectorToWorldSpace(centre - hanche), penche * q
			end
			return centre, q
		end
		local cache = c.moi
			and camera
			and (camera.CFrame.Position - (pieds + Vector3.new(0, 1.6 * T, 0))).Magnitude < 1.2 * T
		-- La camera dans la tete du joueur : son propre corps s'efface, il ne cache pas la vue.
		if cache ~= c.cache then
			c.cache = cache
			for _, x in c.modele:GetDescendants() do
				if x:IsA("BasePart") or x:IsA("Decal") then
					(x :: any).LocalTransparencyModifier = if cache then 1 else 0
				end
			end
		end
		local base2 = base * CFrame.new(0, -0.12 * accroupi * T, 0)
		for _, p in c.pieces do
			local q = p.rot
			local centre: Vector3
			if c.joueur then
				if p.l ~= 0 then
					q = membre(p.l, p.pivot) * q
				end
				centre, q = haut(p.pivot + q:VectorToWorldSpace(p.c - p.pivot), q, p.l == 0 and p.c.Y > 1.5)
			else
				if p.l ~= 0 then
					q = CFrame.Angles(foulee * p.l, 0, 0) * q
				end
				centre = p.pivot + q:VectorToWorldSpace(p.c - p.pivot)
			end
			table.insert(parties, p.partie)
			table.insert(reperes, base2 * CFrame.new(centre * c.k * T) * q)
		end
		for _, p in c.armure do
			local q = if p.l ~= 0 then CFrame.Angles(foulee * p.l, 0, 0) else CFrame.identity
			local centre = p.pivot + q:VectorToWorldSpace(p.c - p.pivot)
			centre, q = haut(centre, q, centre.Y > 1.5)
			table.insert(parties, p.partie)
			table.insert(reperes, base2 * CFrame.new(centre * T) * q)
		end
		local objet = c.objet
		if objet then
			-- La main droite, au bout du bras (Stance::hand), et la prise de l'objet (push_person).
			local epaule = Vector3.new(-0.36, 1.44, 0)
			local bras = membre(1, epaule)
			local main, q = haut(epaule + bras:VectorToWorldSpace(Vector3.new(0, -0.68, 0.03)), bras, false)
			local prise: CFrame, centre: Vector3
			if objet.id == Modeles.bouclier then
				prise = if garde then CFrame.identity else q * CFrame.Angles(0, math.pi / 2, 0)
				centre = main + (if garde then Vector3.new(0.12, 0.05, 0.14) else Vector3.new(-0.08, 0.1, 0))
			elseif objet.id == Modeles.arc then
				prise = if vise
					then CFrame.Angles(-math.clamp(tangage, -1.2, 1.2), 0, 0) * CFrame.Angles(0, math.pi / 2, 0)
					else q * CFrame.Angles(0, math.pi / 2, 0)
				centre = main + (if vise then Vector3.new(0, 0, 0.1) else Vector3.zero)
			elseif Modeles.poses[objet.id] == 1 then
				-- Un outil se tient par le manche, pointe en avant.
				prise = q * CFrame.Angles(1.25, 0, 0) * CFrame.Angles(0, math.pi / 2, 0)
				centre = main + prise:VectorToWorldSpace(Vector3.new(0, 0.6 * 0.42, 0))
			else
				prise = q
				centre = main + q:VectorToWorldSpace(Vector3.new(0, -0.06, 0.1))
			end
			local tenir = base2 * CFrame.new(centre * T) * prise
			for _, p in objet.pieces do
				local centrePiece = p.pivot + p.rot:VectorToWorldSpace(p.c - p.pivot)
				table.insert(parties, p.partie)
				table.insert(reperes, tenir * CFrame.new(centrePiece * objet.taille * T) * p.rot)
			end
		end
		-- Le dragon Ryujin : des anneaux de jade, un sur trois dore, qui suivent sa tete.
		if c.genre == 10 then
			if not c.trace[1] or (c.trace[1] - pieds).Magnitude > 1.7 * T then
				table.insert(c.trace, 1, pieds)
				if #c.trace > 14 then
					table.remove(c.trace)
				end
			end
			for i = 2, #c.trace do
				local anneau = c.anneaux[i]
				if not anneau then
					anneau = Instance.new("Part")
					anneau.Anchored = true
					anneau.CanCollide = false
					anneau.CanQuery = false
					anneau.Material = Enum.Material.SmoothPlastic
					anneau.Size = Vector3.one * (1.05 - (i - 1) * 0.06) * 2 * T
					anneau.Color = if (i - 1) % 3 == 0
						then Color3.fromRGB(244, 204, 92)
						elseif (i - 1) % 3 == 1 then Color3.fromRGB(64, 176, 126)
						else Color3.fromRGB(40, 128, 96)
					anneau.Parent = c.modele
					c.anneaux[i] = anneau
				end
				table.insert(parties, anneau)
				table.insert(reperes, CFrame.new(c.trace[i] + Vector3.new(0, T, 0)) * base.Rotation)
			end
		end
	end
	if #parties > 0 then
		Workspace:BulkMoveTo(parties, reperes, Enum.BulkMoveMode.FireCFrameChanged)
	end
end)

-- Roblox ne trace que 31 contours a la fois : ceux des corps les plus proches, les autres s'en passent (au
-- loin, le jeu efface aussi ses traits).
task.spawn(function()
	while true do
		local camera = Workspace.CurrentCamera
		if camera then
			local liste = {}
			for _, c in actifs do
				local p = c.pieces[1]
				if p and not c.ailleurs then
					table.insert(liste, { c, (p.partie.Position - camera.CFrame.Position).Magnitude })
				end
			end
			table.sort(liste, function(a, b)
				return a[2] < b[2]
			end)
			for i, e in liste do
				local trait = e[1].modele:FindFirstChildOfClass("Highlight")
				if trait then
					trait.Enabled = i <= 31
						and e[2] < 28 * T
						and not e[1].moi
						and Players.LocalPlayer:GetAttribute("EpicubeEncre") ~= false
				end
			end
		end
		task.wait(0.5)
	end
end)
