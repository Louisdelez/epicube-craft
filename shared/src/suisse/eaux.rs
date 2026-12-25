//! Les eaux de la Suisse (lot A6) : les lacs profonds, et les torrents qui descendent du front des glaciers (ou de la
//! neige des cimes) jusqu'au lac, de marche en marche ; la ou la pente se raidit, l'eau tombe en cascade. Un torrent
//! qui ne trouve aucun lac s'arrete dans le creux ou il bute, et y creuse le sien : un lac de montagne.
//!
//! Le relief brut (`relief::colonne`) ne sait rien de tout cela : `colonne` le retouche, merveilles comprises, et tout
//! le pays (le chunk, le sol des villages, les arbres) passe par elle. Les torrents se tracent sur le relief brut ; ils
//! ne dependent donc ni d'eux-memes ni des villages.
use super::contrees::{self, CIMES, GRAND_GLACIER};
use super::relief::{self, Colonne, Trait};
use crate::gen::Seed;
use crate::util::hash;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Un carre de `PAS` blocs a un torrent au plus.
pub const PAS: i32 = 320;
/// Le plus de pas d'un torrent (de quatre a douze blocs chacun).
const MAX_PAS: usize = 240;
/// Jusqu'ou un torrent s'eloigne de son carre.
const PORTEE: i32 = MAX_PAS as i32 * 4 + 40;
/// Une tuile de colonnes et les morceaux de torrents qui la touchent.
const TUILE: i32 = 64;

/// Un lac creuse par un torrent au bout de sa course.
#[derive(Clone, Debug)]
pub struct Lac {
    pub c: [f64; 2],
    pub r: f64,
    /// Le niveau de l'eau (absolu) et la profondeur au milieu.
    pub niveau: i32,
    pub creux: f64,
}

#[derive(Clone, Debug)]
pub struct Torrent {
    /// Il sort d'un glacier (sinon, de la neige des cimes).
    pub glacier: bool,
    /// La langue du glacier, de haut en bas jusqu'au front : x, sol, z. La grotte de glace la remonte.
    pub langue: Vec<[f64; 3]>,
    /// Le lit, du front au lac : x, niveau de l'eau (absolu), z.
    pub lit: Vec<[f64; 3]>,
    /// Le lac qu'il a creuse ; None : il finit dans un lac, un fleuve ou la mer.
    pub lac: Option<Lac>,
    pub boite: [i32; 4],
}

impl Torrent {
    /// La premiere colonne du lit, au front du glacier.
    pub fn front(&self) -> [i32; 3] {
        let p = self.lit[0];
        [p[0].floor() as i32, p[1] as i32, p[2].floor() as i32]
    }

    /// La derniere colonne du lit, dans le lac.
    pub fn bout(&self) -> [i32; 3] {
        let p = self.lit[self.lit.len() - 1];
        [p[0].floor() as i32, p[1] as i32, p[2].floor() as i32]
    }

    /// La demi-largeur du lit au pas `i` : un ruisseau au front, plus large en bas.
    fn large(&self, i: usize) -> f64 {
        1.2 + 1.1 * i as f64 / self.lit.len().max(1) as f64
    }
}

fn eau_ici(seed: Seed, c: &Colonne) -> Option<i32> {
    if c.eau > c.h {
        Some(c.eau)
    } else if c.h < seed.sea() || c.riviere {
        Some(seed.sea())
    } else {
        None
    }
}

