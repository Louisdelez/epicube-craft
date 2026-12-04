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

-- Ce que les images modifiables occupent deja : Roblox en limite la memoire selon l'appareil. Au premier
-- refus, on dit ou l'on en etait.
local nombre, octets, signale = 0, 0, false
local function compter(taille: Vector2)
	nombre += 1
	octets += taille.X * taille.Y * 4
end
local function refus(quoi: string, err: any)
	if not signale then
		signale = true
		warn(
			`Epicube Craft : {quoi} refusee par Roblox apres {nombre} images ({math.floor(octets / 1048576)} Mo) :`,
			err
		)
	end
end
function Apparence.memoire(): (number, number)
	return nombre, octets
end

-- Une planche, par son numero, ou "modeles" : ses pixels, lus une fois puis gardes dans la memoire du
-- script. L'image modifiable qui a servi a la lire est aussitot rendue : Roblox compte ces images dans
-- un budget de memoire limite, que les tuiles decoupees doivent avoir pour elles.
type Planche = { pixels: buffer, largeur: number }
local enCours: { [any]: boolean } = {}
local function planche(n: any): Planche?
	while enCours[n] do
		task.wait()
	end
	local deja = planches[n]
	if deja ~= nil then
		return if deja then deja else nil
	end
	local id = (
		if n == "modeles"
			then Images.modeles
			elseif n == "modeles2" then Images.modeles2
			elseif n == "modeles3" then Images.modeles3
			elseif n == "modeles4" then Images.modeles4
			elseif n == "modeles5" then Images.modeles5
			elseif n == "modeles6" then Images.modeles6
			elseif n == "modeles7" then Images.modeles7
			elseif n == "objets" then Images.objets
			elseif n == "objets2" then Images.objets2
			elseif n == "objets3" then Images.objets3
			else Images.planches[n]
	) or 0
	local source = if id ~= 0
		then Content.fromAssetId(id)
		elseif RunService:IsStudio() then Content.fromUri(
			"rbxasset://textures/epicube/planche-" .. tostring(n) .. ".png"
		)
		else nil
	local lue: any = false
	if source then
		enCours[n] = true
		local ok, res = pcall(function()
			local image = AssetService:CreateEditableImageAsync(source)
			local taille = image.Size
			local pixels = image:ReadPixelsBuffer(Vector2.zero, taille)
			image:Destroy()
			return { pixels = pixels, largeur = taille.X }
		end)
		enCours[n] = nil
		if ok and res then
			lue = res
		else
			refus("planche " .. tostring(n), res)
		end
	end
	planches[n] = lue
	return if lue then lue else nil
end

-- Un rectangle de pixels d'une planche.
local function lire(p: Planche, x: number, y: number, l: number, h: number): buffer
	local brut = buffer.create(l * h * 4)
	for ligne = 0, h - 1 do
		buffer.copy(brut, ligne * l * 4, p.pixels, ((y + ligne) * p.largeur + x) * 4, l * 4)
	end
	return brut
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

local function decouper(p: Planche, colonne: number, ligne: number, quarts: number?): any
	local brut = lire(p, colonne * TUILE, ligne * TUILE, TUILE, TUILE)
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
	compter(image.Size)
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
			else
				refus("tuile " .. t, contenu)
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
			local brut = lire(p :: Planche, x, y, l, h)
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
			compter(image.Size)
			image:WritePixelsBuffer(Vector2.zero, Vector2.new(L, H), grand)
			return Content.fromObject(image)
		end)
		if ok then
			resultat = contenu
		else
			refus("face de modele", contenu)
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
	-- Les blocs des modes vont de 160 a 255 ; au-dela de 2048, ce sont de nouveau ceux du jeu (akagane, teintures).
	if bloc >= 160 and bloc <= 255 then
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
