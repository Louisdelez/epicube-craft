-- Epicube Craft dans Roblox : le serveur de l'experience.
--
-- La partie n'est pas calculee ici. C'est une vraie partie d'Epicube Craft, hebergee par un joueur d'une
-- autre plateforme ; ce serveur n'en est qu'une fenetre. Quelques fois par seconde, il dit au pont
-- d'Epicube Craft ce que font ses joueurs, et recoit ce qui a change : le monde, les autres joueurs, les
-- creatures. Un serveur Roblox ne peut ouvrir aucune connexion directe, d'ou ce va-et-vient.
--
-- Ce que ce script s'interdit, pour proteger les joueurs :
--   * aucun texte ne passe entre Roblox et l'exterieur, dans aucun sens : seulement le numero de phrases
--     toutes faites, ecrites dans l'experience (Reglages.Phrases) ;
--   * aucun nom ne passe : les joueurs des autres plateformes s'appellent ici « Explorateur N », et les
--     joueurs de Roblox portent ailleurs un nom neutre fabrique par le pont ;
--   * aucun identifiant ni donnee de joueur Roblox ne sort : le pont ne connait qu'un jeton tire au hasard ;
--   * aucune voix ne passe : le vocal reste celui de Roblox, avec ses propres regles d'age ;
--   * un joueur a qui Roblox ne permet pas de discuter ne voit pas non plus les phrases toutes faites ;
--   * les parties se choisissent par leur mode et leur affluence : leur nom, ecrit par leur hote, ne
--     traverse pas.
--
-- Chaque partie a sa salle : un serveur Roblox reserve, qui ne montre qu'elle. Un serveur public est un
-- accueil, ou l'on choisit sa partie avant d'y partir. Dans Studio, ou l'on ne peut pas changer de
-- serveur, la partie choisie s'ouvre sur place.
local HttpService = game:GetService("HttpService")
local MemoryStoreService = game:GetService("MemoryStoreService")
local TeleportService = game:GetService("TeleportService")
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local TextChatService = game:GetService("TextChatService")
local TweenService = game:GetService("TweenService")
local Workspace = game:GetService("Workspace")

local Reglages = require(ReplicatedStorage.Epicube.Reglages)
local Base64 = require(ReplicatedStorage.Epicube.Base64)
local Apparence = require(ReplicatedStorage.Epicube.Apparence)
local Modeles = require(ReplicatedStorage.Epicube.Modeles)
local Textures = require(ReplicatedStorage.Epicube.Textures)
local T = Reglages.Bloc
local PAS = 1 / Reglages.Echanges

-- Liens avec les joueurs : leurs gestes montent, leur barre et les phrases recues descendent.
local liens = Instance.new("Folder")
liens.Name = "EpicubeLiens"
local Geste = Instance.new("RemoteEvent")
Geste.Name = "Geste"
Geste.Parent = liens
local Etat = Instance.new("RemoteEvent")
Etat.Name = "Etat"
Etat.Parent = liens
local Choix = Instance.new("RemoteEvent")
Choix.Name = "Choix"
Choix.Parent = liens
liens.Parent = ReplicatedStorage

local monde = Instance.new("Folder")
monde.Name = "Monde"
monde.Parent = Workspace
local vivants = Instance.new("Folder")
vivants.Name = "Vivants"
vivants.Parent = Workspace

-- ---------------------------------------------------------------- le pont

local base = if RunService:IsStudio() then Reglages.PontStudio else Reglages.Pont
local cle: any = nil
do
	local ok, secret = pcall(function()
		return HttpService:GetSecret(Reglages.Secret)
	end)
	if ok then
		cle = secret
	elseif RunService:IsStudio() then
		cle = Reglages.CleStudio
	else
		warn(
			"Epicube Craft : le secret « " .. Reglages.Secret .. " » n'est pas regle, le pont refusera l'experience."
		)
	end
end

-- Quelle sorte de serveur : dans Studio, on choisit sur place ; une salle reservee joue une seule partie ;
-- un serveur public est un accueil.
local STUDIO = RunService:IsStudio()
local SALLE = not STUDIO and game.PrivateServerId ~= "" and game.PrivateServerOwnerId == 0
-- La partie de ce serveur, par son identifiant dans l'annuaire : rien tant qu'elle n'est pas choisie.
local partie: string? = nil

local function demande(chemin: string, corps: any): (any, number)
	local ok, reponse = pcall(function()
		return HttpService:RequestAsync({
			Url = base .. chemin,
			Method = "POST",
			Headers = { ["Content-Type"] = "application/json", ["X-Epicube-Pont"] = cle },
			Body = HttpService:JSONEncode(corps),
		})
	end)
	if not ok then
		return nil, 0
	end
	if not reponse.Success then
		return nil, reponse.StatusCode
	end
	local lu, valeur = pcall(function()
		return HttpService:JSONDecode(reponse.Body)
	end)
	return if lu then valeur else nil, reponse.StatusCode
end

-- ---------------------------------------------------------------- le monde

local session: string? = nil
-- Le bloc d'Epicube Craft place a l'origine de Roblox : le monde est immense, Roblox n'aime pas les grands nombres.
local origine: Vector3? = nil
-- Par bloc : sa forme, sa couleur, son opacite.
local palette: { [number]: { forme: number, couleur: Color3, opacite: number } } = {}
local INCONNU = { forme = 1, couleur = Color3.fromRGB(150, 120, 170), opacite = 1 }
-- Tranches dessinees, par « cx,cz,sy », et leurs cles par morceau « cx,cz ».
local tranches: { [string]: Model } = {}
local parMorceau: { [string]: { [string]: boolean } } = {}
-- Tranches recues qui attendent d'etre dessinees : en dessiner trop d'un coup figerait le serveur.
local attente: { any } = {}

local modele = Instance.new("Part")
modele.Anchored = true
modele.Material = Enum.Material.SmoothPlastic
modele.TopSurface = Enum.SurfaceType.Smooth
modele.BottomSurface = Enum.SurfaceType.Smooth
modele.CastShadow = false

local function versRoblox(x: number, y: number, z: number): Vector3
	local o = origine :: Vector3
	return Vector3.new((x - o.X) * T, (y - o.Y) * T, (z - o.Z) * T)
end

local function effacer(cleTranche: string)
	local ancien = tranches[cleTranche]
	if ancien then
		ancien:Destroy()
		tranches[cleTranche] = nil
	end
end

-- Les faces d'une piece, dans l'ordre du jeu : +X, -X, +Y, -Y, +Z, -Z, et leur ombre (mesh::SHADE) : le jeu
-- assombrit les cotes et le dessous, la lumiere de Roblox venant de partout.
local FACES = {
	Enum.NormalId.Right,
	Enum.NormalId.Left,
	Enum.NormalId.Top,
	Enum.NormalId.Bottom,
	Enum.NormalId.Back,
	Enum.NormalId.Front,
}
local OMBRE = { 204 / 255, 204 / 255, 1, 128 / 255, 166 / 255, 166 / 255 }
local B = Textures.blocs
local S = Textures.speciaux
-- Accroches (signal::ATTACH) : sol, quatre murs, plafond.
local ACCROCHES = { { 0, -1, 0 }, { 1, 0, 0 }, { -1, 0, 0 }, { 0, 0, 1 }, { 0, 0, -1 }, { 0, 1, 0 } }
local function accroche(m: number): { number }
	return ACCROCHES[math.min(bit32.band(bit32.rshift(m, 1), 7), 5) + 1]
