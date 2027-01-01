//! Ce que tient vraiment un rangement (docs/plan-postes.md) : un creux de tant de metres, qui porte tant de kilos. Pas de case, pas de
//! pile, rien ne retrecit : chaque unite y prend sa place, de la vraie taille de sa boite (`taille`), posee sur ce qui est deja la. Ce qui
//! est trop grand, trop lourd ou de trop n'entre pas.
//!
//! Le serveur decide, l'ecran montre : tous deux arriment par la meme fonction, `arrimer`.
use crate::blocks::{self as bl, B};
use crate::items::{self, Slot, Stack};
use crate::mobs as mk;
use crate::{pesee, taille};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::RwLock;

/// Le dedans d'un rangement : sa largeur, sa hauteur, sa profondeur (m), ce qu'il porte (kg) ; rond, comme un tonneau, ou non.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dedans {
    pub dims: [f64; 3],
    pub charge: f64,
    pub rond: bool,
}
const fn creux(x: f64, y: f64, z: f64, charge: f64) -> Dedans {
    Dedans { dims: [x, y, z], charge, rond: false }
}
/// Un coffre d'un bloc : des planches de trois centimetres.
pub const COFFRE: Dedans = creux(0.82, 0.76, 0.82, 500.0);
/// Deux coffres joints n'en font qu'un, deux fois plus large.
pub const DOUBLE: Dedans = creux(1.80, 0.76, 0.82, 1000.0);
pub const TONNEAU: Dedans = Dedans { dims: [0.86, 0.90, 0.86], charge: 450.0, rond: true };
/// Une boite de laque, aussi grande que son bloc.
pub const JUBAKO: Dedans = creux(0.92, 0.88, 0.92, 250.0);
pub const TREMIE: Dedans = creux(0.72, 0.34, 0.72, 200.0);
pub const LANCEUR: Dedans = creux(0.84, 0.40, 0.84, 250.0);
/// Le bati ouvert de l'artisan karakuri : la matiere s'y entasse sous ses bras.
pub const BATI: Dedans = creux(1.00, 0.80, 1.00, 500.0);
/// Le tiroir a disques d'une boite a musique.
pub const DISQUES: Dedans = creux(0.90, 0.34, 0.34, 40.0);
/// Le plateau d'une poste, une boite a secret.
pub const PLATEAU: Dedans = creux(0.60, 0.35, 0.45, 60.0);
/// Le chariot bache et la voiture a vapeur : un plancher de trois metres.
pub const CHARIOT: Dedans = creux(3.00, 1.10, 1.15, 2500.0);
/// La caisse d'une brouette, chargee a ras : cent vingt kilos, le plus qu'un dos souleve par les brancards.
pub const BROUETTE: Dedans = creux(0.80, 0.42, 0.56, 120.0);
/// La charrette a bras : une caisse d'un metre soixante sur deux roues, une demi-tonne.
pub const CHARRETTE: Dedans = creux(1.60, 0.62, 0.90, 500.0);
/// Le coffre d'une diligence.
pub const DILIGENCE: Dedans = creux(1.40, 0.80, 0.90, 700.0);
/// Une jarre au col etroit.
pub const JARRE: Dedans = Dedans { dims: [0.40, 0.60, 0.40], charge: 80.0, rond: true };
/// Une place d'etagere.
pub const ETAGERE: Dedans = creux(0.32, 0.80, 0.30, 30.0);
/// Une bourse, un sac a dos.
pub const BOURSE: Dedans = creux(0.26, 0.22, 0.20, 12.0);
pub const SAC_A_DOS: Dedans = creux(0.45, 0.60, 0.30, 35.0);

/// Combien d'objets differents, au plus, se comptent dans un meme rangement.
pub const COMPTES: usize = 240;
/// Le pas de la grille ou l'on cherche une place (m).
const PAS: f64 = 0.025;

