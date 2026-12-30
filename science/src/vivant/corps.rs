//! Un corps d'homme : ce qu'il brule, ce qu'il boit, ce qu'il lui manque, et ce que le chaud et le froid lui font.
//!
//! - **L'energie** : ce qu'il depense au repos suit Mifflin et St Jeor ; le travail s'y ajoute, en equivalents metaboliques.
//!   Ce qui manque se prend a la graisse, puis au muscle ; ce qui est en trop s'y range.
//! - **L'eau** : il en perd par la peau, le souffle et les reins ; a quatre pour cent de son poids, il delire ; a dix, il meurt.
//! - **Les vitamines** : chacune a sa reserve et son mal (`aliment`).
//! - **La chaleur** : ce qu'il produit, ce que l'air et ses habits lui prennent. Sous 35 degres au coeur, il s'engourdit ; sous
//!   28, le coeur s'arrete. Au-dela de 40, le coup de chaleur.
//! - **Le soleil** : sa peau nue y fait sa vitamine D, de quoi tenir un hiver.
//! - **Le sang** : il en a cinq litres. Un litre perdu : l'eau du sang revient en deux jours, ses globules en un mois, s'il a du
//!   fer ; deux litres, c'est la mort.
//! - **Le frisson** : il rechauffe, mais use le sucre des muscles ; au bout de quelques heures, il faiblit.
use super::aliment::{Aliment, KCAL, VITAMINES};

/// L'eau d'un corps (part de sa masse), et son sang (L/kg).
pub const EAU: f64 = 0.60;
pub const SANG: f64 = 0.077;
/// Ce qu'un kilo de graisse ou de muscle vaut d'energie (kJ).
pub const KJ_GRAISSE: f64 = 32_700.0;
pub const KJ_MUSCLE: f64 = 4_800.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Corps {
    /// Sa taille (m), son age (annees), et son sexe (vrai : un homme).
    pub taille: f64,
    pub age: f64,
    pub homme: bool,
    /// Ce qu'il pese sans sa graisse ni l'eau en trop (kg), et sa graisse (kg).
    pub maigre: f64,
    pub graisse: f64,
    /// Son eau (kg), son sang (L) et ses globules rouges (1 : ce qu'il doit en avoir).
    pub eau: f64,
    pub sang: f64,
    pub globules: f64,
    /// Ce qu'il a deja grelotte (kJ) : le sucre de ses muscles s'y use.
    pub frissons: f64,
    /// Ce que son ventre tient (kg), et l'energie qui s'en digere (kJ).
    pub ventre: f64,
    pub digere: f64,
    /// Ce qu'il a en reserve de chaque vitamine (mg).
    pub vitamines: [f64; 8],
    /// Le poison qu'il a pris (1 : une dose mortelle), et l'alcool de son sang (g/L).
    pub poison: f64,
    pub alcool: f64,
    /// La temperature de son coeur et de sa peau (degres).
    pub coeur: f64,
    pub peau: f64,
    /// Ses plaies qui saignent (L/h), et ce qu'il a de fievre (degres).
    pub saigne: f64,
    pub fievre: f64,
    /// Sa fatigue (heures de veille) et ce qu'il a dormi d'affilee (h).
    pub veille: f64,
    pub dormi: f64,
}

/// Ce qui tue, ou peut tuer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mal {
    Faim,
    Soif,
    Froid,
    Chaleur,
    Sang,
    Poison,
    Alcool,
    Manque(usize),
}

/// Ce qu'il fait, en equivalents metaboliques (1 : assis ; 8 : courir).
pub const REPOS: f64 = 1.0;
pub const MARCHE: f64 = 3.5;
pub const COURSE: f64 = 9.0;
pub const TRAVAIL: f64 = 5.5;
pub const SOMMEIL: f64 = 0.95;

/// Ce qu'il y a autour de lui pendant une heure.
#[derive(Clone, Copy, Debug)]
pub struct Autour {
    /// L'air (degres), son humidite (0 a 1) et son vent (m/s).
    pub t: f64,
    pub humide: f64,
    pub vent: f64,
    /// Ce que ses habits le protegent (clo : 1 = un costume, 4 = un habit polaire), et le soleil qu'il prend (W/m2).
    pub habits: f64,
    pub soleil: f64,
    /// Il est dans l'eau : elle prend la chaleur cent fois plus vite que l'air, et rien ne s'evapore.
    pub eau: bool,
    /// Ce qu'il fait, en equivalents metaboliques.
    pub effort: f64,
}

