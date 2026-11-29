--!strict
-- L'apparence d'Epicube Craft dans Roblox : les vraies textures du jeu, pixel pour pixel.
--
-- Roblox ne repete une image sur une face que si elle tient seule dans son fichier : il faudrait une image
-- par texture, plus que Roblox n'en laisse envoyer. Les textures voyagent donc rangees dans une planche, et
-- chaque joueur les y redecoupe a son arrivee (EditableImage). Roblox lisse les textures : chaque tuile est
-- agrandie au plus proche pour garder ses pixels nets.
--
-- Si Roblox refuse (images modifiables non autorisees, memoire de l'appareil), les blocs gardent leur
-- couleur moyenne : le jeu reste jouable.
local AssetService = game:GetService("AssetService")
local RunService = game:GetService("RunService")

local Textures = require(script.Parent.Textures)
local Images = require(script.Parent.Images)

local Apparence = {}

-- Cote d'une tuile dans la planche, et agrandissement.
local TUILE = 64
local FOIS = 2
local COTE = TUILE * FOIS

local planches: { [number]: any } = {}
local faites: { [number]: any } = {}

local function planche(n: number): any
	local deja = planches[n]
	if deja ~= nil then
		return deja
	end
	local id = Images.planches[n] or 0
	local source = if id ~= 0
		then Content.fromAssetId(id)
		elseif RunService:IsStudio() then Content.fromUri("rbxasset://textures/epicube/planche-" .. n .. ".png")
		else nil
	local image: any = false
	if source then
		local ok, lue = pcall(function()
			return AssetService:CreateEditableImageAsync(source)
		end)
		if ok and lue then
			image = lue
		else
			warn("Epicube Craft : planche de textures " .. n .. " illisible :", lue)
		end
	end
	planches[n] = image
	return image
end

local function decouper(p: any, colonne: number, ligne: number): any
	local brut = p:ReadPixelsBuffer(Vector2.new(colonne * TUILE, ligne * TUILE), Vector2.new(TUILE, TUILE))
	local grand = buffer.create(COTE * COTE * 4)
	for y = 0, COTE - 1 do
		local source = (y // FOIS) * TUILE
		local cible = y * COTE
		for x = 0, COTE - 1 do
			buffer.writeu32(grand, (cible + x) * 4, buffer.readu32(brut, (source + x // FOIS) * 4))
		end
	end
	local image = AssetService:CreateEditableImage({ Size = Vector2.new(COTE, COTE) })
	image:WritePixelsBuffer(Vector2.zero, Vector2.new(COTE, COTE), grand)
	return Content.fromObject(image)
end

-- L'image d'une tuile du jeu : un Content decoupe dans sa planche, le chemin d'un fichier dans Studio, ou
-- nil (on garde alors la couleur).
function Apparence.tuile(t: number): any
	local deja = faites[t]
	if deja ~= nil then
		return if deja then deja else nil
	end
	local place = Textures.places[t]
	local resultat: any = false
	if place then
		local p = planche(place[1])
		if p then
			local ok, contenu = pcall(decouper, p, place[2], place[3])
			if ok then
				resultat = contenu
			end
		elseif RunService:IsStudio() then
			resultat = "rbxasset://textures/epicube/t" .. t .. ".png"
		end
	end
	faites[t] = resultat
	return if resultat then resultat else nil
end

-- Habille une texture de face, un autocollant ou une image d'ecran avec la tuile t.
function Apparence.habiller(objet: Instance, t: number): boolean
	local image = Apparence.tuile(t)
	if image == nil then
		return false
	end
	local ecran = objet:IsA("ImageLabel") or objet:IsA("ImageButton")
	local ok = pcall(function()
		if typeof(image) == "string" then
			if ecran then
				(objet :: any).Image = image
			else
				(objet :: any).Texture = image
			end
		elseif ecran then
			(objet :: any).ImageContent = image
		else
			(objet :: any).TextureContent = image
		end
	end)
	return ok
end

-- La tuile de chaque face d'un bloc (+X, -X, +Y, -Y, +Z, -Z), ou nil pour un bloc sans texture connue.
function Apparence.faces(bloc: number): { number }?
	local f = Textures.faces[bloc]
	if f == nil then
		return nil
	end
	if typeof(f) == "number" then
		return { f, f, f, f, f, f }
	end
	return f
end

return Apparence