end
-- Tour du dessus des relais (mesh::TURN).
local TOUR = { 0, 2, 1, 3 }

-- Une texture par face, repetee a chaque bloc. Chaque joueur y met l'image de la tuile (voir Apparence) :
-- le serveur ne fait que dire laquelle. `decalage` : ou commence la tuile sur chaque face, pour qu'une boite
-- plus petite qu'un bloc montre la partie de la tuile qu'elle recouvre, comme le jeu (mesh::cuboid).
local function revetir(
	piece: BasePart,
	tuiles: { number },
	pas: number,
	lesquelles: { number }?,
	transparence: number?,
	decalage: { { number } }?,
	quartsDessus: number?
)
	for _, i in lesquelles or { 1, 2, 3, 4, 5, 6 } do
		local texture = Instance.new("Texture")
		texture.Face = FACES[i]
		texture.StudsPerTileU = pas
		texture.StudsPerTileV = pas
		texture.Transparency = transparence or 0
		texture.Color3 = Color3.new(OMBRE[i], OMBRE[i], OMBRE[i])
		if decalage then
			texture.OffsetStudsU = (decalage[i][1] % 1) * pas
			texture.OffsetStudsV = (decalage[i][2] % 1) * pas
		end
		texture:SetAttribute("t", tuiles[i])
		if i == 3 and quartsDessus and quartsDessus % 4 ~= 0 then
			texture:SetAttribute("r", quartsDessus)
		end
		texture.Parent = piece
	end
end

-- Les numeros des faces dont le bit est mis.
local function faceListe(masque: number): { number }
	local liste = {}
	for i = 1, 6 do
		if bit32.btest(masque, bit32.lshift(1, i - 1)) then
			table.insert(liste, i)
		end
	end
	return liste
end

-- Un pave dans un bloc (mesh::cuboid) : de `mn` a `mx` (fractions du bloc), le coin du bloc en `coin`.
local function pave(
	groupe: Model,
	coin: Vector3,
	mn: { number },
	mx: { number },
	tuiles: { number },
	bloc: number,
	quarts: number?,
	solide: boolean?,
	transparence: number?
): BasePart
	local piece = modele:Clone()
	piece.Size = (Vector3.new(mx[1] - mn[1], mx[2] - mn[2], mx[3] - mn[3]) * T):Max(Vector3.one * 0.05)
	piece.Position = coin + Vector3.new(mn[1] + mx[1], mn[2] + mx[2], mn[3] + mx[3]) * T / 2
	piece.Transparency = 1
	piece.CanCollide = solide == true
	piece:SetAttribute("b", bloc)
	-- Ou commence chaque face dans sa tuile (u, v au coin haut-gauche de la face vue de dehors).
	local decalage = {
		{ 1 - mx[3], 1 - mx[2] },
		{ mn[3], 1 - mx[2] },
		{ mn[1], mn[3] },
		{ mn[1], 1 - mx[3] },
		{ mn[1], 1 - mx[2] },
		{ 1 - mx[1], 1 - mx[2] },
	}
	revetir(piece, tuiles, T, nil, transparence, decalage, quarts)
	piece.Parent = groupe
	return piece
end

-- Un plan horizontal a la hauteur `h` du bloc, sa tuile tournee de `quarts` (rails, cordes, fils).
local function aPlat(
	groupe: Model,
	coin: Vector3,
	h: number,
	tuile: number,
	quarts: number,
	bloc: number,
	teinte: Color3?
): BasePart
	local piece = modele:Clone()
	piece.Size = Vector3.new(T, 0.05, T)
	piece.Position = coin + Vector3.new(0.5 * T, h * T, 0.5 * T)
	piece.Transparency = 1
	piece.CanCollide = false
	piece:SetAttribute("b", bloc)
	local image = Instance.new("Decal")
	image.Face = Enum.NormalId.Top
	image:SetAttribute("t", tuile)
	if quarts % 4 ~= 0 then
		image:SetAttribute("r", quarts % 4)
	end
	if teinte then
		image:SetAttribute("teinte", teinte)
	end
	image.Parent = piece
	piece.Parent = groupe
	return piece
end

-- Une plante, une torche, un levier : deux plans en croix, de (0,15 ; 0,15) a (0,85 ; 0,85), que l'on
-- traverse. Levier et lanterne s'accrochent aussi aux murs et au plafond.
local function croix(groupe: Model, coin: Vector3, tuile: number, couleur: Color3, bloc: number, m: number)
	local a = if bloc == B.levier or bloc == B.lanterne then accroche(m) else { 0, -1, 0 }
	local ox, oz = a[1] * 0.3, a[3] * 0.3
	local leve = if a[2] == 0 then 0.2 else 0
	local renverse = a[2] > 0
	local centre = coin + Vector3.new(0.5 + ox, 0.5 + leve, 0.5 + oz) * T
	for k, angle in { math.pi / 4, -math.pi / 4 } do
		local plan = modele:Clone()
		plan.Size = Vector3.new(0.05, T, T * 0.7 * math.sqrt(2))
		plan.CFrame = CFrame.new(centre)
			* CFrame.Angles(0, angle, 0)
			* (if renverse then CFrame.Angles(math.pi, 0, 0) else CFrame.identity)
		plan.Transparency = 1
		plan.Color = couleur
		plan.CanCollide = false
		-- Un seul des deux plans se vise : on ne casse la plante qu'une fois.
		plan.CanQuery = k == 1
		plan:SetAttribute("b", bloc)
		for _, face in { Enum.NormalId.Right, Enum.NormalId.Left } do
			local image = Instance.new("Decal")
			image.Face = face
			image:SetAttribute("t", tuile)
			image.Parent = plan
		end
		plan.Parent = groupe
	end
end

-- La lumiere d'un bloc qui eclaire (blocks::emit) : chaude, et qui s'eteint a autant de blocs que son niveau.
local function eclairer(piece: BasePart, bloc: number, m: number)
	local l = Textures.lumieres[bloc]
	local niveau = if typeof(l) == "table" then l[m] else l
	if not niveau or niveau <= 0 then
		return
	end
	local lumiere = Instance.new("PointLight")
	lumiere.Color = Color3.new(1, 0.85, 0.62)
	lumiere.Range = math.min(niveau * T, 60)
	lumiere.Brightness = 0.6 + niveau / 15
	lumiere.Shadows = false
	lumiere.Parent = piece
end

