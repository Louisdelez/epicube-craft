package server

import "github.com/Louisdelez/epicube-craft/kit-go"

// Contenu : ce qu'un mod ajoute au jeu, déclaré dans la fonction de Start. Un plugin n'y a pas droit.

// Block est un bloc ajouté par le mod.
type Block struct {
	ID   string // minuscules, chiffres et tirets
	Name string // nom affiché ; par défaut l'identifiant
	// Texture : image du dossier textures (par défaut <id>.png). Top, Side, Bottom en donnent une par face.
	Texture, Top, Side, Bottom string
	Hardness    float64 // 1 terre, 2 bois, 3 minerai ; négative = incassable ; 0 = 1
	Light       int     // lumière émise, de 0 à 15
	Tool        string  // "pioche", "hache" ou "pelle"
	Transparent bool    // laisse passer la lumière
	Drop        string  // objet laissé (par défaut le bloc lui-même)
	NoDrop      bool    // ne laisse rien
	Plant       bool    // deux plans croisés que l'on traverse, au lieu d'un cube
}

// RegisterBlock ajoute un bloc ; rend son nom complet, « mod:bloc ».
func RegisterBlock(b Block) string {
	tex := b.Texture
	if tex == "" {
		tex = b.ID + ".png"
	}
	side := or(b.Side, tex)
	top := or(b.Top, side)
	bottom := or(b.Bottom, top)
	hardness := b.Hardness
	if hardness == 0 {
		hardness = 1
	}
	var drop any
	if b.NoDrop {
		drop = false
	} else if b.Drop != "" {
		drop = b.Drop
	}
	var shape any
	if b.Plant {
		shape = "plante"
	}
	var tool any
	if b.Tool != "" {
		tool = b.Tool
	}
	return first(call(epicube.OpBlock, b.ID, or(b.Name, b.ID), top, side, bottom, hardness, b.Light, tool, b.Transparent, drop, shape)).Text()
}

func or(a, b string) string {
	if a != "" {
		return a
	}
	return b
}

// Item est un objet ajouté par le mod.
type Item struct {
	ID, Name, Texture string
	Stack             int     // taille d'une pile (64 par défaut)
	Food, Saturation  float64 // un aliment : faim rendue, réserve
	Fuel              float64 // un combustible : secondes de feu
	Tool              string  // "pioche", "hache", "pelle", "epee", "houe"
	Tier              int     // niveau de l'outil, de 0 (bois) à 4
	Durability        int     // nombre d'usages
	Damage            float64 // dégâts d'une arme
}

// RegisterItem ajoute un objet ; rend son nom complet, « mod:objet ».
func RegisterItem(i Item) string {
	stack := i.Stack
	if stack == 0 {
		stack = 64
	}
	var tool any
	if i.Tool != "" {
		tool = i.Tool
	}
	var tex any
	if i.Texture != "" {
		tex = i.Texture
	}
	return first(call(epicube.OpItem, i.ID, or(i.Name, i.ID), tex, stack, i.Food, i.Saturation, i.Fuel, i.Durability, tool, i.Tier, i.Damage)).Text()
}

// Shaped ajoute une recette d'artisanat : un dessin de 1 à 3 lignes, et l'objet que désigne chaque lettre.
//
//	server.Shaped("pioche", 1, []string{"GGG", " B ", " B "}, map[rune]string{'G': "gemme", 'B': "baton"})
func Shaped(output string, count int, pattern []string, key map[rune]string) {
	w := 0
	if len(pattern) > 0 {
		w = len([]rune(pattern[0]))
	}
	args := []any{output, count, w, len(pattern)}
	for _, line := range pattern {
		for _, c := range line {
			args = append(args, key[c])
		}
	}
	call(epicube.OpRecipe, args...)
}

// Smelt ajoute une cuisson au four.
func Smelt(input, output string) { call(epicube.OpSmelt, input, output) }

