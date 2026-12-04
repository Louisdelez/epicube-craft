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
local DataStoreService = game:GetService("DataStoreService")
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
local Modeles = require(ReplicatedStorage.Epicube.Modeles)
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
-- La forme, la couleur et l'opacite de chaque bloc, que chaque joueur recoit pour dessiner.
local palette: { any } = {}
-- Les tranches du monde telles que le pont les donne (des boites, en texte), par monde (0 la surface, 1 Yomi,
-- 2 Takamagahara) puis par morceau « cx,cz ». Le serveur ne dessine rien : chaque joueur dessine celles du
-- monde ou il se trouve (client/Dessin.luau). Deux joueurs de la meme salle peuvent etre l'un a la surface,
-- l'autre a Yomi.
type Morceau = { cx: number, cz: number, s: { [number]: string } }
local tranches: { [number]: { [string]: Morceau } } = {}

local function versRoblox(x: number, y: number, z: number): Vector3
	local o = origine :: Vector3
	return Vector3.new((x - o.X) * T, (y - o.Y) * T, (z - o.Z) * T)
end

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
	-- Le monde ou il se trouve, et s'il faut lui en donner les tranches a sa prochaine place connue.
	dim: number,
	aDonner: boolean,
	-- La tranche sous ses pieds, une fois qu'il l'a dessinee.
	solVu: string?,
	-- Son numero dans la partie, une fois accueilli.
	numero: number?,
	-- Ce que dit son corps : au sol, l'inclinaison du regard, accroupi, en vol, en vol plane.
	auSol: boolean,
	tangage: number,
	accroupi: boolean,
	vol: boolean,
	plane: boolean,
	-- Sorti de la partie par « Se deconnecter » : il n'y rentre qu'en la choisissant de nouveau.
	dehors: boolean,
	-- Le numero de la derniere attente du sol : une attente plus ancienne ne relache pas le corps.
	attenteSol: number,
}
local joueurs: { [Player]: Joueur } = {}
local parJeton: { [string]: Player } = {}
local aEntrer: { string } = {}
local aSortir: { string } = {}
-- Les joueurs qui ont le choix des parties sous les yeux, et l'heure de leur dernier choix.
local auMenu: { [Player]: boolean } = {}
-- L'heure du dernier enregistrement des reglages de chaque joueur.
local reglagesGardes: { [Player]: number } = {}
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