-- Les formes a part (client/src/mesh.rs) : un bloc seul, dont le coin est en `coin`.
local function particulier(groupe: Model, coin: Vector3, bloc: number, m: number, voisins: number, info: any): boolean
	local tuiles = Apparence.faces(bloc, m)
	if not tuiles then
		return false
	end
	if bloc == B.teteDePoussoir then
		-- Tete de poussoir : un plateau au bout d'une tige.
		local face = bit32.band(m, 7)
		local axe, loin = face // 2 + 1, face % 2 == 0
		local mn, mx = { 0, 0, 0 }, { 1, 1, 1 }
		mn[axe], mx[axe] = if loin then 0.75 else 0, if loin then 1 else 0.25
		local t = table.create(6, S.poussoirFace)
		t[face + 1] = tuiles[face + 1]
		pave(groupe, coin, mn, mx, t, bloc, nil, true)
		local mn2, mx2 = { 0.375, 0.375, 0.375 }, { 0.625, 0.625, 0.625 }
		mn2[axe], mx2[axe] = if loin then 0 else 0.25, if loin then 0.75 else 1
		pave(groupe, coin, mn2, mx2, table.create(6, S.poussoirTige), bloc, nil, true)
	elseif bloc == B.torii then
		-- Voile d'un torii allume : une lame translucide au milieu du cadre.
		if bit32.band(m, 2) ~= 0 then
			local mn, mx = { 0, 0, 0.49 }, { 1, 1, 0.51 }
			if bit32.band(m, 1) == 1 then
				mn, mx = { 0.49, 0, 0 }, { 0.51, 1, 1 }
			end
			local p = pave(groupe, coin, mn, mx, table.create(6, S.voile), bloc, nil, false, 0.22)
			eclairer(p, bloc, m)
		else
			pave(groupe, coin, { 0, 0, 0 }, { 1, 1, 1 }, tuiles, bloc, nil, true)
		end
	elseif bloc == B.lit or bloc == B.cadran then
		local h = if bloc == B.lit then 0.5625 else 0.375
		pave(groupe, coin, { 0, 0, 0 }, { 1, h, 1 }, tuiles, bloc, nil, true)
	elseif bloc == B.porte then
		-- Une porte ouverte se voit a travers et se traverse.
		local ouverte = bit32.band(m, 1) == 1
		pave(
			groupe,
			coin,
			{ 0, 0, 0 },
			{ 1, 1, 1 },
			tuiles,
			bloc,
			nil,
			not ouverte,
			if ouverte then 1 - 90 / 255 else 0
		)
	elseif bloc == B.relais or bloc == B.balance then
		local t = table.create(6, S.dalle)
		t[3] = tuiles[3]
		local k = bit32.band(m, 3)
		pave(groupe, coin, { 0, 0, 0 }, { 1, 0.125, 1 }, t, bloc, TOUR[k + 1], true)
		if bloc == B.relais and bit32.band(m, 32) ~= 0 then
			-- Verrou : une barre en travers.
			local mn, mx = { 0.44, 0.125, 0.12 }, { 0.56, 0.2, 0.88 }
			if k >= 2 then
				mn, mx = { 0.12, 0.125, 0.44 }, { 0.88, 0.2, 0.56 }
			end
			pave(groupe, coin, mn, mx, table.create(6, S.verrou), bloc)
		end
	elseif bloc == B.plaque then
		local h = if bit32.band(m, 1) == 1 then 0.03 else 0.0625
		pave(groupe, coin, { 0.0625, 0, 0.0625 }, { 0.9375, h, 0.9375 }, table.create(6, S.plaque), bloc)
	elseif bloc == B.bouton or bloc == B.crochet then
		-- Sceau hanko : petit pave colle a son support, enfonce quand il est presse.
		local a = accroche(m)
		local axe = if a[1] ~= 0 then 1 elseif a[2] ~= 0 then 2 else 3
		local profond = if bit32.band(m, 1) == 1 then 0.0625 else 0.125
		local mn, mx = { 0.3125, 0.375, 0.3125 }, { 0.6875, 0.625, 0.6875 }
		if axe == 2 then
			mn[3], mx[3] = 0.375, 0.625
		end
		if a[axe] > 0 then
			mn[axe], mx[axe] = 1 - profond, 1
		else
			mn[axe], mx[axe] = 0, profond
		end
		pave(groupe, coin, mn, mx, table.create(6, if bloc == B.crochet then S.crochet else S.bouton), bloc)
	elseif info.forme == 2 then
		croix(groupe, coin, tuiles[1], info.couleur, bloc, m)
	elseif bloc == B.fil then
		-- Fil de reiseki : un point central, un bras vers chaque cote relie, un trait qui grimpe.
		local charge = bit32.band(m, 15) / 15
		local teinte = Color3.fromRGB(70 + 185 * charge, 40 + 120 * charge, 110 + 145 * charge)
		aPlat(groupe, coin, 0.034, S.filPoint, 0, bloc, teinte)
		local cotes = { Enum.NormalId.Left, Enum.NormalId.Right, Enum.NormalId.Front, Enum.NormalId.Back }
		local dirs = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }
		for k = 0, 3 do
			if bit32.btest(voisins, bit32.lshift(1, k)) then
				aPlat(groupe, coin, 0.03, S.filBras, TOUR[k + 1], bloc, teinte)
			end
			if bit32.btest(voisins, bit32.lshift(1, k + 4)) then
				local d = dirs[k + 1]
				local plan = modele:Clone()
				plan.Size = if d[1] ~= 0 then Vector3.new(0.05, T, T) else Vector3.new(T, T, 0.05)
				plan.Position = coin + Vector3.new(0.5 + d[1] * 0.47, 0.5, 0.5 + d[2] * 0.47) * T
				plan.Transparency = 1
				plan.CanCollide = false
				local image = Instance.new("Decal")
				image.Face = cotes[k + 1]
				image:SetAttribute("t", S.filMonte)
				image:SetAttribute("teinte", teinte)
				image.Parent = plan
				plan.Parent = groupe
			end
		end
	elseif bloc == B.corde then
		-- Corde tendue a mi-hauteur, dans l'axe de ses voisines ; rougie quand elle est tendue.
		local teinte = if bit32.band(m, 1) == 1 then Color3.fromRGB(255, 210, 210) else nil
		aPlat(groupe, coin, 0.45, S.corde, if voisins == 1 then 0 else 1, bloc, teinte)
	elseif info.forme == 3 then
		-- Rails : droits dans un axe, ou l'un des quatre virages.
		local forme = bit32.band(m, 7)
		local quarts = if forme >= 2 then ({ 0, 3, 1, 2 })[math.min(forme - 2, 3) + 1] else forme
		local t = if bloc == B.rail or forme < 2
			then tuiles[3]
			else (Apparence.faces(bloc, bit32.band(m, 8)) or tuiles)[3]
		aPlat(groupe, coin, 0.04, t, quarts, bloc)
	else
		return false
	end
	return true
end

