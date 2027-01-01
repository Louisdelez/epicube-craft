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
pub use ::science::{analyse, chimie, eau, electronique, engin, exemples, flotte, fluides, geometrie, informatique, machine, matieres, nappe, ouvrage, plan, substances, taille, unites};
pub use ::science::vivant;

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

/// Ce que pesent les pieces que ce jeu connait, et leur boite (m) : un objet n'en porte que la cle.
static PESEES: std::sync::RwLock<Option<std::collections::HashMap<u64, (f64, [f64; 3])>>> = std::sync::RwLock::new(None);
fn peser(p: &Plan) -> (f64, [f64; 3]) {
    let _e = plan::Echelle::de(p.pas);
    let (mut a, mut b) = ([usize::MAX; 3], [0; 3]);
    for (i, _) in p.cases.iter().enumerate().filter(|c| *c.1 != 0) {
        let q = plan::place(i);
        (a, b) = (std::array::from_fn(|k| a[k].min(q[k])), std::array::from_fn(|k| b[k].max(q[k] + 1)));
    }
    let kg = cout(p, 1).iter().map(|x| x.1).sum();
    (kg, std::array::from_fn(|k| b[k].saturating_sub(a[k].min(b[k])) as f64 * plan::metres(p.pas)))
}
/// Retient le poids et la taille de ce plan, sous sa cle.
pub fn retenir(p: &Plan) {
    let k = cle(p);
    if PESEES.read().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|m| m.contains_key(&k)) {
        return;
    }
    let x = peser(p);
    PESEES.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(k, x);
}
/// Le poids (kg) et la boite (m) de la piece de cette parure, si on la connait.
pub fn pesee_de(art: u64) -> Option<(f64, [f64; 3])> {
    let k = cle_de(art);
    if let Some(x) = PESEES.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&k).copied()) {
        return Some(x);
    }
    let p = modeles().iter().find(|x| x.0 == k)?;
    retenir(&p.1);
    Some(peser(&p.1))
}

/// Une piece dont moins d'un quart est plein se traverse.
pub fn meta(p: &Plan) -> u8 {
    if p.cases.iter().filter(|c| **c != 0).count() * 4 < plan::CASES { FINE } else { 0 }
}

/// Les pieces d'un engin (`engin`) n'ont pas de case dans le monde : on les nomme par des cases que nul bloc n'aura jamais, tout en
/// haut. Les numeros des engins ne rencontrent pas ceux des creatures.
pub const ENGIN: u32 = 1 << 30;
const HORS_DU_MONDE: i32 = 1 << 29;
pub fn case_d_engin(id: u32, p: P3) -> P3 {
    [p[0] + ((id - ENGIN) as i32) * 256, p[1] + HORS_DU_MONDE, p[2]]
}
/// L'inverse : l'engin, et la piece dans sa grille.
pub fn engin_de(p: P3) -> Option<(u32, P3)> {
    (p[1] >= HORS_DU_MONDE).then(|| (ENGIN + p[0].div_euclid(256) as u32, [p[0].rem_euclid(256), p[1] - HORS_DU_MONDE, p[2]]))
}
/// Les cases d'une grille d'engin vont de zero a cela.
pub const GRILLE: i32 = 256;

/// Ce qu'un pilote fait d'un rotor : des pedales, un levier (avancer, reculer), une barre (gauche, droite), une manette (sauter,
/// courir) qui reste ou on la laisse.
pub mod commande {
    pub const PEDALES: u8 = 1;
    pub const LEVIER: u8 = 2;
    pub const BARRE: u8 = 3;
    pub const MANETTE: u8 = 4;
    /// Dans l'autre sens.
    pub const INVERSE: u8 = 8;
}

/// Une batterie : douze volts, soixante amperes-heures. Sa parure compte les kilojoules deja donnes.
pub const BATTERIE_VOLTS: f64 = 12.0;
pub const BATTERIE_KJ: u64 = 2592;
/// Ce qu'elle oppose elle-meme au courant : une batterie de voiture donne plusieurs centaines d'amperes en court-circuit.
pub const BATTERIE_OHMS: f64 = 0.008;
/// Un panneau solaire d'un metre carre : vingt volts a vide, cent cinquante watts en plein soleil.
pub const PANNEAU_VOLTS: f64 = 20.0;
pub const PANNEAU_WATTS: f64 = 150.0;

