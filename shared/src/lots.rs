//! Un lot de matiere : des kilos de vraies substances, dans la main. Sa parure dit sa composition (la cle) et sa masse (en grains
//! de dix grammes) ; une composition que personne n'avait encore vue s'apprend, et le serveur la garde. Ici se dit aussi de quoi
//! sont faits les minerais, les lingots et les autres objets du jeu quand on les jette au four.
use crate::apport as ap;
use crate::blocks as bl;
use crate::items::{self, Id, Stack};
use crate::usa::dits::dit;
use ::science::chimie::{self, Charge};
use ::science::matieres;
use ::science::substances::{self as su, fiches, molaire, Groupe, SUBSTANCES};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock, RwLock};

/// La plus petite masse qu'un lot compte (kg).
pub const GRAIN: f64 = 0.01;
const MASSE: u64 = (1 << 24) - 1;
/// Ce qu'un lot tient au plus (kg).
pub const PLEIN: f64 = MASSE as f64 * GRAIN;
/// Les cles de composition tiennent dans trente-huit bits ; celles des corps purs sont leur rang, plus un.
const CLE: u64 = (1 << 38) - 1;
const PURS: u64 = 256;

/// (le rang d'une substance, sa part de la masse), par rang croissant.
pub type Compo = Vec<(u8, f64)>;

const BEAUCOUP: usize = 20_000;

static REGISTRE: RwLock<BTreeMap<u64, Arc<Compo>>> = RwLock::new(BTreeMap::new());

fn cle(c: &Compo) -> u64 {
    if let [(k, _)] = c[..] {
        return k as u64 + 1;
    }
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for (k, x) in c {
        for o in [*k as u64, (x * 1e6).round() as u64] {
            for i in 0..4 {
                h = (h ^ (o >> (8 * i) & 255)).wrapping_mul(0x0100_0000_01B3);
            }
        }
    }
    let k = (h ^ h >> 38) & CLE;
    if k <= PURS { k + PURS + 1 } else { k }
}

/// Retient cette composition ; rend sa cle.
pub fn apprendre(mut c: Compo) -> u64 {
    // Les traces de moins d'un millionieme vont au reste.
    let total: f64 = c.iter().map(|x| x.1).sum();
    c.retain(|x| x.1 > 1e-6 * total && (x.0 as usize) < SUBSTANCES.len());
    c.sort_by_key(|x| x.0);
    let total: f64 = c.iter().map(|x| x.1).sum();
    if c.is_empty() || !total.is_finite() || total <= 0.0 {
        return 0;
    }
    c.iter_mut().for_each(|x| x.1 /= total);
    if REGISTRE.read().unwrap_or_else(|e| e.into_inner()).len() > BEAUCOUP {
        // Un monde qui en connait deja des milliers les distingue au millieme.
        c.iter_mut().for_each(|x| x.1 = (x.1 * 1e3).round() / 1e3);
        c.retain(|x| x.1 > 0.0);
        let total: f64 = c.iter().map(|x| x.1).sum();
        c.iter_mut().for_each(|x| x.1 /= total);
    }
    let k = cle(&c);
    if k > PURS {
        REGISTRE.write().unwrap_or_else(|e| e.into_inner()).entry(k).or_insert_with(|| Arc::new(c));
    }
    k
}

