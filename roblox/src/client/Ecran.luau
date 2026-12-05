--!strict
-- Dessiner comme le jeu : les memes primitives que client/src/ui.rs, a la meme echelle. Une unite
-- d'interface vaut `s` pixels ; les panneaux ont le meme biseau, le texte la meme police a points et la
-- meme ombre, les objets les memes icones.
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local AssetService = game:GetService("AssetService")

local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Apparence = require(Epicube:WaitForChild("Apparence"))
local Textures = require(Epicube:WaitForChild("Textures"))
local Police = require(Epicube:WaitForChild("Police"))
local Objets = require(Epicube:WaitForChild("Objets"))

local Ecran = {}

export type C = { number }

-- Les couleurs du jeu (hud.rs, ui.rs, menu.rs).
Ecran.BLANC = { 1, 1, 1, 1 }
Ecran.ENCRE = { 0.07, 0.06, 0.13, 1 }
Ecran.PANNEAU = { 0.137, 0.184, 0.333, 0.97 }
Ecran.PANNEAU_CLAIR = { 0.36, 0.44, 0.68, 1 }
Ecran.PANNEAU_SOMBRE = { 0.06, 0.08, 0.17, 1 }
Ecran.CASE = { 0.086, 0.114, 0.227, 1 }
Ecran.CASE_VIVE = { 0.24, 0.31, 0.53, 1 }
Ecran.TITRE = { 1, 0.9, 0.6, 1 }

-- L'echelle du jeu (Settings::fit) : un entier, d'apres la hauteur utile de l'ecran.
function Ecran.echelle(taille: Vector2): number
	-- La taille de l'interface choisie dans les reglages, ou celle qui convient a l'ecran.
	local choisie = game:GetService("Players").LocalPlayer:GetAttribute("EpicubeInterface")
	if typeof(choisie) == "number" and choisie >= 1 then
		return math.floor(choisie)
	end
	return math.max(1, math.floor(math.min(taille.Y, taille.X * 9 / 16) / 360))
end

local function couleur(c: C): Color3
	return Color3.new(c[1], c[2], c[3])
end

local function melange(a: C, b: C, k: number): C
	return { a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k, a[3] + (b[3] - a[3]) * k, a[4] }
end

function Ecran.rect(parent: Instance, x: number, y: number, l: number, h: number, c: C): Frame
	local f = Instance.new("Frame")
	f.Position = UDim2.fromOffset(math.floor(x), math.floor(y))
	f.Size = UDim2.fromOffset(math.floor(l), math.floor(h))
	f.BackgroundColor3 = couleur(c)
	f.BackgroundTransparency = 1 - (c[4] or 1)
	f.BorderSizePixel = 0
	f.Parent = parent
	return f
end

-- Panneau en relief (Ui::bevel) : un trait d'encre autour, un bord clair en haut a gauche, sombre en bas
-- a droite.
function Ecran.biseau(
	parent: Instance,
	x: number,
	y: number,
	l: number,
	h: number,
	t: number,
	fond: C,
	clair: C,
	sombre: C
): Frame
	x, y, l, h = math.floor(x), math.floor(y), math.floor(l), math.floor(h)
	local encre = { Ecran.ENCRE[1], Ecran.ENCRE[2], Ecran.ENCRE[3], fond[4] }
	local boite = Instance.new("Frame")
	boite.BackgroundTransparency = 1
	boite.Position = UDim2.fromOffset(0, 0)
	boite.Size = UDim2.fromScale(1, 1)
	boite.Parent = parent
	Ecran.rect(boite, x - t, y, l + 2 * t, h, encre)
	Ecran.rect(boite, x, y - t, l, h + 2 * t, encre)
	Ecran.rect(boite, x, y, l, h, fond)
	Ecran.rect(boite, x, y, l, t, melange(fond, clair, 0.7))
	Ecran.rect(boite, x, y + t, t, h - 2 * t, melange(fond, clair, 0.35))
	Ecran.rect(boite, x, y + h - t, l, t, melange(fond, sombre, 0.7))
	Ecran.rect(boite, x + l - t, y + t, t, h - 2 * t, melange(fond, sombre, 0.35))
	return boite
end

