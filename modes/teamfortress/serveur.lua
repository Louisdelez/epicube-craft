-- TeamFortress : deux equipes, quatre classes (eclaireur, soldat, tireur, medecin) que l'on choisit avec
-- /classe, et une mallette a aller voler dans la base adverse pour la ramener chez soi. La premiere equipe
-- a trois mallettes (reglable) gagne. On revient en jeu apres chaque mort, dans la classe choisie.
local GOAL = reglage("points_victoire", 3)
local SWITCH = reglage("changer_classe", true)   -- /classe permis
blocks.register{ id = "mallette", name = "Mallette", hardness = -1, light = 8 }
local FLAG = "teamfortress:mallette"
local score, carried = { 0, 0 }, {}     -- carried[equipe] : qui porte le trophee de cette equipe

local CLASSES = {
  eclaireur = function(p) p:give("dague_tanto", 1) p:give("kunai", 6) p:give("onigiri", 4) end,
  soldat = function(p) p:give("katana_en_fer", 1) p:give("casque_kabuto_de_fer", 1) p:give("cuirasse_do_de_fer", 1) p:give("onigiri", 2) end,
  tireur = function(p) p:give_enchanted("arc_yumi", "puissance", 2) p:give("fleche", 16) p:give("bokken", 1) end,
  medecin = function(p) p:give("katana_en_pierre", 1) p:give("pomme", 6) p:give("viande_cuite", 6) p:give("bouclier_tate", 1) end,
}
local ORDER = { "soldat", "tireur", "eclaireur", "medecin" }
local class_of = {}
local function kit(p, i)
  if not class_of[p.name] then class_of[p.name] = ORDER[(math.max(1, i) - 1) % #ORDER + 1] end
  CLASSES[class_of[p.name]](p)
  p:info("Classe : " .. class_of[p.name] .. " (/classe pour en changer)")
end
command("classe", "Choisit sa classe pour le prochain retour en jeu : eclaireur, soldat, tireur ou medecin", function(p, args)
  if not SWITCH then return "Le changement de classe est desactive pour cette partie." end
  if not CLASSES[args] then return "Classes : eclaireur, soldat, tireur, medecin." end
  class_of[p.name] = args
  return "Vous reviendrez en jeu en " .. args .. "."
end)

local function base(g, team) return g.ox + (team == 1 and -24 or 24), g.oz end

local function plant(g, team)
  local bx, bz = base(g, team)
  world.set(bx, g.oy + 1, bz, FLAG)
  carried[team] = nil
end

minigame{ id = "teamfortress", name = "TeamFortress", min = reglage("joueurs_min", 2), countdown = reglage("compte_a_rebours", 15), friendly_fire = reglage("amis_frappent", false), teams = { "Rouge", "Bleue" }, void = 14, endless = true,
  build = function(g)
    score, carried = { 0, 0 }, {}
    -- Deux bases, un terre-plein au milieu, et une chaussee qui les relie.
    world.fill(g.ox - 24, g.oy, g.oz - 2, g.ox + 24, g.oy, g.oz + 2, "pierre_de_muraille")
    world.island(g.ox, g.oy, g.oz, 6, "herbe")
    for team = 1, 2 do
      local bx, bz = base(g, team)
      world.island(bx, g.oy, bz, 5, team == 1 and "bloc_de_braise" or "bloc_de_reiseki")
      plant(g, team)
    end
    for _, o in ipairs({ { -3, -3 }, { 3, 3 }, { -3, 3 }, { 3, -3 } }) do
      world.fill(g.ox + o[1], g.oy + 1, g.oz + o[2], g.ox + o[1], g.oy + 2, g.oz + o[2], "tronc_de_cedre")
    end
  end,
  spawn = function(g, p, i, team)
    local bx, bz = base(g, team)
    p:set_home(bx + 0.5, g.oy + 2, bz + 2.5)
    p:teleport(bx + 0.5, g.oy + 1.2, bz + 2.5 + (i % 2))
    kit(p, i)
  end,
  death = function(g, p)
    -- Qui tombe avec le trophee le laisse repartir chez lui.
    for team = 1, 2 do
      if carried[team] == p.name then
        plant(g, team)
        announce("Le trophee de l'equipe " .. g:team_name(team) .. " retourne a sa base.")
      end
    end
    return true
  end,
  respawn = function(g, p) kit(p, 0) end,
  second = function(g)
    for _, p in ipairs(g:players()) do
      local mine = g:team(p)
      local theirs = mine == 1 and 2 or 1
      local x, _, z = p:pos()
      if x then
        local ex, ez = base(g, theirs)
        local hx, hz = base(g, mine)
        if not carried[theirs] and math.abs(x - ex - 0.5) < 1.6 and math.abs(z - ez - 0.5) < 1.6 then
          carried[theirs] = p.name
          world.set(ex, g.oy + 1, ez, "air")
          announce(p.name .. " emporte le trophee de l'equipe " .. g:team_name(theirs) .. " !")
        elseif carried[theirs] == p.name and math.abs(x - hx - 0.5) < 2.5 and math.abs(z - hz - 0.5) < 2.5 then
          score[mine] = score[mine] + 1
          plant(g, theirs)
          announce("Point pour l'equipe " .. g:team_name(mine) .. " ! (" .. score[1] .. " - " .. score[2] .. ")")
          if score[mine] >= GOAL then g:win("L'equipe " .. g:team_name(mine) .. " remporte la partie de TeamFortress !") end
        end
      end
    end
  end,
  status = function(g, p)
    local text = "Rouge " .. score[1] .. " - Bleue " .. score[2] .. " (en " .. GOAL .. ")"
    for team = 1, 2 do if carried[team] == p.name then text = text .. " - ramenez le trophee a votre base !" end end
    return text
  end }
