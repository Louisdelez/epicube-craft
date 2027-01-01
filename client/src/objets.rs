//! La bibliotheque, cote « Objets du jeu » : tout ce que l'on a l'habitude de fabriquer (outils, armes, fours, meubles, machines...), avec
//! son schema. Chaque objet montre a quoi il ressemblera fini, sa machine, ses matieres et ce que l'on en a dans son sac ; une matiere qui
//! se fabrique mene a son propre schema.
use crate::batir::{dit_corps, panneaux_utiles::*};
use crate::bureau::Commun;
use crate::fenetres::{self as fe, ligne, mot, mots, num, teintes::*, Genre, Gui, Rect};
use crate::scene::{longueur, Vignette};
use shared::ateliers as at;
use shared::creatif;
use shared::items::{self, Id, Stack};
use shared::modeles::{self, Modele};
use shared::science::ouvrage::Ouvrage;
use shared::sortes::{self, Sorte};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// Les rayons, dans l'ordre ou on les cherche ; ceux qui sont vides ne se montrent pas.
const FAMILLES: [u8; 11] = [creatif::TOOLS, creatif::COMBAT, creatif::FUNCTIONAL, creatif::BUILDING, creatif::COLORED, creatif::KARAKURI, creatif::FOOD, creatif::INGREDIENTS, creatif::NATURAL, creatif::ELEMENTS, creatif::MINERAUX];

struct Ouvert {
    m: &'static Modele,
    ouvrage: Arc<Ouvrage>,
    vignette: Vignette,
    cout: Vec<(Sorte, f64, Option<Id>)>,
    au_feu: bool,
}

#[derive(Default)]
pub struct Objets {
    cherche: String,
    /// 0 : tout ; 1 : ce que permet le sac ; puis les familles.
    rayon: usize,
    machine: Option<usize>,
    onglet: usize,
    angle: f32,
    ouvert: Option<Ouvert>,
    /// Par ou l'on est venu, d'une matiere a l'autre.
    chemin: Vec<Id>,
    familles: Vec<(u8, usize)>,
    edition: Option<u32>,
    liste: Vec<&'static Modele>,
    pour: Option<(String, usize, Option<usize>, usize)>,
    sac: Option<Vec<Option<Stack>>>,
    dispo: HashMap<Sorte, f64>,
    faisables: HashSet<Id>,
    /// Combien de fois le sac a change.
    tours: usize,
    message: (String, f32),
}

/// L'objet qui donne le mieux cette matiere : celui que l'on a deja, sinon un objet qui se fabrique, sinon le premier.
fn donne(s: Sorte, sac: &[Option<Stack>]) -> Option<Id> {
    if s.n != 0 && !shared::craft::is_family(s.n) {
        return Some(s.n);
    }
    let l = sortes::fournisseurs(s);
    let l: Vec<Id> = l.iter().map(|x| x.0).filter(|id| *id != shared::apport::LOT && *id != shared::apport::CHUTE).collect();
    l.iter().find(|id| sac.iter().flatten().any(|x| x.id == **id)).or_else(|| l.iter().find(|id| modeles::de(**id).is_none())).or(l.first()).copied()
}