/// La part `e` du plein soleil sur un panneau : la puissance qu'il peut donner la suit, U2 / 4R. Rend vrai s'il en est change.
pub fn ensoleiller(b: &mut Bloc, e: f64) -> bool {
    let Role::Source { tension, resistance, .. } = &mut b.role else { return false };
    let r = PANNEAU_VOLTS * PANNEAU_VOLTS / (4.0 * PANNEAU_WATTS * e.max(1e-7));
    let u = if e > 0.01 { PANNEAU_VOLTS } else { 0.0 };
    let change = (r / *resistance - 1.0).abs() > 0.02 || u != *tension;
    if change {
        (*tension, *resistance) = (u, r);
    }
    change
}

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
        PISTON | STICKY_PISTON => (0.5, 30.0),
        // Un metre de troisieme rail : le moteur du chariot prend ce que recoit tout le troncon.
        POWERED_RAIL => (1.5, 5.0),
        ACTIVATOR_RAIL => (6.0, 5.0),
        _ if ap::machine_de(b) && crate::usa::machines::a_bras(b) => (1.4, 40.0),
        DROPPER | DISPENSER | ARTISAN | EXPLOSIVE | HOPPER | NOTE | ap::AUTOMATE_FIGURE => (24.0, 1.5),
        _ if crate::copper::is_bulb(b) => (6.0, 5.0),
        _ if crate::ateliers::machine(b).is_some_and(|k| k.watts > 0.0) => (crate::ateliers::machine(b)?.ohms(), 1.0),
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
        // Une machine d'atelier ne prend de courant que quand elle travaille.
        _ if crate::ateliers::machine(b).is_some_and(|k| k.watts > 0.0) => Role::Recepteur { resistance: if m & crate::ateliers::TRAVAILLE != 0 { recepteur(b)?.0 } else { 1e9 }, lieux: vec![p] },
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

/// Ce que l'atelier prend pour une matiere que la chimie ne fait pas : l'objet, et les kilos utiles d'un seul.
pub(crate) fn tenant_lieu(mot: &str) -> Option<(Id, f64)> {
    let pese = |id: Id| Some((id, crate::pesee::fiche(id)?.kg));
    match mot {
        "chene" | "pin" => Some((crate::craft::ANY_PLANKS, crate::pesee::PLANCHES)),
        "brique" => pese(BRICK as Id),
        "granite" => pese(STONE as Id),
        "caoutchouc" => pese(ap::ASPHALTE),
        "coton" => pese(WOOL as Id),
        "papier" => pese(items::WASHI),
        "cuir" => pese(items::LEATHER),
        "cire" => pese(items::MITSURO),
        "glace" => pese(ICE as Id),
        "eau" | "eau_salee" => Some((items::WATER_BUCKET, 10.0)),
        // Un kilo de soufre brule fait neuf kilos d'acide a accumulateur ; un kilo de cuivre dissous, douze de bain bleu.
        "acide" => Some((items::IO, crate::pesee::fiche(items::IO)?.kg * 8.7)),
        "sulfate_cuivre" => Some((items::COPPER_INGOT, crate::pesee::fiche(items::COPPER_INGOT)?.kg * 12.5)),
        "mica" => pese(ap::MICA),
        "germanium_n" | "germanium_p" => pese(crate::planete::elements::objet(32)),
        // Un kilo de barytine, cuit avec de l'oxyde de titane, donne a tres peu pres un kilo de titanate.
        "titanate" => pese(ap::BARYTINE),
        // La poudre des fusees de fete, pressee en pain.
        "propergol" => pese(items::SPORE),
        _ => None,
    }
}

/// Les kilos de cette matiere que donne un objet : un lot, un lingot, un bloc, un minerai deja pur ; ou ce qui en tient lieu.
pub fn vaut(m: u8, s: &items::Stack) -> Option<f64> {
    if s.id == ap::LOT {
        return crate::lots::compo(s.art).filter(|c| crate::lots::convient(c, m)).map(|_| crate::lots::masse(s.art));
    }
    if let Some((id, kg)) = tenant_lieu(matieres::matiere(m).mot) {
        if convient(id, s.id) {
            // Une planche de bambou n'en pese pas une de chene.
            return Some(if id == s.id { kg } else { crate::pesee::fiche(s.id)?.kg });
        }
    }
    let premiere = crate::pesee::METAUX.iter().any(|x| x.0 == s.id || x.1 as Id == s.id)
        || matches!(s.id, items::IRON_NUGGET | items::COPPER_NUGGET | items::GOLD_NUGGET | items::VOLT_DUST | items::TAMA_SHARD | items::TAMAHAGANE | items::RAW_IRON | items::COAL | items::CHARCOAL | ap::GRAPHITE | ap::KAOLIN)
        || s.id == GLASS as Id
        || s.id >= ap::ELEMENTS;
    if !premiere {
        return None;
    }
    crate::lots::brut(s.id).filter(|(_, c)| crate::lots::convient(c, m)).map(|x| x.0)
}