local function dessiner(cx: number, cz: number, sy: number, texte: string)
	local cleTranche = `{cx},{cz},{sy}`
	effacer(cleTranche)
	if texte == "" or not origine then
		return
	end
	local donnees = Base64.decoder(texte)
	local groupe = Instance.new("Model")
	groupe.Name = cleTranche
	local bx, by, bz = cx * 16, sy * 16, cz * 16
	-- Dix octets par boite : position, taille, bloc, faces qui se voient (un bit par face), meta, voisinage.
	for i = 0, buffer.len(donnees) - 10, 10 do
		local x, y, z = buffer.readu8(donnees, i), buffer.readu8(donnees, i + 1), buffer.readu8(donnees, i + 2)
		local sx, sh, sz = buffer.readu8(donnees, i + 3), buffer.readu8(donnees, i + 4), buffer.readu8(donnees, i + 5)
		local bloc = buffer.readu8(donnees, i + 6)
		local visibles = buffer.readu8(donnees, i + 7)
		local m = buffer.readu8(donnees, i + 8)
		local voisins = buffer.readu8(donnees, i + 9)
		local info = palette[bloc] or INCONNU
		local coin = versRoblox(bx + x, by + y, bz + z)
		if particulier(groupe, coin, bloc, m, voisins, info) then
			continue
		end
		local tuiles = Apparence.faces(bloc, m)
		local piece = modele:Clone()
		-- Le bloc, pour le bruit des pas de chaque joueur.
		piece:SetAttribute("b", bloc)
		piece.Color = info.couleur
		if info.forme == 4 then
			-- Un liquide : on le traverse. Sa surface est a 0,875 du bloc quand il dort, plus bas quand il
			-- s'ecoule ; pleine quand le meme liquide le recouvre (sa face du dessus ne se voit pas).
			local haut = if bit32.btest(visibles, 4)
				then (if m == 0 or m >= 8 then 0.875 else 0.875 * (8 - m) / 8)
				else 1
			piece.Size = Vector3.new(sx, sh - 1 + haut, sz) * T
			piece.Position = coin + Vector3.new(sx, sh - 1 + haut, sz) * T / 2
			piece.Transparency = if tuiles then 1 else 0.45
			piece.CanCollide = false
			if tuiles then
				revetir(piece, tuiles, T, faceListe(visibles), if bloc == B.eau then 0.25 else 0)
			else
				piece.Material = Enum.Material.Glass
			end
		else
			-- Un cube plein, ou plusieurs fusionnes. Un bloc a trous (feuillage, verre) se voit a travers ses
			-- textures : la piece elle-meme s'efface.
			piece.Size = Vector3.new(sx, sh, sz) * T
			piece.Position = coin + Vector3.new(sx, sh, sz) * T / 2
			if info.opacite < 0.9 then
				piece.Transparency = if tuiles then 1 else 0.35
			end
			if tuiles then
				revetir(piece, tuiles, T, faceListe(visibles))
			end
		end
		eclairer(piece, bloc, m)
		piece.Parent = groupe
	end
	groupe.Parent = monde
	tranches[cleTranche] = groupe
	local morceau = `{cx},{cz}`
	parMorceau[morceau] = parMorceau[morceau] or {}
	parMorceau[morceau][cleTranche] = true
end

-- A chaque image, on dessine des tranches pendant quelques millisecondes, pas plus.
RunService.Heartbeat:Connect(function()
	-- Rien ne se place tant que le premier joueur n'a pas fixe l'origine du monde.
	if not origine then
		return
	end
	local debut = os.clock()
	while #attente > 0 and os.clock() - debut < 0.006 do
		local e = table.remove(attente, 1)
		dessiner(e[2], e[3], e[4], e[5])
	end
end)

-- ---------------------------------------------------------------- les autres : joueurs et creatures

local autres: { [number]: Model } = {}
local creatures: { [number]: Model } = {}

local function corps(taille: Vector3, couleur: Color3, nom: string): (Model, Part)
	local groupe = Instance.new("Model")
	groupe.Name = nom
	local piece = Instance.new("Part")
	piece.Name = "Corps"
	piece.Anchored = true
	piece.CanCollide = false
	piece.Size = taille
	piece.Color = couleur
	piece.Material = Enum.Material.SmoothPlastic
	piece.Parent = groupe
	groupe.PrimaryPart = piece
	groupe.Parent = vivants
	return groupe, piece
end

local function placer(groupe: Model, x: number, y: number, z: number, lacet: number, neuf: boolean)
	local piece = groupe.PrimaryPart :: BasePart
	-- Dans le jeu, l'avant est (sin, 0, cos) ; dans Roblox, une piece regarde vers -Z.
	local but = CFrame.new(versRoblox(x, y, z) + Vector3.new(0, piece.Size.Y / 2, 0))
		* CFrame.Angles(0, lacet + math.pi, 0)
	if neuf then
		piece.CFrame = but
	else
		TweenService:Create(piece, TweenInfo.new(PAS * 1.2, Enum.EasingStyle.Linear), { CFrame = but }):Play()
	end
end

-- La taille d'un modele du jeu, en blocs : la boite que l'on vise. Le corps lui-meme est dessine par chaque
-- joueur (voir Corps.client).
local function taille(def: { any }?, defaut: Vector3): Vector3
	if not def then
		return defaut
	end
	local large, haut, profond = 0.1, 0.1, 0.1
	for _, d in def do
		large = math.max(large, math.abs(d.c[1]) + d.h[1])
		haut = math.max(haut, d.c[2] + d.h[2])
		profond = math.max(profond, math.abs(d.c[3]) + d.h[3])
	end
	return Vector3.new(large * 2, haut, profond * 2)
end

-- Couleur stable tiree d'un numero : chaque genre de creature a la sienne.
local function teinte(n: number): Color3
	return Color3.fromHSV((n * 0.137) % 1, 0.45, 0.85)
end

-- ---------------------------------------------------------------- les joueurs de l'experience

type Joueur = {
	jeton: string,
	accueilli: boolean,
	apparition: Vector3?,
	derniere: Vector3?,
	actes: { any },
	dit: number,
	parle: boolean,
	mort: boolean,
	-- Son numero dans la partie, une fois accueilli.
	numero: number?,
	-- Ce que dit son corps : au sol, l'inclinaison du regard, accroupi, en vol, en vol plane.
	auSol: boolean,
	tangage: number,
	accroupi: boolean,
	vol: boolean,
	plane: boolean,
}
local joueurs: { [Player]: Joueur } = {}
local parJeton: { [string]: Player } = {}
local aEntrer: { string } = {}
local aSortir: { string } = {}
-- Les joueurs qui ont le choix des parties sous les yeux, et l'heure de leur dernier choix.
local auMenu: { [Player]: boolean } = {}
local dernierChoix: { [Player]: number } = {}

local function pieds(perso: Model): (BasePart?, Humanoid?, number)
	local racine = perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	local humain = perso:FindFirstChildOfClass("Humanoid")
	if not racine or not humain then
		return nil, nil, 0
	end
	return racine, humain, humain.HipHeight + racine.Size.Y / 2
end

local function teleporter(joueur: Player, pos: Vector3)
	local perso = joueur.Character
	if not perso or not origine then
		return
	end
	local racine, _, hauteur = pieds(perso)
	if racine then
		racine.AssemblyLinearVelocity = Vector3.zero
		racine.CFrame = CFrame.new(versRoblox(pos.X, pos.Y, pos.Z) + Vector3.new(0, hauteur + 0.3, 0))
	end
end

-- Le personnage attend, fige, que le sol sous ses pieds soit dessine.
local function attendreLeSol(joueur: Player, pos: Vector3)
	local perso = joueur.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	if not racine then
		return
	end
	racine.Anchored = true
	teleporter(joueur, pos)
	task.spawn(function()
		local limite = os.clock() + 8
		local cleTranche = `{math.floor(pos.X / 16)},{math.floor(pos.Z / 16)},{math.floor((pos.Y - 1) / 16)}`
		while os.clock() < limite and not tranches[cleTranche] do
			task.wait(0.2)
		end
		if racine.Parent then
			teleporter(joueur, pos)
			racine.Anchored = false
		end
	end)
end

