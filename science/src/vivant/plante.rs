//! Une plante, ou plutot un metre carre de plantes : ce qu'elle fait d'une journee de lumiere, d'eau et de terre.
//!
//! 1. Ses feuilles retiennent une part de la lumiere (Beer et Lambert) ; un gramme de matiere pour tant de lumiere.
//! 2. La chaleur decide de son rythme et de son ardeur : rien sous sa base, rien au-dela de son maximum.
//! 3. Elle boit ce que l'air lui prend. Quand ses racines n'en trouvent plus assez, elle ferme ses feuilles et cesse de pousser.
//! 4. Elle prend a la terre l'azote, le phosphore et le potassium de sa propre chair ; le plus rare la freine (Liebig).
//! 5. Elle fait des feuilles, puis une tige, fleurit, et remplit son grain. Rien n'est tire au sort.
use super::ciel::Jour;
use super::cultures::{Culture, Organe, CULTURES};
use super::sol::{Apport, Sol, FOND};

/// Ce qui freine une plante, ou la tue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Frein {
    Froid,
    Chaleur,
    Ombre,
    Soif,
    Noyade,
    Azote,
    Phosphore,
    Potassium,
    Acidite,
    Abeilles,
}
pub const FREINS: [Frein; 10] = [Frein::Froid, Frein::Chaleur, Frein::Ombre, Frein::Soif, Frein::Noyade, Frein::Azote, Frein::Phosphore, Frein::Potassium, Frein::Acidite, Frein::Abeilles];

/// Pour un d'azote, ce qu'une plante prend de phosphore et de potassium.
pub const NPK: [f64; 3] = [1.0, 0.16, 0.75];

/// L'air d'aujourd'hui (parts de gaz carbonique par million).
pub const CO2: f64 = 425.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Plante {
    /// Son rang dans `CULTURES`.
    pub culture: u8,
    /// Ses jours, et son stade : de -1 (la graine) a 0 (la levee), 1 (la fleur) et 2 (mure).
    pub age: f64,
    pub stade: f64,
    /// Les jours de froid deja recus.
    pub hiver: f64,
    /// La matiere seche (g/m2) : feuilles, tiges, recolte ; ce qui est tombe ; et la profondeur des racines (m).
    pub feuilles: f64,
    pub tiges: f64,
    pub recolte: f64,
    pub tombe: f64,
    pub racines: f64,
    /// L'azote, le phosphore et le potassium qu'elle porte (g/m2) ; et ce que l'air lui a donne d'azote.
    pub porte: [f64; 3],
    pub fixe: f64,
    /// L'eau bue (mm).
    pub bu: f64,
    /// Ce que chaque frein lui a ote de matiere (g/m2).
    pub freine: [f64; 10],
    pub morte: Option<Frein>,
}

/// La reponse d'une plante a la chaleur, de 0 a 1 (Wang et Engel).
pub fn ardeur(t: f64, [base, mieux, max]: [f64; 3]) -> f64 {
    if t <= base || t >= max {
        return 0.0;
    }
    let a = std::f64::consts::LN_2 / ((max - base) / (mieux - base)).ln();
    let (x, y) = ((t - base).powf(a), (mieux - base).powf(a));
    (x * (2.0 * y - x) / (y * y)).clamp(0.0, 1.0)
}
/// Les degres-jours d'une journee : elle n'avance pas plus vite au-dela de son mieux, et ralentit ensuite.
fn degres(j: &Jour, [base, mieux, max]: [f64; 3]) -> f64 {
    (0..8).map(|k| {
        let t = j.a((k as f64 + 0.5) / 8.0);
        if t <= mieux { (t - base).max(0.0) } else { (mieux - base) * ((max - t) / (max - mieux)).clamp(0.0, 1.0) }
    }).sum::<f64>() / 8.0
}

/// Ce qui est a part du ciel et de la terre : l'air qu'elle respire, et les abeilles qui passent (0 a 1).
#[derive(Clone, Copy, Debug)]
pub struct Autour {
    pub co2: f64,
    pub abeilles: f64,
    /// L'eau que l'air peut boire (mm par jour).
    pub et0: f64,
}

