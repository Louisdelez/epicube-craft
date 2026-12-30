//! Ce sur quoi un engin roule, glisse ou se pose : la prise et le roulement de chaque matiere sur chaque sol, ses roues et ses
//! angles, et ou ils touchent.
use super::corps::*;
use super::Monde;
use crate::geometrie::*;
use crate::matieres::{Matiere, Nature};
use crate::plan::{cube, pave};

/// Ce qu'est le sol, pour ce qui s'y appuie.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Sol {
    /// La pierre, le beton, l'asphalte, la brique.
    #[default]
    Dur,
    Terre,
    Herbe,
    Sable,
    Neige,
    Glace,
    Metal,
    Bois,
}

/// Ce qui touche : une gomme, un metal, un bois, autre chose.
fn semelle(m: &Matiere) -> usize {
    match m.mot {
        "caoutchouc" => 0,
        "chene" | "pin" => 2,
        "glace" => 3,
        _ if m.nature == Nature::Metal => 1,
        _ => 4,
    }
}

/// La prise (la force de cote qu'il tient, sur le poids qu'il porte) et la resistance au roulement (de meme), au sec : valeurs
/// courantes des manuels ; d'un pneu, d'un bandage de fer, d'une roue de bois. Mouille, un sol dur perd pres de la moitie.
pub fn prise(m: &Matiere, sol: Sol, mouille: bool) -> (f64, f64) {
    const T: [[(f64, f64); 8]; 5] = [
        // Dur, terre, herbe, sable, neige, glace, metal, bois.
        [(0.90, 0.012), (0.65, 0.040), (0.45, 0.070), (0.45, 0.200), (0.28, 0.040), (0.12, 0.015), (0.70, 0.010), (0.75, 0.012)],
        [(0.45, 0.020), (0.45, 0.050), (0.35, 0.080), (0.40, 0.250), (0.08, 0.060), (0.03, 0.010), (0.22, 0.0015), (0.35, 0.010)],
        [(0.50, 0.018), (0.50, 0.050), (0.40, 0.080), (0.40, 0.250), (0.07, 0.060), (0.05, 0.015), (0.35, 0.006), (0.40, 0.010)],
        [(0.10, 0.015), (0.15, 0.050), (0.12, 0.080), (0.30, 0.250), (0.05, 0.060), (0.04, 0.010), (0.04, 0.005), (0.06, 0.010)],
        [(0.55, 0.020), (0.50, 0.050), (0.40, 0.080), (0.40, 0.250), (0.12, 0.060), (0.06, 0.015), (0.35, 0.006), (0.45, 0.012)],
    ];
    let (mu, cr) = T[semelle(m)][sol as usize];
    let k = match sol {
        Sol::Dur | Sol::Metal | Sol::Bois if mouille => 0.6,
        Sol::Terre | Sol::Herbe if mouille => 0.7,
        _ => 1.0,
    };
    (mu * k, cr)
}

/// Un bloc de sol, dans le monde.
#[derive(Clone, Copy, Debug)]
pub struct Boite {
    pub min: V3,
    pub max: V3,
    pub sol: Sol,
    pub mouille: bool,
}
impl Boite {
    fn dedans(&self, p: V3) -> bool {
        (0..3).all(|k| p[k] > self.min[k] && p[k] < self.max[k])
    }
}

/// Le sol naturel a la verticale d'un point : ses marches d'un metre y sont une pente.
#[derive(Clone, Copy, Debug)]
pub struct Pente {
    pub y: f64,
    pub normale: V3,
    pub sol: Sol,
    pub mouille: bool,
}

/// Un rouleau : une roue, un tambour. Son milieu et son axe dans la grille.
#[derive(Clone, Debug)]
pub struct Roue {
    pub membre: usize,
    pub element: usize,
    pub centre: V3,
    pub axe: V3,
    pub rayon: f64,
    /// La moitie de sa largeur.
    pub demi: f64,
    pub matiere: u8,
}

/// Un angle de la carcasse.
#[derive(Clone, Debug)]
pub struct Coin {
    pub membre: usize,
    pub element: usize,
    pub ou: V3,
    pub matiere: u8,
}

/// Ou quelque chose touche : dans les axes du chassis.
#[derive(Clone, Copy, Debug)]
pub struct Appui {
    pub membre: usize,
    pub element: usize,
    pub ou: V3,
    pub normale: V3,
    /// De combien il s'enfonce (m).
    pub fond: f64,
    pub prise: f64,
    /// D'une roue : son axe, et ce que le roulement lui coute par newton (m).
    pub roule: Option<(V3, f64)>,
    /// Ou s'exerce sa prise : d'une roue, au milieu de sa largeur ; et le bras de ce qui la retient de pivoter sur place (m).
    pub tient: V3,
    pub pivote: f64,
    /// Ce que cede ce qui touche (N/m) ; l'infini : rien.
    pub raideur: f64,
    pub cle: u64,
}