impl Objets {
    fn relire(&mut self, sac: &[Option<Stack>]) {
        let e = shared::mods::edition();
        if self.edition != Some(e) {
            self.edition = Some(e);
            let mut n: BTreeMap<u8, usize> = BTreeMap::new();
            for m in modeles::tous() {
                *n.entry(creatif::tab_of(m.id)).or_default() += 1;
            }
            self.familles = FAMILLES.iter().filter_map(|f| Some((*f, *n.get(f)?))).collect();
            (self.pour, self.sac) = (None, None);
        }
        // Ce que le sac permet : une somme par matiere, et chaque schema la lit.
        if self.sac.as_deref() != Some(sac) {
            self.sac = Some(sac.to_vec());
            self.dispo.clear();
            self.faisables.clear();
            for m in modeles::tous() {
                if m.cout.iter().all(|(s, kg)| *self.dispo.entry(*s).or_insert_with(|| sortes::dans_le_sac(sac, *s)) >= kg * 0.999) {
                    self.faisables.insert(m.id);
                }
            }
            self.tours += 1;
        }
        let tours = if self.rayon == 1 { self.tours } else { 0 };
        let pour = (self.cherche.clone(), self.rayon, self.machine, tours);
        if self.pour.as_ref() != Some(&pour) {
            let mots = creatif::mots(&self.cherche);
            let fam = self.rayon.checked_sub(2).and_then(|k| self.familles.get(k)).map(|f| f.0);
            self.liste = modeles::tous().into_iter().filter(|m| (self.rayon != 1 || self.faisables.contains(&m.id)) && fam.is_none_or(|f| creatif::tab_of(m.id) == f) && self.machine.is_none_or(|k| m.machine as usize == k) && {
                let n = creatif::fold(&items::name(m.id));
                mots.iter().all(|x| n.contains(x.as_str()))
            }).collect();
            // Ce que l'on cherche par son nom : le plus court d'abord, c'est le plus simple.
            if !mots.is_empty() {
                self.liste.sort_by_cached_key(|m| { let n = creatif::fold(&items::name(m.id)); (!n.starts_with(mots[0].as_str()), n.len()) });
            }
            self.pour = Some(pour);
        }
    }

    /// Montre cet objet, s'il se fabrique.
    pub fn montrer(&mut self, id: Id) -> bool {
        let Some(m) = modeles::de(id) else { return false };
        let ouvrage = m.ouvrage();
        let vignette = Vignette::de(&ouvrage);
        let sac = self.sac.clone().unwrap_or_default();
        let cout = m.cout.iter().map(|(s, kg)| (*s, *kg, donne(*s, &sac))).collect();
        self.ouvert = Some(Ouvert { m, au_feu: at::au_feu(&ouvrage), ouvrage: Arc::new(ouvrage), vignette, cout });
        self.onglet = 0;
        true
    }
    pub fn ouvert(&self) -> bool {
        self.ouvert.is_some()
    }
    /// D'une matiere, on revient a l'objet d'ou l'on venait ; sinon a la liste.
    pub fn revenir(&mut self) {
        match self.chemin.pop() {
            Some(id) => { self.montrer(id); }
            None => self.ouvert = None,
        }
    }
    fn vers(&mut self, id: Id) {
        let d_ou = self.ouvert.as_ref().map(|o| o.m.id);
        if d_ou != Some(id) && self.montrer(id) {
            self.chemin.extend(d_ou);
        }
    }

    /// Les rayons, dans la colonne de gauche ; ou elle s'arrete.
    pub fn rayons(&mut self, g: &mut Gui, r: Rect, mut y: f32, sac: &[Option<Stack>]) -> f32 {
        self.relire(sac);
        let hl = g.p(14.0);
        let mut l = vec![(mot("Tous les objets"), self.familles.iter().map(|x| x.1).sum::<usize>()), (mot("Avec mon sac"), self.faisables.len())];
        l.extend(self.familles.iter().map(|(f, n)| (crate::redire(creatif::TABS[*f as usize].to_string()), *n)));
        for (k, (nom, n)) in l.into_iter().enumerate() {
            if k == 2 {
                y += g.p(4.0);
            }
            let q = [r[0], y, r[2], hl];
            let ici = self.rayon == k && self.ouvert.is_none();
            if ici {
                g.plein(q, NUANCE);
                g.plein([r[0], y, g.p(1.0), hl], BLEU);
            } else if g.sur(q) {
                g.plein(q, SURVOL);
            }
            let c = n.to_string();
            let lt = g.large(&c);
            g.dans([q[0] + g.p(6.0), y, r[2] - lt - g.p(14.0), hl], &nom, if ici { TEXTE } else { DOUX }, false);
            g.txt(q[0] + r[2] - lt - g.p(5.0), y + g.p(3.0), &c, PALE);
            if g.clic(q) {
                (self.rayon, self.ouvert) = (k, None);
                self.chemin.clear();
            }
            y += hl;
        }
        y
    }

