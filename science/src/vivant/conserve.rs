//! Ce qui se garde et ce qui se gate : les microbes qui alterent les denrees, et ceux qu'on met au travail.
//!
//! - **La croissance** suit le modele de Ratkowsky (la racine du taux croit comme l'ecart a la temperature minimale) et
//!   s'arrete quand l'eau libre (l'activite de l'eau) ou l'acidite manquent : les bacteries qui gatent ne poussent plus sous
//!   0,95 ni sous pH 4,5, les moisissures sous 0,80 et seulement a l'air. C'est pourquoi le sel, le sucre, le sechage, le vinaigre
//!   et le froid conservent.
//! - **Le temps de latence** (Baranyi) : un microbe arrive sur une denree met un temps a s'y mettre.
//! - **Une denree est gatee** quand elle porte dix millions de bacteries par gramme, ou que la moisissure se voit.
//! - **La fermentation** : la levure fait de l'alcool, 0,47 g par gramme de sucre (0,51 au plus), jusqu'a quinze degres
//!   qu'elle ne supporte plus.
//!
//! Etalonne sur les durees connues : la viande fraiche se garde une semaine a 4 degres, un jour a 20 ; le lait pasteurise
//! une dizaine de jours au froid ; le pain moisit en une semaine. Approximations : une seule flore de chaque sorte, pas de
//! germes de maladie (le jeu n'en a pas), pas de rancissement des graisses.

/// Une flore qui gate : ses temperatures, la pente de Ratkowsky, et ce qu'il lui faut d'eau et de douceur.
pub struct Flore {
    pub nom: &'static str,
    pub t_min: f64,
    pub t_max: f64,
    /// Racine du taux (par heure), par degre au-dessus du minimum.
    pub pente: f64,
    pub eau_min: f64,
    pub ph_min: f64,
    /// Elle ne pousse qu'a l'air.
    pub air: bool,
}

/// Les bacteries qui gatent la viande, le poisson et le lait, meme au froid.
pub const BACTERIES: Flore = Flore { nom: "bacteries", t_min: -7.0, t_max: 40.0, pente: 0.0316, eau_min: 0.95, ph_min: 4.5, air: false };
/// Les moisissures du pain, des fruits et des confitures.
pub const MOISISSURES: Flore = Flore { nom: "moisissures", t_min: -6.0, t_max: 37.0, pente: 0.01254, eau_min: 0.80, ph_min: 2.0, air: true };

impl Flore {
    /// Son taux de croissance (par heure) dans ces conditions.
    pub fn taux(&self, t: f64, eau: f64, ph: f64, air: bool) -> f64 {
        if t <= self.t_min || t >= self.t_max || (self.air && !air) {
            return 0.0;
        }
        let r = self.pente * (t - self.t_min) * (1.0 - (0.3 * (t - self.t_max)).exp());
        let e = ((eau - self.eau_min) / (1.0 - self.eau_min)).clamp(0.0, 1.0);
        // (Au-dessus de pH 6, l'acidite ne les gene plus.)
        let a = ((ph - self.ph_min) / (6.0 - self.ph_min)).clamp(0.0, 1.0);
        r * r * e * a
    }
}

/// Une denree : ce qui y vit, en logarithmes de germes par gramme, et ce qui la protege.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Denree {
    pub bacteries: f64,
    pub moisissures: f64,
    /// Ou en sont les microbes de leur mise en route (Baranyi : rapport q / (1 + q)).
    pub pret: [f64; 2],
    /// L'activite de l'eau (1 : de l'eau pure ; 0,6 : le miel), l'acidite, et si l'air la touche.
    pub eau: f64,
    pub ph: f64,
    pub air: bool,
}

