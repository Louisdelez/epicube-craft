-- Epicube Craft dans Roblox : le corps du joueur bouge comme dans le jeu (client/src/lib.rs, update_player, et
-- shared/src/physics.rs, move_body). Memes vitesses (4,317 blocs/s a pied, 5,612 en courant, 30 % accroupi),
-- meme saut (un bloc et quart), meme pesanteur, memes frottements au sol, en l'air, sur la glace et dans
-- l'eau, meme facon de buter contre les blocs ; accroupi, on ne tombe pas d'un bord ; en creatif, deux
-- appuis sur Espace font voler ; la robe de plumes fait planer ; on nage. La camera est a hauteur des yeux du
-- jeu, a la premiere personne, et F5 passe derriere puis devant le joueur, comme dans le jeu.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Textures = require(Epicube:WaitForChild("Textures"))
local Touches = require(script.Parent:WaitForChild("Touches"))
local Partage = require(script.Parent:WaitForChild("Partage"))
local T = Reglages.Bloc
local moi = Players.LocalPlayer
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Geste = liens:WaitForChild("Geste") :: RemoteEvent
local monde = Workspace:WaitForChild("Monde")

-- Le corps du jeu : 0,6 bloc de large, 1,8 de haut, les yeux a 1,62.
local DEMI, HAUT, YEUX, BAISSE = 0.3, 1.8, 1.62, 0.3
local EPS = 1e-3
local EAU, GLACE, SABLE_DES_AMES = Textures.blocs.eau, 0, 0
for id, info in require(Epicube:WaitForChild("Objets")).objets do
	if info.nom == "Glace" then
		GLACE = id
	elseif info.nom == "Sable des âmes" or info.nom == "Sable des ames" then
		SABLE_DES_AMES = id
	end
end
local ROBE = 373

local solides = OverlapParams.new()
solides.FilterType = Enum.RaycastFilterType.Include
solides.FilterDescendantsInstances = { monde }
solides.RespectCanCollide = true
local tous = OverlapParams.new()
tous.FilterType = Enum.RaycastFilterType.Include
tous.FilterDescendantsInstances = { monde }

-- Le corps pose en `p` (pieds, en blocs) touche-t-il un bloc plein ? (physics::overlaps)
local function chevauche(p: Vector3, demi: number, haut: number): boolean
	local taille = Vector3.new(2 * demi - 2 * EPS, haut - 2 * EPS, 2 * demi - 2 * EPS) * T
	local centre = (p + Vector3.new(0, haut / 2, 0)) * T
	return #Workspace:GetPartBoundsInBox(CFrame.new(centre), taille, solides) > 0
end

-- Le bloc qui occupe le point `p` (en blocs), d'apres les pieces du monde ; 0 pour de l'air.
local function blocEn(p: Vector3): number
	local cellule = Vector3.new(math.floor(p.X) + 0.5, math.floor(p.Y) + 0.5, math.floor(p.Z) + 0.5) * T
	for _, piece in Workspace:GetPartBoundsInBox(CFrame.new(cellule), Vector3.one * 0.1, tous) do
		local b = piece:GetAttribute("b")
		if typeof(b) == "number" then
			return b
		end
	end
	return 0
end

-- Y a-t-il du sol sous des pieds poses en `p` ? (lib.rs, stands)
local function tient(p: Vector3): boolean
	for _, dx in { -DEMI, DEMI } do
		for _, dz in { -DEMI, DEMI } do
			for _, dy in { 0.1, 0.6 } do
				local q = p + Vector3.new(dx, -dy, dz)
				local cellule = Vector3.new(math.floor(q.X) + 0.5, math.floor(q.Y) + 0.5, math.floor(q.Z) + 0.5) * T
				if #Workspace:GetPartBoundsInBox(CFrame.new(cellule), Vector3.one * 0.1, solides) > 0 then
					return true
				end
			end
		end
	end
	return false
end

