// Le chantier : les cases à remplir, posées une à une avec le bloc tenu. Chaque pose est demandée au serveur, qui
// juge la portée et le reste ; le chantier relit le monde avant chaque pose et après, pour savoir ce qui a pris.
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

// Les poses en vol au plus (demandées, pas encore vues dans le monde), et le temps qu'on attend chacune.
const (
	maxFlight  = 3
	flightWait = 1.5
	scanStep   = 48 // les cases examinées par image, au plus
)

type flight struct {
	at    cell
	until float64
	tries int
}

type chantier struct {
	todo   []cell
	tries  map[cell]int
	flying []flight
	id     int    // l'objet qui se pose
	name   string // son nom
	cursor int    // où reprendre l'examen des cases

	placed, full, far, body, refused int
	since                            float64 // la dernière fois qu'une case a pu se poser
	stuck                            int     // les cases examinées de suite sans appui
}

var job *chantier

// startJob lance un chantier sur ces cases avec l'objet tenu.
func startJob(cells []cell) {
	it, ok := client.Held()
	if !ok {
		return
	}
	if job == nil {
		job = &chantier{tries: map[cell]int{}, id: it.ID, name: it.Name, since: clock}
	} else if job.id != it.ID {
		// Un autre bloc : on finit le chantier en cours d'abord.
		client.Chat("Construction : un chantier en " + job.name + " est en cours ; il finit d'abord.")
		return
	}
	seen := map[cell]bool{}
	for _, c := range job.todo {
		seen[c] = true
	}
	for _, c := range cells {
		if !seen[c] {
			seen[c] = true
			job.todo = append(job.todo, c)
		}
	}
}

// stopJob arrête le chantier et dit ce qu'il a fait.
func stopJob(why string) {
	if job == nil {
		return
	}
	j := job
	job = nil
	left := len(j.todo) + len(j.flying)
	msg := "Construction " + why + " : " + strconv.Itoa(j.placed) + " posé(s)"
	add := func(n int, what string) {
		if n > 0 {
			msg += ", " + strconv.Itoa(n) + " " + what
		}
	}
	add(j.full, "déjà plein(s)")
	add(j.far, "trop loin")
	add(j.body, "dans le joueur")
	add(j.refused, "refusé(s) par le serveur")
	add(left, "pas posé(s)")
	client.Chat(msg + ".")
}

// refill choisit une autre case de la barre rapide qui porte cet objet ; faux s'il n'y en a pas.
func refill(id int) bool {
	sel := client.Selected()
	for i := 0; i < 9; i++ {
		if i == sel {
			continue
		}
		if it, ok := client.Slot(i); ok && it.ID == id && it.Count > 0 {
			client.Select(i)
			selectWait = clock + 0.3
			return true
		}
	}
	return false
}

// selectWait : une autre case vient d'être choisie ; on attend qu'elle soit en main.
var selectWait float64

// runJob fait avancer le chantier d'une image.
func runJob() {
	j := job
	if j == nil {
		return
	}
	// Les poses en vol : ont-elles pris ?
	kept := j.flying[:0]
	for _, f := range j.flying {
		loaded, free, _ := state(f.at)
		switch {
		case loaded && !free:
			j.placed++
			j.since = clock
		case clock > f.until:
			// Rien n'est venu : une seconde chance, puis on laisse.
			if f.tries < 2 {
				j.todo = append(j.todo, f.at)
				j.tries[f.at] = f.tries
			} else {
				j.refused++
			}
		default:
			kept = append(kept, f)
		}
	}
	j.flying = kept
	if len(j.todo) == 0 && len(j.flying) == 0 {
		stopJob("finie")
		return
	}
	if !client.CanAct() {
		stopJob("arrêtée (ce serveur refuse les extensions qui agissent)")
		return
	}
	if w, _ := client.Window(); w != "" || clock < selectWait {
		return
	}
	// L'objet en main : celui du chantier, ou une autre pile du même dans la barre rapide.
	it, ok := client.Held()
	if !ok || it.Count <= 0 {
		if !refill(j.id) && len(j.flying) == 0 {
			stopJob("arrêtée (plus de " + j.name + " dans la barre rapide)")
		}
		return
	}
	if it.ID != j.id {
		stopJob("arrêtée (un autre objet en main)")
		return
	}
	r := client.Setting("portee")
	n := len(j.todo)
	for k := 0; k < scanStep && k < n && len(j.flying) < maxFlight && client.Pending() < 2; k++ {
		if j.cursor >= len(j.todo) {
			j.cursor = 0
		}
		i := j.cursor
		c := j.todo[i]
		loaded, free, _ := state(c)
		drop := func() { j.todo = append(j.todo[:i], j.todo[i+1:]...) }
		switch {
		case !loaded:
			j.cursor++
			j.stuck++
			continue
		case !free:
			j.full++
			drop()
			continue
		case !reach(c, r):
			j.far++
			drop()
			continue
		case inPlayer(c):
			j.body++
			drop()
			continue
		}
		on, ok := support(c, nil)
		if !ok {
			// Pas encore d'appui : peut-être après les cases voisines.
			j.cursor++
			j.stuck++
			continue
		}
		j.stuck = 0
		client.Put(float64(on[0]), float64(on[1]), float64(on[2]), faceTo(on, c))
		j.flying = append(j.flying, flight{c, clock + flightWait, j.tries[c] + 1})
		j.since = clock
		drop()
	}
	// Rien ne peut plus se poser : toutes les cases qui restent ont été vues sans appui.
	if len(j.flying) == 0 && j.stuck >= len(j.todo) && clock-j.since > 1 {
		stopJob("arrêtée (cases sans appui)")
	}
}
