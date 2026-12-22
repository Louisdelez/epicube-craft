//! Les lits des rivieres (lot V4 du plan Terre, `docs/plan-terre/05-surface.md`).
//!
//! HydroRIVERS trace ses troncons sur une grille de 500 m : posee sur un relief a 30 m, la ligne court a flanc de colline.
//! Ici, chaque bout de troncon est d'abord cale au fond de la vallee (`caler`) ; `planete-prep lits` calcule, pour toute la
//! Terre, l'altitude de l'eau a chacun, de sorte qu'elle ne remonte jamais. Le jeu retrouve ensuite le chemin de l'eau
//! entre deux bouts (`tracer`), a la demande : le fond de la vallee, et l'eau que les satellites y voient.
//!
//! Tout est calcule avec des operations exactes d'une machine a l'autre (`libm`).

use crate::lecture::Recette;
use std::collections::BinaryHeap;
use std::io;
use std::path::Path;

const MAGIE: &[u8; 4] = b"EPL1";
/// Un degre de latitude, en metres.
const DEGRE: f64 = 111_195.0;
/// Le pas du chemin, en degres de latitude : celui du relief.
const PAS: f64 = 1.0 / 3600.0;
/// Jusqu'ou l'on cherche le fond de la vallee autour d'un bout, et autour de la ligne, en metres : la ligne d'une grande
/// riviere peut passer sur le plateau, a un kilometre de sa gorge (le Colorado).
fn calage(debit: u32) -> f64 {
    match debit {
        0..=9_999 => 260.0,
        10_000..=59_999 => 480.0,
        _ => 900.0,
    }
}
/// Dans une gorge, la ligne d'une grande riviere passe jusqu'a deux kilometres a cote ; on ne va si loin que pour
/// descendre de beaucoup.
const GORGE: (f64, f64) = (2300.0, 25.0);

/// Un troncon pret pour le jeu. Les places sont en millioniemes de degre (longitude, latitude), les niveaux en decimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct Lit {
    pub id: u32,
    /// Le debit moyen, en litres par seconde.
    pub debit: u32,
    /// L'altitude de l'eau en haut et en bas.
    pub haut: i32,
    pub bas: i32,
    /// Les deux bouts, cales.
    pub de: (i32, i32),
    pub a: (i32, i32),
    /// La ligne d'HydroRIVERS.
    pub guide: Vec<(i32, i32)>,
}

/// Un point du chemin de l'eau : sa place, et l'altitude de l'eau, en metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub lat: f64,
    pub lon: f64,
    pub eau: f64,
}

impl Lit {
    /// Jusqu'ou le trace peut s'ecarter de la ligne, en metres.
    pub fn couloir(&self) -> f64 {
        let cos = libm::cos((self.de.1 as f64 * 1e-6).to_radians()).max(0.02);
        let ecart = |a: (i32, i32), b: Option<&(i32, i32)>| {
            let b = b.unwrap_or(&a);
            let x = (((a.0 as f64 - b.0 as f64) * 1e-6 + 540.0).rem_euclid(360.0) - 180.0) * DEGRE * cos;
            let y = (a.1 as f64 - b.1 as f64) * 1e-6 * DEGRE;
            (x * x + y * y).sqrt()
        };
        let e = ecart(self.de, self.guide.first()).max(ecart(self.a, self.guide.last()));
        (calage(self.debit) * 1.3).max(e * 1.25 + 300.0)
    }
    /// La demi-largeur et la profondeur, en metres, d'apres le debit (les lois de Leopold et Maddock).
    pub fn demi_largeur(&self) -> f64 {
        (2.4 * (self.debit as f64 / 1000.0).sqrt()).max(0.9)
    }
    pub fn profondeur(&self) -> f64 {
        (0.4 * libm::pow(self.debit as f64 / 1000.0, 0.4)).max(1.0)
    }
}

/// Un bout de troncon cale : sa place, l'altitude de l'eau si rien d'autre ne la fixe, et si elle est fixee (mer ou lac).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bout {
    pub lon: i32,
    pub lat: i32,
    pub h: f32,
    pub fixe: bool,
}

