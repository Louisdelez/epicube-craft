//! Les betes de la ferme : ce qu'elles mangent, comment elles grandissent, ce qu'elles donnent.
//!
//! - **L'entretien** suit la loi de Kleiber : il croit comme la masse a la puissance trois quarts (0,40 a 0,50 MJ d'energie
//!   metabolisable par kilo^0,75 et par jour). L'appetit aussi.
//! - **La croissance** prend ce qui reste, avec un rendement (0,45 chez les ruminants, 0,72 chez le porc), sans depasser la
//!   courbe de Gompertz de l'espece ; ce qui reste encore fait de la graisse. Sans assez de proteines, elle ralentit.
//! - **Les fibres** : le ruminant tire son energie de l'herbe, du foin et meme un peu de la paille ; le porc et la poule n'en
//!   tirent presque rien, mais digerent mieux le grain (la panse en perd une part en methane).
//! - **Le lait** suit la courbe de Wood (au plus fort vers le cinquantieme jour, dix mois de traite) et puise dans les reserves
//!   quand la ration ne suffit pas. **La poule** pond quand les jours durent quatorze heures, ou sous la lampe.
//! - **Le fumier** est ce que la bete ne digere pas, avec sa litiere : il retourne a la terre (`sol::FUMIER`).
//!
//! Approximations : une seule reserve (la graisse), pas d'acides amines, ni d'eau a boire, ni de comportement.

use super::ciel::Jour;

/// Une espece de la ferme.
pub struct Espece {
    pub mot: &'static str,
    pub nom: &'static str,
    /// Masse adulte d'une femelle (kg), ce que pese en plus le male (part), masse a la naissance (kg), et le rythme de sa
    /// courbe de Gompertz (par jour).
    pub adulte: f64,
    pub male: f64,
    pub naissance: f64,
    pub rythme: f64,
    /// Entretien (MJ d'energie metabolisable par kg^0,75 et par jour), appetit (kg de matiere seche par kg^0,75 et par jour).
    pub entretien: f64,
    pub appetit: f64,
    /// Le rendement de l'energie en croit, et l'energie d'un kilo de croit (MJ).
    pub k_croit: f64,
    pub croit: f64,
    /// Ce qu'elle tire des fibres, et du grain, au regard d'un ruminant.
    pub fibres: f64,
    pub grain: f64,
    /// La part de proteines qu'il faut a sa ration pour grandir.
    pub proteine: f64,
    /// Gestation ou couvaison (jours), petits par portee, age de la premiere portee (jours).
    pub gestation: f64,
    pub portee: f64,
    pub puberte: f64,
    /// Lait au plus fort (L/jour) si on la trait, oeufs par jour au mieux, laine (kg/an).
    pub lait: f64,
    pub oeufs: f64,
    pub laine: f64,
    /// La part de la bete qui fait la carcasse.
    pub carcasse: f64,
}

const fn esp(mot: &'static str, nom: &'static str, t: [f64; 4], e: [f64; 7], g: [f64; 3], p: [f64; 4]) -> Espece {
    Espece {
        mot, nom, adulte: t[0], male: t[1], naissance: t[2], rythme: t[3], entretien: e[0], appetit: e[1], k_croit: e[2], croit: e[3],
        fibres: e[4], grain: e[5], proteine: e[6], gestation: g[0], portee: g[1], puberte: g[2], lait: p[0], oeufs: p[1], laine: p[2],
        carcasse: p[3],
    }
}