-- Deplace le corps d'une image, axe par axe, et le cale contre les blocs (physics::move_body).
local function deplacer(pos: Vector3, vel: Vector3, dt: number): (Vector3, Vector3, boolean, boolean)
	local sol, mur = false, false
	local dist = math.max(math.abs(vel.X), math.abs(vel.Y), math.abs(vel.Z)) * dt
	local pas = math.max(math.ceil(dist / 0.4), 1)
	local sdt = dt / pas
	local x, y, z = pos.X, pos.Y, pos.Z
	local vx, vy, vz = vel.X, vel.Y, vel.Z
	for _ = 1, pas do
		y += vy * sdt
		if chevauche(Vector3.new(x, y, z), DEMI, HAUT) then
			if vy < 0 then
				y = math.floor(y) + 1
				sol = true
			else
				y = math.floor(y + HAUT) - HAUT - EPS
			end
			vy = 0
		end
		x += vx * sdt
		if chevauche(Vector3.new(x, y, z), DEMI, HAUT) then
			if vx > 0 then
				x = math.floor(x + DEMI) - DEMI - EPS
			else
				x = math.floor(x - DEMI) + 1 + DEMI + EPS
			end
			vx = 0
			mur = true
		end
		z += vz * sdt
		if chevauche(Vector3.new(x, y, z), DEMI, HAUT) then
			if vz > 0 then
				z = math.floor(z + DEMI) - DEMI - EPS
			else
				z = math.floor(z - DEMI) + 1 + DEMI + EPS
			end
			vz = 0
			mur = true
		end
	end
	return Vector3.new(x, y, z), Vector3.new(vx, vy, vz), sol, mur
end

-- La vitesse tend vers `vers`, d'autant plus vite que le frottement est fort : la vitesse en fin d'image, et
-- la vitesse moyenne pendant l'image (lib.rs, ease).
local function amortir(v: number, vers: number, garde: number): (number, number)
	local taux = math.log(garde)
	return vers + (v - vers) * garde, if math.abs(taux) < 1e-6 then v else vers + (v - vers) * (garde - 1) / taux
end

-- ---------------------------------------------------------------- l'etat du corps

local pos: Vector3? = nil
local vel = Vector3.zero
local auSol, contreMur = false, false
local vol, plane, accroupi = false, false, false
local accroupiK = 0
local verrouCourse, tapT, espaceT, sautCd, sautAvant = false, 1, 1, 0, false
local balance = 0
local vue = 0
local lacet, tangage = 0, 0
local attendu: Vector3? = nil
local envoye = ""
-- Ce que regarde le joueur, tel que la camera de Roblox le donne (avant la vue de face, qui la retourne).
local regardReel: Vector3? = nil
local dernierEnvoi = 0

-- Le chariot ou l'on est monte : la boite que le serveur place pour lui.
local vivants = Workspace:WaitForChild("Vivants")
local function chariotDe(id: number): BasePart?
	for _, x in vivants:GetDescendants() do
		if x:IsA("BasePart") and x:GetAttribute("EpicubeCreature") == id then
			return x
		end
	end
	return nil
end

-- L'oeil : la camera de Roblox le suit, a hauteur des yeux du jeu.
local oeil = Instance.new("Part")
oeil.Name = "EpicubeOeil"
oeil.Anchored = true
oeil.CanCollide = false
oeil.CanQuery = false
oeil.CanTouch = false
oeil.Transparency = 1
oeil.Size = Vector3.one * 0.2
oeil.Parent = Workspace

local function regler(perso: Model)
	-- Le corps de Roblox ne bouge plus de lui-meme : c'est ce script qui le place, a chaque image.
	local humain = perso:WaitForChild("Humanoid", 10) :: Humanoid?
	if humain then
		humain.PlatformStand = true
		humain.AutoRotate = false
	end
	for _, x in perso:GetDescendants() do
		if x:IsA("BasePart") then
			x.CanCollide = false
		end
	end
	perso.DescendantAdded:Connect(function(x)
		if x:IsA("BasePart") then
			x.CanCollide = false
		end
	end)
	pos, attendu = nil, nil
	vel = Vector3.zero
