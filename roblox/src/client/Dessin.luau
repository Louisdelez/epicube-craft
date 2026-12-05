--!nocheck
-- Le dessin du monde, sur l'appareil de chaque joueur : le serveur ne garde que les tranches telles que le
-- pont les donne (des boites), et chacun dessine celles du monde ou il se trouve (la surface, Yomi ou
-- Takamagahara). Les memes boites que le jeu (pont/src/maille.rs), les memes textures, la meme ombre des
-- faces.
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local Reglages = require(ReplicatedStorage:WaitForChild("Epicube"):WaitForChild("Reglages"))
local Base64 = require(ReplicatedStorage.Epicube:WaitForChild("Base64"))
local Apparence = require(ReplicatedStorage.Epicube:WaitForChild("Apparence"))
local Textures = require(ReplicatedStorage.Epicube:WaitForChild("Textures"))
local Geste = ReplicatedStorage:WaitForChild("EpicubeLiens"):WaitForChild("Geste") :: RemoteEvent
local T = Reglages.Bloc

-- Les pieces dessinees ne vivent que chez ce joueur, dans le dossier du monde que le serveur a cree.
local monde = Workspace:WaitForChild("Monde")

-- Le bloc d'Epicube Craft place a l'origine de Roblox : le monde est immense, Roblox n'aime pas les grands nombres.
local origine: Vector3? = nil
-- Par bloc : sa forme, sa couleur, son opacite.
local palette: { [number]: { forme: number, couleur: Color3, opacite: number } } = {}
local INCONNU = { forme = 1, couleur = Color3.fromRGB(150, 120, 170), opacite = 1 }
-- Tranches dessinees, par « cx,cz,sy », et leurs cles par morceau « cx,cz ».
local tranches: { [string]: Model } = {}
local parMorceau: { [string]: { [string]: boolean } } = {}
-- Tranches recues qui attendent d'etre dessinees, par cle : en dessiner trop d'un coup figerait l'image.
local attente: { [string]: { any } } = {}
local enAttente = 0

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
-- Les quatre sens d'une porte ou d'une trappe (signal::DIRS4), en (x, z).
local DIRS4 = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }
-- Le panneau de trois seiziemes plaque contre le cote oppose au sens `d` (blocks::panel).
local function panneau(d: { number }): ({ number }, { number })
	local e = 0.1875
	if d[1] == 1 then
		return { 0, 0, 0 }, { e, 1, 1 }
	elseif d[1] == -1 then
		return { 1 - e, 0, 0 }, { 1, 1, 1 }
	elseif d[2] == 1 then
		return { 0, 0, 0 }, { 1, 1, e }
	end
	return { 0, 0, 1 - e }, { 1, 1, 1 }
end

-- Une boite en seiziemes dessinee le chevet vers +z, tournee dans le sens `dir` du bloc (copper::facing).
local function tourner(px: { number }, dir: number): ({ number }, { number })
	local x0, y0, z0, x1, y1, z1 = px[1] / 16, px[2] / 16, px[3] / 16, px[4] / 16, px[5] / 16, px[6] / 16
	if dir == 0 then
		return { z0, y0, 1 - x1 }, { z1, y1, 1 - x0 }
	elseif dir == 1 then
		return { 1 - z1, y0, x0 }, { 1 - z0, y1, x1 }
	elseif dir == 3 then
		return { 1 - x1, y0, 1 - z1 }, { 1 - x0, y1, 1 - z0 }
	end
	return { x0, y0, z0 }, { x1, y1, z1 }
end
-- Une dalle de pression : le plancher rossignol de chaque essence, la dalle de pierre, d'or ou de fer.
local function estDalle(bloc: number): boolean
	return bloc == B.plaque
		or bloc == B.dallePierre
		or bloc == B.dalleOr
		or bloc == B.dalleFer
		or (bloc >= B.plaquesBois and bloc < B.plaquesBois + 16)
end
-- Un sceau de bois, de n'importe quelle essence.
local function estSceauDeBois(bloc: number): boolean
	return bloc == B.boutonBois or (bloc >= B.boutonsBois and bloc < B.boutonsBois + 16)