/// Le dedans d'un bloc qui range ; `double` : son autre moitie est a cote.
pub fn du_bloc(b: B, double: bool) -> Option<Dedans> {
    Some(match b {
        _ if b == crate::apport::BOITE_MUSIQUE => DISQUES,
        bl::HOPPER => TREMIE,
        bl::DISPENSER | bl::DROPPER => LANCEUR,
        bl::ARTISAN => BATI,
        bl::TARU => TONNEAU,
        crate::haniwa::HANIWA => JARRE,
        _ if crate::jubako::is(b) => JUBAKO,
        _ if crate::woods::is_shelf(b) => ETAGERE,
        _ if bl::is_chest(b) && double => DOUBLE,
        _ if bl::is_chest(b) || b == crate::shinbitsu::SHINBITSU || b == crate::apport::MALLE_JUMELLE => COFFRE,
        _ => return None,
    })
}
/// Celui d'un vehicule.
pub fn du_vehicule(k: mk::Espece) -> Option<Dedans> {
    Some(match k {
        mk::CHEST_CART | mk::CHEST_BOAT => COFFRE,
        mk::HOPPER_CART => TREMIE,
        mk::POSTALE => DILIGENCE,
        mk::CHARIOT | mk::VAPEUR => CHARIOT,
        mk::BROUETTE => BROUETTE,
        mk::CHARRETTE => CHARRETTE,
        _ => return None,
    })
}
/// Ce que porte une bete : ses deux paniers, et la charge d'une journee de marche. `force` : celle d'un kamoshika (1 a 5) ; `malle` : elle
/// a ses paniers ; `sacoches` : celles de sa selle.
pub fn de_la_bete(k: mk::Espece, force: u8, malle: bool, sacoches: bool) -> Option<Dedans> {
    let (mut kg, mut z) = match k {
        _ if !malle => (0.0, 0.0),
        mk::KAMOSHIKA => (9.0 * force.clamp(1, 5) as f64, 0.15 + 0.06 * force.clamp(1, 5) as f64),
        mk::RABA => (90.0, 0.55),
        _ => (60.0, 0.50),
    };
    if sacoches {
        (kg, z) = (kg + 15.0, z + 0.25);
    }
    (kg > 0.0).then_some(creux(0.95, 0.45, z, kg))
}

impl Dedans {
    pub fn litres(&self) -> f64 {
        self.dims.iter().product::<f64>() * 1e3 * if self.rond { std::f64::consts::FRAC_PI_4 } else { 1.0 }
    }
}

/// Ou est posee une unite : sa case, son rang dans cette case, le milieu de son dessous et sa boite (m, depuis le milieu du fond), et de
/// combien elle est tournee.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub case: u8,
    pub rang: u8,
    pub ou: [f32; 3],
    /// Sa boite avant qu'on la tourne : longueur, hauteur, largeur.
    pub boite: [f32; 3],
    pub tour: f32,
    /// Rien ne la cache par-dessus ni par-devant.
    pub vue: bool,
}
/// Pourquoi une chose n'entre pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refus {
    TropGrand,
    TropLourd,
    Plein,
}

/// Une facon de poser une boite : ce qu'elle couvre au sol (en cases, depuis son coin), sa hauteur.
struct Facon {
    sol: Vec<(i32, i32)>,
    l: (i32, i32),
    boite: [f64; 3],
    /// Laquelle de ses trois mesures est couchee en long, dressee, couchee en large.
    axes: [usize; 3],
    tour: f64,
}
/// Toutes les facons de poser cette boite dans ce creux : a plat d'abord, puis sur la tranche, puis debout.
fn facons(d: &Dedans, b: [f64; 3]) -> Vec<Facon> {
    let (lx, lz) = (d.dims[0], d.dims[2]);
    let mut l = Vec::new();
    for axes in [[0, 2, 1], [0, 1, 2], [1, 0, 2]] {
        let [long, haut, large] = axes.map(|k| b[k]);
        if haut > d.dims[1] + 1e-6 {
            continue;
        }
        let avant = l.len();
        for (x, z, tour) in [(long, large, 0.0), (large, long, std::f64::consts::FRAC_PI_2)] {
            if x <= lx + 1e-6 && z <= lz + 1e-6 && !(tour > 0.0 && (long - large).abs() < 1e-6) {
                let (nx, nz) = (((x / PAS - 1e-6).ceil().max(1.0)) as i32, ((z / PAS - 1e-6).ceil().max(1.0)) as i32);
                let (nx, nz) = (nx.min((lx / PAS + 1e-6) as i32).max(1), nz.min((lz / PAS + 1e-6) as i32).max(1));
                l.push(Facon { sol: (0..nx).flat_map(|i| (0..nz).map(move |k| (i, k))).collect(), l: (nx, nz), boite: [long, haut, large], axes, tour });
            }
        }
        if l.len() == avant && large < 0.35 * long {
            // Un long manche se couche en travers, d'un coin a l'autre.
            for pas in 1..12 {
                let a = pas as f64 * std::f64::consts::FRAC_PI_2 / 12.0;
                let (c, s) = (a.cos(), a.sin());
                let (x, z) = (long * c + large * s, long * s + large * c);
                if x > lx + 1e-6 || z > lz + 1e-6 {
                    continue;
                }
                let (nx, nz) = ((x / PAS).ceil() as i32, (z / PAS).ceil() as i32);
                let (nx, nz) = (nx.min((lx / PAS + 1e-6) as i32), nz.min((lz / PAS + 1e-6) as i32));
                let sol: Vec<(i32, i32)> = (0..nx).flat_map(|i| (0..nz).map(move |k| (i, k))).filter(|(i, k)| {
                    let (u, v) = ((*i as f64 + 0.5) * PAS - x / 2.0, (*k as f64 + 0.5) * PAS - z / 2.0);
                    // (Le manche va du coin du fond, a gauche, vers celui de devant, a droite.)
                    (u * c + v * s).abs() <= long / 2.0 + PAS * 0.5 && (v * c - u * s).abs() <= large / 2.0 + PAS * 0.5
                }).collect();
                l.push(Facon { sol, l: (nx, nz), boite: [long, haut, large], axes, tour: -a });
                break;
            }
        }
        if !l.is_empty() {
            break;
        }
    }
    l
}