pub fn cle_de(art: u64) -> u64 {
    art >> 24 & CLE
}
/// Sa masse (kg).
pub fn masse(art: u64) -> f64 {
    (art & MASSE) as f64 * GRAIN
}
/// De quoi il est fait, si l'on le sait.
pub fn compo(art: u64) -> Option<Arc<Compo>> {
    composition(cle_de(art))
}
pub fn composition(k: u64) -> Option<Arc<Compo>> {
    if (1..=PURS).contains(&k) {
        return ((k as usize) <= SUBSTANCES.len()).then(|| Arc::new(vec![((k - 1) as u8, 1.0)]));
    }
    REGISTRE.read().unwrap_or_else(|e| e.into_inner()).get(&k).cloned()
}
/// Des compositions deja apprises ailleurs : le serveur les dit, ou la sauvegarde.
pub fn recevoir(l: Vec<(u64, Compo)>) {
    let mut r = REGISTRE.write().unwrap_or_else(|e| e.into_inner());
    for (k, c) in l {
        if k > PURS && k <= CLE && !c.is_empty() && c.iter().all(|x| (x.0 as usize) < SUBSTANCES.len() && x.1.is_finite() && x.1 > 0.0) {
            r.entry(k).or_insert_with(|| Arc::new(c));
        }
    }
}
/// Combien de compositions sont connues, et lesquelles.
pub fn combien() -> usize {
    REGISTRE.read().unwrap_or_else(|e| e.into_inner()).len()
}
pub fn toutes() -> Vec<(u64, Arc<Compo>)> {
    REGISTRE.read().unwrap_or_else(|e| e.into_inner()).iter().map(|(k, c)| (*k, c.clone())).collect()
}

/// Un lot de cette composition ; la masse s'arrondit au grain du dessous.
pub fn objet(cle: u64, kg: f64) -> Option<Stack> {
    let n = ((kg.min(PLEIN) / GRAIN) + 1e-6).floor() as u64;
    (n > 0 && cle > 0).then(|| Stack { art: cle << 24 | n, ..Stack::new(ap::LOT, 1) })
}
/// Ce tas, en lot ; ce que le grain ne compte pas reste dans `c`.
pub fn du_tas(c: &mut Charge) -> Option<Stack> {
    let m = c.masse();
    let k = apprendre(c.present().map(|(k, x)| (k as u8, x)).collect());
    let st = objet(k, m)?;
    let f = masse(st.art) / m;
    let pris = c.prend(|_| f);
    debug_assert!((pris.masse() - masse(st.art)).abs() < 1e-6 * m);
    Some(st)
}
/// Ces kilos de cette composition, a cette temperature (K). Les metaux d'un lot n'en font qu'un, et d'un seul morceau.
pub fn tas(c: &Compo, kg: f64, t: f64) -> Charge {
    let l: Vec<(usize, f64)> = c.iter().map(|(k, x)| (*k as usize, x * kg)).collect();
    let mut q = Charge::de(&l, t);
    q.bloc = q.metal();
    q.allie = q.bloc > 0.0;
    q
}

fn groupe(k: u8) -> Groupe {
    SUBSTANCES[k as usize].groupe
}
fn metal(k: u8) -> bool {
    matches!(groupe(k), Groupe::Fer | Groupe::Metal)
}

/// La matiere de l'atelier que vaut ce lot, s'il en vaut une (`science::matieres`).
pub fn matiere(c: &Compo) -> Option<u8> {
    let l: Vec<(usize, f64)> = c.iter().map(|x| (x.0 as usize, x.1)).collect();
    if let Some(mot) = chimie::matiere(&l) {
        return matieres::rang(mot);
    }
    let part = |mot: &str| c.iter().filter(|x| SUBSTANCES[x.0 as usize].mot == mot).map(|x| x.1).sum::<f64>();
    let mot = if verre(c) { "verre" } else if part("carbone") > 0.9 { "charbon_bois" } else if part("sulfate_cuivre") > 0.9 { "sulfate_cuivre" } else if part("silice") + part("alumine") > 0.97 && part("alumine") > 0.2 { "porcelaine" } else { return None };
    matieres::rang(mot)
}
fn verre(c: &Compo) -> bool {
    let part = |mots: &[&str]| c.iter().filter(|x| mots.contains(&SUBSTANCES[x.0 as usize].mot)).map(|x| x.1).sum::<f64>();
    part(&["silicate_soude"]) > 0.1 && part(&["silice"]) > 0.2 && part(&["silice", "silicate_soude", "wollastonite", "alumine", "chaux", "magnesie"]) > 0.95
}