/// Les especes. Sources : INRA (alimentation des ruminants, du porc et des volailles), NRC, courbes de croissance publiees.
pub const ESPECES: [Espece; 8] = [
    esp("vache", "Vache", [650.0, 0.40, 40.0, 0.005], [0.50, 0.105, 0.45, 24.0, 1.0, 1.0, 0.12], [283.0, 1.0, 450.0], [32.0, 0.0, 0.0, 0.56]),
    esp("mouton", "Mouton", [70.0, 0.35, 4.5, 0.012], [0.43, 0.10, 0.42, 20.0, 1.0, 1.0, 0.13], [147.0, 1.5, 240.0], [1.5, 0.0, 4.0, 0.48]),
    esp("chevre", "Chevre", [60.0, 0.30, 3.5, 0.012], [0.45, 0.11, 0.42, 18.0, 1.0, 1.0, 0.13], [150.0, 1.8, 240.0], [3.5, 0.0, 0.0, 0.45]),
    esp("cochon", "Cochon", [300.0, 0.0, 1.4, 0.011], [0.44, 0.10, 0.72, 15.0, 0.4, 1.15, 0.16], [114.0, 11.0, 220.0], [0.0, 0.0, 0.0, 0.75]),
    esp("cheval", "Cheval", [550.0, 0.05, 50.0, 0.005], [0.42, 0.095, 0.40, 20.0, 0.85, 1.0, 0.10], [340.0, 1.0, 900.0], [0.0, 0.0, 0.0, 0.60]),
    esp("lapin", "Lapin", [4.5, 0.0, 0.06, 0.028], [0.45, 0.13, 0.55, 10.0, 0.7, 1.0, 0.16], [31.0, 8.0, 150.0], [0.0, 0.0, 0.0, 0.57]),
    esp("poule", "Poule pondeuse", [2.0, 0.25, 0.04, 0.03], [0.46, 0.08, 0.65, 9.5, 0.25, 1.08, 0.17], [21.0, 10.0, 140.0], [0.0, 0.9, 0.0, 0.70]),
    esp("poulet", "Poulet de chair", [6.0, 0.25, 0.042, 0.045], [0.45, 0.11, 0.70, 9.5, 0.25, 1.08, 0.20], [21.0, 10.0, 170.0], [0.0, 0.5, 0.0, 0.72]),
];

/// Le numero d'une espece.
pub fn espece(mot: &str) -> Option<u8> {
    ESPECES.iter().position(|e| e.mot == mot).map(|k| k as u8)
}

/// Ce qu'on lui donne a manger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fourrage {
    /// La part de matiere seche du fourrage tel quel.
    pub ms: f64,
    /// Son energie metabolisable pour un ruminant (MJ par kg de matiere seche).
    pub em: f64,
    /// La part de cette energie qui vient des fibres.
    pub fibre: f64,
    /// La part de proteines de la matiere seche.
    pub proteine: f64,
}

impl Fourrage {
    /// Ce qu'une espece en tire (MJ par kg de matiere seche).
    pub fn em_pour(&self, e: &Espece) -> f64 {
        self.em * ((1.0 - self.fibre) * e.grain + self.fibre * e.fibres)
    }
    /// Un melange, en parts de matiere seche.
    pub fn melange(parts: &[(Fourrage, f64)]) -> Fourrage {
        let n: f64 = parts.iter().map(|x| x.1).sum::<f64>().max(1e-12);
        let mut f = Fourrage { ms: 0.0, em: 0.0, fibre: 0.0, proteine: 0.0 };
        let mut tel_quel = 0.0;
        for (x, p) in parts {
            let p = p / n;
            tel_quel += p / x.ms.max(0.01);
            f.em += p * x.em;
            f.fibre += p * x.em * x.fibre;
            f.proteine += p * x.proteine;
        }
        f.fibre /= f.em.max(1e-12);
        f.ms = 1.0 / tel_quel.max(1e-12);
        f
    }
}

pub const HERBE: Fourrage = Fourrage { ms: 0.20, em: 10.5, fibre: 0.6, proteine: 0.18 };
pub const FOIN: Fourrage = Fourrage { ms: 0.85, em: 9.5, fibre: 0.75, proteine: 0.11 };
pub const PAILLE: Fourrage = Fourrage { ms: 0.88, em: 6.5, fibre: 0.9, proteine: 0.035 };
pub const ENSILAGE: Fourrage = Fourrage { ms: 0.33, em: 11.0, fibre: 0.5, proteine: 0.08 };
pub const GRAIN_BLE: Fourrage = Fourrage { ms: 0.87, em: 13.6, fibre: 0.05, proteine: 0.13 };
pub const GRAIN_ORGE: Fourrage = Fourrage { ms: 0.87, em: 13.2, fibre: 0.10, proteine: 0.12 };
pub const GRAIN_MAIS: Fourrage = Fourrage { ms: 0.87, em: 14.0, fibre: 0.04, proteine: 0.09 };
pub const TOURTEAU_SOJA: Fourrage = Fourrage { ms: 0.88, em: 13.3, fibre: 0.10, proteine: 0.50 };
pub const HUILE: Fourrage = Fourrage { ms: 0.99, em: 35.0, fibre: 0.0, proteine: 0.0 };
pub const RACINE: Fourrage = Fourrage { ms: 0.17, em: 12.0, fibre: 0.12, proteine: 0.08 };
pub const CHOU: Fourrage = Fourrage { ms: 0.12, em: 11.5, fibre: 0.30, proteine: 0.20 };
pub const TOURNESOL: Fourrage = Fourrage { ms: 0.93, em: 18.0, fibre: 0.12, proteine: 0.18 };
/// Le lait de la mere : treize pour cent de matiere seche, grasse et riche.
pub const LAIT: Fourrage = Fourrage { ms: 0.13, em: 20.0, fibre: 0.0, proteine: 0.26 };

