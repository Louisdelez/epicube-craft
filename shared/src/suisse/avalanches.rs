//! Les avalanches de la Suisse (lot A13). Comme les tornades d'Amerique, elles se calculent de la graine, du jour et de
//! l'heure : le serveur et les joueurs les voient au meme endroit, au meme moment, sans se parler.
//!
//! Elles suivent toujours les memes couloirs : d'une pente raide chargee de neige (sous les cimes et plus haut), la
//! coulee descend la plus grande pente jusqu'a ce que le terrain s'aplatisse. Un couloir se voit : aucun arbre n'y
//! pousse. Une foret de vingt blocs arrete la coulee ; un ratelier paravalanche compte pour dix blocs de foret.
//! Elle ne casse que la neige, les herbes et les feuilles (la regle `tempetes_destructrices` lui en donne plus).
use crate::gen::Seed;
use crate::util::hash;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Un couloir au plus par carre de ce cote.
pub const CARRE: i32 = 160;
/// Le pas du trace, en blocs.
pub const PAS: i32 = 3;
/// Le plus long des couloirs, en pas.
pub const PAS_MAX: usize = 96;
/// La demi-largeur de la coulee.
pub const LARGEUR: i32 = 4;
/// Sa vitesse le long du couloir, en blocs par seconde.
pub const VITESSE: f64 = 10.0;
/// Les blocs de foret qui l'arretent.
pub const FORET: f64 = 20.0;
/// Ce que pese un ratelier, en blocs de foret.
pub const RATELIER: f64 = 10.0;
/// Le nuage reste apres l'arret, en secondes.
pub const RETOMBEE: f64 = 12.0;
/// Les secondes d'une journee.
const JOUR: f64 = crate::temps::JOUR;
/// D'ou part une coulee : la neige tient au-dessus de cette hauteur sur les lacs.
const DEPART: i32 = 115;

/// Le trace d'un couloir : un point de surface par pas, du haut vers le bas.
#[derive(Debug, PartialEq)]
pub struct Couloir {
    pub points: Vec<[i32; 3]>,
    pub grain: u32,
}

impl Couloir {
    /// Sa longueur en blocs.
    pub fn longueur(&self) -> f64 {
        (self.points.len().saturating_sub(1) as i32 * PAS) as f64
    }

    /// Le point du trace a `d` blocs du depart.
    pub fn point(&self, d: f64) -> [i32; 3] {
        let i = ((d / PAS as f64).floor().max(0.0) as usize).min(self.points.len() - 1);
        self.points[i]
    }

    /// La direction de la coulee en `d` (x, z), d'un bloc.
    pub fn pente(&self, d: f64) -> [f64; 2] {
        let i = ((d / PAS as f64).floor().max(0.0) as usize).min(self.points.len().saturating_sub(2));
        let (a, b) = (self.points[i], self.points[(i + 1).min(self.points.len() - 1)]);
        let (dx, dz) = ((b[0] - a[0]) as f64, (b[2] - a[2]) as f64);
        let l = dx.hypot(dz).max(1e-6);
        [dx / l, dz / l]
    }

    /// A quelle distance du trace est (x, z), et a quel endroit du trace (en blocs du depart).
    pub fn proche(&self, x: f64, z: f64) -> (f64, f64) {
        let mut best = (f64::INFINITY, 0.0);
        for (i, w) in self.points.windows(2).enumerate() {
            let (ax, az, bx, bz) = (w[0][0] as f64 + 0.5, w[0][2] as f64 + 0.5, w[1][0] as f64 + 0.5, w[1][2] as f64 + 0.5);
            let (vx, vz) = (bx - ax, bz - az);
            let l2 = (vx * vx + vz * vz).max(1e-6);
            let t = (((x - ax) * vx + (z - az) * vz) / l2).clamp(0.0, 1.0);
            let d = (x - ax - vx * t).hypot(z - az - vz * t);
            if d < best.0 {
                best = (d, (i as f64 + t) * PAS as f64);
            }
        }
        best
    }

    /// Le carre qui le contient tout entier (x0, z0, x1, z1), avec sa largeur.
    pub fn emprise(&self) -> [i32; 4] {
        let mut e = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for p in &self.points {
            e = [e[0].min(p[0]), e[1].min(p[2]), e[2].max(p[0]), e[3].max(p[2])];
        }
        [e[0] - LARGEUR - 1, e[1] - LARGEUR - 1, e[2] + LARGEUR + 1, e[3] + LARGEUR + 1]
    }
}

/// Le couloir du carre (kx, kz), s'il en a un. Garde en memoire : le chunk, le serveur et le joueur le redemandent
/// souvent.
pub fn couloir(seed: Seed, kx: i32, kz: i32) -> Option<Arc<Couloir>> {
    type Cache = Mutex<HashMap<(u32, u64, i32, i32), Option<Arc<Couloir>>>>;
    static CACHE: std::sync::OnceLock<Cache> = std::sync::OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let cle = (seed.n, seed.full, kx, kz);
    if let Some(c) = cache.lock().ok().and_then(|m| m.get(&cle).cloned()) {
        return c;
    }
    let c = tracer(seed, kx, kz).map(Arc::new);
    if let Ok(mut m) = cache.lock() {
        if m.len() > 40_000 {
            m.clear();
        }
        m.insert(cle, c.clone());
    }
    c
}