/// Le volume de chaque matiere dans une piece de ce plan (m3) ; un fil, une feuille ne remplissent qu'un peu leur case.
pub fn volumes(p: &Plan) -> Vec<(u8, f64)> {
    let _e = p.echelle();
    let mut v: Vec<(u8, f64)> = Vec::new();
    for c in p.cases.iter().filter_map(|c| p.corps.get((*c as usize).checked_sub(1)?)) {
        let x = c.volume() * plan::cube().powi(3);
        match v.iter_mut().find(|y| y.0 == c.matiere) {
            Some(y) => y.1 += x,
            None => v.push((c.matiere, x)),
        }
    }
    v
}

/// Ce que coutent `n` pieces de ce plan : chaque matiere, et ses kilos.
pub fn cout(p: &Plan, n: u32) -> Vec<(u8, f64)> {
    // Une lame d'air ne coute rien.
    let l: Vec<(u8, f64)> = volumes(p).into_iter().filter(|x| matieres::matiere(x.0).mot != "lame_d_air").map(|(m, x)| (m, x * n as f64 * matieres::matiere(m).densite)).collect();
    let gros: Vec<(u8, f64)> = l.iter().copied().filter(|x| x.1 > crate::lots::GRAIN).collect();
    if !gros.is_empty() {
        return gros;
    }
    // Un bout de toile si leger qu'il ne se pese pas : on en coupe au moins un grain.
    l.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| (x.0, 1.01 * crate::lots::GRAIN)).into_iter().collect()
}

/// Cet objet convient-il ? Une famille (les planches) prend les siens.
pub fn convient(voulu: Id, id: Id) -> bool {
    if (60000..70000).contains(&voulu) { crate::craft::fits(voulu, id) } else { voulu == id }
}

/// Paie `n` pieces de ce plan, au kilo : d'abord les lots de matiere qui conviennent, puis les lingots, les blocs et ce qui en
/// tient lieu ; rend les chutes. S'il en manque, rien n'est pris, et l'on dit quoi : chaque matiere, et combien de kilos.
pub fn payer(inv: &mut [Option<items::Stack>], p: &Plan, n: u32) -> Result<Vec<items::Stack>, Vec<(u8, f64)>> {
    payer_matiere(inv, cout(p, n))
}
/// La meme chose, pour une liste de matieres et de kilos.
pub fn payer_matiere(inv: &mut [Option<items::Stack>], voulu: Vec<(u8, f64)>) -> Result<Vec<items::Stack>, Vec<(u8, f64)>> {
    let sortes = voulu.into_iter().map(|(m, kg)| (crate::sortes::Sorte { m, n: 0 }, kg)).collect();
    crate::sortes::payer(inv, sortes).map_err(|l| l.into_iter().map(|(s, kg)| (s.m, kg)).collect())
}