/// Le relief de ce qui est deja pose.
struct Relief {
    n: (i32, i32),
    h: Vec<f64>,
}
impl Relief {
    fn neuf(d: &Dedans) -> Relief {
        let n = (((d.dims[0] / PAS + 1e-6) as i32).max(1), ((d.dims[2] / PAS + 1e-6) as i32).max(1));
        let mut h = vec![0.0; (n.0 * n.1) as usize];
        if d.rond {
            for k in 0..n.1 {
                for i in 0..n.0 {
                    let (u, v) = ((i as f64 + 0.5) / n.0 as f64 * 2.0 - 1.0, (k as f64 + 0.5) / n.1 as f64 * 2.0 - 1.0);
                    if u * u + v * v > 1.0 {
                        h[(k * n.0 + i) as usize] = f64::INFINITY;
                    }
                }
            }
        }
        Relief { n, h }
    }
    fn dessus(&self, f: &Facon, (x, z): (i32, i32), mieux: f64) -> f64 {
        let mut m = 0.0f64;
        for (i, k) in &f.sol {
            m = m.max(self.h[((z + k) * self.n.0 + x + i) as usize]);
            if m > mieux {
                return f64::INFINITY;
            }
        }
        m
    }
    /// La meme boite que la precedente : la premiere place aussi basse que la sienne, a partir de la sienne. Le relief ne fait que monter :
    /// il n'y en a pas de plus basse, et celles d'avant sont prises.
    fn suivante(&self, f: &Facon, (x0, z0): (i32, i32), bas: f64) -> Option<(i32, i32)> {
        for z in z0..=(self.n.1 - f.l.1) {
            for x in (if z == z0 { x0 } else { 0 })..=(self.n.0 - f.l.0) {
                if self.dessus(f, (x, z), bas + 1e-6) <= bas + 1e-6 {
                    return Some((x, z));
                }
            }
        }
        None
    }
    /// La place la plus basse, du fond vers le devant.
    fn chercher(&self, d: &Dedans, l: &[Facon]) -> Option<(usize, (i32, i32), f64)> {
        let mut mieux: Option<(f64, usize, (i32, i32), f64)> = None;
        for (q, f) in l.iter().enumerate() {
            for z in 0..=(self.n.1 - f.l.1) {
                for x in 0..=(self.n.0 - f.l.0) {
                    let borne = mieux.map_or(d.dims[1] + 1e-6, |m| m.0 - 1e-6);
                    let bas = self.dessus(f, (x, z), borne - f.boite[1]);
                    if bas + f.boite[1] <= borne {
                        mieux = Some((bas + f.boite[1], q, (x, z), bas));
                    }
                }
            }
        }
        mieux.map(|m| (m.1, m.2, m.3))
    }
    fn poser(&mut self, f: &Facon, (x, z): (i32, i32), haut: f64) {
        for (i, k) in &f.sol {
            self.h[((z + k) * self.n.0 + x + i) as usize] = haut;
        }
    }
}