/// Des blocs, ranges par case d'un metre : un point ne regarde que ceux de la sienne.
#[derive(Default)]
pub struct Blocs {
    pub boites: Vec<Boite>,
    bas: [i64; 3],
    cotes: [i64; 3],
    /// De chaque case, ou commencent ses blocs dans `rangs`.
    debuts: Vec<u32>,
    rangs: Vec<u32>,
}
impl Blocs {
    /// Range ceux de `boites`, entre ces deux coins.
    pub fn ranger(&mut self, min: V3, max: V3) {
        self.bas = min.map(|x| x.floor() as i64);
        self.cotes = std::array::from_fn(|k| max[k].floor() as i64 - self.bas[k] + 1);
        self.debuts.clear();
        self.rangs.clear();
        let n = self.cotes.iter().map(|c| *c as f64).product::<f64>();
        // (Trop vaste, on les regardera un a un.)
        if self.boites.is_empty() || n > 4e5 {
            return;
        }
        let mut l: Vec<(u32, u32)> = Vec::with_capacity(self.boites.len());
        for (i, b) in self.boites.iter().enumerate() {
            let a: [i64; 3] = std::array::from_fn(|k| (b.min[k].floor() as i64 - self.bas[k]).max(0));
            let z: [i64; 3] = std::array::from_fn(|k| (b.max[k].ceil() as i64 - self.bas[k]).min(self.cotes[k]));
            for x in a[0]..z[0] {
                for y in a[1]..z[1] {
                    for w in a[2]..z[2] {
                        l.push(((x + self.cotes[0] * (y + self.cotes[1] * w)) as u32, i as u32));
                    }
                }
            }
        }
        l.sort_unstable();
        self.debuts.resize(n as usize + 1, 0);
        l.iter().for_each(|(c, _)| self.debuts[*c as usize + 1] += 1);
        (1..self.debuts.len()).for_each(|k| self.debuts[k] += self.debuts[k - 1]);
        self.rangs.extend(l.iter().map(|x| x.1));
    }
    fn case(&self, p: V3) -> Option<usize> {
        let q: [i64; 3] = std::array::from_fn(|k| p[k].floor() as i64 - self.bas[k]);
        (!self.debuts.is_empty() && (0..3).all(|k| q[k] >= 0 && q[k] < self.cotes[k])).then(|| (q[0] + self.cotes[0] * (q[1] + self.cotes[1] * q[2])) as usize)
    }
    /// Ceux ou ce point pourrait etre : ceux de sa case, ou tous s'ils ne sont pas ranges jusque-la.
    fn pres(&self, p: V3) -> impl Iterator<Item = &Boite> {
        let l = match self.case(p) {
            Some(c) => &self.rangs[self.debuts[c] as usize..self.debuts[c + 1] as usize],
            None => &[],
        };
        let tous = if self.case(p).is_none() { &self.boites[..] } else { &[] };
        l.iter().map(|i| &self.boites[*i as usize]).chain(tous)
    }
    /// Y en a-t-il a moins de `d` metres de ce point ?
    pub fn a_portee(&self, p: V3, d: f64) -> bool {
        if self.boites.is_empty() {
            return false;
        }
        let (a, b) = (p.map(|x| x - d), p.map(|x| x + d));
        if d > 3.0 || self.case(a).is_none() || self.case(b).is_none() {
            return self.boites.iter().any(|x| (0..3).all(|k| x.max[k] > a[k] && x.min[k] < b[k]));
        }
        let (i, j) = (a.map(|x| x.floor() as i64), b.map(|x| x.floor() as i64));
        (i[0]..=j[0]).any(|x| (i[1]..=j[1]).any(|y| (i[2]..=j[2]).any(|z| {
            let c = (x - self.bas[0] + self.cotes[0] * (y - self.bas[1] + self.cotes[1] * (z - self.bas[2]))) as usize;
            self.debuts[c + 1] > self.debuts[c]
        })))
    }
}

/// Ce que l'engin pourrait toucher.
pub struct Autour<'a> {
    pub blocs: &'a Blocs,
    pub monde: &'a dyn Monde,
    /// Y a-t-il du sol naturel tout pres ?
    pub pente: bool,
}