local function surPersonnage(joueur: Player, perso: Model)
	local humain = perso:WaitForChild("Humanoid") :: Humanoid
	perso:WaitForChild("HumanoidRootPart")
	-- La marche et le saut du jeu : 4,3 blocs par seconde, un saut d'un bloc un quart.
	humain.WalkSpeed = 4.317 * T
	humain.UseJumpPower = false
	humain.JumpHeight = 1.25 * T
	local d = joueurs[joueur]
	if not d then
		return
	end
	if d.mort then
		d.mort = false
		table.insert(d.actes, { "renait" })
	end
	local ou = d.derniere or d.apparition
	if d.accueilli and ou then
		attendreLeSol(joueur, ou)
	else
		(perso:FindFirstChild("HumanoidRootPart") :: BasePart).Anchored = true
	end
	humain.Died:Connect(function()
		d.mort = true
		d.derniere = nil
	end)
end

local function arrivee(joueur: Player)
	local d: Joueur = {
		jeton = HttpService:GenerateGUID(false),
		accueilli = false,
		apparition = nil,
		derniere = nil,
		actes = {},
		dit = 0,
		parle = false,
		mort = false,
		auSol = true,
		tangage = 0,
		accroupi = false,
		vol = false,
		plane = false,
	}
	joueurs[joueur] = d
	parJeton[d.jeton] = joueur
	-- Sans partie ouverte, personne n'entre ; a l'ouverture, tous les joueurs presents entrent.
	if session then
		table.insert(aEntrer, d.jeton)
	end
	-- Roblox decide qui peut discuter (age, reglages des parents) : on s'y tient aussi pour les phrases toutes faites.
	task.spawn(function()
		local ok, permis = pcall(function()
			return TextChatService:CanUserChatAsync(joueur.UserId)
		end)
		d.parle = ok and permis
		joueur:SetAttribute("EpicubeParle", d.parle)
	end)
	joueur.CharacterAdded:Connect(function(perso)
		surPersonnage(joueur, perso)
	end)
	if joueur.Character then
		surPersonnage(joueur, joueur.Character)
	end
end

Players.PlayerAdded:Connect(arrivee)
for _, joueur in Players:GetPlayers() do
	arrivee(joueur)
end
Players.PlayerRemoving:Connect(function(joueur)
	local d = joueurs[joueur]
	if d then
		table.insert(aSortir, d.jeton)
		parJeton[d.jeton] = nil
		joueurs[joueur] = nil
	end
	auMenu[joueur] = nil
	dernierChoix[joueur] = nil
end)

-- Un bloc, tel que le joueur l'envoie : des entiers, a portee de main.
local function bloc(joueur: Player, v: any): { number }?
	if typeof(v) ~= "Vector3" or not origine then
		return nil
	end
	local x, y, z = math.round(v.X), math.round(v.Y), math.round(v.Z)
	if x ~= v.X or y ~= v.Y or z ~= v.Z then
		return nil
	end
	local perso = joueur.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	if not racine then
		return nil
	end
	local centre = Vector3.new(x + 0.5, y + 0.5, z + 0.5) * T
	if (centre - racine.Position).Magnitude > (Reglages.Portee + 3) * T then
		return nil
	end
	return { x + origine.X, y + origine.Y, z + origine.Z }
end

Geste.OnServerEvent:Connect(function(joueur: Player, quoi: any, a: any, b: any)
	local d = joueurs[joueur]
	if not d or not d.accueilli or #d.actes >= 12 or typeof(quoi) ~= "string" then
		return
	end
	if quoi == "creuse" then
		local c = bloc(joueur, a)
		if c then
			table.insert(d.actes, { "geste" })
			table.insert(d.actes, { "creuse", c[1], c[2], c[3] })
		end
	elseif quoi == "pose" then
		local c, p = bloc(joueur, a), bloc(joueur, b)
		if c and p then
			table.insert(d.actes, { "pose", c[1], c[2], c[3], p[1], p[2], p[3] })
		end
	elseif quoi == "case" then
		if typeof(a) == "number" and a == math.floor(a) and a >= 0 and a <= 8 then
			table.insert(d.actes, { "case", a })
		end
	elseif quoi == "frappe" then
		if typeof(a) == "number" and creatures[a] then
			table.insert(d.actes, { "geste" })
			table.insert(d.actes, { "frappe", a, b == true })
		end
	elseif quoi == "tape" then
		-- Un coup a un joueur d'une autre plateforme : la partie decide s'il porte (regles du mode de jeu).
		if typeof(a) == "number" and autres[a] then
			table.insert(d.actes, { "tape", a })
		end
	elseif quoi == "sac" or quoi == "ferme" or quoi == "jette" then
		table.insert(d.actes, { quoi })
	elseif quoi == "clic" then
		-- a : { quelle case, son numero, bouton droit, touche majuscule }.
		local genres = { sac = 35, grille = 8, sortie = 0, armure = 3, contenu = 26 }
		if typeof(a) == "table" and typeof(a[1]) == "string" and genres[a[1]] and typeof(a[2]) == "number" then
			local n = a[2]
			if n == math.floor(n) and n >= 0 and n <= genres[a[1]] then
				table.insert(d.actes, { "clic", a[1], n, a[3] == true, a[4] == true })
			end
		end
	elseif quoi == "enchante" or quoi == "echange" then
		if typeof(a) == "number" and a == math.floor(a) and a >= 0 and a <= 5 then
			table.insert(d.actes, { quoi, a })
		end
	elseif quoi == "interagit" then
		if typeof(a) == "number" and creatures[a] then
			table.insert(d.actes, { "interagit", a })
		end
	elseif quoi == "corps" then
		-- L'etat du corps, calcule chez le joueur comme dans le jeu : au sol, regard, accroupi, vol, vol plane.
		if typeof(a) ~= "table" then
			return
		end
		d.auSol = a[1] == true
		if typeof(a[2]) == "number" and a[2] == a[2] then
			d.tangage = math.clamp(a[2], -1.55, 1.55)
		end
		for k, nom in { [3] = "accroupi", [4] = "vol", [5] = "plane" } do
			local v = a[k] == true
			if v ~= (d :: any)[nom] then
				(d :: any)[nom] = v
				table.insert(d.actes, { nom, v })
			end
		end
	elseif quoi == "forge" then
		table.insert(d.actes, { "forge" })
	elseif quoi == "prend" then
		-- Mode creatif : un objet de la palette (la partie verifie le mode de jeu).
		if typeof(a) == "number" and a == math.floor(a) and a >= 0 and a < 65536 then
			table.insert(d.actes, { "prend", a })
		end
	elseif quoi == "fabrique" then
		if typeof(a) == "number" and a == math.floor(a) and a >= 1 and a <= 4000 then
			table.insert(d.actes, { "fabrique", a - 1 })
		end
	elseif quoi == "dit" then
		-- Une phrase toute faite, au plus toutes les deux secondes, et seulement si Roblox le permet a ce joueur.
		if d.parle and typeof(a) == "number" and Reglages.Phrases[a] and os.clock() - d.dit > 2 then
			d.dit = os.clock()
			table.insert(d.actes, { "dit", a - 1 })
			local perso = joueur.Character
			local tete = perso and perso:FindFirstChild("Head")
			if tete then
				-- Les joueurs de Roblox qui peuvent discuter la voient aussi, dans une bulle.
				for autre, da in joueurs do
					if da.parle then
						Etat:FireClient(autre, "bulle", tete, a)
					end
				end
			end
		end
	end
end)

