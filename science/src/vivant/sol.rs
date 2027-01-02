//! Un metre carre de terre, sur la profondeur que des racines explorent : l'eau qu'il retient, ce qu'il offre aux racines, et ce que ses vers et ses
//! microbes font des restes.
//!
//! - **L'eau** : la terre en garde entre le point ou une plante fane et ce qui s'en egoutte (FAO 56, tableau 19) ; le surplus
//!   descend, et emporte le nitrate.
//! - **La matiere organique** pourrit plus vite au chaud et a l'humide (la loi de RothC, station de Rothamsted). Les microbes
//!   gardent un atome d'azote pour onze de carbone : le fumier en rend, la paille en prend.
//! - **Ce qui manque le plus decide** (Liebig) : azote, phosphore ou potassium, chacun se compte a part.
use super::ciel::Jour;

/// Une sorte de terre : l'eau qu'elle tient pleine, egouttee, et quand tout y fane (m3 par m3), et ce que coute de changer son
/// acidite (kg de calcaire par m2 pour un degre de pH).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texture {
    pub mot: &'static str,
    pub nom: &'static str,
    pub pleine: f64,
    pub egouttee: f64,
    pub fane: f64,
    /// Ce qu'elle laisse filer vers le bas (mm par jour) : presque rien dans l'argile, ou l'on fait les rizieres.
    pub file: f64,
    pub tampon: f64,
}
const fn t(mot: &'static str, nom: &'static str, pleine: f64, egouttee: f64, fane: f64, file: f64, tampon: f64) -> Texture {
    Texture { mot, nom, pleine, egouttee, fane, file, tampon }
}
/// **Une ligne ne change jamais de place** : son rang est ecrit dans les mondes.
pub const TEXTURES: [Texture; 6] = [
    t("limon", "Limon", 0.46, 0.30, 0.14, 60.0, 0.5),
    t("sable", "Sable", 0.40, 0.12, 0.045, 1000.0, 0.2),
    t("sableux", "Terre sableuse", 0.43, 0.23, 0.11, 250.0, 0.3),
    t("argile", "Argile", 0.50, 0.36, 0.22, 5.0, 0.8),
    t("tourbe", "Tourbe", 0.80, 0.50, 0.20, 100.0, 1.0),
    t("cailloux", "Cailloux", 0.35, 0.10, 0.04, 5000.0, 0.2),
];

/// La profondeur que l'on suit (m).
pub const FOND: f64 = 1.5;

/// Le carbone pour un azote dans l'humus.
const CN_HUMUS: f64 = 11.0;
/// Ce que les microbes gardent en humus du carbone qu'ils mangent.
const GARDE: f64 = 0.4;
/// Par an, a neuf degres et en terre fraiche : ce qui pourrit des restes frais, et de l'humus.
const K_FRAIS: f64 = 2.5;
const K_HUMUS: f64 = 0.022;
/// Ce que la pluie et les microbes libres apportent d'azote (g/m2 par an).
const DU_CIEL: f64 = 1.5;

/// L'etat d'un metre carre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sol {
    /// Son rang dans `TEXTURES`.
    pub sorte: u8,
    /// L'eau de toute cette profondeur (mm), et ce qui manque aux dix premiers centimetres (mm).
    pub eau: f64,
    pub sec: f64,
    /// Ce que les racines peuvent prendre : azote, phosphore, potassium (g/m2).
    pub offre: [f64; 3],
    /// Le phosphore et le potassium de reserve, que la terre rend peu a peu (g/m2).
    pub reserve: [f64; 2],
    /// Le carbone de l'humus et celui des restes frais (g/m2), et ce que ces restes portent d'azote.
    pub humus: f64,
    pub frais: f64,
    pub frais_n: f64,
    pub ph: f64,
}

/// Un engrais, un fumier, des restes : par kilo tel quel, en grammes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Apport {
    /// Azote, phosphore et potassium que les racines prennent tout de suite.
    pub vite: [f64; 3],
    /// Phosphore et potassium lents.
    pub lent: [f64; 2],
    /// Carbone, et l'azote qui y est lie.
    pub carbone: f64,
    pub azote: f64,
    /// Ce qu'il desacidifie, en grammes de calcaire.
    pub calcaire: f64,
}

/// Un kilo de fumier de ferme, paille comprise : 6 g d'azote, 1 de phosphore, 6 de potasse ; un peu d'azote tout de suite.
pub const FUMIER: Apport = Apport { vite: [1.2, 0.4, 5.0], lent: [0.8, 1.5], carbone: 85.0, azote: 5.0, calcaire: 0.0 };

/// Un kilo de compost mur, tel quel : 7,5 g d'azote, dont un dixieme tout de suite ; 1,7 de phosphore, 5 de potasse ; un peu de calcaire.
pub const COMPOST: Apport = Apport { vite: [0.7, 0.6, 4.0], lent: [1.1, 1.0], carbone: 115.0, azote: 6.8, calcaire: 15.0 };

/// Le facteur de chaleur de RothC : 1 a 9,25 degres, 4,3 a 25.
pub fn chaleur(t: f64) -> f64 {
    if t <= -5.0 { 0.0 } else { 47.91 / (1.0 + (106.06 / (t + 18.27)).exp()) }
}