end
moi.CharacterAdded:Connect(regler)
if moi.Character then
	task.spawn(regler, moi.Character)
end

-- La vue (F5) : a la premiere personne, de dos, de face.
local function appliquerVue()
	local camera = Workspace.CurrentCamera
	Partage.vue = vue
	camera.CameraSubject = oeil
	if vue == 0 then
		moi.CameraMode = Enum.CameraMode.LockFirstPerson
		moi.CameraMinZoomDistance = 0.5
		moi.CameraMaxZoomDistance = 0.5
	else
		moi.CameraMode = Enum.CameraMode.Classic
		moi.CameraMinZoomDistance = 4 * T
		moi.CameraMaxZoomDistance = 4 * T
	end
end
UserInputService.InputBegan:Connect(function(entree, prise)
	if not prise and Touches.est("vue", entree.KeyCode) and moi:GetAttribute("EpicubeOptions") ~= true then
		vue = (vue + 1) % 3
		appliquerVue()
	end
end)
task.defer(appliquerVue)

-- Au doigt, deux boutons du jeu de plus (touch.rs) : « Vue », et « Bas » qui accroupit ou releve.
local ContextActionService = game:GetService("ContextActionService")
ContextActionService:BindAction("EpicubeVue", function(_, etat)
	if etat == Enum.UserInputState.Begin then
		vue = (vue + 1) % 3
		appliquerVue()
	end
	return Enum.ContextActionResult.Pass
end, true)
ContextActionService:SetTitle("EpicubeVue", "Vue")
ContextActionService:BindAction("EpicubeBas", function(_, etat)
	if etat == Enum.UserInputState.Begin then
		moi:SetAttribute("EpicubeBoutonAccroupi", moi:GetAttribute("EpicubeBoutonAccroupi") ~= true)
	end
	return Enum.ContextActionResult.Pass
end, true)
ContextActionService:SetTitle("EpicubeBas", "Bas")

local controles: any = nil
task.spawn(function()
	local ok, module = pcall(function()
		return require(moi:WaitForChild("PlayerScripts"):WaitForChild("PlayerModule"))
	end)
	if ok and module then
		controles = module:GetControls()
	end
end)

local function touche(...: Enum.KeyCode): boolean
	for _, k in { ... } do
		if UserInputService:IsKeyDown(k) then
			return true
		end
	end
	return false
end