-- ---------------------------------------------------------------- ce que dit le pont

local function recevoirMonde(e: { any })
	local genre = e[1]
	if genre == "s" then
		table.insert(attente, e)
	elseif not origine and genre ~= "u" and genre ~= "t" then
		-- Joueurs et creatures attendent que le monde ait une origine ; le pont redira ou ils sont.
		return
	elseif genre == "u" then
		local morceau = `{e[2]},{e[3]}`
		for cleTranche in parMorceau[morceau] or {} do
			effacer(cleTranche)
		end
		parMorceau[morceau] = nil
	elseif genre == "p" then
		-- Un joueur d'une autre plateforme : un nom neutre, et la plateforme d'ou il joue.
		local id = e[2]
		local groupe = autres[id]
		local neuf = groupe == nil
		if neuf then
			local piece
			groupe, piece = corps(
				taille(Modeles.joueur, Vector3.new(0.6, 1.8, 0.6)) * T,
				Color3.fromRGB(235, 200, 120),
				"Explorateur"
			)
			piece.Transparency = 1
			-- Un nom neutre et le numero de sa plateforme : chaque joueur les affiche comme le jeu (Corps.client).
			piece:SetAttribute("EpicubeNom", `Explorateur {id}`)
			piece:SetAttribute("EpicubePlateforme", e[3])
			piece:SetAttribute("EpicubeJoueur", id)
			autres[id] = groupe
		end
		-- L'inclinaison du regard : la tete la suit (lib.rs, Stance).
		(groupe.PrimaryPart :: BasePart):SetAttribute("EpicubeTangage", e[8] or 0)
		placer(groupe, e[4], e[5], e[6], e[7], neuf)
	elseif genre == "l" then
		if autres[e[2]] then
			autres[e[2]]:Destroy()
			autres[e[2]] = nil
		end
	elseif genre == "m" then
		local id = e[2]
		local groupe = creatures[id]
		local neuf = groupe == nil
		if neuf then
			local piece
			local def = Modeles.creatures[e[3]]
			-- Un petit : le meme modele, a 0,55 de sa taille.
			local petit = e[9] == 1
			groupe, piece = corps(
				taille(def, Vector3.new(0.8, 0.9, 0.8)) * T * (if petit then 0.55 else 1),
				teinte(e[3]),
				"Creature"
			)
			piece:SetAttribute("EpicubePetit", petit)
			piece:SetAttribute("EpicubeCreature", id)
			-- Le genre de la creature : chaque joueur y met son modele. Un genre inconnu reste une boite.
			if def then
				piece.Transparency = 1
				piece:SetAttribute("EpicubeGenre", e[3])
			end
			creatures[id] = groupe
		end
		placer(groupe, e[4], e[5], e[6], e[7], neuf)
	elseif genre == "mr" then
		if creatures[e[2]] then
			creatures[e[2]]:Destroy()
			creatures[e[2]] = nil
		end
	elseif genre == "g" then
		-- La tenue d'un joueur : armure et objet en main, que chaque joueur dessine sur son corps.
		local tenue = `{e[3]},{e[4]},{e[5]},{e[6]},{e[7]}`
		local groupe = autres[e[2]]
		if groupe and groupe.PrimaryPart then
			groupe.PrimaryPart:SetAttribute("EpicubeTenue", tenue)
		end
		for joueur, d in joueurs do
			if d.numero == e[2] then
				joueur:SetAttribute("EpicubeTenue", tenue)
			end
		end
	elseif genre == "bc" then
		-- Un bloc change : chaque joueur entend la casse ou la pose, comme dans le jeu.
		Etat:FireAllClients("son", "bloc", versRoblox(e[2] + 0.5, e[3] + 0.5, e[4] + 0.5), e[5], e[6])
	elseif genre == "snd" then
		Etat:FireAllClients("son", "partie", versRoblox(e[2] + 0.5, e[3] + 0.5, e[4] + 0.5), e[5], e[6])
	elseif genre == "a" then
		-- Un geste d'un joueur : coup de bras, garde, arc, accroupi. Chaque joueur le voit sur son corps.
		local function poser(o: Instance)
			local acte = e[3]
			if acte == 0 then
				o:SetAttribute("EpicubeCoup", (o:GetAttribute("EpicubeCoup") or 0) + 1)
			elseif acte == 1 or acte == 2 then
				o:SetAttribute("EpicubeGarde", acte == 1)
			elseif acte == 3 or acte == 4 then
				o:SetAttribute("EpicubeVise", acte == 3)
			elseif acte == 5 or acte == 6 then
				o:SetAttribute("EpicubeAccroupi", acte == 5)
			end
		end
		local groupe = autres[e[2]]
		if groupe and groupe.PrimaryPart then
			poser(groupe.PrimaryPart)
		end
		for joueur, d in joueurs do
			if d.numero == e[2] then
				poser(joueur)
			end
		end
	elseif genre == "mh" then
		local groupe = creatures[e[2]]
		if groupe and groupe.PrimaryPart then
			-- Rougeur d'un coup recu (lib.rs : 0,3 s).
			groupe.PrimaryPart:SetAttribute(
				"EpicubeBlesse",
				(groupe.PrimaryPart:GetAttribute("EpicubeBlesse") or 0) + 1
			)
			Etat:FireAllClients(
				"son",
				"creature",
				groupe.PrimaryPart.Position,
				groupe.PrimaryPart:GetAttribute("EpicubeGenre")
			)
		end
	elseif genre == "ph" then
		local groupe = autres[e[2]]
		if groupe and groupe.PrimaryPart then
			groupe.PrimaryPart:SetAttribute(
				"EpicubeBlesse",
				(groupe.PrimaryPart:GetAttribute("EpicubeBlesse") or 0) + 1
			)
			Etat:FireAllClients("son", "frappe", groupe.PrimaryPart.Position, e[3])
		end
	elseif genre == "d" then
		-- Un objet pose au sol, ou un projectile : chaque joueur le fait tomber et voler comme le jeu.
		Etat:FireAllClients("objet", e[2], versRoblox(e[3], e[4], e[5]), Vector3.new(e[6], e[7], e[8]) * T, e[9])
	elseif genre == "dr" then
		Etat:FireAllClients("objetParti", e[2])
	elseif genre == "pj" then
		Etat:FireAllClients("tir", e[2], versRoblox(e[3], e[4], e[5]), Vector3.new(e[6], e[7], e[8]) * T, e[9])
	elseif genre == "pr" then
		Etat:FireAllClients("tirFini", e[2])
	elseif genre == "pl" then
		-- Un son demande par un mod, par son nom : l'experience ne joue que ceux qu'elle connait.
		local ou = if typeof(e[3]) == "number" then versRoblox(e[3], e[4], e[5]) else nil
		Etat:FireAllClients("son", "nom", ou, e[2], e[6])
	elseif genre == "t" then
		-- L'heure du jeu, une part de journee (0 : lever du soleil). Chaque joueur en tire le ciel et la
		-- lumiere, comme le jeu (voir Jeu.client).
		ReplicatedStorage:SetAttribute("EpicubeHeure", e[2])
	elseif genre == "c" then
		-- Une phrase toute faite d'un joueur d'ailleurs : son numero seul a voyage.
		local groupe = autres[e[2]]
		local numero = e[3] + 1
		if groupe and groupe.PrimaryPart and Reglages.Phrases[numero] then
			for joueur, d in joueurs do
				if d.parle then
					Etat:FireClient(joueur, "bulle", groupe.PrimaryPart, numero)
				end
			end
		end
	end
