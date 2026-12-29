//! Le vrai courant dans le jeu : ce que chaque bloc est pour le noyau scientifique (la caisse `science`), les pieces libres
//! qu'on dessine a l'atelier, et ce qu'elles coutent. Aucune regle de jeu ici ne dit ce que fait une piece : le noyau le calcule
//! de sa forme et de ses matieres. Le mode d'emploi est dans docs/plan-science/01-noyau.md.
use crate::apport as ap;
use crate::blocks::{self, B, *};
use crate::items::{self, Id};
use crate::signal::{self as sg, add, facing4, facing6, Get, DIRS4, DIRS6, P3};
pub use ::science::analyse::Analyse;
pub use ::science::machine::{Bloc, Evenement, Machine, Milieu, Posee, Reprise, Role};
pub use ::science::plan::Plan;
pub use ::science::{analyse, chimie, eau, exemples, flotte, fluides, geometrie, machine, matieres, plan, substances, unites};

/// Une piece libre : un bloc d'un metre dont chaque case de 6,25 cm a sa matiere. Sa parure est la cle de son plan et son
/// orientation (cinq bits) ; sa meta, la lumiere qu'elle donne (quatre bits), et `FINE` si l'on passe au travers.
pub const FINE: u8 = 16;

/// La parure d'une piece : la cle de son plan, son orientation (de 0 a 23).
pub fn parure(cle: u64, tour: u8) -> u64 {
    cle & !31 | tour as u64 % 24
}
pub fn cle_de(art: u64) -> u64 {
    art & !31
}
pub fn tour_de(art: u64) -> u8 {
    (art & 31) as u8 % 24
}
/// La cle d'un plan dans le jeu : celle du noyau, sans les bits de l'orientation ni celui de l'eau.
pub fn cle(p: &Plan) -> u64 {
    match p.cle() & !31 & !crate::mizu::WET {
        0 => 32,
        k => k,
    }
}

/// Une piece dont moins d'un quart est plein se traverse.
pub fn meta(p: &Plan) -> u8 {
    if p.cases.iter().filter(|c| **c != 0).count() * 4 < plan::CASES { FINE } else { 0 }
}

/// Une batterie : douze volts, soixante amperes-heures. Sa parure compte les kilojoules deja donnes.
pub const BATTERIE_VOLTS: f64 = 12.0;
pub const BATTERIE_KJ: u64 = 2592;
/// Ce qu'elle oppose elle-meme au courant : une batterie de voiture donne plusieurs centaines d'amperes en court-circuit.
pub const BATTERIE_OHMS: f64 = 0.008;
/// Un panneau solaire d'un metre carre : vingt volts a vide, cent cinquante watts en plein soleil.
pub const PANNEAU_VOLTS: f64 = 20.0;
pub const PANNEAU_WATTS: f64 = 150.0;

/// Un bloc de metal conduit par toutes ses faces.
pub fn masse(b: B) -> bool {
    matches!(b, IRON_BLOCK | GOLD_BLOCK | COPPER_BLOCK) || (ap::BLOC_ARGENT..=ap::BLOC_TERRES_RARES).contains(&b) || crate::copper::is_rod(b) || (crate::copper::of(b).is_some() && matches!(blocks::shape(b), Shape::Cube) && !crate::copper::is_bulb(b))
}

/// Ce qui se manoeuvre : un levier, un bouton, une dalle, un crochet... Baisse ou frappe, il ferme un contact, et pousse ce
/// qu'il touche.
pub fn contact(b: B) -> bool {
    matches!(b, LEVER | HOOK | DETECTOR_RAIL | TRAPPED_CHEST | KENDAI | TARGET | ap::TELEGRAPHE_PORTAILS | ap::HORLOGE_CLOCHER | crate::chikuonki::CHIKUONKI) || b == crate::kensa::KENSA || is_button(b) || is_plate(b) || crate::sasayaki::is_sensor(b)
}

/// Un mecanisme qui prend du courant : sa resistance (ohms), et la puissance qu'il lui faut (W).
pub fn recepteur(b: B) -> Option<(f64, f64)> {
    Some(match b {
        LAMP => (2.4, 12.0),
        SIGTORCH => (144.0, 0.2),
        PISTON | STICKY_PISTON => (1.0, 30.0),
        POWERED_RAIL | ACTIVATOR_RAIL => (6.0, 5.0),
        DROPPER | DISPENSER | ARTISAN | EXPLOSIVE | HOPPER | NOTE | ap::AUTOMATE_FIGURE => (24.0, 1.5),
        _ if crate::copper::is_bulb(b) => (6.0, 5.0),
        _ if matches!(shape(b), Shape::Door | Shape::Trapdoor | Shape::Gate) => (12.0, 3.0),
        _ if crate::bonsho::est(b) || crate::woods::is_shelf(b) || crate::dokuro::is(b) || crate::meirei::is(b) || b == crate::hinagata::HINAGATA || (b == crate::kensa::KENSA) => (24.0, 1.5),
        _ => return None,
    })
}

