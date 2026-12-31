//! La chimie. Aucune recette : les reactions se deduisent de la table des substances (`substances`). Une reaction est une liste
//! de substances que leurs atomes suffisent a equilibrer ; son sens et son equilibre viennent de l'enthalpie libre, sa chaleur
//! des enthalpies de formation, sa vitesse de la temperature (Arrhenius), de la surface des morceaux et de ce que les gaz y
//! apportent. Un minerai cede donc son metal la ou la nature le veut, et pas ailleurs.
//!
//! Une `Charge` est un tas : des kilos de chaque substance, a une seule temperature, dont une partie fond.
use crate::substances::*;
use crate::unites::ZERO;
use std::sync::OnceLock;

/// La pression des tables (Pa).
const BAR: f64 = 1e5;
/// Moins que cela ne compte pas (mol).
const RIEN: f64 = 1e-9;
/// Un feu qui prend : la temperature de ses braises, tant que le tas est plus froid (K).
pub const BRAISES: f64 = 1150.0;
/// La place que des morceaux jetes en tas laissent entre eux.
pub const VIDES: f64 = 0.45;

/// Ce qui regle la vitesse d'une reaction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Famille {
    /// Des gaz qui brulent, ou s'echangent.
    Flamme,
    /// Le charbon et l'oxygene ; le charbon et le gaz carbonique ou la vapeur.
    Braise,
    Gazeifie,
    /// Un oxyde que des gaz reduisent.
    Reduit,
    /// Un sulfure qu'on grille.
    Grille,
    /// Un metal que l'air ronge.
    Rouille,
    /// Ce que la chaleur seule defait.
    Defait,
    /// Deux corps qui se touchent.
    Contact,
    /// Le carbone qui entre dans le fer, ou qui en sort.
    Carbure,
    /// Un metal qui bout.
    Evapore,
}

pub struct Reaction {
    /// (la substance, combien de moles) : en moins, ce qui disparait.
    pub termes: Vec<(usize, f64)>,
    pub famille: Famille,
    reactifs: u128,
    produits: u128,
    /// Ce qu'elle prend a la chaleur sensible, a volume constant (J) ; en moins, ce qu'elle rend.
    prend: f64,
}

/// Une formule comme on l'ecrit : H₂O.
pub fn formule(k: usize) -> String {
    SUBSTANCES[k].formule.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32('₀' as u32 + d)).unwrap_or(c)).collect()
}

impl Reaction {
    /// L'enthalpie libre (J), en bar et en corps purs.
    pub fn g(&self, t: f64) -> f64 {
        self.termes.iter().map(|(k, n)| n * SUBSTANCES[*k].g(t)).sum()
    }
    pub fn h(&self, t: f64) -> f64 {
        self.termes.iter().map(|(k, n)| n * SUBSTANCES[*k].h(t)).sum()
    }
    /// Son ecriture : 3 CO + Fe₂O₃ → 3 CO₂ + 2 Fe.
    pub fn ecrite(&self) -> String {
        self.ecrite_vers(1.0)
    }
    /// La meme, dans le sens ou elle va : en moins, a rebours.
    pub fn ecrite_vers(&self, sens: f64) -> String {
        let k = (1..=12).map(|k| k as f64).find(|k| self.termes.iter().all(|t| (t.1 * k - (t.1 * k).round()).abs() < 1e-6)).unwrap_or(1.0);
        let cote = |s: f64| self.termes.iter().filter(|t| t.1 * s > 0.0).map(|(i, n)| {
            let (n, f) = ((n * k).abs(), formule(*i));
            if n < 1.01 && n > 0.99 { f } else if (n - n.round()).abs() < 1e-6 { format!("{} {f}", n.round()) } else { format!("{n:.2} {f}") }
        }).collect::<Vec<_>>().join(" + ");
        let sens = sens.signum();
        format!("{} → {}", cote(-sens), cote(sens))
    }
}

/// Les coefficients que les atomes imposent, s'il n'y en a qu'une suite, toute positive ; le premier reactif compte pour un.
fn equilibrer(reactifs: &[usize], produits: &[usize]) -> Option<Vec<(usize, f64)>> {
    let tous: Vec<(usize, f64)> = reactifs.iter().map(|k| (*k, -1.0)).chain(produits.iter().map(|k| (*k, 1.0))).collect();
    let nc = tous.len() - 1;
    let mut lignes: Vec<Vec<f64>> = (0..ELEMENTS.len()).map(|e| {
        let a = |j: usize| fiches()[tous[j].0].atomes.iter().find(|x| x.0 == e).map_or(0.0, |x| x.1) * tous[j].1;
        (1..=nc).map(a).chain([-a(0)]).collect()
    }).collect();
    let mut rang = 0;
    for c in 0..nc {
        let p = (rang..lignes.len()).max_by(|a, b| lignes[*a][c].abs().total_cmp(&lignes[*b][c].abs()))?;
        if lignes[p][c].abs() < 1e-9 {
            return None;
        }
        lignes.swap(rang, p);
        let pivot = lignes[rang].clone();
        for (k, l) in lignes.iter_mut().enumerate().filter(|x| x.0 != rang) {
            let f = l[c] / pivot[c];
            if f != 0.0 {
                l.iter_mut().zip(&pivot).for_each(|(x, y)| *x -= f * y);
            }
            let _ = k;
        }
        rang += 1;
    }
    if lignes[rang..].iter().any(|l| l[nc].abs() > 1e-9) {
        return None;
    }
    let mut l = vec![(tous[0].0, -1.0)];
    for c in 0..nc {
        let x = lignes[c][nc] / lignes[c][c];
        if x < 1e-9 {
            return None;
        }
        l.push((tous[c + 1].0, x * tous[c + 1].1));
    }
    Some(l)
}

/// Les substances que le code nomme.
struct Noms {
    dissous: usize,
    fer: usize,
    bois: usize,
    charbon: usize,
}
fn noms() -> &'static Noms {
    static T: OnceLock<Noms> = OnceLock::new();
    T.get_or_init(|| Noms { dissous: de("carbone_dissous"), fer: de("fer"), bois: de("bois"), charbon: de("carbone") })
}