/// De quoi est fait un kilo de cette matiere, pour les substances du four ; None si elle n'en vient pas (du bois, du coton).
pub fn alliage(k: u8) -> Option<crate::lots::Compo> {
    let l: &[(&str, f64)] = match matieres::matiere(k).mot {
        "fonte" => &[("fer", 0.96), ("carbone_dissous", 0.04)],
        "acier" => &[("fer", 0.995), ("carbone_dissous", 0.005)],
        "bronze" => &[("cuivre", 0.9), ("etain", 0.1)],
        "laiton" => &[("cuivre", 0.7), ("zinc", 0.3)],
        "nichrome" => &[("nickel", 0.8), ("chrome", 0.2)],
        "alnico" => &[("fer", 0.53), ("aluminium", 0.08), ("nickel", 0.14), ("cobalt", 0.25)],
        "neodyme" => &[("fer", 0.7), ("neodyme", 0.3)],
        "silicium_n" | "silicium_p" | "silicium_n_leger" | "silicium_p_leger" | "silicium_n_moyen" | "silicium_p_moyen" => &[("silicium", 1.0)],
        "ferrite_douce" => &[("hematite", 0.7), ("oxyde_manganese", 0.15), ("oxyde_zinc", 0.15)],
        "magnesium" => &[("magnesium", 1.0)],
        _ => return (0..substances::SUBSTANCES.len() as u8).map(|s| vec![(s, 1.0)]).find(|c| crate::lots::convient(c, k)),
    };
    Some(l.iter().map(|(m, x)| (substances::de(m) as u8, *x)).collect())
}
/// Ce que l'on retire de `kg` kilos d'une matiere cassee : un lot, ou les objets entiers qui la valent ; les miettes se perdent.
pub fn morceaux(k: u8, kg: f64) -> Vec<items::Stack> {
    if let Some(c) = alliage(k) {
        return crate::lots::objet(crate::lots::apprendre(c), kg).into_iter().collect();
    }
    let mot = matieres::matiere(k).mot;
    let (id, un) = match (mot, tenant_lieu(mot)) {
        // L'eau s'en va.
        (_, None) | ("eau" | "eau_salee", _) => return Vec::new(),
        ("chene" | "pin", Some((_, un))) => (PLANKS as Id, un),
        (_, Some(x)) => x,
    };
    let mut n = (kg / un + 1e-6) as u32;
    let mut l = Vec::new();
    while n > 0 {
        let q = n.min(items::max_stack(id) as u32);
        l.push(items::Stack::new(id, q as u8));
        n -= q;
    }
    l
}

/// Une grandeur et son unite, a trois chiffres : 0,000 000 35 F s'ecrit 350 nF.
pub fn grandeur(x: f64, unite: &str) -> String {
    let a = x.abs() * 1.0005;
    if a < 1e-15 || !a.is_finite() {
        return format!("0 {unite}");
    }
    let k = ((a.log10() / 3.0).floor() as i32).clamp(-5, 4);
    let y = x / 1000f64.powi(k);
    let prefixe = ["f", "p", "n", "µ", "m", "", "k", "M", "G", "T"][(k + 5) as usize];
    let a = y.abs() * 1.0005;
    let t = if a >= 100.0 { format!("{y:.0}") } else if a >= 10.0 { format!("{y:.1}") } else { format!("{y:.2}") };
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').replace('.', ",") } else { t };
    format!("{t} {prefixe}{unite}")
}

