-- Epicube Craft dans Roblox : ce que fait le joueur. Viser un bloc, le casser, en poser un, choisir une
-- case de sa barre, et envoyer une phrase toute faite. Tout passe par le serveur de l'experience, qui
-- verifie chaque geste avant de le transmettre a la partie.
local ContextActionService = game:GetService("ContextActionService")
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local TextChatService = game:GetService("TextChatService")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local Reglages = require(ReplicatedStorage:WaitForChild("Epicube"):WaitForChild("Reglages"))
local liens = ReplicatedStorage:WaitForChild("EpicubeLiens")
local Geste = liens:WaitForChild("Geste") :: RemoteEvent
local Etat = liens:WaitForChild("Etat") :: RemoteEvent
local T = Reglages.Bloc
local moi = Players.LocalPlayer
local monde = Workspace:WaitForChild("Monde")
local vivants = Workspace:WaitForChild("Vivants")

-- ---------------------------------------------------------------- viser

local cadre = Instance.new("SelectionBox")
cadre.LineThickness = 0.02
cadre.Color3 = Color3.new(0, 0, 0)
cadre.Transparency = 0.35
cadre.SurfaceTransparency = 1
local cible = Instance.new("Part")
cible.Anchored = true
cible.CanCollide = false
cible.CanQuery = false
cible.Transparency = 1
cible.Size = Vector3.new(T, T, T) * 1.01
cible.Parent = Workspace
cadre.Adornee = cible
cadre.Parent = cible

local filtre = RaycastParams.new()
filtre.FilterType = Enum.RaycastFilterType.Include
filtre.FilterDescendantsInstances = { monde, vivants }

-- Le bloc vise et la case libre devant lui, en blocs comptes depuis l'origine de Roblox ; ou la creature visee.
local function viser(): (Vector3?, Vector3?, number?, number?)
	local camera = Workspace.CurrentCamera
	local perso = moi.Character
	local racine = perso and perso:FindFirstChild("HumanoidRootPart") :: BasePart?
	if not camera or not racine then
		return nil, nil, nil
	end
	-- A la souris, on vise sous le curseur ; au doigt ou a la manette, au milieu de l'ecran.
	local point = camera.ViewportSize / 2
	if UserInputService.MouseEnabled and UserInputService:GetLastInputType() ~= Enum.UserInputType.Touch then
		point = UserInputService:GetMouseLocation()
	end
	local rayon = camera:ViewportPointToRay(point.X, point.Y)
	local touche = Workspace:Raycast(rayon.Origin, rayon.Direction * 400, filtre)
	if not touche then
		return nil, nil, nil
	end
	if (touche.Position - racine.Position).Magnitude > (Reglages.Portee + 1.5) * T then
		return nil, nil, nil
	end
	local creature = touche.Instance:GetAttribute("EpicubeCreature")
	if creature then
		return nil, nil, creature, nil
	end
	local autre = touche.Instance:GetAttribute("EpicubeJoueur")
	if autre then
		return nil, nil, nil, autre
	end
	local dedans = touche.Position - touche.Normal * (T * 0.05)
	local devant = touche.Position + touche.Normal * (T * 0.05)
	local function enBlocs(p: Vector3): Vector3
		return Vector3.new(math.floor(p.X / T), math.floor(p.Y / T), math.floor(p.Z / T))
	end
	return enBlocs(dedans), enBlocs(devant), nil
end

RunService.RenderStepped:Connect(function()
	local bloc = viser()
	if bloc then
		cible.Position = (bloc + Vector3.new(0.5, 0.5, 0.5)) * T
		cadre.Visible = true
	else
		cadre.Visible = false
	end
end)

-- Casser demande du temps, comme partout ailleurs : tant que le bouton reste enfonce, on redemande le bloc
-- vise quatre fois par seconde, et la partie le casse quand la duree y est. Un coup, lui, part a l'appui.
local enfonce = false
local dernier = 0

local function casser(_, etat: Enum.UserInputState)
	if etat == Enum.UserInputState.Begin then
		enfonce = true
		dernier = os.clock()
		local bloc, _, creature, autre = viser()
		if creature then
			Geste:FireServer("frappe", creature)
		elseif autre then
			Geste:FireServer("tape", autre)
		elseif bloc then
			Geste:FireServer("creuse", bloc)
		end
	elseif etat == Enum.UserInputState.End or etat == Enum.UserInputState.Cancel then
		enfonce = false
	end
	return Enum.ContextActionResult.Pass
end