/// Toutes les reactions que la table permet, par familles.
pub fn reactions() -> &'static [Reaction] {
    static T: OnceLock<Vec<Reaction>> = OnceLock::new();
    T.get_or_init(|| {
        let mut l: Vec<Reaction> = Vec::new();
        let masque = |v: &[(usize, f64)], s: f64| v.iter().filter(|x| x.1 * s > 0.0).fold(0u128, |m, x| m | 1 << x.0);
        let mut pose = |famille: Famille, termes: Vec<(usize, f64)>| {
            let (reactifs, produits) = (masque(&termes, -1.0), masque(&termes, 1.0));
            if !l.iter().any(|r| (r.reactifs, r.produits) == (reactifs, produits) || (r.reactifs, r.produits) == (produits, reactifs)) {
                let prend = termes.iter().map(|(k, n)| n * fiches()[*k].e0).sum();
                l.push(Reaction { termes, famille, reactifs, produits, prend });
            }
        };
        let mut dit = |f: Famille, a: &[usize], b: &[usize]| {
            if let Some(t) = equilibrer(a, b) {
                pose(f, t);
            }
        };
        let k = de;
        let (c, cd, fe) = (k("carbone"), k("carbone_dissous"), k("fer"));
        use Famille::*;
        // Les gaz, le charbon.
        for (a, b) in [(vec![H2, O2], vec![H2O]), (vec![CO, O2], vec![CO2]), (vec![CH4, O2], vec![CO2, H2O]), (vec![CO, H2O], vec![CO2, H2]), (vec![CH4, H2O], vec![CO, H2])] {
            dit(Flamme, &a, &b);
        }
        // A la surface d'une braise, le charbon donne du CO ; c'est dans le gaz, autour, que celui-ci finit de bruler.
        dit(Braise, &[c, O2], &[CO]);
        dit(Braise, &[k("soufre"), O2], &[SO2]);
        dit(Gazeifie, &[c, CO2], &[CO]);
        dit(Gazeifie, &[c, H2O], &[CO, H2]);
        // Les metaux, leurs oxydes et leurs sulfures, d'apres leurs formules.
        let (o, s) = (3, 9);
        debug_assert_eq!((ELEMENTS[o].0, ELEMENTS[s].0), ("O", "S"));
        let deux = |e: usize, autre: usize| {
            let mut v: Vec<(usize, f64)> = (H2O + 1..SUBSTANCES.len()).filter_map(|i| match fiches()[i].atomes[..] {
                [(a, x), (b, y)] if a == e && b == autre => Some((i, y / x)),
                _ => None,
            }).collect();
            v.sort_by(|a, b| a.1.total_cmp(&b.1));
            v.into_iter().map(|x| x.0).collect::<Vec<usize>>()
        };
        struct Metal {
            purs: Vec<usize>,
            oxydes: Vec<usize>,
            sulfures: Vec<usize>,
        }
        let metaux: Vec<Metal> = (0..ELEMENTS.len()).filter(|e| !["H", "C", "N", "O", "F", "S", "Cl", "Na", "Li"].contains(&ELEMENTS[*e].0)).map(|e| Metal {
            purs: (0..SUBSTANCES.len()).filter(|i| matches!(fiches()[*i].atomes[..], [(a, _)] if a == e)).collect(),
            oxydes: deux(e, o), sulfures: deux(e, s),
        }).collect();
        for m in &metaux {
            let echelle: Vec<usize> = m.purs.iter().chain(&m.oxydes).copied().collect();
            for (n, haut) in m.oxydes.iter().enumerate() {
                for bas in &echelle[..m.purs.len() + n] {
                    dit(Reduit, &[*haut, CO], &[*bas, CO2]);
                    dit(Reduit, &[*haut, H2], &[*bas, H2O]);
                    dit(Rouille, &[*bas, O2], &[*haut]);
                    dit(Contact, &[*haut, c], &[*bas, CO]);
                    if SUBSTANCES[*bas].groupe == Groupe::Fer {
                        dit(Contact, &[*haut, cd], &[*bas, CO]);
                    }
                }
            }
            for (n, haut) in m.sulfures.iter().enumerate() {
                if let Some(ox) = m.oxydes.first() {
                    dit(Grille, &[*haut, O2], &[*ox, SO2]);
                    for pur in &m.purs {
                        dit(Contact, &[*haut, *ox], &[*pur, SO2]);
                    }
                }
                if n > 0 {
                    dit(Grille, &[*haut, O2], &[m.sulfures[0], SO2]);
                }
            }
        }
        dit(Grille, &[k("cinabre"), O2], &[HG_VAPEUR, SO2]);
        dit(Grille, &[k("argentite"), O2], &[k("argent"), SO2]);
        dit(Grille, &[k("chalcopyrite"), O2], &[k("chalcocite"), k("troilite"), SO2]);
        // Le plus avide d'oxygene le prend a l'autre ; de meme pour le soufre.
        for a in &metaux {
            for b in metaux.iter().filter(|b| !std::ptr::eq(*b, a)) {
                if let (Some(pa), Some(oa)) = (a.purs.iter().find(|p| **p > H2O), a.oxydes.first()) {
                    for ob in &b.oxydes {
                        for pb in &b.purs {
                            dit(Contact, &[*pa, *ob], &[*oa, *pb]);
                        }
                    }
                }
                if let (Some(sa), Some(sb)) = (a.sulfures.first(), b.sulfures.first()) {
                    if let (Some(pa), Some(pb)) = (a.purs.iter().find(|p| **p > H2O), b.purs.iter().find(|p| **p > H2O)) {
                        dit(Contact, &[*pa, *sb], &[*sa, *pb]);
                    }
                    if let (Some(oa), Some(ob)) = (a.oxydes.first(), b.oxydes.first()) {
                        dit(Contact, &[*sa, *ob], &[*oa, *sb]);
                    }
                }
            }
        }
        // Ce que la chaleur defait.
        for (a, b) in [
            ("calcaire", vec![k("chaux"), CO2]), ("magnesite", vec![k("magnesie"), CO2]), ("siderite", vec![k("wustite"), CO2]), ("smithsonite", vec![k("oxyde_zinc"), CO2]), ("cerusite", vec![k("litharge"), CO2]),
            ("malachite", vec![k("oxyde_cuivre"), CO2, H2O]), ("gibbsite", vec![k("alumine"), H2O]), ("goethite", vec![k("hematite"), H2O]), ("chaux_eteinte", vec![k("chaux"), H2O]), ("gypse", vec![k("anhydrite"), H2O]),
            ("anhydrite", vec![k("chaux"), SO2, O2]), ("sulfate_cuivre", vec![k("oxyde_cuivre"), SO2, O2]), ("sulfate_zinc", vec![k("oxyde_zinc"), SO2, O2]), ("sulfate_fer", vec![k("hematite"), SO2, O2]),
        ] {
            dit(Defait, &[k(a)], &b);
        }
        // Le laitier : la silice prend les oxydes ; la chaux les lui reprend.
        let (fay, wol, sil, cao, feo) = (k("fayalite"), k("wollastonite"), k("silice"), k("chaux"), k("wustite"));
        dit(Contact, &[feo, sil], &[fay]);
        dit(Contact, &[cao, sil], &[wol]);
        dit(Contact, &[fay, cao], &[wol, feo]);
        // Le verre : la soude ou le natron ouvrent la silice.
        dit(Contact, &[k("natron"), sil], &[k("silicate_soude"), CO2]);
        dit(Contact, &[k("soude"), sil], &[k("silicate_soude"), H2O]);
        dit(Contact, &[fay, c], &[fe, sil, CO]);
        dit(Contact, &[fay, cd], &[fe, sil, CO]);
        dit(Reduit, &[fay, CO], &[fe, sil, CO2]);
        dit(Reduit, &[fay, H2], &[fe, sil, H2O]);
        dit(Rouille, &[fay, O2], &[k("hematite"), sil]);
        // Le carbone du fer.
        dit(Carbure, &[c], &[cd]);
        dit(Carbure, &[cd, O2], &[CO]);
        dit(Carbure, &[cd, CO2], &[CO]);
        dit(Evapore, &[k("zinc")], &[ZN_VAPEUR]);
        dit(Evapore, &[k("mercure")], &[HG_VAPEUR]);
        // Le bois se defait en charbon et en fumees : trente pour cent de charbon, comme dans une meule.
        pose(Defait, vec![(k("bois"), -1.0), (c, 4.0), (CO2, 0.75), (CO, 0.75), (H2O, 2.75), (CH4, 0.5), (H2, 1.25)]);
        l
    })
}

/// Ce qui est fondu d'un tas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fonte {
    /// De chaque groupe (`Groupe as usize`) : la part fondue, en masse.
    pub part: [f64; 7],
    /// La chaleur que la fusion a prise (J).
    pub latente: f64,
}

/// Un tas : des kilos de chaque substance, son energie depuis zero degre (J), sa temperature (K).
#[derive(Clone, Debug, PartialEq)]
pub struct Charge {
    pub kg: Vec<f64>,
    pub u: f64,
    pub t: f64,
    /// La part qui a pris feu.
    pub braise: f64,
    /// Ses metaux ont fondu ensemble : ils ne se separent plus a la main.
    pub allie: bool,
    /// Ce qui a coule en un seul bloc (kg) : seul son dessus est a l'air.
    pub bloc: f64,
    pub fonte: Fonte,
    /// Les reactions les plus vives (leur rang, mol/s, en moyenne sur la derniere minute), pour qui veut comprendre.
    pub vives: Vec<(usize, f64)>,
}

impl Default for Charge {
    fn default() -> Charge {
        Charge { kg: vec![0.0; SUBSTANCES.len()], u: 0.0, t: crate::unites::T20, braise: 0.0, allie: false, bloc: 0.0, fonte: Fonte::default(), vives: Vec::new() }
    }
}