/// Les petites choses pareilles se tiennent en paquet : autant qu'il en entre dans un carre de la grille.
fn paquet(b: [f64; 3], n: u32) -> ([f64; 3], [u32; 3]) {
    let k = [((PAS / b[0]) as u32).max(1), ((PAS / b[1]) as u32).max(1), 1];
    let mut k = [k[0].min(n), k[1].min(n), 1];
    k[2] = n.div_ceil(k[0] * k[1]).min(((PAS / b[2]) as u32).max(1));
    ([b[0] * k[0] as f64, b[1] * k[1] as f64, b[2] * k[2] as f64], k)
}

/// En combien de morceaux se pose cette pile, et la boite de chacun : autant que d'unites ; le vrac, lui, se tasse la ou il y a de la place.
pub fn unites(st: &Stack) -> (u32, [f64; 3]) {
    let b = taille::boite(st);
    if st.id != crate::apport::LOT && st.id != crate::apport::CHUTE {
        return (st.n as u32, b);
    }
    let v = taille::vrac(st).unwrap_or_else(|| b.iter().product());
    let n = (v / MORCEAU).ceil().clamp(1.0, 96.0);
    if n == 1.0 {
        return (1, b);
    }
    // (Ses morceaux se touchent : leur cote tombe juste sur la grille.)
    let c = ((v / n / 0.8).cbrt() / PAS).round().max(1.0) * PAS;
    (n as u32, [c, c, v / n / (c * c)])
}
/// Ce que fait un morceau de vrac, au plus (m3).
const MORCEAU: f64 = 0.002;

/// Arrime tout ce que tient ce creux, dans l'ordre. Rend chaque unite posee, et combien n'ont pas trouve de place.
fn essayer(d: &Dedans, l: &[(u8, Stack)], garder: bool) -> (Vec<Pose>, u32) {
    let mut r = Relief::neuf(d);
    let mut poses: Vec<(Pose, usize)> = Vec::new();
    let mut sols: Vec<Vec<usize>> = Vec::new();
    let mut dehors = 0;
    for (case, st) in l {
        let (n, b) = unites(st);
        let mut rang = 0u32;
        // Les facons de poser ce paquet, et ou l'on a mis le precedent.
        let mut choix: Vec<Facon> = Vec::new();
        let mut avant: Option<([u32; 3], usize, (i32, i32), f64)> = None;
        while rang < n {
            let reste = n - rang;
            let (g, k) = paquet(b, reste);
            let par = (k[0] * k[1] * k[2]).min(reste);
            if avant.is_none_or(|a| a.0 != k) {
                (choix, avant) = (facons(d, g), None);
            }
            let ici = avant.and_then(|(_, q, p, bas)| Some((q, r.suivante(&choix[q], p, bas)?, bas))).or_else(|| r.chercher(d, &choix));
            avant = ici.map(|(q, p, bas)| (k, q, p, bas));
            let Some((q, (x, z), bas)) = ici else {
                dehors += reste;
                if !garder {
                    return (Vec::new(), dehors);
                }
                break;
            };
            let f = &choix[q];
            r.poser(f, (x, z), bas + f.boite[1]);
            if garder {
                let sol: Vec<usize> = f.sol.iter().map(|(i, k)| ((z + k) * r.n.0 + x + i) as usize).collect();
                let (cx, cz) = ((x as f64 + f.l.0 as f64 / 2.0 - r.n.0 as f64 / 2.0) * PAS, (z as f64 + f.l.1 as f64 / 2.0 - r.n.1 as f64 / 2.0) * PAS);
                // Dans son paquet, chacune a son coin.
                let (un, c) = (f.axes.map(|a| b[a]), f.axes.map(|a| k[a]));
                for j in 0..par {
                    let (a, reste) = (j % c[0], j / c[0]);
                    let (e, y) = (reste % c[2], reste / c[2]);
                    let (u, v) = ((a as f64 + 0.5) * un[0] - f.boite[0] / 2.0, (e as f64 + 0.5) * un[2] - f.boite[2] / 2.0);
                    let (cs, sn) = (f.tour.cos(), f.tour.sin());
                    let (dx, dz) = (u * cs + v * sn, v * cs - u * sn);
                    poses.push((Pose {
                        case: *case, rang: (rang + j) as u8,
                        ou: [cx + dx, bas + y as f64 * un[1], cz + dz].map(|v| v as f32), boite: un.map(|v| v as f32), tour: f.tour as f32, vue: false,
                    }, sols.len()));
                }
                sols.push(sol);
            }
            rang += par;
        }
    }
    // Ce que l'on voit d'en haut, et par devant. (Peu de choses : on les montre toutes, il reste des jours entre elles.)
    let peu = poses.len() < 300;
    let devant: Vec<f64> = (0..r.h.len()).map(|c| {
        let suite = c + r.n.0 as usize;
        r.h.get(suite).copied().filter(|h| h.is_finite()).unwrap_or(0.0)
    }).collect();
    for (p, s) in &mut poses {
        let haut = p.ou[1] as f64 + p.boite[1] as f64;
        p.vue = peu || sols[*s].iter().any(|c| haut > r.h[*c] - 0.004 || haut > devant[*c]);
    }
    (poses.into_iter().map(|p| p.0).collect(), dehors)
}
/// Ce que tient ce creux, dans l'ordre ou on l'y a mis ; les plus grandes d'abord si l'ordre ne suffit pas.
fn listes(l: &[Slot]) -> [Vec<(u8, Stack)>; 2] {
    let a: Vec<(u8, Stack)> = l.iter().enumerate().filter_map(|(k, s)| Some((k as u8, (*s)?))).filter(|x| x.1.id != items::LOCKED_SLOT).collect();
    let mut b = a.clone();
    b.sort_by(|x, y| {
        let (p, q) = (unites(&x.1).1, unites(&y.1).1);
        (q[0] * q[1]).total_cmp(&(p[0] * p[1])).then(q[2].total_cmp(&p[2]))
    });
    [a, b]
}
/// Chaque unite a sa place, telle qu'on la voit ; et combien debordent (d'un rangement d'avant, trop plein).
pub fn arrimer(d: &Dedans, l: &[Slot]) -> (Vec<Pose>, u32) {
    let [a, b] = listes(l);
    let (p, n) = essayer(d, &a, true);
    if n == 0 {
        return (p, 0);
    }
    let (q, m) = essayer(d, &b, true);
    if m < n { (q, m) } else { (p, n) }
}
/// Ce que tiennent les sacs et les boites que l'on porte, sous leur cle : ils pesent ce qu'ils contiennent.
static CONTENUS: RwLock<Option<HashMap<u64, f64>>> = RwLock::new(None);
pub fn retenir(cle: u64, l: impl IntoIterator<Item = Stack>) {
    if cle != 0 {
        let kg = l.into_iter().filter(|s| s.id != items::LOCKED_SLOT).map(|s| pesee::kilos(&s) * s.n as f64).sum();
        CONTENUS.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(cle, kg);
    }
}
/// Les kilos que tient ce sac, cette boite, si l'on en sait le contenu.
pub fn dedans_kg(st: &Stack) -> f64 {
    if st.art == 0 || !(crate::kinchaku::is(st.id) || crate::jubako::is_item(st.id)) {
        return 0.0;
    }
    CONTENUS.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&st.art).copied()).unwrap_or(0.0)
}
/// Les kilos de tout ce qu'il y a la.
pub fn kilos(l: &[Slot]) -> f64 {
    l.iter().flatten().filter(|s| s.id != items::LOCKED_SLOT).fold(0.0, |t, s| t + pesee::kilos(s) * s.n as f64)
}
/// Les litres que prennent leurs boites.
pub fn litres(l: &[Slot]) -> f64 {
    l.iter().flatten().filter(|s| s.id != items::LOCKED_SLOT).fold(0.0, |t, s| t + taille::litres(s) * s.n as f64)
}