// Ore est un filon que la génération du monde sème dans la roche.
type Ore struct {
	Block      string
	Replace    string // bloc remplacé ; par défaut la roche du lieu
	Veins      int    // amas par chunk (4 par défaut)
	Size       int    // blocs par amas (6 par défaut)
	MinY, MaxY int    // hauteurs (1 à 64 par défaut)
	Dimension  int    // 0 surface, 1 Yomi, 2 Takamagahara
	World      string // ou le nom d'un monde, « mod:monde » ou le sien (passe devant Dimension)
}

// AddOre sème un minerai dans le monde.
func AddOre(o Ore) {
	def := func(v, d int) int {
		if v == 0 {
			return d
		}
		return v
	}
	var world any = o.Dimension
	if o.World != "" {
		world = o.World
	}
	call(epicube.OpOre, o.Block, or(o.Replace, "roche"), def(o.Veins, 4), def(o.Size, 6), def(o.MinY, 1), def(o.MaxY, 64), world)
}

// Layer est une couche d'un monde plat : un bloc, et combien de blocs d'épaisseur (1 par défaut).
type Layer struct {
	Block     string
	Thickness int
}

// World est un monde ajouté par le mod. Sans Layers, il a le relief du jeu, sur une graine à lui.
type World struct {
	ID, Name  string
	Layers    []Layer // de bas en haut
	NoDay     bool    // pas de jour ni de nuit
	NoWeather bool    // ni pluie, ni neige, ni orage
	NoBeds    bool    // on n'y dort pas, on n'y renaît pas
	Hot       bool    // l'eau s'y évapore
	Ceiling   bool    // un plafond de roche le ferme
	Scale     int     // combien de blocs de la surface vaut un bloc d'ici (1 par défaut)
}

// RegisterWorld ajoute un monde à la partie ; rend son nom complet, « mod:monde ». On y va avec Player.Travel.
func RegisterWorld(w World) string {
	scale := w.Scale
	if scale < 1 {
		scale = 1
	}
	args := []any{w.ID, or(w.Name, w.ID), !w.NoDay, !w.NoWeather, !w.NoBeds, w.Hot, w.Ceiling, scale}
	for _, l := range w.Layers {
		n := l.Thickness
		if n < 1 {
			n = 1
		}
		args = append(args, l.Block, n)
	}
	return first(call(epicube.OpWorld, args...)).Text()
}

// Loot est un objet du butin d'une créature.
type Loot struct {
	Item     string
	Min, Max int
}

// Mob est une créature ajoutée par le mod : le comportement et la silhouette d'une créature du jeu (Base), avec
// ses propres caractéristiques.
type Mob struct {
	ID, Name string
	Base     string     // cerf, sanglier, tanuki, grue, oni, squelette, araignee, lanterne, yurei, wanyudo
	Health   float64    // 0 : celle de la base
	Damage   float64    // dégâts au contact
	Scale    float64    // 0 : 1
	Color    [3]float64 // teinte, de 0 à 1 ; zéro : pas de teinte
	Rarity   float64    // part des créatures de base qui naissent sous cette forme
	Model    string     // un fichier Blockbench du dossier modeles
	Loot     []Loot
}

// RegisterMob ajoute une créature ; rend son nom complet, « mod:creature ».
func RegisterMob(m Mob) string {
	var hp any
	if m.Health > 0 {
		hp = m.Health
	}
	scale := m.Scale
	if scale == 0 {
		scale = 1
	}
	c := m.Color
	if c == [3]float64{} {
		c = [3]float64{1, 1, 1}
	}
	args := []any{m.ID, or(m.Name, m.ID), m.Base, hp, m.Damage, scale, c[0], c[1], c[2], m.Rarity, m.Model}
	for _, l := range m.Loot {
		lo, hi := l.Min, l.Max
		if lo == 0 && hi == 0 {
			lo = 1
		}
		if hi < lo {
			hi = lo
		}
		args = append(args, l.Item, lo, hi)
	}
	return first(call(epicube.OpMob, args...)).Text()
}
