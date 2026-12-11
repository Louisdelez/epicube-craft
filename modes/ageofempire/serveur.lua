-- Age Of Empire : des royaumes a defendre comme dans Fallen Kingdoms, mais qui traversent les ages. Tout
-- le monde commence a l'age de pierre ; l'age du fer puis l'age du diamant arrivent avec le temps et
-- equipent chaque joueur encore en jeu. Tant que son coeur bat, une equipe revient apres chaque mort.
local PEACE = reglage("grace", 120)       -- secondes sans combat entre joueurs
local ASSAULT = reglage("assauts", 300)   -- secondes avant que les coeurs puissent etre attaques
local HEART = reglage("coeur", 5)         -- coups que tient un coeur
-- Deux a quatre royaumes, au choix de l'hote.
local TEAMS = {}
for n, name in ipairs({ "Rouge", "Bleue", "Verte", "Jaune" }) do if n <= reglage("equipes", 4) then TEAMS[n] = name end end
blocks.register{ id = "coeur", name = "Coeur du royaume", hardness = 2, light = 12, drop = false }
local CORE = "ageofempire:coeur"
local hp, at = {}, {}      -- par equipe : vie du coeur, place de la base
local AGES = {
  { reglage("age_fer_minutes", 4) * 60, "L'age du fer commence !", { "katana_en_fer", "pioche_en_fer", "cuirasse_do_de_fer" } },
  { reglage("age_diamant_minutes", 8) * 60, "L'age du diamant commence !", { "katana_en_diamant", "casque_kabuto_de_fer", "cuissards_haidate_de_fer" } },
}

local function kit(p)
  p:give("katana_en_pierre", 1)
  p:give("pioche_en_pierre", 1)
  p:give("hache_ono_en_pierre", 1)
  p:give("onigiri", 6)
end

local the_game
the_game = minigame{ id = "ageofempire", name = "Age Of Empire", min = reglage("joueurs_min", 2), countdown = reglage("compte_a_rebours", 15), friendly_fire = reglage("amis_frappent", false), teams = TEAMS, mode = "survie", height = 0,
  build = function(g)
    hp, at = {}, {}
    local dirs = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }
    for team = 1, math.min(#TEAMS, g.total) do
      -- Chaque royaume est bati sur le sol, a soixante blocs du centre : une esplanade, et son coeur.
      local bx, bz = g.ox + dirs[team][1] * 60, g.oz + dirs[team][2] * 60
      local by = (world.top(bx, bz) or 100) + 1
      world.fill(bx - 5, by, bz - 5, bx + 5, by, bz + 5, "pierre_de_muraille")
      world.fill(bx - 5, by + 1, bz - 5, bx + 5, by + 5, bz + 5, "air")
      world.set(bx, by + 1, bz, CORE)
      for _, o in ipairs({ { -5, -5 }, { 5, 5 }, { -5, 5 }, { 5, -5 } }) do
        world.fill(bx + o[1], by + 1, bz + o[2], bx + o[1], by + 3, bz + o[2], "bois_laque_vermillon")
      end
      hp[team], at[team] = HEART, { bx, by, bz }
    end
  end,
  spawn = function(g, p, i, team)
    local b = at[team]
    p:set_home(b[1] + 2.5, b[2] + 2, b[3] + 0.5)
    p:teleport(b[1] + 2.5, b[2] + 1.2, b[3] + 0.5)
    kit(p)
  end,
  start = function(g)
    rules.set("pvp", PEACE <= 0)
    world.set_time(7)
    say("Batissez et equipez-vous : le combat s'ouvre dans " .. PEACE .. " secondes, les assauts dans " .. ASSAULT .. ".")
  end,
  -- Tant que le coeur de son royaume bat, on y revient apres chaque mort.
  death = function(g, p) return (hp[g:team(p)] or 0) > 0 end,
  respawn = function(g, p) kit(p) end,
  second = function(g, clock)
    if clock == PEACE then
      rules.set("pvp", true)
      announce("Le combat entre royaumes est ouvert !")
    end
    if clock == ASSAULT then announce("Les assauts sont ouverts : allez detruire les coeurs !") end
    for _, age in ipairs(AGES) do
      if clock == age[1] then
        announce(age[2])
        for _, p in ipairs(g:players()) do for _, item in ipairs(age[3]) do p:give(item, 1) end end
      end
    end
  end,
  status = function(g, p)
    local parts = {}
    for team = 1, 4 do if hp[team] then parts[#parts + 1] = g:team_name(team) .. " " .. (hp[team] > 0 and (hp[team] .. " coeur") or "tombe") end end
    local soon = g.clock < PEACE and (" - combat dans " .. (PEACE - g.clock) .. " s") or g.clock < ASSAULT and (" - assauts dans " .. (ASSAULT - g.clock) .. " s") or ""
    return table.concat(parts, " | ") .. soon
  end }

-- Les creatures, si l'hote les veut (le mini-jeu les coupe d'office).
if reglage("mobs", false) then rules.set("mobs", true) end

-- Le coeur d'un royaume ne se casse pas d'un coup : chaque coup porte lui retire un point de vie.
on("break", function(p, x, y, z, block)
  local g = the_game
  if block ~= CORE then return end
  if g.phase ~= "jeu" then return false end
  local whose
  for team, b in pairs(at) do if b[1] == x and b[3] == z then whose = team end end
  if not whose or g:team(p) == whose then
    p:info("C'est le coeur de votre royaume !")
    return false
  end
  if g.clock < ASSAULT then
    p:info("Les assauts ne sont pas encore ouverts.")
    return false
  end
  hp[whose] = hp[whose] - 1
  world.sound("explosion", x, y, z, 0.7)
  if hp[whose] > 0 then
    announce("Le coeur de l'equipe " .. g:team_name(whose) .. " est attaque ! (" .. hp[whose] .. " / " .. HEART .. ")")
    return false
  end
  announce("Le coeur de l'equipe " .. g:team_name(whose) .. " est detruit par " .. p.name .. " : plus de retour en jeu pour elle !")
  say("Le royaume de l'equipe " .. g:team_name(whose) .. " est tombe.")
  return true
end)
