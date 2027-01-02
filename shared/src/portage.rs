//! Ce qu'une personne porte sur elle (docs/plan-portage.md) : un sac a dos, neuf passants a la ceinture, deux mains. Pas de pile, rien ne
//! retrecit : tout a sa taille et son poids, et soixante kilos sont le plus qu'un corps emmene.
//!
//! Ce qui est trop lourd pour un corps se porte **par morceaux** : on en prend ce que l'on peut, le reste attend en tas.
use crate::apport as ap;
use crate::items::{self, Slot, Stack};
use crate::rangement::{self as rg, Dedans};
use crate::sortes;
use crate::{lots, pesee, taille};
use std::collections::HashMap;
use std::sync::RwLock;

/// Le sac que l'on a au dos : quatre-vingts litres, trente-cinq kilos.
pub const SAC: Dedans = rg::SAC_A_DOS;
/// La sacoche d'un passant.
pub const SACOCHE: Dedans = Dedans { dims: [0.26, 0.26, 0.18], charge: 10.0, rond: false };
/// Ce qui pend a la ceinture ou a l'epaule (kg, litres, metres).
const PENDU: (f64, f64, f64) = (12.0, 45.0, 2.3);
/// Ce que l'on tient a pleins bras : une seule charge a la fois.
pub const BRAS: f64 = 50.0;
/// Plus c'est leger, plus cela peut etre gros (kg, litres) : un sac de ble ; une porte, une brouette vide ; un fauteuil, un ballot de laine.
const BRASSEES: [(f64, f64); 3] = [(BRAS, 450.0), (30.0, 550.0), (15.0, 1000.0)];
/// Et sa longueur (m) ; plus long, il va sur l'epaule.
const BRASSE: f64 = 2.5;
/// Ce qui est long, etroit et leger se porte a l'epaule ou sur la tete, comme un canoe ou un cor des Alpes (kg, metres de long, de large).
const EPAULE: (f64, f64, f64) = (30.0, 4.0, 1.15);
/// Tout ce que l'on emmene, hors de ce que l'on a vetu (kg).
pub const TOTAL: f64 = 60.0;
/// Ce que l'on prend a la fois dans un tas, dans les bras (kg).
pub const PELLETEE: f64 = 25.0;
/// Les passants de la ceinture, puis le sac ; la main gauche se compte apres.
pub const PASSANTS: usize = 9;
pub const CASES: usize = 36;
pub const GAUCHE: usize = CASES;

/// Comment se porte ce qui n'est pas dans le sac.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    Sacoche,
    Pendu,
    Bras,
}
/// Hors du sac, comment porter cela ? Rien : personne ne le peut.
pub fn port(st: &Stack) -> Option<Port> {
    if rg::tient(&SACOCHE, &[Some(*st)]) {
        return Some(Port::Sacoche);
    }
    let (kg, l, b) = (pesee::kilos(st) * st.n as f64, taille::litres(st) * st.n as f64, taille::boite(st));
    if divise(st).is_none() && kg <= PENDU.0 && l <= PENDU.1 && b[0] <= PENDU.2 && b[1] <= 0.75 {
        return Some(Port::Pendu);
    }
    let tient = |x: f64, plus: f64| x <= plus * (1.0 + 1e-9);
    let brassee = b[0] <= BRASSE && b[1] <= 1.3 && BRASSEES.iter().any(|(k, v)| tient(kg, *k) && tient(l, *v));
    let epaule = st.n == 1 && kg <= EPAULE.0 && b[0] > BRASSE && b[0] <= EPAULE.1 && b[1] <= EPAULE.2;
    (brassee || epaule).then_some(Port::Bras)
}
/// Trop lourd, ou trop grand, pour qu'un corps en porte un seul.
pub fn lourd(st: &Stack) -> bool {
    match divise(st) {
        Some((de, _)) if de.id != ap::LOT => lourd(&de),
        Some((_, kg)) => kg > PELLETEE,
        None => port(&Stack { n: 1, ..*st }).is_none(),
    }
}

// ---- Par morceaux ----

