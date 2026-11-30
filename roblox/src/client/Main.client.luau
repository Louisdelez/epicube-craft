--!strict
-- L'objet tenu en main, en bas a droite de l'ecran, quand on voit par ses propres yeux (client/src/lib.rs,
-- « Objet tenu en main ») : il suit le coup de bras, s'abaisse quand on en change ou que l'arme revient en
-- garde, traine un peu derriere le regard, se balance en marchant ; l'arc recule en se tendant, le bouclier
-- vient devant. La main vide montre son bras.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local moi = Players.LocalPlayer
local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Modeles = require(Epicube:WaitForChild("Modeles"))
local Objets = require(Epicube:WaitForChild("Objets"))
local Apparence = require(Epicube:WaitForChild("Apparence"))
local Pieces = require(script.Parent:WaitForChild("Pieces"))
local Partage = require(script.Parent:WaitForChild("Partage"))
local T = Reglages.Bloc

-- Duree d'un coup de bras (lib.rs, SWING).
local SWING = 0.3
local PI = math.pi

local dossier = Instance.new("Folder")
dossier.Name = "EpicubeMain"

local function rx(a: number): CFrame
	return CFrame.Angles(a, 0, 0)
end
local function ry(a: number): CFrame
	return CFrame.Angles(0, a, 0)
end
local function rz(a: number): CFrame
	return CFrame.Angles(0, 0, a)
end
-- items3d::Pose::hand : z, puis x, puis y, en degres.
local function r(x: number, y: number, z: number): CFrame
	return rz(math.rad(z)) * rx(math.rad(x)) * ry(math.rad(y))
end
local TENU_OUTIL = r(20, -104, 6)
local TENU_CHOSE = r(-12, 205, 0)

-- Ce qui est montre : un modele d'objet, un cube de bloc, ou le bras.
type Montre = { genre: string, pieces: { Pieces.Piece }, taille: number, pose: CFrame, monte: number }
local montre: Montre? = nil
local montreId = -1

local function vider()
	if montre then
		for _, p in montre.pieces do
			p.partie:Destroy()
		end
	end
	montre = nil
end

-- Une boite seule, faces dans l'ordre du jeu (+X, -X, +Y, -Y, +Z, -Z).
local function boite(taille: Vector3, faces: { any }, planche: string?, d: { any }?): Pieces.Piece
	local def = {
		c = { 0, 0, 0 },
		p = { 0, 0, 0 },
		r = { 0, 0, 0 },
		h = { taille.X, taille.Y, taille.Z },
		o = if d then d.o else 1,
		f = faces,
	}
	return Pieces.construire({ def }, 1, dossier, planche)[1]
end

-- Le jeu tient les modeles dans un repere retourne (droite, haut, avant) : la geometrie est la meme, mais
-- la face +X du modele tombe la ou Roblox met la face -X. On echange donc ces deux faces.
local function retourner(pieces: { Pieces.Piece })
	for _, p in pieces do
		for _, x in p.partie:GetChildren() do
			if x:IsA("Decal") then
				if x.Face == Enum.NormalId.Right then
					x.Face = Enum.NormalId.Left
				elseif x.Face == Enum.NormalId.Left then
					x.Face = Enum.NormalId.Right
				end
			end
		end
	end
end