/// Deux metaux, et leur diagramme : la part (en masse) du second, la ou tout est fondu, la ou rien ne l'est (K).
type Diagramme = (&'static str, &'static str, &'static [(f64, f64, f64)]);
const DIAGRAMMES: &[Diagramme] = &[
    ("cuivre", "etain", &[(0.0, 1357.8, 1355.8), (0.05, 1325.0, 1243.0), (0.10, 1293.0, 1118.0), (0.135, 1265.0, 1071.0), (0.20, 1163.0, 1071.0), (0.255, 1071.0, 1040.0), (0.30, 1028.0, 1000.0), (0.40, 990.0, 949.0), (0.59, 913.0, 688.0), (0.75, 830.0, 520.0), (0.924, 688.0, 500.0), (0.993, 500.0, 498.0), (1.0, 505.1, 503.1)]),
    ("cuivre", "zinc", &[(0.0, 1357.8, 1355.8), (0.10, 1318.0, 1293.0), (0.20, 1273.0, 1238.0), (0.30, 1228.0, 1188.0), (0.375, 1178.0, 1174.0), (0.50, 1148.0, 1140.0), (0.60, 1108.0, 1100.0), (0.80, 970.0, 870.0), (0.98, 697.0, 695.0), (1.0, 692.7, 690.7)]),
    ("plomb", "etain", &[(0.0, 600.6, 598.6), (0.10, 578.0, 547.0), (0.19, 553.0, 456.0), (0.619, 456.0, 454.0), (0.975, 500.0, 456.0), (1.0, 505.1, 503.1)]),
    ("argent", "cuivre", &[(0.0, 1234.9, 1232.9), (0.088, 1160.0, 1052.0), (0.281, 1052.0, 1050.0), (0.92, 1335.0, 1052.0), (1.0, 1357.8, 1355.8)]),
    ("argent", "or", &[(0.0, 1234.9, 1232.9), (0.5, 1285.0, 1279.0), (1.0, 1337.3, 1335.3)]),
    ("or", "cuivre", &[(0.0, 1337.3, 1335.3), (0.20, 1183.0, 1181.0), (0.50, 1250.0, 1235.0), (1.0, 1357.8, 1355.8)]),
    ("cuivre", "nickel", &[(0.0, 1357.8, 1355.8), (0.10, 1418.0, 1393.0), (0.30, 1513.0, 1443.0), (0.50, 1590.0, 1523.0), (1.0, 1728.0, 1726.0)]),
    ("aluminium", "cuivre", &[(0.0, 933.5, 931.5), (0.0565, 916.0, 821.0), (0.33, 821.0, 819.0), (0.53, 864.0, 850.0), (0.70, 1100.0, 897.0), (0.917, 1310.0, 1305.0), (1.0, 1357.8, 1355.8)]),
    ("aluminium", "magnesium", &[(0.0, 933.5, 931.5), (0.35, 723.0, 721.0), (0.67, 710.0, 708.0), (1.0, 923.0, 921.0)]),
    ("etain", "zinc", &[(0.0, 505.1, 503.1), (0.088, 471.6, 469.6), (0.50, 620.0, 471.6), (1.0, 692.7, 690.7)]),
    ("plomb", "argent", &[(0.0, 600.6, 598.6), (0.025, 577.0, 575.0), (0.50, 930.0, 577.0), (0.80, 1090.0, 577.0), (1.0, 1234.9, 1232.9)]),
];

fn diagramme(a: usize, b: usize, part_b: f64) -> Option<(f64, f64)> {
    static T: OnceLock<Vec<(usize, usize, &'static [(f64, f64, f64)])>> = OnceLock::new();
    let l = T.get_or_init(|| DIAGRAMMES.iter().map(|d| (de(d.0), de(d.1), d.2)).collect());
    let (d, x) = l.iter().find_map(|d| if (d.0, d.1) == (a, b) { Some((d.2, part_b)) } else if (d.1, d.0) == (a, b) { Some((d.2, 1.0 - part_b)) } else { None })?;
    let k = d.partition_point(|p| p.0 < x).clamp(1, d.len() - 1);
    let (p, q) = (d[k - 1], d[k]);
    let f = ((x - p.0) / (q.0 - p.0)).clamp(0.0, 1.0);
    Some((p.1 + f * (q.1 - p.1), p.2 + f * (q.2 - p.2)))
}

/// Ce que le fer peut tenir de carbone a cette temperature (part en masse) : le fer froid presque rien, l'austenite deux pour
/// cent, le fer fondu quatre et plus.
fn sature(t: f64, fondu: bool) -> f64 {
    if fondu || t > 1811.0 {
        (0.013 + 2.57e-5 * (t - ZERO)).max(0.02)
    } else if t < 1000.0 {
        2e-4 * ((t - 700.0) / 300.0).clamp(0.01, 1.0)
    } else {
        0.0077 + 0.0134 * ((t - 1000.0) / 421.0).min(1.0)
    }
}

/// La part fondue d'un corps qui fond entre deux temperatures.
fn entre(t: f64, (haut, bas): (f64, f64)) -> f64 {
    ((t - bas) / (haut - bas).max(1.0)).clamp(0.0, 1.0)
}

impl Charge {
    pub fn vide(&self) -> bool {
        self.masse() < 1e-6
    }
    pub fn masse(&self) -> f64 {
        self.kg.iter().sum()
    }
    /// Un tas de ces kilos (rang, kg) a cette temperature.
    pub fn de(l: &[(usize, f64)], t: f64) -> Charge {
        let mut c = Charge::default();
        for (k, m) in l {
            c.kg[*k] += m;
        }
        c.a(t);
        c
    }
    /// Le met a cette temperature.
    pub fn a(&mut self, t: f64) {
        self.t = t;
        let (u, f) = self.energie(t);
        (self.u, self.fonte) = (u, f);
    }
    /// Ajoute un autre tas : leurs chaleurs se melent.
    pub fn verse(&mut self, autre: &Charge) {
        let (a, b) = (self.masse(), autre.masse());
        if b <= 0.0 {
            return;
        }
        self.braise = (self.braise * a + autre.braise * b) / (a + b);
        self.bloc += autre.bloc;
        self.allie = (self.allie && a > 0.0) || (autre.allie && (a <= 0.0 || autre.fonte.part.iter().any(|p| *p > 0.5)));
        self.kg.iter_mut().zip(&autre.kg).for_each(|(x, y)| *x += y);
        self.u += autre.u;
        if a <= 0.0 {
            self.t = autre.t;
        }
        self.temperer();
    }
    /// En prend cette part de chaque substance.
    pub fn prend(&mut self, part: impl Fn(usize) -> f64) -> Charge {
        let t = self.t;
        let mut c = Charge { t, braise: self.braise, allie: self.allie, ..Charge::default() };
        for k in 0..self.kg.len() {
            let m = self.kg[k] * part(k).clamp(0.0, 1.0);
            c.kg[k] = m;
            self.kg[k] -= m;
            if self.kg[k] < 1e-12 {
                self.kg[k] = 0.0;
            }
        }
        if self.bloc > 0.0 {
            c.bloc = self.bloc * c.metal() / (c.metal() + self.metal()).max(1e-12);
            self.bloc -= c.bloc;
        }
        // L'energie se partage exactement : ce que l'un emporte, l'autre le perd.
        let (reste, _) = self.energie(t);
        let (emporte, _) = c.energie(t);
        let ecart = self.u - reste - emporte;
        let k = if self.vide() { 1.0 } else { c.masse() / (c.masse() + self.masse()).max(1e-12) };
        c.u = emporte + ecart * k;
        self.u -= c.u;
        if self.vide() {
            self.u = 0.0;
        }
        self.temperer();
        c.temperer();
        c
    }
    pub fn present(&self) -> impl Iterator<Item = (usize, f64)> + '_ {
        self.kg.iter().copied().enumerate().skip(H2O + 1).filter(|x| x.1 > 1e-12)
    }
    /// Avec quoi se melange chaque substance : le nickel suit le fer ou le cuivre, selon le plus gros des deux.
    pub fn groupe_de(&self, k: usize) -> Groupe {
        self.groupe(k)
    }
    fn groupe(&self, k: usize) -> Groupe {
        let g = SUBSTANCES[k].groupe;
        if g == Groupe::Fer && self.kg[noms().fer] <= 0.0 && k != noms().dissous {
            // Sans fer, il s'allie aux autres.
            let autres: f64 = self.present().filter(|x| SUBSTANCES[x.0].groupe == Groupe::Metal).map(|x| x.1).sum();
            return if autres > 0.0 { Groupe::Metal } else { Groupe::Fer };
        }
        g
    }
    /// Ce qui est fondu a cette temperature.
    fn fondre(&self, t: f64) -> Fonte {
        let mut f = Fonte::default();
        let mut tous = [(0usize, 0.0f64, Groupe::Tas); 128];
        let mut n = 0;
        let mut chaud = false;
        for (k, m) in self.present() {
            let g = self.groupe(k);
            if g != Groupe::Tas {
                tous[n] = (k, m, g);
                n += 1;
                chaud |= t >= 0.42 * SUBSTANCES[k].fusion.min(4000.0);
            }
        }
        if !chaud {
            return f;
        }
        let mut place = [(0usize, 0.0f64); 128];
        for g in [Groupe::Fer, Groupe::Metal, Groupe::Scorie, Groupe::Matte, Groupe::Sel] {
            let mut nl = 0;
            for x in tous[..n].iter().filter(|x| x.2 == g) {
                place[nl] = (x.0, x.1);
                nl += 1;
            }
            let l = &place[..nl];
            if l.iter().all(|x| t < 0.42 * SUBSTANCES[x.0].fusion.min(4000.0)) {
                continue;
            }
            let latente = |x: &(usize, f64)| x.1 / molaire(x.0) * SUBSTANCES[x.0].h_fusion;
            let part = match g {
                Groupe::Fer | Groupe::Metal => fusion_alliage(l).map(|bornes| entre(t, bornes)),
                _ => None,
            };
            if let Some(p) = part {
                f.part[g as usize] = p;
                f.latente += p * l.iter().map(latente).sum::<f64>();
                continue;
            }
            // Chacun se dissout dans ce qui a fondu, jusqu'a ce que la nature permet (Schroder et van Laar) : un melange fond
            // plus bas que chacun des siens. L'exposant tient compte de ce que les oxydes et les sulfures ne s'ignorent pas.
            let force = if g == Groupe::Metal || g == Groupe::Fer { 1.0 } else { 2.1 };
            let mut n = [(0.0f64, 0.0f64); 128];
            for (n, x) in n.iter_mut().zip(l) {
                let s = &SUBSTANCES[x.0];
                *n = (x.1 / molaire(x.0), if t >= s.fusion { 1.0 } else { (force * s.h_fusion / R * (1.0 / s.fusion - 1.0 / t)).exp() });
            }
            let n = &n[..nl];
            let mut total: f64 = n.iter().map(|x| x.0).sum();
            if n.iter().map(|x| x.1).sum::<f64>() < 1.0 {
                continue;
            }
            // Ceux que le bain sature y entrent en proportion, les autres tout entiers.
            for _ in 0..nl + 1 {
                let (entiers, part) = n[..nl].iter().fold((0.0, 0.0), |s, x| if x.1 * total < x.0 { (s.0, s.1 + x.1) } else { (s.0 + x.0, s.1) });
                let neuf = if part < 1.0 { (entiers / (1.0 - part)).min(total) } else { total };
                let fini = (total - neuf).abs() < 1e-9 * total.max(1e-12);
                total = neuf;
                if fini {
                    break;
                }
            }
            let (mut fondu, mut masse) = (0.0, 0.0);
            for (x, (moles, sat)) in l.iter().zip(n) {
                let p = (sat * total / moles).min(1.0);
                fondu += p * x.1;
                masse += x.1;
                f.latente += p * latente(x);
            }
            f.part[g as usize] = fondu / masse;
        }
        f
    }
    /// Son energie a cette temperature (J depuis zero degre), et ce qui y est fondu.
    pub fn energie(&self, t: f64) -> (f64, Fonte) {
        let f = self.fondre(t);
        (self.present().map(|(k, m)| m / molaire(k) * SUBSTANCES[k].monte(ZERO, t)).sum::<f64>() + f.latente, f)
    }
    /// Sa capacite thermique, sans la fusion (J/K).
    pub fn capacite(&self) -> f64 {
        self.present().map(|(k, m)| m / molaire(k) * SUBSTANCES[k].cp(self.t)).sum()
    }
    /// Retrouve la temperature de son energie.
    pub fn temperer(&mut self) {
        if self.vide() {
            self.fonte = Fonte::default();
            return;
        }
        let (mut bas, mut haut) = (60.0f64, 6000.0f64);
        let c = self.capacite().max(1e-9);
        let mut t = self.t.clamp(61.0, 5999.0);
        let mut avant: Option<(f64, f64)> = None;
        for _ in 0..80 {
            let (e, f) = self.energie(t);
            self.fonte = f;
            let ecart = self.u - e;
            if ecart.abs() < 5e-3 * c || haut - bas < 1e-6 {
                break;
            }
            if ecart > 0.0 { bas = t } else { haut = t }
            // La pente ne descend jamais sous celle des solides ; une fusion la redresse, et l'on coupe alors en deux.
            let pente = avant.map_or(c, |(ta, ea)| ((e - ea) / (t - ta)).max(0.5 * c));
            avant = Some((t, e));
            let pas = t + ecart / if pente.is_finite() { pente } else { c };
            t = if pas > bas && pas < haut { pas } else { 0.5 * (bas + haut) };
        }
        self.t = t;
        if self.fonte.part[Groupe::Metal as usize] > 0.02 || self.fonte.part[Groupe::Fer as usize] > 0.02 {
            self.allie = true;
            if self.fonte.part[Groupe::Metal as usize].max(self.fonte.part[Groupe::Fer as usize]) > 0.6 {
                self.bloc = self.metal();
            }
        }
    }
    /// Lui donne un peu de chaleur (J), `c` etant sa capacite : sa temperature suit la pente tant qu'il ne fond pas, et se retrouve
    /// exactement au pas suivant.
    pub fn chauffer(&mut self, q: f64, c: f64) {
        self.u += q;
        let d = q / c.max(1e-9);
        if d.abs() < 0.3 && self.fonte.part.iter().all(|p| *p <= 0.0 || *p >= 1.0) { self.t += d } else { self.temperer() }
    }
    /// La place que prend sa matiere (m3) : ce qui est solide, ce qui est fondu.
    pub fn place(&self) -> (f64, f64) {
        let mut p = (0.0, 0.0);
        for (k, m) in self.present() {
            let (v, f) = (m / SUBSTANCES[k].densite, self.fonte.part[self.groupe(k) as usize]);
            p = (p.0 + v * (1.0 - f), p.1 + v * f);
        }
        p
    }
    /// La taille moyenne de ses morceaux (m), d'apres leur surface.
    pub fn grain(&self) -> f64 {
        let (mut v, mut s) = (0.0, 0.0);
        for (k, m) in self.present() {
            let x = m / SUBSTANCES[k].densite * (1.0 - self.fonte.part[self.groupe(k) as usize]);
            v += x;
            s += x / SUBSTANCES[k].grain;
        }
        if s > 0.0 { v / s } else { 0.01 }
    }
    /// La part fondue de cette substance.
    pub fn fondu(&self, k: usize) -> f64 {
        self.fonte.part[self.groupe(k) as usize]
    }
    /// Peut-il encore bruler, ou reagir ?
    pub fn vif(&self) -> bool {
        self.braise > 0.0 || self.t > 330.0
    }
    pub fn metal(&self) -> f64 {
        self.present().filter(|x| matches!(SUBSTANCES[x.0].groupe, Groupe::Fer | Groupe::Metal)).map(|x| x.1).sum()
    }
    /// La part de carbone du fer.
    pub fn carbone(&self) -> f64 {
        let fer: f64 = self.present().filter(|x| SUBSTANCES[x.0].groupe == Groupe::Fer).map(|x| x.1).sum();
        if fer > 0.0 { self.kg[noms().dissous] / fer } else { 0.0 }
    }
}

/// Ou un alliage commence et finit de fondre : (tout fondu, rien de fondu), en kelvins ; rien si nul diagramme n'en parle.
fn fusion_alliage(l: &[(usize, f64)]) -> Option<(f64, f64)> {
    let masse: f64 = l.iter().map(|x| x.1).sum();
    let gros = l.iter().max_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| SUBSTANCES[x.0].fusion.is_finite())?;
    let n = noms();
    if gros.0 == n.fer {
        // Le fer : ce que chaque pour cent lui ote (les formules des acieries), et la fonte qui fond a 1 153 degres.
        let part = |k: usize| l.iter().find(|x| x.0 == k).map_or(0.0, |x| 100.0 * x.1 / masse);
        let c = part(n.dissous);
        let autres: f64 = l.iter().filter(|x| x.0 != n.fer && x.0 != n.dissous).map(|x| 100.0 * x.1 / masse * match SUBSTANCES[x.0].mot { "silicium" => 12.0, "manganese" => 5.0, "nickel" => 4.0, "chrome" => 1.5, "titane" => 12.0, _ => 1.5 }).sum();
        let haut = 1811.0 - 90.0 * c.min(4.27) + 60.0 * (c - 4.27).max(0.0) - autres;
        let bas = (1811.0 - 185.7 * c).max(1426.0) - autres;
        return Some((haut.max(bas + 2.0), bas));
    }
    if l.len() == 1 {
        let f = SUBSTANCES[gros.0].fusion;
        return f.is_finite().then_some((f, f - 2.0));
    }
    let second = l.iter().filter(|x| x.0 != gros.0).max_by(|a, b| a.1.total_cmp(&b.1))?;
    let (mut haut, mut bas) = if second.1 < 1e-4 * masse { let f = SUBSTANCES[gros.0].fusion; (f, f - 2.0) } else { diagramme(gros.0, second.0, second.1 / (gros.1 + second.1))? };
    // Le reste abaisse encore un peu le tout (van't Hoff).
    let s = &SUBSTANCES[gros.0];
    let moles: f64 = l.iter().map(|x| x.1 / molaire(x.0)).sum();
    let x: f64 = l.iter().filter(|x| x.0 != gros.0 && x.0 != second.0).map(|x| x.1 / molaire(x.0) / moles).sum();
    let baisse = R * haut * haut / s.h_fusion * x;
    haut -= baisse.min(0.4 * haut);
    bas -= (2.0 * baisse).min(0.5 * bas);
    Some((haut.max(bas + 2.0), bas))
}

