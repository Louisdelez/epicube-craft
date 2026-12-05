-- Epicube Craft dans Roblox : ce qui vole et ce qui tombe, comme dans le jeu (client/src/lib.rs) : les
-- objets poses au sol (qui tombent, tournent et flottent), les projectiles (fleches, lances, kunai, boules de
-- feu), et les eclats : ceux d'un bloc qui se casse, et les etincelles d'un coup critique.
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Modeles = require(Epicube:WaitForChild("Modeles"))
local Textures = require(Epicube:WaitForChild("Textures"))
local Apparence = require(Epicube:WaitForChild("Apparence"))
local Pieces = require(script.Parent:WaitForChild("Pieces"))
local T = Reglages.Bloc
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Etat = liens:WaitForChild("Etat") :: RemoteEvent
local monde = Workspace:WaitForChild("Monde")

local dossier = Instance.new("Folder")
dossier.Name = "EpicubeEntites"
dossier.Parent = Workspace

local sonde = RaycastParams.new()
sonde.FilterType = Enum.RaycastFilterType.Include
sonde.FilterDescendantsInstances = { monde }

-- Une petite boite dont chaque face porte la tuile `tuile` (Tex::Tile du jeu).
local function boite(taille: Vector3, tuile: number?, couleur: Color3?, parent: Instance): BasePart
	local p = Instance.new("Part")
	p.Anchored = true
	p.CanCollide = false
	p.CanQuery = false
	p.CanTouch = false
	p.CastShadow = false
	p.Material = Enum.Material.SmoothPlastic
	p.Size = taille
	p.Color = couleur or Color3.new(1, 1, 1)
	if tuile then
		p.Transparency = 1
		for f = 1, 6 do
			local d = Instance.new("Decal")
			d.Face = Pieces.FACES[f]
			d.Color3 = Color3.new(Pieces.OMBRE[f], Pieces.OMBRE[f], Pieces.OMBRE[f])
			if not Apparence.habiller(d, tuile) then
				p.Transparency = 0
			end
			d.Parent = p
		end
	end
	p.Parent = parent
	return p
end

-- ---------------------------------------------------------------- les objets au sol

type Objet = {
	modele: Model,
	pieces: { Pieces.Piece }?,
	cube: BasePart?,
	pos: Vector3,
	vel: Vector3,
	age: number,
	sol: boolean,
}
local objets: { [number]: Objet } = {}

local function poserObjet(id: number, pos: Vector3, vel: Vector3, item: number)
	if objets[id] then
		objets[id].modele:Destroy()
	end
	local modele = Instance.new("Model")
	modele.Parent = dossier
	local o: Objet = { modele = modele, pos = pos, vel = vel, age = 0, sol = false }
	local def = Modeles.objets[item]
	if def then
		-- Un objet : son modele en volume, au tiers de sa taille.
		o.pieces = Pieces.construire(def, 0.34, modele, "objets")
	else
		-- Un bloc : un petit cube a sa texture.
		local faces = Apparence.faces(item)
		local tuile = if faces then faces[5] else Textures.icones[item]
		o.cube = boite(Vector3.one * 0.28 * T, tuile, nil, modele)
	end
	objets[id] = o
end

-- La chute du jeu (physics::step_drop) : 22 blocs/s de pesanteur, 40 au plus, un frottement au sol.
local function tomber(o: Objet, dt: number)
	local v = o.vel
	v = Vector3.new(v.X, math.max(v.Y - 22 * T * dt, -40 * T), v.Z)
	local pas = v * dt
	local touche = Workspace:Raycast(o.pos + Vector3.new(0, 0.1, 0), pas - Vector3.new(0, 0.1, 0), sonde)
	if touche then
		o.pos = touche.Position + touche.Normal * 0.05
		if touche.Normal.Y > 0.5 then
			v = Vector3.new(v.X, 0, v.Z)
			o.sol = true
		else
			v = Vector3.new(0, v.Y, 0)
		end
	else
		o.pos += pas
		o.sol = false
	end
	local k = if o.sol then math.max(1 - 8 * dt, 0) else math.max(1 - 0.5 * dt, 0)
	o.vel = Vector3.new(v.X * k, v.Y, v.Z * k)