end

local function recevoirJoueur(joueur: Player, d: Joueur, e: { any })
	local genre = e[1]
	if genre == "w" then
		d.numero = e[2]
		local pos = Vector3.new(e[3], e[4], e[5])
		if not origine then
			origine = Vector3.new(math.floor(pos.X), math.floor(pos.Y), math.floor(pos.Z))
			ReplicatedStorage:SetAttribute("EpicubeOrigine", origine)
		end
		d.accueilli = true
		d.apparition = pos
		attendreLeSol(joueur, pos)
	elseif genre == "tp" then
		local pos = Vector3.new(e[2], e[3], e[4])
		d.apparition = d.apparition or pos
		attendreLeSol(joueur, pos)
	elseif genre == "h" then
		local perso = joueur.Character
		local humain = perso and perso:FindFirstChildOfClass("Humanoid")
		if humain and humain.Health > 0 then
			humain.Health = math.clamp(e[2], 0, 20) / 20 * humain.MaxHealth
		end
		Etat:FireClient(joueur, "faim", e[3])
	elseif genre == "i" then
		-- Le sac, le curseur, l'armure, la grille et sa sortie : des numeros d'objets et des nombres. Leurs
		-- noms sont dans l'experience.
		Etat:FireClient(joueur, "sac", e[2], e[3], { armure = e[4], grille = e[5], sortie = e[6], forge = e[7] })
	elseif genre == "f" then
		-- Une fenetre s'ouvre ou se ferme dans la partie : 0 rien, 1 le sac, 2 l'etabli, 3 le four, 4 un coffre,
		-- 5 un marchand, 6 l'autel, 7 l'enclume.
		Etat:FireClient(joueur, "fenetre", e[2])
	elseif genre == "ct" then
		Etat:FireClient(joueur, "contenu", e[2], e[3], e[4])
	elseif genre == "tr" then
		Etat:FireClient(joueur, "marchand", e[2])
	elseif genre == "of" then
		Etat:FireClient(joueur, "offres", e[2], e[3])
	elseif genre == "xp" then
		Etat:FireClient(joueur, "xp", e[2], e[3])
	elseif genre == "mo" then
		Etat:FireClient(joueur, "mode", e[2])
	elseif genre == "k" then
		-- Un coup recu : le recul, en blocs par seconde.
		local perso = joueur.Character
		local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
		if racine and not racine.Anchored then
			racine.AssemblyLinearVelocity = Vector3.new(e[2], e[3], e[4]) * T
		end
	elseif genre == "x" then
		-- La partie s'est fermee pour ce joueur : il y retournera au prochain essai.
		d.accueilli = false
		Etat:FireClient(joueur, "ferme")
		task.delay(5, function()
			if joueurs[joueur] == d then
				table.insert(aEntrer, d.jeton)
			end
		end)
	end
end

-- ---------------------------------------------------------------- la boucle d'echange

local function ouvrir(): (boolean, number)
	local reponse, code = demande("/session", { partie = partie })
	if not reponse or not reponse.session then
		return false, code
	end
	session = reponse.session
	palette = {}
	for _, b in reponse.blocs do
		palette[b[1]] = { forme = b[2], couleur = Color3.fromRGB(b[3], b[4], b[5]), opacite = b[6] / 255 }
	end
	-- Une nouvelle session : tout le monde y entre de nouveau, et le monde se redessine.
	aEntrer = {}
	for _, d in joueurs do
		d.accueilli = false
		table.insert(aEntrer, d.jeton)
	end
	for cleTranche in tranches do
		effacer(cleTranche)
	end
	parMorceau = {}
	attente = {}
	return true, 200
end

-- Une autre partie : on quitte proprement celle d'avant, et le monde, les joueurs et les creatures d'avant
-- disparaissent.
local function changerDePartie(id: string?)
	local ancienne = session
	if ancienne then
		local tous = {}
		for _, d in joueurs do
			table.insert(tous, d.jeton)
		end
		task.spawn(demande, "/session/" .. ancienne .. "/echange", { sortir = tous })
	end
	session = nil
	partie = id
	origine = nil
	ReplicatedStorage:SetAttribute("EpicubeOrigine", nil)
	for cleTranche in tranches do
		effacer(cleTranche)
	end
	parMorceau, attente = {}, {}
	for _, liste in { autres, creatures } do
		for n, groupe in liste do
			groupe:Destroy()
			liste[n] = nil
		end
	end
	aEntrer, aSortir = {}, {}
	for joueur, d in joueurs do
		d.accueilli, d.apparition, d.derniere, d.actes = false, nil, nil, {}
		local racine = joueur.Character and joueur.Character:FindFirstChild("HumanoidRootPart") :: BasePart?
		if racine then
			racine.Anchored = true
		end
	end
end

-- ---------------------------------------------------------------- choisir sa partie

-- Les salles : pour chaque partie, le code de sa salle reservee ; pour chaque salle, sa partie. Gardes un
-- mois, et rafraichis tant que la salle vit. Un code de salle sert encore apres la fermeture du serveur.
local salles = if STUDIO then nil else MemoryStoreService:GetSortedMap("EpicubeSalles")
local GARDE = 30 * 24 * 3600

local function noterSalle(id: string, code: string, prive: string)
	if not salles then
		return
	end
	pcall(function()
		salles:SetAsync("salle:" .. prive, { partie = id, code = code }, GARDE)
	end)
	pcall(function()
		salles:SetAsync("partie:" .. id, code, GARDE)
	end)
end

-- Le code de la salle d'une partie ; une salle neuve s'il n'y en a pas encore, ou si l'ancienne est pleine.
local function salleDe(id: string, neuve: boolean): string?
	if not salles then
		return nil
	end
	if not neuve then
		local ok, code = pcall(function()
			return salles:GetAsync("partie:" .. id)
		end)
		if ok and typeof(code) == "string" then
			return code
		end
	end
	local ok, code, prive = pcall(function()
		return TeleportService:ReserveServer(game.PlaceId)
	end)
	if not ok or typeof(code) ~= "string" or typeof(prive) ~= "string" then
		return nil
	end
	noterSalle(id, code, prive)
	return code
end

local function partir(qui: { Player }, code: string?): boolean
	local options = Instance.new("TeleportOptions")
	if code then
		options.ReservedServerAccessCode = code
	end
	return (pcall(function()
		TeleportService:TeleportAsync(game.PlaceId, qui, options)
	end))
end

TeleportService.TeleportInitFailed:Connect(function(joueur: Player)
	Etat:FireClient(joueur, "menu", "echec")
end)

-- La liste montree aux joueurs : le numero du mode, l'affluence, et si c'est la partie d'ici. Les
-- identifiants restent sur ce serveur ; un joueur designe une partie par son rang dans la liste, et par
-- le numero de la liste, pour ne pas en choisir une autre si elle a change entre-temps.
local identifiants: { string } = {}
local vue: { any } = {}
local numeroListe = 0
local listeTot = true