    pub fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        self.relire(&b.matieres());
        self.message.1 -= g.dt;
        if g.mem.tenu != num("objet tourne", 0) {
            self.angle += g.dt * 0.4;
        }
        if self.ouvert.is_some() {
            self.detail(g, r, b);
        } else {
            self.grille(g, r, b);
        }
        if self.message.1 > 0.0 {
            let t = g.court(&self.message.0, r[2] - g.p(20.0));
            let l = g.large(&t) + g.p(12.0);
            let q = [(r[0] + (r[2] - l) / 2.0).floor(), r[1] + r[3] - g.p(22.0), l, g.p(14.0)];
            g.plein(q, NUIT);
            g.dans(q, &t, JAUNE, true);
        }
    }

    fn grille(&mut self, g: &mut Gui, r: Rect, _b: &mut Commun) {
        let h = g.p(fe::LIGNE);
        let haut = h + g.p(8.0);
        g.plein([r[0], r[1], r[2], haut], PANNEAU);
        let lt = g.p(130.0);
        g.champ(num("objets", 0), [r[0] + g.p(4.0), r[1] + g.p(4.0), r[2] - lt - g.p(12.0), h], &mut self.cherche, &mot("Chercher un objet : pioche, four, porte…"), 40);
        let ici = self.machine;
        let nom = ici.map_or_else(|| mot("Toutes les machines"), |k| mot(at::MACHINES[k].nom));
        if let Some(k) = g.deroulante(num("objets machine", 0), [r[0] + r[2] - lt - g.p(4.0), r[1] + g.p(4.0), lt, h], &nom, &|| std::iter::once(ligne(0, "Toutes les machines").coche(ici.is_none())).chain(at::DU_PLUS_SIMPLE.iter().map(|k| ligne(*k as u32 + 1, at::MACHINES[*k].nom).coche(ici == Some(*k)))).collect()) {
            self.machine = (k as usize).checked_sub(1);
        }
        let zone = [r[0], r[1] + haut, r[2], r[3] - haut];
        if self.liste.is_empty() {
            let t = if self.rayon == 1 { "Rien encore : coupe du bois, ramasse de la pierre, et reviens." } else { "Aucun objet de ce nom." };
            g.long([zone[0] + g.p(12.0), zone[1] + g.p(12.0), zone[2] - g.p(24.0), 0.0], &mot(t), PALE);
            return;
        }
        let marge = g.p(4.0);
        let n = ((zone[2] - marge) / g.p(74.0)).floor().max(1.0);
        let lc = ((zone[2] - marge * (n + 1.0) - g.p(4.0)) / n).floor();
        let hc = g.p(58.0);
        let rangs = (self.liste.len() as f32 / n).ceil();
        let d = g.defiler(num("objets liste", self.rayon), zone, rangs * (hc + marge) + marge);
        g.debut(zone);
        let premier = (((d - marge) / (hc + marge)).floor().max(0.0) * n) as usize;
        let combien = (((zone[3] / (hc + marge)).ceil() + 1.0) * n) as usize;
        let mut choisi = None;
        for i in premier..(premier + combien).min(self.liste.len()) {
            let m = self.liste[i];
            let q = [zone[0] + marge + (i % n as usize) as f32 * (lc + marge), zone[1] + marge + (i / n as usize) as f32 * (hc + marge) - d, lc, hc];
            let sur = g.sur(q);
            g.plein(q, if sur { BOUTON } else { PANNEAU });
            if sur {
                g.cadre(q, BLEU);
            }
            let c = g.p(32.0);
            g.ui.icon((q[0] + (lc - c) / 2.0).floor(), q[1] + g.p(5.0), c, m.id, [1.0; 4]);
            // Un point vert : le sac a tout ce qu'il faut.
            if self.faisables.contains(&m.id) {
                g.plein([q[0] + lc - g.p(8.0), q[1] + g.p(4.0), g.p(4.0), g.p(4.0)], VERT);
            }
            let nom = items::name(m.id);
            let l: Vec<String> = crate::atelier::couper(&nom, lc - g.p(4.0), g.k);
            for (k, t) in l.iter().take(2).enumerate() {
                let y = q[1] + g.p(38.0) + k as f32 * g.p(9.0) + if l.len() == 1 { g.p(4.0) } else { 0.0 };
                g.dans([q[0] + g.p(2.0), y, lc - g.p(4.0), g.p(9.0)], t, if sur { TEXTE } else { DOUX }, true);
            }
            if g.clic(q) {
                choisi = Some(m.id);
            }
        }
        g.fin();
        if let Some(id) = choisi {
            self.chemin.clear();
            self.montrer(id);
        }
    }

    fn detail(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let Some(x) = self.ouvert.as_ref() else { return };
        let (m, o) = (x.m, x.ouvrage.clone());
        let h = g.p(fe::LIGNE);
        let haut = h + g.p(6.0);
        g.plein([r[0], r[1], r[2], haut], PANNEAU);
        let t = format!("< {}", self.chemin.last().map_or_else(|| mot("Tous les objets"), |id| items::name(*id)));
        let lt = (g.large(&t) + g.p(10.0)).min(r[2] * 0.4);
        if g.bouton([r[0] + g.p(3.0), r[1] + g.p(3.0), lt, h], &t, Genre::Simple) {
            return self.revenir();
        }
        let nom = items::name(m.id);
        g.dans([r[0] + lt + g.p(12.0), r[1] + g.p(3.0), r[2] - lt - g.p(16.0), h], &if m.n > 1 { mots("{}, par {}", &[&nom, &m.n.to_string()]) } else { nom.clone() }, TEXTE, false);
        let corps = [r[0], r[1] + haut, r[2], r[3] - haut];
        let lg = (corps[2] * 0.5).floor();
        let boutons = h + g.p(8.0);
        let vue = [corps[0], corps[1], lg, corps[3] - boutons];
        g.plein(vue, NUIT);
        if let Some((dx, _)) = g.tirer(num("objet tourne", 0), vue) {
            self.angle -= dx * 0.01;
            g.mem.pris = g.inp.mouse;
        }
        let x = self.ouvert.as_ref().unwrap();
        x.vignette.montrer(g, vue, self.angle, [0.085, 0.095, 0.115]);
        let t: Vec<String> = at::taille(&o).iter().map(|t| longueur(*t)).collect();
        g.txt(vue[0] + g.p(5.0), vue[1] + g.p(5.0), &t.join(" × "), [0.75, 0.8, 0.9, 0.9]);
        g.txt(vue[0] + g.p(5.0), vue[1] + g.p(16.0), &format!("{}  ·  {}", mots("{} cubes de {}", &[&m.cubes.to_string(), &longueur(m.pas as f64 * 1e-9)]), kilos(m.kg)), [0.6, 0.65, 0.75, 0.9]);
        // Fini, il aura cet air-la.
        let c = g.p(32.0);
        let q = [vue[0] + vue[2] - c - g.p(10.0), vue[1] + vue[3] - c - g.p(10.0), c + g.p(6.0), c + g.p(6.0)];
        g.plein(q, PANNEAU);
        g.ui.icon(q[0] + g.p(3.0), q[1] + g.p(3.0), c, m.id, [1.0; 4]);
        g.aide(num("objet fini", 0), q, &mot("Une fois fini, il a cet aspect : ses cubes ne se voient plus."));
        // Ce qu'on peut en faire.
        let y = vue[1] + vue[3] + g.p(4.0);
        g.plein([corps[0], vue[1] + vue[3], lg, boutons], PANNEAU);
        let moitie = ((lg - g.p(12.0)) / 2.0).floor();
        let q = [corps[0] + g.p(4.0), y, moitie, h];
        if g.bouton(q, &mot("Monter"), Genre::Fort) {
            b.monter = Some((0, o.clone()));
        }
        g.aide(num("monter", 1), q, &mot("Le construire toi-même à l'atelier, avec tes matériaux : ses cubes se voient en transparence, étape par étape, et tu les poses un à un."));
        let q = [corps[0] + g.p(8.0) + moitie, y, moitie, h];
        if g.bouton(q, &mot("Changer"), Genre::Simple) {
            b.ouvrir = Some((*o).clone());
        }
        g.aide(num("changer", 1), q, &mot("En ouvrir une copie pour en faire autre chose : à toi de la redessiner."));
        // A droite : la machine, les matieres, les etapes.
        let d = [corps[0] + lg, corps[1], corps[2] - lg, corps[3]];
        let noms = [mot("Matériel"), mot("Étapes")];
        g.onglets([d[0], d[1], d[2], h], &noms, &mut self.onglet);
        let z = [d[0] + g.p(6.0), d[1] + h + g.p(5.0), d[2] - g.p(10.0), d[3] - h - g.p(8.0)];
        let mut vers = None;
        if self.onglet == 0 {
            let k = m.machine as usize % at::MACHINES.len();
            let machine = &at::MACHINES[k];
            let mut y = z[1];
            let ici = b.machine.quoi as usize == k || k == at::MAINS;
            let c = g.p(20.0);
            let mut x0 = z[0];
            if machine.bloc != at::SANS_BLOC {
                g.ui.icon(z[0], y, c, machine.bloc as Id, [1.0; 4]);
                x0 += c + g.p(4.0);
                let q = [z[0], y, z[2], c];
                if modeles::de(machine.bloc as Id).is_some() && g.clic(q) {
                    vers = Some(machine.bloc as Id);
                }
            }
            g.dans([x0, y, z[0] + z[2] - x0, g.p(10.0)], &mot(machine.nom), if ici { VERT } else { TEXTE }, false);
            let t = if k == at::MAINS { mot("Aucun outil : on le fait n'importe où.") } else if ici { mot("Tu es devant.") } else { mot("Va devant pour le fabriquer.") };
            g.dans([x0, y + g.p(10.0), z[0] + z[2] - x0, g.p(10.0)], &t, DOUX, false);
            y += c + g.p(4.0);
            if self.ouvert.as_ref().is_some_and(|x| x.au_feu) {
                y += g.long([z[0], y, z[2], 0.0], &mots("Son fer se forge : il faut un feu à plus de {} °C tout près.", &[&format!("{:.0}", at::FORGEABLE)]), ORANGE) + g.p(3.0);
            }
            g.dans([z[0], y, z[2], g.p(10.0)], &mot("Matières"), PALE, false);
            y += g.p(12.0);
            let l = self.ouvert.as_ref().map(|x| x.cout.clone()).unwrap_or_default();
            let hl = g.p(22.0);
            let zone = [z[0], y, z[2], z[1] + z[3] - y];
            let df = g.defiler(num("objet matieres", 0), zone, l.len() as f32 * hl);
            g.debut(zone);
            for (i, (s, kg, d_ou)) in l.iter().enumerate() {
                let q = [zone[0], zone[1] + i as f32 * hl - df, zone[2] - g.p(5.0), hl - g.p(2.0)];
                let mene = d_ou.filter(|id| *id != m.id && modeles::de(*id).is_some());
                if mene.is_some() && g.sur(q) {
                    g.plein(q, SURVOL);
                }
                if let Some(id) = d_ou {
                    g.ui.icon(q[0] + g.p(2.0), q[1] + g.p(2.0), g.p(16.0), *id, [1.0; 4]);
                }
                let a = self.dispo.get(s).copied().unwrap_or(0.0);
                let bon = a >= kg * 0.999 || b.creatif;
                let xt = q[0] + g.p(22.0);
                let fleche = if mene.is_some() { g.p(10.0) } else { 0.0 };
                g.dans([xt, q[1] + g.k, q[2] - g.p(24.0) - fleche, g.p(9.0)], &fe::nom_sorte(*s), TEXTE, false);
                let t = if b.creatif { kilos(*kg) } else { mots("{} sur {}", &[&kilos(a.min(*kg)), &kilos(*kg)]) };
                g.dans([xt, q[1] + g.p(10.0), q[2] - g.p(24.0) - fleche, g.p(9.0)], &t, if bon { VERT } else { ORANGE }, false);
                if let Some(id) = mene {
                    g.dans([q[0] + q[2] - fleche, q[1], fleche, q[3]], ">", PALE, true);
                    g.aide(num("objet matiere", i), q, &mots("{} se fabrique aussi : voir son schéma.", &[&items::name(id)]));
                    if g.clic(q) {
                        vers = Some(id);
                    }
                }
            }
            g.fin();
        } else {
            let mut l: Vec<(String, fe::Coul)> = Vec::new();
            let compte = o.compte();
            for (k, e) in o.etapes.iter().enumerate() {
                let c: u32 = compte.iter().filter(|c| c.0 .0 as usize == k).map(|c| *c.1).sum();
                let nom = if e.nom.is_empty() { mots("Étape {}", &[&(k + 1).to_string()]) } else { crate::redire(e.nom.clone()) };
                l.push((format!("{}. {nom}", k + 1), TEXTE));
                l.push((mots("{} cubes", &[&c.to_string()]), DOUX));
                if !e.note.is_empty() {
                    l.push((crate::redire(e.note.clone()), DOUX));
                }
            }
            l.push((String::new(), DOUX));
            l.push((mot("Cubes"), JAUNE));
            let mut c: BTreeMap<u8, u32> = BTreeMap::new();
            for ((_, k), n) in &compte {
                *c.entry(*k).or_default() += *n;
            }
            l.extend(c.into_iter().map(|(k, n)| (format!("{n} × {}", dit_corps(&o.corps[k as usize - 1])), TEXTE)));
            let large = z[2] - g.p(6.0);
            let hauts: Vec<f32> = l.iter().map(|(t, _)| if t.is_empty() { g.p(5.0) } else { crate::atelier::couper(t, large, g.k).len().max(1) as f32 * g.p(10.0) + g.p(1.0) }).collect();
            let df = g.defiler(num("objet etapes", 0), z, hauts.iter().sum());
            g.debut(z);
            let mut y = z[1] - df;
            for ((t, c), ht) in l.iter().zip(&hauts) {
                if !t.is_empty() && y + ht > z[1] && y < z[1] + z[3] {
                    g.long([z[0], y, large, 0.0], t, *c);
                }
                y += ht;
            }
            g.fin();
        }
        if let Some(id) = vers {
            self.vers(id);
        }
    }
}