/// L'air d'un creux, tel que la chimie le voit.
pub struct Air<'a> {
    pub gaz: &'a mut Gaz,
    /// La vapeur d'eau (kg), et l'energie de tout (J).
    pub vapeur: &'a mut f64,
    pub u: &'a mut f64,
    pub volume: f64,
    pub t: f64,
}

/// Une constante d'Arrhenius : sa valeur a 1 000 K, et son energie d'activation (J/mol).
fn arrhenius(a_mille: f64, ea: f64, t: f64) -> f64 {
    a_mille * (ea / R * (1.0 / 1000.0 - 1.0 / t)).exp()
}

/// Ce que l'ecoulement d'un gaz apporte a un morceau (m/s) : la diffusion, plus vive dans un gaz chaud.
fn apport(t: f64, grain: f64) -> f64 {
    let d = 2e-5 * (t / 300.0).powf(1.75);
    4.0 * d / grain.max(1e-4)
}

impl Reaction {
    /// Sa vitesse (m/s, a la surface des morceaux) ; pour deux corps qui se touchent, par seconde.
    fn vite(&self, t: f64, grain: f64, liquide: bool) -> f64 {
        let serie = |k: f64, poreux: bool| {
            let mut r = 1.0 / k.max(1e-300) + 1.0 / apport(t, grain);
            if poreux {
                // Le gaz doit encore se glisser jusqu'au coeur du morceau.
                r += grain / 6.0 / (0.05 * 2e-5 * (t / 300.0).powf(1.75));
            }
            1.0 / r
        };
        match self.famille {
            Famille::Flamme => {
                let ea = if self.reactifs & (1 << CH4) != 0 { 190e3 } else if self.reactifs & (1 << O2) == 0 { 170e3 } else if self.reactifs & (1 << H2) != 0 { 130e3 } else { 150e3 };
                arrhenius(if self.reactifs & (1 << O2) == 0 { 0.2 } else if ea > 180e3 { 0.4 } else { 15.0 }, ea, t).min(200.0)
            }
            // Le charbon de bois prend vers 350 degres ; il gazeifie au-dela de 800.
            Famille::Braise => serie(arrhenius(3.0, 125e3, t), false),
            Famille::Gazeifie => serie(arrhenius(if self.reactifs & (1 << H2O) != 0 { 6e-4 } else { 2e-4 }, 215e3, t), false),
            Famille::Reduit => serie(arrhenius(0.015, 95e3, t), !liquide),
            Famille::Grille => serie(arrhenius(0.08, 100e3, t), !liquide),
            Famille::Rouille => {
                // Une peau d'oxyde protege le metal solide ; celle de l'aluminium, du chrome, du titane ou du silicium presque tout a fait.
                let peau = self.termes.iter().filter(|x| x.1 < 0.0 && x.0 > H2O).map(|x| match SUBSTANCES[x.0].mot { "aluminium" | "chrome" | "titane" | "silicium" | "niobium" | "tantale" | "vanadium" => 1e-3, "or" | "platine" => 1e-6, _ => 1.0 }).fold(1.0, f64::min);
                if liquide { serie(arrhenius(0.02, 40e3, t), false) } else { serie(peau * arrhenius(1.8e-4, 80e3, t), false) }
            }
            Famille::Defait => {
                let k = if self.termes[0].0 == noms().bois { arrhenius(5.0, 140e3, t) } else { 1.0 };
                serie(k, true)
            }
            Famille::Evapore => apport(t, grain),
            Famille::Contact => if liquide { arrhenius(0.006, 65e3, t).min(0.5) } else { arrhenius(6e-7, 200e3, t).min(0.02) },
            Famille::Carbure => if self.termes.len() == 2 && self.termes.iter().all(|x| x.0 > H2O) { if liquide { 0.01 } else { arrhenius(8e-6, 145e3, t) } } else { serie(arrhenius(if liquide { 0.02 } else { 5e-4 }, 90e3, t), false) },
        }
    }
}