/// Cale un point de la ligne d'une riviere de ce debit : dans son lac ou sa mer s'il y est, sinon au plus bas des environs.
pub fn caler(r: &Recette, lon: i32, lat: i32, debit: u32) -> io::Result<Bout> {
    let (x, y) = (lon as f64 * 1e-6, lat as f64 * 1e-6);
    let dx = (PAS / libm::cos(y.to_radians()).max(0.05), PAS);
    if let Some(n) = r.niveau(y, x)? {
        return Ok(Bout { lon, lat, h: n as f32, fixe: true });
    }
    // Au plus bas de l'anneau entre deux rayons ; a hauteur presque egale, le plus pres.
    let chercher = |de: i32, a: i32| -> io::Result<(f64, f64, f64)> {
        let mut mieux = (f64::MAX, x, y);
        for j in -a..=a {
            for i in -a..=a {
                let n = i * i + j * j;
                if n > a * a || n < de * de {
                    continue;
                }
                let (lo, la) = (x + i as f64 * dx.0, (y + j as f64 * dx.1).clamp(-89.9, 89.9));
                if r.eau(la, lo)? != 0 {
                    continue;
                }
                let h = r.relief(la, lo)? + 0.03 * (n as f64).sqrt();
                if h < mieux.0 {
                    mieux = (h, lo, la);
                }
            }
        }
        Ok(mieux)
    };
    let cases = |metres: f64| (metres / DEGRE / PAS) as i32;
    let pres = cases(calage(debit));
    let mut mieux = chercher(0, pres)?;
    if debit >= 60_000 {
        let loin = chercher(pres, cases(GORGE.0))?;
        if loin.0 < mieux.0 - GORGE.1 {
            mieux = loin;
        }
    }
    if mieux.0 == f64::MAX {
        return Ok(Bout { lon, lat, h: r.relief(y, x)? as f32, fixe: false });
    }
    Ok(Bout { lon: (mieux.1 * 1e6).round() as i32, lat: (mieux.2 * 1e6).round() as i32, h: r.relief(mieux.2, mieux.1)? as f32, fixe: false })
}