/// Les objets dont ce sac a toutes les matieres : ce qui sert (outils, armes, postes) d'abord, puis le reste.
pub fn faisables(sac: &[Option<Stack>]) -> Vec<Id> {
    let mut dispo: HashMap<Sorte, f64> = HashMap::new();
    let mut l: Vec<&'static Modele> = modeles::tous().into_iter().filter(|m| m.cout.iter().all(|(s, kg)| *dispo.entry(*s).or_insert_with(|| sortes::dans_le_sac(sac, *s)) >= kg * 0.999)).collect();
    l.sort_by_cached_key(|m| FAMILLES.iter().position(|f| *f == creatif::tab_of(m.id)).unwrap_or(99));
    l.into_iter().map(|m| m.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque rayon se remplit, la recherche trouve la pioche, et chaque matiere vient de quelque chose que l'on peut avoir.
    #[test]
    fn les_objets_se_cherchent() {
        let mut x = Objets::default();
        x.relire(&[]);
        assert!(x.familles.len() >= 7 && x.liste.len() == modeles::tous().len() && x.faisables.is_empty());
        x.cherche = "pioche".into();
        x.relire(&[]);
        let pic = items::tool_id(items::PICK, 0);
        assert!(x.liste.iter().any(|m| m.id == pic) && x.liste.len() < 60);
        // Le sac plein de bois en permet une ; la liste « faisables » la montre.
        let m = modeles::de(pic).unwrap();
        let sac: Vec<Option<Stack>> = m.cout.iter().filter_map(|(s, _)| donne(*s, &[])).map(|id| Some(Stack::new(id, 64))).collect();
        (x.rayon, x.cherche) = (1, String::new());
        x.relire(&sac);
        assert!(x.liste.iter().any(|m| m.id == pic));
        assert!(x.montrer(pic) && x.ouvert());
        let mut vues = std::collections::HashSet::new();
        for m in modeles::catalogue() {
            for (s, _) in &m.cout {
                if vues.insert(*s) {
                    let n = s.nom();
                    let dite = |l: u8| shared::usa::dits::traduire(&n, l, &|x| crate::namae::name(x, l)).or_else(|| crate::namae::name(&n, l));
                    assert!(dite(1).is_some() && dite(2).is_some(), "matiere sans traduction : {n}");
                }
                // Un alliage n'est l'objet de personne : il se coule de ses metaux.
                assert!(donne(*s, &[]).is_some() || s.n == 0 && shared::science::alliage(s.m).is_some(), "rien ne donne {} ({})", s.nom(), m.nom());
            }
        }
        // D'une matiere a l'autre, puis retour.
        x.vers(shared::blocks::FURNACE as Id);
        x.revenir();
        assert_eq!(x.ouvert.as_ref().map(|o| o.m.id), Some(pic));
    }
}