/// Ce dont un circuit part : un fil, une piece, une source, un relais.
pub fn actif(b: B) -> bool {
    matches!(b, WIRE | VOLT_BLOCK | SUNDIAL | REPEATER | COMPARATOR | ap::PIECE)
}
/// Ce qui peut donner du courant.
pub fn source(b: B) -> bool {
    matches!(b, VOLT_BLOCK | SUNDIAL | ap::PIECE)
}
/// Tout ce qui compte pour un circuit.
pub fn electrique(b: B) -> bool {
    actif(b) || contact(b) || recepteur(b).is_some() || masse(b)
}

/// Les autres cases d'un mecanisme : l'autre moitie d'une porte, les rails du meme troncon.
pub fn lieux(get: Get, p: P3) -> Vec<P3> {
    let (b, m) = get(p);
    let mut l = vec![p];
    if shape(b) == Shape::Door {
        let q = add(p, if m & DOOR_UPPER != 0 { [0, -1, 0] } else { [0, 1, 0] });
        if get(q).0 == b {
            l.push(q);
        }
    } else if matches!(b, POWERED_RAIL | ACTIVATOR_RAIL) {
        let mut vus = std::collections::HashSet::from([p]);
        let mut k = 0;
        while k < l.len() && l.len() < 512 {
            for d in DIRS4 {
                for dy in -1..=1 {
                    let q = [l[k][0] + d[0], l[k][1] + dy, l[k][2] + d[2]];
                    if get(q).0 == b && vus.insert(q) {
                        l.push(q);
                    }
                }
            }
            k += 1;
        }
    }
    l.sort();
    l
}

fn face(d: P3) -> usize {
    geometrie::face_de(d)
}

/// Ce que le bloc en `p` est pour le courant (une piece : rien, elle a son plan ; un mecanisme de plusieurs cases : dit par la
/// premiere).
pub fn role(get: Get, p: P3) -> Option<Role> {
    let (b, m) = get(p);
    Some(match b {
        ap::PIECE => return None,
        WIRE => Role::Fil { vers: sg::wire_neighbors(get, p).into_iter().filter(|q| q[1] != p[1]).collect() },
        VOLT_BLOCK => Role::Source { plus: face(facing6(m)), tension: BATTERIE_VOLTS, resistance: BATTERIE_OHMS },
        SUNDIAL => Role::Source { plus: face(facing4(m)), tension: PANNEAU_VOLTS, resistance: 1e9 },
        REPEATER | COMPARATOR => Role::Relais { avant: face(facing4(m)), repos: b == COMPARATOR },
        _ if contact(b) => Role::Contact { ferme: actionne(b, m) },
        _ if masse(b) => Role::Masse,
        _ => {
            let (r, _) = recepteur(b)?;
            let l = lieux(get, p);
            if l[0] != p {
                return None;
            }
            Role::Recepteur { resistance: if shape(b) == Shape::Door { r } else { r / l.len() as f64 }, lieux: l }
        }
    })
}

/// Un contact est-il ferme ?
pub fn actionne(b: B, m: u8) -> bool {
    let get = |_: P3| (b, m);
    DIRS6.iter().any(|d| sg::emit_to(&get, [0; 3], *d) > 0)
}