/// Le logarithme de l'activite de chaque terme, quand `x` fois la reaction s'est faite.
#[derive(Clone, Copy)]
enum Activite {
    Pur,
    Gaz { n: f64, par: f64 },
    Dissous { n: f64, total: f64, change: f64, par: f64 },
}

/// Les reactions qui prennent l'oxygene de l'air au charbon ou a la flamme, et les autres.
fn listes() -> &'static (Vec<usize>, Vec<usize>) {
    static L: OnceLock<(Vec<usize>, Vec<usize>)> = OnceLock::new();
    L.get_or_init(|| (0..reactions().len()).partition(|r| matches!(reactions()[*r].famille, Famille::Flamme | Famille::Braise)))
}

/// La temperature de ces gaz (en moles), d'apres leur energie.
fn chaleur_des_gaz(n: &[f64], u: f64, mut t: f64) -> f64 {
    let g: Gaz = std::array::from_fn(|k| n[k] * molaire(k));
    let m = Melange::de(&g);
    if m.kg + n[H2O] < 1e-15 {
        return t;
    }
    for _ in 0..5 {
        let e = m.u(t) + n[H2O] * vapeur_mole(t) - u;
        let neuf = (t - e / (m.cv(t) + 32.0 * n[H2O]).max(0.5 * m.nr + 1e-12)).clamp(60.0, 5000.0);
        let fini = (neuf - t).abs() < 0.1;
        t = neuf;
        if fini {
            break;
        }
    }
    t
}

