--!strict
-- Les images d'Epicube Craft envoyees a Roblox. Une planche rassemble toutes les textures du jeu
-- (dist/roblox/planche-N.png, ecrite par l'outil `ecrire_les_images_roblox` du client) : une seule image a
-- envoyer, que l'experience redecoupe chez chaque joueur (voir Apparence et docs/roblox.md).
-- 0 : pas encore envoyee. Dans Studio, l'experience lit alors la planche sur le disque.
local Images = {}

Images.planches = { 0, 0 }

-- Le ciel du jeu a quatre moments, plus ceux des autres mondes (dist/roblox/images/ciel-<moment>-<cote|dessus|dessous>.png).
Images.ciel = {
	lever = { cote = 0, dessus = 0, dessous = 0 },
	jour = { cote = 0, dessus = 0, dessous = 0 },
	coucher = { cote = 0, dessus = 0, dessous = 0 },
	nuit = { cote = 0, dessus = 0, dessous = 0 },
	-- Le ciel fige de Yomi, celui de Takamagahara, et le bleu de sous l'eau.
	yomi = { cote = 0, dessus = 0, dessous = 0 },
	takamagahara = { cote = 0, dessus = 0, dessous = 0 },
	eau = { cote = 0, dessus = 0, dessous = 0 },
}

-- Les modeles des creatures et du joueur (dist/roblox/planche-modeles.png).
Images.modeles = 0

-- Les objets en volume, tels qu'on les tient (dist/roblox/planche-objets.png).
Images.objets = 0

-- Le soleil et la lune du ciel (dist/roblox/images/t165.png et t166.png) : le ciel de Roblox ne prend que
-- des images envoyees, pas des images decoupees.
Images.soleil = 0
Images.lune = 0

-- Les sons (dist/roblox/sons/) : les bruitages mis bout a bout, puis chaque ambiance et chaque musique.
-- 0 : pas encore envoye. Dans Studio, l'experience lit alors les fichiers sur le disque.
Images.sons = {
	bruitages = 0,
	ambiances = { eau = 0, feu = 0, grotte = 0, jour = 0, lave = 0, nuit = 0, sous_eau = 0, vent = 0, yomi = 0 },
	musiques = {
		boss_1 = 0,
		ciel_1 = 0,
		jour_1 = 0,
		jour_2 = 0,
		jour_3 = 0,
		jour_4 = 0,
		jour_5 = 0,
		jour_6 = 0,
		menu_1 = 0,
		mort_1 = 0,
		yomi_1 = 0,
	},
}

return Images