local function construire(id: number)
	vider()
	montreId = id
	if id == 0 then
		-- La main vide : le bras droit du skin, ses deux couches (lib.rs : parts 2 et 8).
		local pieces = {}
		for _, k in { { 3, 0 }, { 9, 0.006 } } do
			local d = Modeles.joueur[k[1]]
			local g = k[2]
			table.insert(pieces, boite(Vector3.new(0.055 + g, 0.2 + g, 0.055 + g), d.f, "modeles", d))
		end
		montre = { genre = "bras", pieces = pieces, taille = 1, pose = CFrame.identity, monte = 0 }
		return
	end
	local def = Modeles.objets[id]
	if def then
		-- Un vrai modele se tient comme il se doit : l'outil dresse, l'objet pose dans la paume.
		local taille, pose, monte = 0.3, TENU_CHOSE, 0.03
		if id < 256 then
			taille, pose, monte = 0.3, CFrame.identity, 0
		elseif Modeles.poses[id] == 1 then
			-- Un outil est long : on le remonte pour que la poignee reste a l'ecran.
			taille, pose, monte = 0.38, TENU_OUTIL, 0.11
		end
		local pieces = Pieces.construire(def, taille, dossier, "objets")
		retourner(pieces)
		montre = { genre = "modele", pieces = pieces, taille = taille, pose = pose, monte = monte }
		return
	end
	-- Un bloc plein : un petit cube habille de son icone (items::icon, sa face +Z).
	local faces = Apparence.faces(id)
	if faces then
		local tuile = Apparence.tuile(faces[5])
		local partie = Instance.new("Part")
		partie.Anchored = true
		partie.CanCollide = false
		partie.CanQuery = false
		partie.CanTouch = false
		partie.CastShadow = false
		partie.Material = Enum.Material.SmoothPlastic
		partie.Size = Vector3.one * 0.2 * T
		partie.Color = Color3.fromRGB(150, 140, 160)
		partie.Parent = dossier
		local p: Pieces.Piece =
			{ partie = partie, c = Vector3.zero, pivot = Vector3.zero, rot = CFrame.identity, l = 0 }
		if tuile then
			for f = 1, 6 do
				local decal = Instance.new("Decal")
				decal.Face = Pieces.FACES[f]
				decal.Color3 = Color3.new(Pieces.OMBRE[f], Pieces.OMBRE[f], Pieces.OMBRE[f])
				decal.TextureContent = tuile
				decal.Parent = p.partie
			end
		end
		montre = { genre = "cube", pieces = { p }, taille = 1, pose = CFrame.identity, monte = 0 }
	end
end

-- Ce qui bouge d'une image a l'autre.
local swing = 0
local coups = moi:GetAttribute("EpicubeCoup") or 0
local equip = 0
local montreTenu = 0
local gardeK = 0
local lacetTraine, tangageTraine = 0, 0
local horloge = 0

local function angle(a: number): number
	return (a + PI) % (2 * PI) - PI
end

local function visible(): boolean
	return Partage.vue == 0
		and ReplicatedStorage:GetAttribute("EpicubeOrigine") ~= nil
		and moi:GetAttribute("EpicubeMenu") ~= true
		and moi:GetAttribute("EpicubeOptions") ~= true
		and moi:GetAttribute("EpicubeEcranMod") ~= true
		and (moi:GetAttribute("EpicubeVie") or 20) > 0
		and moi:GetAttribute("EpicubeMode") ~= 3
end

local function placer(p: Pieces.Piece, cf: CFrame)
	p.partie.CFrame = cf
end

