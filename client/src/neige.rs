//! La neige au sol : une nappe souple, et non des plaques. Elle s'arrondit la ou elle finit, se tasse contre ce qui la depasse, et, a
//! mesure qu'elle epaissit, comble les marches du terrain : une pente enneigee n'a plus d'escalier.
use crate::atlas::tile_uv;
use crate::gfx::Vtx;
use crate::mesh::{INSET, LAYER, P, SHADE};
use shared::blocks::{opaque, t, B, SNOW_LAYER};
use shared::chunk::H;

/// Jusqu'ou un bord s'arrondit (m).
const LEVRE: f32 = 0.45;
/// Ou la nappe se coupe, depuis un bord qui n'est pas droit.
const PLIS: [f32; 2] = [2.0 / 16.0, 7.0 / 16.0];

/// Ce que la nappe a pour voisin, a son niveau.
#[derive(Clone, Copy, PartialEq)]
enum Bord {
    /// De la neige aussi, de cette epaisseur (m).
    Neige(f32),
    /// Un mur, et la neige qu'il porte juste au-dessus.
    Mur(f32),
    /// Rien : elle finit la.
    Vide,
}

fn epais(bl: &[B], me: &[u8], i: usize) -> f32 {
    if bl.get(i + LAYER) == Some(&SNOW_LAYER) { 1.0 } else { ((me[i] & 7) + 1) as f32 / 8.0 }
}

fn bord(bl: &[B], me: &[u8], i: usize) -> Bord {
    match bl[i] {
        SNOW_LAYER => Bord::Neige(epais(bl, me, i)),
        b if opaque(b) => Bord::Mur(if bl.get(i + LAYER) == Some(&SNOW_LAYER) { epais(bl, me, i + LAYER) } else { 0.0 }),
        _ => Bord::Vide,
    }
}

/// La nappe au-dessus d'une case : ses neuf cases, d'ouest en est puis du nord au sud, et son epaisseur a chaque coin.
struct Nappe {
    autour: [Bord; 9],
    coins: [f32; 4],
}

impl Nappe {
    fn de(bl: &[B], me: &[u8], i: usize) -> Nappe {
        let autour: [Bord; 9] = std::array::from_fn(|k| bord(bl, me, i + k % 3 + (k / 3) * P - 1 - P));
        // Un coin est commun a quatre cases : la moyenne de celles qui ont de la neige.
        let coins = std::array::from_fn(|c| {
            let (x, z) = (c % 2, c / 2);
            let (s, n) = [0, 1, 3, 4].iter().fold((0.0, 0.0), |(s, n), k| match autour[k + x + 3 * z] {
                Bord::Neige(h) => (s + h, n + 1.0),
                _ => (s, n),
            });
            s / n
        });
        Nappe { autour, coins }
    }

