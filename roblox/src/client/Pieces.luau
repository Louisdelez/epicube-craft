--!strict
-- Les pieces d'un modele du jeu (creature, joueur, objet en volume) : une boite par piece, ses six faces
-- habillees de leur image, comme le jeu les dessine (lib.rs, push_box).
local ReplicatedStorage = game:GetService("ReplicatedStorage")

local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Apparence = require(Epicube:WaitForChild("Apparence"))
local T = Reglages.Bloc

local Pieces = {}

export type Piece = { partie: BasePart, c: Vector3, pivot: Vector3, rot: CFrame, l: number }

-- Faces dans l'ordre du jeu (+X, -X, +Y, -Y, +Z, -Z), et leur ombre (mesh::SHADE).
Pieces.FACES = {
	Enum.NormalId.Right,
	Enum.NormalId.Left,
	Enum.NormalId.Top,
	Enum.NormalId.Bottom,
	Enum.NormalId.Back,
	Enum.NormalId.Front,
}
Pieces.OMBRE = { 204 / 255, 204 / 255, 1, 128 / 255, 166 / 255, 166 / 255 }
local FACES, OMBRE = Pieces.FACES, Pieces.OMBRE

local function vec(t: { number }): Vector3
	return Vector3.new(t[1], t[2], t[3])
end
Pieces.vec = vec

function Pieces.construire(def: { any }, k: number, parent: Instance, planche: string?): { Piece }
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
		-- Une piece couverte par ses images est pleine : Roblox trace alors le trait d'encre autour (il ignore
		-- les pieces invisibles). Les autres (seconde couche du skin...) restent transparentes.
		partie.Transparency = if d.o == 1 then 0 else 1
		partie.Color = Color3.new(0.07, 0.05, 0.13)
		for f = 1, 6 do
			local r = d.f[f]
			local image = Apparence.faceDe(d.q or planche or "modeles", r[1], r[2], r[3], r[4], r[5], r[6])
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
		partie.Parent = parent
		-- Meme ordre que Blockbench et le jeu : z, puis y, puis x.
		local r = d.r
		local rot = CFrame.Angles(0, 0, math.rad(r[3]))
			* CFrame.Angles(0, math.rad(r[2]), 0)
			* CFrame.Angles(math.rad(r[1]), 0, 0)
		table.insert(pieces, { partie = partie, c = vec(d.c), pivot = vec(d.p), rot = rot, l = d.l })
	end
	return pieces
end

-- Un bloc du monde porte par un modele (le coffre d'un chariot...) : une boite de centre `c` et de demi-tailles
-- `h`, chaque face habillee de la tuile du bloc (lib.rs, push_cargo).
function Pieces.bloc(bloc: number, meta: number, c: { number }, h: { number }, parent: Instance): Piece?
	local tuiles = Apparence.faces(bloc, meta)
	if not tuiles then
		return nil
	end
	local partie = Instance.new("Part")
	partie.Anchored = true
	partie.CanCollide = false
	partie.CanQuery = false
	partie.CanTouch = false
	partie.CastShadow = false
	partie.Material = Enum.Material.SmoothPlastic
	partie.Size = (vec(h) * 2 * T):Max(Vector3.one * 0.02)
	partie.Color = Color3.new(0.07, 0.05, 0.13)
	for f = 1, 6 do
		local decal = Instance.new("Decal")
		decal.Face = FACES[f]
		decal.Color3 = Color3.new(OMBRE[f], OMBRE[f], OMBRE[f])
		Apparence.habiller(decal, tuiles[f])
		decal.Parent = partie
	end
	partie.Parent = parent
	return { partie = partie, c = vec(c), pivot = vec(c), rot = CFrame.identity, l = 0 }
end

return Pieces