RunService.Heartbeat:Connect(function()
	if not enfonce or os.clock() - dernier < 0.25 then
		return
	end
	dernier = os.clock()
	local bloc = viser()
	if bloc then
		Geste:FireServer("creuse", bloc)
	end
end)

local function poser(_, etat: Enum.UserInputState)
	if etat ~= Enum.UserInputState.Begin then
		return Enum.ContextActionResult.Pass
	end
	local bloc, devant = viser()
	if bloc and devant then
		Geste:FireServer("pose", bloc, devant)
	end
	return Enum.ContextActionResult.Pass
end

ContextActionService:BindAction("EpicubeCasser", casser, true, Enum.UserInputType.MouseButton1, Enum.KeyCode.ButtonR2)
ContextActionService:BindAction("EpicubePoser", poser, true, Enum.UserInputType.MouseButton2, Enum.KeyCode.ButtonL2)
ContextActionService:SetTitle("EpicubeCasser", "Casser")
ContextActionService:SetTitle("EpicubePoser", "Poser")

-- ---------------------------------------------------------------- l'ecran : barre rapide, sac, recettes, phrases

local Objets = require(ReplicatedStorage.Epicube:WaitForChild("Objets"))
local SOMBRE = Color3.fromRGB(18, 18, 26)
local CASE = Color3.fromRGB(40, 40, 54)
local OR = Color3.fromRGB(255, 220, 110)
local ROUGE = Color3.fromRGB(180, 52, 44)

local ecran = Instance.new("ScreenGui")
ecran.Name = "Epicube"
ecran.ResetOnSpawn = false
ecran.Parent = moi:WaitForChild("PlayerGui")

-- Le contenu du sac (36 cases : les neuf premieres sont la barre rapide) et ce que tient le curseur.
local sac: { any } = table.create(36, 0)
local tenu: any = 0
local choisie = 1
-- 0 : rien d'ouvert ; 1 : le sac ; 2 : l'etabli.
local fenetre = 0

local function nouvelleCase(parent: Instance, taille: number): (TextButton, Frame, TextLabel)
	local bouton = Instance.new("TextButton")
	bouton.Size = UDim2.fromOffset(taille, taille)
	bouton.BackgroundColor3 = CASE
	bouton.BorderSizePixel = 0
	bouton.Text = ""
	bouton.AutoButtonColor = false
	bouton.Parent = parent
	local pastille = Instance.new("Frame")
	pastille.AnchorPoint = Vector2.new(0.5, 0.5)
	pastille.Position = UDim2.fromScale(0.5, 0.5)
	pastille.Size = UDim2.fromScale(0.62, 0.62)
	pastille.BorderSizePixel = 0
	pastille.Visible = false
	pastille.Parent = bouton
	local nombre = Instance.new("TextLabel")
	nombre.BackgroundTransparency = 1
	nombre.Size = UDim2.new(1, -3, 1, -2)
	nombre.TextXAlignment = Enum.TextXAlignment.Right
	nombre.TextYAlignment = Enum.TextYAlignment.Bottom
	nombre.Font = Enum.Font.GothamBold
	nombre.TextSize = 13
	nombre.TextColor3 = Color3.new(1, 1, 1)
	nombre.TextStrokeTransparency = 0.3
	nombre.Text = ""
	nombre.Parent = bouton
	return bouton, pastille, nombre
end

local function remplir(pastille: Frame, nombre: TextLabel, contenu: any)
	if typeof(contenu) == "table" then
		local info = Objets.objets[contenu[1]]
		pastille.BackgroundColor3 = if info then info.couleur else Color3.fromRGB(190, 190, 200)
		pastille.Visible = true
		nombre.Text = if contenu[2] > 1 then tostring(contenu[2]) else ""
	else
		pastille.Visible = false
		nombre.Text = ""
	end
end

local function nomDe(contenu: any): string
	if typeof(contenu) ~= "table" then
		return ""
	end
	local info = Objets.objets[contenu[1]]
	return if info then info.nom else "Objet"
end

-- La barre rapide, en bas de l'ecran, et le nom de l'objet tenu.
local barre = Instance.new("Frame")
barre.AnchorPoint = Vector2.new(0.5, 1)
barre.Position = UDim2.new(0.5, 0, 1, -10)
barre.Size = UDim2.fromOffset(9 * 46 + 4, 50)
barre.BackgroundColor3 = SOMBRE
barre.BackgroundTransparency = 0.25
barre.BorderSizePixel = 0
barre.Parent = ecran
local nomTenu = Instance.new("TextLabel")
nomTenu.AnchorPoint = Vector2.new(0.5, 1)
nomTenu.Position = UDim2.new(0.5, 0, 1, -64)
nomTenu.Size = UDim2.fromOffset(300, 20)
nomTenu.BackgroundTransparency = 1
nomTenu.Font = Enum.Font.GothamBold
nomTenu.TextSize = 15
nomTenu.TextColor3 = Color3.new(1, 1, 1)
nomTenu.TextStrokeTransparency = 0.4
nomTenu.Text = ""
nomTenu.Parent = ecran

