--!strict
-- Les nuages du jeu (client/src/lib.rs, push_clouds) : des grappes de boules blanches face a la camera, a
-- 250 blocs de haut, qui derivent lentement vers l'ouest. Memes cases de 12 blocs, meme bruit pour dire ou
-- il y en a, meme hasard pour leur place et leur taille. A la surface seulement, hors de l'eau, si le
-- reglage « Nuages » est sur oui.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local moi = Players.LocalPlayer
local Epicube = ReplicatedStorage:WaitForChild("Epicube")
local Reglages = require(Epicube:WaitForChild("Reglages"))
local Apparence = require(Epicube:WaitForChild("Apparence"))
local T = Reglages.Bloc

local HAUT = 250
local CASE = 12
local PUFF = 173

-- Le hasard et le bruit du jeu (shared::util), en entiers de 32 bits.
local function mul(a: number, b: number): number
	local lo, hi = b % 65536, b // 65536
	return (a * lo + ((a * hi) % 65536) * 65536) % 4294967296
end
local function hash(x: number, y: number, z: number, graine: number): number
	local h = bit32.bxor(
		graine % 4294967296,
		mul(x % 4294967296, 0x85EBCA6B),
		mul(y % 4294967296, 0xC2B2AE35),
		mul(z % 4294967296, 0x27D4EB2F)
	)
	h = bit32.bxor(h, bit32.rshift(h, 15))
	h = mul(h, 0x2C1B3C6D)
	h = bit32.bxor(h, bit32.rshift(h, 12))
	h = mul(h, 0x297A2D39)
	h = bit32.bxor(h, bit32.rshift(h, 15))
	return h
end
local function lat(x: number, y: number, graine: number): number
	return bit32.band(hash(x, y, 0, graine), 0xFFFF) / 32767.5 - 1
end
local function lisse(t: number): number
	return t * t * (3 - 2 * t)
end
local function bruit(x: number, y: number, graine: number): number
	local xf, yf = math.floor(x), math.floor(y)
	local tx, ty = lisse(x - xf), lisse(y - yf)
	local a = lat(xf, yf, graine) + (lat(xf + 1, yf, graine) - lat(xf, yf, graine)) * tx
	local b = lat(xf, yf + 1, graine) + (lat(xf + 1, yf + 1, graine) - lat(xf, yf + 1, graine)) * tx
	return a + (b - a) * ty
end
local function fbm(x: number, y: number, graine: number, octaves: number): number
	local amp, freq, somme, norme = 1, 1, 0, 0
	for o = 0, octaves - 1 do
		somme += bruit(x * freq, y * freq, (graine + o * 131) % 4294967296) * amp
		norme += amp
		amp *= 0.5
		freq *= 2
	end
	return somme / norme
end

-- Ce que l'on sait d'une case : y a-t-il un nuage, et ou, de quelle taille.
local cases: { [string]: { number }? | false } = {}
local function nuageDe(i: number, j: number): { number }?
	local cle = `{i},{j}`
	local deja = cases[cle]
	if deja ~= nil then
		return if deja then deja else nil
	end
	local res: { number }? = nil
	if fbm(i * 0.11, j * 0.11, 4242, 3) >= 0.16 then
		local h = hash(i, 0, j, 99)
		local function r(k: number): number
			return bit32.band(bit32.rshift(h, k * 6), 63) / 63
		end
		res = { (i + r(0)) * CASE, HAUT + r(1) * 8, (j + r(2)) * CASE, 7 + r(3) * 7 }
	end
	cases[cle] = res or false
	return res
end

local dossier = Instance.new("Folder")
dossier.Name = "EpicubeNuages"
dossier.Parent = Workspace.CurrentCamera
local ancre = Instance.new("Part")
ancre.Anchored = true
ancre.CanCollide = false
ancre.CanQuery = false
ancre.CanTouch = false
ancre.Transparency = 1
ancre.Size = Vector3.one
ancre.Position = Vector3.zero
ancre.Parent = dossier

-- Les images en service, par case ; celles qui attendent.
local montres: { [string]: BillboardGui } = {}
local libres: { BillboardGui } = {}
local function nouveau(): BillboardGui
	local b = table.remove(libres)
	if b then
		return b
	end
	local g = Instance.new("BillboardGui")
	g.Adornee = ancre
	g.LightInfluence = 0
	g.AlwaysOnTop = false
	g.ResetOnSpawn = false
	local i = Instance.new("ImageLabel")
	i.BackgroundTransparency = 1
	i.Size = UDim2.fromScale(1, 1)
	i.ResampleMode = Enum.ResamplerMode.Pixelated
	i.ImageTransparency = 1 - 240 / 255
	Apparence.habiller(i, PUFF)
	i.Parent = g
	return g
end

local debut = os.clock()
RunService.RenderStepped:Connect(function()
	local origine = ReplicatedStorage:GetAttribute("EpicubeOrigine")
	local camera = Workspace.CurrentCamera
	local voir = typeof(origine) == "Vector3"
		and camera ~= nil
		and moi:GetAttribute("EpicubeNuages") ~= false
		and (moi:GetAttribute("EpicubeDim") or 0) == 0
		and moi:GetAttribute("EpicubeSousEau") ~= true
	if not voir then
		for cle, g in montres do
			g.Parent = nil
			table.insert(libres, g)
			montres[cle] = nil
		end
		return
	end
	local o = origine :: Vector3
	local oeil = (camera :: Camera).CFrame.Position / T + o
	local derive = (os.clock() - debut) * 0.9
	-- Jusqu'au bout du brouillard, comme dans le jeu.
	local vueChunks = moi:GetAttribute("EpicubeVue")
	local portee = ((if typeof(vueChunks) == "number" then vueChunks else 8) * 16) - 8
	local n = math.ceil(portee / CASE) + 1
	local ci, cj = math.floor((oeil.X + derive) / CASE), math.floor(oeil.Z / CASE)
	local vus: { [string]: boolean } = {}
	for j = cj - n, cj + n do
		for i = ci - n, ci + n do
			local c = nuageDe(i, j)
			if c then
				local cle = `{i},{j}`
				vus[cle] = true
				local g = montres[cle]
				if not g then
					g = nouveau()
					local cote = 2 * c[4] * T
					g.Size = UDim2.fromScale(cote, cote)
					g.Parent = dossier
					montres[cle] = g
				end
				local monde = Vector3.new(c[1] - derive, c[2], c[3]);
				(g :: BillboardGui).StudsOffsetWorldSpace = (monde - o) * T
			end
		end
	end
	for cle, g in montres do
		if not vus[cle] then
			g.Parent = nil
			table.insert(libres, g)
			montres[cle] = nil
		end
	end
end)