/// Le chemin de l'eau d'un bout a l'autre : le moins penible, dans un couloir autour de la ligne, en restant au fond de la
/// vallee ; puis l'altitude de l'eau en chaque point, qui ne remonte jamais.
pub fn tracer(r: &Recette, l: &Lit) -> io::Result<Vec<Point>> {
    let (de, a) = (l.de, l.a);
    let (haut, bas) = (l.haut as f64 / 10.0, l.bas as f64 / 10.0);
    // Le tour du monde coupe a 180 degres : tout est compte depuis le premier bout.
    let lo0 = de.0 as f64 * 1e-6;
    let place = |p: (i32, i32)| (((p.0 as f64 * 1e-6 - lo0 + 540.0).rem_euclid(360.0) - 180.0), p.1 as f64 * 1e-6);
    let mut ligne: Vec<(f64, f64)> = vec![place(de)];
    if l.guide.len() > 2 {
        ligne.extend(l.guide[1..l.guide.len() - 1].iter().map(|p| place(*p)));
    }
    ligne.push(place(a));
    let droit = |ligne: &[(f64, f64)]| -> Vec<Point> {
        let n = ligne.len().max(2) - 1;
        ligne.iter().enumerate().map(|(k, p)| Point { lat: p.1, lon: p.0 + lo0, eau: haut + (bas - haut) * k as f64 / n as f64 }).collect()
    };
    let borne = |f: fn(f64, f64) -> f64, k: usize| ligne.iter().map(|p| if k == 0 { p.0 } else { p.1 }).fold(if f(0.0, 1.0) > 0.5 { f64::MIN } else { f64::MAX }, f);
    let milieu = (borne(f64::min, 1) + borne(f64::max, 1)) / 2.0;
    let cos = libm::cos(milieu.to_radians()).max(0.05);
    let (px, py) = (PAS / cos, PAS);
    let marge = l.couloir() / DEGRE;
    let (x0, y0) = (borne(f64::min, 0) - marge / cos, borne(f64::min, 1) - marge);
    let w = ((borne(f64::max, 0) + marge / cos - x0) / px) as usize + 2;
    let h = ((borne(f64::max, 1) + marge - y0) / py) as usize + 2;
    // Un troncon demesure (il n'y en a presque pas) garde sa ligne.
    if w * h > 1_500_000 {
        return Ok(droit(&ligne));
    }
    let case = |p: (f64, f64)| ((((p.0 - x0) / px).round() as usize).min(w - 1), (((p.1 - y0) / py).round() as usize).min(h - 1));
    // Le couloir : les cases a moins de `COULOIR` de la ligne.
    let mut sol = vec![f32::NAN; w * h];
    let grand = l.debit > 8_000;
    let mut vue = vec![false; w * h];
    let c = (l.couloir() / (PAS * DEGRE)) as i32;
    for s in ligne.windows(2) {
        let (p, q) = ((((s[0].0 - x0) / px), ((s[0].1 - y0) / py)), (((s[1].0 - x0) / px), ((s[1].1 - y0) / py)));
        let (bx, by) = (p.0.min(q.0) as i32 - c, p.1.min(q.1) as i32 - c);
        let (cx, cy) = (p.0.max(q.0) as i32 + c + 1, p.1.max(q.1) as i32 + c + 1);
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let n2 = (dx * dx + dy * dy).max(1e-9);
        for j in by.max(0)..=cy.min(h as i32 - 1) {
            for i in bx.max(0)..=cx.min(w as i32 - 1) {
                let k = j as usize * w + i as usize;
                if !sol[k].is_nan() {
                    continue;
                }
                let (ux, uy) = (i as f64 - p.0, j as f64 - p.1);
                let t = ((ux * dx + uy * dy) / n2).clamp(0.0, 1.0);
                let (ex, ey) = (ux - t * dx, uy - t * dy);
                if ex * ex + ey * ey <= (c * c) as f64 {
                    let (la, lo) = ((y0 + j as f64 * py).clamp(-89.9, 89.9), x0 + i as f64 * px + lo0);
                    sol[k] = r.relief(la, lo)? as f32;
                    vue[k] = r.eau(la, lo)? != 0 || (grand && r.couverture(la, lo)? == 80);
                }
            }
        }
    }
    // Ce qu'une case domine le plus bas de ses environs : zero au fond de la vallee.
    let creux = |k: usize| -> f32 {
        let (x, y) = ((k % w) as i32, (k / w) as i32);
        let mut m = sol[k];
        for (dx, dy) in [(-6, 0), (6, 0), (0, -6), (0, 6), (-4, -4), (4, -4), (-4, 4), (4, 4), (-3, 0), (3, 0), (0, -3), (0, 3), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            let (a, b) = (x + dx, y + dy);
            if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 {
                let v = sol[b as usize * w + a as usize];
                if v < m {
                    m = v;
                }
            }
        }
        sol[k] - m
    };
    let (d, f) = (case(ligne[0]), case(ligne[ligne.len() - 1]));
    let (d, f) = (d.1 * w + d.0, f.1 * w + f.0);
    let mut cout = vec![u32::MAX; w * h];
    let mut prix = vec![0u32; w * h];
    let mut vient = vec![u32::MAX; w * h];
    let mut file = BinaryHeap::new();
    cout[d] = 0;
    file.push(std::cmp::Reverse((0u32, d as u32)));
    while let Some(std::cmp::Reverse((v, k))) = file.pop() {
        let k = k as usize;
        if v > cout[k] {
            continue;
        }
        if k == f {
            break;
        }
        let (x, y) = ((k % w) as i32, (k / w) as i32);
        for (dx, dy, long) in [(-1, 0, 10u32), (1, 0, 10), (0, -1, 10), (0, 1, 10), (-1, -1, 14), (1, -1, 14), (-1, 1, 14), (1, 1, 14)] {
            let (a, b) = (x + dx, y + dy);
            if a < 0 || b < 0 || a >= w as i32 || b >= h as i32 {
                continue;
            }
            let q = b as usize * w + a as usize;
            if sol[q].is_nan() {
                continue;
            }
            if prix[q] == 0 {
                prix[q] = if vue[q] { 3 } else { 10 + (creux(q).min(60.0) * 8.0) as u32 };
            }
            let n = v + long * prix[q];
            if n < cout[q] {
                cout[q] = n;
                vient[q] = k as u32;
                file.push(std::cmp::Reverse((n, q as u32)));
            }
        }
    }
    if cout[f] == u32::MAX {
        return Ok(droit(&ligne));
    }
    let mut chemin = vec![f];
    while let Some(&k) = chemin.last().filter(|k| **k != d) {
        chemin.push(vient[k] as usize);
    }
    chemin.reverse();
    // L'eau descend avec le sol, sans jamais remonter, jusqu'a l'altitude du bout.
    let mut eau = haut;
    let mut pts: Vec<Point> = chemin
        .iter()
        .map(|&k| {
            eau = eau.min(sol[k] as f64 - 0.4).max(bas);
            Point { lat: y0 + (k / w) as f64 * py, lon: x0 + (k % w) as f64 * px, eau }
        })
        .collect();
    let n = pts.len();
    (pts[0].lon, pts[0].lat) = ligne[0];
    (pts[n - 1].lon, pts[n - 1].lat) = ligne[ligne.len() - 1];
    // Les angles de la grille s'arrondissent.
    for _ in 0..3 {
        let v = pts.clone();
        for k in 1..n.saturating_sub(1) {
            pts[k].lat = (v[k - 1].lat + 2.0 * v[k].lat + v[k + 1].lat) / 4.0;
            pts[k].lon = (v[k - 1].lon + 2.0 * v[k].lon + v[k + 1].lon) / 4.0;
        }
    }
    pts.iter_mut().for_each(|p| p.lon += lo0);
    Ok(pts)
}