end
-- Les pieces d'un kido dessine le sens vers +z, en seiziemes (blocks::gate_parts) : ses deux montants, puis ses
-- battants fermes ou rabattus.
local MONTANTS = { { 0, 5, 7, 2, 16, 9 }, { 14, 5, 7, 16, 16, 9 } }
local BATTANTS_FERMES = {
	{ 6, 6, 7, 10, 15, 9 },
	{ 2, 6, 7, 6, 9, 9 },
	{ 2, 12, 7, 6, 15, 9 },
	{ 10, 6, 7, 14, 9, 9 },
	{ 10, 12, 7, 14, 15, 9 },
}
local BATTANTS_OUVERTS = {
	{ 0, 6, 13, 2, 15, 15 },
	{ 14, 6, 13, 16, 15, 15 },
	{ 0, 6, 9, 2, 9, 13 },
	{ 0, 12, 9, 2, 15, 13 },
	{ 14, 6, 9, 16, 9, 13 },
	{ 14, 12, 9, 16, 15, 13 },
}
-- Les quarts de tour du dessus d'un futon selon son sens (blocks::top_turns).
local TOUR_FUTON = { 3, 1, 0, 2 }
-- Le bois de la hampe et de la traverse d'une banniere nobori (client/src/pixels.rs, banner_pole).
local BOIS_NOBORI = Color3.fromRGB(107, 68, 51)
-- Le fer des chaines d'un ema (client/src/kanban.rs, CHAIN), et ce que l'on vise d'un ema, en seiziemes, dessine
-- la face vers +z (blocks::sign_boxes) : sa potence, d'un bord a l'autre de la case, et sa planche.
local FER_EMA = Color3.fromRGB(58, 60, 74)
local POTENCE_EMA = { 0, 14, 6, 16, 16, 10 }
local PLANCHE_EMA = { 1, 0, 7, 15, 10, 9 }
-- Les bougies d'une case, selon leur nombre : le coin (x, z) de chacune et sa hauteur, en seiziemes
-- (blocks::candle_spots).
local BOUGIES = {
	{ { 7, 7, 6 } },
	{ { 5, 7, 5 }, { 9, 6, 6 } },
	{ { 7, 9, 3 }, { 5, 7, 5 }, { 8, 6, 6 } },
	{ { 6, 8, 3 }, { 9, 8, 5 }, { 5, 5, 5 }, { 8, 5, 6 } },
}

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