impl Autour<'_> {
    fn plein(&self, p: V3) -> bool {
        self.blocs.pres(p).any(|b| b.dedans(p))
    }

    /// Ce que touche un point : la normale, et de combien il y est entre.
    fn point(&self, p: V3) -> Option<(V3, f64, Sol, bool)> {
        let mut mieux: Option<(V3, f64, Sol, bool)> = None;
        for b in self.blocs.pres(p).filter(|b| b.dedans(p)) {
            let mut l: Vec<(f64, V3)> = (0..6).map(|f| {
                let k = f / 2;
                let d = if f % 2 == 0 { b.max[k] - p[k] } else { p[k] - b.min[k] };
                (d, fois(axe(k), if f % 2 == 0 { 1.0 } else { -1.0 }))
            }).collect();
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Une face que couvre le bloc d'a cote n'en est pas une.
            if let Some((d, n)) = l.into_iter().find(|(d, n)| !self.plein(plus(p, fois(*n, d + 0.02)))) {
                if mieux.is_none_or(|m| d < m.1) {
                    mieux = Some((n, d, b.sol, b.mouille));
                }
            }
        }
        if self.pente {
            if let Some(s) = self.monde.pente(p) {
                let d = (s.y - p[1]) * s.normale[1];
                if d > 0.0 && d < 1.5 && mieux.is_none_or(|m| d > m.1) {
                    mieux = Some((s.normale, d, s.sol, s.mouille));
                }
            }
        }
        mieux
    }

    /// Ce que touche un bord de roue (un cercle de centre `c`, d'axe `u`) : ou, la normale, l'enfoncement.
    fn cercle(&self, c: V3, u: V3, rayon: f64, l: &mut Vec<(V3, V3, f64, Sol, bool)>) {
        let radial = |n: V3| {
            let x = moins(n, fois(u, scalaire(n, u)));
            let d = norme(x);
            (d > 0.05).then(|| fois(x, 1.0 / d))
        };
        for b in &self.blocs.boites {
            if (0..3).any(|k| c[k] < b.min[k] - rayon || c[k] > b.max[k] + rayon) {
                continue;
            }
            let q: V3 = std::array::from_fn(|k| c[k].clamp(b.min[k], b.max[k]));
            let hors: Vec<usize> = (0..3).filter(|k| q[*k] != c[*k]).collect();
            if hors.len() == 1 {
                // Une face du bloc.
                let k = hors[0];
                let n = fois(axe(k), (c[k] - q[k]).signum());
                let Some(e) = radial(n) else { continue };
                let p = moins(c, fois(e, rayon));
                let d = (q[k] - p[k]) * n[k];
                if d > 0.0 && (0..3).all(|i| i == k || (p[i] > b.min[i] - 0.03 && p[i] < b.max[i] + 0.03)) {
                    l.push((p, n, d, b.sol, b.mouille));
                }
            } else if hors.len() > 1 {
                // Une arete, si elle est a l'air.
                let v = moins(c, q);
                let Some(e) = radial(v) else { continue };
                let r = scalaire(v, e);
                if r >= rayon || norme(moins(v, fois(e, r))) > 0.02 * pave() + 0.3 * rayon {
                    continue;
                }
                let couverte = hors.iter().any(|k| {
                    let mut p = q;
                    for i in &hors {
                        p[*i] += if i == k { 0.02 } else { -0.02 } * (c[*i] - q[*i]).signum();
                    }
                    self.plein(p)
                });
                if !couverte {
                    l.push((q, e, rayon - r, b.sol, b.mouille));
                }
            }
        }
        if self.pente {
            let Some(e) = radial([0.0, 1.0, 0.0]) else { return };
            let f = vectoriel(u, e);
            let mut mieux: Option<(f64, super::Pente)> = None;
            for a in [-1.0f64, -0.5, 0.0, 0.5, 1.0] {
                let p = plus(c, fois(plus(fois(e, -a.cos()), fois(f, a.sin())), rayon));
                if let Some(s) = self.monde.pente(p) {
                    let d = (s.y - p[1]) * s.normale[1];
                    if mieux.as_ref().is_none_or(|m| d > m.0) {
                        mieux = Some((d, s));
                    }
                }
            }
            if let Some((_, s)) = mieux.filter(|m| m.0 > -0.3 * rayon && m.0 < 2.0 * rayon + 1.0) {
                // La ou le bord touche le mieux cette pente.
                let Some(e) = radial(s.normale) else { return };
                let p = moins(c, fois(e, rayon));
                if let Some(s) = self.monde.pente(p) {
                    let d = (s.y - p[1]) * s.normale[1];
                    if d > 0.0 && d < 2.0 * rayon + 1.0 {
                        l.push((p, s.normale, d, s.sol, s.mouille));
                    }
                }
            }
        }
    }
}

