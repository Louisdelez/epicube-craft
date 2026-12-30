//! Ce que le noyau dit d'un ouvrage : son bilan, calcule a cote pendant que l'on batit, et le banc d'essai, ou il tourne pour de vrai.
use shared::ateliers as at;
use shared::science::geometrie::{ajoute, FACES};
use shared::science::machine::{Bloc, Calme, Evenement, Machine, Role};
use shared::science::matieres::matiere;
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::Plan;
use shared::science::{self as sc, analyse::Ou, Analyse};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

pub type P3 = [i32; 3];
/// Une borne : un module, et sa face libre.
pub type Borne = (P3, usize);

/// Ce que l'on sait d'un ouvrage.
#[derive(Default)]
pub struct Bilan {
    pub masse: f64,
    pub cubes: usize,
    pub pieces: Vec<(P3, Arc<Analyse>)>,
    /// Ce qui ne va pas, ou qui se remarque.
    pub avis: Vec<String>,
    pub mesures: Vec<String>,
    /// La machine la plus simple qui sait le faire.
    pub pour: Option<usize>,
    pub bornes: Vec<Borne>,
    pub flotte: Option<bool>,
}

/// Les pieces du noyau : les modules, ou les blocs du monde quand ses cubes sont grands.
pub fn pieces(o: &Ouvrage) -> Result<Vec<(P3, Plan)>, String> {
    if o.pas > sc::plan::PAS { o.en_blocs().map_err(|e| e.to_string()) } else { Ok(o.modules()) }
}

pub fn bilan(o: &Ouvrage) -> Bilan {
    let mut b = Bilan { masse: at::masse(o), cubes: o.pleins(), pour: at::pour(o), ..Default::default() };
    let l = match pieces(o) {
        Ok(l) => l,
        Err(e) => {
            if !o.vide() {
                b.avis.push(e);
            }
            return b;
        }
    };
    let mut deja: HashMap<u64, Arc<Analyse>> = HashMap::new();
    let mut dit: HashSet<String> = HashSet::new();
    for (ou, p) in l {
        // Deux pieces pareilles ne s'etudient qu'une fois.
        let k = p.cle();
        let a = match deja.get(&k) {
            Some(a) => a.clone(),
            None => match Analyse::de(&p) {
                Ok(a) => {
                    for x in &a.avis {
                        if dit.insert(x.clone()) {
                            b.avis.push(x.clone());
                        }
                    }
                    for x in sc::mesures(&a) {
                        if dit.insert(x.clone()) {
                            b.mesures.push(x);
                        }
                    }
                    let a = Arc::new(a);
                    deja.insert(k, a.clone());
                    a
                }
                Err(e) => {
                    if dit.insert(e.clone()) {
                        b.avis.push(e);
                    }
                    continue;
                }
            },
        };
        b.pieces.push((ou, a));
    }
    b.bornes = bornes(&b.pieces);
    if b.pieces.len() <= 64 && !b.pieces.is_empty() {
        let l: Vec<(P3, &Analyse, u8)> = b.pieces.iter().map(|p| (p.0, &*p.1, 0)).collect();
        b.flotte = sc::flotte::flottaison(&l, 998.0).map(|f| f.tirant.is_some());
    }
    b
}

/// Les faces libres ou le courant peut entrer et sortir, avec la place d'y brancher le banc.
fn bornes(l: &[(P3, Arc<Analyse>)]) -> Vec<Borne> {
    let la: HashSet<P3> = l.iter().map(|p| p.0).collect();
    let mut v = Vec::new();
    for (ou, a) in l {
        for f in 0..6 {
            let q = ajoute(*ou, FACES[f]);
            let voisins = FACES.iter().filter(|d| la.contains(&ajoute(q, **d))).count();
            if !la.contains(&q) && voisins == 1 && libre(&la, ajoute(q, FACES[f])) && a.prises.iter().any(|p| p.ou == Ou::Face(f as u8) && a.morceaux[p.morceau].conduit()) {
                v.push((*ou, f));
            }
        }
    }
    v
}
/// Rien autour de cette case, meme en coin.
fn libre(la: &HashSet<P3>, q: P3) -> bool {
    (0..27).all(|k| !la.contains(&ajoute(q, [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1])))
}