impl Denree {
    pub fn viande() -> Denree {
        Denree { bacteries: 3.0, moisissures: 0.0, pret: [0.05, 0.05], eau: 0.99, ph: 5.8, air: true }
    }
    pub fn lait_pasteurise() -> Denree {
        Denree { bacteries: 1.0, moisissures: 0.0, pret: [0.05, 0.05], eau: 0.995, ph: 6.7, air: false }
    }
    pub fn pain() -> Denree {
        Denree { bacteries: 0.0, moisissures: 1.0, pret: [0.05, 0.05], eau: 0.96, ph: 5.5, air: true }
    }
    /// Gatee : dix millions de bacteries par gramme, ou la moisissure qui se voit.
    pub fn gatee(&self) -> bool {
        self.bacteries >= 7.0 || self.moisissures >= 5.0
    }
    /// Sechee jusqu'a cette activite de l'eau (au soleil, au four, au sel, au sucre).
    pub fn sechee(mut self, eau: f64) -> Denree {
        self.eau = eau.min(self.eau);
        self
    }
    /// Aigrie jusqu'a ce pH (vinaigre, ou la fermentation lactique de la choucroute et du yaourt).
    pub fn aigrie(mut self, ph: f64) -> Denree {
        self.ph = ph.min(self.ph);
        self
    }
    /// Chauffee assez pour tuer : il ne reste presque rien (cuisson, pasteurisation).
    pub fn chauffee(mut self) -> Denree {
        self.bacteries = (self.bacteries - 6.0).max(0.0);
        self.moisissures = (self.moisissures - 6.0).max(0.0);
        self.pret = [0.05, 0.05];
        self
    }
    /// Elle passe `heures` a `t` degres.
    pub fn vivre(&mut self, t: f64, heures: f64) {
        let mut fait = 0.0;
        while fait < heures - 1e-9 {
            let dt = 1.0f64.min(heures - fait);
            fait += dt;
            for (k, f) in [&BACTERIES, &MOISISSURES].into_iter().enumerate() {
                let mu = f.taux(t, self.eau, self.ph, self.air);
                let q = &mut self.pret[k];
                *q *= (mu * dt).exp();
                let a = *q / (1.0 + *q);
                let n = if k == 0 { &mut self.bacteries } else { &mut self.moisissures };
                // Elles plafonnent au milliard par gramme.
                *n = (*n + mu * a * dt / std::f64::consts::LN_10).min(9.5);
            }
        }
    }
    /// Combien de jours elle se garde a `t` degres (au plus `jusqua`).
    pub fn se_garde(&self, t: f64, jusqua: f64) -> f64 {
        let mut d = *self;
        let mut h = 0.0;
        while !d.gatee() && h < 24.0 * jusqua {
            d.vivre(t, 6.0);
            h += 6.0;
        }
        h / 24.0
    }
}

/// Une cuve qui fermente : du sucre et de l'alcool (g/L).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuve {
    pub sucre: f64,
    pub alcool: f64,
    /// Le gaz qui s'en est alle (g/L).
    pub gaz: f64,
}

/// Le rendement de la levure : grammes d'alcool par gramme de sucre (la stoechiometrie en donne 0,511).
pub const RENDEMENT: f64 = 0.47;
/// La densite de l'alcool : un degre, c'est 7,89 g par litre.
pub const DEGRE: f64 = 7.89;

impl Cuve {
    pub fn degres(&self) -> f64 {
        self.alcool / DEGRE
    }
    /// Elle fermente `heures` a `t` degres : la levure mange le sucre, deux grammes par litre et par heure a vingt degres, deux
    /// fois plus vite a trente, et s'arrete vers quinze degres d'alcool ; elle meurt au-dela de quarante degres de chaleur.
    pub fn fermenter(&mut self, t: f64, heures: f64) {
        if !(4.0..40.0).contains(&t) {
            return;
        }
        let vite = 2.0 * 2.0f64.powf((t.min(32.0) - 20.0) / 10.0);
        let mut fait = 0.0;
        while fait < heures - 1e-9 {
            let dt = 1.0f64.min(heures - fait);
            fait += dt;
            let frein = (1.0 - self.degres() / 15.0).max(0.0);
            let mange = (vite * self.sucre / (self.sucre + 5.0) * frein * dt).min(self.sucre);
            self.sucre -= mange;
            self.alcool += RENDEMENT * mange;
            self.gaz += (1.0 - RENDEMENT - 0.04) * mange;
        }
    }
}