-- Ce qui arrete les corps sans se voir ni se viser : une cloture se dessine sur un bloc et arrete sur un et demi
-- (blocks::boxes, `collide`).
local function butee(groupe: Model, coin: Vector3, mn: { number }, mx: { number })
	local piece = modele:Clone()
	piece.Size = Vector3.new(mx[1] - mn[1], mx[2] - mn[2], mx[3] - mn[3]) * T
	piece.Position = coin + Vector3.new(mn[1] + mx[1], mn[2] + mx[2], mn[3] + mx[3]) * T / 2
	piece.Transparency = 1
	piece.CanCollide = true
	piece.CanQuery = false
	piece.Parent = groupe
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
	if info.forme == 17 then
		-- Bannieres nobori (client/src/nobori.rs) : la hampe, la traverse et l'etoffe de sa couleur, sans ses motifs,
		-- en vingt-quatriemes de bloc. Debout, elle tourne sur seize sens (0 : sa face regarde +z, puis vers +x) ; au
		-- mur, elle regarde le sens `m` de DIRS4, la traverse contre le mur et l'etoffe jusque dans la case du dessous.
		local mural = bloc >= B.noboriMural
		local angle = bit32.band(m, 15) * math.pi / 8
		if mural then
			local d = DIRS4[bit32.band(m, 3) + 1]
			angle = math.atan2(d[1], d[2])
		end
		local repere = CFrame.new(coin + Vector3.new(0.5, 0, 0.5) * T) * CFrame.Angles(0, angle, 0)
		local px = T / 24
		local function barre(taille: Vector3, centre: Vector3, couleur: Color3)
			local p = modele:Clone()
			p.Size = taille * px
			p.CFrame = repere * CFrame.new(centre * px)
			p.Color = couleur
			p.CanCollide = false
			p.CanQuery = false
			p.Parent = groupe
		end
		if mural then
			barre(Vector3.new(20, 2, 2), Vector3.new(0, 19.5, -10.5), BOIS_NOBORI)
			barre(Vector3.new(20, 40, 1), Vector3.new(0, 0.5, -9), info.couleur)
		else
			barre(Vector3.new(2, 42, 2), Vector3.new(0, 21, 0), BOIS_NOBORI)
			barre(Vector3.new(20, 2, 2), Vector3.new(0, 43, 0), BOIS_NOBORI)
			barre(Vector3.new(20, 40, 1), Vector3.new(0, 24, 1.5), info.couleur)
		end
		-- Ce que l'on vise (blocks::boxes) : une colonne au milieu de la case, ou une plaque contre le mur. On la
		-- traverse.
		local mn, mx = { 0.25, 0, 0.25 }, { 0.75, 1, 0.75 }
		if mural then
			mn, mx = tourner({ 0, 0, 0, 16, 12.5, 2 }, bit32.band(m, 3))
		end
		local prise = modele:Clone()
		prise.Size = Vector3.new(mx[1] - mn[1], mx[2] - mn[2], mx[3] - mn[3]) * T
		prise.Position = coin + Vector3.new(mn[1] + mx[1], mn[2] + mx[2], mn[3] + mx[3]) * T / 2
		prise.Transparency = 1
		prise.CanCollide = false
		prise:SetAttribute("b", bloc)
		prise.Parent = groupe
		return true
	end
	if info.forme == 19 then
		-- Kanban et ema (client/src/kanban.rs) : la planche, le pied, les chaines ou la potence, de la couleur des
		-- planches de l'essence, en quarante-huitiemes de bloc ; l'ecrit, lui, ne sort pas du jeu. Quatre formes se
		-- suivent, seize blocs chacune : debout, au mur, pendu, a sa potence. Debout ou pendu, le panneau tourne sur
		-- seize sens (0 : sa face regarde +z, puis vers +x) ; au mur ou a sa potence, il regarde le sens `m` de DIRS4.
		local genre = (bloc - B.panneaux) // 16
		local sens = bit32.band(m, 3)
		local angle = bit32.band(m, 15) * math.pi / 8
		if genre % 2 == 1 then
			local d = DIRS4[sens + 1]
			angle = math.atan2(d[1], d[2])
		end
		local repere = CFrame.new(coin + Vector3.new(0.5, 0, 0.5) * T) * CFrame.Angles(0, angle, 0)
		local px = T / 48
		local bois = info.couleur
		local sombre = Color3.new(bois.R * 0.72, bois.G * 0.72, bois.B * 0.72)
		local function barre(taille: Vector3, centre: Vector3, couleur: Color3, penche: number?)
			local p = modele:Clone()
			p.Size = taille * px
			p.CFrame = repere * CFrame.new(centre * px) * CFrame.Angles(0, 0, penche or 0)
			p.Color = couleur
			p.CanCollide = false
			p.CanQuery = false
			p.Parent = groupe
		end
		-- Ce que l'on vise (blocks::sign_boxes) ; seule la potence arrete les corps.
		local function prise(boite: { number }, dir: number, solide: boolean?)
			local mn, mx = tourner(boite, dir)
			local p = modele:Clone()
			p.Size = Vector3.new(mx[1] - mn[1], mx[2] - mn[2], mx[3] - mn[3]) * T
			p.Position = coin + Vector3.new(mn[1] + mx[1], mn[2] + mx[2], mn[3] + mx[3]) * T / 2
			p.Transparency = 1
			p.CanCollide = solide == true
			p:SetAttribute("b", bloc)
			p.Parent = groupe
		end
		if genre == 0 then
			barre(Vector3.new(48, 24, 4), Vector3.new(0, 40, 0), bois)
			barre(Vector3.new(4, 28, 4), Vector3.new(0, 14, 0), sombre)
			prise({ 4, 0, 4, 12, 16, 12 }, 2)
		elseif genre == 1 then
			barre(Vector3.new(48, 24, 4), Vector3.new(0, 25.5, -22), bois)
			prise({ 0, 4.5, 0, 16, 12.5, 2 }, sens)
		else
			barre(Vector3.new(42, 30, 6), Vector3.new(0, 15, 0), bois)
			local joint = genre == 2 and bit32.btest(m, 16)
			local haut = 48
			if genre == 3 then
				barre(Vector3.new(48, 6, 12), Vector3.new(0, 45, 0), sombre)
				haut = 42
			end
			for _, cote in { -1, 1 } do
				if joint then
					-- Les chaines jointes au milieu de l'appui.
					local long = math.sqrt(15 * 15 + 18 * 18)
					barre(Vector3.new(3, long, 3), Vector3.new(cote * 7.5, 39, 0), FER_EMA, cote * math.atan2(15, 18))
				else
					barre(Vector3.new(3, haut - 30, 3), Vector3.new(cote * 15, (haut + 30) / 2, 0), FER_EMA)
				end
			end
			if genre == 3 then
				prise(POTENCE_EMA, sens, true)
				prise(PLANCHE_EMA, sens)
			elseif sens == 0 then
				-- Droit : sa planche, d'est en ouest ou du nord au sud (kanban::axis).
				prise(PLANCHE_EMA, if bit32.band(m, 15) // 4 % 2 == 0 then 2 else 0)
			else
				prise({ 3, 0, 3, 13, 16, 13 }, 2)
			end
		end
		return true
	end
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
	elseif bloc == B.cadran then
		pave(groupe, coin, { 0, 0, 0 }, { 1, 0.375, 1 }, tuiles, bloc, nil, true)
	elseif info.forme == 20 then
		-- Tana (shared::tana) : le dos et les deux planches, dessines facade vers +z puis tournes dans son sens (bits
		-- 0-1) ; sans lien (bits 3-4), deux cloisons entre ses places. Ce qu'il porte ne sort pas du jeu.
		local dir = bit32.band(m, 3)
		local boites = { { 0, 0, 0, 16, 16, 3 }, { 0, 12, 3, 16, 16, 5 }, { 0, 0, 3, 16, 4, 5 } }
		if bit32.band(m, 24) == 0 then
			table.insert(boites, { 5, 4, 3, 6, 12, 4 })
			table.insert(boites, { 10, 4, 3, 11, 12, 4 })
		end
		for i, boite in boites do
			local mn, mx = tourner(boite, dir)
			pave(groupe, coin, mn, mx, tuiles, bloc, nil, i <= 3)
		end
	elseif info.forme == 21 then
		-- Bambou (blocks::parts) : sa tige, de deux seiziemes (trois epaisse, bit 0), et ses feuilles (bits 1-2,
		-- petites ou grandes) en deux plans croises.
		local w = if bit32.band(m, 1) ~= 0 then 1.5 / 16 else 1 / 16
		local tige = table.create(6, S.bambouTige)
		pave(groupe, coin, { 0.5 - w, 0, 0.5 - w }, { 0.5 + w, 1, 0.5 + w }, tige, bloc, nil, true)
		local feuilles = bit32.band(bit32.rshift(m, 1), 3)
		if feuilles > 0 then
			croix(groupe, coin, if feuilles == 1 then S.bambouPetites else S.bambouGrandes, info.couleur, bloc, m)
		end
	elseif info.forme == 23 then
		-- Buisson satsuki (blocks::parts) : un pave de feuilles sur la moitie haute, ses tiges en croix dessous.
		pave(groupe, coin, { 0, 0.5, 0 }, { 1, 1, 1 }, tuiles, bloc, nil, true)
		local tige = table.create(6, S.satsukiTige)
		pave(groupe, coin, { 0, 0, 0.49 }, { 1, 0.5, 0.51 }, tige, bloc)
		pave(groupe, coin, { 0.49, 0, 0 }, { 0.51, 0.5, 1 }, tige, bloc)
	elseif info.forme == 24 then
		-- Akita-buki (shared::fuki) : sa tige, deux plans en croix derriere la feuille qui regarde vers son sens
		-- (bits 0-1) ; la feuille, un plan d'un seizieme, plus basse quand elle penche, pendante quand elle bascule
		-- (bits 2-3).
		local dir = bit32.band(m, 3)
		local tige = table.create(6, S.akitabukiTige)
		local haut = if bloc == B.tigeAkitabuki then 16 else 14
		for _, plan in { { 7.8, 0, 2, 8.2, haut, 8 }, { 5, 0, 4.8, 11, haut, 5.2 } } do
			local mn, mx = tourner(plan, dir)
			pave(groupe, coin, mn, mx, tige, bloc)
		end
		if bloc ~= B.tigeAkitabuki then
			local penche = bit32.band(bit32.rshift(m, 2), 3)
			local feuille = if penche <= 1
				then { 0, 14, 0, 16, 15, 16 }
				elseif penche == 2 then { 0, 12, 0, 16, 13, 14 }
				else { 0, 1, 8, 16, 15, 9 }
			local t = table.create(6, if penche == 3 then tuiles[3] else S.akitabukiTranche)
			t[3] = tuiles[3]
			t[4] = tuiles[3]
			local mn, mx = tourner(feuille, dir)
			pave(groupe, coin, mn, mx, t, bloc, nil, penche < 3)
		end
	elseif info.forme == 25 and bloc == B.ishikiri then
		-- Ishikiri-dai (shared::ishikiri) : un socle de neuf seiziemes, et la lame de sa scie dans le sens de son regard
		-- (bits 0-1, l'indice de DIRS4).
		pave(groupe, coin, { 0, 0, 0 }, { 1, 9 / 16, 1 }, tuiles, bloc, nil, true)
		local lame = table.create(6, S.ishikiriLame)
		if bit32.band(m, 3) < 2 then
			pave(groupe, coin, { 1 / 16, 9 / 16, 0.5 }, { 15 / 16, 1, 0.5 }, lame, bloc)
		else
			pave(groupe, coin, { 0.5, 9 / 16, 1 / 16 }, { 0.5, 1, 15 / 16 }, lame, bloc)
		end
	elseif info.forme == 25 and bloc == B.bonsho then
		-- Bonsho (shared::bonsho) : le bois qui le porte, tourne dans son sens (bits 0-1, l'indice de DIRS4), selon son
		-- accroche (bits 3-4) : au sol deux montants et une traverse ; sous un plafond une tige ; contre un mur une
		-- potence ; entre deux murs une barre. La cloche de bronze pend au milieu (elle ne se balance pas ici).
		local dir = bit32.band(m, 3)
		local pendue = bit32.band(bit32.rshift(m, 3), 3)
		local bois = table.create(6, S.kendaiPied)
		local pieces = if pendue == 0
			then { { 0, 0, 6, 2, 16, 10 }, { 14, 0, 6, 16, 16, 10 }, { 2, 13, 7, 14, 15, 9 } }
			elseif pendue == 1 then { { 7, 13, 7, 9, 16, 9 } }
			elseif pendue == 2 then { { 7, 13, 3, 9, 15, 16 } }
			else { { 7, 13, 0, 9, 15, 16 } }
		for _, p in pieces do
			local mn, mx = tourner(p, dir)
			pave(groupe, coin, mn, mx, bois, bloc, nil, true)
		end
		pave(groupe, coin, { 5 / 16, 6 / 16, 5 / 16 }, { 11 / 16, 13 / 16, 11 / 16 }, tuiles, bloc, nil, true)
		pave(groupe, coin, { 4 / 16, 4 / 16, 4 / 16 }, { 12 / 16, 6 / 16, 12 / 16 }, tuiles, bloc, nil, true)
	elseif info.forme == 25 and bloc == B.kendai then
		-- Kendai (shared::kendai) : son socle, son pied, sa tablette, et le livre ouvert dessus (bit 2), plus large
		-- qu'haut pour qui le lit (bits 0-1, l'indice de DIRS4).
		local flanc, socle = S.kendaiFlanc, S.kendaiSocle
		pave(groupe, coin, { 0, 0, 0 }, { 1, 2 / 16, 1 }, { flanc, flanc, socle, socle, flanc, flanc }, bloc, nil, true)
		pave(
			groupe,
			coin,
			{ 4 / 16, 2 / 16, 4 / 16 },
			{ 12 / 16, 13 / 16, 12 / 16 },
			table.create(6, S.kendaiPied),
			bloc,
			nil,
			true
		)
		pave(
			groupe,
			coin,
			{ 0, 13 / 16, 0 },
			{ 1, 15 / 16, 1 },
			{ flanc, flanc, S.kendaiDessus, socle, flanc, flanc },
			bloc,
			nil,
			true
		)
		if bit32.band(m, 4) ~= 0 then
			local livre = table.create(6, S.kendaiLivre)
			if bit32.band(m, 3) < 2 then
				pave(groupe, coin, { 4 / 16, 15 / 16, 1 / 16 }, { 12 / 16, 1, 15 / 16 }, livre, bloc)
			else
				pave(groupe, coin, { 1 / 16, 15 / 16, 4 / 16 }, { 15 / 16, 1, 12 / 16 }, livre, bloc)
			end
		end
	elseif info.forme == 25 and bloc == B.saru then
		-- Saru-no-koshikake (shared::saru) : une console collee a son appui (bits 0-1), grande au bit 2, avec alors un
		-- second chapeau au-dessus.
		local dir = bit32.band(m, 3)
		local boites = if bit32.band(m, 4) ~= 0
			then { { 1, 7, 6, 15, 10, 16 }, { 4, 12, 10, 12, 14, 16 } }
			else { { 3, 8, 10, 13, 10, 16 } }
		for _, b in boites do
			local mn, mx = tourner(b, dir)
			pave(groupe, coin, mn, mx, tuiles, bloc, nil, true)
		end
	elseif info.forme == 25 then
		-- Cabosse de kakao (shared::kakao) : un pave de 4 + 2 x age seiziemes de large et 5 + 2 x age de haut, colle
		-- au tronc qu'elle regarde (bits 0-1), son age aux bits 2-3 ; sa queue monte jusqu'au tronc.
		local dir = bit32.band(m, 3)
		local age = math.min(bit32.band(bit32.rshift(m, 2), 3), 2)
		local w, h = 4 + 2 * age, 5 + 2 * age
		local mn, mx = tourner({ 8 - w / 2, 12 - h, 15 - w, 8 + w / 2, 12, 15 }, dir)
		pave(groupe, coin, mn, mx, tuiles, bloc, nil, true)
		mn, mx = tourner({ 7.8, 12, 12, 8.2, 16, 16 }, dir)
		pave(groupe, coin, mn, mx, table.create(6, S.kakaoQueue), bloc)
	elseif info.forme == 26 then
		-- Tapis de haigoke (shared::haigoke) : le tapis au sol, sauf pour celui du haut, et un pan contre chaque mur
		-- qu'il touche (deux bits par cote : +x, -x, +z, -z ; 1 bas, 2 haut).
		local haut = bloc == B.tapisHaigokeHaut
		if not haut then
			pave(groupe, coin, { 0, 0, 0 }, { 1, 1 / 16, 1 }, tuiles, bloc, nil, true)
		end
		local e = 0.02
		local cotes = {
			{ { 1 - e, 0, 0 }, { 1, 1, 1 } },
			{ { 0, 0, 0 }, { e, 1, 1 } },
			{ { 0, 0, 1 - e }, { 1, 1, 1 } },
			{ { 0, 0, 0 }, { 1, 1, e } },
		}
		for k, c in cotes do
			local pan = bit32.band(bit32.rshift(m, 2 * (k - 1)), 3)
			if pan ~= 0 then
				local t = if haut then S.haigokeDessus elseif pan == 2 then S.haigokeHaut else S.haigokeBas
				pave(groupe, coin, c[1], c[2], table.create(6, t), bloc)
			end
		end
	elseif info.forme == 22 then
		-- Liane tsuta (shared::tsuta) : un seizieme d'epaisseur contre chaque face couverte, les quatre cotes (bits 0
		-- a 3 : +x, -x, +z, -z), le dessus (bit 4) et, pour le lichen hotaru, le dessous (bit 5). On la traverse.
		local e = 1 / 16
		local faces = {
			{ { 1 - e, 0, 0 }, { 1, 1, 1 } },
			{ { 0, 0, 0 }, { e, 1, 1 } },
			{ { 0, 0, 1 - e }, { 1, 1, 1 } },
			{ { 0, 0, 0 }, { 1, 1, e } },
			{ { 0, 1 - e, 0 }, { 1, 1, 1 } },
			{ { 0, 0, 0 }, { 1, e, 1 } },
		}
		local peau = table.create(6, tuiles[1])
		for k, f in faces do
			if bit32.btest(m, bit32.lshift(1, k - 1)) then
				pave(groupe, coin, f[1], f[2], peau, bloc)
			end
		end
	elseif info.forme == 15 then
		-- Futons et nattes goza (blocks::parts) : dessines le chevet vers +z, puis tournes dans leur sens (bits 0-1) ;
		-- bit 2 le chevet, bit 3 un futon en deux moities (sinon l'ancien, d'une seule case).
		local dir = bit32.band(m, 3)
		local chevet = bit32.band(m, 4) ~= 0
		local paire = bit32.band(m, 8) ~= 0
		local function piece(px: { number }, t: { number }, solide: boolean?)
			local mn, mx = tourner(px, dir)
			pave(groupe, coin, mn, mx, t, bloc, TOUR_FUTON[dir + 1], solide)
		end
		-- Un oreiller est couche en travers : ses deux bouts regardent les cotes du futon.
		local function oreiller(long: number, bout: number): { number }
			return if dir < 2 then { long, long, long, long, bout, bout } else { bout, bout, long, long, long, long }
		end
		if bloc == B.natteGoza then
			piece({ 0, 0, 0, 16, 4, 16 }, tuiles, true)
			if chevet then
				piece({ 1, 4, 10, 15, 6, 15 }, oreiller(S.oreillerPaille, S.oreillerPailleBout))
			end
		else
			local blanc = table.create(6, S.matelas)
			local makura = oreiller(S.oreiller, S.oreillerBout)
			piece({ 0, 0, 0, 16, 5, 16 }, blanc, true)
			if not paire then
				piece({ 0, 5, 0, 16, 9, 8 }, tuiles, true)
				piece({ 0, 5, 8, 16, 9, 10 }, blanc, true)
				piece({ 3, 5, 11, 13, 8, 15 }, makura)
			elseif chevet then
				piece({ 0, 5, 0, 16, 9, 5 }, tuiles, true)
				piece({ 0, 5, 5, 16, 9, 7 }, blanc, true)
				piece({ 3, 5, 9, 13, 8, 14 }, makura)
			else
				piece({ 0, 5, 0, 16, 9, 16 }, tuiles, true)
			end
		end
	elseif info.forme == 16 then
		-- Bougies rosoku : une a quatre colonnes de cire (bits 0-1 : leur nombre moins un), la meche noire ou, allumees
		-- (bit 2), une flamme qui eclaire.
		local allumee = bit32.band(m, 4) ~= 0
		for k, b in BOUGIES[bit32.band(m, 3) + 1] do
			local x, z, h = b[1] / 16, b[2] / 16, b[3] / 16
			local cire = pave(groupe, coin, { x, 0, z }, { x + 0.125, h, z + 0.125 }, tuiles, bloc)
			local bout = modele:Clone()
			bout.CanCollide = false
			bout.CanQuery = false
			if allumee then
				bout.Size = Vector3.new(0.09, 0.22, 0.09) * T
				bout.Material = Enum.Material.Neon
				bout.Color = Color3.fromRGB(255, 196, 70)
			else
				bout.Size = Vector3.new(0.04, 0.0625, 0.04) * T
				bout.Color = Color3.fromRGB(42, 36, 32)
			end
			bout.Position = coin + Vector3.new(x + 0.0625, h, z + 0.0625) * T + Vector3.new(0, bout.Size.Y / 2, 0)
			bout.Parent = groupe
			if k == 1 then
				eclairer(cire, bloc, m)
			end
		end
	elseif info.forme == 13 or info.forme == 14 then
		-- Portes (deux blocs de haut) et trappes : un panneau de trois seiziemes (blocks::boxes). Bits 2-3 le
		-- sens, bit 0 ouverte, bit 4 la charniere a droite (porte) ou la trappe en haut.
		local f = DIRS4[bit32.band(bit32.rshift(m, 2), 3) + 1]
		local ouverte = bit32.band(m, 1) == 1
		local haut = bit32.band(m, 16) ~= 0
		local mn, mx
		if info.forme == 13 or ouverte then
			local d = f
			if info.forme == 13 and ouverte then
				-- La porte ouverte tourne d'un quart vers sa charniere.
				d = if haut then { d[2], -d[1] } else { -d[2], d[1] }
			end
			mn, mx = panneau(d)
		elseif haut then
			mn, mx = { 0, 0.8125, 0 }, { 1, 1, 1 }
		else
			mn, mx = { 0, 0, 0 }, { 1, 0.1875, 1 }
		end
		pave(groupe, coin, mn, mx, tuiles, bloc, nil, true)
	elseif info.forme == 6 then
		-- Demi-blocs : en bas, en haut ; double, c'est un cube comme un autre.
		local moitie = bit32.band(m, 3)
		if moitie > 1 then
			return false
		end
		local bas = moitie * 0.5
		pave(groupe, coin, { 0, bas, 0 }, { 1, bas + 0.5, 1 }, tuiles, bloc, nil, true)
	elseif info.forme == 7 then
		-- Marches (blocks::stair_boxes) : le demi-bloc, en bas ou en haut si elles sont renversees (bit 2), et dans
		-- l'autre moitie les quarts de leur tournant : `voisins` vaut 0 droites, 1 et 2 coin rentrant a gauche et a
		-- droite, 3 et 4 coin sortant.
		local renverse = bit32.band(m, 4) ~= 0
		local lo = if renverse then 0.5 else 0
		local hi = 0.5 - lo
		local f = DIRS4[bit32.band(m, 3) + 1]
		local gauche, droite, arriere = { f[2], -f[1] }, { -f[2], f[1] }, { -f[1], -f[2] }
		local function etendue(v: number): (number, number)
			if v > 0 then
				return 0.5, 1
			elseif v < 0 then
				return 0, 0.5
			end
			return 0, 1
		end
		-- Le pave du cote `a` (une moitie), ou du coin entre `a` et `b` (un quart).
		local function part(a: { number }, b: { number })
			local x0, x1 = etendue(a[1] + b[1])
			local z0, z1 = etendue(a[2] + b[2])
			pave(groupe, coin, { x0, hi, z0 }, { x1, hi + 0.5, z1 }, tuiles, bloc, nil, true)
		end
		local nul = { 0, 0 }
		pave(groupe, coin, { 0, lo, 0 }, { 1, lo + 0.5, 1 }, tuiles, bloc, nil, true)
		if voisins == 3 then
			part(f, gauche)
		elseif voisins == 4 then
			part(f, droite)
		else
			part(f, nul)
			if voisins == 1 then
				part(arriere, gauche)
			elseif voisins == 2 then
				part(arriere, droite)
			end
		end
	elseif info.forme == 8 then
		-- Clotures : un poteau de quatre seiziemes et, vers chaque voisin relie (bits 0 a 3 de `voisins`), les deux
		-- traverses du kakine ou les cannes de la palissade de bambou, sur toute sa hauteur. On ne les saute pas :
		-- elles arretent les corps sur un bloc et demi.
		pave(groupe, coin, { 0.375, 0, 0.375 }, { 0.625, 1, 0.625 }, tuiles, bloc)
		butee(groupe, coin, { 0.375, 0, 0.375 }, { 0.625, 1.5, 0.625 })
		local bras = if bloc == B.palissade then { { 0, 16 } } else { { 6, 9 }, { 12, 15 } }
		for k = 0, 3 do
			if bit32.btest(voisins, bit32.lshift(1, k)) then
				for _, h in bras do
					local cote = if bloc == B.palissade then 6 else 7
					local mn, mx = tourner({ cote, h[1], 10, 16 - cote, h[2], 16 }, k)
					pave(groupe, coin, mn, mx, tuiles, bloc)
				end
				local mn, mx = tourner({ 6, 0, 10, 10, 24, 16 }, k)
				butee(groupe, coin, mn, mx)
			end
		end
	elseif info.forme == 27 then
		-- Murets (shared::ishi::wall_boxes) : un poteau de huit seiziemes et, vers chaque voisin relie (bits 0 a 3 de
		-- `voisins`), un mur de six seiziemes haut de quatorze ; le poteau tombe quand le muret file droit. Ils
		-- arretent les corps sur un bloc et demi.
		-- Sous un bloc plein, ses cotes montent jusqu'en haut (bit 4) ; le bloc du dessus peut forcer le poteau (bit 5).
		local liens = bit32.band(voisins, 15)
		local droit = (liens == 3 or liens == 12) and not bit32.btest(voisins, 32)
		local haut = bit32.btest(voisins, 16) and 16 or 14
		if not droit then
			pave(groupe, coin, { 0.25, 0, 0.25 }, { 0.75, 1, 0.75 }, tuiles, bloc)
			butee(groupe, coin, { 0.25, 0, 0.25 }, { 0.75, 1.5, 0.75 })
		end
		for k = 0, 3 do
			if bit32.btest(voisins, bit32.lshift(1, k)) then
				local mn, mx = tourner({ 5, 0, 8, 11, haut, 16 }, k)
				pave(groupe, coin, mn, mx, tuiles, bloc)
				mn, mx = tourner({ 5, 0, 8, 11, 24, 16 }, k)
				butee(groupe, coin, mn, mx)
			end
		end
	elseif info.forme == 9 then
		-- Cloisons : un montant de deux seiziemes et un bras vers chaque voisin relie ; seule, elle se tend d'un
		-- bord a l'autre.
		local seule = bit32.band(voisins, 15) == 0
		pave(groupe, coin, { 0.4375, 0, 0.4375 }, { 0.5625, 1, 0.5625 }, tuiles, bloc, nil, true)
		for k = 0, 3 do
			if bit32.btest(voisins, bit32.lshift(1, k)) or (seule and k < 2) then
				local mn, mx = tourner({ 7, 0, 9, 9, 16, 16 }, k)
				pave(groupe, coin, mn, mx, tuiles, bloc, nil, true)
			end
		end
	elseif info.forme == 18 then
		-- Kido : deux montants et des battants, fermes en travers de son sens (bits 2-3) ou rabattus quand il est
		-- ouvert (bit 0). Ferme, il arrete comme une cloture ; ouvert, il laisse passer.
		local dir = bit32.band(bit32.rshift(m, 2), 3)
		local ouvert = bit32.band(m, 1) == 1
		for _, pieces in { MONTANTS, if ouvert then BATTANTS_OUVERTS else BATTANTS_FERMES } do
			for _, px in pieces do
				local mn, mx = tourner(px, dir)
				pave(groupe, coin, mn, mx, tuiles, bloc)
			end
		end
		if not ouvert then
			local mn, mx = tourner({ 0, 0, 6, 16, 24, 10 }, dir)
			butee(groupe, coin, mn, mx)
		end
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
	elseif estDalle(bloc) then
		-- Enfoncee, la dalle s'abaisse : celles d'or et de fer comptent ce qui pese sur elles (quatre bits).
		local pesee = bloc == B.dalleOr or bloc == B.dalleFer
		local enfoncee = bit32.band(m, if pesee then 15 else 1) ~= 0
		local h = if enfoncee then 0.03 else 0.0625
		local t = table.create(6, if tuiles then tuiles[1] else S.plaque)
		pave(groupe, coin, { 0.0625, 0, 0.0625 }, { 0.9375, h, 0.9375 }, t, bloc)
	elseif bloc == B.bouton or bloc == B.crochet or estSceauDeBois(bloc) then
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
		-- Le sceau de bois est taille dans les planches de son essence.
		local peau = if bloc == B.crochet
			then S.crochet
			elseif bloc == B.bouton or not tuiles then S.bouton
			else tuiles[1]
		pave(groupe, coin, mn, mx, table.create(6, peau), bloc)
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
	-- Onze octets par boite : position, taille, bloc (deux octets), faces qui se voient (un bit par face), meta, voisinage.
	for i = 0, buffer.len(donnees) - 11, 11 do
		local x, y, z = buffer.readu8(donnees, i), buffer.readu8(donnees, i + 1), buffer.readu8(donnees, i + 2)
		local sx, sh, sz = buffer.readu8(donnees, i + 3), buffer.readu8(donnees, i + 4), buffer.readu8(donnees, i + 5)
		-- Le bloc sur deux octets, poids faible d'abord (l'akagane ouvrage est au-dela de 2048).
		local bloc = buffer.readu16(donnees, i + 6)
		local visibles = buffer.readu8(donnees, i + 8)
		local m = buffer.readu8(donnees, i + 9)
		local voisins = buffer.readu8(donnees, i + 10)
		local info = palette[bloc] or INCONNU
		local coin = versRoblox(bx + x, by + y, bz + z)
		if particulier(groupe, coin, bloc, m, voisins, info) then
			continue
		end
		local tuiles = Apparence.faces(bloc, m)
		local piece = modele:Clone()
		-- Le bloc, pour le bruit des pas de chaque joueur, et son etat (un four allume crepite).
		piece:SetAttribute("b", bloc)
		if m ~= 0 then
			piece:SetAttribute("m", m)
		end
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

