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
--   * un joueur a qui Roblox ne permet pas de discuter ne voit pas non plus les phrases toutes faites.
local HttpService = game:GetService("HttpService")
local Lighting = game:GetService("Lighting")
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local TextChatService = game:GetService("TextChatService")
local TweenService = game:GetService("TweenService")
local Workspace = game:GetService("Workspace")

local Reglages = require(ReplicatedStorage.Epicube.Reglages)
local Base64 = require(ReplicatedStorage.Epicube.Base64)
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
		warn("Epicube Craft : le secret « " .. Reglages.Secret .. " » n'est pas regle, le pont refusera l'experience.")
	end
end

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
-- Par bloc : sa forme, sa couleur, son opacite.
local palette: { [number]: { forme: number, couleur: Color3, opacite: number } } = {}
local INCONNU = { forme = 1, couleur = Color3.fromRGB(150, 120, 170), opacite = 1 }
-- Tranches dessinees, par « cx,cz,sy », et leurs cles par morceau « cx,cz ».
local tranches: { [string]: Model } = {}
local parMorceau: { [string]: { [string]: boolean } } = {}
-- Tranches recues qui attendent d'etre dessinees : en dessiner trop d'un coup figerait le serveur.
local attente: { any } = {}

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
	for i = 0, buffer.len(donnees) - 7, 7 do
		local x, y, z = buffer.readu8(donnees, i), buffer.readu8(donnees, i + 1), buffer.readu8(donnees, i + 2)
		local sx, sh, sz = buffer.readu8(donnees, i + 3), buffer.readu8(donnees, i + 4), buffer.readu8(donnees, i + 5)
		local info = palette[buffer.readu8(donnees, i + 6)] or INCONNU
		local piece = modele:Clone()
		piece.Color = info.couleur
		if info.forme == 1 then
			-- Un cube plein, ou plusieurs fusionnes.
			piece.Size = Vector3.new(sx, sh, sz) * T
			piece.Position = versRoblox(bx + x + sx / 2, by + y + sh / 2, bz + z + sz / 2)
			piece.Transparency = if info.opacite < 0.9 then 0.35 else 0
		elseif info.forme == 4 then
			-- Un liquide : on le traverse, sa surface est un peu plus basse que le bord du bloc.
			piece.Size = Vector3.new(sx * T, sh * T - 0.4, sz * T)
			piece.Position = versRoblox(bx + x + sx / 2, by + y + sh / 2, bz + z + sz / 2) - Vector3.new(0, 0.2, 0)
			piece.Transparency = 0.45
			piece.CanCollide = false
			piece.Material = Enum.Material.Glass
		elseif info.forme == 2 then
			-- Une plante, une torche : un petit volume que l'on traverse.
			piece.Size = Vector3.new(0.45, 0.8, 0.45) * T
			piece.Position = versRoblox(bx + x + 0.5, by + y + 0.4, bz + z + 0.5)
			piece.CanCollide = false
		else
			-- Un objet pose a plat.
			piece.Size = Vector3.new(0.9, 0.12, 0.9) * T
			piece.Position = versRoblox(bx + x + 0.5, by + y + 0.06, bz + z + 0.5)
			piece.CanCollide = false
		end
		piece.Parent = groupe
	end
	groupe.Parent = monde
	tranches[cleTranche] = groupe
	local morceau = `{cx},{cz}`
	parMorceau[morceau] = parMorceau[morceau] or {}
	parMorceau[morceau][cleTranche] = true
end

-- A chaque image, on dessine des tranches pendant quelques millisecondes, pas plus.
RunService.Heartbeat:Connect(function()
	-- Rien ne se place tant que le premier joueur n'a pas fixe l'origine du monde.
	if not origine then
		return
	end
	local debut = os.clock()
	while #attente > 0 and os.clock() - debut < 0.006 do
		local e = table.remove(attente, 1)
		dessiner(e[2], e[3], e[4], e[5])
	end
end)

-- ---------------------------------------------------------------- les autres : joueurs et creatures

local autres: { [number]: Model } = {}
local creatures: { [number]: Model } = {}