/// Tous les appuis de l'engin en ce moment ; `proches` : ceux de ses coins qui ont quelque chose a leur portee.
pub fn appuis(corps: &Corps, roues: &[Roue], coins: &[Coin], proches: &[usize], autour: &Autour, l: &mut Vec<Appui>) {
    l.clear();
    let r = matrice(corps.q);
    let matiere = |m: u8| crate::matieres::matiere(m);
    let mut touche = Vec::new();
    for (n, w) in roues.iter().enumerate() {
        let p = corps.places()[w.membre];
        let (c, u) = (p.point(w.centre), par(&p.r, w.axe));
        let (cm, um) = (plus(corps.ou, par(&r, c)), par(&r, u));
        let bords: &[f64] = if w.demi > 1.2 * cube() { &[-1.0, 1.0] } else { &[0.0] };
        for (k, b) in bords.iter().enumerate() {
            touche.clear();
            autour.cercle(plus(cm, fois(um, b * (w.demi - 0.5 * cube()))), um, w.rayon, &mut touche);
            let m = matiere(w.matiere);
            for (i, (ou, normale, fond, sol, mouille)) in touche.iter().enumerate() {
                let (mu, cr) = prise(m, *sol, *mouille);
                // Une roue qui avance se laisse braquer : sa trace tourne avec elle au lieu de racler.
                let v = norme(corps.vitesse(w.membre, c));
                let pivote = if bords.len() > 1 { 0.5 * w.demi / (1.0 + (v / 0.3).powi(2)) } else { 0.0 };
                let tient = retour(&r, moins(moins(*ou, fois(um, b * (w.demi - 0.5 * cube()))), corps.ou));
                l.push(Appui {
                    membre: w.membre, element: w.element, ou: retour(&r, moins(*ou, corps.ou)), normale: retour(&r, *normale), fond: *fond, prise: mu, roule: Some((u, cr * (w.rayon - 0.5 * fond).max(0.3 * w.rayon))), tient, pivote: mu * pivote,
                    // Un pneu de vingt centimetres de large s'ecrase d'un centimetre sous deux cent cinquante kilos.
                    raideur: if m.mot == "caoutchouc" { 1.25e6 * w.demi.min(0.25) * 2.0 / bords.len() as f64 } else { f64::INFINITY },
                    cle: (n as u64) << 8 | (k as u64) << 4 | (i as u64 & 15) | 1 << 40,
                });
            }
        }
    }
    let debut = l.len();
    for (n, c) in proches.iter().map(|n| (*n, &coins[*n])) {
        let p = corps.places()[c.membre].point(c.ou);
        let monde = plus(corps.ou, par(&r, p));
        if let Some((normale, fond, sol, mouille)) = autour.point(monde) {
            let m = matiere(c.matiere);
            l.push(Appui { membre: c.membre, element: c.element, ou: p, normale: retour(&r, normale), fond, prise: prise(m, sol, mouille).0, roule: None, tient: p, pivote: 0.0, raideur: if m.mot == "caoutchouc" { 3e5 } else { f64::INFINITY }, cle: n as u64 });
        }
    }
    trier(l, debut);
}

/// Une face plate touche par des dizaines de coins : les plus ecartes suffisent a la tenir.
fn trier(l: &mut Vec<Appui>, debut: usize) {
    if l.len() - debut <= 8 {
        return;
    }
    let coins = l.split_off(debut);
    let mut groupes: Vec<(usize, V3, Vec<Appui>)> = Vec::new();
    for a in coins {
        match groupes.iter_mut().find(|g| g.0 == a.membre && scalaire(g.1, a.normale) > 0.95) {
            Some(g) => g.2.push(a),
            None => groupes.push((a.membre, a.normale, vec![a])),
        }
    }
    for (_, n, g) in groupes {
        if g.len() <= 8 {
            l.extend(g);
            continue;
        }
        let u = unite(vectoriel(n, if n[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
        let v = vectoriel(n, u);
        let mut pris: Vec<usize> = vec![(0..g.len()).max_by(|a, b| g[*a].fond.total_cmp(&g[*b].fond)).unwrap()];
        for k in 0..8 {
            let (s, c) = (k as f64 * std::f64::consts::FRAC_PI_4 + 0.1).sin_cos();
            let d = plus(fois(u, c), fois(v, s));
            // Ce qui s'enfonce plus passe devant ce qui est a peine plus loin.
            let i = (0..g.len()).max_by(|a, b| (scalaire(g[*a].ou, d) + 20.0 * g[*a].fond).total_cmp(&(scalaire(g[*b].ou, d) + 20.0 * g[*b].fond))).unwrap();
            if !pris.contains(&i) {
                pris.push(i);
            }
        }
        l.extend(pris.into_iter().map(|i| g[i]));
    }
}