/// Fait reagir le tas et son air pendant `dt` secondes. `aire` : la surface d'un bain fondu (m2) ; `etincelle` : une flamme est la.
/// Tout se garde : les atomes un a un, et l'energie. Rend la chaleur des reactions (J).
pub fn reagir(mut ch: Option<&mut Charge>, air: &mut Air, aire: f64, dt: f64, etincelle: bool) -> f64 {
    const MAX: usize = 128;
    let ns = SUBSTANCES.len();
    debug_assert!(ns <= MAX);
    let froid = ch.as_ref().is_none_or(|c| c.t < 330.0 && c.braise <= 0.0);
    if froid && !etincelle && air.t < 330.0 {
        if let Some(c) = ch {
            c.vives.clear();
        }
        return 0.0;
    }
    let mut n = [0.0f64; MAX];
    let mut presents = 0u128;
    for k in 0..NG {
        n[k] = air.gaz[k] / molaire(k);
    }
    n[H2O] = *air.vapeur / molaire(H2O);
    if let Some(c) = &ch {
        for (k, m) in c.present() {
            n[k] = m / molaire(k);
        }
    }
    for (k, x) in n[..ns].iter().enumerate() {
        if *x > RIEN {
            presents |= 1 << k;
        }
    }
    let avant = n;
    let nom = noms();
    let (mut tt, mut tg) = (ch.as_ref().map_or(air.t, |c| c.t), air.t);
    // Une flamme chauffe ses gaz de mille degres et plus : leur chaleur massique est celle du chemin.
    let chemin = (tg + 700.0).min(2500.0);
    let cg = (Melange::de(air.gaz).cv(chemin) + *air.vapeur * 2000.0).max(1e-6);
    let ug = Melange::de(air.gaz).u(tg) + n[H2O] * vapeur_mole(tg);
    let ct = ch.as_ref().map_or(0.0, |c| c.capacite());
    let braise = ch.as_ref().map_or(0.0, |c| c.braise);
    let fonte = ch.as_ref().map_or(Fonte::default(), |c| c.fonte);
    let mut groupes = [Groupe::Tas; MAX];
    for (k, g) in groupes[..ns].iter_mut().enumerate() {
        *g = match &ch {
            Some(c) if c.kg[k] > 0.0 => c.groupe(k),
            _ => SUBSTANCES[k].groupe,
        };
    }
    let mut chaleur = 0.0;
    let (mut du_tas, mut du_gaz) = (0.0, 0.0);
    // Le debit de chaque reaction, lisse sur une minute : d'un petit pas a l'autre, le gaz brule par bouffees.
    let lisse = (-dt / 60.0).exp();
    let mut vives: Vec<(usize, f64)> = ch.as_ref().map_or(Vec::new(), |c| c.vives.iter().map(|v| (v.0, v.1 * lisse)).filter(|v| v.1.abs() > 1e-8).collect());
    let fond = |k: usize| k > H2O && fonte.part[groupes[k] as usize] > 0.3;
    let noye = ch.as_ref().filter(|c| c.fonte.part[Groupe::Sel as usize] > 0.6).and_then(|c| {
        let (kg, m3) = c.present().filter(|x| SUBSTANCES[x.0].groupe == Groupe::Sel).fold((0.0, 0.0), |a, x| (a.0 + x.1, a.1 + x.1 / SUBSTANCES[x.0].densite));
        (m3 > 0.01 * aire && m3 > 0.0).then(|| 0.87 * kg / m3)
    });
    // Un metal qui a fondu n'est plus des morceaux : un seul bloc, qui n'a que son dessus a l'air.
    let bloc = ch.as_ref().map_or(0.0, |c| if c.bloc > 0.0 { (c.bloc / c.metal().max(1e-12)).min(1.0) } else { 0.0 });
    let lingot = |k: usize| bloc > 0.0 && matches!(groupes[k], Groupe::Metal | Groupe::Fer) && k != nom.dissous;
    // Le charbon et la flamme se disputent l'oxygene : ils avancent ensemble, par petits pas ; les autres ont le temps.
    let (vifs, lents) = listes();
    let mut tours = 1;
    if let (Some(c), true) = (&ch, n[O2] > RIEN && braise > 0.0) {
        let k = nom.charbon;
        let grain = SUBSTANCES[k].grain;
        let t = tt.max(BRAISES);
        let vite = 1.0 / (1.0 / arrhenius(3.0, 125e3, t) + 1.0 / apport(t, grain)) * 6.0 * c.kg[k] / (SUBSTANCES[k].densite * grain) / air.volume.max(1e-6);
        tours = (vite * braise * dt / 0.4).ceil().clamp(1.0, 16.0) as usize;
    }
    let dt_entier = dt;
    for rang in (0..tours).flat_map(|_| vifs.iter().map(|r| (*r, true))).chain(lents.iter().map(|r| (*r, false))) {
        let (rang, vif) = rang;
        let r = &reactions()[rang];
        let dt = if vif { dt_entier / tours as f64 } else { dt_entier };
        let avance = r.reactifs & presents == r.reactifs;
        let recule = r.produits & presents == r.produits;
        if !avance && !recule {
            continue;
        }
        let flamme = r.famille == Famille::Flamme;
        if !flamme && ch.is_none() && r.famille != Famille::Evapore {
            continue;
        }
        if r.famille == Famille::Carbure && n[nom.fer] < RIEN {
            continue;
        }
        let t = if flamme { tg } else { tt };
        // Ce qui a pris feu brule a la chaleur de ses braises, meme si le tas est encore froid.
        let brule = r.reactifs & (1 << O2) != 0 || r.termes[0].0 == nom.bois;
        let (mut chaud, mut part) = (t, 1.0);
        if brule && t < BRAISES {
            if flamme && (etincelle || braise > 0.02) {
                chaud = BRAISES;
            } else if matches!(r.famille, Famille::Braise | Famille::Grille | Famille::Defait) && braise > 0.0 {
                (chaud, part) = (BRAISES, braise);
            }
        }
        // La surface : celle du corps que la reaction ronge ; d'un bain, celle du bain.
        let porteur = match r.famille {
            Famille::Carbure => Some(nom.fer),
            _ => r.termes.iter().filter(|x| x.0 > H2O).find(|x| if avance { x.1 < 0.0 } else { x.1 > 0.0 }).map(|x| x.0),
        };
        // Un sel fondu couvre le metal qui coule au fond : l'air ne l'y touche plus.
        if noye.is_some_and(|d| r.termes.iter().any(|x| x.0 <= H2O) && r.termes.iter().any(|x| matches!(groupes[x.0], Groupe::Metal | Groupe::Fer) && SUBSTANCES[x.0].densite > d)) {
            continue;
        }
        let liquide = r.termes.iter().any(|x| fond(x.0) && x.1 * if avance { -1.0 } else { 1.0 } > 0.0) || (r.famille == Famille::Carbure && fond(nom.fer));
        let grain = porteur.map_or(0.01, |k| SUBSTANCES[k].grain);
        let v = r.vite(chaud, grain, liquide);
        let par_seconde = if flamme || r.famille == Famille::Contact || (r.famille == Famille::Carbure && r.termes.len() == 2 && r.termes.iter().all(|x| x.0 > H2O)) { v } else {
            let s = porteur.map_or(aire, |k| if fond(k) || lingot(k) && bloc > 0.99 { aire.max(1e-3) } else { (if lingot(k) { 1.0 - bloc } else { 1.0 }) * 6.0 * n[k] * molaire(k) / (SUBSTANCES[k].densite * grain) });
            v * s / air.volume.max(1e-6)
        } * part;
        if par_seconde * dt < 1e-9 {
            continue;
        }
        // Jusqu'ou elle peut aller, dans un sens et dans l'autre.
        let mut max = r.termes.iter().filter(|x| x.1 < 0.0).map(|x| n[x.0] / -x.1).fold(f64::INFINITY, f64::min);
        let mut min = -r.termes.iter().filter(|x| x.1 > 0.0).map(|x| n[x.0] / x.1).fold(f64::INFINITY, f64::min);
        let g = r.g(t);
        // Un gaz a sa pression, un corps dissous sa part du bain ; un corps pur compte pour un.
        let mut l = [(0.0, Activite::Pur); 8];
        let mut nl = 0;
        let mut met = |nu: f64, a: Activite| {
            l[nl] = (nu, a);
            nl += 1;
        };
        for (k, nu) in &r.termes {
            if *k <= H2O {
                met(*nu, Activite::Gaz { n: n[*k], par: R * t / (air.volume.max(1e-9) * BAR) });
            } else if *k == nom.dissous {
                let fer = n[nom.fer] * molaire(nom.fer);
                let sat = sature(t, fond(nom.fer));
                met(*nu, Activite::Dissous { n: n[*k], total: (fer * sat / molaire(*k)).max(1e-12), change: 0.0, par: 1.0 });
            } else if matches!(groupes[*k], Groupe::Metal | Groupe::Scorie | Groupe::Matte) && fonte.part[groupes[*k] as usize] > 0.5 {
                let gr = groupes[*k];
                let total: f64 = (H2O + 1..ns).filter(|i| groupes[*i] == gr).map(|i| n[i]).sum();
                let change: f64 = r.termes.iter().filter(|x| x.0 > H2O && groupes[x.0] == gr).map(|x| x.1).sum();
                // (La litharge ne garde presque pas d'argent : a peine cinq grammes par dix kilos.)
                let par = if SUBSTANCES[*k].formule == "Ag2O" { 10.0 } else { 1.0 };
                met(*nu, Activite::Dissous { n: n[*k], total, change, par });
            }
        }
        // La reaction change la temperature, qui change l'equilibre : elle s'arrete ou les deux s'accordent.
        let capacite = if flamme { cg + 0.2 * ct } else { ct + cg };
        let h = r.h(t);
        let force = |x: f64| {
            let tx = (t - x * r.prend / capacite).clamp(0.3 * t, 4.0 * t);
            let mut f = g / (R * t) + h / R * (1.0 / tx - 1.0 / t);
            for (nu, a) in &l[..nl] {
                f += nu * match a {
                    Activite::Pur => 0.0,
                    Activite::Gaz { n, par } => ((n + nu * x) * par * tx / t).max(1e-30).ln(),
                    Activite::Dissous { n, total, change, par } => ((n + nu * x) * par / (total + change * x).max(1e-30)).clamp(1e-30, 1e6).ln(),
                };
            }
            f
        };
        let f0 = force(0.0);
        let libre = if f0 < 0.0 {
            min = 0.0;
            if max <= 0.0 { 0.0 } else if force(max * (1.0 - 1e-9)) < 0.0 { max } else { f64::NAN }
        } else {
            max = 0.0;
            if min >= 0.0 { 0.0 } else if force(min * (1.0 - 1e-9)) > 0.0 { min } else { f64::NAN }
        };
        let x = if libre.is_nan() {
            // Pres de l'equilibre, une droite y mene ; loin, on coupe en deux. (`f0` est la force au repos, a zero.)
            let (mut bas, mut haut, etendue) = (min, max, max - min);
            let (mut xa, mut fa) = (0.0, f0);
            let mut m = 1e-3 * if f0 < 0.0 { max } else { min };
            for _ in 0..40 {
                let fm = force(m);
                if fm < 0.0 { bas = bas.max(m) } else { haut = haut.min(m) }
                let droite = m - fm * (m - xa) / (fm - fa);
                (xa, fa) = (m, fm);
                let neuf = if droite > bas && droite < haut { droite } else { 0.5 * (bas + haut) };
                let fini = (neuf - m).abs() < 1e-7 * etendue || (neuf - m).abs() < 1e-4 * m.abs() || haut - bas < 1e-7 * etendue;
                m = neuf;
                if fini {
                    break;
                }
            }
            m
        } else { libre };
        // Le gaz qui traverse vite la peau des morceaux : la part du creux qu'elle epuise. Mais un reste de solide dans un exces de
        // gaz s'en va au rythme de sa propre surface, et celui qui se defait, a celui de la pression ou il se defait.
        let mut rythme = par_seconde * dt;
        if !flamme && r.famille != Famille::Contact && libre == x && x != 0.0 {
            let sens = if x > 0.0 { -1.0 } else { 1.0 };
            let gaz = r.termes.iter().filter(|t| t.0 <= H2O && t.1 * sens > 0.0).map(|t| n[t.0] / t.1.abs()).fold(f64::INFINITY, f64::min);
            let pousse = if gaz.is_finite() { gaz } else {
                let ng: f64 = r.termes.iter().filter(|t| t.0 <= H2O).map(|t| t.1.abs()).sum();
                if ng > 0.0 { (x.signum() * -g / (R * t) / ng).exp().min(10.0) * BAR / (R * t) * air.volume / ng } else { x.abs() }
            };
            if pousse > x.abs() {
                rythme *= pousse / x.abs();
            }
        }
        if r.termes[0].0 == nom.bois {
            // Le bois se charbonne de sa peau vers son coeur, d'un demi a un millimetre par minute, selon la chaleur qu'il recoit.
            rythme = 6.0 / grain * arrhenius(1.2e-5, 40e3, chaud).min(3e-5) * part * dt;
        }
        let mut x = x * (1.0 - (-rythme).exp());
        if x > 0.0 && fonte.part[Groupe::Scorie as usize] < 0.5 {
            // Sa peau d'oxyde le protege : l'oxygene la traverse d'autant plus lentement qu'elle est epaisse (loi parabolique ;
            // cinq dix-millioniemes de kg2/m4/s pour le cuivre a mille degres, quatre fois plus pour le fer).
            // (Un metal fondu qui baigne un autre oxyde lui prend son oxygene sans attendre l'air : c'est l'aluminothermie.)
            if let (Some(k), Some((ox, nu))) = (porteur.filter(|k| lingot(*k) && bloc > 0.99 && !(r.famille == Famille::Contact && fond(*k))), r.termes.iter().find(|t| t.1 > 0.0 && t.0 > H2O && SUBSTANCES[t.0].groupe == Groupe::Scorie)) {
                let o = fiches()[*ox].atomes.iter().find(|a| ELEMENTS[a.0].0 == "O").map_or(0.0, |a| a.1 * 0.016);
                let kp = 18.0 * (-160e3 / (R * chaud)).exp() * if k == nom.fer { 4.0 } else if SUBSTANCES[k].mot == "aluminium" { 1e-6 } else { 1.0 };
                let w = n[*ox] * o / aire.max(1e-3);
                x = x.min(((w * w + kp * dt).sqrt() - w) * aire.max(1e-3) / (nu * o).max(1e-9));
            }
        }
        if x.abs() < 1e-12 {
            continue;
        }
        // Ce que les gaz emportent ou laissent de leur chaleur ; le reste est au tas.
        let mut gaz = 0.0;
        for (k, nu) in &r.termes {
            n[*k] = (n[*k] + nu * x).max(0.0);
            if n[*k] > RIEN { presents |= 1 << k } else { presents &= !(1 << k) }
            if *k <= H2O && !flamme {
                let ici = if nu * x < 0.0 { tg } else { tt };
                gaz += nu * x * if *k == H2O { vapeur_mole(ici) } else { u_mole(*k, ici) };
            }
        }
        let q = -x * r.prend;
        chaleur += q;
        if flamme {
            du_gaz += q;
            tg = chaleur_des_gaz(&n, ug + du_gaz, tg);
        } else if ch.is_some() {
            du_gaz += gaz;
            tg = chaleur_des_gaz(&n, ug + du_gaz, tg);
            du_tas += q - gaz;
            if ct > 0.0 {
                tt = (tt + (q - gaz) / ct.max(cg)).clamp(60.0, 5000.0);
            }
        } else {
            du_gaz += gaz;
            du_tas += q - gaz;
        }
        if x != 0.0 {
            let debit = x / dt_entier * (1.0 - lisse);
            match vives.iter_mut().find(|v| v.0 == rang) {
                Some(v) => v.1 += debit,
                None => vives.push((rang, debit)),
            }
        }
    }
    if n == avant {
        if let Some(c) = ch.as_deref_mut() {
            c.vives = vives;
        }
        return 0.0;
    }
    for k in 0..NG {
        air.gaz[k] = n[k] * molaire(k);
    }
    *air.vapeur = n[H2O] * molaire(H2O);
    *air.u += du_gaz;
    if let Some(c) = ch {
        for k in H2O + 1..ns {
            c.kg[k] = n[k] * molaire(k);
        }
        // Le fer s'en est alle : le carbone qu'il tenait redevient du charbon.
        if n[nom.fer] < RIEN && c.kg[nom.dissous] > 0.0 {
            c.kg[nom.charbon] += std::mem::take(&mut c.kg[nom.dissous]);
        }
        c.u += du_tas;
        vives.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        vives.truncate(8);
        c.vives = vives;
        c.temperer();
        // Le feu gagne le tas en deux minutes, s'il a de l'air ; il en faut dix pour l'etouffer.
        let air_ = n[O2] * R * air.t / (air.volume.max(1e-9) * BAR);
        if c.t > 900.0 && air_ > 1e-6 {
            c.braise = 1.0;
        } else if c.braise > 0.0 {
            // Un tas tiede n'est pas tiede partout : c'est un coin de braises dans un tas froid, et ce coin dit sa part.
            if combustible(c) && air_ > 1e-6 {
                c.braise = c.braise.max(((c.t - 300.0) / (BRAISES - 300.0)).min(1.0));
            }
            c.braise = if air_ > 0.004 && combustible(c) { (c.braise + dt / 120.0).min(1.0) } else if c.t < 900.0 { (c.braise - dt / 600.0).max(0.0) } else { c.braise };
        }
    }
    chaleur
}