-- Le sol attendu par le serveur sous les pieds du joueur : on lui dit des qu'il est dessine.
local solAttendu: string? = nil
local function solPret(cle: string)
	if solAttendu == cle then
		solAttendu = nil
		Geste:FireServer("sol", cle)
	end
end

-- A chaque image, on dessine des tranches pendant quelques millisecondes, pas plus : les plus proches de
-- l'oeil d'abord.
RunService.Heartbeat:Connect(function()
	if not origine or enAttente == 0 then
		return
	end
	local oeil = Workspace.CurrentCamera and Workspace.CurrentCamera.Focus.Position or Vector3.zero
	local liste = {}
	for cle, e in attente do
		local centre = versRoblox(e[1] * 16 + 8, e[3] * 16 + 8, e[2] * 16 + 8)
		table.insert(liste, { (centre - oeil).Magnitude, cle, e })
	end
	table.sort(liste, function(a, b)
		return a[1] < b[1]
	end)
	local debut = os.clock()
	for _, l in liste do
		if os.clock() - debut > 0.006 then
			break
		end
		attente[l[2]] = nil
		enAttente -= 1
		dessiner(l[3][1], l[3][2], l[3][3], l[3][4])
		solPret(l[2])
	end
end)

local Dessin = {}

-- Une tranche donnee par le serveur : des boites en texte, ou rien pour l'effacer.
function Dessin.tranche(cx: number, cz: number, sy: number, texte: string)
	local cle = `{cx},{cz},{sy}`
	if not attente[cle] then
		enAttente += 1
	end
	attente[cle] = { cx, cz, sy, texte }