-- La police : une image par lettre, faite ici a partir de ses points.
local lettres: { [number]: any } = {}
local function lettre(code: number): any
	local deja = lettres[code]
	if deja ~= nil then
		return deja or nil
	end
	local l = Police.lettres[code] or Police.lettres[63]
	local res: any = false
	if l and l[1] > 0 then
		local ok, image = pcall(function()
			local w, h = l[1], l[2]
			local pixels = buffer.create(w * h * 4)
			local y = 0
			for rangee in string.gmatch(l[5], "[^/]+") do
				for x = 1, #rangee do
					if string.sub(rangee, x, x) == "#" then
						buffer.writeu32(pixels, (y * w + x - 1) * 4, 0xFFFFFFFF)
					end
				end
				y += 1
			end
			local e = AssetService:CreateEditableImage({ Size = Vector2.new(w, h) })
			e:WritePixelsBuffer(Vector2.zero, Vector2.new(w, h), pixels)
			return Content.fromObject(e)
		end)
		if ok then
			res = image
		end
	end
	lettres[code] = res
	return res or nil
end

local function avance(code: number): number
	local l = Police.lettres[code] or Police.lettres[63]
	return if l then l[4] else 4
end

-- Points de police par unite d'interface : toujours un nombre entier de pixels (Ui::font_k).
local function k(s: number): number
	return math.max(1, math.floor(s + 0.5))
end

function Ecran.largeur(texte: string, s: number): number
	local total = 0
	for _, code in utf8.codes(texte) do
		total += avance(code)
	end
	return total * k(s)
end

local function lettres_(parent: Instance, x: number, y: number, kk: number, texte: string, c: C)
	local plume = x
	for _, code in utf8.codes(texte) do
		local l = Police.lettres[code] or Police.lettres[63]
		if l and code ~= 32 then
			local image = lettre(code)
			if image then
				local i = Instance.new("ImageLabel")
				i.BackgroundTransparency = 1
				i.ResampleMode = Enum.ResamplerMode.Pixelated
				i.ImageContent = image
				i.ImageColor3 = couleur(c)
				i.ImageTransparency = 1 - (c[4] or 1)
				i.Position = UDim2.fromOffset(math.floor(plume), math.floor(y + l[3] * kk))
				i.Size = UDim2.fromOffset(l[1] * kk, l[2] * kk)
				i.Parent = parent
			end
		end
		plume += avance(code) * kk
	end
end

-- Du texte, avec son ombre d'un point en bas a droite (Ui::text). `y` est le haut d'une ligne de 8 unites.
function Ecran.texte(parent: Instance, x: number, y: number, s: number, texte: string, c: C): Frame
	local kk = k(s)
	local boite = Instance.new("Frame")
	boite.BackgroundTransparency = 1
	boite.Size = UDim2.fromScale(1, 1)
	boite.Parent = parent
	x, y = math.floor(x), math.floor(y + (8 * s - Police.hauteur * kk) / 2)
	lettres_(boite, x + kk, y + kk, kk, texte, { c[1] * 0.22, c[2] * 0.22, c[3] * 0.24, c[4] or 1 })
	lettres_(boite, x, y, kk, texte, c)
	return boite
end

-- Un titre (Ui::title) : grandes lettres, ombre d'`ombre` pixels.
function Ecran.titre(parent: Instance, x: number, y: number, s: number, ombre: number, texte: string, c: C): Frame
	local kk = k(s)
	local boite = Instance.new("Frame")
	boite.BackgroundTransparency = 1
	boite.Size = UDim2.fromScale(1, 1)
	boite.Parent = parent
	x, y = math.floor(x), math.floor(y + (8 * s - Police.hauteur * kk) / 2)
	ombre = math.max(1, math.floor(ombre + 0.5))
	lettres_(boite, x + ombre, y + ombre, kk, texte, { c[1] * 0.22, c[2] * 0.22, c[3] * 0.24, c[4] or 1 })
	lettres_(boite, x, y, kk, texte, c)
	return boite
end

-- Un disque en marches (Ui::disc), comme le grand soleil rouge des menus.
function Ecran.disque(parent: Instance, cx: number, cy: number, rayon: number, pas: number, c: C)
	local n = math.floor(rayon / pas)
	for j = -n, n - 1 do
		local y = (j + 0.5) * pas
		local demi = math.floor(math.sqrt(math.max(rayon * rayon - y * y, 0)) / pas + 0.5) * pas
		Ecran.rect(parent, cx - demi, cy + j * pas, demi * 2, pas, c)
	end
end

-- Un bouton que Roblox ne laisse pas utiliser (menu.rs, partie privee) : gris, sans effet.
function Ecran.grise(parent: Instance, x: number, y: number, l: number, h: number, s: number, texte: string)
	Ecran.biseau(parent, x, y, l, h, s, { 0.2, 0.2, 0.24, 1 }, { 0.3, 0.3, 0.36, 1 }, { 0.1, 0.1, 0.12, 1 })
	Ecran.texte(
		parent,
		x + math.floor((l - Ecran.largeur(texte, s)) / 2),
		y + math.floor((h - 8 * s) / 2),
		s,
		texte,
		{ 0.72, 0.74, 0.8, 1 }
	)