local rapides = {}
for i = 1, 9 do
	local bouton, pastille, nombre = nouvelleCase(barre, 42)
	bouton.Position = UDim2.fromOffset(4 + (i - 1) * 46, 4)
	local tour = Instance.new("UIStroke")
	tour.Color = OR
	tour.Thickness = 2
	tour.Enabled = i == 1
	tour.Parent = bouton
	rapides[i] = { bouton = bouton, pastille = pastille, nombre = nombre, tour = tour }
end

local function choisir(i: number)
	choisie = i
	for k, c in rapides do
		c.tour.Enabled = k == i
	end
	nomTenu.Text = nomDe(sac[i])
	Geste:FireServer("case", i - 1)
end
for i, c in rapides do
	c.bouton.Activated:Connect(function()
		choisir(i)
	end)
end

-- Le sac : ses vingt-sept cases, la barre rapide en dessous, et a droite ce que l'on peut fabriquer.
local panneau = Instance.new("Frame")
panneau.AnchorPoint = Vector2.new(0.5, 0.5)
panneau.Position = UDim2.fromScale(0.5, 0.45)
panneau.Size = UDim2.fromOffset(9 * 46 + 16 + 230, 4 * 46 + 60)
panneau.BackgroundColor3 = SOMBRE
panneau.BackgroundTransparency = 0.05
panneau.BorderSizePixel = 0
panneau.Visible = false
panneau.Parent = ecran
local titre = Instance.new("TextLabel")
titre.Position = UDim2.fromOffset(10, 6)
titre.Size = UDim2.fromOffset(300, 22)
titre.BackgroundTransparency = 1
titre.Font = Enum.Font.GothamBold
titre.TextSize = 17
titre.TextXAlignment = Enum.TextXAlignment.Left
titre.TextColor3 = OR
titre.Text = "Sac"
titre.Parent = panneau
local survol = Instance.new("TextLabel")
survol.Position = UDim2.fromOffset(120, 6)
survol.Size = UDim2.fromOffset(9 * 46 - 112, 22)
survol.BackgroundTransparency = 1
survol.Font = Enum.Font.Gotham
survol.TextSize = 14
survol.TextXAlignment = Enum.TextXAlignment.Right
survol.TextColor3 = Color3.new(1, 1, 1)
survol.Text = ""
survol.Parent = panneau

local cases = {}
for case = 0, 35 do
	local bouton, pastille, nombre = nouvelleCase(panneau, 42)
	-- En haut les cases du sac (9 a 35), en bas la barre rapide (0 a 8), un peu detachee.
	local rang = if case < 9 then 3 else (case - 9) // 9
	local colonne = case % 9
	bouton.Position = UDim2.fromOffset(8 + colonne * 46, 34 + rang * 46 + (if case < 9 then 8 else 0))
	cases[case] = { bouton = bouton, pastille = pastille, nombre = nombre }
	bouton.MouseEnter:Connect(function()
		survol.Text = nomDe(sac[case + 1])
	end)
	-- Un clic prend ou pose la pile ; un clic droit, la moitie ou un seul.
	bouton.MouseButton1Click:Connect(function()
		Geste:FireServer("clic", case, false)
	end)
	bouton.MouseButton2Click:Connect(function()
		Geste:FireServer("clic", case, true)
	end)
end

local recettes = Instance.new("ScrollingFrame")
recettes.Position = UDim2.fromOffset(9 * 46 + 16, 34)
recettes.Size = UDim2.fromOffset(222, 4 * 46 + 16)
recettes.BackgroundColor3 = Color3.fromRGB(12, 12, 18)
recettes.BorderSizePixel = 0
recettes.ScrollBarThickness = 6
recettes.CanvasSize = UDim2.fromOffset(0, 0)
recettes.Parent = panneau
local titreRecettes = Instance.new("TextLabel")
titreRecettes.Position = UDim2.fromOffset(9 * 46 + 16, 6)
titreRecettes.Size = UDim2.fromOffset(222, 22)
titreRecettes.BackgroundTransparency = 1
titreRecettes.Font = Enum.Font.GothamBold
titreRecettes.TextSize = 15
titreRecettes.TextXAlignment = Enum.TextXAlignment.Left
titreRecettes.TextColor3 = OR
titreRecettes.Text = "Fabriquer"
titreRecettes.Parent = panneau

