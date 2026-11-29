--!strict
-- Le monde de ce joueur : le serveur lui donne les tranches du monde ou il se trouve (la surface, Yomi ou
-- Takamagahara), et il les dessine lui-meme (Dessin.luau).
local ReplicatedStorage = game:GetService("ReplicatedStorage")

local Dessin = require(script.Parent:WaitForChild("Dessin"))
local Etat = ReplicatedStorage:WaitForChild("EpicubeLiens"):WaitForChild("Etat") :: RemoteEvent

Etat.OnClientEvent:Connect(function(quoi: string, a: any, b: any, c: any, d: any)
	if quoi == "tranche" then
		Dessin.tranche(a, b, c, d)
	elseif quoi == "tranches" then
		for _, t in a do
			Dessin.tranche(t[1], t[2], t[3], t[4])
		end
	elseif quoi == "morceauParti" then
		Dessin.morceauParti(a, b)
	elseif quoi == "monde" then
		Dessin.toutEffacer()
	elseif quoi == "palette" then
		Dessin.palette(a)
	elseif quoi == "attendsSol" then
		Dessin.attendreLeSol(a)
	end
end)