/// Trace le torrent de ce carre, s'il y en a un.
fn tracer(seed: Seed, gx: i32, gz: i32) -> Option<Torrent> {
    let r = hash(gx, 0x5E10, gz, seed.n);
    // La source : un glacier de preference, sinon la neige des cimes (un carre sur deux).
    let mut source = None;
    for k in 0..28 {
        let q = hash(gx, 0x5E11 + k, gz, seed.n);
        let (x, z) = (gx * PAS + (q % PAS as u32) as i32, gz * PAS + (q / 1024 % PAS as u32) as i32);
        let col = relief::colonne(seed, x, z);
        match contrees::contree(seed, x, z, &col) {
            GRAND_GLACIER => {
                source = Some((x, z, true));
                break;
            }
            CIMES if source.is_none() && r % 2 == 0 => source = Some((x, z, false)),
            _ => {}
        }
    }
    let (x, z, glacier) = source?;
    let col = |x: f64, z: f64| relief::colonne(seed, x.floor() as i32, z.floor() as i32);
    let neige = |x: f64, z: f64, c: &Colonne| matches!(contrees::contree(seed, x.floor() as i32, z.floor() as i32, c), GRAND_GLACIER | CIMES);
    let (mut x, mut z) = (x as f64 + 0.5, z as f64 + 0.5);
    let mut h = col(x, z).h;
    let mut cap: Option<f64> = None;
    let (mut langue, mut lit): (Vec<[f64; 3]>, Vec<[f64; 3]>) = (vec![[x, h as f64, z]], Vec::new());
    let mut fin_dans_l_eau = None;
    for _ in 0..MAX_PAS + 120 {
        let sur_la_neige = lit.is_empty();
        // Le pas le plus bas autour, de preference droit devant ; plus loin si tout est plat.
        let anneaux: &[f64] = if sur_la_neige { &[4.0, 8.0, 12.0, 16.0, 24.0] } else { &[4.0, 8.0, 12.0] };
        let mut choix: Option<(f64, f64, f64, Colonne)> = None;
        for &loin in anneaux {
            for k in 0..16 {
                let a = k as f64 * std::f64::consts::TAU / 16.0;
                let (nx, nz) = (x + a.cos() * loin, z + a.sin() * loin);
                let c = col(nx, nz);
                if c.h >= h {
                    continue;
                }
                let note = c.h as f64 + cap.map_or(0.0, |p| 1.5 * (1.0 - (a - p).cos()));
                if choix.as_ref().is_none_or(|b| note < b.0) {
                    choix = Some((note, nx, nz, c));
                }
            }
            if choix.is_some() {
                break;
            }
        }
        let Some((_, nx, nz, c)) = choix else { break };
        cap = Some((nz - z).atan2(nx - x));
        (x, z, h) = (nx, nz, c.h);
        // On ne traverse ni une merveille ni le chemin des cols.
        if super::merveilles::dedans(seed, x as i32, z as i32, 24) || c.trait_ == Trait::Chemin {
            return None;
        }
        if sur_la_neige {
            if neige(x, z, &c) {
                langue.push([x, h as f64, z]);
                continue;
            }
        }
        if let Some(e) = eau_ici(seed, &c) {
            fin_dans_l_eau = Some((x, z, e));
            break;
        }
        let niveau = lit.last().map_or(h - 1, |p: &[f64; 3]| (p[1] as i32).min(h - 1));
        lit.push([x, niveau as f64, z]);
        if lit.len() >= MAX_PAS {
            break;
        }
    }
    if lit.len() < 3 {
        return None;
    }
    let bas = lit[lit.len() - 1][1] as i32;
    let lac = match fin_dans_l_eau {
        Some((x, z, e)) => {
            lit.push([x, bas.min(e) as f64, z]);
            None
        }
        None => {
            // Le creux ou il bute : il y creuse son lac, aussi haut que ses bords le permettent.
            let [cx, _, cz] = lit[lit.len() - 1];
            let rayon = 8.0 + (r >> 20 & 7) as f64;
            let mut bord = i32::MAX;
            let n = (rayon + 2.0) as i32;
            for dz in -n..=n {
                for dx in -n..=n {
                    let (px, pz) = (cx.floor() as i32 + dx, cz.floor() as i32 + dz);
                    let d = ((px as f64 + 0.5 - cx).powi(2) + (pz as f64 + 0.5 - cz).powi(2)).sqrt();
                    if (rayon..rayon + 1.6).contains(&d) {
                        bord = bord.min(relief::colonne(seed, px, pz).h);
                    }
                }
            }
            let niveau = bord.min(bas);
            Some(Lac { c: [cx, cz], r: rayon, niveau, creux: 4.0 + rayon * 0.35 })
        }
    };
    let tout = langue.iter().chain(&lit);
    let (mut b, mut ma) = ([i32::MAX; 2], [i32::MIN; 2]);
    for p in tout {
        b = [b[0].min(p[0] as i32), b[1].min(p[2] as i32)];
        ma = [ma[0].max(p[0] as i32), ma[1].max(p[2] as i32)];
    }
    let marge = 6 + lac.as_ref().map_or(0, |l| l.r as i32 + 2);
    let boite = [b[0] - marge, b[1] - marge, ma[0] + marge, ma[1] + marge];
    Some(Torrent { glacier, langue, lit, lac, boite })
}

