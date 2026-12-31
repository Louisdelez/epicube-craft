//! Un lot de matiere : des kilos de vraies substances, dans la main. Sa parure dit sa composition (la cle) et sa masse (en grains
//! de dix grammes) ; une composition que personne n'avait encore vue s'apprend, et le serveur la garde. Ici se dit aussi de quoi
//! sont faits les minerais, les lingots et les autres objets du jeu quand on les jette au four.
use crate::apport as ap;
use crate::blocks as bl;
use crate::items::{self, Id, Stack};
use crate::usa::dits::dit;
use ::science::chimie::{self, Charge};
use ::science::matieres;
use ::science::substances::{self as su, fiches, Groupe, SUBSTANCES};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, RwLock};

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
pub fn metal(k: u8) -> bool {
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
/// Ce lot est-il de cette matiere de l'atelier ? Le silicium se dope ensuite, dans un sens ou dans l'autre ; une ferrite est faite
/// d'oxydes de fer.
pub fn convient(c: &Compo, m: u8) -> bool {
    let part = |mots: &[&str]| c.iter().filter(|x| mots.contains(&SUBSTANCES[x.0 as usize].mot)).map(|x| x.1).sum::<f64>();
    matiere(c) == Some(m)
        || match matieres::matiere(m).mot {
            "silicium_n" | "silicium_p" | "silicium_n_moyen" | "silicium_p_moyen" | "silicium_n_leger" | "silicium_p_leger" => part(&["silicium"]) > 0.985,
            // La silice fondue des isolants, un cristal de galene.
            "silice" => part(&["silice"]) > 0.97,
            "galene" => part(&["galene"]) > 0.9,
            // La ferrite des antennes : du manganese, du nickel ou du zinc avec le fer.
            "ferrite_douce" => part(&["magnetite", "hematite", "oxyde_manganese", "oxyde_nickel", "oxyde_zinc"]) > 0.85 && part(&["oxyde_manganese", "oxyde_nickel", "oxyde_zinc"]) > 0.12,
            "ferrite" => part(&["magnetite", "hematite", "oxyde_manganese", "oxyde_nickel", "oxyde_zinc"]) > 0.85,
            "charbon" | "charbon_grains" => part(&["carbone"]) > 0.8,
            "graphite" => part(&["carbone"]) > 0.985,
            _ => false,
        }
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
    let s = if kg >= 1000.0 { format!("{:.2} t", kg / 1000.0) } else if kg >= 100.0 { format!("{kg:.0} kg") } else if kg >= 10.0 { format!("{kg:.1} kg") } else if kg >= 1.0 { format!("{kg:.2} kg") } else { format!("{:.0} g", kg * 1000.0) };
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

/// Les kilos d'un objet du jeu et de quoi il est fait, si l'on connait sa matiere (voir `pesee`). Ce qui n'en est qu'un peu (le
/// cuir d'une poignee) compte pour du bois.
pub fn brut(id: Id) -> Option<(f64, Arc<Compo>)> {
    let f = crate::pesee::fiche(id)?;
    let connu: f64 = f.de.iter().map(|x| x.1).sum();
    if connu < 0.9 * f.kg || f.kg <= 0.0 {
        return None;
    }
    let bois = su::de("bois") as u8;
    let mut c: Compo = f.de.iter().map(|(k, x)| (*k, x / f.kg)).collect();
    let reste = 1.0 - connu / f.kg;
    if reste > 1e-6 {
        match c.iter_mut().find(|x| x.0 == bois) {
            Some(x) => x.1 += reste,
            None => c.push((bois, reste)),
        }
        c.sort_by_key(|x| x.0);
    }
    Some((f.kg, Arc::new(c)))
}
/// Se jette-t-il au four d'un simple clic ? Une matiere premiere, oui ; un objet fini, un pan de roche, seulement si l'on
/// insiste (accroupi), et la roche jamais.
pub fn au_four(id: Id, insiste: bool) -> bool {
    let premiere = crate::modeles::de(id).is_none() || crate::pesee::METAUX.iter().any(|m| m.0 == id || m.1 as Id == id) || bl::is_block_item(id) && crate::woods::is_planks(id as bl::B);
    let roche = bl::is_block_item(id) && brut(id).is_some_and(|(_, c)| {
        let part = |mot: &str| c.iter().filter(|x| SUBSTANCES[x.0 as usize].mot == mot).map(|x| x.1).sum::<f64>();
        part("silice") > 0.4 && part("alumine") > 0.1 && part("silice") + part("alumine") > 0.55
    });
    let braise = matches!(id, crate::items::COAL | crate::items::CHARCOAL) || id == bl::COAL_BLOCK as Id;
    !roche && (premiere || insiste || braise)
}

/// Ce que cette chose verse dans un foyer : ses kilos, et de quoi. Une chute de bois brule comme sa planche.
pub fn se_jette(st: &Stack, insiste: bool) -> Option<(f64, Arc<Compo>)> {
    if st.id == crate::apport::LOT {
        return compo(st.art).map(|c| (masse(st.art), c));
    }
    let (id, kg) = crate::sortes::chute(st).map_or((st.id, None), |(id, kg)| (id, Some(kg)));
    brut(id).filter(|_| au_four(id, insiste)).map(|(un, c)| (kg.unwrap_or(un), c))
}

/// Les objets du tableau des elements et du monde des mineraux dont une substance a la formule.
pub(crate) fn par_formule() -> Vec<(Id, usize)> {
    let formules: HashMap<Vec<(usize, u32)>, usize> = (0..SUBSTANCES.len()).rev().filter(|k| *k > su::H2O && SUBSTANCES[*k].mot != "carbone_dissous").map(|k| (proportions(fiches()[k].atomes.clone()), k)).collect();
    let sur = |f: &str| atomes(f).and_then(|a| formules.get(&proportions(a)).copied());
    let e = crate::planete::elements::tous().iter().filter_map(|e| Some((crate::planete::elements::objet(e.z), sur(e.symbole)?)));
    let m = crate::planete::mineraux::tous().iter().enumerate().filter_map(|(k, m)| Some((crate::planete::mineraux::objet(k), sur(m.formule)?)));
    e.chain(m).collect()
}

/// Ce que le marteau tire d'un lot (ou d'un metal natif), et ce qui reste : le metal en lingots, sa scorie chassee sous les
/// coups ; l'acier dur en eclats de tamahagane ; le verre en vitres, le charbon en sacs, le mercure en fioles. La fonte casse,
/// un alliage n'a pas de lingot : ils vont tels quels a l'atelier.
pub fn forger(s: &Stack) -> Option<(Stack, Option<Stack>)> {
    let natif = [items::RAW_GOLD, ap::PLATINE_BRUT, ap::CUIVRE_NATIF as Id, ap::OR_FILON as Id].contains(&s.id);
    let (kg, c) = if s.id == ap::LOT { (masse(s.art), compo(s.art)?) } else if natif { brut(s.id)? } else { return None };
    let tire = |id: Id, kg: f64, reste: &Compo| {
        let un = crate::pesee::fiche(id)?.kg;
        let n = ((kg + 1e-6) / un).floor().min(items::max_stack(id) as f64);
        if n < 1.0 {
            return None;
        }
        let garde = kg - n * un;
        Some((Stack::new(id, n as u8), if garde < GRAIN { None } else { objet(apprendre(reste.clone()), garde) }))
    };
    let part = |mot: &str| c.iter().filter(|x| SUBSTANCES[x.0 as usize].mot == mot).map(|x| x.1).sum::<f64>();
    if verre(&c) {
        return tire(bl::GLASS as Id, kg, &c);
    }
    if part("carbone") > 0.85 {
        return tire(if part("carbone") > 0.985 { ap::GRAPHITE } else { items::CHARCOAL }, kg, &c);
    }
    let m: Compo = c.iter().filter(|x| metal(x.0)).copied().collect();
    let en_metal: f64 = m.iter().map(|x| x.1).sum();
    if en_metal < 0.6 {
        return None;
    }
    let m: Compo = m.into_iter().map(|x| (x.0, x.1 / en_metal)).collect();
    let part = |mot: &str| m.iter().filter(|x| SUBSTANCES[x.0 as usize].mot == mot).map(|x| x.1).sum::<f64>();
    let (fer, carbone) = (part("fer"), part("carbone_dissous"));
    if fer + carbone > 0.97 {
        return match carbone {
            x if x < 0.005 => tire(items::IRON_INGOT, kg * en_metal, &m),
            x if x < 0.021 => tire(items::TAMA_SHARD, kg * en_metal, &m),
            _ => None,
        };
    }
    if part("mercure") > 0.985 {
        return tire(ap::MERCURE, kg * en_metal, &m);
    }
    let (id, _, _) = crate::pesee::METAUX.iter().find(|x| part(x.2) > 0.985)?;
    tire(*id, kg * en_metal, &m)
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
        // Un fer brut : les trois cents kilos de fer d'un metre cube de riche filon.
        let (kg, l) = c(items::RAW_IRON);
        let fe: f64 = l.iter().filter(|x| SUBSTANCES[x.0 as usize].mot == "hematite").map(|x| x.1 * kg * 0.6994).sum();
        assert!((fe - 300.0).abs() < 1.0, "{fe}");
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