impl Plante {
    pub fn semee(culture: u8) -> Plante {
        let c = &CULTURES[culture as usize % CULTURES.len()];
        Plante {
            culture, age: 0.0, stade: if c.somme[0] > 0.0 { -1.0 } else { 0.0 }, hiver: 0.0, feuilles: 0.0, tiges: 0.0, recolte: 0.0, tombe: 0.0, racines: 0.1, porte: [0.0; 3], fixe: 0.0, bu: 0.0, freine: [0.0; 10], morte: None,
        }
        .levee_si_vivace(c)
    }
    fn levee_si_vivace(mut self, c: &Culture) -> Plante {
        if self.stade >= 0.0 {
            self.lever(c);
        }
        self
    }
    fn lever(&mut self, c: &Culture) {
        self.feuilles = 0.35 * c.semis;
        self.tiges = 0.15 * c.semis;
        for k in 0..3 {
            self.porte[k] = 0.045 * 0.5 * c.semis * NPK[k];
        }
    }
    pub fn culture(&self) -> &'static Culture {
        &CULTURES[self.culture as usize % CULTURES.len()]
    }
    /// Toute sa matiere seche hors de terre (g/m2) ; un tubercule compte.
    pub fn masse(&self) -> f64 {
        self.feuilles + self.tiges + self.recolte
    }
    /// Les metres carres de feuilles au-dessus d'un metre carre de terre.
    pub fn foliaire(&self) -> f64 {
        self.feuilles * self.culture().feuille
    }
    /// La part du sol que ses feuilles couvrent.
    pub fn couvre(&self) -> f64 {
        1.0 - (-0.7 * self.foliaire()).exp()
    }
    pub fn mure(&self) -> bool {
        self.stade >= 2.0
    }
    /// Ce qui l'a le plus freinee, et la part de matiere perdue.
    pub fn pire(&self) -> Option<(Frein, f64)> {
        let (k, x) = self.freine.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1))?;
        let part = x / (self.freine.iter().sum::<f64>() + self.masse() + self.tombe).max(1.0);
        (part > 0.03).then_some((FREINS[k], part))
    }
    /// Une plante deja a ce stade (de 0 a 2), venue sans rien qui la freine : celle qu'on trouve en place sans l'avoir vue
    /// pousser. Elle vit pour cela de belles journees sur une terre qui ne manque de rien ; la terre ou on la trouve n'en
    /// paie rien.
    pub fn deja(culture: u8, stade: f64) -> Plante {
        let mut p = Plante::semee(culture);
        let c = p.culture();
        let t = 0.5 * (c.t[0] + c.t[1]) + 2.0;
        let j = Jour { t, froid: t - 4.0, chaud: t + 4.0, lumiere: 20.0, duree: 14.0, vent: 2.0, vapeur: 1.2, air: 101.0, pluie: 0.0 };
        p.hiver = c.hiver;
        for _ in 0..600 {
            if p.stade >= stade.min(2.0) || p.morte.is_some() {
                break;
            }
            let mut sol = Sol { sorte: 0, eau: 0.0, sec: 0.0, offre: [40.0, 15.0, 40.0], reserve: [0.0; 2], humus: 0.0, frais: 0.0, frais_n: 0.0, ph: 6.5 };
            sol.eau = 1000.0 * FOND * if c.noyee { sol.texture().pleine } else { sol.texture().egouttee };
            p.vivre(&mut sol, &j, &Autour { co2: CO2, abeilles: 1.0, et0: 4.0 });
        }
        p
    }

    /// Son fruit coupe, la plante reste : ce qu'il pesait (kg), et l'azote parti avec lui.
    pub fn cueillir(&mut self) -> f64 {
        let (c, kilos) = (self.culture(), self.fruit());
        self.porte[0] -= (self.recolte * c.grain_n).min(0.9 * self.porte[0]);
        self.recolte = 0.0;
        kilos
    }

    /// Ce qu'elle a fait, au regard de ce qu'elle aurait fait sans aucun frein (1 : une annee parfaite).
    pub fn reussite(&self) -> f64 {
        let fait = self.masse() + self.tombe;
        (fait / (fait + self.freine.iter().sum::<f64>()).max(1e-9)).clamp(0.0, 1.0)
    }
    /// Son azote, au regard de ce qu'il lui en faudrait (1 : a satiete) ; de meme pour le phosphore et le potassium.
    pub fn satiete(&self) -> [f64; 3] {
        let voulu = self.voulu();
        std::array::from_fn(|k| if voulu > 0.0 { self.porte[k] / (voulu * NPK[k]) } else { 1.0 })
    }
    /// L'azote qu'il lui faudrait pour pousser sans frein (g/m2).
    fn voulu(&self) -> f64 {
        let (c, m) = (self.culture(), self.masse());
        // (W en tonnes par hectare : cent grammes par metre carre.)
        let w = (m / 100.0).max(1.2);
        m * 0.01 * c.azote[0] * w.powf(-c.azote[1])
    }

    /// Une journee, sur cette terre. La terre vit la sienne en meme temps.
    pub fn vivre(&mut self, sol: &mut Sol, j: &Jour, au: &Autour) {
        let c = self.culture();
        let couvre = if self.morte.is_some() { 0.0 } else { self.couvre() };
        sol.vivre(j, au.et0, 1.0 - couvre);
        if self.morte.is_some() {
            return;
        }
        self.age += 1.0;
        let dj = degres(j, c.t);
        if self.stade < 0.0 {
            // La graine attend la chaleur, et de l'eau.
            if sol.sec < 0.9 * 100.0 * (sol.texture().egouttee - 0.5 * sol.texture().fane) || c.noyee {
                self.stade += dj / c.somme[0];
            }
            if self.stade >= 0.0 {
                self.stade = 0.0;
                self.lever(c);
            }
            return;
        }
        if j.froid < c.gel {
            self.morte = Some(Frein::Froid);
            return;
        }
        // Le froid qu'il faut a un ble d'hiver : entre -1 et 10 degres.
        if j.t > -1.0 && j.t < 11.0 {
            self.hiver += ((11.0 - j.t) / 5.0).min(1.0);
        }
        let avant = self.stade;
        let pret = if c.hiver > 0.0 && self.stade < 1.0 { (0.15 + 0.85 * self.hiver / c.hiver).min(1.0) } else { 1.0 };
        self.stade += dj / if self.stade < 1.0 { c.somme[1] } else { c.somme[2] } * pret;
        if c.hiver > 0.0 && self.hiver < c.hiver {
            // Sans hiver, il reste en herbe.
            self.stade = self.stade.min(0.6);
        }
        self.stade = self.stade.min(2.0);
        self.racines = (self.racines + 0.012 * (dj / 12.0).min(1.5)).min(c.racine);

        // La lumiere.
        let lai = self.foliaire();
        let prise = 1.0 - (-c.ombre * lai).exp();
        let co2 = if c.c4 { 1.0 } else { ((au.co2 - 60.0) / (au.co2 + 380.0) / ((CO2 - 60.0) / (CO2 + 380.0))).max(0.0) };
        // (Le grain coute plus cher que la feuille : l'huile, les proteines.)
        let plein = c.rendement * j.par() * prise * co2 * if self.stade > 1.0 { 0.92 } else { 1.0 };
        let jour_t = 0.35 * j.t + 0.65 * (0.5 * (j.t + j.chaud));
        // (Une feuille travaille encore au frais, quand la plante, elle, n'avance plus guere.)
        let f_t = ardeur(jour_t, c.t).powf(0.65);

        // L'eau.
        let demande = c.boit * au.et0 * self.couvre();
        let (dispo, tenue) = sol.reserve_utile(self.racines);
        let aise = (c.aise + 0.04 * (5.0 - demande)).clamp(0.1, 0.8);
        let f_eau = if tenue > 0.0 { (dispo / ((1.0 - aise) * tenue)).clamp(0.0, 1.0) } else { 0.0 };
        let bu = (demande * f_eau).min(dispo);
        sol.eau -= bu;
        self.bu += bu;
        let vide = sol.texture().pleine - sol.eau / (1000.0 * FOND);
        let f_air = if c.noyee { 1.0 } else { (vide / 0.06).clamp(0.15, 1.0) };

        // La terre : elle prend ce qu'elle trouve, jusqu'a un peu plus que son besoin.
        let voulu = self.voulu();
        let explore = 1.0 - (-0.25 * (self.racines / c.racine.max(0.1)).min(1.0) * (0.3 + 0.7 * sol.fraiche())).exp();
        for k in 0..3 {
            let manque = (1.15 * voulu * NPK[k] - self.porte[k]).max(0.0);
            let pris = manque.min(sol.offre[k] * explore);
            sol.offre[k] -= pris;
            self.porte[k] += pris;
        }
        let mut cout = 0.0;
        if c.fixe {
            // Une legumineuse prend le reste a l'air ; ses bacteries se paient en sucre : six grammes par gramme.
            let fixe = (1.05 * voulu - self.porte[0]).clamp(0.0, 0.9 * f_t * f_eau * (lai / 2.0).min(1.0));
            self.porte[0] += fixe;
            self.fixe += fixe;
            cout = 6.0 * fixe * 0.4;
        }
        let s = self.satiete();
        let f = |x: f64| ((x - 0.25) / 0.65).clamp(0.0, 1.0);
        let (f_n, f_p, f_k) = (f(s[0]), f(s[1]), f(s[2]));
        let f_ph = ((sol.ph - c.acide[0]) / (c.acide[1] - c.acide[0])).clamp(0.0, 1.0);

        // Le plus rare decide, et porte la faute.
        let terre = [(Frein::Soif, f_eau), (Frein::Noyade, f_air), (Frein::Azote, f_n), (Frein::Phosphore, f_p), (Frein::Potassium, f_k), (Frein::Acidite, f_ph)];
        let pire = terre.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        self.freine[if jour_t < c.t[1] { Frein::Froid } else { Frein::Chaleur } as usize] += plein * (1.0 - f_t) * if j.par() > 0.5 { 1.0 } else { 0.0 };
        self.freine[pire.0 as usize] += plein * f_t * (1.0 - pire.1);
        // (Un ciel d'ete donne dix megajoules utiles : ce qui manque est de l'ombre, ou l'hiver.)
        self.freine[Frein::Ombre as usize] += c.rendement * (5.0 - j.par()).max(0.0) * prise * f_t;
        let pousse = (plein * f_t * pire.1 - cout).max(0.0);

        self.repartir(c, pousse, avant, f_n.min(f_eau), au.abeilles);
        // Dans l'ombre, elle vit sur elle-meme : un centieme de sa chair par jour a vingt-cinq degres.
        let respire = 0.012 * (self.feuilles + self.tiges) * 2.0f64.powf((j.t - 25.0) / 10.0);
        if pousse < respire {
            let part = ((respire - pousse) / (self.feuilles + self.tiges).max(1e-9)).min(1.0);
            self.freine[Frein::Ombre as usize] += part * (self.feuilles + self.tiges);
            self.feuilles *= 1.0 - part;
            self.tiges *= 1.0 - part;
        }
        // Ce qui respire et vieillit : les vieilles feuilles, celles que les autres cachent, et toutes apres la fleur.
        let lai = self.foliaire();
        let mut chute = 0.03 * ((lai - 5.0) / 5.0).max(0.0) + 0.02 * (1.0 - f_eau) + 0.012 * (1.0 - f_n);
        if self.stade > 1.15 {
            let reste = ((2.02 - self.stade) / (self.stade - avant).max(1e-4)).max(1.0);
            chute += (2.2 / reste * (self.stade - 1.0)).min(0.25);
        }
        if j.froid < c.gel + 4.0 {
            chute += 0.03;
        }
        let perdu = self.feuilles * chute.min(0.5);
        self.feuilles -= perdu;
        self.tombe += perdu;
        // Une feuille qui jaunit rend les deux tiers de son azote ; le reste tombe avec elle.
        let part = if self.masse() > 0.0 { 0.33 * perdu / (self.masse() + perdu) } else { 0.0 };
        for k in 0..3 {
            let va = self.porte[k] * part;
            self.porte[k] -= va;
            match k {
                0 => sol.frais_n += va,
                _ => sol.reserve[k - 1] += va,
            }
        }
        sol.frais += 0.43 * perdu;
        // Seche, noyee ou affamee trop longtemps, elle meurt.
        if self.age > 20.0 && self.stade < 1.6 && (self.feuilles < 0.12 * c.semis.min(3.0) || self.masse() < 0.3 * c.semis) {
            self.morte = Some(self.freine.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(Frein::Ombre, |x| FREINS[x.0]));
        }
    }

    fn repartir(&mut self, c: &Culture, pousse: f64, avant: f64, bien: f64, abeilles: f64) {
        let s = self.stade;
        let vers_feuilles = match c.organe {
            Organe::Reserve => (0.80 - 0.50 * (s - 0.3).max(0.0)).clamp(0.05, 0.80),
            // (D'abord des feuilles ; puis la tige monte, et prend tout a la floraison.)
            _ => (0.72 * (1.0 - (s - 0.30) / 0.65)).clamp(0.0, 0.72),
        };
        let debut = if c.organe == Organe::Reserve { 0.55 } else { 1.0 };
        let vers_recolte = match c.organe {
            Organe::Tout => 0.0,
            _ if s < debut => 0.0,
            Organe::Reserve => (1.6 * (s - debut)).min(0.95),
            Organe::Grain => (8.0 * (s - debut)).min(1.0),
        };
        let noue = 1.0 - c.abeille * (1.0 - abeilles.clamp(0.0, 1.0));
        let fait = pousse * vers_recolte * noue;
        self.freine[Frein::Abeilles as usize] += pousse * vers_recolte - fait;
        let reste = pousse * (1.0 - vers_recolte);
        let f = reste * vers_feuilles * (0.6 + 0.4 * bien);
        self.feuilles += f;
        self.tiges += reste - f;
        // La tige rend au grain un quart de ce qu'elle a mis de cote.
        let rendu = if vers_recolte > 0.0 && s < 2.0 { (self.tiges * 0.30 * (s - avant)).min(self.tiges) * noue } else { 0.0 };
        self.tiges -= rendu;
        self.recolte += fait + rendu;
        // Une plante ne met pas plus que sa part dans son grain.
        let trop = self.recolte - c.indice * (self.masse() + 0.5 * self.tombe);
        if trop > 0.0 && c.organe != Organe::Tout {
            self.recolte -= trop;
            self.tiges += trop;
        }
    }

    /// Ce que l'on cueille d'un metre carre (kg, tel quel, avec son eau).
    pub fn fruit(&self) -> f64 {
        let c = self.culture();
        let sec = if c.organe == Organe::Tout { c.indice * (self.feuilles + self.tiges) } else { self.recolte };
        1e-3 * sec / (1.0 - c.eau)
    }
    /// La recolte : ce que l'on emporte (kg), et ce qui reste au champ, que la terre reprend. `paille` : la part de la paille que
    /// l'on emporte aussi.
    pub fn couper(&self, sol: &mut Sol, paille: f64) -> f64 {
        let c = self.culture();
        let kilos = self.fruit();
        let sec = kilos * 1e3 * (1.0 - c.eau);
        let n_pris = (sec * c.grain_n).min(0.9 * self.porte[0]);
        let laisse = ((self.masse() - sec) * (1.0 - paille)).max(0.0);
        let racines = 0.18 * (self.masse() + self.tombe);
        let n = (self.porte[0] - n_pris).max(0.0) * (1.0 - paille);
        sol.frais += 0.43 * (laisse + racines);
        // (L'azote des racines est compris dans ce qui reste : rien ne nait de rien.)
        sol.frais_n += n;
        for k in 1..3 {
            let au_champ = self.porte[k] * (1.0 - n_pris / self.porte[0].max(1e-9) * if k == 1 { 1.0 } else { 0.35 }) * (1.0 - paille);
            sol.reserve[k - 1] += 0.5 * au_champ;
            sol.offre[k] += 0.5 * au_champ;
        }
        kilos
    }
    /// La meme, laissee sur place, morte ou arrachee : un engrais vert.
    pub fn enfouir(&self, sol: &mut Sol) {
        sol.apporter(&Apport { vite: [0.0; 3], lent: [self.porte[1], self.porte[2]], carbone: 0.43 * self.masse(), azote: self.porte[0], calcaire: 0.0 }, 1.0);
    }
}
