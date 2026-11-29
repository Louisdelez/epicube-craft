--!strict
-- Les images d'Epicube Craft envoyees a Roblox. Une planche rassemble toutes les textures du jeu
-- (dist/roblox/planche-N.png, ecrite par l'outil `ecrire_les_images_roblox` du client) : une seule image a
-- envoyer, que l'experience redecoupe chez chaque joueur (voir Apparence et docs/roblox.md).
-- 0 : pas encore envoyee. Dans Studio, l'experience lit alors la planche sur le disque.
local Images = {}

Images.planches = { 0 }

-- Le soleil et la lune du ciel (dist/roblox/images/t165.png et t166.png) : le ciel de Roblox ne prend que
-- des images envoyees, pas des images decoupees.
Images.soleil = 0
Images.lune = 0

return Images