/// Comment on l'appelle.
pub fn nommer(c: &Compo) -> String {
    let mot = |k: u8| dit(SUBSTANCES[k as usize].nom, &[]);
    let mut l = c.clone();
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    let Some((k, x)) = l.first().copied() else { return String::new() };
    if let Some(m) = matiere(c).filter(|_| metal(k) || verre(c)) {
        return dit(matieres::matiere(m).nom, &[]);
    }
    if x > 0.985 {
        return mot(k);
    }
    if metal(k) {
        return if x > 0.85 { dit("{} impur", &[&mot(k)]) } else { dit("Alliage : {} et {}", &[&mot(k), &mot(l[1].0)]) };
    }
    // La gangue d'un minerai, la cendre d'un charbon.
    let gangue = |k: u8| matches!(SUBSTANCES[k as usize].mot, "silice" | "alumine" | "chaux" | "magnesie");
    let utile: f64 = l.iter().filter(|y| !gangue(y.0)).map(|y| y.1).sum();
    let silicates: f64 = l.iter().filter(|y| matches!(SUBSTANCES[y.0 as usize].mot, "fayalite" | "wollastonite" | "silicate_soude")).map(|y| y.1).sum();
    if silicates > 0.08 {
        return dit("Laitier", &[]);
    }
    let Some(o) = l.iter().find(|y| !gangue(y.0)) else { return dit("Mélange : {} et {}", &[&mot(k), &mot(l[1].0)]) };
    if o.1 > 0.85 * utile && o.1 > 0.3 {
        return if SUBSTANCES[o.0 as usize].mot == "carbone" { mot(o.0) } else { dit("Minerai : {}", &[&mot(o.0)]) };
    }
    dit("Mélange : {} et {}", &[&mot(k), &mot(l[1].0)])
}

/// Sa couleur : celle de ce qu'il contient le plus, un peu tiree vers le reste.
pub fn couleur(c: &Compo) -> [u8; 3] {
    let p = |x: f64| x * x;
    let s: f64 = c.iter().map(|x| p(x.1)).sum::<f64>().max(1e-12);
    std::array::from_fn(|i| (c.iter().map(|x| p(x.1) * SUBSTANCES[x.0 as usize].couleur[i] as f64).sum::<f64>() / s) as u8)
}

/// Une masse a lire.
pub fn kilos(kg: f64) -> String {
    let s = if kg >= 1000.0 { format!("{:.2} t", kg / 1000.0) } else if kg >= 100.0 { format!("{kg:.0} kg") } else if kg >= 10.0 { format!("{kg:.1} kg") } else { format!("{kg:.2} kg") };
    s.replace('.', ",")
}
fn pour_cent(x: f64) -> String {
    let x = 100.0 * x;
    if x >= 99.95 { "100".into() } else if x >= 10.0 { format!("{x:.1}") } else if x >= 0.1 { format!("{x:.2}") } else { format!("{x:.3}") }.replace('.', ",")
}

/// Ce que dit son info-bulle : ses substances, la plus lourde d'abord ; le nom, puis la formule et la part.
pub fn lignes(c: &Compo) -> Vec<(String, String)> {
    let mut l = c.clone();
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    l.iter().take(7).filter(|x| x.1 > 5e-6).map(|(k, x)| (dit(SUBSTANCES[*k as usize].nom, &[]), format!("({}) {} %", chimie::formule(*k as usize), pour_cent(*x)))).collect()
}
/// Du metal, pour l'essentiel ?
pub fn de_metal(c: &Compo) -> bool {
    c.iter().filter(|x| metal(x.0)).map(|x| x.1).sum::<f64>() > 0.5
}

/// Un neuvieme de metre cube : un lingot.
const LINGOT: f64 = 1.0 / 9.0;

/// Les kilos d'un objet du jeu et de quoi il est fait, si le four sait qu'en faire. Un minerai brut contient de quoi faire un
/// lingot, avec sa gangue de quartz.
pub fn brut(id: Id) -> Option<(f64, Arc<Compo>)> {
    static T: OnceLock<HashMap<Id, (f64, Arc<Compo>)>> = OnceLock::new();
    let t = T.get_or_init(tous_les_bruts);
    if let Some(x) = t.get(&id) {
        return Some(x.clone());
    }
    let b = bl::is_block_item(id).then_some(id as bl::B)?;
    let kg = if crate::woods::is_log(b) { 600.0 } else if crate::woods::is_planks(b) { 150.0 } else { return None };
    Some((kg, composition(su::de("bois") as u64 + 1)?))
}