/// Le banc : l'ouvrage, une source entre deux de ses bornes, et le temps qui passe.
pub struct Essai {
    pub m: Machine,
    source: Option<P3>,
    pub temps: f64,
    /// La tension et le courant des dernieres secondes.
    pub courbe: VecDeque<[f32; 2]>,
    /// Combien de fois moins vite que le vrai temps il avance.
    pub lent: f64,
    pub cede: Vec<String>,
    reste: f64,
}
impl Essai {
    pub fn neuf(b: &Bilan, entre: Option<(Borne, Borne)>, volts: f64) -> Essai {
        let mut m = Machine::default();
        for (ou, a) in &b.pieces {
            m.poser(*ou, a.clone(), 0);
        }
        let la: HashSet<P3> = b.pieces.iter().map(|p| p.0).collect();
        let mut source = None;
        if let Some((a, z)) = entre {
            let vers = |x: Borne, n: i32| ajoute(x.0, FACES[x.1].map(|v| v * n));
            let s = vers(a, 1);
            m.blocs.insert(s, Bloc::neuf(Role::Source { plus: a.1 ^ 1, tension: volts, resistance: 0.01 }));
            m.blocs.insert(vers(z, 1), Bloc::neuf(Role::Masse));
            // Le retour : une barre de metal qui fait le tour sans rien toucher.
            let (de, a_) = (vers(a, 2), vers(z, 2));
            let borne = |f: fn(i32, i32) -> i32, d: i32| -> P3 { std::array::from_fn(|k| la.iter().map(|p| p[k]).reduce(f).unwrap_or(0) + d) };
            let (bas, haut) = (borne(i32::min, -3), borne(i32::max, 3));
            let mut avant = HashMap::from([(de, de)]);
            let mut file = VecDeque::from([de]);
            while let Some(p) = file.pop_front().filter(|p| *p != a_) {
                for d in FACES {
                    let q = ajoute(p, d);
                    if (0..3).all(|k| q[k] >= bas[k] && q[k] <= haut[k]) && !avant.contains_key(&q) && libre(&la, q) {
                        avant.insert(q, p);
                        file.push_back(q);
                    }
                }
            }
            if avant.contains_key(&a_) {
                let mut p = a_;
                loop {
                    m.blocs.insert(p, Bloc::neuf(Role::Masse));
                    if p == de {
                        break;
                    }
                    p = avant[&p];
                }
                source = Some(s);
            }
        }
        Essai { m, source, temps: 0.0, courbe: VecDeque::new(), lent: 1.0, cede: Vec::new(), reste: 0.0 }
    }
    pub fn regler(&mut self, volts: f64) {
        if let Some(Bloc { role: Role::Source { tension, .. }, .. }) = self.source.and_then(|s| self.m.blocs.get_mut(&s)) {
            if *tension != volts {
                *tension = volts;
                self.m.calme = false;
            }
        }
    }
    /// Avance de `dt` secondes, si l'ordinateur suit : sinon le banc va moins vite que le vrai temps, et le dit.
    pub fn avancer(&mut self, dt: f64) {
        self.reste = (self.reste + dt).min(0.25);
        let depart = std::time::Instant::now();
        let voulu = self.reste;
        while self.reste >= 0.05 {
            self.m.avancer(0.05, &Calme);
            self.temps += 0.05;
            self.reste -= 0.05;
            for e in std::mem::take(&mut self.m.evenements) {
                let nom = |k: u8| matiere(k).nom.to_string();
                let t = match e {
                    Evenement::Fond { matiere, .. } | Evenement::Use { matiere, .. } | Evenement::Perce { matiere, .. } | Evenement::Brule { matiere, .. } | Evenement::PrendFeu { matiere, .. } => nom(matiere),
                    _ => continue,
                };
                if !self.cede.contains(&t) {
                    self.cede.push(t);
                }
            }
            self.courbe.push_back([self.volts() as f32, self.amperes() as f32]);
            if self.courbe.len() > 200 {
                self.courbe.pop_front();
            }
            if depart.elapsed().as_secs_f64() > 0.012 {
                break;
            }
        }
        if voulu >= 0.05 {
            let k = if self.reste >= 0.05 { (0.05f64.max(voulu - self.reste) / voulu).clamp(0.001, 1.0) } else { 1.0 };
            self.lent = 0.8 * self.lent + 0.2 * k;
            if self.lent < 0.5 {
                self.reste = 0.0;
            }
        }
    }
    fn volts(&self) -> f64 {
        self.source.map_or(0.0, |s| self.m.blocs[&s].tension.abs())
    }
    pub fn amperes(&self) -> f64 {
        self.source.map_or(0.0, |s| self.m.blocs[&s].courant.abs())
    }
    pub fn branche(&self) -> bool {
        self.source.is_some()
    }
    /// Les tours par minute de chaque arbre.
    pub fn tours(&self) -> Vec<f64> {
        self.m.rotors.iter().filter(|r| r.bloque.is_none()).map(|r| r.vitesse * 60.0 / std::f64::consts::TAU).collect()
    }
    pub fn chaud(&self) -> f64 {
        self.m.pieces.values().map(|p| p.plus_chaud()).fold(0.0, f64::max)
    }
    pub fn lumens(&self) -> f64 {
        self.m.pieces.values().map(|p| p.lumens()).sum()
    }
    /// De chaque module qui tourne : l'axe, son milieu (en modules), l'angle.
    pub fn rotations(&self) -> BTreeMap<P3, (usize, [f64; 3], f64)> {
        self.m.rotors.iter().filter(|r| r.bloque.is_none()).flat_map(|r| r.pieces.iter().map(move |p| (*p, (r.axe, r.centre, r.angle)))).collect()
    }
    pub fn lancer(&mut self) {
        for k in 0..self.m.rotors.len() {
            let (p, i) = (self.m.rotors[k].pieces.first().copied(), self.m.rotors[k].inertie);
            // Un tour par seconde, d'une pichenette.
            if let Some(p) = p {
                self.m.lancer(p, i * std::f64::consts::TAU);
            }
        }
        self.m.calme = false;
    }
    pub fn allumer(&mut self) {
        let l: Vec<P3> = self.m.pieces.keys().copied().collect();
        l.into_iter().for_each(|p| {
            self.m.allumer(p);
        });
        self.m.calme = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::science::{exemples, plan::Corps};

    fn modele(nom: &str) -> Ouvrage {
        Ouvrage::de_plan(&exemples::tous().into_iter().find(|p| p.nom == nom).unwrap())
    }
    fn au_banc(o: &Ouvrage, volts: f64, s: f64) -> Essai {
        let b = bilan(o);
        let mut e = Essai::neuf(&b, Some((b.bornes[0], b.bornes[1])), volts);
        assert!(e.branche());
        for _ in 0..(s / 0.05) as usize {
            e.m.avancer(0.05, &Calme);
        }
        e
    }

    /// Le banc dit ce qui est vrai : l'ampoule eclaire sous 120 V et claque sous 1 000, le bois n'a pas de borne.
    #[test]
    fn le_banc_dit_vrai() {
        let o = modele("Ampoule 120 V");
        let e = au_banc(&o, 120.0, 4.0);
        assert!(e.lumens() > 300.0 && e.amperes() < 3.0, "{} lm, {} A", e.lumens(), e.amperes());
        let e = au_banc(&o, 1000.0, 4.0);
        assert!(e.m.pieces.values().any(|p| p.casse.iter().any(|c| *c)) && e.amperes() < 0.1);
        let mut o = Ouvrage::neuf("bois", sc::plan::PAS, [16; 3]);
        o.remplir(Corps::massif(sc::matieres::rang("chene").unwrap()), 0, |_| true);
        assert!(bilan(&o).bornes.is_empty());
    }
    /// Une barre de cuivre de trois modules : le courant la traverse d'un bout a l'autre, a toutes les echelles.
    #[test]
    fn le_banc_fait_le_tour() {
        for pas in [1_000_000, 10_000_000, sc::plan::PAS] {
            let mut o = Ouvrage::neuf("barre", pas, [48, 16, 16]);
            o.remplir(Corps::massif(sc::matieres::rang("cuivre").unwrap()), 0, |p| (7..9).contains(&p[1]) && (7..9).contains(&p[2]));
            let b = bilan(&o);
            assert_eq!(b.bornes.len(), 2);
            let mut e = Essai::neuf(&b, Some((b.bornes[0], b.bornes[1])), 12.0);
            e.m.avancer(0.05, &Calme);
            assert!(e.amperes() > 900.0, "{pas} : {}", e.amperes());
        }
    }
}