/// Ce que des appareils de mesure diraient d'une piece : son gain, sa capacite, le son de sa membrane...
pub fn mesures(a: &Analyse) -> Vec<String> {
    use electronique::composants::Trait::*;
    let dit = crate::usa::dits::dit;
    let puces = a.puces.iter().map(|p| {
        let b = &p.dessin.bilan;
        if let Some(v) = &p.vitre {
            let cm = |n: u8| format!("{:.0}", n as f64 * 6.25);
            return dit("Panneau « {} » : {} transistors, {} cm sur {}", &[&p.dessin.puce.nom, &b.transistors.to_string(), &cm(v.large), &cm(v.hautes)]);
        }
        dit("Puce « {} » : {} transistors sur {} mm²", &[&p.dessin.puce.nom, &b.transistors.to_string(), &if b.aire < 1e-6 { format!("{:.2}", b.aire * 1e6) } else { format!("{:.1}", b.aire * 1e6) }.replace('.', ",")])
    });
    puces.chain(a.composants.traits(a).into_iter().map(|t| match t {
        Condensateur { farads, volts } => dit("Condensateur : {}, tient {}", &[&grandeur(farads, "F"), &grandeur(volts, "V")]),
        Bobinage { henrys, tours } => dit("Bobinage : {}, {} tours", &[&grandeur(henrys, "H"), &format!("{tours:.0}")]),
        Redresseur { seuil, claque } => dit("Redresseur : passe à {}, cède à {}", &[&grandeur(seuil, "V"), &grandeur(claque, "V")]),
        Transistor { npn, gain } => dit("Transistor {} : gain {}", &[if npn { "NPN" } else { "PNP" }, &format!("{gain:.0}")]),
        Grille { n, seuil } => dit("Transistor à grille {} : s'ouvre à {}", &[if n { "N" } else { "P" }, &grandeur(seuil, "V")]),
        Lampe { electrodes } => dit("Lampe à vide : {} électrodes autour du filament", &[&electrodes.to_string()]),
        Eclateur { volts } => dit("Étincelle à {}", &[&grandeur(volts, "V")]),
        Membrane { db } => dit("Membrane : {} dB à un mètre pour 10 mA", &[&format!("{db:.0}")]),
        Grains => dit("Grains de charbon : la voix change leur résistance", &[]),
    })).collect()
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
        // Chaque matiere de l'atelier s'obtient : par ce qui en tient lieu, d'un lingot, ou d'un lot que le four sait faire.
        let de_lingot = |k: u8| crate::commands::all_items().into_iter().any(|id| crate::sortes::vaut(crate::sortes::Sorte { m: k, n: 0 }, &items::Stack::new(id, 1)).is_some());
        let alliage = |k: u8| alliage(k).is_some_and(|c| crate::lots::convient(&c, k)) || matieres::matiere(k).mot == "lame_d_air";
        // Une piece rapportee n'est pas une matiere : c'est l'objet que dit sa nuance.
        for k in (2..matieres::MATIERES.len() as u8).filter(|k| matieres::matiere(*k).mot != "piece") {
            assert!(de_lingot(k) || alliage(k), "{} ne se trouve nulle part", matieres::matiere(k).mot);
        }
        let mut cles = std::collections::HashSet::new();
        for (k, p) in modeles() {
            assert!(cles.insert(*k), "{} a la cle d'un autre", p.nom);
            assert_eq!((cle_de(parure(*k, 23)), tour_de(parure(*k, 23))), (*k, 23));
            assert_eq!(*k & crate::mizu::WET, 0);
            let c = cout(p, 1);
            assert!(!c.is_empty() && c.iter().map(|x| x.1).sum::<f64>() < 9000.0, "{} : {c:?}", p.nom);
        }
    }

    /// Les lots paient au kilo, les objets finissent ; s'il en manque, rien n'est pris.
    #[test]
    fn l_atelier_prend_les_lots_au_kilo() {
        let mut p = Plan::nouveau("bloc");
        p.remplir(plan::Corps::massif(matieres::rang("plomb").unwrap()), |q| q[1] < 8);
        let veut = 0.5 * matieres::matiere(matieres::rang("plomb").unwrap()).densite;
        let lot = |kg: f64| crate::lots::objet(substances::de("plomb") as u64 + 1, kg);
        // Un lingot de plomb pese 1,42 kilo : trois finissent ce qui manque, et la chute revient.
        let mut inv = vec![lot(veut - 504.0), None, Some(items::Stack::new(ap::LINGOT_PLOMB, 5)), lot(500.0)];
        let chutes = payer(&mut inv, &p, 1).unwrap();
        assert!(inv[0].is_none() && inv[3].is_none() && inv[2].unwrap().n == 2, "{inv:?}");
        assert!(chutes.len() == 1 && (crate::lots::masse(chutes[0].art) - 0.25).abs() < 0.03, "{chutes:?}");
        let mut inv = vec![lot(veut + 12.0), lot(3.0)];
        assert_eq!(payer(&mut inv, &p, 1), Ok(Vec::new()));
        // Le plus petit reste finit d'abord.
        assert!((crate::lots::masse(inv[0].unwrap().art) - 15.0).abs() < 0.02 && inv[1].is_none(), "{inv:?}");
        let avant = inv.clone();
        let manque = payer(&mut inv, &p, 1).unwrap_err();
        assert!(manque.len() == 1 && matieres::matiere(manque[0].0).mot == "plomb" && (manque[0].1 - (veut - 15.0)).abs() < 0.1, "{manque:?}");
        assert_eq!(inv, avant);
    }

    #[test]
    fn les_grandeurs_se_lisent() {
        for (x, u, t) in [(3.5e-7, "F", "350 nF"), (627_340.0, "Hz", "627 kHz"), (3.5e-5, "W", "35 µW"), (0.0, "V", "0 V"), (-0.46, "V", "-460 mV"), (12.0, "V", "12 V"), (999.8, "m", "1 km"), (5.2e-10, "F", "520 pF")] {
            assert_eq!(grandeur(x, u), t);
        }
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