RunService:BindToRenderStep("EpicubeMouvement", Enum.RenderPriority.Input.Value + 1, function(dt)
	dt = math.min(dt, 0.1)
	local perso = moi.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	local humain = perso and perso:FindFirstChildOfClass("Humanoid")
	local camera = Workspace.CurrentCamera
	-- Mort (l'ecran de mort du jeu attend) : le corps ne bouge plus.
	if not racine or not humain or not camera or (moi:GetAttribute("EpicubeVie") or 20) <= 0 then
		return
	end
	-- Roblox remet parfois sa camera en position fixe (apres un long deplacement) : elle suit toujours l'oeil.
	if camera.CameraType ~= Enum.CameraType.Custom then
		camera.CameraType = Enum.CameraType.Custom
	end
	if camera.CameraSubject ~= oeil then
		camera.CameraSubject = oeil
	end
	local hauteur = humain.HipHeight + racine.Size.Y / 2
	local ici = (racine.Position - Vector3.new(0, hauteur, 0)) / T
	-- Le serveur tient le corps (le monde se charge) ou vient de le deplacer : on repart de la.
	if racine.Anchored or not pos or (attendu and (racine.Position - attendu).Magnitude > 2) then
		pos = ici
		vel = Vector3.zero
		oeil.Position = racine.Position + Vector3.new(0, (YEUX * T) - hauteur, 0)
		if racine.Anchored then
			return
		end
	end
	local p = pos :: Vector3
	local regard = if vue == 2 and regardReel then regardReel else camera.CFrame.LookVector
	lacet = math.atan2(regard.X, regard.Z)
	tangage = math.asin(math.clamp(regard.Y, -1, 1))
	local avant = Vector3.new(math.sin(lacet), 0, math.cos(lacet))
	local droite = Vector3.new(-math.cos(lacet), 0, math.sin(lacet))
	local mode = moi:GetAttribute("EpicubeMode") or 0
	local faim = moi:GetAttribute("EpicubeFaim") or 20
	local menu = moi:GetAttribute("EpicubeMenu") == true
		or moi:GetAttribute("EpicubeEcranMod") == true
		or moi:GetAttribute("EpicubeOptions") == true

	-- Ce que veut le joueur : clavier, manette ou doigt (le module de commandes de Roblox les reunit).
	local direction = Vector3.zero
	-- Au clavier, les touches choisies dans les parametres ; a la manette et au doigt, celles de Roblox.
	local clavier = UserInputService:GetLastInputType() == Enum.UserInputType.Keyboard
		or UserInputService:GetLastInputType() == Enum.UserInputType.MouseMovement
		or string.find(UserInputService:GetLastInputType().Name, "MouseButton") ~= nil
	if clavier and not menu and not UserInputService:GetFocusedTextBox() then
		local mx = (if Touches.tenue("droite") then 1 else 0) - (if Touches.tenue("gauche") then 1 else 0)
		local mz = (if Touches.tenue("avancer") then 1 else 0) - (if Touches.tenue("reculer") then 1 else 0)
		direction = droite * mx + avant * mz
		if direction.Magnitude > 1 then
			direction = direction.Unit
		end
	elseif controles and not menu then
		local mv = controles:GetMoveVector()
		direction = droite * mv.X + avant * -mv.Z
		if direction.Magnitude > 1 then
			direction = direction.Unit
		end
	end
	local saut = not menu
		and (
			Touches.tenue("sauter")
			or touche(Enum.KeyCode.ButtonA)
			or (humain.Jump and not clavier)
			or moi:GetAttribute("EpicubeSaut") == true
		)
	humain.Jump = false
	local enAvant = direction:Dot(avant) > 0.5
	tapT += dt
	if not menu and Touches.tenue("avancer") and tapT > 0.05 then
		-- Deux appuis rapproches sur « avancer » font courir.
		if not UserInputService:GetFocusedTextBox() and tapT < 0.3 then
			verrouCourse = true
		end
	end
	if not enAvant or contreMur or faim <= 6 then
		verrouCourse = false
	end
	local course = (
		Touches.tenue("courir")
		or touche(Enum.KeyCode.ButtonL3)
		or moi:GetAttribute("EpicubeCourse") == true
		or verrouCourse
	)
		and faim > 6
		and enAvant
	local bas = not menu
		and (
			Touches.tenue("descendre")
			or touche(Enum.KeyCode.ButtonR3)
			or moi:GetAttribute("EpicubeBoutonAccroupi") == true
		)

	local dansEau = blocEn(p + Vector3.new(0, 0.1, 0)) == EAU or blocEn(p + Vector3.new(0, 1.2, 0)) == EAU
	accroupi = bas and not vol and not plane and not dansEau and mode ~= 3
	course = course and not accroupi
	local robe = moi:GetAttribute(`EpicubeObjet{ROBE}`) == true
	local nouveauSaut = saut and not sautAvant
	espaceT += dt
	if nouveauSaut then
		if espaceT < 0.3 and mode == 1 then
			vol = not vol
		end
		espaceT = 0
	end
	if mode == 3 then
		vol = true
	elseif mode ~= 1 then
		vol = false
	end
	sautAvant = saut
	if not plane and robe and nouveauSaut and not auSol and not dansEau and not vol and vel.Y < -2 then
		plane = true
	elseif plane and (not robe or auSol or dansEau or vol) then
		plane = false
	end

	-- En chariot : on suit le chariot, on regarde ou l'on veut, sauter fait descendre (lib.rs).
	local chariot = moi:GetAttribute("EpicubeChariot")
	local ancre = if typeof(chariot) == "number" then chariotDe(chariot) else nil
	if ancre then
		p = (ancre.Position - Vector3.new(0, ancre.Size.Y / 2, 0)) / T + Vector3.new(0, 0.3, 0)
		vel, auSol, contreMur, vol, plane, accroupi = Vector3.zero, true, false, false, false, false
		if nouveauSaut then
			Geste:FireServer("interagit", chariot)
		end
	else
		if vol then
			local vitesse = if course then 28 else 12
			vel = direction * vitesse + Vector3.new(0, ((if saut then 1 else 0) - (if bas then 1 else 0)) * 10, 0)
		elseif plane then
			-- On file la ou l'on regarde : piquer fait prendre de la vitesse, cabrer la rend en hauteur.
			local vue3 =
				Vector3.new(math.sin(lacet) * math.cos(tangage), math.sin(tangage), math.cos(lacet) * math.cos(tangage))
			local vitesse = math.clamp(vel.Magnitude + (-vue3.Y * 22 - 0.6 - vel.Magnitude * 0.03) * dt, 4, 45)
			local chute = 1.6 + math.max(9 - vitesse, 0) * 0.9
			local voulu = vue3 * vitesse - Vector3.new(0, chute, 0)
			vel += (voulu - vel) * math.min(3 * dt, 1)
		else
			local ticks = dt * 20
			local vitesse = if course then 5.612 else 4.317
			local dessous = blocEn(p - Vector3.new(0, 0.1, 0))
			if dessous == SABLE_DES_AMES then
				vitesse *= 0.58
			end
			if moi:GetAttribute("EpicubeGarde") == true or moi:GetAttribute("EpicubeVise") == true then
				vitesse *= 0.35
			end
			if accroupi then
				vitesse *= 0.3
			end
			local frottement, limite
			if dansEau then
				frottement, limite = 0.8, vitesse * 0.51
			elseif auSol then
				frottement, limite = (if dessous == GLACE then 0.8918 else 0.546), vitesse
			else
				frottement, limite = 0.91, vitesse * 1.03
			end
			local garde = frottement ^ ticks
			local _, mx = amortir(vel.X, direction.X * limite, garde)
			local _, mz = amortir(vel.Z, direction.Z * limite, garde)
			local vy = vel.Y
			if dansEau then
				-- On coule doucement ; « sauter » fait remonter, et contre une berge on se hisse.
				local _, my = amortir(vy, if saut then 1.6 else -1.6, garde)
				vy = my
				if saut and contreMur then
					vy = 7
				end
			else
				sautCd -= dt
				if not saut then
					sautCd = 0
				end
				if saut and auSol and sautCd <= 0 then
					vy = 9.2474
					sautCd = 0.5
					if course then
						mx += avant.X * 4
						mz += avant.Z * 4
					end
				end
				local _, my = amortir(vy, -78.4, 0.98 ^ ticks)
				vy = my
				if auSol and vy <= 0 then
					vy = math.min(vy, -0.005 / math.max(dt, 1e-4))
				end
			end
			vel = Vector3.new(mx, vy, mz)
		end

		if mode == 3 then
			-- Un spectateur traverse les murs.
			p += vel * dt
			auSol, contreMur = false, false
		else
			if accroupi and auSol and vel.Y <= 0 then
				-- Le pas qui ferait quitter le sol est retenu, un axe apres l'autre.
				if not tient(p + Vector3.new(vel.X * dt, 0, 0)) then
					vel = Vector3.new(0, vel.Y, vel.Z)
				end
				if not tient(p + Vector3.new(vel.X, 0, vel.Z) * dt) then
					vel = Vector3.new(vel.X, vel.Y, 0)
				end
			end
			p, vel, auSol, contreMur = deplacer(p, vel, dt)
		end
	end
	pos = p
	accroupiK += ((if accroupi then 1 else 0) - accroupiK) * math.min(dt * 10, 1)

	-- Le corps de Roblox suit, regardant ou regarde le joueur ; sa vitesse aide Roblox a le transmettre.
	local cible = p * T + Vector3.new(0, hauteur, 0)
	racine.CFrame = CFrame.new(cible) * CFrame.Angles(0, lacet + math.pi, 0)
	racine.AssemblyLinearVelocity = vel * T
	attendu = cible

	-- L'oeil : a 1,62 bloc, un peu plus bas accroupi, balance en marchant (lib.rs).
	local auPas = Vector3.new(vel.X, 0, vel.Z).Magnitude
	if auSol and not vol then
		balance += auPas * dt * 1.9
	end
	-- Le balancement se coupe dans les reglages.
	local marche = if auSol
			and not vol
			and moi:GetAttribute("EpicubeBalancement") ~= false
		then math.min(auPas, 4.5) / 4.5
		else 0
	Partage.balance, Partage.marche = balance, marche
	local yeux = (p + Vector3.new(0, YEUX - BAISSE * accroupiK, 0)) * T
	oeil.Position = yeux
		+ droite * math.sin(balance) * 0.035 * marche * T
		+ Vector3.new(0, math.abs(math.sin(balance * 2)) * 0.045 * marche * T, 0)
	-- Le champ de vision s'elargit de 15 % en courant, de 10 % en vol.
	local large = if course and auPas > 0.1 then 1.15 elseif vol then 1.1 else 1
	local champ = (moi:GetAttribute("EpicubeChamp") or 70) :: number
	camera.FieldOfView += (champ * large - camera.FieldOfView) * math.min(dt * 8, 1)

	-- Ce que la partie doit savoir du corps.
	moi:SetAttribute("EpicubeTangage", tangage)
	moi:SetAttribute("EpicubeAuSol", auSol)
	moi:SetAttribute("EpicubeAccroupiCorps", accroupi)
	-- En pleine course : un coup porte en courant fait reculer plus loin.
	moi:SetAttribute("EpicubeCourt", course and auPas > 0.1)
	local etat = `{auSol}{accroupi}{vol}{plane}`
	if etat ~= envoye or os.clock() - dernierEnvoi > 0.2 then
		envoye, dernierEnvoi = etat, os.clock()
		Geste:FireServer("corps", { auSol, tangage, accroupi, vol, plane })
	end
end)

-- La vue de face (F5 deux fois) : la camera se place devant le joueur et le regarde.
RunService:BindToRenderStep("EpicubeVueDeFace", Enum.RenderPriority.Camera.Value + 1, function()
	if vue ~= 2 then
		return
	end
	local camera = Workspace.CurrentCamera
	-- La camera de Roblox se place derriere le joueur : on la met devant, tournee vers lui.
	local regard = (oeil.Position - camera.CFrame.Position).Unit
	regardReel = regard
	local tete = oeil.Position
	camera.CFrame = CFrame.lookAt(tete + regard * 4 * T, tete)
end)

-- Un coup recu fait pencher la tete un instant (lib.rs : 0,4 s, jusqu'a 0,12 radian).
local secousse = 0
local vieAvant = 20
moi:GetAttributeChangedSignal("EpicubeVie"):Connect(function()
	local vie = (moi:GetAttribute("EpicubeVie") or 20) :: number
	if vie < vieAvant - 0.01 and vie > 0 then
		secousse = 0.4
	end
	vieAvant = vie
end)
RunService:BindToRenderStep("EpicubeSecousse", Enum.RenderPriority.Camera.Value + 2, function(dt)
	if secousse <= 0 then
		return
	end
	secousse = math.max(secousse - dt, 0)
	local k = math.clamp(secousse / 0.4, 0, 1)
	local roulis = math.sin((1 - k) ^ 2 * math.pi) * 0.12
	local camera = Workspace.CurrentCamera
	camera.CFrame *= CFrame.Angles(0, 0, roulis)
end)