impl Corps {
    /// Un adulte ordinaire : 1,75 m, 30 ans.
    pub fn adulte(homme: bool) -> Corps {
        let (taille, graisse) = if homme { (1.75, 11.9) } else { (1.62, 16.1) };
        let maigre = if homme { 58.1 } else { 43.9 };
        Corps {
            taille, age: 30.0, homme, maigre, graisse, eau: EAU * (maigre + graisse), sang: SANG * (maigre + graisse), globules: 1.0, frissons: 0.0, ventre: 0.0, digere: 0.0,
            vitamines: std::array::from_fn(|k| VITAMINES[k].par_jour * VITAMINES[k].reserve), poison: 0.0, alcool: 0.0, coeur: 37.0, peau: 33.0, saigne: 0.0, fievre: 0.0, veille: 0.0, dormi: 8.0,
        }
    }
    /// Ce qu'il pese (kg).
    pub fn masse(&self) -> f64 {
        self.maigre + self.graisse + (self.eau - EAU * (self.maigre + self.graisse)).max(-0.3 * self.maigre)
    }
    /// La surface de sa peau (m2), de Du Bois.
    pub fn peau_m2(&self) -> f64 {
        0.007184 * self.masse().powf(0.425) * (100.0 * self.taille).powf(0.725)
    }
    /// Ce qu'il brule au repos (W), de Mifflin et St Jeor.
    pub fn repos_w(&self) -> f64 {
        let kcal = 10.0 * self.masse() + 625.0 * self.taille - 5.0 * self.age + if self.homme { 5.0 } else { -161.0 };
        // La fievre coute treize pour cent par degre.
        kcal.max(600.0) * KCAL * 1e3 / 86_400.0 * (1.0 + 0.13 * self.fievre)
    }
    /// Son eau, au regard de ce qu'il devrait en avoir : -0,10, il delire ; -0,17, il meurt (soit un dixieme de son poids).
    pub fn soif(&self) -> f64 {
        self.eau / (EAU * (self.maigre + self.graisse)) - 1.0
    }
    /// Ce qu'il lui reste de graisse, en part de son poids.
    pub fn gras(&self) -> f64 {
        self.graisse / self.masse()
    }
    /// Ce qui le tue a l'instant, s'il y a.
    pub fn mort(&self) -> Option<Mal> {
        if self.coeur < 28.0 {
            Some(Mal::Froid)
        } else if self.coeur > 42.5 {
            Some(Mal::Chaleur)
        } else if self.sang < 0.55 * SANG * (self.maigre + self.graisse) {
            Some(Mal::Sang)
        } else if self.soif() < -0.17 {
            Some(Mal::Soif)
        } else if self.poison >= 1.0 {
            Some(Mal::Poison)
        } else if self.alcool > 4.5 {
            Some(Mal::Alcool)
        } else if self.gras() < 0.02 && self.maigre < 0.65 * (if self.homme { 58.1 } else { 43.9 }) {
            Some(Mal::Faim)
        } else {
            None
        }
    }
    /// Ce dont il manque, et depuis combien de temps (part de sa reserve deja mangee, 1 : le mal est la).
    pub fn manques(&self) -> Vec<(usize, f64)> {
        (0..8)
            .filter_map(|k| {
                let plein = VITAMINES[k].par_jour * VITAMINES[k].reserve;
                let x = 1.0 - self.vitamines[k] / plein;
                // (Le mal est la quand la reserve est vide, a deux pour cent pres.)
                (x > 0.55).then_some((k, ((x - 0.55) / 0.43).min(1.0)))
            })
            .collect()
    }
    /// Ce qui lui pese le plus, s'il y a.
    pub fn plainte(&self) -> Option<Mal> {
        if let Some(m) = self.mort() {
            return Some(m);
        }
        let l = [
            (Mal::Soif, (-self.soif() / 0.10).max(0.0)),
            (Mal::Faim, ((0.15 - self.gras()) / 0.13).max(0.0)),
            (Mal::Froid, ((36.5 - self.coeur) / 1.5).max(0.0)),
            (Mal::Chaleur, ((self.coeur - 38.0) / 1.5).max(0.0)),
            (Mal::Sang, (((0.95 - self.sang / (SANG * (self.maigre + self.graisse))) / 0.35).max((0.95 - self.globules) / 0.45)).max(0.0)),
            (Mal::Poison, self.poison / 0.5),
            (Mal::Alcool, self.alcool / 2.0),
        ];
        let mut pire = l.into_iter().chain(self.manques().into_iter().map(|(k, x)| (Mal::Manque(k), x))).max_by(|a, b| a.1.total_cmp(&b.1))?;
        if pire.1 < 0.35 {
            pire.1 = 0.0;
        }
        (pire.1 > 0.0).then_some(pire.0)
    }
    /// Il mange (kg).
    pub fn manger(&mut self, a: &Aliment, kilos: f64) {
        let kilos = kilos.max(0.0);
        self.ventre += kilos;
        self.digere += 10.0 * kilos * a.energie();
        self.eau += 1e-2 * kilos * a.eau;
        self.poison += 10.0 * kilos * a.poison;
        self.alcool += 10.0 * kilos * a.alcool * 1e-3 / (EAU * self.masse() * 1.1).max(1.0) * 1e3;
        // Les proteines : il n'en garde que ce qu'il peut, le reste brule.
        self.maigre += (10.0 * kilos * a.proteine * 1e-3 * a.digeste * 0.25).min(0.02);
        for k in 0..8 {
            let plein = VITAMINES[k].par_jour * VITAMINES[k].reserve;
            self.vitamines[k] = (self.vitamines[k] + 10.0 * kilos * a.vitamines[k]).min(plein);
        }
    }
    /// Il boit (L).
    pub fn boire(&mut self, litres: f64) {
        self.eau += litres.max(0.0);
    }

