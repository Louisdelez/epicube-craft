--!strict
-- Les images d'Epicube Craft envoyees a Roblox. Une planche rassemble toutes les textures du jeu
-- (dist/roblox/planche-N.png, ecrite par l'outil `ecrire_les_images_roblox` du client) : une seule image a
-- envoyer, que l'experience redecoupe chez chaque joueur (voir Apparence et docs/roblox.md).
-- 0 : pas encore envoyee. Dans Studio, l'experience lit alors la planche sur le disque.
local Images = {}

Images.planches = { 82719662358884, 133664756612567 }

-- Le ciel du jeu a quatre moments, plus ceux des autres mondes (dist/roblox/images/ciel-<moment>-<cote|dessus|dessous>.png).
Images.ciel = {
	lever = { cote = 115695940285132, dessus = 75206063427713, dessous = 107975432668374 },
	jour = { cote = 104569082687219, dessus = 123517483416933, dessous = 116920055423794 },
	coucher = { cote = 83118969071588, dessus = 102735217126381, dessous = 95084767385652 },
	nuit = { cote = 113274352697888, dessus = 130159954426011, dessous = 73087724992697 },
	-- Le ciel fige de Yomi, celui de Takamagahara, et le bleu de sous l'eau.
	yomi = { cote = 103927566277061, dessus = 113920667063065, dessous = 117702367147690 },
	takamagahara = { cote = 119649683959602, dessus = 95274131325572, dessous = 74351385531304 },
	eau = { cote = 77014334003668, dessus = 135308150227070, dessous = 128812611198178 },
}

-- Les modeles des creatures et du joueur (dist/roblox/planche-modeles.png).
Images.modeles = 131710318083720

-- Les objets en volume, tels qu'on les tient (dist/roblox/planche-objets.png).
Images.objets = 77023018634610

-- Le soleil et la lune du ciel (dist/roblox/images/t165.png et t166.png) : le ciel de Roblox ne prend que
-- des images envoyees, pas des images decoupees.
Images.soleil = 121077930927722
Images.lune = 109075455632910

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