fn cle(d: &Dedans, l: &[Slot]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut m = |x: u64| h = (h ^ x).wrapping_mul(0x100_0000_01b3).rotate_left(23);
    d.dims.iter().for_each(|x| m(x.to_bits()));
    m(d.charge.to_bits() ^ d.rond as u64);
    for s in l.iter().flatten().filter(|s| s.id != items::LOCKED_SLOT) {
        m((s.id as u64) << 8 | s.n as u64);
        m(s.art);
    }
    h
}
/// Tout cela tient-il dans ce creux ?
pub fn tient(d: &Dedans, l: &[Slot]) -> bool {
    if l.iter().all(|s| s.is_none()) {
        return true;
    }
    if kilos(l) > d.charge * (1.0 + 1e-9) || litres(l) > d.litres() {
        return false;
    }
    thread_local!(static VUS: RefCell<HashMap<u64, bool>> = RefCell::new(HashMap::new()));
    let k = cle(d, l);
    if let Some(v) = VUS.with(|m| m.borrow().get(&k).copied()) {
        return v;
    }
    let [a, b] = listes(l);
    let v = essayer(d, &a, false).1 == 0 || essayer(d, &b, false).1 == 0;
    VUS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4096 {
            m.clear();
        }
        m.insert(k, v);
    });
    v
}