local function montrerMenu(joueur: Player)
	auMenu[joueur] = true
	listeTot = true
	Etat:FireClient(joueur, "menu", true, session ~= nil)
	if numeroListe > 0 then
		Etat:FireClient(joueur, "parties", vue, numeroListe)
	end
end

local function fermerMenus()
	for joueur in auMenu do
		Etat:FireClient(joueur, "menu", false)
	end
	auMenu = {}
end

task.spawn(function()
	local derniere = -math.huge
	while true do
		if next(auMenu) and (listeTot or os.clock() - derniere > 10) then
			listeTot = false
			derniere = os.clock()
			local reponse = demande("/parties", {})
			if reponse and typeof(reponse.parties) == "table" then
				identifiants, vue = {}, {}
				for _, p in reponse.parties do
					if typeof(p) == "table" and typeof(p.id) == "string" then
						table.insert(identifiants, p.id)
						table.insert(vue, {
							mode = tonumber(p.mode) or -1,
							joueurs = tonumber(p.joueurs) or 0,
							places = tonumber(p.places) or 0,
							ici = p.id == partie,
						})
					end
				end
				numeroListe += 1
				for joueur in auMenu do
					Etat:FireClient(joueur, "parties", vue, numeroListe)
				end
			end
		end
		task.wait(0.5)
	end
end)

local function rejoindre(joueur: Player, id: string)
	if STUDIO then
		if id ~= partie then
			changerDePartie(id)
		end
		fermerMenus()
		return
	end
	if SALLE and id == partie then
		auMenu[joueur] = nil
		Etat:FireClient(joueur, "menu", false)
		return
	end
	Etat:FireClient(joueur, "menu", "depart")
	task.spawn(function()
		local code = salleDe(id, false)
		if code and partir({ joueur }, code) then
			return
		end
		-- La salle est peut-etre pleine : une autre pour la meme partie.
		code = salleDe(id, true)
		if not (code and partir({ joueur }, code)) and joueur.Parent then
			Etat:FireClient(joueur, "menu", "echec")
		end
	end)
end

Choix.OnServerEvent:Connect(function(joueur: Player, quoi: any, a: any, b: any)
	if quoi == "bonjour" then
		-- Un joueur arrive : a l'accueil, ou dans Studio sans partie, il choisit.
		if not SALLE and not partie then
			montrerMenu(joueur)
		end
	elseif quoi == "menu" then
		montrerMenu(joueur)
	elseif quoi == "ferme" then
		-- On ne ferme le choix que la ou il y a une partie a jouer.
		if partie then
			auMenu[joueur] = nil
			Etat:FireClient(joueur, "menu", false)
		end
	elseif quoi == "partie" then
		if not auMenu[joueur] or os.clock() - (dernierChoix[joueur] or -math.huge) < 2 then
			return
		end
		if a ~= numeroListe or typeof(b) ~= "number" or not identifiants[b] then
			-- La liste a change : le joueur la revoit avant de choisir.
			Etat:FireClient(joueur, "parties", vue, numeroListe)
			return
		end
		dernierChoix[joueur] = os.clock()
		rejoindre(joueur, identifiants[b])
	end
end)

-- Une salle apprend sa partie de la memoire partagee de l'experience.
if SALLE and salles then
	for _ = 1, 5 do
		local ok, note = pcall(function()
			return salles:GetAsync("salle:" .. game.PrivateServerId)
		end)
		if ok and typeof(note) == "table" and typeof(note.partie) == "string" then
			partie = note.partie
			local code = note.code
			task.spawn(function()
				while true do
					if typeof(code) == "string" then
						noterSalle(note.partie, code, game.PrivateServerId)
					end
					task.wait(3600)
				end
			end)
			break
		end
		task.wait(3)
	end
end

-- La partie n'est plus ouverte : dans une salle, tout le monde repart a l'accueil ; dans Studio, on en
-- choisit une autre.
local function partieFinie()
	if SALLE then
		for _, joueur in Players:GetPlayers() do
			Etat:FireClient(joueur, "menu", "fin")
		end
		task.wait(4)
		partir(Players:GetPlayers(), nil)
	else
		changerDePartie(nil)
		for _, joueur in Players:GetPlayers() do
			montrerMenu(joueur)
			Etat:FireClient(joueur, "menu", "fin")
		end
	end
end

local echecs = 0
task.spawn(function()
	while true do
		if not partie then
			-- Une salle qui ne sait pas sa partie renvoie ses joueurs a l'accueil.
			if SALLE and #Players:GetPlayers() > 0 then
				partieFinie()
			end
			task.wait(1)
			continue
		end
		if not session then
			local ok, code = ouvrir()
			if not ok then
				-- L'annuaire ne connait plus la partie, plusieurs fois de suite : elle est terminee.
				echecs = if code == 404 then echecs + 1 else 0
				if echecs >= 3 then
					echecs = 0
					partieFinie()
				end
				task.wait(5)
				continue
			end
			echecs = 0
		end
		local envoi = { entrer = aEntrer, sortir = aSortir, joueurs = {} }
		aEntrer, aSortir = {}, {}
		for joueur, d in joueurs do
			local dit: any = {}
			local perso = joueur.Character
			if d.accueilli and perso and origine then
				local racine, humain, hauteur = pieds(perso)
				if racine and humain and humain.Health > 0 and not racine.Anchored then
					local p = racine.Position
					local x, y, z = p.X / T + origine.X, (p.Y - hauteur) / T + origine.Y, p.Z / T + origine.Z
					-- Tombe sous le monde : retour au point d'apparition.
					if y < -20 and d.apparition then
						attendreLeSol(joueur, d.apparition)
					else
						local regard = racine.CFrame.LookVector
						d.derniere = Vector3.new(x, y, z)
						-- Le regard et le sol, tels que le joueur les donne (son corps bouge comme dans le jeu,
						-- voir Mouvement.client).
						dit.p = { x, y, z, math.atan2(regard.X, regard.Z), d.tangage, d.auSol }
					end
				end
				if #d.actes > 0 then
					dit.a = d.actes
					d.actes = {}
				end
			end
			-- Meme sans rien a dire, le joueur donne signe de vie.
			dit.v = 1
			envoi.joueurs[d.jeton] = dit
		end
		local cetteSession = session :: string
		local reponse, code = demande("/session/" .. cetteSession .. "/echange", envoi)
		if session ~= cetteSession then
			-- On a change de partie pendant l'echange : sa reponse ne compte plus.
			task.wait(PAS)
			continue
		end
		if reponse then
			-- Les joueurs d'abord : c'est l'accueil du premier qui fixe l'origine du monde. Une erreur sur un
			-- evenement ne doit pas arreter l'echange.
			for jeton, liste in reponse.joueurs or {} do
				local joueur = parJeton[jeton]
				local d = joueur and joueurs[joueur]
				if joueur and d then
					for _, e in liste do
						local ok, erreur = pcall(recevoirJoueur, joueur, d, e)
						if not ok then
							warn("Epicube Craft :", erreur)
						end
					end
				end
			end
			for _, e in reponse.monde or {} do
				local ok, erreur = pcall(recevoirMonde, e)
				if not ok then
					warn("Epicube Craft :", erreur)
				end
			end
		elseif code == 410 or code == 404 then
			-- Le pont a oublie la session (il a redemarre) : on en rouvre une.
			session = nil
		end
		task.wait(PAS)
	end
end)