local function image(dt: number)
	horloge += dt
	swing = math.max(swing - dt, 0)
	local n = moi:GetAttribute("EpicubeCoup") or 0
	if n ~= coups then
		coups = n
		swing = SWING
	end
	local camera = Workspace.CurrentCamera
	if not camera then
		return
	end
	local cam = camera.CFrame
	local regard = cam.LookVector
	local lacet, tangage = math.atan2(regard.X, regard.Z), math.asin(math.clamp(regard.Y, -1, 1))
	-- La main suit le regard avec un temps de retard.
	local k = 1 - 0.5 ^ (dt * 20)
	lacetTraine = angle(lacetTraine + angle(lacet - lacetTraine) * k)
	tangageTraine += (tangage - tangageTraine) * k
	gardeK += ((if moi:GetAttribute("EpicubeGarde") == true then 1 else 0) - gardeK) * math.min(dt * 12, 1)
	-- L'objet tenu s'abaisse quand on en change, et pendant que l'arme revient en garde.
	local tenu = Partage.enMain
	local cadence = Objets.cadence[tenu] or 4
	local pret = math.clamp(Partage.depuisCoup * cadence, 0, 1)
	local veut = if tenu == montreTenu then pret * pret * pret else 0
	equip += math.clamp(veut - equip, -8 * dt, 8 * dt)
	if equip < 0.1 then
		montreTenu = tenu
	end

	if not visible() then
		dossier.Parent = nil
		return
	end
	if montreTenu ~= montreId then
		construire(montreTenu)
	end
	local m = montre
	if not m then
		dossier.Parent = nil
		return
	end
	dossier.Parent = camera

	local p = if swing > 0 then 1 - swing / SWING else 0
	local g, f = math.sin(math.sqrt(p) * PI), math.sin(p * p * PI)
	-- Repere de la camera : droite, haut, arriere (les colonnes de son CFrame).
	local droite, haut, dir = cam.RightVector, cam.UpVector, regard
	local tourne = cam.Rotation
	local function versCam(v: Vector3): Vector3
		return tourne:VectorToWorldSpace(v)
	end
	-- Le coup : la main part vers le centre, plonge, et l'objet bascule vers l'avant.
	local rot = ry(math.rad(45 - 20 * f)) * rz(math.rad(-20 * g)) * rx(math.rad(-80 * g)) * ry(math.rad(-45))
	local tour = tourne * rot * tourne:Inverse()
	local balance, marche = Partage.balance, Partage.marche
	local bobx = math.sin(balance) * 0.012 * marche
	local boby = math.abs(math.sin(balance * 2)) * 0.012 * marche
	local tension = Partage.tension
	local tire = 0
	if tension > 0 then
		local t = math.clamp(tension, 0, 1)
		tire = (t * t + 2 * t) / 3
	end
	local tremble = if tire > 0.9 then math.sin(horloge * 45) * 0.004 else 0
	local tx = math.clamp(angle(lacet - lacetTraine), -0.6, 0.6) * 0.07
	local ty = math.clamp(tangage - tangageTraine, -0.6, 0.6) * 0.07
	local ecart = Vector3.new(
		0.36 + bobx - 0.26 * g - 0.16 * gardeK - 0.1 * tire + tx,
		-0.3
			- boby
			+ 0.13 * math.sin(math.sqrt(p) * 2 * PI)
			- 0.36 * (1 - equip)
			+ 0.08 * gardeK
			+ 0.03 * tire
			+ tremble
			- ty,
		-0.52 - 0.13 * math.sin(p * PI) + 0.08 * tire
	)
	local origine = cam.Position + versCam(ecart) * T

	if m.genre == "bras" then
		-- Le bras est une boite haute : son epaule vient vers nous, sa main pointe devant, le dos de la main en haut.
		local base = ry(0.4) * rx(0.6)
		local axes = tourne * rot * base
		local a0, a1, a2 = axes.RightVector, axes.UpVector, -axes.LookVector
		local la = origine + (-haut * 0.1 + droite * 0.06) * T
		local bras = CFrame.fromMatrix(la, -a0, a2, a1)
		for _, piece in m.pieces do
			placer(piece, bras)
		end
		return
	end
	-- Legerement tourne vers l'interieur pour donner du volume.
	local r2 = (droite + dir * 0.45).Unit
	local f2 = (dir - droite * 0.45).Unit
	local o = origine + haut * m.monte * T
	-- La base du jeu (r2, haut, f2) est retournee : c'est la base droite (-r2, haut, f2) suivie du miroir
	-- qui change x en -x. Un centre passe par le miroir ; une piece garde la forme du jeu en tournant par
	-- la rotation « miroir de part et d'autre », et ses faces ±X ont ete echangees (retourner).
	local tenue = tour * CFrame.fromMatrix(Vector3.zero, -r2, haut, f2)
	local function miroir(v: Vector3): Vector3
		return Vector3.new(-v.X, v.Y, v.Z)
	end
	for _, piece in m.pieces do
		local centre = piece.pivot + piece.rot:VectorToWorldSpace(piece.c - piece.pivot)
		local monde = tenue:VectorToWorldSpace(miroir(m.pose:VectorToWorldSpace(centre * m.taille)))
		local q = m.pose * piece.rot
		local m2 = CFrame.fromMatrix(Vector3.zero, -miroir(q.RightVector), miroir(q.UpVector), miroir(-q.LookVector))
		placer(piece, CFrame.new(o + monde * T) * tenue * m2)
	end
end

RunService:BindToRenderStep("EpicubeMain", Enum.RenderPriority.Camera.Value + 2, image)