/// Les objets a leur facon (un plan, un contenu, un nom...) dont on porte des morceaux : leur numero tient dans la parure d'une chute.
static FACONS: RwLock<Vec<Stack>> = RwLock::new(Vec::new());
/// Celles que ce monde connait, dans l'ordre : le serveur les garde et les dit.
pub fn facons() -> Vec<Stack> {
    FACONS.read().unwrap_or_else(|e| e.into_inner()).clone()
}
pub fn recevoir(l: Vec<Stack>) {
    *FACONS.write().unwrap_or_else(|e| e.into_inner()) = l;
}
fn simple(st: &Stack) -> bool {
    Stack { n: 1, ..*st } == Stack::new(st.id, 1)
}
fn facon(st: &Stack) -> Option<u16> {
    let de = Stack { n: 1, ..*st };
    if let Some(k) = FACONS.read().unwrap_or_else(|e| e.into_inner()).iter().position(|x| *x == de) {
        return Some(k as u16 + 1);
    }
    let mut l = FACONS.write().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = l.iter().position(|x| *x == de) {
        return Some(k as u16 + 1);
    }
    (l.len() < u16::MAX as usize - 1).then(|| {
        l.push(de);
        l.len() as u16
    })
}
/// Un morceau, une chute, un lot : de quoi, et combien de kilos.
pub fn divise(st: &Stack) -> Option<(Stack, f64)> {
    if st.id == ap::LOT {
        return Some((lots::objet(lots::cle_de(st.art), 1.0)?, lots::masse(st.art)));
    }
    let (id, kg) = sortes::chute(st)?;
    let de = match (st.art >> 48) as usize {
        0 => Stack::new(id, 1),
        k => FACONS.read().unwrap_or_else(|e| e.into_inner()).get(k - 1).copied().unwrap_or(Stack::new(id, 1)),
    };
    Some((de, kg))
}
/// De quoi c'est, et ce que cela pese en tout.
pub fn matiere(st: &Stack) -> (Stack, f64) {
    divise(st).unwrap_or_else(|| (Stack { n: 1, ..*st }, pesee::kilos(st) * st.n as f64))
}
/// Le plus gros tas que dit un seul morceau (kg).
pub const PLUS_GROS: f64 = 16_777.0;
/// Tant de kilos de cette chose, en morceaux.
pub fn morceau(de: &Stack, kg: f64) -> Option<Stack> {
    if de.id == ap::LOT {
        return lots::objet(lots::cle_de(de.art), kg);
    }
    let g = (kg * 1e3).round().clamp(0.0, 0xFF_FFFF as f64) as u64;
    if g == 0 || de.id >= 1 << 24 {
        return None;
    }
    let k = if simple(de) { 0 } else { facon(de)? as u64 };
    Some(Stack { art: k << 48 | (de.id as u64) << 24 | g, ..Stack::new(ap::CHUTE, 1) })
}
/// Est-ce la meme matiere ?
pub fn pareil(a: &Stack, b: &Stack) -> bool {
    if a.id == ap::LOT { b.id == ap::LOT && lots::cle_de(a.art) == lots::cle_de(b.art) } else { *a == *b }
}