end

-- ---------------------------------------------------------------- les projectiles

type Tir = { partie: BasePart, pos: Vector3, vel: Vector3, genre: number, plantee: boolean? }
local tirs: { [number]: Tir } = {}

local function lancer(id: number, pos: Vector3, vel: Vector3, genre: number)
	-- La balle de la sazae-oni : le serveur redit sa course a chaque tick, elle garde sa piece.
	if tirs[id] and genre == 15 then
		tirs[id].pos, tirs[id].vel = pos, vel
		return
	end
	-- Une fleche ou une lance qui se plante (le bit 128) : elle se fige la ou elle est.
	if genre >= 128 then
		local t = tirs[id]
		if t then
			t.pos, t.plantee = pos, true
		end
		return
	end
	if tirs[id] then
		tirs[id].partie:Destroy()
	end
	-- Fleche, boule de feu, lance (longue hampe de bois) ou kunai (courte lame sombre).
	local taille, couleur = Vector3.new(0.03, 0.03, 0.3), Color3.fromRGB(200, 190, 170)
	if genre == 1 then
		taille, couleur = Vector3.new(0.22, 0.22, 0.22), Color3.fromRGB(255, 150, 40)
	elseif genre == 2 then
		taille, couleur = Vector3.new(0.04, 0.04, 0.75), Color3.fromRGB(150, 104, 64)
	elseif genre == 3 then
		taille, couleur = Vector3.new(0.06, 0.02, 0.16), Color3.fromRGB(70, 70, 84)
	elseif genre == 11 or genre == 12 then
		-- Le kazedama, la rafale du kamaitachi : une boule de vent pale.
		local r = if genre == 11 then 0.14 else 0.2
		taille, couleur = Vector3.new(r, r, r), Color3.fromRGB(200, 236, 248)
	elseif genre == 13 then
		-- La boule de feu de l'okubi : un gros brasier.
		taille, couleur = Vector3.new(0.5, 0.5, 0.5), Color3.fromRGB(236, 92, 30)
	elseif genre == 14 then
		-- La boule du Ryujin : une sphere de souffle violet.
		taille, couleur = Vector3.new(0.45, 0.45, 0.45), Color3.fromRGB(150, 60, 210)
	elseif genre == 15 then
		-- La balle de la sazae-oni : une petite perle nacree.
		taille, couleur = Vector3.new(0.16, 0.16, 0.16), Color3.fromRGB(236, 226, 250)
	elseif genre == 16 or genre == 17 then
		-- Le crane d'Orochi : noir, ou bleu (celui qui brise tout).
		taille = Vector3.new(0.16, 0.16, 0.16)
		couleur = if genre == 16 then Color3.fromRGB(46, 40, 44) else Color3.fromRGB(120, 170, 236)
	end
	local partie = boite(taille * 2 * T, nil, couleur, dossier)
	if genre == 1 or genre == 13 or genre == 14 or genre == 15 then
		partie.Material = Enum.Material.Neon
	end
	tirs[id] = { partie = partie, pos = pos, vel = vel, genre = genre }
end

-- ---------------------------------------------------------------- les eclats

type Eclat = { partie: BasePart, pos: Vector3, vel: Vector3, vie: number }
local eclats: { Eclat } = {}

local function eclater(
	centre: Vector3,
	tuile: number,
	n: number,
	ecart: number,
	elan: number,
	montee: number,
	vie: number
)
	for _ = 1, n do
		local off = Vector3.new(math.random() - 0.5, math.random() - 0.5, math.random() - 0.5)
		local partie = boite(Vector3.one * 0.09 * T, tuile, nil, dossier)
		table.insert(eclats, {
			partie = partie,
			pos = centre + off * ecart * T,
			vel = (off * elan + Vector3.new(0, montee + math.random() * 2.5, 0)) * T,
			vie = vie + math.random() * 0.5,
		})
	end