    /// Ce qui separe le point (u, v) de la case de la voisine `k`.
    fn loin(k: usize, u: f32, v: f32) -> f32 {
        let (x, z) = ((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0);
        let d = |c: f32, p: f32| (c - p).max(p - c - 1.0).max(0.0);
        d(x, u).hypot(d(z, v))
    }

    fn haut(&self, u: f32, v: f32) -> f32 {
        let [a, b, c, d] = self.coins;
        let h = (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v;
        let (mut levre, mut talus) = (1.0f32, 0.0f32);
        for (k, b) in self.autour.iter().enumerate() {
            match b {
                Bord::Vide => {
                    let r = LEVRE * (0.4 + 0.6 * h);
                    levre = levre.min((Self::loin(k, u, v) / r).min(1.0));
                }
                Bord::Mur(dessus) if *dessus > 0.0 => talus = talus.max((1.0 - Self::loin(k, u, v)).max(0.0).powi(2) * (2.0 * h.min(*dessus)).min(1.0)),
                _ => {}
            }
        }
        h * (1.0 - (1.0 - levre) * (1.0 - levre)).sqrt() + (1.0 - h) * talus * levre
    }

    /// Ou couper le carre, d'un bord a l'autre : la seulement ou la nappe se courbe.
    fn plis(&self, nord_sud: bool) -> Vec<f32> {
        let courbe = |b: Bord| matches!(b, Bord::Vide) || matches!(b, Bord::Mur(h) if h > 0.0);
        let cote = |fin: usize| {
            let k = |le_long: usize| if nord_sud { fin * 3 + le_long } else { le_long * 3 + fin };
            // Un coin compte si aucun des deux cotes qui le touchent ne se courbe deja.
            let travers = |le_long: usize| if nord_sud { 3 + le_long } else { le_long * 3 + 1 };
            courbe(self.autour[k(1)]) || [0, 2].into_iter().any(|l| courbe(self.autour[k(l)]) && !courbe(self.autour[travers(l)]))
        };
        let mut l = vec![0.0];
        if cote(0) {
            l.extend(PLIS);
        }
        if cote(2) {
            l.extend(PLIS.iter().rev().map(|p| 1.0 - p));
        }
        l.push(1.0);
        l
    }
}

/// Dessine la neige de la case `i`, posee en `ou`. `lumiere` : celle de chaque coin du sol, dessous (ciel, lampes, creux). (Chaque carre a ses
/// quatre sommets a lui : voir `gfx::pack`.) `rot` : de combien de quarts de tour tourne son grain.
#[allow(clippy::too_many_arguments)]
pub fn dessiner(v: &mut Vec<Vtx>, ix: &mut Vec<u32>, bl: &[B], me: &[u8], i: usize, ou: [f32; 3], lumiere: [[u8; 3]; 4], rot: usize) {
    // (Une autre neige est posee dessus : on ne voit pas celle-ci.)
    if i + LAYER < P * P * H && bl[i + LAYER] == SNOW_LAYER {
        return;
    }
    let n = Nappe::de(bl, me, i);
    let (us, vs) = (n.plis(false), n.plis(true));
    let (u0, v0) = tile_uv(t::SNOW);
    let s = 1.0 / 32.0 - 2.0 * INSET;
    let sommet = |x: f32, z: f32| {
        let pas = 0.03;
        let pente = |a: f32, b: f32| (b - a) / (2.0 * pas);
        let (px, pz) = (pente(n.haut(x - pas, z), n.haut(x + pas, z)), pente(n.haut(x, z - pas), n.haut(x, z + pas)));
        // Chaque flanc a son ombrage (`SHADE`), et une pente en prend sa part.
        let cote = |p: f32, plus: usize| SHADE[plus + (p > 0.0) as usize] as f32 * p * p;
        let clair = (SHADE[2] as f32 + cote(px, 0) + cote(pz, 4)) / (1.0 + px * px + pz * pz);
        let [ciel, lampe, creux]: [u8; 3] = std::array::from_fn(|k| {
            let c = |j: usize| lumiere[j][k] as f32;
            let l = (c(0) * (1.0 - x) + c(1) * x) * (1.0 - z) + (c(2) * (1.0 - x) + c(3) * x) * z;
            // (Les degres que sait dire un enregistrement : voir `faces`.)
            if k < 2 { ((l * 4.0 / 17.0).round() as u32 * 17 >> 2) as u8 } else { (((l - 10.0) / 5.0).round() * 5.0 + 10.0) as u8 }
        });
        let c = clair.round() as u8;
        let (tu, tv) = [(x, z), (z, 1.0 - x), (1.0 - x, 1.0 - z), (1.0 - z, x)][rot & 3];
        Vtx {
            pos: [ou[0] + x, ou[1] + (n.haut(x, z) * 64.0).round() / 64.0, ou[2] + z],
            uv: [u0 + INSET + tu * s, v0 + INSET + tv * s],
            color: [c, c, c, 255],
            light: [ciel, lampe, creux, 0],
            tint: crate::gfx::NO_TINT,
        }
    };
    let grille: Vec<Vtx> = vs.iter().flat_map(|&z| us.iter().map(move |&x| (x, z))).map(|(x, z)| sommet(x, z)).collect();
    for j in 0..vs.len() - 1 {
        for k in 0..us.len() - 1 {
            let en = |j: usize, k: usize| grille[j * us.len() + k];
            let (a, b, c, d) = (en(j, k), en(j, k + 1), en(j + 1, k), en(j + 1, k + 1));
            // La diagonale passe par le coin le plus proche : un angle s'arrondit des deux cotes pareil.
            let bas_gauche = (us[k] + us[k + 1] < 1.0) == (vs[j] + vs[j + 1] < 1.0);
            let q = v.len() as u32;
            v.extend(if bas_gauche { [d, b, a, c] } else { [c, d, b, a] });
            ix.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{AIR, STONE};

    /// Un sol de pierre a `y = 1`, sa neige, et un trou ou une marche a l'ouest.
    fn monde(ouest: B, n: u8) -> (Vec<B>, Vec<u8>, usize) {
        let (mut bl, mut me) = (vec![AIR; LAYER * 6], vec![0u8; LAYER * 6]);
        let i = 2 * LAYER + 24 * P + 24;
        for z in 0..P {
            for x in 0..P {
                let c = z * P + x;
                bl[c] = STONE;
                bl[LAYER + c] = STONE;
                (bl[2 * LAYER + c], me[2 * LAYER + c]) = if x < 24 { (ouest, 0) } else { (SNOW_LAYER, n - 1) };
                if x < 24 && ouest == STONE {
                    (bl[3 * LAYER + c], me[3 * LAYER + c]) = (SNOW_LAYER, n - 1);
                }
            }
        }
        (bl, me, i)
    }

    /// Elle part vers la carte comme tout le terrain : des carres de quatre sommets a eux, tournes vers le haut, chacun d'un enregistrement.
    #[test]
    fn la_nappe_se_fait_de_carres() {
        let clair = [[255u8, 0, 10], [220, 17, 10], [204, 0, 35], [140, 68, 85]];
        for (ouest, n, carres) in [(SNOW_LAYER, 1, 1), (SNOW_LAYER, 6, 1), (AIR, 4, 3), (STONE, 3, 3), (STONE, 8, 3)] {
            let (bl, me, i) = monde(ouest, n);
            let (mut v, mut ix) = (Vec::new(), Vec::new());
            dessiner(&mut v, &mut ix, &bl, &me, i, [8.0, 2.0, 8.0], clair, n as usize);
            assert_eq!((v.len(), ix.len()), (carres * 4, carres * 6));
            for (q, t) in ix.chunks(6).enumerate() {
                let b = q as u32 * 4;
                assert_eq!(t, [b, b + 1, b + 2, b, b + 2, b + 3]);
                let p = |k: u32| glam::Vec3::from(v[(b + k) as usize].pos);
                for (x, y, z) in [(0, 1, 2), (0, 2, 3)] {
                    assert!((p(y) - p(x)).cross(p(z) - p(x)).y > 0.0);
                }
            }
            let compacts: Vec<crate::gfx::TVtx> = v.iter().map(|v| crate::gfx::TVtx::pack(v, 0.0, 0.0)).collect();
            assert!(compacts.chunks(4).all(|q| crate::faces::pack_quad(q).is_some()), "{ouest} {n}");
        }
    }

    #[test]
    fn la_nappe_finit_au_sol_et_comble_une_marche() {
        // Au bord du vide, elle descend jusqu'au sol ; un metre plus loin, elle a toute son epaisseur.
        let (bl, me, i) = monde(AIR, 4);
        let n = Nappe::de(&bl, &me, i);
        assert!(n.haut(0.0, 0.5) < 0.001 && (n.haut(1.0, 0.5) - 0.5).abs() < 0.001 && n.haut(PLIS[0], 0.5) > 0.2, "{}", n.haut(PLIS[0], 0.5));
        assert_eq!((n.plis(false).len(), n.plis(true).len()), (4, 2));
        // Contre une marche enneigee, une neige epaisse monte jusqu'a son bord ; une neige mince, a peine.
        let (bl, me, i) = monde(STONE, 4);
        assert!((Nappe::de(&bl, &me, i).haut(0.0, 0.5) - 1.0).abs() < 0.001);
        let (bl, me, i) = monde(STONE, 1);
        assert!((0.2..0.4).contains(&Nappe::de(&bl, &me, i).haut(0.0, 0.5)));
        // D'une case a l'autre, rien ne se dechire.
        let (mut bl, mut me, i) = monde(AIR, 5);
        bl[i + 1 + P] = AIR;
        me[i + P] = 1;
        let (a, b) = (Nappe::de(&bl, &me, i), Nappe::de(&bl, &me, i + P));
        for k in 0..=20 {
            let u = k as f32 / 20.0;
            assert!((a.haut(u, 1.0) - b.haut(u, 0.0)).abs() < 1e-4, "{u} : {} {}", a.haut(u, 1.0), b.haut(u, 0.0));
        }
    }
}
