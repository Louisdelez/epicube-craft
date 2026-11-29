--!strict
-- Decodage du base64 : le pont envoie ainsi les boites du monde.
local Base64 = {}

local valeur = table.create(256, 0)
do
	local lettres = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
	for i = 1, #lettres do
		valeur[string.byte(lettres, i) + 1] = i - 1
	end
end

function Base64.decoder(texte: string): buffer
	local n = #texte
	if n == 0 then
		return buffer.create(0)
	end
	local fin = 0
	if string.byte(texte, n) == 61 then
		fin += 1
	end
	if string.byte(texte, n - 1) == 61 then
		fin += 1
	end
	local taille = n // 4 * 3 - fin
	local sortie = buffer.create(taille)
	local o = 0
	for i = 1, n, 4 do
		local a, b, c, d = string.byte(texte, i, i + 3)
		local bloc = valeur[a + 1] * 262144 + valeur[b + 1] * 4096 + valeur[(c or 61) + 1] * 64 + valeur[(d or 61) + 1]
		if o < taille then
			buffer.writeu8(sortie, o, bloc // 65536)
		end
		if o + 1 < taille then
			buffer.writeu8(sortie, o + 1, bloc // 256 % 256)
		end
		if o + 2 < taille then
			buffer.writeu8(sortie, o + 2, bloc % 256)
		end
		o += 3
	end
	return sortie
end

return Base64
