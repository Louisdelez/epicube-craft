// Enchantements expliqués : chaque enchantement d'un objet, sous son info-bulle, avec ce qu'il fait et son niveau
// maximal (Enchantment Descriptions).
package main

import "github.com/Louisdelez/epicube-craft/kit-go/client"

func main() {}

var roman = []string{"", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"}

func level(n int) string {
	if n >= 0 && n < len(roman) {
		return roman[n]
	}
	return "?"
}

func init() {
	client.Start(func() {
		client.OnTooltip(func(where string) {
			it, ok := client.SheetAt(where)
			if !ok || len(it.Enchants) == 0 {
				return
			}
			for _, e := range it.Enchants {
				head := "§9" + e.Name
				if e.Curse {
					head = "§c" + e.Name
				}
				if e.MaxLevel > 1 || e.Level > 1 {
					head += " " + level(e.Level)
					if client.Flag("max") {
						head += " §8/ " + level(e.MaxLevel)
					}
				}
				client.Tip(head)
				if e.Desc != "" {
					client.Tip("§7  " + e.Desc)
				}
			}
		})
	})
}