-- Ce que tient le curseur, pres du pointeur.
local main = Instance.new("Frame")
main.Size = UDim2.fromOffset(26, 26)
main.AnchorPoint = Vector2.new(0.5, 0.5)
main.BorderSizePixel = 0
main.Visible = false
main.ZIndex = 10
main.Parent = ecran

local function compter(): { [number]: number }
	local total = {}
	for _, contenu in sac do
		if typeof(contenu) == "table" then
			total[contenu[1]] = (total[contenu[1]] or 0) + contenu[2]
		end
	end
	return total
end

-- Les recettes dont on a les ingredients. Sans etabli, seulement celles qui tiennent dans 2 x 2 cases.
local function listerRecettes()
	for _, enfant in recettes:GetChildren() do
		enfant:Destroy()
	end
	if fenetre == 0 then
		return
	end
	local total = compter()
	local rang = 0
	for index, recette in Objets.recettes do
		local possible = fenetre == 2 or not recette.grand
		if possible then
			for _, besoin in recette.faut do
				if (total[besoin[1]] or 0) < besoin[2] then
					possible = false
					break
				end
			end
		end
		if possible then
			local info = Objets.objets[recette.sortie]
			local ligne = Instance.new("TextButton")
			ligne.Position = UDim2.fromOffset(3, 3 + rang * 30)
			ligne.Size = UDim2.new(1, -12, 0, 27)
			ligne.BackgroundColor3 = CASE
			ligne.BorderSizePixel = 0
			ligne.Font = Enum.Font.Gotham
			ligne.TextSize = 14
			ligne.TextXAlignment = Enum.TextXAlignment.Left
			ligne.TextColor3 = Color3.new(1, 1, 1)
			ligne.Text = (if info then info.nom else "Objet") .. (if recette.nombre > 1 then "  ×" .. recette.nombre else "")
			ligne.Parent = recettes
			-- Le nom commence apres la pastille de couleur.
			local marge = Instance.new("UIPadding")
			marge.PaddingLeft = UDim.new(0, 30)
			marge.Parent = ligne
			local pastille = Instance.new("Frame")
			pastille.Position = UDim2.fromOffset(-25, 5)
			pastille.Size = UDim2.fromOffset(17, 17)
			pastille.BorderSizePixel = 0
			pastille.BackgroundColor3 = if info then info.couleur else Color3.fromRGB(190, 190, 200)
			pastille.Parent = ligne
			ligne.Activated:Connect(function()
				Geste:FireServer("fabrique", index)
			end)
			rang += 1
		end
	end
	recettes.CanvasSize = UDim2.fromOffset(0, rang * 30 + 6)
end

local function afficher()
	for i, c in rapides do
		remplir(c.pastille, c.nombre, sac[i])
	end
	for case, c in cases do
		remplir(c.pastille, c.nombre, sac[case + 1])
	end
	nomTenu.Text = nomDe(sac[choisie])
	if typeof(tenu) == "table" then
		local info = Objets.objets[tenu[1]]
		main.BackgroundColor3 = if info then info.couleur else Color3.fromRGB(190, 190, 200)
	end
	main.Visible = typeof(tenu) == "table" and fenetre ~= 0
	listerRecettes()
end

local function ouvrirFenetre(n: number)
	fenetre = n
	panneau.Visible = n ~= 0
	titre.Text = if n == 2 then "Établi" else "Sac"
	titreRecettes.Text = if n == 2 then "Fabriquer (établi)" else "Fabriquer"
	afficher()
end

local function basculerSac()
	if fenetre == 0 then
		Geste:FireServer("sac")
	else
		Geste:FireServer("ferme")
		ouvrirFenetre(0)
	end
end

local boutonSac = Instance.new("TextButton")
boutonSac.AnchorPoint = Vector2.new(1, 1)
boutonSac.Position = UDim2.new(1, -10, 1, -10)
boutonSac.Size = UDim2.fromOffset(90, 36)
boutonSac.BackgroundColor3 = ROUGE
boutonSac.BorderSizePixel = 0
boutonSac.Font = Enum.Font.GothamBold
boutonSac.TextSize = 15
boutonSac.TextColor3 = Color3.new(1, 1, 1)
boutonSac.Text = "Sac"
boutonSac.Parent = ecran
boutonSac.Activated:Connect(basculerSac)

RunService.RenderStepped:Connect(function()
	if main.Visible then
		local p = UserInputService:GetMouseLocation()
		main.Position = UDim2.fromOffset(p.X + 14, p.Y - 22)
	end
end)