    /// Une heure de sa vie. Rend ce qui lui pese le plus.
    pub fn vivre(&mut self, au: &Autour, heures: f64) -> Option<Mal> {
        if self.mort().is_some() {
            return self.mort();
        }
        let m = self.masse();
        let dort = au.effort < SOMMEIL + 1e-9;
        // Ce qu'il brule, et ce qu'il digere : un estomac ne rend pas plus de trois cents kilocalories par heure.
        let brule = self.repos_w() * au.effort.max(0.9);
        let vient = self.digere.min(1300.0 * heures);
        self.digere -= vient;
        self.ventre = (self.ventre - 0.4 * heures).max(0.0);

        // La chaleur, en watts (le modele a deux noeuds de Gagge, simplifie). Un corps se refroidit en moins d'une heure :
        // on avance par petits pas, sinon le calcul s'emballe.
        let s_peau = self.peau_m2();
        let pa = 0.6108 * (17.27 * au.t / (au.t + 237.3)).exp() * au.humide.clamp(0.0, 1.0);
        // L'air qui touche la peau : convection et rayonnement ; l'eau prend la chaleur cent fois plus vite.
        let (hc, hr) = if au.eau { (100.0 * (1.0 + au.vent.max(0.0)).sqrt(), 0.0) } else { ((8.3 * au.vent.max(0.0).powf(0.6)).max(3.1), 4.7) };
        let dehors = 0.155 * au.habits.max(0.0) * if au.eau { 0.05 } else { 1.0 } + 1.0 / (hc + hr);
        let repos = self.repos_w();
        let (mut grelot_kj, mut perd_eau) = (0.0, 0.0);
        let pas = 0.1f64.min(heures);
        let mut fait = 0.0;
        while fait < heures - 1e-9 {
            let dt = pas.min(heures - fait);
            fait += dt;
            // Le sang porte la chaleur du coeur a la peau : il se ferme au froid, s'ouvre au chaud. Grelotter ouvre les
            // muscles : c'est pourquoi, dans l'eau, cela refroidit plus que cela ne rechauffe.
            // Le sucre des muscles tient trois heures de frisson franc ; ensuite il ne frissonne plus qu'au tiers.
            let tenu = (1.0 - self.frissons / 2500.0).clamp(0.3, 1.0);
            let grelot = repos * 4.0 * tenu * ((36.6 - self.coeur) / 1.2).clamp(0.0, 1.0) * if dort { 0.6 } else { 1.0 };
            let k = 5.3 + 44.7 * ((self.coeur - 36.7) / 0.8).clamp(0.0, 1.0) + 8.0 * grelot / (4.0 * repos);
            let w = brule + grelot;
            self.peau = (k * self.coeur + au.t / dehors) / (k + 1.0 / dehors);
            let sensible = s_peau * (self.peau - au.t) / dehors;
            // Ce qui s'evapore de soi-meme : la peau et le souffle (ISO 7730).
            let diffuse = if au.eau { 0.0 } else { s_peau * 3.05 * (5.73 - 0.007 * w / s_peau - pa).max(0.0) };
            let souffle = 0.0014 * w * (34.0 - au.t) + 0.0173 * w * (5.87 - pa).max(0.0);
            // La sueur, quand il a chaud (Gagge) ; l'air humide l'empeche de s'evaporer, deux litres a l'heure au plus.
            let voulu = 170.0 * s_peau * (self.coeur - 36.8).max(0.0) * ((self.peau - 33.7).max(0.0) / 10.7).exp();
            let sueur = if au.eau { 0.0 } else { voulu.min(1350.0 * (1.0 - 0.9 * au.humide.clamp(0.0, 1.0)).max(0.05)).max(0.0) };
            let soleil = if au.eau { 0.0 } else { au.soleil.max(0.0) * 0.30 * s_peau * (1.0 - 0.6 * au.habits.clamp(0.0, 1.0).min(1.0)) };
            // Sa chair tient 3,5 kJ par kilo et par degre.
            self.coeur += (w + soleil - sensible - diffuse - souffle - sueur) * dt * 3600.0 * 1e-3 / (3.5 * m);
            if self.fievre > 0.0 {
                // La fievre deplace son point d'equilibre : il grelotte jusqu'a l'atteindre.
                self.coeur += (37.0 + self.fievre - self.coeur).max(0.0) * 0.35 * dt;
            }
            grelot_kj += grelot * dt * 3600.0 * 1e-3;
            self.frissons += grelot * dt * 3600.0 * 1e-3;
            if self.coeur > 36.4 {
                // Au chaud, et nourri, le muscle refait son sucre en une demi-journee.
                self.frissons = (self.frissons - 200.0 * dt).max(0.0);
            }
            perd_eau += (diffuse + souffle + sueur) * dt * 3600.0 / 2.43e6;
            if self.coeur < 25.0 || self.coeur > 44.0 {
                break;
            }
        }

        // Ce que tout cela lui coute en chair.
        let manque = brule * heures * 3600.0 * 1e-3 + grelot_kj - vient;
        if manque > 0.0 {
            // Il vit sur lui : d'abord sa graisse ; le corps prend toujours un peu de muscle.
            let part = if self.gras() > 0.05 { 0.92 } else { 0.45 };
            self.graisse = (self.graisse - part * manque / KJ_GRAISSE).max(0.0);
            self.maigre -= (1.0 - part) * manque / KJ_MUSCLE;
        } else {
            self.graisse -= manque / KJ_GRAISSE * 0.75;
        }
        // L'eau : la sueur, le souffle, et les reins.
        // Les reins gardent l'eau quand elle manque : un demi-litre par jour au lieu d'un litre et demi.
        let reins = (0.021 + 0.042 * (1.0 + self.soif() / 0.03).clamp(0.0, 1.0) + 4.0 * self.soif().max(0.0)) * heures;
        self.eau -= perd_eau + reins;
        // Le sang : il saigne, et se refait.
        let perdu = self.saigne * heures;
        self.globules = (self.globules * (1.0 - perdu / self.sang.max(0.1))).max(0.0);
        self.sang = (self.sang - perdu).max(0.0);
        self.eau -= perdu;
        self.saigne = (self.saigne - 0.35 * heures).max(0.0);
        let plein = SANG * (self.maigre + self.graisse);
        if self.sang < plein && self.soif() > -0.03 {
            // L'eau du sang revient en un jour ou deux.
            self.sang = (self.sang + (0.004 + 0.12 * (plein - self.sang) / plein) * heures).min(plein);
        }
        if self.globules < 1.0 && self.vitamines[6] > 0.0 {
            // La moelle refait les globules : un demi pour cent par jour, jusqu'a trois fois plus quand il en manque ;
            // chaque globule porte son fer (2,5 g pour tout le sang).
            let fait = ((0.005 + 0.02 * (1.0 - self.globules)) * heures / 24.0).min(1.0 - self.globules).min(self.vitamines[6] / 2500.0);
            self.globules += fait;
            self.vitamines[6] -= 2500.0 * fait;
        }
        // Le soleil haut sur la peau nue fait la vitamine D : un quart d'heure d'ete, bras et visage nus, en fait vingt
        // microgrammes, de quoi tenir un jour ou deux. Le soleil bas d'hiver n'a pas assez d'ultraviolets.
        if !au.eau && au.soleil > 400.0 {
            let nue = (1.0 - au.habits.clamp(0.0, 1.0).min(0.9)).max(0.0);
            let plein = VITAMINES[5].par_jour * VITAMINES[5].reserve;
            self.vitamines[5] = (self.vitamines[5] + 0.25 * nue * (au.soleil / 800.0).min(1.5) * heures).min(plein);
        }
        // Les vitamines et le poison s'en vont tout seuls.
        for k in 0..8 {
            self.vitamines[k] = (self.vitamines[k] - VITAMINES[k].par_jour / 24.0 * heures * (0.7 + 0.3 * au.effort / 1.5)).max(0.0);
        }
        self.poison = (self.poison - 0.12 * heures).max(0.0);
        // L'alcool : le foie en brule un septieme de gramme par litre et par heure.
        self.alcool = (self.alcool - 0.15 * heures).max(0.0);
        // La fievre, s'il a une plaie sale ou un mal.
        self.fievre = (self.fievre - 0.08 * heures).max(0.0);
        if dort {
            self.dormi += heures;
            self.veille = (self.veille - 2.0 * heures).max(0.0);
        } else {
            self.veille += heures;
            self.dormi = 0.0;
        }
        self.plainte()
    }
    /// Une plaie : ce qu'elle fait perdre de sang (L/h) et, si elle est sale, la fievre qui vient.
    pub fn blesser(&mut self, litres_par_heure: f64, sale: f64) {
        self.saigne += litres_par_heure.max(0.0);
        self.fievre += 2.0 * sale.clamp(0.0, 1.0);
    }
}