fn varint(mut v: u64, o: &mut Vec<u8>) {
    while v >= 128 {
        o.push(v as u8 | 128);
        v >>= 7;
    }
    o.push(v as u8);
}
fn signe(v: i64, o: &mut Vec<u8>) {
    varint(((v << 1) ^ (v >> 63)) as u64, o);
}

struct Lecteur<'a>(&'a [u8]);
impl Lecteur<'_> {
    fn u(&mut self) -> io::Result<u64> {
        let mut v = 0u64;
        for k in 0..10 {
            let (&b, reste) = self.0.split_first().ok_or(io::ErrorKind::UnexpectedEof)?;
            self.0 = reste;
            v |= ((b & 127) as u64) << (7 * k).min(63);
            if b < 128 {
                return Ok(v);
            }
        }
        Err(io::ErrorKind::InvalidData.into())
    }
    fn i(&mut self) -> io::Result<i64> {
        let v = self.u()?;
        Ok((v >> 1) as i64 ^ -((v & 1) as i64))
    }
}

/// Les lits d'une case de 1 degre (`lits/N46/E006.epl`) ; un lit est ecrit dans toutes les cases qu'il touche.
pub fn ecrire(t: &[Lit]) -> Vec<u8> {
    let mut b = Vec::new();
    varint(t.len() as u64, &mut b);
    for r in t {
        varint(r.id as u64, &mut b);
        varint(r.debit as u64, &mut b);
        signe(r.haut as i64, &mut b);
        signe((r.haut - r.bas) as i64, &mut b);
        let mut p = (0i64, 0i64);
        varint(r.guide.len() as u64, &mut b);
        for q in [r.de, r.a].iter().chain(&r.guide) {
            signe(q.0 as i64 - p.0, &mut b);
            signe(q.1 as i64 - p.1, &mut b);
            p = (q.0 as i64, q.1 as i64);
        }
    }
    let mut o = MAGIE.to_vec();
    o.extend((b.len() as u32).to_le_bytes());
    o.extend(zstd::bulk::compress(&b, 12).expect("zstd en memoire"));
    o
}

pub fn lire(c: &Path) -> io::Result<Vec<Lit>> {
    let o = std::fs::read(c)?;
    if o.len() < 8 || &o[..4] != MAGIE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let b = zstd::bulk::decompress(&o[8..], u32::from_le_bytes(o[4..8].try_into().unwrap()) as usize)?;
    let mut l = Lecteur(&b);
    (0..l.u()?)
        .map(|_| {
            let (id, debit) = (l.u()? as u32, l.u()? as u32);
            let haut = l.i()? as i32;
            let bas = haut - l.i()? as i32;
            let n = l.u()? as usize;
            let mut p = (0i64, 0i64);
            let mut v = Vec::with_capacity(n + 2);
            for _ in 0..n + 2 {
                p = (p.0 + l.i()?, p.1 + l.i()?);
                v.push((p.0 as i32, p.1 as i32));
            }
            let guide = v.split_off(2);
            Ok(Lit { id, debit, haut, bas, de: v[0], a: v[1], guide })
        })
        .collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn des_lits_relus_sont_les_memes() {
        let t = vec![
            Lit { id: 20_400_001, debit: 1_250_000, haut: 3720, bas: 3651, de: (6_143_750, 46_204_166), a: (6_141_666, 46_202_083), guide: vec![(6_143_750, 46_204_166), (6_141_666, 46_202_083)] },
            Lit { id: 1, debit: 62, haut: -4300, bas: -4300, de: (-179_999_999, -55_000_000), a: (0, 0), guide: vec![] },
        ];
        let c = std::env::current_exe().unwrap().with_file_name("essai.epl");
        std::fs::write(&c, ecrire(&t)).unwrap();
        assert_eq!(lire(&c).unwrap(), t);
        std::fs::remove_file(&c).unwrap();
    }
}
