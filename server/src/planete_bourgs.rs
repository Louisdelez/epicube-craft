//! Les villes, les villages et les petits lieux de la Terre (lot N3 de `docs/plan-terre/09-pays-et-astral.md`), poses sur
//! le terrain du service : chacun se batit une fois, la premiere fois qu'on approche (voir `shared::planete::bourgs`).
use super::*;
use shared::planete::bourgs::{self, Bourg, Col, Resume};
use shared::planete::contrees;
use shared::planete::lieux;
use shared::planete::rails;
use shared::planete::rails_pose::{Loin, Pose, Sol};

/// Les lieux batis gardes en memoire (un village pese quelques centaines de Ko, une grande ville deux Mo).
const BOURGS: usize = 192;
/// Les regles a partir desquelles la Terre est habitee.
const HABITEE: u16 = 3;
/// Celles a partir desquelles ses vrais trains roulent.
const FERREE: u16 = 4;

type Une = Arc<OnceLock<Option<Arc<Bourg>>>>;

#[derive(Default)]
pub(super) struct Bourgs {
    /// Chaque lieu, et quand on l'a demande pour la derniere fois.
    vus: Mutex<(u64, HashMap<usize, (u64, Une)>)>,
}

impl Bourgs {
    fn place(&self, i: usize) -> Une {
        let mut g = self.vus.lock().unwrap_or_else(|e| e.into_inner());
        g.0 += 1;
        let quand = g.0;
        if g.1.len() >= BOURGS && !g.1.contains_key(&i) {
            // Les plus oublies s'en vont.
            let mut ages: Vec<u64> = g.1.values().map(|v| v.0).collect();
            ages.sort_unstable();
            let seuil = ages[ages.len() / 3];
            g.1.retain(|_, v| v.0 > seuil);
        }
        let e = g.1.entry(i).or_default();
        e.0 = quand;
        e.1.clone()
    }
}

impl Service {
    /// Ce lieu, bati ; None s'il n'a pas trouve son terrain, ou si la partie garde ici une Terre d'avant les villes.
    pub(super) fn bourg(&self, i: usize) -> Option<Arc<Bourg>> {
        let l = lieux::table().lieux.get(i)?;
        self.bourgs.place(i).get_or_init(|| {
            let (x, z) = globe::colonne_de(l.lat, l.lon);
            let r = bourgs::PORTEE as f64;
            let regles = [(0.0, 0.0), (-r, -r), (r, -r), (-r, r), (r, r)].iter().map(|d| self.regles(x + d.0, z + d.1)).min().unwrap_or(0);
            if regles < HABITEE {
                return None;
            }
            // Un petit lieu laisse la place aux villages.
            let villages: Vec<Arc<Bourg>> = if l.genre.habite() || l.gare.is_some() { vec![] } else {
                lieux::table().autour(l.lat, l.lon, 2.0 * r).into_iter().filter(|(_, j)| lieux::table().lieux[*j].genre.habite()).filter_map(|(_, j)| self.bourg(j)).collect()
            };
            let voisins: Vec<&Bourg> = villages.iter().map(|b| &**b).collect();
            let loupes = std::cell::RefCell::new(self.loupes());
            bourgs::batir(i, &|x, z| {
                let c = match self.nus.lire(&(x >> 4, z >> 4)) {
                    Some(k) => k.c[((z & 15) * 16 + (x & 15)) as usize],
                    None => self.colonne(&mut loupes.borrow_mut(), x as f64 + 0.5, z as f64 + 0.5),
                };
                col(&c)
            }, &voisins, regles >= FERREE).map(Arc::new)
        }).clone()
    }

    /// Les lieux batis qui peuvent toucher ce carre.
    pub(super) fn bourgs_du_carre(&self, cx: i32, cz: i32) -> Vec<Arc<Bourg>> {
        if self.etages.iter().all(|e| e.regles < HABITEE) {
            return vec![];
        }
        self.bourgs_autour(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0, 12.0)
    }