type Vus<K, V> = RefCell<HashMap<K, V>>;

thread_local! {
    static TORRENTS: Vus<(Seed, i32, i32), Option<Rc<Torrent>>> = RefCell::default();
    #[allow(clippy::type_complexity)]
    static TUILES: Vus<(Seed, i32, i32), Rc<Vec<(Rc<Torrent>, Vec<usize>)>>> = RefCell::default();
}

/// Le torrent de ce carre.
pub fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Torrent>> {
    if let Some(t) = TORRENTS.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return t;
    }
    let t = tracer(seed, gx, gz).map(Rc::new);
    TORRENTS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 2048 {
            c.clear();
        }
        c.insert((seed, gx, gz), t.clone());
    });
    t
}

/// Les torrents dont la boite touche ce rectangle.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Torrent>> {
    let mut v = Vec::new();
    for gz in (z0 - PORTEE).div_euclid(PAS)..=(z1 + PORTEE).div_euclid(PAS) {
        for gx in (x0 - PORTEE).div_euclid(PAS)..=(x1 + PORTEE).div_euclid(PAS) {
            v.extend(de_la_case(seed, gx, gz).filter(|t| t.boite[0] <= x1 && t.boite[2] >= x0 && t.boite[1] <= z1 && t.boite[3] >= z0));
        }
    }
    v
}

/// Les morceaux de lit qui touchent une tuile.
fn tuile(seed: Seed, tx: i32, tz: i32) -> Rc<Vec<(Rc<Torrent>, Vec<usize>)>> {
    if let Some(t) = TUILES.with(|c| c.borrow().get(&(seed, tx, tz)).cloned()) {
        return t;
    }
    let (x0, z0) = (tx * TUILE, tz * TUILE);
    let (x1, z1) = (x0 + TUILE - 1, z0 + TUILE - 1);
    let v: Vec<_> = autour(seed, x0, z0, x1, z1)
        .into_iter()
        .map(|t| {
            let pres = |p: &[f64; 3], m: f64| p[0] >= x0 as f64 - m && p[0] <= x1 as f64 + m && p[2] >= z0 as f64 - m && p[2] <= z1 as f64 + m;
            let morceaux = (0..t.lit.len().saturating_sub(1)).filter(|i| pres(&t.lit[*i], 16.0) || pres(&t.lit[i + 1], 16.0)).collect();
            (t, morceaux)
        })
        .collect();
    let v = Rc::new(v);
    TUILES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert((seed, tx, tz), v.clone());
    });
    v
}