/// De quoi est faite chaque matiere : l'objet, et le volume qu'un seul en donne (m3). Neuf lingots font un bloc.
pub fn fourniture(matiere: u8) -> Option<(Id, f64)> {
    let lingot = 1.0 / 9.0;
    let element = |s: &str| crate::planete::elements::du_symbole(s).map(crate::planete::elements::objet);
    Some(match matieres::matiere(matiere).mot {
        "air" | "vide" => return None,
        "fer" | "acier" | "fonte" | "ferrite" => (items::IRON_INGOT, lingot),
        "alnico" => (ap::LINGOT_COBALT, lingot),
        "cuivre" => (items::COPPER_INGOT, lingot),
        "bronze" | "laiton" => (items::COPPER_INGOT, lingot * 1.4),
        "or" => (items::GOLD_INGOT, lingot),
        "argent" => (ap::LINGOT_ARGENT, lingot),
        "aluminium" => (ap::LINGOT_ALUMINIUM, lingot),
        "zinc" => (ap::LINGOT_ZINC, lingot),
        "nickel" => (ap::LINGOT_NICKEL, lingot),
        "nichrome" => (ap::LINGOT_CHROME, lingot),
        "plomb" => (ap::LINGOT_PLOMB, lingot),
        "etain" => (ap::LINGOT_ETAIN, lingot),
        "tungstene" => (ap::LINGOT_TUNGSTENE, lingot),
        "titane" => (ap::LINGOT_TITANE, lingot),
        "platine" => (ap::LINGOT_PLATINE, lingot),
        "neodyme" => (ap::LINGOT_TERRES_RARES, lingot),
        "magnesium" => (element("Mg")?, lingot),
        "silicium_n" | "silicium_p" => (element("Si")?, lingot),
        "graphite" => (ap::GRAPHITE, lingot),
        "chene" | "pin" => (crate::craft::ANY_PLANKS, 1.0),
        "verre" => (GLASS as Id, 1.0),
        "porcelaine" => (ap::KAOLIN, 0.25),
        "brique" => (BRICK as Id, 1.0),
        "granite" => (STONE as Id, 1.0),
        "caoutchouc" => (ap::ASPHALTE, 0.25),
        "coton" => (WOOL as Id, 1.0),
        "papier" => (items::WASHI, 0.05),
        "cuir" => (items::LEATHER, 0.05),
        "charbon" => (items::COAL, lingot),
        "charbon_bois" => (items::CHARCOAL, lingot),
        "cire" => (items::MITSURO, 0.25),
        "glace" => (ICE as Id, 1.0),
        "eau" | "eau_salee" | "acide" | "sulfate_cuivre" => (items::WATER_BUCKET, 1.0),
        _ => return None,
    })
}

/// Le volume de chaque matiere dans une piece de ce plan (m3) ; un fil, une feuille ne remplissent qu'un peu leur case.
pub fn volumes(p: &Plan) -> Vec<(u8, f64)> {
    let mut v: Vec<(u8, f64)> = Vec::new();
    for c in p.cases.iter().filter_map(|c| p.corps.get((*c as usize).checked_sub(1)?)) {
        let x = c.volume() * plan::H.powi(3);
        match v.iter_mut().find(|y| y.0 == c.matiere) {
            Some(y) => y.1 += x,
            None => v.push((c.matiere, x)),
        }
    }
    v
}

/// Ce que coutent `n` pieces de ce plan : les objets et leur nombre.
pub fn cout(p: &Plan, n: u32) -> Vec<(Id, u32)> {
    en_objets(volumes(p).into_iter().map(|(m, x)| (m, x * n as f64)))
}
fn en_objets(l: impl Iterator<Item = (u8, f64)>) -> Vec<(Id, u32)> {
    let mut v: Vec<(Id, f64)> = Vec::new();
    for (m, x) in l {
        if let Some((id, par)) = fourniture(m) {
            match v.iter_mut().find(|y| y.0 == id) {
                Some(y) => y.1 += x / par,
                None => v.push((id, x / par)),
            }
        }
    }
    v.into_iter().map(|(id, x)| (id, (x - 1e-6).ceil().max(1.0) as u32)).collect()
}

/// Cet objet convient-il ? Une famille (les planches) prend les siens.
pub fn convient(voulu: Id, id: Id) -> bool {
    if (60000..70000).contains(&voulu) { crate::craft::fits(voulu, id) } else { voulu == id }
}

/// Paie `n` pieces de ce plan : d'abord les lots de matiere qui conviennent, au kilo ; puis des objets entiers. S'il en manque,
/// rien n'est pris, et l'on dit quoi : chaque objet, et combien.
pub fn payer(inv: &mut [Option<items::Stack>], p: &Plan, n: u32) -> Result<(), Vec<(Id, u32)>> {
    let mut neuf = inv.to_vec();
    let mut reste = Vec::new();
    for (m, x) in volumes(p) {
        let densite = matieres::matiere(m).densite;
        let mut kg = x * n as f64 * densite;
        for s in &mut neuf {
            let Some(st) = s.filter(|s| s.id == ap::LOT && kg > 0.0) else { continue };
            if !crate::lots::compo(st.art).is_some_and(|c| crate::lots::matiere(&c) == Some(m)) {
                continue;
            }
            let pris = kg.min(crate::lots::masse(st.art));
            kg -= pris;
            *s = crate::lots::objet(crate::lots::cle_de(st.art), crate::lots::masse(st.art) - pris);
        }
        if kg > crate::lots::GRAIN {
            reste.push((m, kg / densite));
        }
    }
    let mut manque = Vec::new();
    for (i, mut k) in en_objets(reste.into_iter()) {
        for s in &mut neuf {
            let Some(st) = s.filter(|s| k > 0 && convient(i, s.id)) else { continue };
            let pris = k.min(st.n as u32);
            k -= pris;
            *s = (st.n as u32 > pris).then(|| items::Stack { n: st.n - pris as u8, ..st });
        }
        if k > 0 {
            manque.push((i, k));
        }
    }
    if manque.is_empty() {
        inv.copy_from_slice(&neuf);
        Ok(())
    } else {
        Err(manque)
    }
}