/// Ce qu'un pre de plaine donne a brouter en un jour (g de matiere seche par m2) : 1,1 g par megajoule de lumiere utile, arrete
/// sous cinq degres et au-dela de trente-cinq, et freine par le sec (`eau` : ce qu'il a bu, au regard de ce qu'il voulait).
pub fn herbe(j: &Jour, eau: f64) -> f64 {
    let chaleur = if j.t < 17.0 { (j.t - 5.0) / 12.0 } else { 1.0 - (j.t - 25.0).max(0.0) / 10.0 };
    1.1 * 0.85 * j.par() * chaleur.clamp(0.0, 1.0) * eau.clamp(0.0, 1.0)
}

/// Ce qu'une bete a donne pendant un temps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Produit {
    /// Ce qu'elle a mange (kg de matiere seche).
    pub mange: f64,
    pub lait: f64,
    pub oeufs: f64,
    pub laine: f64,
    /// Fumier frais, litiere comprise (kg).
    pub fumier: f64,
    /// Sa gestation est a terme : qu'elle mette bas.
    pub a_terme: bool,
}

/// Une bete.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bete {
    pub espece: u8,
    pub femelle: bool,
    /// Age (jours), masse vive (kg), reserve de graisse comprise (kg).
    pub age: f64,
    pub masse: f64,
    pub reserve: f64,
    /// Le plus qu'elle ait pese : si elle en perd quatre dixiemes, elle meurt de faim.
    pub plus_lourde: f64,
    /// Depuis combien de jours elle est pleine, et depuis combien elle donne son lait.
    pub pleine: Option<f64>,
    pub traite: Option<f64>,
    pub morte: bool,
}

