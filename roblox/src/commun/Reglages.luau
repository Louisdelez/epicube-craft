--!strict
-- Reglages d'Epicube Craft dans Roblox, communs au serveur et au joueur.
local Reglages = {}

-- Le pont d'Epicube Craft. Dans Studio, pour les essais, c'est celui qui tourne sur l'ordinateur.
Reglages.Pont = "https://epicube.ch/pont"
Reglages.PontStudio = "http://127.0.0.1:8090/pont"

-- Nom du secret de l'experience qui contient la cle du pont (Parametres du jeu > Securite > Secrets).
Reglages.Secret = "epicube_pont"
-- Dans Studio seulement, quand le secret n'est pas regle : la cle du pont d'essai local.
Reglages.CleStudio = "cle-d-essai-du-pont-0123456789"

-- Cote d'un bloc, en unites de Roblox. Un personnage de Roblox mesure environ 5 unites, un joueur
-- d'Epicube Craft 1,8 bloc : a 3 unites le bloc, les proportions sont les memes.
Reglages.Bloc = 3

-- Echanges avec le pont, par seconde. Roblox plafonne les requetes a 500 par minute et par serveur :
-- quatre echanges par seconde en font 240.
Reglages.Echanges = 4

-- Portee des gestes, en blocs.
Reglages.Portee = 5

-- Les phrases toutes faites. Ce sont les seuls mots qui passent entre Roblox et les autres plateformes :
-- elles sont ecrites ici, dans l'experience, et ne voyagent que par leur numero. L'ordre est celui du
-- pont et ne change jamais.
Reglages.Phrases = {
	"Bonjour !",
	"Suis-moi",
	"J'arrive",
	"Attends-moi",
	"Par ici",
	"Bien joué !",
	"Merci",
	"Oui",
	"Non",
	"À l'aide !",
	"Attention !",
	"Au revoir",
}

-- Nom des plateformes des autres joueurs, par numero (voir le jeu : shared::proto::platform).
Reglages.Plateformes = { [0] = "Ordinateur", [1] = "Mobile", [2] = "Navigateur", [3] = "Télévision", [4] = "Roblox" }

return Reglages
