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
-- Les modeles 16 a 31 (dist/roblox/planche-modeles2.png).
Images.modeles2 = 0
-- Les modeles 32 a 47 (dist/roblox/planche-modeles3.png).
Images.modeles3 = 0
-- Les modeles 48 a 63 (dist/roblox/planche-modeles4.png).
Images.modeles4 = 0
-- Les modeles 64 a 79 (dist/roblox/planche-modeles5.png).
Images.modeles5 = 0
-- Les modeles 80 a 95 (dist/roblox/planche-modeles6.png).
Images.modeles6 = 0
-- Les modeles 96 a 111 (dist/roblox/planche-modeles7.png).
Images.modeles7 = 0
-- Les modeles 112 a 127 (dist/roblox/planche-modeles8.png).
Images.modeles8 = 0

-- Les objets en volume, tels qu'on les tient (dist/roblox/planche-objets.png).
Images.objets = 77023018634610
-- La suite des objets, quand la premiere planche est pleine (dist/roblox/planche-objets2.png).
Images.objets2 = 0
-- Et la suivante (dist/roblox/planche-objets3.png).
Images.objets3 = 0

-- Le soleil et la lune du ciel (dist/roblox/images/t165.png et t166.png) : le ciel de Roblox ne prend que
-- des images envoyees, pas des images decoupees.
Images.soleil = 121077930927722
Images.lune = 109075455632910

-- Les sons (dist/roblox/sons/) : les bruitages mis bout a bout, puis chaque ambiance et chaque musique.
-- 0 : pas encore envoye. Dans Studio, l'experience lit alors les fichiers sur le disque.
Images.sons = {
	bruitages = 120285356265423,
	ambiances = {
		eau = 99243243932163,
		feu = 76104405503773,
		grotte = 99344730321817,
		jour = 76031965813854,
		lave = 126189816179647,
		nuit = 134211287137970,
		sous_eau = 89405545943068,
		vent = 118741681172745,
		yomi = 97863159307094,
	},
	musiques = {
		boss_1 = 115345778580348,
		ciel_1 = 128585206954466,
		jour_1 = 100169406911610,
		jour_2 = 136641470124942,
		jour_3 = 104462634234463,
		jour_4 = 117272367490720,
		jour_5 = 91429163965427,
		jour_6 = 77048629442090,
		menu_1 = 80370118580473,
		mort_1 = 95798062787187,
		yomi_1 = 137034639329806,
	},
}

return Images
