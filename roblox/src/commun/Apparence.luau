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
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")

local Textures = require(script.Parent.Textures)
local Images = require(script.Parent.Images)

local Apparence = {}

-- Cote d'une tuile dans la planche, et agrandissement.
local TUILE = 64
local FOIS = 2
local COTE = TUILE * FOIS

local planches: { [any]: any } = {}
local faites: { [number]: any } = {}

-- Une planche, par son numero, ou "modeles".
local function planche(n: any): any
	local deja = planches[n]
	if deja ~= nil then
		return deja
	end
	local id = (if n == "modeles" then Images.modeles elseif n == "objets" then Images.objets else Images.planches[n])
		or 0
	local source = if id ~= 0
		then Content.fromAssetId(id)
		elseif RunService:IsStudio() then Content.fromUri(
			"rbxasset://textures/epicube/planche-" .. tostring(n) .. ".png"
		)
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

-- Tourne une image carree d'un quart de tour dans le sens des aiguilles d'une montre, `fois` fois.
local function tourner(pixels: buffer, cote: number, fois: number): buffer
	for _ = 1, fois % 4 do
		local neuf = buffer.create(cote * cote * 4)
		for y = 0, cote - 1 do
			for x = 0, cote - 1 do
				buffer.writeu32(neuf, (y * cote + x) * 4, buffer.readu32(pixels, ((cote - 1 - x) * cote + y) * 4))
			end
		end
		pixels = neuf
	end
	return pixels
end

local function decouper(p: any, colonne: number, ligne: number, quarts: number?): any
	local brut = p:ReadPixelsBuffer(Vector2.new(colonne * TUILE, ligne * TUILE), Vector2.new(TUILE, TUILE))
	local grand = buffer.create(COTE * COTE * 4)
	for y = 0, COTE - 1 do
		local source = (y // FOIS) * TUILE
		local cible = y * COTE
		for x = 0, COTE - 1 do
			buffer.writeu32(grand, (cible + x) * 4, buffer.readu32(brut, (source + x // FOIS) * 4))
		end
	end
	if quarts and quarts % 4 ~= 0 then
		grand = tourner(grand, COTE, quarts)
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

-- Une tuile tournee de `quarts` quarts de tour (rails, bras des fils, dessus des relais : quad_r du jeu).
local tournees: { [string]: any } = {}
function Apparence.tuileTournee(t: number, quarts: number): any
	if quarts % 4 == 0 then
		return Apparence.tuile(t)
	end
	local cle = `{t},{quarts % 4}`
	local deja = tournees[cle]
	if deja ~= nil then
		return if deja then deja else nil
	end
	local place = Textures.places[t]
	local resultat: any = false
	local p = place and planche(place[1])
	if p then
		local ok, contenu = pcall(decouper, p, place[2], place[3], quarts)
		if ok then
			resultat = contenu
		end
	end
	tournees[cle] = resultat
	return if resultat then resultat else nil
end

-- Une face d'un modele, decoupee dans la planche des modeles et agrandie au plus proche ; retournee
-- comme dans le jeu. nil si la planche manque.
local morceaux: { [string]: any } = {}
function Apparence.faceDe(
	nom: string,
	x: number,
	y: number,
	l: number,
	h: number,
	retourneL: number,
	retourneH: number
): any
	local cle = `{nom},{x},{y},{l},{h},{retourneL},{retourneH}`
	local deja = morceaux[cle]
	if deja ~= nil then
		return if deja then deja else nil
	end
	local p = planche(nom)
	local resultat: any = false
	if p then
		local ok, contenu = pcall(function()
			local brut = p:ReadPixelsBuffer(Vector2.new(x, y), Vector2.new(l, h))
			local fois = math.clamp(math.floor(128 / math.max(l, h)), 1, 16)
			local L, H = l * fois, h * fois
			local grand = buffer.create(L * H * 4)
			for yy = 0, H - 1 do
				local sy = yy // fois
				if retourneH == 1 then
					sy = h - 1 - sy
				end
				for xx = 0, L - 1 do
					local sx = xx // fois
					if retourneL == 1 then
						sx = l - 1 - sx
					end
					buffer.writeu32(grand, (yy * L + xx) * 4, buffer.readu32(brut, (sy * l + sx) * 4))
				end
			end
			local image = AssetService:CreateEditableImage({ Size = Vector2.new(L, H) })
			image:WritePixelsBuffer(Vector2.zero, Vector2.new(L, H), grand)
			return Content.fromObject(image)
		end)
		if ok then
			resultat = contenu
		end
	end
	morceaux[cle] = resultat
	return if resultat then resultat else nil
end

function Apparence.face(x: number, y: number, l: number, h: number, retourneL: number, retourneH: number): any
	return Apparence.faceDe("modeles", x, y, l, h, retourneL, retourneH)
end

-- Habille une texture de face, un autocollant ou une image d'ecran avec la tuile t.
function Apparence.habiller(objet: Instance, t: number, quarts: number?): boolean
	local image = if quarts and quarts % 4 ~= 0 then Apparence.tuileTournee(t, quarts) else Apparence.tuile(t)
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

-- La tuile de chaque face d'un bloc (+X, -X, +Y, -Y, +Z, -Z) dans l'etat `meta`, ou nil pour un bloc sans
-- texture connue.
-- Les blocs des modes livres avec le jeu (a partir de 160) : le serveur note leurs tuiles (dessus, cotes,
-- dessous), une image du mode par son nom ou une texture du jeu par son numero.
local function blocDeMode(bloc: number): { number }?
	local note = ReplicatedStorage:GetAttribute("EpicubeBlocMode" .. bloc)
	if typeof(note) ~= "string" then
		return nil
	end
	local t: { number } = {}
	for morceau in string.gmatch(note, "[^|]+") do
		local n = tonumber(morceau) or Textures.modes[morceau]
		if not n or n == 0 then
			return nil
		end
		table.insert(t, n)
	end
	if #t ~= 3 then
		return nil
	end
	return { t[2], t[2], t[1], t[3], t[2], t[2] }
end

function Apparence.faces(bloc: number, meta: number?): { number }?
	if bloc >= 160 then
		return blocDeMode(bloc)
	end
	local etats = Textures.etats[bloc]
	if etats and meta and etats[meta] then
		return etats[meta]
	end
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