end

local function image(
	parent: Instance,
	x: number,
	y: number,
	l: number,
	h: number,
	tuile: number?,
	teinte: C?
): ImageLabel?
	if not tuile then
		return nil
	end
	local i = Instance.new("ImageLabel")
	i.BackgroundTransparency = 1
	i.ResampleMode = Enum.ResamplerMode.Pixelated
	i.Position = UDim2.fromOffset(math.floor(x), math.floor(y))
	i.Size = UDim2.fromOffset(math.floor(l), math.floor(h))
	if teinte then
		i.ImageColor3 = couleur(teinte)
	end
	i.Parent = parent
	if not Apparence.habiller(i, tuile) then
		i:Destroy()
		return nil
	end
	return i
end

-- L'icone d'un objet (Ui::icon) : un petit cube pour un bloc plein, sa tuile sinon.
function Ecran.icone(parent: Instance, x: number, y: number, taille: number, id: number, teinte: C?): ImageLabel?
	local ema = Objets.ema[id]
	if ema then
		-- Un ema d'invocation : sa plaque et ses motifs, aux deux couleurs de sa creature.
		local t = teinte or { 1, 1, 1, 1 }
		local function fois(c: Color3): C
			return { c.R * t[1], c.G * t[2], c.B * t[3], t[4] }
		end
		local plaque = image(parent, x, y, taille, taille, Textures.icones[id], fois(ema[1]))
		image(parent, x, y, taille, taille, Objets.motifsEma, fois(ema[2]))
		return plaque
	end
	local tuile = Textures.icones[id]
	if not tuile and id >= 160 and id < 256 then
		-- Un bloc d'un mode livre : le dessus du bloc.
		local faces = Apparence.faces(id)
		tuile = faces and faces[3]
	end
	return image(parent, x, y, taille, taille, tuile, teinte)
end

-- Une tuile repetee sur tout l'ecran (le fond des menus : les vagues seigaiha), cases de `cote` pixels.
function Ecran.motif(parent: Instance, tuile: number, cote: number): ImageLabel?
	local i = image(parent, 0, 0, 0, 0, tuile)
	if i then
		i.Size = UDim2.fromScale(1, 1)
		i.ScaleType = Enum.ScaleType.Tile
		i.TileSize = UDim2.fromOffset(math.floor(cote), math.floor(cote))
	end
	return i
end

-- Une pile (Ui::item) : son icone, son nombre en bas a droite, sa barre d'usure, et une lueur si elle est
-- enchantee. `case` : { objet, nombre, usure, enchantements } tel que le pont l'envoie.
function Ecran.objet(parent: Instance, x: number, y: number, taille: number, case: { any })
	local id, n = case[1], case[2]
	Ecran.icone(parent, x, y, taille, id)
	local s = taille / 16
	if n > 1 then
		local t = tostring(n)
		Ecran.texte(parent, x + taille - Ecran.largeur(t, s) + s, y + taille - 8 * s, s, t, Ecran.BLANC)
	end
	local info = Objets.objets[id]
	local max = if info then info.usure else 0
	local reste = case[3]
	if max > 0 and typeof(reste) == "number" and reste < max then
		local part = reste / max
		Ecran.rect(parent, x + s, y + taille - 3 * s, taille - 2 * s, 2 * s, Ecran.ENCRE)
		Ecran.rect(
			parent,
			x + s,
			y + taille - 3 * s,
			math.ceil((taille - 2 * s) * part / s) * s,
			s,
			{ 1 - part, 0.3 + 0.6 * part, 0.2, 1 }
		)
	end
	if typeof(case[4]) == "table" and #case[4] > 0 then
		Ecran.rect(parent, x, y, taille, taille, { 0.66, 0.36, 1, 0.2 })
	end
end

-- Une icone du HUD (coeur, onigiri, cuirasse, bulle), en n'en montrant que les colonnes `de` a `de + combien`.
function Ecran.hud(parent: Instance, x: number, y: number, s: number, tuile: number, de: number, combien: number, c: C)
	local points, pixels = Textures.hud.points, Textures.hud.pixels
	local cadre = Instance.new("Frame")
	cadre.BackgroundTransparency = 1
	cadre.ClipsDescendants = true
	cadre.Position = UDim2.fromOffset(math.floor(x) + de * s, math.floor(y))
	cadre.Size = UDim2.fromOffset(combien * s, points * s)
	cadre.Parent = parent
	-- La tuile fait 64 pixels, l'icone en occupe 9 points de 7 pixels dans son coin haut-gauche.
	local cote = 64 / pixels * s
	image(cadre, -de * s, 0, cote, cote, tuile, c)
