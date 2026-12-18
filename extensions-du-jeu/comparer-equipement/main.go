// Comparer l'équipement : sous l'info-bulle d'une armure ou d'une arme, ce qu'elle change par rapport à la pièce
// portée ou à l'arme tenue (Equipment Compare).
package main

import (
	"math"
	"strconv"
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

func num(v float64) string {
	s := strconv.FormatFloat(math.Abs(v), 'f', 2, 64)
	s = strings.TrimRight(strings.TrimRight(s, "0"), ".")
	return strings.Replace(s, ".", ",", 1)
}

// Une ligne de différence ; rien si les deux sont égales.
func diff(name string, mine, other float64) bool {
	d := mine - other
	if math.Abs(d) < 0.005 {
		return false
	}
	if d > 0 {
		client.Tip("§a  +" + num(d) + " " + name)
	} else {
		client.Tip("§c  -" + num(d) + " " + name)
	}
	return true
}

// Une arme ou un outil : les autres objets frappent comme le poing (1 dégât).
func weapon(it client.Sheet) bool { return it.Tool != "" || it.Damage > 1 }

// Le genre d'un outil ou d'une arme : on ne compare qu'une pioche à une pioche, une arme à une arme.
func kind(it client.Sheet) string {
	if it.Tool == "" || it.Tool == "katana" {
		return "arme"
	}
	return it.Tool
}

var pieces = []string{"", "la tête", "le torse", "les jambes", "les pieds"}

func init() {
	client.Start(func() {
		client.OnTooltip(func(where string) {
			it, ok := client.SheetAt(where)
			if !ok {
				return
			}
			if p := it.ArmorPiece; p > 0 {
				slot := "armure:" + strconv.Itoa(p)
				if where == slot {
					return
				}
				worn, has := client.SheetAt(slot)
				if has {
					client.Tip("§7Comparé à « " + worn.Name + " » :")
				} else {
					client.Tip("§7Rien ne protège " + pieces[p] + " :")
				}
				any := diff("armure", it.Armor, worn.Armor)
				any = diff("robustesse", it.Toughness, worn.Toughness) || any
				any = diff("résistance au recul", it.KnockbackResistance*10, worn.KnockbackResistance*10) || any
				if !any {
					client.Tip("§8  aussi solide")
				}
				return
			}
			if !weapon(it) || where == "main" || where == "slot:"+strconv.Itoa(client.Selected()) {
				return
			}
			held, has := client.SheetAt("main")
			if !has || !weapon(held) || kind(held) != kind(it) {
				return
			}
			client.Tip("§7Comparé à « " + held.Name + " » :")
			any := diff("dégâts", it.Damage, held.Damage)
			any = diff("coups par seconde", it.AttackSpeed, held.AttackSpeed) || any
			any = diff("dégâts par seconde", it.Damage*it.AttackSpeed, held.Damage*held.AttackSpeed) || any
			if !any {
				client.Tip("§8  aussi efficace")
			}
		})
	})
}