end

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any, c: any, d: any)
	if quoi == "objet" then
		poserObjet(a, b, c, d)
	elseif quoi == "objetParti" then
		local o = objets[a]
		if o then
			o.modele:Destroy()
			objets[a] = nil
		end
	elseif quoi == "tir" then
		lancer(a, b, c, d)
	elseif quoi == "tirFini" then
		local t = tirs[a]
		if t then
			t.partie:Destroy()
			tirs[a] = nil
		end
	elseif quoi == "son" and a == "bloc" and typeof(b) == "Vector3" then
		-- Un bloc qui disparait projette des eclats de sa texture (pas un liquide).
		local ancien, nouveau = c, d
		local faces = Apparence.faces(ancien)
		local camera = Workspace.CurrentCamera
		if
			nouveau == 0
			and faces
			and ancien ~= 8
			and ancien ~= 9
			and camera
			and (camera.CFrame.Position - b).Magnitude < 32 * T
		then
			eclater(b, faces[5], 12, 0.8, 3, 1.5, 0.4)
		end
	elseif quoi == "son" and a == "frappe" and c == 1 and typeof(b) == "Vector3" then
		-- Coup critique : une gerbe d'etincelles.
		eclater(b + Vector3.new(0, 1 * T, 0), Textures.soleil, 14, 0.6, 4, 2, 0.35)
	end
end)

RunService.RenderStepped:Connect(function(dt)
	local parties, reperes = {}, {}
	for _, o in objets do
		o.age += dt
		tomber(o, dt)
		-- L'objet flotte un peu au-dessus du sol et tourne sur lui-meme.
		local flotte = (0.2 + math.sin(o.age * 2.5) * 0.06) * T
		local repere = CFrame.new(o.pos + Vector3.new(0, flotte, 0)) * CFrame.Angles(0, o.age * 1.5, 0)
		if o.cube then
			table.insert(parties, o.cube)
			table.insert(reperes, repere)
		elseif o.pieces then
			local base = repere * CFrame.new(0, 0.05 * T, 0)
			for _, p in o.pieces do
				local centre = p.pivot + p.rot:VectorToWorldSpace(p.c - p.pivot)
				table.insert(parties, p.partie)
				table.insert(reperes, base * CFrame.new(centre * 0.34 * T) * p.rot)
			end
		end
	end
	for _, t in tirs do
		if t.plantee then
			-- Plantee : elle ne bouge plus.
		elseif t.genre == 1 or t.genre == 13 or t.genre == 14 then
			-- Les boules du wanyudo, de l'okubi et du Ryujin prennent de l'elan, comme dans le jeu.
			local m = t.vel.Magnitude
			if m > 0 then
				t.vel = (t.vel + t.vel / m * 2 * T * dt * 20) * 0.95 ^ (dt * 20)
			end
		elseif t.genre == 16 or t.genre == 17 then
			-- Les cranes d'Orochi aussi (le bleu perd 27 % par tick).
			local m = t.vel.Magnitude
			if m > 0 then
				t.vel = (t.vel + t.vel / m * 2 * T * dt * 20) * (if t.genre == 16 then 0.95 else 0.73) ^ (dt * 20)
			end
		elseif t.genre ~= 1 and t.genre ~= 11 and t.genre ~= 12 and t.genre ~= 15 then
			t.vel -= Vector3.new(0, 20 * T * dt, 0)
		end
		if not t.plantee then
			t.pos += t.vel * dt
		end
		table.insert(parties, t.partie)
		table.insert(reperes, CFrame.new(t.pos) * CFrame.Angles(0, math.atan2(t.vel.X, t.vel.Z), 0))
	end
	for i = #eclats, 1, -1 do
		local e = eclats[i]
		e.vie -= dt
		if e.vie <= 0 then
			e.partie:Destroy()
			table.remove(eclats, i)
		else
			e.vel -= Vector3.new(0, 18 * T * dt, 0)
			e.pos += e.vel * dt
			table.insert(parties, e.partie)
			table.insert(reperes, CFrame.new(e.pos) * CFrame.Angles(0, e.vie * 7, 0))
		end
	end
	if #parties > 0 then
		Workspace:BulkMoveTo(parties, reperes, Enum.BulkMoveMode.FireCFrameChanged)
	end
end)