/// Les plans tout faits, avec leur cle.
pub fn modeles() -> &'static Vec<(u64, Plan)> {
    static T: std::sync::OnceLock<Vec<(u64, Plan)>> = std::sync::OnceLock::new();
    T.get_or_init(|| exemples::tous().into_iter().map(|p| (cle(&p), p)).collect())
}

/// Ce que l'atelier fabrique : la piece de ce plan.
pub fn objet(cle: u64, n: u8) -> items::Stack {
    items::Stack { art: cle, ..items::Stack::new(ap::PIECE as Id, n) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_matiere_se_fournit_et_chaque_modele_a_son_prix() {
        for k in 2..matieres::MATIERES.len() as u8 {
            let (id, v) = fourniture(k).unwrap_or_else(|| panic!("{} ne se trouve nulle part", matieres::matiere(k).mot));
            assert!(v > 0.0 && (id == crate::craft::ANY_PLANKS || !items::name(id).is_empty()));
        }
        let mut cles = std::collections::HashSet::new();
        for (k, p) in modeles() {
            assert!(cles.insert(*k), "{} a la cle d'un autre", p.nom);
            assert_eq!((cle_de(parure(*k, 23)), tour_de(parure(*k, 23))), (*k, 23));
            assert_eq!(*k & crate::mizu::WET, 0);
            let c = cout(p, 1);
            assert!(!c.is_empty() && c.iter().all(|x| x.1 <= 64), "{} : {c:?}", p.nom);
        }
        // Huit cables coutent autant de cuivre qu'un seul : un lingot en donne des metres.
        let cable = &modeles()[0].1;
        assert_eq!(cout(cable, 1).iter().find(|x| x.0 == items::COPPER_INGOT), cout(cable, 7).iter().find(|x| x.0 == items::COPPER_INGOT));
    }

    /// Les lots paient au kilo, les objets finissent ; s'il en manque, rien n'est pris.
    #[test]
    fn l_atelier_prend_les_lots_au_kilo() {
        let mut p = Plan::nouveau("bloc");
        p.remplir(plan::Corps::massif(matieres::rang("plomb").unwrap()), |q| q[1] < 8);
        let veut = 0.5 * matieres::matiere(matieres::rang("plomb").unwrap()).densite;
        let lot = |kg: f64| crate::lots::objet(substances::de("plomb") as u64 + 1, kg);
        let mut inv = vec![lot(veut - 1000.0), None, Some(items::Stack::new(ap::LINGOT_PLOMB, 1)), lot(500.0)];
        assert_eq!(payer(&mut inv, &p, 1), Ok(()));
        assert!(inv.iter().all(|s| s.is_none()), "{inv:?}");
        let mut inv = vec![lot(veut + 12.0), lot(3.0)];
        assert_eq!(payer(&mut inv, &p, 1), Ok(()));
        assert!((crate::lots::masse(inv[0].unwrap().art) - 12.0).abs() < 0.02 && inv[1] == lot(3.0));
        let avant = inv.clone();
        assert_eq!(payer(&mut inv, &p, 1), Err(vec![(ap::LINGOT_PLOMB, 5)]));
        assert_eq!(inv, avant);
    }

    #[test]
    fn les_roles_des_blocs() {
        let get = |p: P3| match p {
            [0, 0, 0] => (WIRE, 0),
            [1, 0, 0] => (LEVER, 1),
            [2, 0, 0] => (VOLT_BLOCK, 0),
            [3, 0, 0] => (IRON_BLOCK, 0),
            [4, 0, 0] => (IRON_DOOR, 0),
            [4, 1, 0] => (IRON_DOOR, DOOR_UPPER),
            _ => (AIR, 0),
        };
        assert!(matches!(role(&get, [0, 0, 0]), Some(Role::Fil { .. })));
        assert_eq!(role(&get, [1, 0, 0]), Some(Role::Contact { ferme: true }));
        assert!(matches!(role(&get, [2, 0, 0]), Some(Role::Source { plus: 0, .. })));
        assert_eq!(role(&get, [3, 0, 0]), Some(Role::Masse));
        assert_eq!(role(&get, [4, 0, 0]), Some(Role::Recepteur { resistance: 12.0, lieux: vec![[4, 0, 0], [4, 1, 0]] }));
        assert_eq!((role(&get, [4, 1, 0]), role(&get, [5, 0, 0])), (None, None));
    }
}