/// La colonne retouchee : les merveilles, les lacs approfondis, les torrents et leurs lacs.
pub fn colonne(seed: Seed, x: i32, z: i32) -> Colonne {
    let mut c = relief::colonne(seed, x, z);
    let mer = seed.sea();
    super::merveilles::relief(seed, x, z, &mut c);
    // Les grands lacs sont profonds : le Leman passe trois cents metres.
    if c.h < mer && matches!(c.trait_, Trait::Lac | Trait::LacFalaises | Trait::LacDuSud) {
        c.h = (mer - ((mer - c.h) as f64 * 1.8) as i32).max(mer - 60).max(14);
    } else if c.trait_ == Trait::LacHaut && c.eau > c.h {
        c.h = (c.eau - (c.eau - c.h) * 2).max(14);
    }
    if c.eau > c.h || c.h < mer || c.riviere {
        return c;
    }
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    for (t, morceaux) in tuile(seed, x.div_euclid(TUILE), z.div_euclid(TUILE)).iter() {
        if x < t.boite[0] || x > t.boite[2] || z < t.boite[1] || z > t.boite[3] {
            continue;
        }
        if let Some(l) = &t.lac {
            let d = ((fx - l.c[0]).powi(2) + (fz - l.c[1]).powi(2)).sqrt();
            if d < l.r {
                // Le chemin des cols passe sur une digue, au ras de l'eau (G9).
                if c.trait_ == Trait::Chemin {
                    c.h = l.niveau;
                    return c;
                }
                let fond = (l.niveau as f64 - 1.0 - l.creux * (1.0 - (d / l.r).powi(2))).round() as i32;
                c.h = c.h.min(fond);
                (c.eau, c.trait_, c.riviere) = (l.niveau, Trait::LacHaut, true);
                return c;
            }
        }
        let mut niveau = None;
        for &i in morceaux {
            let (a, b) = (t.lit[i], t.lit[i + 1]);
            let (ux, uz) = (b[0] - a[0], b[2] - a[2]);
            let l2 = (ux * ux + uz * uz).max(1e-6);
            let s = (((fx - a[0]) * ux + (fz - a[2]) * uz) / l2).clamp(0.0, 1.0);
            let d = ((fx - a[0] - ux * s).powi(2) + (fz - a[2] - uz * s).powi(2)).sqrt();
            let w = t.large(i);
            if d < w {
                let n = (a[1] + (b[1] - a[1]) * s).round() as i32;
                let creux = if d < w * 0.5 { 2 } else { 1 };
                niveau = Some(niveau.map_or((n, creux), |(m, k): (i32, i32)| (m.max(n), k.max(creux))));
            }
        }
        if let Some((n, creux)) = niveau {
            if c.trait_ == Trait::Chemin {
                c.h = c.h.max(n);
                return c;
            }
            c.h = c.h.min(n - creux);
            (c.eau, c.riviere) = (n, true);
            return c;
        }
    }
    c
}