impl Bete {
    /// Un petit qui nait.
    pub fn nee(espece: u8, femelle: bool) -> Bete {
        let m = ESPECES[espece as usize].naissance;
        Bete { espece, femelle, age: 0.0, masse: m, reserve: 0.03 * m, plus_lourde: m, pleine: None, traite: None, morte: false }
    }
    /// Une bete de cet age, qui a grandi comme il faut.
    pub fn agee(espece: u8, femelle: bool, jours: f64) -> Bete {
        let e = &ESPECES[espece as usize];
        let a = e.adulte * if femelle { 1.0 } else { 1.0 + e.male };
        let m = a * ((e.naissance / a).ln() * (-e.rythme * jours).exp()).exp();
        Bete { espece, femelle, age: jours, masse: m, reserve: 0.10 * m, plus_lourde: m, pleine: None, traite: None, morte: false }
    }
    pub fn espece(&self) -> &'static Espece {
        &ESPECES[self.espece as usize]
    }
    /// Ce qu'elle donnerait a l'abattoir (kg de carcasse).
    pub fn carcasse(&self) -> f64 {
        self.masse * self.espece().carcasse
    }
    /// Ce qu'il lui faut par jour pour seulement vivre (MJ).
    pub fn entretien(&self) -> f64 {
        self.espece().entretien * self.masse.powf(0.75)
    }
    /// La saillie : si elle est en age, elle devient pleine.
    pub fn saillir(&mut self) -> bool {
        let e = self.espece();
        let ok = self.femelle && !self.morte && self.pleine.is_none() && self.age >= e.puberte;
        if ok {
            self.pleine = Some(0.0);
        }
        ok
    }
    /// Elle met bas (ou ses oeufs eclosent) : combien de petits ; son lait vient.
    pub fn mettre_bas(&mut self, hasard: f64) -> u32 {
        let e = self.espece();
        self.pleine = None;
        if e.oeufs == 0.0 {
            self.traite = Some(0.0);
        }
        (e.portee + hasard.clamp(0.0, 0.999)).floor().max(1.0) as u32
    }

    /// Elle vit `jours`, nourrie de `ration`, avec au plus `offert` kg de matiere seche par jour, sous des jours de `jour_h`
    /// heures (lampe comprise).
    pub fn vivre(&mut self, ration: &Fourrage, offert: f64, jour_h: f64, jours: f64) -> Produit {
        let e = self.espece();
        let adulte = e.adulte * if self.femelle { 1.0 } else { 1.0 + e.male };
        let em = ration.em_pour(e);
        let mut p = Produit::default();
        let mut reste = jours;
        while reste > 1e-9 && !self.morte {
            let dt = reste.min(1.0);
            reste -= dt;
            let m75 = self.masse.powf(0.75);
            // L'appetit : un fourrage pauvre remplit la panse (ou le gros intestin du cheval et du lapin) avant de nourrir ; la
            // fibre encombre le porc et la poule ;
            // la mere qui allaite mange un tiers de plus.
            let encombre = if e.fibres >= 0.6 { ((em - 5.0) / 6.0).clamp(0.45, 1.0) } else { (1.0 - 0.6 * ration.fibre).max(0.3) };
            let allaite = self.traite.map_or(1.0, |t| if t < 305.0 { 1.0 + 0.4 * (t / 60.0).min(1.0) } else { 1.0 });
            let mange = (e.appetit * m75 * encombre * allaite).min(offert.max(0.0)) * dt;
            p.mange += mange;
            let digere = (em / (0.81 * 18.4)).clamp(0.2, 0.92);
            p.fumier += mange * (1.0 - digere) / 0.22;
            // Ce qui reste, une fois la vie payee, et le petit qu'elle porte (un tiers de plus au terme).
            let mut surplus = mange * em - e.entretien * m75 * dt;
            if let Some(t) = self.pleine.as_mut() {
                *t += dt;
                surplus -= e.entretien * m75 * 0.35 * (*t / e.gestation).min(1.0).powi(3) * dt;
                p.a_terme |= *t >= e.gestation;
            }
            // La reserve qu'elle peut donner en un jour (31 MJ par kilo de graisse).
            let puise = (0.0015 * self.masse * dt).min(self.reserve);
            // Le lait : 5,3 MJ le litre ; ce que la ration ne donne pas, elle le prend sur sa graisse.
            if let Some(t) = self.traite.as_mut() {
                *t += dt;
                if e.lait > 0.0 && *t < 305.0 {
                    let voulu = e.lait * (*t / 50.0).max(0.02).powf(0.2) * (-0.004 * (*t - 50.0)).exp() * dt;
                    let peut = ((surplus.max(0.0) + 31.0 * puise) / 5.3).min(voulu);
                    p.lait += peut;
                    surplus -= 5.3 * peut;
                } else if *t >= 305.0 {
                    self.traite = None;
                }
            }
            // Les oeufs : 0,62 MJ chacun ; la poule pond si les jours sont longs.
            if e.oeufs > 0.0 && self.femelle && self.age >= e.puberte && self.pleine.is_none() {
                let veut = e.oeufs * ((jour_h - 10.0) / 4.0).clamp(0.03, 1.0) * dt;
                let peut = ((surplus.max(0.0) + 31.0 * puise) / 0.62).min(veut);
                p.oeufs += peut;
                surplus -= 0.62 * peut;
            }
            p.laine += e.laine / 365.0 * dt * if surplus > 0.0 { 1.0 } else { 0.6 };
            if surplus >= 0.0 {
                // Elle grandit, selon sa courbe ; ce qui reste fait sa graisse, jusqu'au quart de son poids.
                let courbe = (e.rythme * self.masse * (adulte / self.masse).max(1.0).ln()).max(0.0) * dt;
                let prot = (ration.proteine / e.proteine).min(1.0);
                let gain = (surplus * e.k_croit / e.croit).min(courbe * prot);
                surplus -= gain * e.croit / e.k_croit;
                let gras = (surplus / 52.0).min((0.25 * self.masse - self.reserve).max(0.0));
                self.masse += gain + gras;
                self.reserve += gras;
            } else {
                // Elle vit sur sa graisse, puis sur sa chair.
                let gras = (-surplus / 31.0).min(self.reserve);
                self.reserve -= gras;
                self.masse -= gras + (-surplus - 31.0 * gras) / 10.0;
            }
            self.plus_lourde = self.plus_lourde.max(self.masse);
            self.morte = self.masse < 0.6 * self.plus_lourde;
            self.age += dt;
        }
        p
    }
}
