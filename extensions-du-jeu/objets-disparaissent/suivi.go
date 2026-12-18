package main

import (
	"math"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// Les entités suivies d'un relevé à l'autre. Le jeu les donne au rythme où on les lui demande (quelques fois par
// seconde) ; entre deux relevés, chacune glisse de sa position d'avant à la nouvelle, pour suivre l'image.

// cle distingue les joueurs, les créatures et les objets, qui ont chacun leurs numéros.
type cle struct {
	kind string
	id   int
}

type suivie struct {
	client.Entity
	px, py, pz float64 // d'où elle part : sa position affichée au relevé
	releves    int     // les relevés où on l'a vue
}

var (
	suivies = map[cle]*suivie{}
	depuis  float64 // les secondes depuis le dernier relevé
	periode = 0.05  // les secondes entre deux relevés
)

// avance compte le temps d'une image (à appeler une fois par image, dans OnHUD) et le rend, en secondes.
func avance() float64 {
	dt := 1 / math.Max(client.FPS(), 4)
	depuis += dt
	return dt
}

// part rend où en est le glissement, de 0 à 1.
func part() float64 { return math.Min(depuis/periode, 1) }

// pos rend la position de l'entité à cette image.
func (s *suivie) pos() (x, y, z float64) {
	k := part()
	return s.px + (s.X-s.px)*k, s.py + (s.Y-s.py)*k, s.pz + (s.Z-s.pz)*k
}

// releve redemande les entités à moins de r blocs. vieux (s'il n'est pas nil) reçoit celles qui sont parties.
func releve(r float64, vieux func(*suivie)) {
	list := client.Entities(r)
	vues := make(map[cle]bool, len(list))
	for _, e := range list {
		k := cle{e.Kind, e.ID}
		vues[k] = true
		s := suivies[k]
		if s == nil {
			suivies[k] = &suivie{Entity: e, px: e.X, py: e.Y, pz: e.Z, releves: 1}
			continue
		}
		// Elle repart d'où on la voit : pas de saut à l'écran.
		s.px, s.py, s.pz = s.pos()
		// Trop loin d'un coup (un téléport) : elle y est tout de suite.
		if math.Abs(e.X-s.px)+math.Abs(e.Y-s.py)+math.Abs(e.Z-s.pz) > 8 {
			s.px, s.py, s.pz = e.X, e.Y, e.Z
		}
		s.Entity = e
		s.releves++
	}
	for k, s := range suivies {
		if !vues[k] {
			if vieux != nil {
				vieux(s)
			}
			delete(suivies, k)
		}
	}
	depuis = 0
}