local function etiquette(parent: BasePart, texte: string)
	local panneau = Instance.new("BillboardGui")
	panneau.Size = UDim2.fromOffset(220, 26)
	panneau.StudsOffset = Vector3.new(0, 4.2, 0)
	panneau.AlwaysOnTop = false
	panneau.MaxDistance = 120
	local ligne = Instance.new("TextLabel")
	ligne.Size = UDim2.fromScale(1, 1)
	ligne.BackgroundTransparency = 0.5
	ligne.BackgroundColor3 = Color3.new(0, 0, 0)
	ligne.TextColor3 = Color3.new(1, 1, 1)
	ligne.Font = Enum.Font.GothamBold
	ligne.TextScaled = true
	ligne.Text = texte
	ligne.Parent = panneau
	panneau.Parent = parent
end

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
	local but = CFrame.new(versRoblox(x, y, z) + Vector3.new(0, piece.Size.Y / 2, 0)) * CFrame.Angles(0, lacet + math.pi, 0)
	if neuf then
		piece.CFrame = but
	else
		TweenService:Create(piece, TweenInfo.new(PAS * 1.2, Enum.EasingStyle.Linear), { CFrame = but }):Play()
	end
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
}
local joueurs: { [Player]: Joueur } = {}
local parJeton: { [string]: Player } = {}
local aEntrer: { string } = {}
local aSortir: { string } = {}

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

-- Le personnage attend, fige, que le sol sous ses pieds soit dessine.
local function attendreLeSol(joueur: Player, pos: Vector3)
	local perso = joueur.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	if not racine then
		return
	end
	racine.Anchored = true
	teleporter(joueur, pos)
	task.spawn(function()
		local limite = os.clock() + 8
		local cleTranche = `{math.floor(pos.X / 16)},{math.floor(pos.Z / 16)},{math.floor((pos.Y - 1) / 16)}`
		while os.clock() < limite and not tranches[cleTranche] do
			task.wait(0.2)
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
	if d.mort then
		d.mort = false
		table.insert(d.actes, { "renait" })
	end
	local ou = d.derniere or d.apparition
	if d.accueilli and ou then
		attendreLeSol(joueur, ou)
	else
		(perso:FindFirstChild("HumanoidRootPart") :: BasePart).Anchored = true
	end
	humain.Died:Connect(function()
		d.mort = true
		d.derniere = nil
	end)
end

local function arrivee(joueur: Player)
	local d: Joueur = { jeton = HttpService:GenerateGUID(false), accueilli = false, apparition = nil, derniere = nil, actes = {}, dit = 0, parle = false, mort = false }
	joueurs[joueur] = d
	parJeton[d.jeton] = joueur
	table.insert(aEntrer, d.jeton)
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
			table.insert(d.actes, { "frappe", a })
		end
	elseif quoi == "tape" then
		-- Un coup a un joueur d'une autre plateforme : la partie decide s'il porte (regles du mode de jeu).
		if typeof(a) == "number" and autres[a] then
			table.insert(d.actes, { "tape", a })
		end
	elseif quoi == "sac" or quoi == "ferme" or quoi == "jette" then
		table.insert(d.actes, { quoi })
	elseif quoi == "clic" then
		if typeof(a) == "number" and a == math.floor(a) and a >= 0 and a <= 35 then
			table.insert(d.actes, { "clic", a, b == true })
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

local function recevoirMonde(e: { any })
	local genre = e[1]
	if genre == "s" then
		table.insert(attente, e)
	elseif not origine and genre ~= "u" and genre ~= "t" then
		-- Joueurs et creatures attendent que le monde ait une origine ; le pont redira ou ils sont.
		return
	elseif genre == "u" then
		local morceau = `{e[2]},{e[3]}`
		for cleTranche in parMorceau[morceau] or {} do
			effacer(cleTranche)
		end
		parMorceau[morceau] = nil
	elseif genre == "p" then
		-- Un joueur d'une autre plateforme : un nom neutre, et la plateforme d'ou il joue.
		local id = e[2]
		local groupe = autres[id]
		local neuf = groupe == nil
		if neuf then
			local piece
			groupe, piece = corps(Vector3.new(0.6, 1.8, 0.6) * T, Color3.fromRGB(235, 200, 120), "Explorateur")
			etiquette(piece, `Explorateur {id} · {Reglages.Plateformes[e[3]] or "Ordinateur"}`)
			piece:SetAttribute("EpicubeJoueur", id)
			autres[id] = groupe
		end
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
			groupe, piece = corps(Vector3.new(0.8, 0.9, 0.8) * T, teinte(e[3]), "Creature")
			piece:SetAttribute("EpicubeCreature", id)
			creatures[id] = groupe
		end
		placer(groupe, e[4], e[5], e[6], e[7], neuf)
	elseif genre == "mr" then
		if creatures[e[2]] then
			creatures[e[2]]:Destroy()
			creatures[e[2]] = nil
		end
	elseif genre == "t" then
		-- L'heure du jeu est une part de journee qui commence a six heures.
		Lighting.ClockTime = (e[2] * 24 + 6) % 24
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
	if genre == "w" then
		local pos = Vector3.new(e[3], e[4], e[5])
		if not origine then
			origine = Vector3.new(math.floor(pos.X), math.floor(pos.Y), math.floor(pos.Z))
			ReplicatedStorage:SetAttribute("EpicubeOrigine", origine)
		end
		d.accueilli = true
		d.apparition = pos
		attendreLeSol(joueur, pos)
	elseif genre == "tp" then
		local pos = Vector3.new(e[2], e[3], e[4])
		d.apparition = d.apparition or pos
		attendreLeSol(joueur, pos)
	elseif genre == "h" then
		local perso = joueur.Character
		local humain = perso and perso:FindFirstChildOfClass("Humanoid")
		if humain and humain.Health > 0 then
			humain.Health = math.clamp(e[2], 0, 20) / 20 * humain.MaxHealth
		end
		Etat:FireClient(joueur, "faim", e[3])
	elseif genre == "i" then
		-- Le sac : pour chaque case, le numero de l'objet et son nombre. Leurs noms sont dans l'experience.
		Etat:FireClient(joueur, "sac", e[2], e[3])
	elseif genre == "f" then
		-- Une fenetre s'ouvre ou se ferme dans la partie : 0 rien, 1 le sac, 2 l'etabli.
		Etat:FireClient(joueur, "fenetre", e[2])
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
			if joueurs[joueur] == d then
				table.insert(aEntrer, d.jeton)
			end
		end)
	end
