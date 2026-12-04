--!strict
-- Les sons du jeu dans Roblox (client/src/audio.rs et sounds.rs) : memes bruitages, memes ambiances, memes
-- musiques. Les bruitages sont des morceaux d'un seul fichier (voir l'outil `ecrire_les_sons_roblox`) :
-- Roblox n'en joue que la partie demandee.
local Debris = game:GetService("Debris")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local SoundService = game:GetService("SoundService")
local Workspace = game:GetService("Workspace")

local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Sons = require(Epicube:WaitForChild("Sons"))
local Images = require(Epicube:WaitForChild("Images"))
local Reglages = require(Epicube:WaitForChild("Reglages"))
local T = Reglages.Bloc

local Bruits = {}

-- Portee d'un bruitage, en blocs (audio::RANGE).
Bruits.PORTEE = 24

local function adresse(fichier: string, id: number): string?
	if id ~= 0 then
		return "rbxassetid://" .. id
	end
	return if RunService:IsStudio() then "rbxasset://sounds/epicube/" .. fichier else nil
end

local bruitages = adresse("bruitages.wav", Images.sons.bruitages)

-- Les volumes choisis dans les reglages (general, puis par famille), comme dans le jeu.
local moi = game:GetService("Players").LocalPlayer
local function volumeDe(famille: string, defaut: number): number
	local general = moi:GetAttribute("EpicubeVolGeneral")
	local v = moi:GetAttribute(famille)
	return (if typeof(general) == "number" then general else 1) * (if typeof(v) == "number" then v else defaut)
end