    /// Les lieux batis a moins de `rayon` metres de (x, z).
    fn bourgs_autour(&self, x: f64, z: f64, rayon: f64) -> Vec<Arc<Bourg>> {
        let (lat, lon) = globe::latlon_de(x, z);
        let mut v: Vec<usize> = lieux::table().autour(lat, lon, bourgs::PORTEE as f64 + rayon).into_iter().map(|v| v.1).collect();
        v.sort_unstable();
        let r = rayon as i32 + 16;
        v.into_iter().filter_map(|i| self.bourg(i)).filter(|b| {
            let c = b.resume.cadre;
            x as i32 + r >= c[0] - 32 && x as i32 - r <= c[2] + 32 && z as i32 + r >= c[1] - 32 && z as i32 - r <= c[3] + 32
        }).collect()
    }

    /// Les chemins de fer qui passent pres de ce carre.
    pub(super) fn rails_du_carre(&self, cx: i32, cz: i32) -> Option<Pose> {
        (self.regles(cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0) >= FERREE).then(|| Pose::autour(rails::reseau(), cx, cz)).flatten()
    }

    /// Ceux qu'une tuile d'horizon montre.
    pub(super) fn rails_de_loin(&self, t: Tuile) -> Option<Loin<'static>> {
        if t.pas() > 5.0 {
            return None;
        }
        let (a, b) = (t.point(0, 0), t.point(horizon::N as i32, horizon::N as i32));
        let (x, z) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        (self.regles(x, z) >= FERREE).then(|| Loin::autour(rails::reseau(), x, z, (b.0 - a.0).abs() * 0.75)).flatten()
    }

    /// Ce qu'une tuile d'horizon montre des toits : (x, z) donne la hauteur et l'aspect, s'il y a un batiment.
    pub(super) fn toits_de_loin(&self, t: Tuile) -> Vec<Arc<Bourg>> {
        // Au-dela, une maison tient entre deux points.
        if t.pas() > 5.0 || self.etages.iter().all(|e| e.regles < HABITEE) {
            return vec![];
        }
        let (a, b) = (t.point(0, 0), t.point(horizon::N as i32, horizon::N as i32));
        self.bourgs_autour((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (b.0 - a.0).abs() * 0.75)
    }
}

/// Une colonne de la recette, telle qu'un chantier la lit.
fn col(c: &Colonne) -> Col {
    let sol = c.sol();
    let bloc = |y: i32| c.matiere(y).map_or(blocks::DIRT, |m| contrees::bloc(shared::planete::milieu::MATIERES[m as usize]));
    Col { sol, eau: (c.haut > sol).then_some(c.haut), dessus: bloc(sol - 1), sous: bloc(sol - 3) }
}

/// Le carre, une fois le terrain venu aux villages : chaque colonne monte ou descend tout entiere ; celle d'une eau
/// comblee devient de la terre.
pub(super) fn dresser(c: &mut [Colonne; 256], (cx, cz): (i32, i32), bourgs: &[Arc<Bourg>], terre: &dyn Fn(i32, i32) -> Colonne) {
    for b in bourgs {
        let Some(k) = b.carres.get(&(cx, cz)).filter(|k| !k.sols.is_empty()) else { continue };
        for (c, de) in c.iter_mut().zip(&k.sols).filter(|(_, de)| **de != 0) {
            if c.haut > c.sol() {
                let s = terre(b.resume.site[0], b.resume.site[2]);
                if s.haut == s.sol() {
                    *c = s.decalee(c.sol() + *de as i32 - s.haut);
                }
            } else {
                *c = c.decalee(*de as i32);
            }
        }
    }
}

/// Le carre, une fois le ballast et ses talus poses. Une eau que la voie comble devient de la terre, celle de l'axe.
pub(super) fn terrasser(c: &mut [Colonne; 256], p: &Pose) {
    // De quoi faire de la terre : une colonne au sec du meme carre.
    let sec = c.iter().find(|c| c.haut == c.sol()).copied();
    for (k, c) in c.iter_mut().enumerate() {
        let Some(s) = p.terrasser(k) else { continue };
        let but = match s {
            Sol::Plan(y) => y,
            Sol::Entre(a, b) => c.haut.clamp(a, b),
        };
        if c.haut > c.sol() {
            // Dans l'eau, un talus ne se voit que s'il en sort.
            if s == Sol::Plan(but) || but > c.haut {
                *c = match sec {
                    Some(t) => t.decalee(but - t.haut),
                    None => Colonne::terre(but, c),
                };
            }
        } else if but != c.haut {
            *c = c.decalee(but - c.haut);
        }
    }
}

pub(super) fn resume(b: &Bourg) -> Resume {
    b.resume.clone()
}