fn tous_les_bruts() -> HashMap<Id, (f64, Arc<Compo>)> {
    let mut t = HashMap::new();
    let mut met = |id: Id, kg: f64, l: &[(&str, f64)]| {
        let k = apprendre(l.iter().map(|(m, x)| (su::de(m) as u8, *x)).collect());
        t.insert(id, (kg, composition(k).unwrap()));
    };
    for (id, mot) in [
        (items::IRON_INGOT, "fer"), (items::COPPER_INGOT, "cuivre"), (items::GOLD_INGOT, "or"), (ap::LINGOT_ARGENT, "argent"), (ap::LINGOT_ETAIN, "etain"), (ap::LINGOT_PLOMB, "plomb"),
        (ap::LINGOT_ZINC, "zinc"), (ap::LINGOT_NICKEL, "nickel"), (ap::LINGOT_COBALT, "cobalt"), (ap::LINGOT_CHROME, "chrome"), (ap::LINGOT_PLATINE, "platine"), (ap::LINGOT_TITANE, "titane"),
        (ap::LINGOT_ALUMINIUM, "aluminium"), (ap::LINGOT_TUNGSTENE, "tungstene"), (ap::LINGOT_MANGANESE, "manganese"),
    ] {
        met(id, su::substance(su::de(mot)).densite * LINGOT, &[(mot, 1.0)]);
    }
    // Un minerai : ses substances utiles, le metal qu'on en tire, et sa gangue.
    let part = |mot: &str, metal: &str| {
        let e = fiches()[su::de(metal)].atomes[0].0;
        fiches()[su::de(mot)].atomes.iter().filter(|a| a.0 == e).map(|a| a.1).sum::<f64>() * molaire(su::de(metal)) / molaire(su::de(mot))
    };
    for (id, metal, utile, gangue) in [
        (items::RAW_IRON, "fer", vec![("hematite", 1.0)], vec![("silice", 0.10), ("alumine", 0.03)]),
        (items::RAW_COPPER, "cuivre", vec![("malachite", 1.0)], vec![("silice", 0.12)]),
        (items::RAW_GOLD, "or", vec![("or", 1.0)], vec![("silice", 0.30)]),
        (ap::ARGENT_BRUT, "argent", vec![("argentite", 1.0)], vec![("silice", 0.15)]),
        (ap::ETAIN_BRUT, "etain", vec![("cassiterite", 1.0)], vec![("silice", 0.12)]),
        // La galene tient presque toujours un peu d'argent.
        (ap::PLOMB_BRUT, "plomb", vec![("galene", 0.998), ("argentite", 0.002)], vec![("silice", 0.08)]),
        (ap::ZINC_BRUT, "zinc", vec![("blende", 1.0)], vec![("silice", 0.10)]),
        (ap::NICKEL_BRUT, "nickel", vec![("millerite", 1.0)], vec![("silice", 0.15)]),
        (ap::COBALT_BRUT, "cobalt", vec![("oxyde_cobalt", 1.0)], vec![("silice", 0.15)]),
        (ap::CHROME_BRUT, "chrome", vec![("oxyde_chrome", 0.68), ("wustite", 0.32)], vec![("magnesie", 0.08)]),
        (ap::TITANE_BRUT, "titane", vec![("rutile", 1.0)], vec![("silice", 0.08)]),
        (ap::TUNGSTENE_BRUT, "tungstene", vec![("oxyde_tungstene", 1.0)], vec![("silice", 0.15)]),
        (ap::MANGANESE_BRUT, "manganese", vec![("pyrolusite", 1.0)], vec![("silice", 0.10)]),
    ] {
        let teneur: f64 = utile.iter().map(|(m, x)| x * part(m, metal)).sum();
        let kg = su::substance(su::de(metal)).densite * LINGOT / teneur;
        let g: f64 = gangue.iter().map(|x| x.1).sum();
        let l: Vec<(&str, f64)> = utile.iter().map(|(m, x)| (*m, x * (1.0 - g))).chain(gangue.iter().copied()).collect();
        met(id, kg / (1.0 - g), &l);
    }
    met(items::CHARCOAL, 400.0 * LINGOT, &[("carbone", 0.95), ("chaux", 0.02), ("silice", 0.03)]);
    met(items::COAL, 1350.0 * LINGOT, &[("carbone", 0.85), ("silice", 0.08), ("alumine", 0.05), ("pyrite", 0.02)]);
    met(ap::GRAPHITE, 2200.0 * LINGOT, &[("carbone", 1.0)]);
    met(ap::MAGNESITE, 3010.0 * LINGOT, &[("magnesite", 1.0)]);
    met(ap::CINABRE, 8100.0 * LINGOT, &[("cinabre", 1.0)]);
    met(ap::KAOLIN, 2600.0 * LINGOT, &[("silice", 0.54), ("alumine", 0.46)]);
    met(ap::SEL, 2170.0 * LINGOT, &[("sel", 1.0)]);
    met(ap::BAUXITE as Id, 2000.0, &[("gibbsite", 0.80), ("goethite", 0.13), ("silice", 0.05), ("rutile", 0.02)]);
    met(bl::SAND as Id, 1600.0, &[("silice", 1.0)]);
    met(ap::GYPSE as Id, 2320.0, &[("gypse", 1.0)]);
    // Les elements et les mineraux du monde : dix litres de chacun, quand une substance a sa formule.
    let formules: HashMap<Vec<(usize, u32)>, usize> = (0..SUBSTANCES.len()).rev().filter(|k| *k > su::H2O && SUBSTANCES[*k].mot != "carbone_dissous").map(|k| (proportions(fiches()[k].atomes.clone()), k)).collect();
    let mut sur = |id: Id, f: &str| {
        let Some(k) = atomes(f).and_then(|a| formules.get(&proportions(a))) else { return };
        t.entry(id).or_insert_with(|| (SUBSTANCES[*k].densite * 0.01, Arc::new(vec![(*k as u8, 1.0)])));
    };
    for e in crate::planete::elements::tous() {
        sur(crate::planete::elements::objet(e.z), e.symbole);
    }
    for (k, m) in crate::planete::mineraux::tous().iter().enumerate() {
        sur(crate::planete::mineraux::objet(k), m.formule);
    }
    t
}