/// Un torrent ou son lac passe-t-il ici ? Rien n'y pousse.
pub fn mouille(seed: Seed, x: i32, z: i32) -> bool {
    let c = colonne(seed, x, z);
    c.eau > c.h && c.eau > seed.sea()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::blocks::*;
    use crate::chunk::Chunk;
    use crate::terre::{graine, SUISSE};

    /// Les torrents d'un pan des Hautes Alpes.
    pub(crate) fn torrents(seed: Seed) -> Vec<Rc<Torrent>> {
        // Les Hautes Alpes de la premiere traversee : u de 3456 a 4864, z = u - 1260.
        let mut v = Vec::new();
        for gz in (2300 / PAS)..(3500 / PAS) {
            for gx in -8..8 {
                v.extend(de_la_case(seed, gx, gz));
            }
        }
        v
    }

    /// A6 : un torrent se suit du front du glacier jusqu'au lac ; l'eau est la, bloc a bloc, dans les chunks.
    #[test]
    fn un_torrent_se_suit_du_glacier_jusqu_au_lac() {
        let mut suivis = 0;
        let mut lignes = Vec::new();
        for g in [7u32, 2026, 99_173] {
            let seed = graine(Seed::current(g), SUISSE);
            let tous = torrents(seed);
            let glaciers: Vec<_> = tous.iter().filter(|t| t.glacier).cloned().collect();
            assert!(glaciers.len() >= 3, "graine {g} : {} torrents de glacier sur {}", glaciers.len(), tous.len());
            let creuses = glaciers.iter().filter(|t| t.lac.is_some()).count();
            lignes.push(format!("graine {g} : {} torrents, {} de glacier, {creuses} finissent dans leur propre lac", tous.len(), glaciers.len()));
            let choisis: Vec<Torrent> = glaciers.iter().take(4).map(|t| (**t).clone()).collect();
            let bons = crate::util::en_parallele(&choisis, |t| suivre(seed, t));
            for (t, b) in choisis.iter().zip(&bons) {
                assert!(b.is_ok(), "graine {g}, torrent du front {:?} : {}", t.front(), b.as_ref().unwrap_err());
                suivis += 1;
            }
        }
        assert!(suivis >= 9);
        println!("{}", lignes.join("\n"));
    }

    /// Suit un torrent dans les chunks : le front touche le glacier, chaque pas est de l'eau, et le bout est un lac.
    fn suivre(seed: Seed, t: &Torrent) -> Result<(), String> {
        let chunks: RefCell<HashMap<(i32, i32), Chunk>> = RefCell::default();
        let get = |x: i32, y: i32, z: i32| {
            let k = (x.div_euclid(16), z.div_euclid(16));
            chunks.borrow_mut().entry(k).or_insert_with(|| crate::suisse::chunk(seed, k.0, k.1)).get(x.rem_euclid(16) as usize, y as usize, z.rem_euclid(16) as usize)
        };
        let f = t.front();
        let pres_du_glacier = (-6..=6).any(|dx| (-6..=6).any(|dz| crate::suisse::colonne(seed, f[0] + dx, f[2] + dz).1 == GRAND_GLACIER));
        if !pres_du_glacier {
            return Err("le front est loin du glacier".into());
        }
        // Le premier pas sort de la grotte de glace (`glaciers`) : on le suit depuis le suivant.
        for w in t.lit.windows(2).skip(1) {
            for k in 0..4 {
                let s = k as f64 / 4.0;
                let (x, z) = ((w[0][0] + (w[1][0] - w[0][0]) * s).floor() as i32, (w[0][2] + (w[1][2] - w[0][2]) * s).floor() as i32);
                let c = colonne(seed, x, z);
                let b = get(x, c.eau, z);
                if c.eau <= c.h || !matches!(b, WATER | ICE) {
                    return Err(format!("a sec en ({x}, {}, {z}) : {b}", c.eau));
                }
            }
        }
        // Le bout : un lac, de l'eau sur au moins cinquante colonnes autour.
        let b = t.bout();
        let lac = (-10..=10).flat_map(|dx| (-10..=10).map(move |dz| (dx, dz))).filter(|(dx, dz)| {
            let c = colonne(seed, b[0] + dx, b[2] + dz);
            c.eau > c.h
        });
        let n = lac.count();
        if n < 50 {
            return Err(format!("pas de lac au bout {b:?} : {n} colonnes d'eau"));
        }
        Ok(())
    }

    /// Le lac d'un torrent ne fuit pas : autour de son eau, la rive est au moins aussi haute, ou c'est encore de l'eau.
    #[test]
    fn les_lacs_des_torrents_ne_fuient_pas() {
        let seed = graine(Seed::current(7), SUISSE);
        let mut vus = 0;
        for t in torrents(seed).iter().filter(|t| t.lac.is_some()) {
            let l = t.lac.as_ref().unwrap();
            let n = l.r as i32 + 1;
            for dz in -n..=n {
                for dx in -n..=n {
                    let (x, z) = (l.c[0] as i32 + dx, l.c[1] as i32 + dz);
                    let c = colonne(seed, x, z);
                    if c.eau != l.niveau || c.h >= c.eau {
                        continue;
                    }
                    vus += 1;
                    for (ax, az) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let v = colonne(seed, x + ax, z + az);
                        assert!(v.h >= c.eau || v.eau >= c.eau, "le lac fuit en ({x}, {z}) vers ({}, {})", x + ax, z + az);
                    }
                }
            }
        }
        assert!(vus > 100, "{vus}");
    }

    /// Les grands lacs sont profonds.
    #[test]
    fn les_lacs_sont_profonds() {
        let seed = graine(Seed::current(7), SUISSE);
        let mer = seed.sea();
        // Les lacs du Plateau de la premiere traversee (u de 768 a 2560, z = u - 1260).
        let places: Vec<(i32, i32)> = (-3000..3000).step_by(20).flat_map(|x| (-480..1280).step_by(20).map(move |z| (x, z))).collect();
        let fond = places.iter().filter_map(|&(x, z)| {
            let c = colonne(seed, x, z);
            (c.trait_ == Trait::Lac).then_some(mer - c.h)
        });
        let fond = fond.max().unwrap_or(0);
        assert!(fond >= 40, "le Grand Lac n'a que {fond} blocs de fond");
    }
}
