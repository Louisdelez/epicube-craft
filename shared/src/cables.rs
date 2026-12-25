//! Les cables tendus entre deux pylones (lot M10 du plan de la Suisse), partages par le serveur, qui y fait rouler les
//! sieges et les cabines, et par le jeu, qui les dessine.
//!
//! Une portee va d'un pylone a un autre, 96 blocs au plus ; des portees bout a bout font une ligne, que ses sieges
//! parcourent d'un bout a l'autre sans descendre des poulies.

/// La plus longue portee.
pub const PORTEE: f64 = 96.0;
/// Celle d'une grande cabine (X47).
pub const GRANDE_PORTEE: f64 = 160.0;
/// Le bas d'un siege pend a cette distance sous le cable.
pub const PENDANT: f64 = 2.6;
/// L'ecart entre celui qui monte et celui qui descend, de chaque cote du cable.
pub const COTE: f64 = 1.1;
/// Le demi-tour autour de la derniere poulie, en blocs de trajet.
const TOUR: f64 = 5.0;

pub type Portee = ([i32; 3], [i32; 3]);

/// Ou le cable passe sur ce pylone.
pub fn crochet(p: [i32; 3]) -> [f64; 3] {
    [p[0] as f64 + 0.5, p[1] as f64 + 0.8, p[2] as f64 + 0.5]
}

pub fn longueur((a, b): Portee) -> f64 {
    let (a, b) = (crochet(a), crochet(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Le cable a la part `t` (0 a 1) de sa portee : il pend un peu en son milieu.
pub fn point(p: Portee, t: f64) -> [f64; 3] {
    let (a, b) = (crochet(p.0), crochet(p.1));
    let creux = longueur(p) * 0.12 * t * (1.0 - t);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t - creux, a[2] + (b[2] - a[2]) * t]
}

/// Combien de cable il faut : un rouleau pour seize blocs.
pub fn rouleaux(p: Portee) -> u32 {
    (longueur(p) / 16.0).ceil().max(1.0) as u32
}

/// Une ligne : ses pylones, d'un bout a l'autre. Le premier est le plus petit des deux bouts : elle se nomme par lui.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub pts: Vec<[i32; 3]>,
    longs: Vec<f64>,
}

/// Les lignes que font ces portees (jamais plus de deux par pylone, jamais en rond : `tendre` y veille).
pub fn lignes(portees: &[Portee]) -> Vec<Ligne> {
    let voisins = |p: [i32; 3]| portees.iter().filter_map(move |&(a, b)| if a == p { Some(b) } else if b == p { Some(a) } else { None });
    let mut bouts: Vec<[i32; 3]> = portees.iter().flat_map(|p| [p.0, p.1]).filter(|p| voisins(*p).count() == 1).collect();
    bouts.sort();
    let mut out: Vec<Ligne> = Vec::new();
    for d in bouts {
        if out.iter().any(|l| l.pts.last() == Some(&d)) {
            continue;
        }
        let mut pts = vec![d];
        while let Some(q) = voisins(pts[pts.len() - 1]).find(|q| !pts.contains(q)) {
            pts.push(q);
        }
        let longs = pts.windows(2).map(|w| longueur((w[0], w[1]))).collect();
        out.push(Ligne { pts, longs });
    }
    out
}

impl Ligne {
    pub fn long(&self) -> f64 {
        self.longs.iter().sum()
    }

    /// Le cable a `s` blocs du premier pylone, et son cap.
    pub fn au(&self, s: f64) -> ([f64; 3], f64) {
        let mut s = s.clamp(0.0, self.long());
        let mut k = 0;
        while k + 1 < self.longs.len() && s > self.longs[k] {
            s -= self.longs[k];
            k += 1;
        }
        let (a, b) = (self.pts[k], self.pts[k + 1]);
        (point((a, b), s / self.longs[k].max(0.01)), ((b[0] - a[0]) as f64).atan2((b[2] - a[2]) as f64))
    }

    /// Le tour complet d'un siege.
    pub fn boucle(&self) -> f64 {
        2.0 * (self.long() + TOUR)
    }

    /// Le bas d'un siege a `s` blocs du depart de la boucle : il monte d'un cote, tourne, et revient de l'autre.
    pub fn siege(&self, s: f64) -> ([f64; 3], f64) {
        let (l, s) = (self.long(), s.rem_euclid(self.boucle()));
        // (la place sur le cable, l'angle du demi-tour)
        let (u, tour) = if s < l { (s, 0.0) } else if s < l + TOUR { (l, (s - l) / TOUR) } else if s < 2.0 * l + TOUR { (2.0 * l + TOUR - s, 1.0) } else { (0.0, 1.0 + (s - 2.0 * l - TOUR) / TOUR) };
        self.pendu(u, tour * std::f64::consts::PI)
    }

    /// Le bas d'une cabine a `u` blocs du premier pylone ; les deux cabines se croisent chacune de son cote.
    pub fn cabine(&self, u: f64, seconde: bool) -> ([f64; 3], f64) {
        self.pendu(u, if seconde { std::f64::consts::PI } else { 0.0 })
    }

    fn pendu(&self, u: f64, angle: f64) -> ([f64; 3], f64) {
        let (p, cap) = self.au(u);
        // Pres d'un pylone de passage, le cap tourne peu a peu.
        let (q, d) = (self.au(u - 1.5).0, self.au(u + 1.5).0);
        let cap = if (d[0] - q[0]).hypot(d[2] - q[2]) > 0.3 { (d[0] - q[0]).atan2(d[2] - q[2]) } else { cap };
        let yaw = cap + angle;
        ([p[0] + yaw.cos() * COTE, p[1] - PENDANT, p[2] - yaw.sin() * COTE], yaw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M10 : un siege fait le tour de sa ligne sans jamais bondir, demi-tours et pylones compris.
    #[test]
    fn un_siege_ne_bondit_pas() {
        let l = lignes(&[([90, 100, 0], [0, 60, 0]), ([90, 100, 0], [150, 130, 40])]);
        assert_eq!(l.len(), 1);
        let l = &l[0];
        assert_eq!(l.pts, [[0, 60, 0], [90, 100, 0], [150, 130, 40]]);
        let pas = 0.15;
        let mut avant = l.siege(0.0);
        for i in 1..=(l.boucle() / pas) as usize + 1 {
            let p = l.siege(i as f64 * pas);
            let d = (0..3).map(|k| (p.0[k] - avant.0[k]).powi(2)).sum::<f64>().sqrt();
            assert!(d < 0.35, "un bond de {d} au pas {i}");
            let a = (p.1 - avant.1).rem_euclid(std::f64::consts::TAU);
            assert!(a.min(std::f64::consts::TAU - a) < 0.2, "il pivote de {a} au pas {i}");
            avant = p;
        }
        assert_eq!(rouleaux(([0, 0, 0], [96, 0, 0])), 6);
    }
}