-- Le personnage attend, fige, que le sol sous ses pieds soit dessine chez lui.
local function attendreLeSol(joueur: Player, pos: Vector3)
	local perso = joueur.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	local d = joueurs[joueur]
	if not d then
		return
	end
	if not racine then
		-- Le corps s'est perdu (une chute sans fin) : un nouveau, qui attendra le sol a son tour.
		d.derniere = pos
		task.spawn(function()
			pcall(function()
				joueur:LoadCharacter()
			end)
		end)
		return
	end
	racine.Anchored = true
	teleporter(joueur, pos)
	local cleTranche = `{math.floor(pos.X / 16)},{math.floor(pos.Z / 16)},{math.floor((pos.Y - 1) / 16)}`
	d.solVu = nil
	d.attenteSol += 1
	local numero = d.attenteSol
	Etat:FireClient(joueur, "attendsSol", cleTranche)
	task.spawn(function()
		-- Le monde d'une partie qui commence peut mettre du temps a venir : on attend jusqu'a trente secondes.
		local limite = os.clock() + 30
		while os.clock() < limite and d.solVu ~= cleTranche and d.attenteSol == numero do
			task.wait(0.1)
		end
		if d.attenteSol ~= numero then
			return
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
	-- La mort est celle du jeu (voir « h ») : le personnage de Roblox ne meurt pas, il attend l'ecran de mort.
	humain:SetStateEnabled(Enum.HumanoidStateType.Dead, false)
	humain.BreakJointsOnDeath = false
	local ou = d.derniere or d.apparition
	if d.accueilli and ou then
		attendreLeSol(joueur, ou)
	else
		(perso:FindFirstChild("HumanoidRootPart") :: BasePart).Anchored = true
	end
	humain.Died:Connect(function()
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
		dim = 0,
		aDonner = true,
		auSol = true,
		tangage = 0,
		accroupi = false,
		vol = false,
		plane = false,
		dehors = false,
		attenteSol = 0,
	}
	joueurs[joueur] = d
	parJeton[d.jeton] = joueur
	-- Sans partie ouverte, personne n'entre ; a l'ouverture, tous les joueurs presents entrent.
	if session then
		table.insert(aEntrer, d.jeton)
	end
	-- Ses reglages de la derniere visite.
	task.spawn(function()
		local ok, gardes = pcall(function()
			return DataStoreService:GetDataStore("EpicubeReglages"):GetAsync(tostring(joueur.UserId))
		end)
		if ok and typeof(gardes) == "table" then
			Etat:FireClient(joueur, "reglages", gardes)
		end
	end)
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
	reglagesGardes[joueur] = nil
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
	elseif quoi == "sac" or quoi == "ferme" or quoi == "jette" or quoi == "utilise" or quoi == "rate" then
		table.insert(d.actes, { quoi })
	elseif quoi == "tire" then
		if typeof(a) == "number" and a == a then
			table.insert(d.actes, { "tire", math.clamp(a, 0, 1) })
		end
	elseif quoi == "vise" or quoi == "garde" then
		table.insert(d.actes, { quoi, a == true })
	elseif quoi == "vue" then
		if typeof(a) == "number" and a == math.floor(a) and a >= 4 and a <= 12 then
			table.insert(d.actes, { "vue", a })
		end
	elseif quoi == "modejeu" or quoi == "difficulte" then
		-- Le menu pause : la partie decide si le changement est permis.
		if typeof(a) == "number" and a == math.floor(a) and a >= 0 and a <= 3 then
			table.insert(d.actes, { quoi, a })
		end
	elseif quoi == "mod" then
		-- L'ecran d'un mode parle a son script : trois mots courts (le pont les verifie aussi).
		if typeof(a) == "table" then
			local ok = true
			for k = 1, 3 do
				local v = a[k]
				ok = ok and typeof(v) == "string" and #v <= 32 and string.match(v, "^[%w_/%-%. ]*$") ~= nil
			end
			if ok then
				table.insert(d.actes, { "mod", a[1], a[2], a[3] })
			end
		end
	elseif quoi == "renait" then
		-- Seulement apres une mort, et une fois.
		if d.mort then
			d.mort = false
			table.insert(d.actes, { "renait" })
		end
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
	elseif quoi == "sol" then
		if typeof(a) == "string" and #a < 40 then
			d.solVu = a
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

-- Ce qui n'interesse que les joueurs d'un monde : un son, un objet qui tombe, une tranche.
local function auxJoueursDe(dim: number?, ...: any)
	for joueur, d in joueurs do
		if d.accueilli and d.dim == (dim or 0) then
			Etat:FireClient(joueur, ...)
		end
	end
end

-- Toutes les tranches de son monde a un joueur qui y arrive, les plus proches de lui d'abord.
local function donnerLeMonde(joueur: Player, d: Joueur, pres: Vector3)
	d.aDonner = false
	local liste = {}
	for _, m in tranches[d.dim] or {} do
		for sy, texte in m.s do
			table.insert(liste, { m.cx, m.cz, sy, texte })
		end
	end
	local function loin(t: { any }): number
		return (t[1] * 16 + 8 - pres.X) ^ 2 + (t[3] * 16 + 8 - pres.Y) ^ 2 + (t[2] * 16 + 8 - pres.Z) ^ 2
	end
	table.sort(liste, function(a, b)
		return loin(a) < loin(b)
	end)
	-- Par paquets : un seul envoi trop gros attendrait.
	for i = 1, #liste, 24 do
		Etat:FireClient(joueur, "tranches", table.move(liste, i, math.min(i + 23, #liste), 1, {}))
	end
end

local function recevoirMonde(e: { any })
	local genre = e[1]
	if genre == "s" then
		local dim, morceau = e[6] or 0, `{e[2]},{e[3]}`
		tranches[dim] = tranches[dim] or {}
		local m = tranches[dim][morceau]
		if not m then
			m = { cx = e[2], cz = e[3], s = {} }
			tranches[dim][morceau] = m
		end
		m.s[e[4]] = if e[5] == "" then nil else e[5]
		auxJoueursDe(dim, "tranche", e[2], e[3], e[4], e[5])
	elseif genre == "u" then
		local dim = e[4] or 0
		if tranches[dim] then
			tranches[dim][`{e[2]},{e[3]}`] = nil
		end
		auxJoueursDe(dim, "morceauParti", e[2], e[3])
	elseif not origine and genre ~= "t" then
		-- Joueurs et creatures attendent que le monde ait une origine ; le pont redira ou ils sont.
		return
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
		-- L'inclinaison du regard : la tete la suit (lib.rs, Stance). Son monde : seuls ceux qui y sont le voient.
		(groupe.PrimaryPart :: BasePart):SetAttribute("EpicubeTangage", e[8] or 0);
		(groupe.PrimaryPart :: BasePart):SetAttribute("EpicubeDim", e[10] or 0)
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
			if (e[11] or 0) > 0 then
				-- Une creature d'un mode : la silhouette de sa creature de base, a sa taille et a sa teinte.
				(groupe.PrimaryPart :: BasePart):SetAttribute("EpicubeAllure", e[11])
			end
		end
		(groupe.PrimaryPart :: BasePart):SetAttribute("EpicubeDim", e[10] or 0);
		-- L'etat visible d'une barque : le bois de son essence (Corps.client le teinte).
		(groupe.PrimaryPart :: BasePart):SetAttribute("EpicubeEtat", e[12] or 0)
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
		auxJoueursDe(e[7], "son", "bloc", versRoblox(e[2] + 0.5, e[3] + 0.5, e[4] + 0.5), e[5], e[6])
	elseif genre == "snd" then
		auxJoueursDe(e[7], "son", "partie", versRoblox(e[2] + 0.5, e[3] + 0.5, e[4] + 0.5), e[5], e[6])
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
			auxJoueursDe(
				groupe.PrimaryPart:GetAttribute("EpicubeDim"),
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
			auxJoueursDe(
				groupe.PrimaryPart:GetAttribute("EpicubeDim"),
				"son",
				"frappe",
				groupe.PrimaryPart.Position,
				e[3]
			)
		end
	elseif genre == "d" then
		-- Un objet pose au sol, ou un projectile : chaque joueur le fait tomber et voler comme le jeu.
		auxJoueursDe(e[10], "objet", e[2], versRoblox(e[3], e[4], e[5]), Vector3.new(e[6], e[7], e[8]) * T, e[9])
	elseif genre == "dr" then
		Etat:FireAllClients("objetParti", e[2])
	elseif genre == "pj" then
		auxJoueursDe(e[10], "tir", e[2], versRoblox(e[3], e[4], e[5]), Vector3.new(e[6], e[7], e[8]) * T, e[9])
	elseif genre == "pr" then
		Etat:FireAllClients("tirFini", e[2])
	elseif genre == "pl" then
		-- Un son demande par un mod, par son nom : l'experience ne joue que ceux qu'elle connait.
		local ou = if typeof(e[3]) == "number" then versRoblox(e[3], e[4], e[5]) else nil
		auxJoueursDe(e[7], "son", "nom", ou, e[2], e[6])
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
	if genre == "dim" then
		-- Un autre monde : ce joueur efface tout, et recoit les tranches du nouveau a sa prochaine place.
		d.dim = e[2]
		d.aDonner = true
		joueur:SetAttribute("EpicubeDim", e[2])
		Etat:FireClient(joueur, "monde", e[2])
	elseif genre == "w" then
		d.numero = e[2]
		local pos = Vector3.new(e[3], e[4], e[5])
		if not origine then
			origine = Vector3.new(math.floor(pos.X), math.floor(pos.Y), math.floor(pos.Z))
			ReplicatedStorage:SetAttribute("EpicubeOrigine", origine)
		end
		d.accueilli = true
		d.apparition = pos
		Etat:FireClient(joueur, "palette", palette)
		if d.aDonner then
			donnerLeMonde(joueur, d, pos)
		end
		attendreLeSol(joueur, pos)
	elseif genre == "tp" then
		local pos = Vector3.new(e[2], e[3], e[4])
		d.apparition = d.apparition or pos
		if d.aDonner then
			donnerLeMonde(joueur, d, pos)
		end
		attendreLeSol(joueur, pos)
	elseif genre == "h" then
		-- Vie, faim, air et effets, comme le jeu les dessine. A zero, l'ecran de mort du jeu : le joueur
		-- choisit quand renaitre.
		local vie = math.clamp(tonumber(e[2]) or 20, 0, 20)
		d.mort = vie <= 0
		joueur:SetAttribute("EpicubeVie", vie)
		joueur:SetAttribute("EpicubeAir", math.clamp(tonumber(e[4]) or 10, 0, 10))
		joueur:SetAttribute("EpicubeEffets", tonumber(e[5]) or 0)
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
		Etat:FireClient(joueur, "mode", e[2], e[3] == true, tonumber(e[4]) or 2, e[5] == true)
	elseif genre == "mods" then
		-- Les modes livres avec le jeu que joue la partie : leur ecran tourne chez le joueur.
		Etat:FireClient(joueur, "modes", e[2])
	elseif genre == "mb" then
		-- L'apparence des blocs et des creatures des modes livres, pour tous les joueurs de la salle.
		for _, b in (if typeof(e[2]) == "table" then e[2] else {}) do
			ReplicatedStorage:SetAttribute("EpicubeBlocMode" .. b[1], `{b[2]}|{b[3]}|{b[4]}`)
		end
		for _, m in (if typeof(e[3]) == "table" then e[3] else {}) do
			ReplicatedStorage:SetAttribute("EpicubeAllure" .. m[1], `{m[2]},{m[3]},{m[4]},{m[5]}`)
		end
	elseif genre == "mm" then
		Etat:FireClient(joueur, "modMsg", e[2], e[3], e[4])
	elseif genre == "bs" then
		-- La vie du boss, de 0 a 1 (rien : plus de boss) ; le chariot ou il monte ; son bouclier brise.
		joueur:SetAttribute("EpicubeBoss", if typeof(e[2]) == "number" then e[2] else nil)
		-- Son genre : le Ryujin, ou Orochi (112).
		joueur:SetAttribute("EpicubeBossGenre", if typeof(e[3]) == "number" then e[3] else nil)
	elseif genre == "rd" then
		-- La barre du raid : son avancement (0 a 1) et son titre (rien : plus de barre).
		joueur:SetAttribute("EpicubeRaid", if typeof(e[2]) == "number" then e[2] else nil)
		joueur:SetAttribute("EpicubeRaidTitre", if typeof(e[3]) == "string" then e[3] else nil)
	elseif genre == "ri" then
		joueur:SetAttribute("EpicubeChariot", if typeof(e[2]) == "number" then e[2] else nil)
	elseif genre == "sd" then
		Etat:FireClient(joueur, "bouclierBrise", e[2])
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
			if joueurs[joueur] == d and not d.dehors then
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
	palette = reponse.blocs
	-- Une nouvelle session : tout le monde y entre de nouveau, et le monde se redessine.
	aEntrer = {}
	for _, d in joueurs do
		d.accueilli = false
		if not d.dehors then
			table.insert(aEntrer, d.jeton)
		end
	end
	tranches = {}
	for _, d in joueurs do
		d.aDonner = true
	end
	Etat:FireAllClients("monde", 0)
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
	tranches = {}
	Etat:FireAllClients("monde", 0)
	for _, liste in { autres, creatures } do
		for n, groupe in liste do
			groupe:Destroy()
			liste[n] = nil
		end
	end
	aEntrer, aSortir = {}, {}
	for joueur, d in joueurs do
		d.accueilli, d.apparition, d.derniere, d.actes = false, nil, nil, {}
		d.aDonner = true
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

-- « Se deconnecter » (menu pause du jeu) : le joueur sort de la partie, son personnage attend, fige.
local function deconnecter(joueur: Player)
	local d = joueurs[joueur]
	if not d or d.dehors then
		return
	end
	d.dehors = true
	local i = table.find(aEntrer, d.jeton)
	if i then
		table.remove(aEntrer, i)
	elseif session then
		table.insert(aSortir, d.jeton)
	end
	-- Un nouveau jeton pour la prochaine entree.
	parJeton[d.jeton] = nil
	d.jeton = HttpService:GenerateGUID(false)
	parJeton[d.jeton] = joueur
	d.accueilli, d.apparition, d.derniere, d.actes = false, nil, nil, {}
	local racine = joueur.Character and joueur.Character:FindFirstChild("HumanoidRootPart") :: BasePart?
	if racine then
		racine.Anchored = true
	end
end

-- Il revient dans la partie de ce serveur.
local function reentrer(joueur: Player)
	local d = joueurs[joueur]
	if d and d.dehors then
		d.dehors = false
		if session then
			table.insert(aEntrer, d.jeton)
		end
	end
end

local function rejoindre(joueur: Player, id: string)
	if STUDIO then
		if id ~= partie then
			changerDePartie(id)
		end
		for j in joueurs do
			reentrer(j)
		end
		fermerMenus()
		return
	end
	if SALLE and id == partie then
		auMenu[joueur] = nil
		reentrer(joueur)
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
	elseif quoi == "reglages" then
		-- Les reglages du joueur (vue, volumes...), gardes pour sa prochaine visite : des nombres et des oui/non.
		if typeof(a) ~= "table" or os.clock() - (reglagesGardes[joueur] or -math.huge) < 5 then
			return
		end
		local propres = {}
		for nom, v in a do
			if
				typeof(nom) == "string"
				and #nom <= 24
				and string.match(nom, "^Epicube%a+$")
				and (
					typeof(v) == "number"
					or typeof(v) == "boolean"
					-- Les touches choisies : « nom=Touche;... », des lettres et des chiffres seulement.
					or (typeof(v) == "string" and #v <= 600 and string.match(v, "^[%w=;]*$") ~= nil)
				)
			then
				propres[nom] = v
			end
		end
		reglagesGardes[joueur] = os.clock()
		task.spawn(function()
			pcall(function()
				DataStoreService:GetDataStore("EpicubeReglages"):SetAsync(tostring(joueur.UserId), propres)
			end)
		end)
	elseif quoi == "quitte" then
		deconnecter(joueur)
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
				if racine and humain and not d.mort and not racine.Anchored then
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