/// Trace le couloir d'un carre : on part du point le plus haut de quelques essais, et l'on descend la plus grande pente.
fn tracer(seed: Seed, kx: i32, kz: i32) -> Option<Couloir> {
    let g = hash(kx, 0xA7A1, kz, seed.n);
    if g % 3 != 0 {
        return None;
    }
    let mer = seed.sea();
    let h = |x: i32, z: i32| super::relief::colonne(seed, x, z).h;
    // Le plus haut de six essais dans le carre.
    let (mut x, mut z, mut y) = (0, 0, i32::MIN);
    for k in 0..6 {
        let r = hash(kx, 0xA7A2 + k, kz, seed.n);
        let (ex, ez) = (kx * CARRE + (r % CARRE as u32) as i32, kz * CARRE + ((r >> 12) % CARRE as u32) as i32);
        let ey = h(ex, ez);
        if ey > y {
            (x, z, y) = (ex, ez, ey);
        }
    }
    if y - mer < DEPART {
        return None;
    }
    let mut points = vec![[x, y, z]];
    let mut plat = 0;
    while points.len() < PAS_MAX {
        let mut bas = (i32::MAX, 0, 0);
        for (dx, dz) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
            let (nx, nz) = (x + dx * PAS, z + dz * PAS);
            let ny = h(nx, nz);
            if ny < bas.0 {
                bas = (ny, nx, nz);
            }
        }
        // Le terrain s'aplatit : deux pas de suite sans descendre d'au moins un bloc, et la coulee s'etale.
        if bas.0 > y - 1 {
            plat += 1;
            if plat >= 2 || bas.0 > y {
                break;
            }
        } else {
            plat = 0;
        }
        (y, x, z) = bas;
        points.push([x, y, z]);
        if y - mer < 12 {
            break;
        }
    }
    // Une vraie pente : au moins quarante blocs de chute, et raide au depart.
    let chute = points[0][1] - points.last()?[1];
    let raide = points.len() > 4 && points[0][1] - points[3][1] >= 3 * PAS * 3 / 4;
    (chute >= 40 && raide).then_some(Couloir { points, grain: g })
}

