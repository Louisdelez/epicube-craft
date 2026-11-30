--!strict
-- Ce que les scripts du joueur se disent d'une image a l'autre, sans passer par des attributs.
local Partage = {
	-- Mouvement : la vue (0 : a la premiere personne, 1 : de dos, 2 : de face), le pas du balancement et son
	-- ampleur (de 0 a 1, nulle a l'arret, en l'air ou quand le reglage le coupe).
	vue = 0,
	balance = 0,
	marche = 0,
	-- Jeu : l'objet tenu (0 : rien), la tension de l'arc en secondes, le temps depuis le dernier coup porte.
	enMain = 0,
	tension = 0,
	depuisCoup = 10,
}

return Partage