end

-- Un morceau que plus personne ne voit.
function Dessin.morceauParti(cx: number, cz: number)
	local morceau = `{cx},{cz}`
	for cleTranche in parMorceau[morceau] or {} do
		effacer(cleTranche)
	end
	parMorceau[morceau] = nil
	for cle, e in attente do
		if e[1] == cx and e[2] == cz then
			attente[cle] = nil
			enAttente -= 1
		end
	end
end

-- Un autre monde, ou une autre partie : tout s'efface.
function Dessin.toutEffacer()
	for cleTranche in tranches do
		effacer(cleTranche)
	end
	parMorceau, attente, enAttente = {}, {}, 0
end

-- La forme, la couleur et l'opacite de chaque bloc, donnees par la partie.
function Dessin.palette(liste: { any })
	palette = {}
	for _, b in liste do
		palette[b[1]] = { forme = b[2], couleur = Color3.fromRGB(b[3], b[4], b[5]), opacite = b[6] / 255 }
	end
end

-- Le serveur attend que le sol sous le joueur soit la.
function Dessin.attendreLeSol(cle: string)
	solAttendu = cle
	if tranches[cle] then
		solPret(cle)
	end
end

origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
ReplicatedStorage:GetAttributeChangedSignal("EpicubeOrigine"):Connect(function()
	-- Une nouvelle origine : ce qui etait dessine n'est plus a sa place. Les tranches recues avant la
	-- premiere origine, elles, attendent encore d'etre dessinees : on les garde.
	local avant = origine
	origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
	if avant ~= nil and avant ~= origine then
		for cleTranche in tranches do
			effacer(cleTranche)
		end
		parMorceau = {}
	end
end)

return Dessin