end

-- ---------------------------------------------------------------- la boucle d'echange

local function ouvrir()
	local reponse = demande("/session", {})
	if not reponse or not reponse.session then
		return false
	end
	session = reponse.session
	palette = {}
	for _, b in reponse.blocs do
		palette[b[1]] = { forme = b[2], couleur = Color3.fromRGB(b[3], b[4], b[5]), opacite = b[6] / 255 }
	end
	-- Une nouvelle session : tout le monde y entre de nouveau, et le monde se redessine.
	aEntrer = {}
	for _, d in joueurs do
		d.accueilli = false
		table.insert(aEntrer, d.jeton)
	end
	for cleTranche in tranches do
		effacer(cleTranche)
	end
	parMorceau = {}
	attente = {}
	return true
end

task.spawn(function()
	while true do
		if not session and not ouvrir() then
			task.wait(5)
			continue
		end
		local envoi = { entrer = aEntrer, sortir = aSortir, joueurs = {} }
		aEntrer, aSortir = {}, {}
		for joueur, d in joueurs do
			local dit: any = {}
			local perso = joueur.Character
			if d.accueilli and perso and origine then
				local racine, humain, hauteur = pieds(perso)
				if racine and humain and humain.Health > 0 and not racine.Anchored then
					local p = racine.Position
					local x, y, z = p.X / T + origine.X, (p.Y - hauteur) / T + origine.Y, p.Z / T + origine.Z
					-- Tombe sous le monde : retour au point d'apparition.
					if y < -20 and d.apparition then
						attendreLeSol(joueur, d.apparition)
					else
						local regard = racine.CFrame.LookVector
						d.derniere = Vector3.new(x, y, z)
						dit.p = { x, y, z, math.atan2(regard.X, regard.Z), 0, humain.FloorMaterial ~= Enum.Material.Air }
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
		local reponse, code = demande("/session/" .. (session :: string) .. "/echange", envoi)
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