/// Ce que tient une case de cette chose, au plus (kg) : une unite, ou pres d'un metre cube des petites.
pub fn capacite(de: &Stack) -> f64 {
    let kg = pesee::kilos(de).max(1e-3);
    if de.id == ap::LOT {
        return (kg / taille::litres(de).max(1e-6) * 700.0).min(PLUS_GROS);
    }
    (kg * (800.0 / taille::litres(de).max(1e-3)).floor().max(1.0)).min(PLUS_GROS)
}
/// Le rayon et la hauteur de ce tas (m) : une case pleine de vrac, ou moins.
pub fn talus(de: &Stack, kg: f64) -> [f64; 2] {
    let l = if de.id == ap::LOT { taille::litres(&Stack { n: 1, ..*de }) * kg / pesee::kilos(de).max(1e-9) } else { kg / pesee::kilos(de).max(1e-3) * taille::litres(de) };
    let k = (l / 1000.0).cbrt().clamp(0.16, 1.0);
    [0.72 * k, 0.86 * k]
}
/// La chose dont c'est un morceau ; la chose meme, entiere.
pub fn chose(s: &Stack) -> items::Id {
    divise(s).map_or(s.id, |x| x.0.id)
}
/// Combien d'unites de cette chose il y a la, entieres ou par morceaux.
pub fn unites_de<'a>(l: impl IntoIterator<Item = &'a Stack>, id: items::Id) -> f64 {
    let un = pesee::kilos(&Stack::new(id, 1)).max(1e-6);
    l.into_iter().map(|s| if s.id == id { s.n as f64 } else { divise(s).filter(|(de, _)| de.id == id && simple(de)).map_or(0.0, |x| x.1 / un) }).sum()
}
/// Autant, en choses entieres.
pub fn compte<'a>(l: impl IntoIterator<Item = &'a Stack>, id: items::Id) -> u32 {
    (unites_de(l, id) + 2e-4) as u32
}
/// Des morceaux qui font une chose entiere que l'on porte d'un bloc : la voila.
pub fn entier(st: Stack) -> Stack {
    match divise(&st) {
        Some((de, kg)) if de.id != ap::LOT && !lourd(&de) && (kg - pesee::kilos(&de)).abs() < 2e-3 => de,
        _ => st,
    }
}
/// Les gestes sur un tas (`ClientMsg::Tas`).
pub const PRENDRE: u8 = 0;
pub const VERSER: u8 = 1;
/// Remettre debout, la ou elle est, une chose dont tout le poids est la.
pub const DRESSER: u8 = 2;

// ---- Ce que le corps peut ----