local chiffres = { Enum.KeyCode.One, Enum.KeyCode.Two, Enum.KeyCode.Three, Enum.KeyCode.Four, Enum.KeyCode.Five, Enum.KeyCode.Six, Enum.KeyCode.Seven, Enum.KeyCode.Eight, Enum.KeyCode.Nine }
UserInputService.InputBegan:Connect(function(entree, prise)
	if prise then
		return
	end
	local i = table.find(chiffres, entree.KeyCode)
	if i then
		choisir(i)
	elseif entree.KeyCode == Enum.KeyCode.ButtonR1 then
		choisir(choisie % 9 + 1)
	elseif entree.KeyCode == Enum.KeyCode.ButtonL1 then
		choisir((choisie - 2) % 9 + 1)
	elseif entree.KeyCode == Enum.KeyCode.E or entree.KeyCode == Enum.KeyCode.ButtonY then
		basculerSac()
	elseif entree.KeyCode == Enum.KeyCode.Q then
		Geste:FireServer("jette")
	end
end)

-- Les phrases toutes faites : un bouton, puis la liste. Le bouton n'existe que si Roblox permet au joueur de discuter.
local ouvrir = Instance.new("TextButton")
ouvrir.AnchorPoint = Vector2.new(0, 1)
ouvrir.Position = UDim2.new(0, 10, 1, -10)
ouvrir.Size = UDim2.fromOffset(110, 36)
ouvrir.BackgroundColor3 = ROUGE
ouvrir.BorderSizePixel = 0
ouvrir.Font = Enum.Font.GothamBold
ouvrir.TextSize = 15
ouvrir.TextColor3 = Color3.new(1, 1, 1)
ouvrir.Text = "Phrases"
ouvrir.Visible = false
ouvrir.Parent = ecran

local liste = Instance.new("Frame")
liste.AnchorPoint = Vector2.new(0, 1)
liste.Position = UDim2.new(0, 10, 1, -52)
liste.Size = UDim2.fromOffset(170, #Reglages.Phrases * 30 + 6)
liste.BackgroundColor3 = SOMBRE
liste.BackgroundTransparency = 0.1
liste.BorderSizePixel = 0
liste.Visible = false
liste.Parent = ecran
for i, phrase in Reglages.Phrases do
	local ligne = Instance.new("TextButton")
	ligne.Position = UDim2.fromOffset(3, 3 + (i - 1) * 30)
	ligne.Size = UDim2.new(1, -6, 0, 27)
	ligne.BackgroundColor3 = CASE
	ligne.BorderSizePixel = 0
	ligne.Font = Enum.Font.Gotham
	ligne.TextSize = 14
	ligne.TextColor3 = Color3.new(1, 1, 1)
	ligne.Text = phrase
	ligne.Parent = liste
	ligne.Activated:Connect(function()
		liste.Visible = false
		Geste:FireServer("dit", i)
	end)
end
ouvrir.Activated:Connect(function()
	liste.Visible = not liste.Visible
end)

local function permission()
	ouvrir.Visible = moi:GetAttribute("EpicubeParle") == true
	if not ouvrir.Visible then
		liste.Visible = false
	end
end
moi:GetAttributeChangedSignal("EpicubeParle"):Connect(permission)
permission()

-- Un message tant que la partie n'est pas jointe.
local avis = Instance.new("TextLabel")
avis.AnchorPoint = Vector2.new(0.5, 0)
avis.Position = UDim2.new(0.5, 0, 0, 12)
avis.Size = UDim2.fromOffset(420, 34)
avis.BackgroundColor3 = SOMBRE
avis.BackgroundTransparency = 0.2
avis.BorderSizePixel = 0
avis.Font = Enum.Font.GothamBold
avis.TextSize = 15
avis.TextColor3 = Color3.new(1, 1, 1)
avis.Text = "Connexion à la partie…"
avis.Parent = ecran

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any)
	if quoi == "sac" then
		avis.Visible = false
		sac = a
		tenu = b
		afficher()
	elseif quoi == "fenetre" then
		ouvrirFenetre(a)
	elseif quoi == "bulle" then
		-- Une phrase toute faite au-dessus de celui qui la dit : le texte vient de l'experience, pas du reseau.
		local phrase = Reglages.Phrases[b]
		if phrase and typeof(a) == "Instance" and a:IsA("BasePart") then
			TextChatService:DisplayBubble(a, phrase)
		end
	elseif quoi == "ferme" then
		avis.Text = "La partie s'est fermée. Nouvel essai…"
		avis.Visible = true
		ouvrirFenetre(0)
	end
end)