/// Range ces unites avec ce qui leur ressemble, ou plus loin : la liste s'allonge s'il le faut.
fn pousser(l: &mut Vec<Slot>, st: Stack) {
    let mut reste = items::add_to(l, st);
    while let Some(s) = reste {
        l.push(None);
        reste = items::add_to(l, s);
    }
}
fn avec(l: &[Slot], st: Stack) -> Vec<Slot> {
    let mut v = l.to_vec();
    pousser(&mut v, st);
    v
}
/// Combien de ces unites y entrent encore.
pub fn combien(d: &Dedans, l: &[Slot], st: &Stack) -> u8 {
    let va = |n: u8| {
        let v = avec(l, Stack { n, ..*st });
        v.len() <= COMPTES.max(l.len()) && tient(d, &v)
    };
    let kg = pesee::kilos(st);
    let place = if kg > 0.0 { ((d.charge - kilos(l)) / kg * (1.0 + 1e-9)).floor().clamp(0.0, 255.0) as u8 } else { 255 };
    let n = st.n.min(place);
    if n == 0 || !va(1) {
        return 0;
    }
    if va(n) {
        return n;
    }
    // Entre une, qui entre, et toutes, qui n'entrent pas.
    let (mut bon, mut trop) = (1, n);
    while trop - bon > 1 {
        let m = bon + (trop - bon) / 2;
        if va(m) { bon = m } else { trop = m }
    }
    bon
}
/// Pourquoi pas une seule n'entre ; rien si une entre.
pub fn refus(d: &Dedans, l: &[Slot], st: &Stack) -> Option<Refus> {
    let un = Stack { n: 1, ..*st };
    if facons(d, unites(&un).1).is_empty() {
        return Some(Refus::TropGrand);
    }
    if kilos(l) + pesee::kilos(&un) > d.charge {
        return Some(Refus::TropLourd);
    }
    (combien(d, l, &un) == 0).then_some(Refus::Plein)
}
/// Ce qui reste d'un creux, en gros : de quoi dire tout de suite ce qui, a coup sur, n'entrera pas.
#[derive(Clone, Copy)]
pub struct Reste {
    d: Dedans,
    kg: f64,
    litres: f64,
}
impl Reste {
    pub fn de(d: Dedans, l: &[Slot]) -> Reste {
        Reste { d, kg: d.charge - kilos(l), litres: d.litres() - litres(l) }
    }
    pub fn refuse(&self, st: &Stack) -> bool {
        pesee::kilos(st) > self.kg || taille::litres(st) > self.litres || facons(&self.d, unites(st).1).is_empty()
    }
}
/// Ou irait une unite de plus.
pub fn placer(d: &Dedans, l: &[Slot], st: &Stack) -> Result<Pose, Refus> {
    let un = Stack { n: 1, ..*st };
    if let Some(r) = refus(d, l, &un) {
        return Err(r);
    }
    let v = avec(l, un);
    // C'est la derniere de la case qui en a une de plus.
    let case = (0..v.len()).find(|k| v[*k].map_or(0, |s| s.n) > l.get(*k).copied().flatten().map_or(0, |s| s.n)).unwrap_or(0);
    let rang = v[case].map_or(0, |s| s.n - 1);
    arrimer(d, &v).0.into_iter().find(|p| (p.case as usize, p.rang) == (case, rang)).ok_or(Refus::Plein)
}
/// Y met ce qui y entre ; rend ce qui reste dans les mains.
pub fn ajouter(d: &Dedans, l: &mut Vec<Slot>, st: Stack) -> Option<Stack> {
    let n = combien(d, l, &st);
    if n > 0 {
        pousser(l, Stack { n, ..st });
    }
    (st.n > n).then_some(Stack { n: st.n - n, ..st })
}
/// Verse du vrac dans ce creux : sur son pareil s'il y en a, ce qui en tient. Rend le reste.
pub fn verser(d: &Dedans, l: &mut Vec<Slot>, st: Stack) -> Option<Stack> {
    use crate::portage as pt;
    let Some((de, kg)) = pt::divise(&st) else { return ajouter(d, l, st) };
    let ici = l.iter().position(|s| s.is_some_and(|x| pt::meme_vrac(&x, &st)));
    let deja = ici.and_then(|k| l[k].as_ref().and_then(pt::divise)).map_or(0.0, |x| x.1);
    let essai = |l: &[Slot], x: f64| {
        let mut v = l.to_vec();
        let m = pt::morceau(&de, deja + x);
        match ici {
            Some(k) => v[k] = m,
            None => v.push(m),
        }
        (m.is_some() && tient(d, &v)).then_some(v)
    };
    let (mut bon, mut trop, mut garde) = (0.0, kg.min(d.charge - kilos(l)).min(pt::PLUS_GROS - deja), None);
    if trop > 1e-3 {
        garde = essai(l, trop);
        if garde.is_some() {
            bon = trop;
        } else {
            for _ in 0..12 {
                let m = (bon + trop) / 2.0;
                match essai(l, m) {
                    Some(v) => (bon, garde) = (m, Some(v)),
                    None => trop = m,
                }
            }
        }
    }
    let Some(mut v) = garde.filter(|_| bon > 1e-3) else { return Some(st) };
    // (Une case vide d'abord, si la liste en a.)
    if ici.is_none() {
        if let Some(k) = v[..v.len() - 1].iter().position(|s| s.is_none()) {
            v[k] = v.pop().flatten();
        }
    }
    *l = v;
    if kg - bon < 5e-4 { None } else { pt::morceau(&de, kg - bon) }
}
/// Ne garde que ce qui tient : ce que l'on trouve dans un coffre y est entre un jour.
pub fn caler(d: &Dedans, l: &mut [Slot]) {
    let mut garde: Vec<Slot> = Vec::new();
    for s in l.iter_mut() {
        let Some(st) = *s else { continue };
        let n = combien(d, &garde, &st);
        *s = (n > 0).then_some(Stack { n, ..st });
        garde.push(*s);
    }
}
/// Le meme, de ce que l'on vient de tirer au sort : ce qui ne se trouve qu'une fois y garde sa place, le reste s'y met autour.
pub fn cale(d: &Dedans, mut l: Vec<Slot>) -> Vec<Slot> {
    let mut m = l.clone();
    let mut ordre: Vec<usize> = (0..l.len()).collect();
    ordre.sort_by_key(|k| l[*k].is_none_or(|s| items::max_stack(s.id) > 1));
    let mut dedans: Vec<Slot> = ordre.iter().map(|k| l[*k]).collect();
    caler(d, &mut dedans);
    for (k, s) in ordre.into_iter().zip(dedans) {
        m[k] = s;
    }
    if tient(d, &m) {
        return m;
    }
    caler(d, &mut l);
    l
}
/// A quel point il est plein (0 a 1) : de place ou de poids, le premier des deux.
pub fn plein(d: &Dedans, l: &[Slot]) -> f64 {
    // (Des boites posees les unes sur les autres laissent toujours un cinquieme de vide.)
    (kilos(l) / d.charge).max(litres(l) / (0.8 * d.litres())).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self as it, Id};

    fn st(id: Id, n: u8) -> Stack {
        Stack::new(id, n)
    }

    /// Un bloc d'un metre n'entre pas dans un coffre d'un metre ; une epee s'y couche en travers ; cinq cents kilos de lingots le chargent.
    #[test]
    fn rien_ne_retrecit() {
        let mut l: Vec<Slot> = vec![None; 27];
        let pierre = st(bl::STONE as Id, 64);
        assert_eq!(refus(&COFFRE, &l, &pierre), Some(Refus::TropGrand));
        assert_eq!(ajouter(&COFFRE, &mut l, pierre), Some(pierre));
        assert_eq!(ajouter(&CHARIOT, &mut vec![None; 54], st(bl::STONE as Id, 1)), Some(st(bl::STONE as Id, 1)), "deux tonnes six : trop pour un chariot");
        assert_eq!(refus(&CHARIOT, &[], &st(bl::STONE as Id, 1)), Some(Refus::TropLourd));
        assert!(ajouter(&COFFRE, &mut l, st(it::tool_id(it::SWORD, 2), 1)).is_none());
        // Les lingots : autant que le bois en porte, chacun a sa place.
        let mut n = 0;
        loop {
            let r = ajouter(&COFFRE, &mut l, st(it::IRON_INGOT, 64));
            n += 64 - r.map_or(0, |r| r.n as u32);
            if r.is_some() {
                break;
            }
        }
        assert!((450..510).contains(&n), "{n} lingots");
        assert_eq!(refus(&COFFRE, &l, &st(it::IRON_INGOT, 1)), Some(Refus::TropLourd));
        let (p, dehors) = arrimer(&COFFRE, &l);
        assert_eq!((p.len() as u32, dehors), (n + 1, 0));
        assert!(p.iter().filter(|p| p.vue).count() < p.len(), "ceux du dessous se cachent");
    }

    /// Chaque unite posee reste dans le creux, et aucune n'entre dans une autre.
    #[test]
    fn chacune_a_sa_place() {
        for d in [COFFRE, DOUBLE, TONNEAU, JUBAKO, TREMIE, LANCEUR, CHARIOT, SAC_A_DOS] {
            let mut l: Vec<Slot> = Vec::new();
            let mut alea = 77u64;
            let mut de = |n: u64| {
                alea = alea.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                (alea >> 33) % n
            };
            let choses = [it::APPLE, it::IRON_INGOT, it::tool_id(it::PICK, 2), it::BOOK, it::STICK, it::BUCKET, it::armor_id(it::BODY, 2), it::GOLD_INGOT, it::BREAD, it::DIAMOND, it::ARROW, it::COAL];
            for _ in 0..60 {
                let s = st(choses[de(choses.len() as u64) as usize], 1 + de(9) as u8);
                let _ = ajouter(&d, &mut l, Stack { n: s.n.min(it::max_stack(s.id)), ..s });
            }
            let (p, dehors) = arrimer(&d, &l);
            assert_eq!(dehors, 0, "{d:?}");
            assert_eq!(p.len() as u32, l.iter().flatten().map(|s| s.n as u32).sum::<u32>());
            assert!(!p.is_empty() && kilos(&l) <= d.charge);
            let coins = |q: &Pose| {
                let (c, s) = (q.tour.cos(), q.tour.sin());
                [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(u, v): (f32, f32)| {
                    let (u, v) = (u * q.boite[0], v * q.boite[2]);
                    (q.ou[0] + u * c + v * s, q.ou[2] + v * c - u * s)
                })
            };
            for (k, a) in p.iter().enumerate() {
                assert!(a.ou[1] + a.boite[1] <= d.dims[1] as f32 + 0.002, "{d:?} {a:?}");
                for (x, z) in coins(a) {
                    assert!(x.abs() <= d.dims[0] as f32 / 2.0 + 0.03 && z.abs() <= d.dims[2] as f32 / 2.0 + 0.03, "{d:?} {a:?}");
                }
                for b in &p[k + 1..] {
                    let droit = |q: &Pose| (q.tour.sin() * q.tour.cos()).abs() < 1e-3;
                    let dy = (a.ou[1] + a.boite[1]).min(b.ou[1] + b.boite[1]) - a.ou[1].max(b.ou[1]);
                    if dy > 0.002 && droit(a) && droit(b) {
                        let bord = |q: &Pose| coins(q).iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |m, c| [m[0].min(c.0), m[1].min(c.1), m[2].max(c.0), m[3].max(c.1)]);
                        let (m, n) = (bord(a), bord(b));
                        let (dx, dz) = (m[2].min(n[2]) - m[0].max(n[0]), m[3].min(n[3]) - m[1].max(n[1]));
                        assert!(dx < 0.003 || dz < 0.003, "{a:?} dans {b:?} : {dx} {dz} {dy}");
                    }
                }
            }
        }
    }

    /// Ce que l'on trouve dans un coffre y tient ; et l'on n'attend pas devant un coffre plein.
    #[test]
    fn un_butin_se_cale_et_tout_va_vite() {
        let mut l = vec![Some(st(bl::STONE as Id, 9)), Some(st(it::DIAMOND, 3)), None, Some(st(it::IRON_INGOT, 5))];
        caler(&COFFRE, &mut l);
        assert_eq!(l, vec![None, Some(st(it::DIAMOND, 3)), None, Some(st(it::IRON_INGOT, 5))]);
        let t = std::time::Instant::now();
        let mut plein: Vec<Slot> = Vec::new();
        while plein.len() < 60 && ajouter(&DOUBLE, &mut plein, st(it::APPLE, 64)).is_none() {}
        let n: u32 = plein.iter().flatten().map(|s| s.n as u32).sum();
        println!("{n} pommes, {:.0} L, {:.0} kg, {} ms", litres(&plein), kilos(&plein), t.elapsed().as_millis());
        assert!(n > 300 && plein_a(&plein) > 0.6);
        assert_eq!(plein.iter().flatten().map(|s| s.n as u32).sum::<u32>() as usize, arrimer(&DOUBLE, &plein).0.len());
    }
    fn plein_a(l: &[Slot]) -> f64 {
        super::plein(&DOUBLE, l)
    }
}