/// Ce que pese tout ce que l'on emmene.
pub fn kilos(l: &[Slot]) -> f64 {
    rg::kilos(l)
}
fn sac(l: &[Slot]) -> &[Slot] {
    &l[PASSANTS.min(l.len())..CASES.min(l.len())]
}
fn dehors(l: &[Slot]) -> impl Iterator<Item = (usize, &Stack)> {
    l.iter().enumerate().filter(|(k, _)| *k < PASSANTS || *k >= CASES).filter_map(|(k, s)| Some((k, s.as_ref()?))).filter(|x| x.1.id != items::LOCKED_SLOT)
}
/// Le passant ou se tient ce que l'on a a pleins bras.
pub fn bras(l: &[Slot]) -> Option<usize> {
    dehors(l).find(|(_, s)| !matches!(port(s), Some(Port::Sacoche | Port::Pendu))).map(|x| x.0)
}
/// Pourquoi l'on ne peut pas porter cela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refus {
    /// Aucun corps ne le porte : c'est l'affaire d'un tas, d'une brouette.
    Lourd,
    /// Soixante kilos deja.
    Total,
    /// Les bras sont deja pris.
    Bras,
    /// Cela ne tient pas a la ceinture.
    Passant,
    Sac(rg::Refus),
}
/// Ce corps porte-t-il tout cela ? `l` : les neuf passants, le sac, la main gauche.
pub fn va(l: &[Slot]) -> bool {
    let hors: Vec<Option<Port>> = dehors(l).map(|x| port(x.1)).collect();
    hors.iter().all(|p| p.is_some()) && hors.iter().filter(|p| **p == Some(Port::Bras)).count() <= 1 && kilos(l) <= TOTAL * (1.0 + 1e-9) && rg::tient(&SAC, sac(l))
}
fn verse(la: &Slot, st: &Stack, n: u8) -> Slot {
    match la {
        None => Some(Stack { n, ..*st }),
        Some(x) => Some(Stack { n: x.n.saturating_add(n), ..*x }),
    }
}
/// Pourquoi pas une seule n'entre dans cette case ; rien si une entre.
pub fn refus(l: &[Slot], k: usize, st: &Stack) -> Option<Refus> {
    let un = Stack { n: 1, ..*st };
    if lourd(&un) && divise(&un).is_none() {
        return Some(Refus::Lourd);
    }
    if kilos(l) + pesee::kilos(&un) > TOTAL * (1.0 + 1e-9) {
        return Some(Refus::Total);
    }
    if (PASSANTS..CASES).contains(&k) {
        return rg::refus(&SAC, sac(l), &un).map(Refus::Sac);
    }
    let la = l.get(k).copied().flatten();
    match verse(&la, &un, 1).as_ref().and_then(port) {
        None => Some(Refus::Passant),
        Some(Port::Bras) if bras(l).is_some_and(|b| b != k) => Some(Refus::Bras),
        _ => None,
    }
}
/// Combien de ces unites cette case prend encore, sans trop charger le corps. `l` ne les compte pas deja.
pub fn combien(l: &[Slot], k: usize, st: &Stack) -> u8 {
    let la = l.get(k).copied().flatten();
    if la.is_some_and(|x| !items::same(&x, st)) || refus(l, k, st).is_some() {
        return 0;
    }
    let place = items::max_stack(st.id).saturating_sub(la.map_or(0, |x| x.n));
    let kg = pesee::kilos(st);
    let poids = if kg > 0.0 { ((TOTAL - kilos(l)) / kg * (1.0 + 1e-9)).floor().clamp(0.0, 255.0) as u8 } else { 255 };
    let mut n = st.n.min(place).min(poids);
    let essai = |n: u8| {
        let mut v = l.to_vec();
        v[k] = verse(&la, st, n);
        va(&v)
    };
    // (Un corps deja trop charge, d'un monde d'avant, ne prend rien de plus.)
    if n == 0 || !essai(1) {
        return 0;
    }
    if !essai(n) {
        let (mut bon, mut trop) = (1, n);
        while trop - bon > 1 {
            let m = bon + (trop - bon) / 2;
            if essai(m) { bon = m } else { trop = m }
        }
        n = bon;
    }
    n
}
/// Combien de kilos de cette matiere cette case prend encore.
pub fn kilos_pour(l: &[Slot], k: usize, de: &Stack, kg: f64) -> f64 {
    let la = l.get(k).copied().flatten();
    let deja = match la.as_ref().map(divise) {
        None => 0.0,
        Some(Some((d, x))) if pareil(&d, de) => x,
        _ => return 0.0,
    };
    let essai = |x: f64| {
        let mut v = l.to_vec();
        v[k] = morceau(de, deja + x);
        v[k].is_some() && va(&v)
    };
    let mut trop = kg.min(TOTAL - kilos(l)).min(PLUS_GROS - deja);
    if trop < 1e-3 {
        return 0.0;
    }
    if essai(trop) {
        return trop;
    }
    let mut bon = 0.0;
    for _ in 0..14 {
        let m = (bon + trop) / 2.0;
        if essai(m) { bon = m } else { trop = m }
    }
    if bon < 1e-3 { 0.0 } else { bon }
}
/// Prend de cette matiere tout ce que l'on peut : a cote de sa pareille, puis dans les bras (`main` : le passant que l'on tient), puis
/// dans le sac. Rend les kilos pris.
pub fn prendre(l: &mut [Slot], main: usize, de: &Stack, kg: f64) -> f64 {
    let mut reste = kg;
    let meme = |l: &[Slot], k: usize| l[k].as_ref().and_then(divise).is_some_and(|x| pareil(&x.0, de));
    let vide = |l: &[Slot], k: usize| l[k].is_none();
    let mut ordre: Vec<(usize, f64)> = Vec::new();
    // Une seule brassee : dans la main si elle est libre, sinon au premier passant vide.
    if let Some(k) = (0..l.len()).find(|k| (*k < PASSANTS || *k == GAUCHE) && meme(l, *k)).or_else(|| std::iter::once(main).chain(0..PASSANTS).find(|k| vide(l, *k))) {
        let deja = l[k].as_ref().and_then(divise).map_or(0.0, |x| x.1);
        ordre.push((k, (PELLETEE - deja).max(0.0)));
    }
    ordre.extend((PASSANTS..CASES.min(l.len())).find(|k| meme(l, *k)).or_else(|| (PASSANTS..CASES.min(l.len())).find(|k| vide(l, *k))).map(|k| (k, f64::MAX)));
    for (k, plus) in ordre {
        let x = kilos_pour(l, k, de, reste.min(plus));
        if x > 0.0 {
            let deja = l[k].as_ref().and_then(divise).map_or(0.0, |x| x.1);
            l[k] = morceau(de, deja + x);
            reste -= x;
        }
    }
    kg - reste
}
/// Deux charges de la meme matiere se versent l'une dans l'autre.
pub fn meme_vrac(a: &Stack, b: &Stack) -> bool {
    matches!((divise(a), divise(b)), (Some(x), Some(y)) if pareil(&x.0, &y.0))
}
/// Pose cela dans cette case du corps, ce qui en va ; rend le reste.
pub fn poser_la(l: &mut [Slot], k: usize, st: &Stack) -> Result<Option<Stack>, Refus> {
    if let Some((de, kg)) = divise(st) {
        let deja = l[k].as_ref().and_then(divise).map_or(0.0, |x| x.1);
        let x = kilos_pour(l, k, &de, kg);
        if x <= 0.0 {
            return Err(refus(l, k, st).unwrap_or(if (PASSANTS..CASES).contains(&k) { Refus::Sac(rg::Refus::Plein) } else { Refus::Passant }));
        }
        l[k] = morceau(&de, deja + x);
        return Ok(if kg - x < 5e-4 { None } else { morceau(&de, kg - x) });
    }
    match combien(l, k, st) {
        0 => Err(refus(l, k, st).unwrap_or(Refus::Passant)),
        n => {
            l[k] = verse(&l[k], st, n);
            Ok((st.n > n).then_some(Stack { n: st.n - n, ..*st }))
        }
    }
}
/// Pourquoi ce corps ne prend rien de cela, nulle part.
pub fn pourquoi(l: &[Slot], st: &Stack) -> Refus {
    match refus(l, PASSANTS, st) {
        Some(r) => r,
        None if bras(l).is_some() => Refus::Bras,
        None => Refus::Passant,
    }
}
/// Ce que l'on porte de cette matiere (kg), et l'en ote.
pub fn porte(l: &[Slot], de: &Stack) -> f64 {
    l.iter().flatten().filter_map(divise).filter(|x| pareil(&x.0, de)).map(|x| x.1).sum()
}
pub fn oter(l: &mut [Slot], de: &Stack, kg: f64) -> f64 {
    let kg = kg.min(porte(l, de));
    let mut reste = kg;
    // Des mains d'abord, puis du sac.
    for s in l.iter_mut() {
        let Some((d, x)) = s.as_ref().and_then(divise).filter(|x| pareil(&x.0, de)) else { continue };
        let pris = x.min(reste);
        reste -= pris;
        *s = morceau(&d, x - pris);
        if reste < 5e-4 {
            break;
        }
    }
    kg - reste
}
/// Met sur soi ce que l'on ramasse ou que l'on recoit : a cote de ses pareilles, puis a la ceinture, puis au sac, a bras en dernier. Rend
/// ce que l'on ne peut pas porter.
pub fn ranger(l: &mut [Slot], main: usize, st: Stack) -> Option<Stack> {
    let mut st = st;
    if let Some((de, kg)) = divise(&st) {
        let pris = prendre(l, main, &de, kg);
        return if kg - pris < 5e-4 { None } else { morceau(&de, kg - pris) };
    }
    if lourd(&st) {
        return Some(st);
    }
    let n = l.len();
    let hors = |k: usize| k < PASSANTS || k >= CASES;
    let pareils: Vec<usize> = std::iter::once(main).chain(GAUCHE..n).chain(0..CASES.min(n)).filter(|k| l[*k].is_some_and(|x| items::same(&x, &st))).collect();
    let deja = pareils.iter().any(|k| *k < PASSANTS);
    let a_la_main = |l: &[Slot], k: usize, st: &Stack| l[k].is_none() && matches!(port(&Stack { n: 1, ..*st }), Some(Port::Sacoche | Port::Pendu));
    let faire = |l: &mut [Slot], k: usize, st: &mut Stack, leger: bool| {
        let mut m = combien(l, k, st);
        // Une sacoche ne deborde pas dans les bras.
        while leger && m > 0 && hors(k) && verse(&l[k], st, m).as_ref().and_then(port) == Some(Port::Bras) {
            m -= 1;
        }
        if m > 0 {
            l[k] = verse(&l[k], st, m);
            st.n -= m;
        }
        st.n == 0
    };
    for k in pareils {
        if faire(l, k, &mut st, true) {
            return None;
        }
    }
    let libre = |l: &[Slot], st: &Stack| (0..PASSANTS).find(|k| a_la_main(l, *k, st));
    if !deja {
        if let Some(k) = libre(l, &st) {
            if faire(l, k, &mut st, true) {
                return None;
            }
        }
    }
    for k in PASSANTS..CASES.min(n) {
        if l[k].is_none() && (faire(l, k, &mut st, true) || l[k].is_none()) {
            break;
        }
    }
    while st.n > 0 {
        let Some(k) = libre(l, &st) else { break };
        let avant = st.n;
        if faire(l, k, &mut st, true) || st.n == avant {
            break;
        }
    }
    // A pleins bras, s'ils sont libres.
    if st.n > 0 && bras(l).is_none() {
        if let Some(k) = std::iter::once(main).chain(0..PASSANTS).find(|k| l[*k].is_none()) {
            faire(l, k, &mut st, false);
        }
    }
    (st.n > 0).then_some(st)
}