/// L'energie d'une mole de vapeur, depuis l'eau liquide a zero degre (J).
pub fn vapeur_mole(t: f64) -> f64 {
    crate::eau::eau(t).u0 * molaire(H2O)
}

/// Y a-t-il dans ce tas de quoi faire du feu ?
pub fn combustible(c: &Charge) -> bool {
    static T: OnceLock<Vec<usize>> = OnceLock::new();
    let l = T.get_or_init(|| ["carbone", "bois", "soufre", "pyrite", "chalcopyrite", "troilite", "covellite"].map(de).to_vec());
    l.iter().map(|k| c.kg[*k]).sum::<f64>() > 0.01 * c.masse()
}

/// Ce que vaut un metal de cette composition pour l'atelier : la matiere (`matieres`), s'il en est une.
pub fn matiere(kg: &[(usize, f64)]) -> Option<&'static str> {
    let m: f64 = kg.iter().map(|x| x.1).sum();
    let part = |mot: &str| kg.iter().filter(|x| SUBSTANCES[x.0].mot == mot).map(|x| x.1).sum::<f64>() / m.max(1e-12);
    let (fe, c, cu) = (part("fer"), part("carbone_dissous"), part("cuivre"));
    if fe + c > 0.97 {
        return Some(if c < 0.0008 { "fer" } else if c < 0.021 { "acier" } else { "fonte" });
    }
    if cu > 0.7 && part("etain") > 0.03 && cu + part("etain") > 0.97 {
        return Some("bronze");
    }
    if cu > 0.5 && part("zinc") > 0.05 && cu + part("zinc") > 0.97 {
        return Some("laiton");
    }
    // Les aimants : l'alliage de fer, d'aluminium, de nickel et de cobalt ; celui de fer et de neodyme (son peu de bore, neglige).
    if part("aluminium") > 0.05 && part("nickel") > 0.1 && part("cobalt") > 0.03 && fe > 0.3 && fe + c + part("aluminium") + part("nickel") + part("cobalt") + cu > 0.97 {
        return Some("alnico");
    }
    if (0.2..0.45).contains(&part("neodyme")) && fe + c + part("neodyme") > 0.97 {
        return Some("neodyme");
    }
    if part("nickel") > 0.7 && part("chrome") > 0.1 && part("nickel") + part("chrome") > 0.97 {
        return Some("nichrome");
    }
    ["cuivre", "or", "argent", "platine", "aluminium", "zinc", "nickel", "plomb", "etain", "tungstene", "titane", "magnesium", "mercure", "chrome", "cobalt", "molybdene", "manganese", "vanadium", "niobium", "tantale", "antimoine", "lithium", "uranium"].into_iter().find(|s| part(s) > 0.985)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une reaction ecrite sans indices.
    fn a_plat(r: &Reaction) -> String {
        r.ecrite().chars().map(|c| ('₀'..='₉').contains(&c).then(|| char::from_digit(c as u32 - '₀' as u32, 10).unwrap()).unwrap_or(c)).collect()
    }
    fn trouve(ecrite: &str) -> &'static Reaction {
        reactions().iter().find(|r| a_plat(r) == ecrite).unwrap_or_else(|| panic!("{ecrite} : absente"))
    }
    /// La ou l'enthalpie libre change de signe (K).
    fn bascule(r: &Reaction, bas: f64, haut: f64) -> f64 {
        let (mut a, mut b) = (bas, haut);
        let s = r.g(a).signum();
        assert_ne!(s, r.g(b).signum(), "{} ne bascule pas", r.ecrite());
        for _ in 0..60 {
            let m = 0.5 * (a + b);
            if r.g(m).signum() == s { a = m } else { b = m }
        }
        a
    }

    #[test]
    fn les_atomes_se_gardent() {
        let l = reactions();
        println!("{} reactions", l.len());
        for r in l {
            let mut a = [0.0; ELEMENTS.len()];
            for (k, n) in &r.termes {
                fiches()[*k].atomes.iter().for_each(|(e, x)| a[*e] += n * x);
            }
            assert!(a.iter().all(|x| x.abs() < 1e-9), "{}", r.ecrite());
            let m: f64 = r.termes.iter().map(|(k, n)| n * molaire(*k)).sum();
            assert!(m.abs() < 1e-9, "{} : {m}", r.ecrite());
        }
    }

    /// Les temperatures ou la nature change d'avis, telles que les donnent les manuels de metallurgie.
    #[test]
    fn les_bascules_connues() {
        let mut vues = 0;
        for (r, vrai, ecart) in [
            // La cuisson de la chaux sous une atmosphere de CO2 : 895 a 910 degres.
            ("CaCO3 → CaO + CO2", 1173.0, 20.0),
            // Boudouard : le CO l'emporte au-dela de 700 degres.
            ("C + CO2 → 2 CO", 973.0, 15.0),
            ("C + H2O → CO + H2", 947.0, 20.0),
            // Ou le charbon prend l'oxygene : fer 720 degres, etain 610, zinc 950, manganese 1 420, silicium 1 640, magnesium 1 850.
            ("FeO + C → Fe + CO", 995.0, 40.0), ("SnO2 + 2 C → 2 CO + Sn", 885.0, 40.0), ("SnO2 + 2 C → Sn + 2 CO", 885.0, 40.0), ("ZnO + C → Zn + CO", 1220.0, 40.0), ("MnO + C → Mn + CO", 1690.0, 60.0), ("SiO2 + 2 C → Si + 2 CO", 1940.0, 60.0),
            // Le molybdene des 500 degres, le niobium vers 1 270, le vanadium vers 1 400 (les carbures, que la table n'a pas, les
            // prendraient en vrai).
            ("Nb2O5 + 5 C → 2 Nb + 5 CO", 1540.0, 60.0), ("V2O3 + 3 C → 2 V + 3 CO", 1690.0, 60.0), ("MoO3 + 3 C → Mo + 3 CO", 780.0, 60.0),
            // La chaux eteinte rend son eau a 512 degres, le gypse la sienne vers 100.
            ("CaO2H2 → CaO + H2O", 785.0, 25.0),
        ] {
            let Some(x) = reactions().iter().find(|x| a_plat(x) == r) else { continue };
            vues += 1;
            let t = bascule(x, 300.0, 3000.0);
            println!("{r} : {t:.0} K ({vrai:.0})");
            assert!((t - vrai).abs() < ecart, "{r} : {t} au lieu de {vrai}");
        }
        assert!(reactions().iter().any(|x| a_plat(x) == "SiO2 + 2 C → Si + 2 CO"));
        assert!(vues >= 12, "{vues} bascules seulement");
        // Le charbon ne prend pas l'oxygene de l'aluminium a une temperature de fourneau ; celui du cuivre, des qu'il est chaud.
        assert!(trouve("Al2O3 + 3 C → 2 Al + 3 CO").g(2000.0) > 0.0);
        assert!(trouve("Cu2O + C → 2 Cu + CO").g(500.0) < 0.0);
    }

    /// Les chaleurs de reaction, par mole ecrite (kJ).
    #[test]
    fn les_chaleurs_connues() {
        for (r, t, vrai) in [("2 C + O2 → 2 CO", 298.15, -221.1), ("CaCO3 → CaO + CO2", 298.15, 178.8), ("C + CO2 → 2 CO", 298.15, 172.5), ("2 Al + Fe2O3 → Al2O3 + 2 Fe", 298.15, -849.5), ("CO + H2O → CO2 + H2", 298.15, -41.2)] {
            let x = trouve(r);
            let n = x.termes[0].1.abs();
            // `termes` compte pour un le premier reactif.
            let k = (1..=12).map(|k| k as f64).find(|k| x.termes.iter().all(|t| (t.1 * k - (t.1 * k).round()).abs() < 1e-6)).unwrap();
            let h = x.h(t) / 1e3 * k / n;
            assert!((h / vrai - 1.0).abs() < 0.01, "{r} : {h} au lieu de {vrai}");
        }
    }

    /// Un tas fond ou il faut, et garde son energie.
    #[test]
    fn la_fusion_des_alliages() {
        let k = de;
        let fond = |l: &[(&str, f64)], quoi: f64| {
            let g = SUBSTANCES[k(l[0].0)].groupe as usize;
            (300..3200).map(|t| t as f64).find(|t| Charge::de(&l.iter().map(|x| (k(x.0), x.1)).collect::<Vec<_>>(), *t).fonte.part[g] >= quoi).unwrap()
        };
        for (l, vrai, ecart) in [
            (vec![("cuivre", 1.0)], 1358.0, 3.0), (vec![("cuivre", 0.9), ("etain", 0.1)], 1293.0, 8.0), (vec![("cuivre", 0.7), ("zinc", 0.3)], 1228.0, 8.0), (vec![("plomb", 0.37), ("etain", 0.63)], 456.0, 8.0),
            (vec![("fer", 1.0)], 1811.0, 3.0), (vec![("fer", 0.957), ("carbone_dissous", 0.043)], 1426.0, 12.0), (vec![("fer", 0.99), ("carbone_dissous", 0.01)], 1730.0, 25.0),
            (vec![("argent", 0.72), ("cuivre", 0.28)], 1052.0, 8.0), (vec![("sel", 1.0)], 1074.0, 3.0),
        ] {
            let t = fond(&l, 0.98);
            println!("{l:?} : {t} K ({vrai})");
            assert!((t - vrai).abs() <= ecart, "{l:?} : {t} au lieu de {vrai}");
        }
        // Le laitier d'un bas fourneau (fayalite et un peu d'oxyde de fer) coule vers 1 180 degres ; un laitier a la chaux, plus haut.
        let t = fond(&[("fayalite", 0.8), ("wustite", 0.2)], 0.5);
        assert!((1400.0..1500.0).contains(&t), "le laitier de fayalite fond a {t}");
        let mut c = Charge::de(&[(k("cuivre"), 5.0), (k("etain"), 0.5), (k("silice"), 1.0)], 300.0);
        for but in [900.0, 1200.0, 1500.0, 700.0] {
            let (u, _) = c.energie(but);
            c.u = u;
            c.temperer();
            assert!((c.t - but).abs() < 0.2, "{} au lieu de {but}", c.t);
        }
        let (u, m) = (c.u, c.masse());
        let d = c.prend(|_| 0.3);
        assert!((c.u + d.u - u).abs() < 1e-6 * u.abs() && (c.masse() + d.masse() - m).abs() < 1e-12);
        assert!((d.t - 700.0).abs() < 1.0 && (c.t - 700.0).abs() < 1.0);
    }

    /// Du gaz qui brule enferme : la temperature des manuels, et rien ne se perd.
    #[test]
    fn la_flamme_adiabatique() {
        for (gaz, part, vrai, ecart) in [(CO, 2.0, 2660.0, 0.05), (H2, 2.0, 2750.0, 0.06), (CH4, 0.5, 2580.0, 0.06)] {
            // Un volume d'oxygene pour `part` volumes de gaz, dans l'air ; a volume constant.
            let mut g = air(1.0);
            g[gaz] = part * g[O2] / molaire(O2) * molaire(gaz);
            let m = Melange::de(&g);
            let volume = m.nr * 298.15 / BAR;
            let (mut u, mut vapeur) = (m.u(298.15), 0.0);
            let e = |g: &Gaz, vapeur: f64, u: f64| u + g.iter().enumerate().map(|(k, m)| m / molaire(k) * fiches()[k].e0).sum::<f64>() + vapeur / molaire(H2O) * fiches()[H2O].e0;
            let avant = e(&g, vapeur, u);
            let mut t = 298.15;
            for _ in 0..400 {
                reagir(None, &mut Air { gaz: &mut g, vapeur: &mut vapeur, u: &mut u, volume, t }, 0.1, 0.01, true);
                let etat = crate::eau::etat(&Melange::de(&g), vapeur, u, volume, t);
                t = etat.t;
            }
            println!("{} : {t:.0} K", SUBSTANCES[gaz].nom);
            assert!((e(&g, vapeur, u) / avant - 1.0).abs() < 1e-6);
            assert!((t / vrai - 1.0).abs() < ecart, "{} : {t} au lieu de {vrai}", SUBSTANCES[gaz].nom);
        }
    }
}