/// Les couloirs qui passent dans ce rectangle (x0, z0, x1, z1).
pub fn couloirs_dans(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Arc<Couloir>> {
    // Un couloir s'eloigne de son carre d'au plus son trace.
    let m = PAS * PAS_MAX as i32 + LARGEUR + 1;
    let mut out = Vec::new();
    for kx in (x0 - m).div_euclid(CARRE)..=(x1 + m).div_euclid(CARRE) {
        for kz in (z0 - m).div_euclid(CARRE)..=(z1 + m).div_euclid(CARRE) {
            if let Some(c) = couloir(seed, kx, kz) {
                let e = c.emprise();
                if e[0] <= x1 && e[2] >= x0 && e[1] <= z1 && e[3] >= z0 {
                    out.push(c);
                }
            }
        }
    }
    out
}

/// Cette colonne est-elle dans un couloir ? Rien n'y pousse.
pub fn dans(couloirs: &[Arc<Couloir>], x: i32, z: i32) -> bool {
    couloirs.iter().any(|c| {
        let e = c.emprise();
        (e[0]..=e[2]).contains(&x) && (e[1]..=e[3]).contains(&z) && c.proche(x as f64 + 0.5, z as f64 + 0.5).0 <= LARGEUR as f64 + 0.5
    })
}

/// Le depart de la coulee d'un couloir ce jour-la, en fraction du jour ; None si elle ne part pas.
pub fn depart(c: &Couloir, jour: u64) -> Option<f64> {
    let r = hash(c.grain as i32, 0xA7A3, jour as i32, (jour >> 32) as u32);
    // Un jour sur quatre, entre le milieu de la matinee et la fin de l'apres-midi.
    (r % 4 == 0).then(|| 0.06 + ((r >> 8) % 1000) as f64 / 1000.0 * 0.38)
}

/// Une coulee en cours.
#[derive(Clone, Debug)]
pub struct Avalanche {
    pub couloir: Arc<Couloir>,
    /// Les secondes depuis son depart.
    pub age: f64,
}

impl Avalanche {
    /// Ou en est le front, en blocs du depart, s'il n'est arrete nulle part avant.
    pub fn front(&self) -> f64 {
        (self.age * VITESSE).min(self.couloir.longueur())
    }

    /// Le front, arrete a `arret` blocs (par la foret, ou le bas du couloir).
    pub fn front_arrete(&self, arret: f64) -> f64 {
        self.front().min(arret)
    }
}

/// Les coulees en cours dont le couloir passe a `r` blocs de (x, z), ce jour a cette heure (0 a l'aube).
pub fn avalanches(seed: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64, echelle: f64) -> Vec<Avalanche> {
    let r = r.max(0.0);
    let mut out = Vec::new();
    for c in couloirs_dans(seed, (x - r) as i32, (z - r) as i32, (x + r) as i32, (z + r) as i32) {
        let Some(t0) = depart(&c, jour) else { continue };
        let age = (heure.rem_euclid(1.0) - t0) * JOUR / echelle;
        if age >= 0.0 && age <= c.longueur() / VITESSE + RETOMBEE && c.proche(x, z).0 <= r {
            out.push(Avalanche { couloir: c, age });
        }
    }
    out
}

/// Une coulee partira-t-elle dans les `s` secondes, a `r` blocs de (x, z) ? La clochette des cimes l'entend venir.
pub fn bientot(seed: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64, echelle: f64, s: f64) -> bool {
    couloirs_dans(seed, (x - r) as i32, (z - r) as i32, (x + r) as i32, (z + r) as i32).iter().any(|c| {
        depart(c, jour).is_some_and(|t0| (0.0..=s).contains(&((t0 - heure.rem_euclid(1.0)) * JOUR / echelle))) && c.proche(x, z).0 <= r
    })
}

/// Ou la foret arrete la coulee, en blocs du depart. `foret(p)` dit ce qui pousse ou se dresse autour du point de trace
/// `p`, en blocs de foret : `PAS` pour un pas boise, `RATELIER` pour un ratelier, 0 pour rien.
pub fn arret(c: &Couloir, foret: impl Fn([i32; 3]) -> f64) -> f64 {
    let mut traverse = 0.0;
    for (i, p) in c.points.iter().enumerate() {
        traverse += foret(*p);
        if traverse >= FORET {
            return i as f64 * PAS as f64;
        }
    }
    c.longueur()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};

    fn des_couloirs(g: u32) -> Vec<Arc<Couloir>> {
        let seed = graine(Seed::current(g), SUISSE);
        // Les Hautes Alpes, a l'aller.
        couloirs_dans(seed, -1200, 2000, 1200, 2700)
    }

    /// A13 : les couloirs existent dans les hautes montagnes, partent haut, descendent toujours, et rien n'y pousse.
    #[test]
    fn les_couloirs_descendent_des_cimes() {
        let mut vus = 0;
        for g in [3, 7, 11] {
            let seed = graine(Seed::current(g), SUISSE);
            let cs = des_couloirs(g);
            vus += cs.len();
            for c in &cs {
                assert!(c.points[0][1] - seed.sea() >= DEPART && c.points[0][1] - c.points.last().unwrap()[1] >= 40);
                assert!(c.points.windows(2).all(|w| w[1][1] <= w[0][1] + 1), "{:?}", c.points);
                assert!(dans(&cs, c.points[2][0], c.points[2][2]));
            }
            // Et aucun sur le Plateau.
            assert!(couloirs_dans(seed, -600, -400, 600, 400).is_empty());
        }
        assert!(vus >= 12, "{vus} couloirs");
    }

    /// A13 : une coulee part a son heure, avance, et la clochette l'entend venir une minute avant.
    #[test]
    fn une_coulee_part_et_s_annonce() {
        let g = 7;
        let seed = graine(Seed::current(g), SUISSE);
        let c = des_couloirs(g).into_iter().next().unwrap();
        let (jour, t0) = (0..40u64).find_map(|j| depart(&c, j).map(|t| (j, t))).unwrap();
        let [x, _, z] = c.points[0];
        let (x, z) = (x as f64, z as f64);
        assert!(bientot(seed, x, z, 50.0, jour, t0 - 30.0 / JOUR, 1.0, 60.0));
        assert!(!bientot(seed, x, z, 50.0, jour, t0 + 30.0 / JOUR, 1.0, 60.0));
        assert!(avalanches(seed, x, z, 50.0, jour, t0 - 1.0 / JOUR, 1.0).iter().all(|a| a.couloir.grain != c.grain));
        let a = avalanches(seed, x, z, 50.0, jour, t0 + 3.0 / JOUR, 1.0).into_iter().find(|a| a.couloir.grain == c.grain).unwrap();
        assert!((a.front() - 3.0 * VITESSE).abs() < 1.0);
    }

    /// A13 : vingt blocs de foret arretent la coulee ; deux rateliers aussi ; sans rien, elle va jusqu'en bas.
    #[test]
    fn la_foret_arrete_la_coulee() {
        let points: Vec<[i32; 3]> = (0..40).map(|i| [0, 200 - i * 2, i * PAS]).collect();
        let c = Couloir { points, grain: 1 };
        assert_eq!(arret(&c, |_| 0.0), c.longueur());
        // Une foret qui commence a 60 blocs du depart : vingt blocs plus loin, c'est fini.
        let a = arret(&c, |p| if p[2] >= 60 { PAS as f64 } else { 0.0 });
        assert!((78.0..=81.0).contains(&a), "{a}");
        let r = arret(&c, |p| if p[2] == 30 || p[2] == 33 { RATELIER } else { 0.0 });
        assert!((30.0..=33.0).contains(&r), "{r}");
    }
}