/// Ce que l'on a sur soi vient de changer. Si le corps ne le porte pas, ce qui est venu de trop tombe (rendu) ; ce qui etait deja la, meme
/// d'un monde d'avant ou l'on portait des montagnes, reste.
pub fn regler(avant: &[Slot], l: &mut [Slot], main: usize) -> Vec<Stack> {
    if va(l) {
        return Vec::new();
    }
    let cle = |s: &Stack| Stack { n: 1, ..*s };
    let mut plus: HashMap<String, i64> = HashMap::new();
    let nom = |s: &Stack| format!("{:?}", cle(s));
    for s in l.iter().flatten() {
        *plus.entry(nom(s)).or_default() += s.n as i64;
    }
    for s in avant.iter().flatten() {
        *plus.entry(nom(s)).or_default() -= s.n as i64;
    }
    let mut tombe: Vec<Stack> = Vec::new();
    for k in (0..l.len()).rev() {
        let Some(st) = l[k].filter(|s| s.id != items::LOCKED_SLOT) else { continue };
        let Some(m) = plus.get_mut(&nom(&st)).filter(|m| **m > 0) else { continue };
        let ote = (st.n as i64).min(*m) as u8;
        *m -= ote as i64;
        l[k] = (st.n > ote).then_some(Stack { n: st.n - ote, ..st });
        tombe.push(Stack { n: ote, ..st });
    }
    // Rien n'est venu : c'est un rangement qui ne va plus. On refait le sac.
    if !va(l) && va(&avant[..avant.len().min(GAUCHE + 1)]) {
        let tout: Vec<Stack> = l.iter_mut().filter(|s| s.is_some_and(|s| s.id != items::LOCKED_SLOT)).filter_map(|s| s.take()).collect();
        tombe.extend(tout.into_iter().filter_map(|s| ranger(l, main, s)));
    }
    // Ce qui est tombe et que l'on peut encore porter, on le garde.
    tombe.into_iter().filter_map(|s| ranger(l, main, s)).collect()
}

