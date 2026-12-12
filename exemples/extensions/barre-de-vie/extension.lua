-- Barre de vie : la vie sous le viseur, et un avertissement quand l'outil tenu est presque use.

local alerte = true

on("hud", function()
  local largeur, hauteur = draw.screen()
  local vie, vie_max = player.health()
  local k = math.max(0, math.min(1, vie / vie_max))

  -- La barre, sous le viseur.
  local x, y, l = largeur / 2 - 20, hauteur / 2 + 14, 40
  draw.rect(x - 1, y - 1, l + 2, 5, 0, 0, 0, 0.6)
  draw.rect(x, y, l * k, 3, 1 - k, 0.2 + 0.7 * k, 0.2, 0.9)
  local texte = math.floor(vie + 0.5) .. " / " .. math.floor(vie_max)
  draw.text(largeur / 2 - draw.text_width(texte) / 2, y + 6, texte, 1, 1, 1, 0.8)

  -- L'outil tenu : son icone et un avertissement quand il lui reste moins de 10 %.
  local nom, nombre, usure, usure_max, numero = player.held()
  if alerte and nom and usure_max > 0 and usure < usure_max * 0.1 then
    local message = nom .. " va casser : " .. usure .. " coups"
    local mx = largeur / 2 - draw.text_width(message) / 2
    draw.rect(mx - 22, hauteur - 92, draw.text_width(message) + 26, 18, 0.4, 0, 0, 0.6)
    draw.icon(mx - 20, hauteur - 91, 16, numero)
    draw.text(mx, hauteur - 87, message, 1, 0.6, 0.5)
  end
end)

-- La touche J montre ou cache l'avertissement.
on("key", function(touche)
  if touche == "KeyJ" then
    alerte = not alerte
    chat(alerte and "Avertissement d'usure : oui" or "Avertissement d'usure : non")
  end
end)