impl Sol {
    /// Une terre de cette sorte, avec tant de matiere organique dans ses vingt-cinq premiers centimetres (part de sa masse).
    pub fn neuf(sorte: u8, organique: f64) -> Sol {
        let x = TEXTURES[sorte as usize % TEXTURES.len()];
        // (L'humus est du carbone a 58 % ; un metre carre sur vingt-cinq centimetres pese 325 kg.)
        let humus = organique * 325_000.0 * 0.58;
        Sol { sorte, eau: 1000.0 * FOND * (0.6 * x.egouttee + 0.4 * x.fane), sec: 5.0, offre: [3.0, 4.0, 20.0], reserve: [150.0, 700.0], humus, frais: 100.0, frais_n: 4.0, ph: if x.mot == "tourbe" { 4.5 } else { 6.5 } }
    }
    pub fn texture(&self) -> &'static Texture {
        &TEXTURES[self.sorte as usize % TEXTURES.len()]
    }
    /// L'eau que des racines de cette profondeur (m) peuvent prendre, et ce qu'elles pourraient en tenir (mm).
    pub fn reserve_utile(&self, profond: f64) -> (f64, f64) {
        let (x, p) = (self.texture(), profond.clamp(0.05, FOND));
        let tient = x.egouttee - x.fane;
        ((self.eau / FOND - 1000.0 * x.fane).clamp(0.0, 1000.0 * tient) * p, 1000.0 * tient * p)
    }
    /// Sa fraicheur : 0 seche, 1 egouttee.
    pub fn fraiche(&self) -> f64 {
        let (a, b) = self.reserve_utile(FOND);
        a / b
    }
    pub fn apporter(&mut self, a: &Apport, kilos: f64) {
        for k in 0..3 {
            self.offre[k] += a.vite[k] * kilos;
        }
        for k in 0..2 {
            self.reserve[k] += a.lent[k] * kilos;
        }
        self.frais += a.carbone * kilos;
        self.frais_n += a.azote * kilos;
        self.ph = (self.ph + a.calcaire * kilos * 1e-3 / self.texture().tampon).min(8.4);
    }
    /// De l'eau qui arrive (mm) : ce que la terre ne tient pas ruisselle, et est rendu.
    pub fn arroser(&mut self, mm: f64) -> f64 {
        let place = (1000.0 * FOND * self.texture().pleine - self.eau).max(0.0);
        let entre = mm.min(place);
        self.eau += entre;
        self.sec = (self.sec - entre).max(0.0);
        mm - entre
    }
    /// Une journee de la terre : elle s'egoutte, seche, et ses restes pourrissent. `nue` : la part que le soleil touche ;
    /// `et0` : ce que l'air peut boire (mm). Rend l'eau qui s'en est evaporee.
    pub fn vivre(&mut self, j: &Jour, et0: f64, nue: f64) -> f64 {
        let x = self.texture();
        self.arroser(j.pluie);
        // Le surplus descend : en deux jours, le plus gros est parti, et le nitrate avec lui.
        let trop = (self.eau - 1000.0 * FOND * x.egouttee).max(0.0);
        let parti = (0.5 * trop).min(x.file);
        if parti > 0.0 {
            self.offre[0] *= 1.0 - parti / self.eau;
            self.eau -= parti;
        }
        // Le soleil et le vent sechent les dix premiers centimetres (FAO 56, chapitre 7).
        let tout = 100.0 * (x.egouttee - 0.5 * x.fane);
        let vite = 8.0f64.min(0.5 * tout);
        let kr = if self.sec <= vite { 1.0 } else { ((tout - self.sec) / (tout - vite)).clamp(0.0, 1.0) };
        let seche = (1.1 * et0 * nue.clamp(0.0, 1.0) * kr).min((self.eau - 500.0 * FOND * x.fane).max(0.0));
        self.sec = (self.sec + seche).min(tout);
        self.eau -= seche;
        // La pourriture.
        let mouille = (0.2 + 0.8 * (self.fraiche() / 0.55).min(1.0)) * if self.eau > 500.0 * FOND * (x.pleine + x.egouttee) { 0.4 } else { 1.0 };
        // (Une tourbe noyee ou acide se garde des siecles.)
        let vie = chaleur(j.t) * mouille * ((self.ph - 3.0) / 2.5).clamp(0.1, 1.0) / 365.0;
        let du_frais = self.frais * (1.0 - (-K_FRAIS * vie).exp());
        let lie = if self.frais > 0.0 { self.frais_n * du_frais / self.frais } else { 0.0 };
        let mut rend = lie - GARDE * du_frais / CN_HUMUS;
        let mut part = 1.0;
        if rend < 0.0 && -rend > 0.5 * self.offre[0] {
            // Sans azote a prendre, les microbes attendent.
            part = 0.5 * self.offre[0] / -rend;
            rend *= part;
        }
        self.frais -= du_frais * part;
        self.frais_n -= lie * part;
        let du_vieux = self.humus * (1.0 - (-K_HUMUS * vie).exp());
        self.humus += GARDE * du_frais * part - du_vieux;
        self.offre[0] = (self.offre[0] + rend + du_vieux / CN_HUMUS + DU_CIEL / 365.0).max(0.0);
        // Le phosphore se fixe sur la terre, et s'en detache ; le potassium de meme, plus libre.
        for (k, (libre, vitesse)) in [(0.0267, 0.01), (0.0286, 0.01)].into_iter().enumerate() {
            let vers = (libre * self.reserve[k] - self.offre[k + 1]) * vitesse;
            self.offre[k + 1] += vers;
            self.reserve[k] -= vers;
        }
        seche
    }
}
