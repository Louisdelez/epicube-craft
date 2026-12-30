//! Les populations : ce qu'une terre nourrit, comment un peuple de betes croit, se balance avec ses chasseurs ou s'effondre.
//!
//! - **La croissance logistique** (Verhulst) et la plus grande prise durable, `rK/4`, quand le stock est a moitie plein
//!   (Schaefer) : en prendre plus, et le stock s'eteint.
//! - **La proie et son chasseur** (Rosenzweig-MacArthur, reponse de Holling II) : le lievre d'Amerique et le lynx du Canada
//!   tournent en une dizaine d'annees, comme dans les registres de fourrures de la Compagnie de la baie d'Hudson (Elton,
//!   1924). Le lynx tient ici pour tous les chasseurs du lievre (coyote, hibou, autour), d'ou sa densite ; et il suit le
//!   lievre de trois ans, quand les registres disent un ou deux.
//! - **Le troupeau et sa pature** : les naissances et les morts dependent de ce que chacun trouve. Une nourriture qui repousse
//!   lentement (le lichen) laisse le troupeau depasser ce qu'elle porte, puis s'effondrer : les 29 rennes laches sur l'ile
//!   Saint-Matthieu en 1944 etaient 6 000 en 1963, et 42 en 1966 (Klein, 1968).
//!
//! Approximations : des densites moyennes, sans ages ni sexes, sans hasard ; le temps en annees.

/// Un pas de Runge-Kutta sur deux grandeurs.
fn rk4(x: [f64; 2], dt: f64, f: &dyn Fn([f64; 2]) -> [f64; 2]) -> [f64; 2] {
    let k1 = f(x);
    let k2 = f([x[0] + 0.5 * dt * k1[0], x[1] + 0.5 * dt * k1[1]]);
    let k3 = f([x[0] + 0.5 * dt * k2[0], x[1] + 0.5 * dt * k2[1]]);
    let k4 = f([x[0] + dt * k3[0], x[1] + dt * k3[1]]);
    [
        (x[0] + dt / 6.0 * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0])).max(0.0),
        (x[1] + dt / 6.0 * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1])).max(0.0),
    ]
}

/// Un stock qui croit seul jusqu'a ce que sa terre porte, et qu'on preleve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stock {
    pub n: f64,
    /// Croissance quand il est rare (par an), et ce que sa terre ou sa mer porte.
    pub r: f64,
    pub k: f64,
}

impl Stock {
    /// La plus grande prise que le stock rend chaque annee, a moitie plein.
    pub fn prise_durable(&self) -> f64 {
        self.r * self.k / 4.0
    }
    /// Il vit `ans`, et l'on en prend `prise` par an (pas plus qu'il n'y en a). Rend ce qu'on a pris.
    pub fn vivre(&mut self, ans: f64, prise: f64) -> f64 {
        let (mut pris, mut fait) = (0.0, 0.0);
        while fait < ans - 1e-9 {
            let dt = 0.01f64.min(ans - fait);
            fait += dt;
            let croit = self.r * self.n * (1.0 - self.n / self.k);
            let p = (prise.max(0.0) * dt).min(self.n + croit * dt);
            self.n = (self.n + croit * dt - p).max(0.0);
            pris += p;
        }
        pris
    }
}

/// Une proie et son chasseur, en tetes par kilometre carre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chasse {
    pub proie: f64,
    pub chasseur: f64,
    /// La proie : sa croissance quand elle est rare (par an), et ce que sa terre porte.
    pub r: f64,
    pub k: f64,
    /// Le chasseur : ce qu'il prend au plus (proies par an), la densite de proies ou il en prend la moitie, ce qu'une proie
    /// fait de chasseurs, et sa mort quand il ne trouve rien (par an).
    pub prend: f64,
    pub demi: f64,
    pub fait: f64,
    pub meurt: f64,
}

/// Le lievre d'Amerique et ses chasseurs, dans la foret boreale.
/// Un lynx prend un lievre par jour quand il y en a ; sans lievres, ses petits ne survivent pas.
pub const LIEVRE_ET_LYNX: Chasse = Chasse { proie: 300.0, chasseur: 0.5, r: 1.5, k: 600.0, prend: 365.0, demi: 100.0, fait: 0.00822, meurt: 2.0 };

impl Chasse {
    pub fn vivre(&mut self, ans: f64) {
        let c = *self;
        let f = |x: [f64; 2]| {
            let pris = c.prend * x[0] / (c.demi + x[0]);
            [c.r * x[0] * (1.0 - x[0] / c.k) - pris * x[1], x[1] * (c.fait * pris - c.meurt)]
        };
        let mut x = [self.proie, self.chasseur];
        let mut t = 0.0;
        while t < ans - 1e-9 {
            let dt = 0.002f64.min(ans - t);
            x = rk4(x, dt, &f);
            t += dt;
        }
        (self.proie, self.chasseur) = (x[0], x[1]);
    }
}

/// Un troupeau et ce qu'il broute : la pature en tonnes de matiere seche, les betes en tetes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pature {
    pub herbe: f64,
    /// Ce que la terre porte d'herbe, et sa repousse quand elle est rase (par an).
    pub plein: f64,
    pub repousse: f64,
    pub betes: f64,
    /// Ce qu'une bete mange par an (t), ses naissances et ses morts par tete et par an quand elle mange a sa faim.
    pub mange: f64,
    pub naissances: f64,
    pub morts: f64,
    /// Les morts de faim, par an, quand il n'y a plus rien.
    pub famine: f64,
    /// L'etat des betes (1 : grasses) : il suit ce qu'elles trouvent avec six mois de retard.
    pub etat: f64,
}

/// Les rennes de l'ile Saint-Matthieu (332 km2) et leur lichen d'hiver : une femelle sur deux, son premier faon a deux ans,
/// presque pas de morts tant qu'il y a a manger, ni loup ni chasseur.
pub const SAINT_MATTHIEU: Pature = Pature { herbe: 24_000.0, plein: 24_000.0, repousse: 0.08, betes: 29.0, mange: 0.9, naissances: 0.34, morts: 0.06, famine: 6.0, etat: 1.0 };

impl Pature {
    /// Ce que chacun trouve, au regard de sa faim (1 : assez). Le dernier dixieme de la pature, trop clair, ne nourrit
    /// personne, ni la part que la neige recouvre.
    pub fn faim(&self, neige: f64) -> f64 {
        ((self.herbe - (0.1 + neige.clamp(0.0, 0.9)) * self.plein) / (self.betes * self.mange).max(1e-9)).clamp(0.0, 1.0)
    }
    /// Le troupeau vit `ans` ; `neige` : la part de la pature que la neige met hors d'atteinte (0,3 l'hiver record de 1963-64).
    pub fn vivre(&mut self, ans: f64, neige: f64) {
        let mut t = 0.0;
        while t < ans - 1e-9 {
            let dt = 0.01f64.min(ans - t);
            t += dt;
            let f = self.faim(neige);
            let pris = (f * self.betes * self.mange * dt).min(self.herbe);
            self.herbe = (self.herbe + self.repousse * self.herbe * (1.0 - self.herbe / self.plein) * dt - pris).max(0.0);
            // Une bete maigre ne met pas bas ; une bete affamee meurt.
            self.etat += (f - self.etat) * dt / 0.5;
            let croit = self.naissances * self.etat * self.etat - self.morts - self.famine * (1.0 - self.etat);
            self.betes = (self.betes * (1.0 + croit * dt)).max(0.0);
        }
    }
}
