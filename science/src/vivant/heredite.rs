//! L'heredite : ce que les petits tiennent de leurs parents, et ce que l'eleveur et le semeur en font.
//!
//! - **Mendel** : chaque parent donne au hasard l'un de ses deux genes ; le dominant cache le recessif. A la deuxieme
//!   generation, trois pour un ; neuf, trois, trois, un pour deux caracteres (Mendel compta 5 474 pois ronds pour 1 850 rides).
//! - **L'equation de l'eleveur** : ce que la lignee gagne d'une generation a l'autre est l'heritabilite fois l'ecart des
//!   parents choisis, `R = h2 S`. Divisee par l'age moyen des parents, elle donne le progres par an : une centaine de kilos de
//!   lait par vache et par an chez la Holstein.
//! - **La consanguinite** : un petit troupeau perd sa diversite, `F` croit de `1/(2 Ne)` par generation, et l'effectif qui
//!   compte est celui des reproducteurs, `Ne = 4 Nm Nf / (Nm + Nf)` (Wright) : un seul taureau, et le troupeau est petit.
//!
//! Le hasard est donne : un `Hasard` se seme d'un nombre, et rend toujours la meme suite.

/// Un tirage au sort qu'on peut rejouer (splitmix64).
#[derive(Clone, Copy, Debug)]
pub struct Hasard(pub u64);

impl Hasard {
    pub fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Entre 0 et 1.
    pub fn unite(&mut self) -> f64 {
        (self.suivant() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Pile ou face.
    pub fn piece(&mut self) -> bool {
        self.suivant() >> 63 == 1
    }
    /// Une loi normale centree reduite (Box-Muller).
    pub fn normale(&mut self) -> f64 {
        let u = self.unite().max(1e-300);
        let v = self.unite();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }
}

/// Une paire de genes en un lieu : `true` pour la forme dominante.
pub type Paire = [bool; 2];

/// Ce qu'un petit recoit : un gene de chaque parent, tire au sort.
pub fn croiser(pere: Paire, mere: Paire, h: &mut Hasard) -> Paire {
    [pere[h.piece() as usize], mere[h.piece() as usize]]
}

/// Ce qui se voit : le dominant cache le recessif.
pub fn se_voit(p: Paire) -> bool {
    p[0] || p[1]
}

/// L'effectif qui compte, pour `males` et `femelles` reproducteurs (Wright).
pub fn effectif(males: f64, femelles: f64) -> f64 {
    4.0 * males * femelles / (males + femelles).max(1e-12)
}

/// La consanguinite apres `generations` dans un effectif `ne`.
pub fn consanguinite(ne: f64, generations: f64) -> f64 {
    1.0 - (1.0 - 1.0 / (2.0 * ne.max(0.5))).powf(generations)
}

/// L'intensite de selection quand on garde la meilleure part `p` (troncature d'une loi normale) : la densite au seuil, sur p.
pub fn intensite(p: f64) -> f64 {
    let p = p.clamp(1e-6, 1.0 - 1e-9);
    // Le seuil, par dichotomie sur la queue de la loi normale.
    let queue = |z: f64| 0.5 * erfc(z / std::f64::consts::SQRT_2);
    let (mut a, mut b) = (-10.0, 10.0);
    for _ in 0..100 {
        let m = 0.5 * (a + b);
        if queue(m) > p { a = m } else { b = m }
    }
    let z = 0.5 * (a + b);
    (-0.5 * z * z).exp() / (std::f64::consts::TAU.sqrt() * p)
}

/// Le complement de la fonction d'erreur (Numerical Recipes, a 1,2e-7 pres).
fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t * (-z * z - 1.26551223 + t * (1.00002368 + t * (0.37409196 + t * (0.09678418 + t * (-0.18628806 + t * (0.27886807
        + t * (-1.13520398 + t * (1.48851587 + t * (-0.82215223 + t * 0.17087277))))))))).exp();
    if x >= 0.0 { r } else { 2.0 - r }
}

/// Le progres par an d'une lignee : heritabilite, intensite de selection, ecart entre les betes (dans l'unite du caractere),
/// et l'age moyen des parents a la naissance des petits (ans).
pub fn progres_par_an(h2: f64, intensite: f64, ecart: f64, intervalle: f64) -> f64 {
    h2 * intensite * ecart / intervalle.max(1e-9)
}

/// Une lignee de betes ou de plantes pour un caractere qui se mesure (le lait, le poids du grain) : chaque individu porte sa
/// valeur genetique ; ce qu'on mesure y ajoute le milieu.
#[derive(Clone, Debug)]
pub struct Lignee {
    pub valeurs: Vec<f64>,
    /// L'ecart que fait le milieu.
    pub milieu: f64,
}

impl Lignee {
    /// `n` individus, de moyenne `moyenne`, d'ecart genetique `genetique` et d'ecart de milieu `milieu`.
    pub fn nouvelle(n: usize, moyenne: f64, genetique: f64, milieu: f64, h: &mut Hasard) -> Lignee {
        Lignee { valeurs: (0..n).map(|_| moyenne + genetique * h.normale()).collect(), milieu }
    }
    pub fn moyenne(&self) -> f64 {
        self.valeurs.iter().sum::<f64>() / self.valeurs.len().max(1) as f64
    }
    /// Une generation : on mesure, on garde la meilleure part `garde`, on les accouple au hasard. Rend l'ecart des parents
    /// choisis a la moyenne mesuree (S).
    pub fn generation(&mut self, garde: f64, h: &mut Hasard) -> f64 {
        let n = self.valeurs.len();
        let mut mesures: Vec<(f64, f64)> = self.valeurs.iter().map(|&a| (a + self.milieu * h.normale(), a)).collect();
        let moyenne = mesures.iter().map(|x| x.0).sum::<f64>() / n as f64;
        mesures.sort_by(|a, b| b.0.total_cmp(&a.0));
        let k = ((garde * n as f64).round() as usize).clamp(2, n);
        let choisis = &mesures[..k];
        let s = choisis.iter().map(|x| x.0).sum::<f64>() / k as f64 - moyenne;
        // L'ecart genetique de la lignee de depart, que chaque petit retrouve pour moitie (l'aleas de Mendel).
        let va = {
            let m = self.moyenne();
            self.valeurs.iter().map(|a| (a - m).powi(2)).sum::<f64>() / n as f64
        };
        let tire = (0.5 * va).sqrt();
        self.valeurs = (0..n)
            .map(|_| {
                let p = choisis[(h.suivant() % k as u64) as usize].1;
                let m = choisis[(h.suivant() % k as u64) as usize].1;
                0.5 * (p + m) + tire * h.normale()
            })
            .collect();
        s
    }
}