-- Un bruitage, par son nom (« casse_bois »...) : une de ses variantes au hasard. `ou` : la place du son dans
-- le monde (unites Roblox), ou nil pour un son de l'interface ou du joueur lui-meme.
function Bruits.jouer(nom: string, ou: Vector3?, volume: number?, hauteur: number?, portee: number?)
	local variantes = Sons.bruitages[nom]
	if not variantes or not bruitages then
		return
	end
	local morceau = variantes[math.random(#variantes)]
	local vitesse = hauteur or 1
	local son = Instance.new("Sound")
	son.SoundId = bruitages
	son.Volume = (volume or 1) * 0.8 * volumeDe("EpicubeVolBruitages", 1)
	son.PlaybackSpeed = vitesse
	son.PlaybackRegionsEnabled = true
	son.PlaybackRegion = NumberRange.new(morceau[1], morceau[1] + morceau[2])
	local duree = morceau[2] / vitesse + 0.5
	if ou then
		local point = Instance.new("Attachment")
		point.WorldPosition = ou
		point.Parent = Workspace.Terrain
		son.RollOffMode = Enum.RollOffMode.Linear
		son.RollOffMinDistance = 2 * T
		son.RollOffMaxDistance = (portee or Bruits.PORTEE) * T
		son.Parent = point
		Debris:AddItem(point, duree)
	else
		son.Parent = SoundService
		Debris:AddItem(son, duree)
	end
	son:Play()
end

-- Casse ou pose d'un bloc (sounds::block_changed).
function Bruits.bloc(ancien: number, nouveau: number, ou: Vector3)
	-- Air, eau, lave, tete de piston, fil, fil-piege : rien a entendre.
	local function calme(b: number): boolean
		return Sons.calmes[b] == true or Sons.matieres[b] == nil
	end
	if not calme(ancien) and calme(nouveau) then
		Bruits.jouer("casse_" .. Sons.matieres[ancien][2], ou, 0.9)
	elseif calme(ancien) and not calme(nouveau) then
		local m = Sons.matieres[nouveau][2]
		if m == "pierre" or m == "bois" then
			Bruits.jouer("pose", ou, 0.8)
		else
			Bruits.jouer("coup_" .. m, ou, 0.8, 0.8)
		end
	end
end

-- Voix d'une creature (sounds::voice), par son genre.
local VOIX: { [number]: { any } } = {
	[0] = { "cerf", 0.9 },
	[1] = { "sanglier", 1.0 },
	[2] = { "tanuki", 1.1 },
	[3] = { "grue", 1.25 },
	[4] = { "oni", 0.8 },
	[5] = { "squelette", 1.0 },
	[6] = { "araignee", 1.0 },
	[7] = { "lanterne", 1.0 },
	[8] = { "yurei", 0.9 },
	[9] = { "wanyudo", 0.85 },
	[10] = { "ryujin", 0.7 },
	[13] = { "villageois", 1.0 },
	-- Les calmars : un remous, plus clair pour la hotaru-ika.
	[30] = { "plouf", 1.5 },
	[31] = { "plouf", 1.8 },
	[32] = { "plouf", 2.2 },
	[33] = { "plouf", 2.2 },
	[34] = { "plouf", 2.2 },
	[36] = { "plouf", 2.2 },
	-- L'usagi : un petit cri, tres aigu.
	[38] = { "tanuki", 2.1 },
	-- Le yagi : un belement, la voix du cerf plus aigue.
	[39] = { "cerf", 1.45 },
	-- L'umigame : un souffle grave, comme un remous.
	[40] = { "plouf", 0.7 },
	-- Le panda : un grognement doux, la voix du tanuki plus grave.
	[41] = { "tanuki", 0.7 },
	-- Le higuma : un grognement profond, la voix du sanglier tres grave.
	[44] = { "sanglier", 0.55 },
	-- Le gama : un coassement, la voix de la grue tres grave.
	[46] = { "grue", 0.5 },
	-- La komori : un petit cri suraigu.
	[48] = { "grue", 2.6 },
	-- Le koke-shika : la voix du cerf.
	[50] = { "cerf", 0.95 },
	-- Le baku : un grognement de trompe.
	[51] = { "sanglier", 0.6 },
	-- Le senzanko : un petit grognement aigu.
	[53] = { "sanglier", 1.7 },
	-- Le kitsune : un jappement, la voix du tanuki aigue.
	[55] = { "tanuki", 1.25 },
	-- Le mejiro : un gazouillis, la voix de la grue tres aigue.
	[58] = { "grue", 2.2 },
	-- Le yamaneko : un miaulement, la voix du neko un peu plus grave.
	[60] = { "tanuki", 1.45 },
	[61] = { "grue", 1.7 },
	[62] = { "grue", 2.8 },
	[64] = { "coup_bois", 1.6 },
	[65] = { "grue", 3.2 },
	[66] = { "oni", 0.65 },
	[67] = { "plouf", 0.7 },
	[68] = { "squelette", 0.85 },
	[69] = { "squelette", 0.75 },
	[70] = { "squelette", 1.15 },
	[71] = { "araignee", 1.5 },
	[72] = { "plouf", 1.3 },
	[73] = { "villageois", 0.6 },
	[74] = { "araignee", 2.2 },
	[75] = { "grue", 0.7 },
	[76] = { "villageois", 0.6 },
	[77] = { "grincement", 0.6 },
	[78] = { "lame", 1.5 },
	[79] = { "coup_bois", 1.1 },
	[80] = { "coup_bois", 1.1 },
	[81] = { "oni", 0.45 },
	[82] = { "plouf", 0.7 },
	[83] = { "plouf", 0.45 },
	[84] = { "coup_tissu", 0.7 },
	[86] = { "coup_metal", 0.5 },
	[87] = { "pas_neige", 1.1 },
	[89] = { "villageois", 0.85 },
	[90] = { "villageois", 0.62 },
	[92] = { "villageois", 0.55 },
	[93] = { "villageois", 0.75 },
	[94] = { "coup_tissu", 1.8 },
	[96] = { "cerf", 0.45 },
	[97] = { "sanglier", 0.6 },
	[98] = { "yurei", 0.5 },
	[100] = { "plouf", 0.8 },
	[101] = { "squelette", 0.6 },
	[103] = { "sanglier", 0.5 },
	[104] = { "sanglier", 0.4 },
	[105] = { "sanglier", 1.05 },
	[106] = { "sanglier", 0.75 },
	[107] = { "clic", 0.8 },
	[109] = { "araignee", 2.6 },
	[111] = { "coffre_ferme", 1.2 },
	[112] = { "ryujin", 0.45 },
	[113] = { "ryujin", 0.35 },
}
-- `stress` : 0 au repos, 1 blessee, 2 mourante.
function Bruits.voix(genre: number?, ou: Vector3, stress: number)
	local v = genre and VOIX[genre]
	if not v then
		return
	end
	local volume, courbe, portee = 0.55, 1.0, 18
	if stress == 1 then
		volume, courbe, portee = 0.9, 1.18, 24
	elseif stress == 2 then
		volume, courbe, portee = 1.0, 0.72, 28
	end
	Bruits.jouer(v[1], ou, volume, v[2] * courbe, if genre == 10 then 90 else portee)
end

-- Sons demandes par la partie (sounds::server), par leur numero.
function Bruits.partie(genre: number, hauteur: number, ou: Vector3)
	if genre == 0 then
		-- Le tambour taiko d'un bloc a notes, a sa hauteur (audio::drum).
		Bruits.jouer(`taiko_{math.clamp(math.floor(hauteur), 0, 24)}`, ou, 1, 1, 32)
	elseif genre == 1 then
		Bruits.jouer("explosion", ou, 1, 1, 72)
	elseif genre == 2 then
		Bruits.jouer("levier", ou, 0.8)
	elseif genre == 3 then
		Bruits.jouer("bouton", ou, 0.8)
	elseif genre == 4 then
		Bruits.jouer("piston", ou, 0.9, if hauteur == 0 then 1 else 0.8)
	elseif genre == 5 then
		Bruits.jouer("distributeur", ou, 0.8)
	elseif genre == 6 then
		Bruits.jouer("parade", ou, 1)
	elseif genre == 7 or genre == 8 then
		-- Le tansu d'akagane (hauteur 1 a 4 selon sa patine) grince plus grave et tinte du metal.
		local nom = if genre == 7 then "coffre_ouvre" else "coffre_ferme"
		if hauteur == 0 then
			Bruits.jouer(nom, ou, 0.8)
		else
			Bruits.jouer(nom, ou, 0.8, 0.9 - 0.06 * hauteur)
			Bruits.jouer("coup_metal", ou, 0.35, 1.5 - 0.1 * hauteur)
		end
	elseif genre == 9 then
		Bruits.jouer("parade", ou, 1, 0.6)
	elseif genre == 10 then
		Bruits.jouer("pieces", ou, 1, 0.7)
	elseif genre == 11 then
		Bruits.jouer("parade", ou, 1, 0.8)
	elseif genre == 12 then
		Bruits.jouer("pieces", ou, 0.35, 1.6)
	elseif genre == 18 then
		-- Portes, trappes et kido : bit 0 ouverte, bits 1-2 la matiere (bois, fer, akagane), bit 3 une trappe,
		-- bit 4 un kido (le portillon, plus aigu encore).
		local ouverte = hauteur % 2 == 1
		local matiere = math.floor(hauteur / 2) % 4
		local ton = if math.floor(hauteur / 16) % 2 == 1
			then 1.4
			elseif math.floor(hauteur / 8) % 2 == 1 then 1.15
			else 0.9
		if matiere == 0 then
			Bruits.jouer(if ouverte then "coffre_ouvre" else "coffre_ferme", ou, 0.8, ton)
		else
			local metal = if matiere == 1 then 0.6 else 0.8
			Bruits.jouer("coup_metal", ou, 0.7, ton * metal * (if ouverte then 1 else 0.9))
		end
	elseif genre == 22 then
		-- Un tronc ecorce a la hache : le fer mord le bois, l'ecorce se dechire.
		Bruits.jouer("coup_bois", ou, 0.8, 0.8)
		Bruits.jouer("coup_tissu", ou, 0.5, 0.7)
	elseif genre == 23 then
		-- Le panneau : la teinture qu'on y passe (0), l'encre qui luit (1), celle qui l'eteint (2), la cire (3), et le
		-- refus sourd du panneau cire (4).
		if hauteur >= 4 then
			Bruits.jouer("coup_bois", ou, 0.5, 0.7)
		else
			local ton = ({ 1.2, 1.7, 0.9, 1.4 })[math.clamp(math.floor(hauteur), 0, 3) + 1]
			Bruits.jouer("coup_tissu", ou, if hauteur == 3 then 0.8 else 0.7, ton)
		end
	elseif genre == 24 then
		-- Le tana : un objet pose (0), repris (1), echange (2), une rangee echangee (3), le ki qui arrive (4) et qui
		-- s'en va (5).
		if hauteur >= 4 then
			Bruits.jouer("clic", ou, 0.5, if hauteur == 4 then 1.2 else 0.85)
		else
			local ton = ({ 1.4, 1.15, 1.25, 0.85 })[math.clamp(math.floor(hauteur), 0, 3) + 1]
			Bruits.jouer("coup_bois", ou, if hauteur == 3 then 0.8 else 0.5, ton)
		end
	elseif genre == 28 then
		-- Le jet d'encre d'un calmar : l'ika (0), la hotaru-ika (1).
		Bruits.jouer("plouf", ou, 0.8, if hauteur == 1 then 1.25 else 0.7)
	elseif genre == 31 then
		-- Le yagi : il baisse la tete (0), il frappe (1), une corne se brise (2), il saute (3), on le trait (4).
		local sons = {
			{ "cerf", 0.6, 1.7 },
			{ "frappe", 1.0, 0.8 },
			{ "casse_pierre", 1.0, 1.3 },
			{ "pas_pierre", 0.7, 0.8 },
			{ "plouf", 0.6, 1.6 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 4) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 53 then
		-- L'umigame et ses oeufs : elle pond (0), un oeuf se fend (1), il eclot (2), il s'ecrase (3), elle creuse (4).
		local sons = {
			{ "pas_sable", 0.8, 0.8 },
			{ "casse_pierre", 0.5, 1.9 },
			{ "casse_pierre", 0.8, 1.6 },
			{ "frappe", 0.7, 1.8 },
			{ "pas_sable", 0.5, 1.2 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 4) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 61 then
		-- L'armure d'okami : posee (0), otee (1), reparee (2), fendue (3), brisee (4).
		local sons = {
			{ "coup_bois", 0.6, 0.9 },
			{ "coup_tissu", 0.6, 1.1 },
			{ "coup_bois", 0.5, 1.3 },
			{ "casse_pierre", 0.4, 1.5 },
			{ "casse_pierre", 0.7, 1.0 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 4) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 81 then
		-- Le bonsho sonne : un coup de gong grave.
		Bruits.jouer("gong", ou, 1.0, 0.8)
	elseif genre == 85 then
		-- Le dokyu : on le bande (0), il est bande (1), il tire (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("levier", ou, 0.5, 0.7)
		elseif h == 1 then
			Bruits.jouer("clic", ou, 0.8, 0.8)
		else
			Bruits.jouer("tir", ou, 0.9, 0.75)
		end
	elseif genre == 86 then
		-- Le nobushi : il grogne (0), il se rejouit (1).
		Bruits.jouer("villageois", ou, 0.9, if math.floor(hauteur) == 0 then 0.6 else 0.8)
	elseif genre == 87 then
		-- L'onmyoji : il prepare (0), appelle les shikigami (1), les kiba (2), le tanuki rougit (3).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("yurei", ou, 0.6, 1.4)
		elseif h == 1 then
			Bruits.jouer("gong", ou, 0.7, 1.6)
		elseif h == 2 then
			Bruits.jouer("yurei", ou, 0.8, 0.8)
		else
			Bruits.jouer("villageois", ou, 0.9, 1.3)
		end
	elseif genre == 88 then
		-- Le shikigami fond sur sa proie.
		Bruits.jouer("coup_tissu", ou, 0.8, 1.9)
	elseif genre == 89 then
		-- Les kiba claquent.
		Bruits.jouer("casse_pierre", ou, 0.7, 1.3)
	elseif genre == 90 then
		-- L'omamori sauve son porteur.
		Bruits.jouer("gong", ou, 1.0, 1.25)
	elseif genre == 99 then
		-- Les sangliers de Yomi chargent (0, 1) ; le yama-inoshishi devient tatari-gami (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("sanglier", ou, 1.0, 0.55)
		elseif h == 1 then
			Bruits.jouer("sanglier", ou, 1.0, 0.42)
		else
			Bruits.jouer("yurei", ou, 0.9, 0.5)
		end
	elseif genre == 100 then
		-- Le peuple sanglier admire l'or (0), jette ce qu'il troque (1), se fache (2), devient gaki (3).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("sanglier", ou, 0.8, 1.3)
		elseif h == 1 then
			Bruits.jouer("sanglier", ou, 0.9, 1.1)
		elseif h == 2 then
			Bruits.jouer("sanglier", ou, 1.0, 0.8)
		else
			Bruits.jouer("yurei", ou, 0.9, 0.7)
		end
	elseif genre == 102 then
		-- Le Ryujin crache sa boule (0), rugit (1), souffle sa brume (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("wanyudo", ou, 1.0, 0.5)
		elseif h == 1 then
			Bruits.jouer("ryujin", ou, 1.0, 0.6)
		elseif h == 2 then
			Bruits.jouer("wanyudo", ou, 0.8, 0.35)
		else
			-- La tama du Ryujin saute ailleurs.
			Bruits.jouer("yurei", ou, 0.6, 1.8)
		end
	elseif genre == 105 then
		-- Le phare toro s'allume (0), s'eteint (1), bourdonne (2), prend un pouvoir (3).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("gong", ou, 0.9, 1.9)
		elseif h == 1 then
			Bruits.jouer("gong", ou, 0.8, 0.9)
		elseif h == 2 then
			Bruits.jouer("gong", ou, 0.25, 1.5)
		else
			Bruits.jouer("gong", ou, 0.9, 2.2)
		end
	elseif genre == 108 then
		-- Kuraoni sort de terre (0), y rentre (1), rugit (2), flaire (3), charge son cri (4), crie (5), entend (6), son
		-- coeur bat (7).
		local h = math.floor(hauteur)
		if h <= 1 then
			Bruits.jouer("casse_terre", ou, 1.0, 0.45)
		elseif h == 2 then
			Bruits.jouer("ryujin", ou, 1.0, 0.4)
		elseif h == 3 then
			Bruits.jouer("sanglier", ou, 0.6, 0.5)
		elseif h == 4 then
			Bruits.jouer("ryujin", ou, 0.7, 1.8)
		elseif h == 5 then
			Bruits.jouer("explosion", ou, 1.0, 1.6)
		elseif h == 6 then
			Bruits.jouer("clic", ou, 0.9, 0.6)
		else
			Bruits.jouer("gong", ou, 0.35, 0.3)
		end
	elseif genre == 109 then
		-- Les hanabi : le depart (0), l'eclat (1), le gros eclat (2), le scintillement (3) ; le hidama (4).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("tir", ou, 0.8, 0.55)
		elseif h == 1 then
			Bruits.jouer("explosion", ou, 0.7, 1.5, 96)
		elseif h == 2 then
			Bruits.jouer("explosion", ou, 1.0, 1.1, 96)
		elseif h == 3 then
			Bruits.jouer("casse_verre", ou, 0.6, 1.8, 64)
		else
			Bruits.jouer("wanyudo", ou, 0.7, 1.2)
		end
	elseif genre == 112 then
		-- Un ezu vierge devient une carte.
		Bruits.jouer("fabrique", ou, 0.7, 1.3)
	elseif genre == 111 then
		-- Le hoi-ban s'aimante (0) ; la tomegane se leve (1) ou se baisse (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("coup_metal", ou, 0.8, 1.6)
		elseif h == 1 then
			Bruits.jouer("ouvre", ou, 0.4, 1.5)
		else
			Bruits.jouer("ferme", ou, 0.4, 1.5)
		end
	elseif genre == 110 then
		-- Le bouton de glycine celeste pousse (0) ou fane (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("pose", ou, 0.6, 1.4)
		else
			Bruits.jouer("casse_bois", ou, 0.6, 0.6)
		end
	elseif genre == 106 then
		-- Le mimi-goke s'eveille (0) ou se rendort (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("clic", ou, 0.8, 0.7)
		else
			Bruits.jouer("clic", ou, 0.5, 0.5)
		end
	elseif genre == 107 then
		-- Le sakebi-goke hurle (0), on lui repond (1 a 3), il appelle Kuraoni (4).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("ryujin", ou, 0.9, 1.6)
		elseif h <= 3 then
			Bruits.jouer("ryujin", ou, 0.5, 1.4 + h * 0.1)
		else
			Bruits.jouer("ryujin", ou, 1.0, 0.7)
		end
	elseif genre == 104 then
		-- Orochi gronde (0), est blesse (1), meurt (2), crache un crane (3), s'eveille (4), brise les blocs (5).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("ryujin", ou, 0.8, 0.45)
		elseif h == 1 then
			Bruits.jouer("ryujin", ou, 0.9, 0.6)
		elseif h == 2 then
			Bruits.jouer("ryujin", ou, 1.0, 0.35)
		elseif h == 3 then
			Bruits.jouer("wanyudo", ou, 0.8, 0.55)
		elseif h == 4 then
			Bruits.jouer("ryujin", ou, 1.0, 0.4)
		else
			Bruits.jouer("casse_terre", ou, 1.0, 0.5)
		end
	elseif genre == 103 then
		-- La sazae-oni s'ouvre (0), se ferme (1), tire (2), se teleporte (3) ; sa balle eclate (4).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("coffre_ouvre", ou, 0.7, 0.8)
		elseif h == 1 then
			Bruits.jouer("coffre_ferme", ou, 0.7, 0.8)
		elseif h == 2 then
			Bruits.jouer("tir", ou, 0.7, 1.6)
		elseif h == 3 then
			Bruits.jouer("yurei", ou, 0.7, 1.5)
		else
			Bruits.jouer("casse_verre", ou, 0.6, 1.4)
		end
	elseif genre == 101 then
		-- Le yogan-gani s'emballe (0), grelotte (1), retrouve la lave (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("clic", ou, 1.0, 1.3)
		elseif h == 1 then
			Bruits.jouer("clic", ou, 0.7, 0.6)
		else
			Bruits.jouer("plouf", ou, 0.8, 0.6)
		end
	elseif genre == 97 then
		-- Le wanyudo s'embrase (0), il crache (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("wanyudo", ou, 1.0, 1.1)
		else
			Bruits.jouer("tir", ou, 0.7, 0.6)
		end
	elseif genre == 98 then
		-- Le gashadokuro fletrit (0), ou fait claquer ses os (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("squelette", ou, 0.9, 0.5)
		else
			Bruits.jouer("clic", ou, 0.7, 0.6)
		end
	elseif genre == 96 then
		-- Le yogan-nuppeppo bondit : un choc grave, plus grave a mesure qu'il est grand (la hauteur est sa taille).
		local taille = math.clamp(math.floor(hauteur), 1, 4)
		Bruits.jouer("casse_pierre", ou, 0.25 + 0.08 * taille, 1.1 / math.sqrt(taille))
	elseif genre == 95 then
		-- L'okubi va cracher (0), il crache (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("yurei", ou, 1.0, 0.7)
		else
			Bruits.jouer("wanyudo", ou, 1.0, 0.6)
		end
	elseif genre == 94 then
		-- Le gaki se fache (0) ou grogne.
		if math.floor(hauteur) == 0 then
			Bruits.jouer("sanglier", ou, 1.0, 0.45)
		else
			Bruits.jouer("sanglier", ou, 0.8, 0.6)
		end
	elseif genre == 92 then
		-- L'ushi-oni : il rugit (0), frappe (1), est etourdi (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("explosion", ou, 0.6, 0.5)
		elseif h == 1 then
			Bruits.jouer("coup_bois", ou, 1.0, 0.5)
		else
			Bruits.jouer("cerf", ou, 0.8, 0.7)
		end
	elseif genre == 93 then
		-- Le raid : la conque (0), le bonsho resonne (1), les assaillants fetent (2), les villageois (3).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("yurei", ou, 1.0, 0.5)
		elseif h == 1 then
			Bruits.jouer("gong", ou, 0.8, 0.6)
		else
			Bruits.jouer("villageois", ou, 1.0, if h == 2 then 0.6 else 1.3)
		end
	elseif genre == 91 then
		-- Le sanzoku grogne (0) ou frappe.
		if math.floor(hauteur) == 0 then
			Bruits.jouer("villageois", ou, 0.9, 0.5)
		else
			Bruits.jouer("lame", ou, 0.9, 0.7)
		end
	elseif genre == 84 then
		-- Le gyoshonin : il boit son remede (0), son lait (1), un echange (2), il refuse (3).
		local h = math.floor(hauteur)
		if h <= 1 then
			Bruits.jouer("mange", ou, 0.7, if h == 0 then 1.3 else 0.9)
		elseif h == 2 then
			Bruits.jouer("villageois", ou, 1.0, 1.1)
		else
			Bruits.jouer("villageois", ou, 0.8, 0.6)
		end
	elseif genre == 83 then
		-- Le yuki-daruma : son lancer (0), sa kabocha otee (1), son eveil (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("tir", ou, 0.5, 1.6)
		elseif h == 1 then
			Bruits.jouer("coup_tissu", ou, 0.8, 1.2)
		else
			Bruits.jouer("pas_neige", ou, 1.0, 0.7)
		end
	elseif genre == 82 then
		-- Le Nio : son coup (0), sa reparation (1), son eveil (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("coup_metal", ou, 1.0, 0.55)
		elseif h == 1 then
			Bruits.jouer("coup_metal", ou, 0.8, 1.0)
		else
			Bruits.jouer("gong", ou, 0.8, 1.3)
		end
	elseif genre == 80 then
		-- Un villageois : il secoue la tete (0), monte de niveau (1), prend un metier (2), se reassortit (3), echange (4),
		-- se fache d'un coup (5).
		local h = math.floor(hauteur)
		if h == 5 then
			Bruits.jouer("villageois", ou, 0.9, 0.55)
		elseif h == 6 then
			Bruits.jouer("villageois", ou, 1.0, 1.6)
		elseif h == 7 then
			Bruits.jouer("casse_terre", ou, 0.6, 1.1)
		elseif h == 0 then
			Bruits.jouer("villageois", ou, 0.8, 0.7)
		elseif h == 1 then
			Bruits.jouer("villageois", ou, 1.0, 1.4)
		elseif h == 2 then
			Bruits.jouer("fabrique", ou, 0.8, 1.0)
		elseif h == 3 then
			Bruits.jouer("coffre_ferme", ou, 0.6, 1.2)
		else
			Bruits.jouer("villageois", ou, 0.8, 1.1)
		end
	elseif genre == 79 then
		-- L'io-mochi : il avale un bloc (0), le rend (1), saute ou part comme un ballon (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("mange", ou, 0.7, 0.7)
		elseif h == 1 then
			Bruits.jouer("pose", ou, 0.8, 1.2)
		else
			Bruits.jouer("coup_tissu", ou, 0.7, 0.8)
		end
	elseif genre == 78 then
		-- Le shachihoko : il charge son rayon (0), ses epines piquent (1), il se debat (2), l'aine maudit (3).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("yurei", ou, 0.7, 0.6)
		elseif h == 1 then
			Bruits.jouer("frappe", ou, 0.8, 1.4)
		elseif h == 2 then
			Bruits.jouer("plouf", ou, 0.6, 1.2)
		else
			Bruits.jouer("yurei", ou, 1.0, 0.35)
		end
	elseif genre == 77 then
		-- Une rafale eclate : celle d'un kazedama (0), celle d'un kamaitachi (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("lame", ou, 0.9, 0.45)
		else
			Bruits.jouer("explosion", ou, 0.5, 1.6)
		end
	elseif genre == 76 then
		-- Le kamaitachi : il inspire (0), souffle (1), bondit (2), retombe (3).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("yurei", ou, 0.6, 1.8)
		elseif h == 1 then
			Bruits.jouer("lame", ou, 0.9, 0.6)
		elseif h == 2 then
			Bruits.jouer("lame", ou, 0.7, 1.3)
		else
			Bruits.jouer("coup_tissu", ou, 0.6, 0.8)
		end
	elseif genre == 75 then
		-- Le kodama : il nait (0), tressaille sous les coups (1), tombe en poussiere (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("casse_bois", ou, 0.9, 0.5)
		elseif h == 1 then
			Bruits.jouer("coup_bois", ou, 0.9, 0.7)
		else
			Bruits.jouer("casse_bois", ou, 1.0, 0.8)
		end
	elseif genre == 74 then
		-- La lanterne hantee : sa meche siffle (0), le briquet l'allume (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("lame", ou, 0.8, 0.5)
		else
			Bruits.jouer("clic", ou, 0.8, 0.8)
		end
	elseif genre == 73 then
		-- Le tsukimono : l'exorcisme commence (0), il est gueri (1), un villageois est possede (2).
		local h = math.floor(hauteur)
		if h == 0 then
			Bruits.jouer("yurei", ou, 0.8, 1.3)
		elseif h == 1 then
			Bruits.jouer("villageois", ou, 0.9, 1.15)
		else
			Bruits.jouer("oni", ou, 0.9, 0.7)
		end
	elseif genre == 72 then
		-- Le makura-gaeshi pique (1) ou mord (2).
		if math.floor(hauteur) == 2 then
			Bruits.jouer("mange", ou, 0.6, 0.8)
		else
			Bruits.jouer("coup_tissu", ou, 0.7, 0.6)
		end
	elseif genre == 71 then
		-- Le yamauba boit une fiole (0) ou en jette une (1).
		if math.floor(hauteur) == 0 then
			Bruits.jouer("mange", ou, 0.6, 1.3)
		else
			Bruits.jouer("villageois", ou, 0.7, 0.5)
		end
	elseif genre == 70 then
		-- Le nuppeppo saute : un flop mou, plus grave a mesure qu'il est grand (la hauteur est sa taille).
		local taille = math.clamp(math.floor(hauteur), 1, 4)
		Bruits.jouer("coup_tissu", ou, 0.3 + 0.1 * taille, 1.6 / math.sqrt(taille))
	elseif genre == 69 then
		-- L'oni : il frappe une porte en bois (0), la porte cede (1), il pietine des oeufs d'umigame (2) ; le suna-oni
		-- noye devient oni (3), l'oni noye devient funayurei (4).
		local sons = {
			{ "coup_bois", 0.9, 0.7 },
			{ "casse_bois", 1.0, 0.8 },
			{ "coup_terre", 0.5, 1.4 },
			{ "oni", 0.8, 1.1 },
			{ "plouf", 0.9, 0.6 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 4) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 68 then
		-- Le kesaran-pasaran : il chante un objet en main (0), les mains vides (1), prend un objet (2), on le lui
		-- reprend (3), il lance son sac (4).
		local sons = {
			{ "grue", 0.3, 3.4 },
			{ "grue", 0.3, 3.0 },
			{ "coup_metal", 0.4, 2.4 },
			{ "coup_metal", 0.4, 1.8 },
			{ "coup_tissu", 0.5, 1.6 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 4) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 67 then
		-- L'omugai : il claque (0), mange (1), se rue (2), sa ruee est prete (3), il fait confiance (4).
		local sons = {
			{ "coup_bois", 0.4, 1.7 },
			{ "mange", 0.5, 1.1 },
			{ "plouf", 0.7, 0.8 },
			{ "clic", 0.4, 1.6 },
			{ "coup_bois", 0.5, 2.1 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 4) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 66 then
		-- L'osanshouo : il pepie (0), mord (1), fait le mort (2), mange (3).
		local sons = {
			{ "grue", 0.35, 3.0 },
			{ "coup_tissu", 0.5, 1.8 },
			{ "grue", 0.4, 1.6 },
			{ "mange", 0.5, 1.6 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 3) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 65 then
		-- L'iruka : il siffle (0), mange (1), mord (2), saute (3), joue (4), seche (5).
		local sons = {
			{ "grue", 0.5, 2.3 },
			{ "mange", 0.5, 1.2 },
			{ "coup_tissu", 0.6, 1.4 },
			{ "plouf", 0.6, 1.2 },
			{ "grue", 0.5, 2.6 },
			{ "grue", 0.4, 1.4 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 5) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 64 then
		-- Le yamaneko : il feule (0), se mefie encore (1), fait confiance (2).
		local sons = {
			{ "tanuki", 0.5, 1.9 },
			{ "coup_tissu", 0.4, 0.7 },
			{ "tanuki", 0.5, 1.6 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 2) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 63 then
		-- Le mejiro : il mange (1), bat des ailes (2), quitte une epaule (3), s'y pose (4), meurt du biscuit (5) ;
		-- 16 + genre : il imite la voix de ce monstre.
		local h = math.floor(hauteur)
		if h >= 16 then
			local v = VOIX[h - 16]
			if v then
				Bruits.jouer(v[1], ou, 0.7, v[2] * 1.1)
			end
			return
		end
		local sons = {
			{ "grue", 0.5, 2.2 },
			{ "mange", 0.5, 1.8 },
			{ "coup_tissu", 0.15, 2.0 },
			{ "coup_tissu", 0.4, 1.7 },
			{ "grue", 0.4, 2.4 },
			{ "grue", 0.7, 1.6 },
		}
		local s = sons[math.clamp(h, 0, 5) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 62 then
		-- Le kitsune : il jappe (0), ronfle (1), mord (2), mange (3), crache (4), cueille (5), crie la nuit (6),
		-- bondit (7).
		local sons = {
			{ "tanuki", 0.6, 1.25 },
			{ "coup_tissu", 0.25, 0.5 },
			{ "frappe", 0.6, 1.3 },
			{ "mange", 0.6, 1.3 },
			{ "clic", 0.5, 0.7 },
			{ "pas_herbe", 0.6, 1.4 },
			{ "tanuki", 0.8, 1.9 },
			{ "coup_tissu", 0.6, 1.5 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 7) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 60 then
		-- Le senzanko : il se roule (0), se deroule (1), perd une ecaille (2).
		local sons = {
			{ "coup_bois", 0.5, 1.5 },
			{ "coup_bois", 0.4, 1.2 },
			{ "clic", 0.5, 0.8 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 2) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 59 then
		-- Le baku : il renifle (0), fouille (1), deterre une graine (2), se releve (3), mange (4), pond (5) ; son oeuf
		-- se fend (6), eclot (7).
		local sons = {
			{ "sanglier", 0.4, 1.3 },
			{ "pas_herbe", 0.6, 0.7 },
			{ "pas_sable", 0.6, 1.4 },
			{ "sanglier", 0.5, 0.9 },
			{ "mange", 0.6, 0.8 },
			{ "plouf", 0.5, 0.6 },
			{ "casse_pierre", 0.4, 1.6 },
			{ "casse_pierre", 0.6, 1.2 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 7) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 58 then
		-- Le koke-shika : on le tond (0), le bol s'emplit (1), la foudre change sa couleur (2).
		local sons = {
			{ "coup_tissu", 0.8, 1.2 },
			{ "plouf", 0.5, 1.6 },
			{ "explosion", 0.3, 1.8 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 2) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 57 then
		-- La komori s'envole : un battement d'ailes.
		Bruits.jouer("coup_tissu", ou, 0.3, 1.6)
	elseif genre == 56 then
		-- Le gama pond (0), son frai eclot (1), l'otamajakushi devient gama (2), il saute (3).
		local sons = {
			{ "plouf", 0.4, 1.4 },
			{ "plouf", 0.6, 1.8 },
			{ "grue", 0.3, 0.9 },
			{ "pas_herbe", 0.3, 1.3 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 3) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 55 then
		-- Le higuma se dresse et gronde.
		Bruits.jouer("sanglier", ou, 1.0, 0.45)
	elseif genre == 54 then
		-- Le panda : il mache son bambou (0), il eternue (1), il gemit de peur (2), il mord (3).
		local sons = {
			{ "mange", 0.6, 0.8 },
			{ "tanuki", 1.0, 1.6 },
			{ "tanuki", 0.6, 1.3 },
			{ "frappe", 0.9, 0.9 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 3) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 52 then
		-- Le horagai : son air (0 a 7).
		local airs = { 0.62, 0.7, 0.78, 0.86, 0.95, 1.05, 1.15, 1.3 }
		Bruits.jouer("yurei", ou, 1.0, airs[math.clamp(math.floor(hauteur), 0, 7) + 1])
	elseif genre == 30 then
		-- Le bond d'un usagi : un pas leger dans l'herbe.
		Bruits.jouer("pas_herbe", ou, 0.3, 1.5)
	elseif genre == 29 then
		-- Un poisson : il fretille (0), le fugu se gonfle (1) ou se degonfle (2), pris au seau (3).
		local sons = { { "plouf", 0.35, 1.9 }, { "ouvre", 0.6, 1.5 }, { "ferme", 0.6, 1.3 }, { "plouf", 0.8, 1.3 } }
		local s = sons[math.clamp(math.floor(hauteur), 0, 3) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	elseif genre == 20 then
		-- La bougie : le briquet qui claque (1), ou la flamme que l'on mouche (0).
		if hauteur == 1 then
			Bruits.jouer("clic", ou, 0.5, 1.7)
		else
			Bruits.jouer("coup_tissu", ou, 0.5, 1.6)
		end
	elseif genre == 19 then
		-- Le karakuri : son eveil, ce qu'il prend ou range (ou non), son tour de tete, la statue (karakuri_sound).
		local sons = {
			{ "coup_metal", 0.9, 1.2 },
			{ "clic", 0.7, 1.4 },
			{ "clic", 0.6, 0.7 },
			{ "clic", 0.7, 1.2 },
			{ "clic", 0.6, 0.6 },
			{ "clic", 0.4, 1.8 },
			{ "coup_metal", 0.9, 0.6 },
			{ "coup_metal", 0.5, 1.3 },
		}
		local s = sons[math.clamp(math.floor(hauteur), 0, 7) + 1]
		Bruits.jouer(s[1], ou, s[2], s[3])
	end
end

-- Les ambiances : des boucles dont le volume suit ce qui entoure le joueur (audio::ambience).
local boucles: { [string]: Sound } = {}
local cibles: { [string]: number } = {}
for nom, fichier in Sons.ambiances do
	local url = adresse(fichier, Images.sons.ambiances[nom] or 0)
	if url then
		local son = Instance.new("Sound")
		son.SoundId = url
		son.Looped = true
		son.Volume = 0
		son.Parent = SoundService
		boucles[nom] = son
	end
end
function Bruits.ambiance(nom: string, niveau: number)
	cibles[nom] = niveau
end

-- La musique : un morceau, puis un long silence, comme le vent (audio.rs).
local musique: Sound? = nil
local humeur = "jour"
local silence = 20
local dernier: string? = nil
function Bruits.humeur(h: string)
	if h ~= humeur then
		humeur = h
		if musique then
			musique:Stop()
			musique:Destroy()
			musique = nil
		end
		silence = if h == "menu" or h == "mort" then 0 else 5
	end
end
local function prochainMorceau(): (string?, string?)
	local choix = {}
	for nom, fichier in Sons.musiques do
		local famille = string.match(nom, "^(.-)_%d+$") or nom
		if famille == humeur and nom ~= dernier then
			table.insert(choix, { nom, fichier })
		end
	end
	if #choix == 0 then
		for nom, fichier in Sons.musiques do
			if (string.match(nom, "^(.-)_%d+$") or nom) == humeur then
				table.insert(choix, { nom, fichier })
			end
		end
	end
	if #choix == 0 then
		return nil, nil
	end
	local c = choix[math.random(#choix)]
	return c[1], c[2]
end

RunService.Heartbeat:Connect(function(dt)
	for nom, son in boucles do
		local cible = cibles[nom] or 0
		cible *= volumeDe("EpicubeVolAmbiance", 0.7)
		son.Volume += (cible - son.Volume) * math.min(dt * 1.5, 1)
		if son.Volume > 0.01 and not son.IsPlaying then
			son:Play()
		elseif son.Volume <= 0.01 and son.IsPlaying then
			son:Pause()
		end
	end
	if musique then
		musique.Volume = 0.6 * volumeDe("EpicubeVolMusique", 0.6)
	end
	if musique and not musique.IsPlaying then
		musique:Destroy()
		musique = nil
		-- Entre deux morceaux, un long silence ; le menu et la mort reprennent tout de suite.
		silence = if humeur == "menu" then 0 else 40 + 80 * math.random()
	end
	if not musique then
		silence -= dt
		if silence <= 0 then
			local nom, fichier = prochainMorceau()
			local url = nom and fichier and adresse(fichier, Images.sons.musiques[nom] or 0)
			if url then
				local son = Instance.new("Sound")
				son.SoundId = url
				son.Volume = 0.6 * volumeDe("EpicubeVolMusique", 0.6)
				son.Looped = humeur == "menu"
				son.Parent = SoundService
				son:Play()
				musique = son
				dernier = nom
			else
				silence = 30
			end
		end
	end
end)

return Bruits
