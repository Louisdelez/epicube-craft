//! Les eaux de l'Amerique (lot T10) : le grand fleuve, du Grand Lac au golfe du Mexique, et les chenaux des bayous. Il
//! est toujours au niveau de la mer, et sa vallee est large : une barque le descend d'un bout a l'autre.
use super::regions::{Lieu, Region, CYCLE};
use crate::gen::Seed;
use crate::util::fbm2;

/// Le fond du fleuve et d'un chenal, sous la mer.
pub(super) const FOND: f64 = -6.0;
const FOND_CHENAL: f64 = -3.0;
/// La largeur de la vallee, de la rive au pied des collines.
const VALLEE: f64 = 84.0;
/// Le milieu de l'Interieur, en distance au rivage atlantique.
const MILIEU: f64 = 2048.0 + 1024.0;

fn lisse(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Le lit du fleuve a cette latitude : sa distance au rivage atlantique.
pub fn axe(seed: Seed, z: f64) -> f64 {
    let n = |sel: u32, e: f64, oct: u32| fbm2(z / e, 0.5, seed.wrapping_add(0x1D00 + sel), oct) as f64;
    MILIEU + n(0, 1100.0, 2) * 260.0 + n(1, 210.0, 2) * 62.0
}

/// La demi-largeur du fleuve : un ruisseau au nord, un geant au sud.
pub fn demi_largeur(chaleur: f64) -> f64 {
    7.5 + 7.0 * lisse(chaleur / 0.85)
}

/// Est-ce le milieu du fleuve ?
pub(super) fn dans_le_lit(seed: Seed, z: i32, l: &Lieu) -> bool {
    l.region == Region::Interieur && (l.u - axe(seed, z as f64)).abs() < demi_largeur(l.chaleur) - 2.0
}

/// Est-ce le fleuve, de rive a rive ?
pub(super) fn au_fleuve(seed: Seed, z: i32, l: &Lieu) -> bool {
    (l.u - axe(seed, z as f64)).abs() < demi_largeur(l.chaleur) + 1.0
}

/// Creuse le fleuve et les chenaux dans la hauteur `h` (comptee depuis la mer) : la hauteur, et s'il y a un lit.
pub fn creuser(seed: Seed, x: i32, z: i32, l: &Lieu, h: f64) -> (f64, bool) {
    if l.region != Region::Interieur {
        return (h, false);
    }
    let (mut h, mut lit) = (h, false);
    // Les chenaux du bayou : un filet d'eau libre entre les cypres, qui rejoint le fleuve.
    if (0.75..0.95).contains(&l.chaleur) && h < 6.0 {
        let n = fbm2(x as f64 / 150.0, z as f64 / 150.0, seed.wrapping_add(0x1D05), 2).abs() as f64;
        if n < 0.07 {
            h = h.min(FOND_CHENAL + lisse((n - 0.025) / 0.045) * 5.0);
            lit = n < 0.03;
        }
    }
    let d = (l.u - axe(seed, z as f64)).abs() - demi_largeur(l.chaleur);
    if d < VALLEE {
        // Le talus de la rive, puis la plaine du fleuve qui remonte doucement.
        let vallee = if d < 0.0 { FOND * lisse(-d / 4.0).max(0.35) } else { 1.0 + (d / 12.0).min(2.0) };
        h = if d < 0.0 { h.min(vallee) } else { vallee + (h - vallee) * lisse((d - 10.0) / (VALLEE - 10.0)) };
        lit |= d < 0.0;
    }
    (h, lit)
}

/// Le fleuve le plus proche : le pays se repete d'est en ouest, et chaque Interieur a le sien. None loin de tout fleuve.
pub fn fleuve(seed: Seed, x: i32, z: i32) -> Option<i32> {
    let l = super::regions::lieu(seed, x, z);
    (l.region == Region::Interieur).then(|| ((super::regions::RIVAGE - x as f64) / CYCLE as f64).floor() as i32)
}

type Milieux = std::collections::HashMap<(u32, i32, i32), f64>;

thread_local! {
    /// Les milieux deja cherches : le bateau repasse au meme endroit a chaque tick.
    static MILIEUX: std::rc::Rc<std::cell::RefCell<Milieux>> = Default::default();
}

/// Le milieu du fleuve numero `k` a cette latitude.
pub fn x_du_fleuve(seed: Seed, k: i32, z: f64) -> f64 {
    let zi = z.floor() as i32;
    // Entre deux colonnes, on glisse : pas d'a-coups.
    let milieu = |z: i32| *MILIEUX.with(|m| m.clone()).borrow_mut().entry((seed.n, k, z)).or_insert_with(|| {
        let but = axe(seed, z as f64);
        let ecart = |x: f64| {
            let d = super::regions::lieu(seed, x.round() as i32, z).u - but;
            if d > CYCLE as f64 / 2.0 { d - CYCLE as f64 } else if d < -CYCLE as f64 / 2.0 { d + CYCLE as f64 } else { d }
        };
        let mut x = super::regions::RIVAGE - but - k as f64 * CYCLE as f64;
        for _ in 0..6 {
            x += ecart(x) * 0.85;
        }
        // La cote ondule : on finit a la main, au plus pres du milieu du lit, sans s'eloigner pour rien.
        for pas in [8.0, 1.0] {
            let (la, n) = (x, if pas > 1.0 { 3 } else { 8 });
            x = (-n..=n).map(|i| la + i as f64 * pas).min_by(|a, b| ecart(*a).abs().total_cmp(&ecart(*b).abs())).unwrap_or(la);
        }
        x
    });
    // La moyenne de quelques colonnes adoucit les meandres que le bateau suivrait en zigzag.
    let au = |z: i32| (-4..=4).map(|k| milieu(z + k * 3)).sum::<f64>() / 9.0;
    let t = z - zi as f64;
    au(zi) * (1.0 - t) + au(zi + 1) * t
}

/// Le bateau passe-t-il ici ? De l'eau profonde, large, au niveau de la mer.
pub fn navigable(seed: Seed, k: i32, z: f64) -> bool {
    let (x, zi) = (x_du_fleuve(seed, k, z).round() as i32, z.floor() as i32);
    [-4, 0, 4].iter().all(|o| {
        let c = super::relief::colonne(seed, x + o, zi);
        c.h < seed.sea() - 1 && c.eau == seed.sea() && c.lieu.region == Region::Interieur
    })
}

/// Le pas des escales, du nord au sud.
pub const ESCALES: f64 = 384.0;

/// Le numero de l'escale que l'on a passee.
pub fn escale(z: f64) -> i64 {
    (z / ESCALES).floor() as i64
}

/// Le ponton d'une escale : sa rive (la colonne ou il touche terre), s'il y a la de quoi accoster.
pub fn ponton(seed: Seed, k: i32, n: i32) -> Option<(i32, i32, i32)> {
    let z = n * ESCALES as i32;
    let x = x_du_fleuve(seed, k, z as f64).round() as i32;
    if !navigable(seed, k, z as f64) {
        return None;
    }
    let cote = if crate::util::hash(k, 0xE5C, n, seed.n) & 1 == 0 { 1 } else { -1 };
    [cote, -cote].into_iter().find_map(|s| (5..44).map(|d| x + s * d).find(|x| super::relief::colonne(seed, *x, z).h >= seed.sea()).map(|rive| (x + s * 4, rive + s * 2, z)))
}

/// Pose dans ce chunk ce qui lui revient du debarcadere : le tablier sur ses pieux, deux lanternes, un banc, l'ecriteau.
pub(super) fn debarcadere(c: &mut crate::chunk::Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    use crate::blocks::*;
    use crate::woods as w;
    let (x0, z0, mer) = (cx * 16, cz * 16, seed.sea());
    let n = ((z0 + 8) as f64 / ESCALES).round() as i32;
    let z = n * ESCALES as i32;
    if z + 2 < z0 || z - 2 > z0 + 15 {
        return;
    }
    let Some(k) = fleuve(seed, x0 + 8, z) else { return };
    if (x_du_fleuve(seed, k, z as f64) - (x0 + 8) as f64).abs() > 64.0 {
        return;
    }
    let Some((eau, rive, _)) = ponton(seed, k, n) else { return };
    let (bois, pieu) = (w::planks(w::CYPRES), w::log(w::CYPRES));
    let vers = (rive - eau).signum();
    for d in 0..=(rive - eau).abs() {
        let x = eau + vers * d;
        for dz in -2..=2i32 {
            let zz = z + dz;
            if !(x0..x0 + 16).contains(&x) || !(z0..z0 + 16).contains(&zz) {
                continue;
            }
            let (lx, lz) = ((x - x0) as usize, (zz - z0) as usize);
            let h = hs[lz][lx];
            for y in mer + 1..=mer + 4 {
                c.set(lx, y as usize, lz, AIR);
            }
            c.set(lx, mer as usize, lz, bois);
            if dz.abs() == 2 && d % 4 == 0 {
                for y in h + 1..=mer + 1 {
                    c.set(lx, y as usize, lz, pieu);
                }
                if d == 0 || d + 4 > (rive - eau).abs() {
                    c.set(lx, mer as usize + 2, lz, LANTERN);
                }
            }
            if dz == 1 && (2..=3).contains(&d) {
                crate::gen::set_m(c, lx, mer as usize + 1, lz, crate::apport::BANC, 2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::relief::{colonne, Trait};
    use super::*;
    use crate::usa::regions::{CLIMAT, CYCLE};

    /// Une colonne du fleuve a cette latitude.
    fn sur_le_fleuve(seed: Seed, z: i32) -> i32 {
        (-3600..-1800).min_by_key(|x| ((super::super::regions::lieu(seed, *x, z).u - axe(seed, z as f64)).abs() * 100.0) as i64).unwrap()
    }

    /// H12 : le bateau suit le fleuve sans a-coups, d'escale en escale, et chacune a son ponton.
    #[test]
    fn le_vapeur_va_d_escale_en_escale() {
        for graine in [7, 2026, 99_173] {
            let seed = crate::terre::graine(Seed::current(graine), crate::terre::USA);
            let (mut passe, mut pontons) = (0, 0);
            for n in 4..20 {
                let z = n as f64 * ESCALES;
                let x = sur_le_fleuve(seed, z as i32);
                let k = fleuve(seed, x, z as i32).expect("un fleuve");
                let mut avant = x_du_fleuve(seed, k, z);
                assert!((avant - x as f64).abs() < 12.0, "{avant} {x}");
                for j in 1..200 {
                    let x = x_du_fleuve(seed, k, z + j as f64 * 0.5);
                    assert!((x - avant).abs() < 6.0, "un bond de {avant} a {x}");
                    avant = x;
                    passe += navigable(seed, k, z + j as f64 * 0.5) as i32;
                }
                // Sur un grand lac, pas de rive a portee : le bateau passe sans s'arreter.
                pontons += ponton(seed, k, n).is_some() as i32;
            }
            assert!(passe > 199 * 16 * 8 / 10 && pontons >= 9, "{passe} {pontons}");
        }
    }

    /// T10 : on met la barque a l'eau pres du Grand Lac, et l'on arrive a la mer sans jamais la porter.
    #[test]
    fn on_descend_le_fleuve_jusqu_a_la_mer() {
        let graines: Vec<u32> = (0..8).map(|g| g * 7919 + 3).collect();
        crate::util::en_parallele(&graines, |&g| {
            let seed = crate::terre::graine(Seed::current(g), crate::terre::USA);
            let z0 = (-CLIMAT / 2.0 + 0.28 * CLIMAT) as i32;
            let depart = [sur_le_fleuve(seed, z0), z0];
            let eau = |x: i32, z: i32| colonne(seed, x, z).h < seed.sea() - 1;
            assert!(eau(depart[0], depart[1]), "graine {g} : a sec au depart");
            let mut vus = std::collections::HashSet::from([depart]);
            let mut file = std::collections::BinaryHeap::from([(depart[1], depart)]);
            let mut arrive = false;
            while let Some((_, [x, z])) = file.pop() {
                if colonne(seed, x, z).trait_ == Trait::Golfe {
                    arrive = true;
                    break;
                }
                for [dx, dz] in [[2, 0], [-2, 0], [0, 2], [0, -2]] {
                    let q = [x + dx, z + dz];
                    // Une barque fait un bloc et demi de large : la case d'a cote aussi est de l'eau.
                    if !vus.contains(&q) && eau(q[0], q[1]) && eau(x + dx / 2, z + dz / 2) && eau(q[0] + 1, q[1]) {
                        vus.insert(q);
                        file.push((q[1], q));
                    }
                }
                assert!(vus.len() < 120_000, "graine {g} : perdu en {x}, {z}");
            }
            assert!(arrive, "graine {g} : le fleuve s'arrete en {:?}", vus.iter().map(|p| p[1]).max());
        });
    }

    /// Le fleuve n'est nulle part ailleurs que dans l'Interieur, et il a la taille du plan.
    #[test]
    fn le_fleuve_a_sa_largeur() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::USA);
        for z in [-600, 0, 700, 1400] {
            let x = sur_le_fleuve(seed, z);
            let eau = |k: &i32| super::super::relief::colonne(seed, *k, z).h < seed.sea();
            let large = (x..x + 120).take_while(eau).count() + (x - 120..x).rev().take_while(eau).count();
            assert!((10..=80).contains(&large), "{large} en z = {z}");
            let dehors = super::super::regions::lieu(seed, x - CYCLE / 2, z);
            assert!(!creuser(seed, x - CYCLE / 2, z, &dehors, 40.0).1);
        }
    }
}