/// La part de son allure que l'on garde, charge ainsi (kg) : rien ne pese jusqu'a dix kilos ; a soixante, on va un tiers moins vite.
pub fn allure(kg: f64) -> f64 {
    1.0 - 0.35 * ((kg - 10.0) / (TOTAL - 10.0)).clamp(0.0, 1.0)
}

// ---- La brouette et la charrette ----

/// Une pelletee de plus, du tas a ce que l'on tient par les brancards ; tout verser d'un coup.
pub const CHARGER: u8 = 3;
pub const BASCULER: u8 = 4;
/// Des mains a l'essieu de la charrette ; du corps au milieu de la caisse de la brouette (m).
const TIMON: f64 = 1.95;
const DEVANT: f64 = 1.15;

/// Ou va ce que l'on tient par les brancards : la brouette devant soi, la charrette derriere, qui tourne sur son essieu comme une remorque.
/// `pieds` et `lacet` : ceux du porteur ; `elle` : la place d'ou elle part. Rend sa place (x, z) et son lacet.
pub fn suivre(k: crate::mobs::Espece, pieds: [f64; 2], lacet: f64, elle: [f64; 2], son_lacet: f64) -> ([f64; 2], f64) {
    if k == crate::mobs::BROUETTE {
        return ([pieds[0] + lacet.sin() * DEVANT, pieds[1] + lacet.cos() * DEVANT], lacet);
    }
    let (dx, dz) = (pieds[0] - elle[0], pieds[1] - elle[1]);
    let l = dx.hypot(dz);
    let (ux, uz) = if l < 0.05 { (son_lacet.sin(), son_lacet.cos()) } else { (dx / l, dz / l) };
    ([pieds[0] - ux * TIMON, pieds[1] - uz * TIMON], ux.atan2(uz))
}
/// Ce que garde d'allure celui qui la mene, chargee de tant : la brouette pese sur les bras, la charrette roule.
pub fn allure_attelee(k: crate::mobs::Espece, kg: f64) -> f64 {
    let plein = crate::rangement::du_vehicule(k).map_or(1.0, |d| d.charge);
    let part = (kg / plein).clamp(0.0, 1.0);
    if k == crate::mobs::BROUETTE { 0.92 - 0.34 * part } else { 0.90 - 0.42 * part }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks as bl;
    use crate::items::{self as it, Id};

    fn corps() -> Vec<Slot> {
        vec![None; 37]
    }
    fn n_de(l: &[Slot], id: Id) -> u32 {
        l.iter().flatten().filter(|s| s.id == id).map(|s| s.n as u32).sum()
    }

    /// Un corps porte ce qu'un corps porte : des outils a la ceinture, des vivres au sac, une charge a bras, jamais un bloc de pierre.
    #[test]
    fn un_corps_porte_ce_qu_il_peut() {
        let mut l = corps();
        let pierre = Stack::new(bl::STONE as Id, 3);
        assert_eq!(ranger(&mut l, 0, pierre), Some(pierre), "huit tonnes");
        for k in [it::PICK, it::AXE, it::SHOVEL, it::SWORD] {
            assert_eq!(ranger(&mut l, 0, Stack::new(it::tool_id(k, 2), 1)), None);
        }
        assert!(l[..4].iter().all(|s| s.is_some()), "les outils pendent a la ceinture : {l:?}");
        let reste = ranger(&mut l, 0, Stack::new(it::IRON_INGOT, 64));
        assert!(reste.is_some_and(|r| r.n > 0) && va(&l));
        assert!((30..62).contains(&n_de(&l, it::IRON_INGOT)), "{} lingots, {:.1} kg", n_de(&l, it::IRON_INGOT), kilos(&l));
        assert_eq!(regler(&corps(), &mut l.clone(), 0), vec![], "rien a redire");
        // Ce qui est gros mais leger se prend d'un coup, un a la fois ; un metre cube de bambou, non.
        let de = |nom: &str| Stack::new(crate::commands::du_jeu().into_iter().find(|id| it::name(*id) == nom).unwrap_or_else(|| panic!("{nom} ?")), 1);
        for nom in ["Brouette", "Fusuma de hinoki", "Fauteuil à bascule", "Fourrure blanche", "Banc"] {
            assert_eq!(port(&de(nom)), Some(Port::Bras), "{nom}");
            let (mut l, deux) = (corps(), Stack { n: 2, ..de(nom) });
            assert!(ranger(&mut l, 0, deux).is_none_or(|r| r.n >= 1) && l.iter().flatten().map(|s| s.n).sum::<u8>() == 1, "{nom} : {l:?}");
        }
        for nom in ["Botte de bambou", "Chariot bâché", "Centre d'usinage"] {
            assert_eq!(port(&de(nom)), None, "{nom}");
        }
    }

    /// Un bloc se porte par morceaux : chaque voyage en emmene une charge, et tout y passe au gramme pres.
    #[test]
    fn un_bloc_se_porte_par_morceaux() {
        for id in [bl::STONE, bl::DIRT] {
            let de = Stack::new(id as Id, 1);
            let un = pesee::kilos(&de);
            let (mut reste, mut voyages, mut pose) = (un, 0, 0.0);
            while reste > 1e-3 && voyages < 200 {
                let mut l = corps();
                let pris = prendre(&mut l, 0, &de, reste);
                assert!(pris > 0.0 && va(&l) && (porte(&l, &de) - pris).abs() < 1e-2, "{pris} : {l:?}");
                reste -= pris;
                voyages += 1;
                pose += oter(&mut l, &de, f64::MAX);
                assert!(l.iter().all(|s| s.is_none()));
            }
            println!("{} : {un:.0} kg, {voyages} voyages", it::name(id as Id));
            assert!((pose - un).abs() < 0.2 && (un / 61.0..un / 30.0).contains(&(voyages as f64)), "{pose} kg en {voyages} voyages");
        }
    }

    /// Une chose a sa facon garde sa facon, meme en morceaux.
    #[test]
    fn un_morceau_sait_de_quoi_il_est() {
        let boite = Stack { name: 77, ..Stack::new(bl::KAJIBA as Id, 1) };
        let m = morceau(&boite, 12.5).unwrap();
        let (de, kg) = divise(&m).unwrap();
        assert!(de == boite && (kg - 12.5).abs() < 1e-3 && (pesee::kilos(&m) - 12.5).abs() < 1e-3);
        assert_eq!(divise(&morceau(&Stack::new(bl::STONE as Id, 1), 3.0).unwrap()).unwrap().0, Stack::new(bl::STONE as Id, 1));
        assert!(facons().contains(&boite));
    }

    /// Ce qui vient de trop tombe ; ce que l'on portait deja, meme sans raison, reste.
    #[test]
    fn le_trop_tombe_et_l_ancien_reste() {
        let mut avant = corps();
        avant[12] = Some(Stack::new(bl::STONE as Id, 64));
        let mut l = avant.clone();
        assert!(regler(&avant, &mut l, 0).is_empty() && l == avant, "un sac d'avant ne perd rien");
        l[0] = Some(Stack::new(it::APPLE, 5));
        assert_eq!(regler(&avant, &mut l, 0), vec![Stack::new(it::APPLE, 5)], "mais ne prend plus rien");
        let vide = corps();
        let mut l = corps();
        l[20] = Some(Stack::new(bl::DIRT as Id, 2));
        l[21] = Some(Stack::new(it::APPLE, 9));
        assert_eq!(regler(&vide, &mut l, 0), vec![Stack::new(bl::DIRT as Id, 2)]);
        assert_eq!(n_de(&l, it::APPLE), 9);
        assert!(allure(0.0) == 1.0 && (allure(60.0) - 0.65).abs() < 1e-9 && allure(5000.0) > 0.6);
    }

    /// Que porte-t-on, de tout le jeu ? Rien n'echappe : a la ceinture, au sac, a bras, ou par morceaux.
    #[test]
    fn tout_se_porte_d_une_facon_ou_d_une_autre() {
        let mut c = [0; 4];
        for id in crate::commands::du_jeu() {
            let st = Stack::new(id, 1);
            match port(&st) {
                Some(p) => c[p as usize] += 1,
                None => {
                    c[3] += 1;
                    let mut l = corps();
                    let kg = pesee::kilos(&st);
                    assert!(prendre(&mut l, 0, &st, kg) > 5f64.min(0.9 * kg), "{}", it::name(id));
                }
            }
        }
        println!("sacoche {}, pendu {}, a bras {}, par morceaux {}", c[0], c[1], c[2], c[3]);
        assert!(c.iter().all(|n| *n > 50));
    }
}