/// Les atomes d'une formule de mineralogiste : des indices, des parentheses, « ·5H₂O ». Rien si l'on y lit autre chose.
fn atomes(f: &str) -> Option<Vec<(usize, f64)>> {
    fn groupe(c: &[char], i: &mut usize) -> Option<Vec<(usize, f64)>> {
        let nombre = |i: &mut usize| {
            let mut n = 0u32;
            while let Some(d) = c.get(*i).and_then(|x| if ('₀'..='₉').contains(x) { Some(*x as u32 - '₀' as u32) } else { x.to_digit(10) }) {
                n = n * 10 + d;
                *i += 1;
            }
            if n == 0 { 1.0 } else { n as f64 }
        };
        let mut l = Vec::new();
        while let Some(x) = c.get(*i) {
            match x {
                '(' => {
                    *i += 1;
                    let dedans = groupe(c, i)?;
                    if c.get(*i) != Some(&')') {
                        return None;
                    }
                    *i += 1;
                    let n = nombre(i);
                    l.extend(dedans.into_iter().map(|a| (a.0, a.1 * n)));
                }
                ')' => break,
                '·' | '•' => {
                    *i += 1;
                    let n = nombre(i);
                    let reste = groupe(c, i)?;
                    l.extend(reste.into_iter().map(|a| (a.0, a.1 * n)));
                }
                'A'..='Z' => {
                    let mut s = x.to_string();
                    *i += 1;
                    while let Some(y) = c.get(*i).filter(|y| y.is_ascii_lowercase()) {
                        s.push(*y);
                        *i += 1;
                    }
                    let e = su::ELEMENTS.iter().position(|e| e.0 == s)?;
                    l.push((e, nombre(i)));
                }
                _ => return None,
            }
        }
        Some(l)
    }
    let c: Vec<char> = f.chars().collect();
    let mut i = 0;
    let l = groupe(&c, &mut i)?;
    (i == c.len() && !l.is_empty()).then_some(l)
}
/// Les memes atomes, en milliemes du tout : NaCl et Na2Cl2 se valent.
fn proportions(l: Vec<(usize, f64)>) -> Vec<(usize, u32)> {
    let mut m: BTreeMap<usize, f64> = BTreeMap::new();
    l.iter().for_each(|x| *m.entry(x.0).or_default() += x.1);
    let s: f64 = m.values().sum();
    m.into_iter().map(|(e, n)| (e, (n / s * 1000.0).round() as u32)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_lot_garde_sa_matiere() {
        let mut c = Charge::de(&[(su::de("cuivre"), 90.123_456), (su::de("etain"), 10.0)], 900.0);
        let total = c.masse();
        let st = du_tas(&mut c).unwrap();
        assert!((masse(st.art) + c.masse() - total).abs() < 1e-9 && c.masse() < GRAIN);
        let q = tas(&compo(st.art).unwrap(), masse(st.art), 290.0);
        assert!((q.kg[su::de("etain")] / q.masse() - 10.0 / total).abs() < 1e-6 && (q.masse() - masse(st.art)).abs() < 1e-9);
        assert_eq!((nommer(&compo(st.art).unwrap()), kilos(masse(st.art))), ("Bronze".into(), "100 kg".into()));
        assert_eq!(matiere(&compo(st.art).unwrap()), matieres::rang("bronze"));
        assert_eq!(st.art & crate::mizu::WET, 0);
        assert!(lignes(&compo(st.art).unwrap())[0].0 == "Cuivre");
        // Un corps pur se connait sans l'avoir appris.
        let fer = objet(su::de("fer") as u64 + 1, 12.5).unwrap();
        assert!(cle_de(fer.art) <= PURS && nommer(&compo(fer.art).unwrap()) == "Fer" && kilos(masse(fer.art)) == "12,5 kg");
    }

    #[test]
    fn chaque_minerai_a_sa_formule() {
        let c = |id: Id| brut(id).unwrap_or_else(|| panic!("{}", items::name(id)));
        // Un fer brut : de quoi faire un lingot de 875 kilos.
        let (kg, l) = c(items::RAW_IRON);
        let fe: f64 = l.iter().filter(|x| SUBSTANCES[x.0 as usize].mot == "hematite").map(|x| x.1 * kg * 0.6994).sum();
        assert!((fe - 874.9).abs() < 2.0, "{fe}");
        assert_eq!(nommer(&l), "Minerai : Hématite");
        assert_eq!(nommer(&c(items::CHARCOAL).1), "Charbon");
        for (mot, s) in [("malachite", "malachite"), ("cassiterite", "cassiterite"), ("cryolite", "cryolithe"), ("gibbsite", "gibbsite"), ("halite", "sel"), ("sphalerite", "blende"), ("calcite", "calcaire")] {
            let r = crate::planete::mineraux::rang(mot).unwrap();
            assert_eq!(SUBSTANCES[c(crate::planete::mineraux::objet(r)).1[0].0 as usize].mot, s);
        }
        assert!(brut(items::LEATHER).is_none());
        assert!(crate::woods::is_log(bl::LOG) && brut(bl::LOG as Id).is_some());
        let n = crate::planete::mineraux::tous().iter().enumerate().filter(|(k, _)| brut(crate::planete::mineraux::objet(*k)).is_some()).count();
        println!("{n} mineraux se reconnaissent a leur formule");
        assert!(n > 40);
        // Et chaque metal en lingot vaut sa matiere a l'atelier.
        for (id, mot) in [(items::IRON_INGOT, "fer"), (items::COPPER_INGOT, "cuivre"), (ap::LINGOT_PLOMB, "plomb"), (ap::LINGOT_ALUMINIUM, "aluminium")] {
            assert_eq!(matiere(&c(id).1), matieres::rang(mot));
        }
    }
}