end

-- Un bouton du jeu (menu.rs) : laque vermillon, plaque doree au survol, texte centre.
function Ecran.bouton(
	parent: Instance,
	x: number,
	y: number,
	l: number,
	h: number,
	s: number,
	texte: string,
	surClic: () -> ()
): TextButton
	local zone = Instance.new("TextButton")
	zone.BackgroundTransparency = 1
	zone.Text = ""
	zone.Position = UDim2.fromOffset(math.floor(x), math.floor(y))
	zone.Size = UDim2.fromOffset(math.floor(l), math.floor(h))
	zone.Parent = parent
	local dessin: Instance? = nil
	local function peindre(dore: boolean)
		if dessin then
			dessin:Destroy()
		end
		local fond, clair =
			if dore then { 0.85, 0.65, 0.16, 1 } else { 0.72, 0.2, 0.165, 1 },
			if dore then { 1, 0.89, 0.54, 1 } else { 0.91, 0.42, 0.29, 1 }
		local b = Ecran.biseau(zone, 0, 0, l, h, s, fond, clair, { 0.3, 0.07, 0.07, 1 })
		Ecran.texte(
			b,
			math.floor((l - Ecran.largeur(texte, s)) / 2),
			math.floor((h - 8 * s) / 2),
			s,
			texte,
			Ecran.BLANC
		)
		dessin = b
	end
	peindre(false)
	zone.MouseEnter:Connect(function()
		peindre(true)
	end)
	zone.MouseLeave:Connect(function()
		peindre(false)
	end)
	zone.Activated:Connect(function()
		-- Le clic des boutons du jeu.
		local ok, Bruits = pcall(require, script.Parent:FindFirstChild("Bruits") :: ModuleScript)
		if ok then
			Bruits.jouer("clic", nil, 0.6)
		end
		surClic()
	end)
	return zone
end

-- Le logo d'une plateforme (hud.rs, platform_logo), dans un carre de 8 x 8 points : un ecran d'ordinateur,
-- un telephone, un globe, une television, ou un cube pour Roblox.
local LOGOS = {
	[1] = { { 2, 0, 4, 1 }, { 2, 7, 4, 1 }, { 2, 0, 1, 8 }, { 5, 0, 1, 8 }, { 3.5, 5.5, 1, 1 } },
	[2] = {
		{ 2, 0, 4, 1 },
		{ 2, 7, 4, 1 },
		{ 0, 2, 1, 4 },
		{ 7, 2, 1, 4 },
		{ 1, 1, 1, 1 },
		{ 6, 1, 1, 1 },
		{ 1, 6, 1, 1 },
		{ 6, 6, 1, 1 },
		{ 1, 3.5, 6, 1 },
		{ 3.5, 1, 1, 6 },
	},
	[3] = { { 0, 0, 8, 1 }, { 0, 5, 8, 1 }, { 0, 0, 1, 6 }, { 7, 0, 1, 6 }, { 1, 7, 2, 1 }, { 5, 7, 2, 1 } },
	[4] = { { 1, 1, 6, 2 }, { 1, 5, 6, 2 }, { 1, 3, 2, 2 }, { 5, 3, 2, 2 } },
	[0] = { { 0, 0, 8, 1 }, { 0, 4, 8, 1 }, { 0, 0, 1, 5 }, { 7, 0, 1, 5 }, { 3, 5, 2, 2 }, { 2, 7, 4, 1 } },
}
function Ecran.logo(parent: Instance, x: number, y: number, s: number, plateforme: number)
	for _, r in LOGOS[plateforme] or LOGOS[0] do
		Ecran.rect(parent, x + r[1] * s, y + r[2] * s, r[3] * s, r[4] * s, { 1, 1, 1, 0.95 })
	end
end

-- Le nom d'un joueur au-dessus de sa tete (hud.rs) : un bandeau sombre, le logo de sa plateforme, son nom.
function Ecran.etiquette(parent: Instance, s: number, nom: string, plateforme: number): Vector2
	local tw = Ecran.largeur(nom, s) + 11 * s
	Ecran.rect(parent, 0, 0, tw + 4 * s, 10 * s, { 0, 0, 0, 0.4 })
	Ecran.logo(parent, 2 * s, s, s, plateforme)
	Ecran.texte(parent, 13 * s, s, s, nom, Ecran.BLANC)
	return Vector2.new(tw + 4 * s, 10 * s)
end

return Ecran
