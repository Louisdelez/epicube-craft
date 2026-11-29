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
local function viser(): (Vector3?, Vector3?, number?)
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
		return nil, nil, creature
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

local function casser(_, etat: Enum.UserInputState)
	if etat ~= Enum.UserInputState.Begin then
		return Enum.ContextActionResult.Pass
	end
	local bloc, _, creature = viser()
	if creature then
		Geste:FireServer("frappe", creature)
	elseif bloc then
		Geste:FireServer("creuse", bloc)
	end
	return Enum.ContextActionResult.Pass
end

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

-- ---------------------------------------------------------------- l'ecran : barre rapide et phrases

local ecran = Instance.new("ScreenGui")
ecran.Name = "Epicube"
ecran.ResetOnSpawn = false
ecran.IgnoreGuiInset = false
ecran.Parent = moi:WaitForChild("PlayerGui")

local barre = Instance.new("Frame")
barre.AnchorPoint = Vector2.new(0.5, 1)
barre.Position = UDim2.new(0.5, 0, 1, -10)
barre.Size = UDim2.fromOffset(9 * 46 + 4, 50)
barre.BackgroundColor3 = Color3.fromRGB(18, 18, 26)
barre.BackgroundTransparency = 0.25
barre.BorderSizePixel = 0
barre.Parent = ecran

local cases = {}
local choisie = 1
for i = 1, 9 do
	local bouton = Instance.new("TextButton")
	bouton.Position = UDim2.fromOffset(4 + (i - 1) * 46, 4)
	bouton.Size = UDim2.fromOffset(42, 42)
	bouton.BackgroundColor3 = Color3.fromRGB(40, 40, 54)
	bouton.BorderSizePixel = 0
	bouton.Text = ""
	bouton.AutoButtonColor = false
	bouton.Parent = barre
	local pastille = Instance.new("Frame")
	pastille.AnchorPoint = Vector2.new(0.5, 0.5)
	pastille.Position = UDim2.fromScale(0.5, 0.5)
	pastille.Size = UDim2.fromOffset(26, 26)
	pastille.BorderSizePixel = 0
	pastille.Visible = false
	pastille.Parent = bouton
	local nombre = Instance.new("TextLabel")
	nombre.BackgroundTransparency = 1
	nombre.Size = UDim2.fromScale(1, 1)
	nombre.TextXAlignment = Enum.TextXAlignment.Right
	nombre.TextYAlignment = Enum.TextYAlignment.Bottom
	nombre.Font = Enum.Font.GothamBold
	nombre.TextSize = 13
	nombre.TextColor3 = Color3.new(1, 1, 1)
	nombre.TextStrokeTransparency = 0.3
	nombre.Text = ""
	nombre.Parent = bouton
	local tour = Instance.new("UIStroke")
	tour.Color = Color3.fromRGB(255, 220, 110)
	tour.Thickness = 2
	tour.Enabled = i == 1
	tour.Parent = bouton
	cases[i] = { bouton = bouton, pastille = pastille, nombre = nombre, tour = tour }
end

local function choisir(i: number)
	choisie = i
	for k, c in cases do
		c.tour.Enabled = k == i
	end
	Geste:FireServer("case", i - 1)
end
for i, c in cases do
	c.bouton.Activated:Connect(function()
		choisir(i)
	end)
end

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
	end
end)

-- Les phrases toutes faites : un bouton, puis la liste. Le bouton n'existe que si Roblox permet au joueur de discuter.
local ouvrir = Instance.new("TextButton")
ouvrir.AnchorPoint = Vector2.new(0, 1)
ouvrir.Position = UDim2.new(0, 10, 1, -10)
ouvrir.Size = UDim2.fromOffset(110, 36)
ouvrir.BackgroundColor3 = Color3.fromRGB(180, 52, 44)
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
liste.BackgroundColor3 = Color3.fromRGB(18, 18, 26)
liste.BackgroundTransparency = 0.1
liste.BorderSizePixel = 0
liste.Visible = false
liste.Parent = ecran
for i, phrase in Reglages.Phrases do
	local ligne = Instance.new("TextButton")
	ligne.Position = UDim2.fromOffset(3, 3 + (i - 1) * 30)
	ligne.Size = UDim2.new(1, -6, 0, 27)
	ligne.BackgroundColor3 = Color3.fromRGB(40, 40, 54)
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

-- Un message quand la partie n'est pas joignable.
local avis = Instance.new("TextLabel")
avis.AnchorPoint = Vector2.new(0.5, 0)
avis.Position = UDim2.new(0.5, 0, 0, 12)
avis.Size = UDim2.fromOffset(420, 34)
avis.BackgroundColor3 = Color3.fromRGB(18, 18, 26)
avis.BackgroundTransparency = 0.2
avis.BorderSizePixel = 0
avis.Font = Enum.Font.GothamBold
avis.TextSize = 15
avis.TextColor3 = Color3.new(1, 1, 1)
avis.Text = "Connexion à la partie…"
avis.Parent = ecran

ReplicatedStorage:GetAttributeChangedSignal("EpicubeOrigine"):Connect(function()
	avis.Visible = false
end)
if ReplicatedStorage:GetAttribute("EpicubeOrigine") then
	avis.Visible = false
end

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any)
	if quoi == "barre" then
		avis.Visible = false
		for i, c in cases do
			local contenu = a[i]
			if contenu then
				c.pastille.BackgroundColor3 = contenu.couleur
				c.pastille.Visible = true
				c.nombre.Text = if contenu.nombre > 1 then tostring(contenu.nombre) else ""
			else
				c.pastille.Visible = false
				c.nombre.Text = ""
			end
		end
	elseif quoi == "bulle" then
		-- Une phrase toute faite au-dessus de celui qui la dit : le texte vient de l'experience, pas du reseau.
		local phrase = Reglages.Phrases[b]
		if phrase and typeof(a) == "Instance" and a:IsA("BasePart") then
			TextChatService:DisplayBubble(a, phrase)
		end
	elseif quoi == "ferme" then
		avis.Text = "La partie s'est fermée. Nouvel essai…"
		avis.Visible = true
	end
end)
