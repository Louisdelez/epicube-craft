// Fiche d'outil : le temps que met un outil à casser les blocs de son métier, et ce qu'il récolte (Better
// Tooltips, la part des outils).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

type block struct{ word, name string }

// Les blocs que chaque outil rencontre le plus.
var trade = map[string][]block{
	"pioche": {{"pierre", "Pierre"}, {"minerai_de_fer", "Minerai de fer"}, {"minerai_de_diamant", "Minerai de diamant"}, {"obsidienne", "Obsidienne"}},
	"hache":  {{"tronc_de_hinoki", "Tronc"}, {"planches_de_hinoki", "Planches"}, {"etabli", "Établi"}, {"kabocha", "Kabocha"}},
	"pelle":  {{"terre", "Terre"}, {"herbe", "Herbe"}, {"sable", "Sable"}, {"gravier", "Gravier"}},
	"houe":   {{"feuillage_de_sakura", "Feuillage"}, {"mousse", "Mousse"}},
	"katana": {{"bambou", "Bambou"}, {"feuillage_de_sakura", "Feuillage"}},
}

func secs(t float64) string {
	if t < 0 {
		return "incassable"
	}
	if t < 0.05 {
		return "aussitôt"
	}
	s := strconv.FormatFloat(t, 'f', 2, 64)
	s = strings.TrimRight(strings.TrimRight(s, "0"), ".")
	return strings.Replace(s, ".", ",", 1) + " s"
}

func num(v float64) string {
	s := strconv.FormatFloat(v, 'f', 1, 64)
	return strings.Replace(strings.TrimSuffix(s, ".0"), ".", ",", 1)
}

func init() {
	client.Start(func() {
		client.OnTooltip(func(where string) {
			it, ok := client.SheetAt(where)
			if !ok {
				return
			}
			if blocks := trade[it.Tool]; len(blocks) > 0 {
				client.Tip("§7Casse :")
				for _, b := range blocks {
					t, right, harvest, ok := client.Dig(where, b.word)
					if !ok {
						continue
					}
					line := "§7  " + b.name + " : "
					if right {
						line += "§a"
					} else {
						line += "§e"
					}
					line += secs(t)
					if !harvest {
						line += " §c(ne tombe pas)"
					}
					client.Tip(line)
				}
			}
			if client.Flag("armes") && (it.Tool != "" || it.Damage > 1) && it.AttackSpeed > 0 {
				dps := it.Damage * it.AttackSpeed
				client.Tip("§9" + num(it.Damage) + " dégâts × " + num(it.AttackSpeed) + "/s = " + num(math.Round(dps*10)/10) + " par seconde")
			}
		})
	})
}
