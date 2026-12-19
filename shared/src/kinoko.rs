//! Les champignons geants, comme ceux de Minecraft 26.3 (HugeMushroomBlock, AbstractHugeMushroomFeature,
//! HugeBrownMushroomFeature, HugeRedMushroomFeature) :
//! - trois blocs : le chapeau du shiitake geant (le brun), celui du beni-tengu-take geant (le rouge), et le pied ;
//!   chaque face montre la peau, ou la chair quand un bloc pareil la touche ;
//! - un pied de 4 a 6 blocs (le double une fois sur douze), sous un chapeau plat de 7 x 7 sans ses coins pour le
//!   shiitake, en cloche de 5 x 5 sur quatre etages pour le beni-tengu ;
//! - ils naissent de la poudre d'os sur un champignon (4 fois sur 10), sur la terre, et dans les bois sombres.
use crate::blocks::{ARETSUCHI, B, BENITENGU, DIRT, DORO, DORO_NE, FUYODO, KINSHI, GRASS, KINOKO_E, MOSS, NE_TSUCHI, ONI_BENITENGU, ONI_SHIITAKE, SHIITAKE, SNOW};
use crate::signal::DIRS6;
use crate::trees::Cell;
use crate::util::Rng;

/// Meta : le bit `1 << f` montre la chair sur la face `f` (+x, -x, +y, -y, +z, -z) ; 0, la peau partout (le bloc
/// tel qu'il se ramasse).
pub const FLESH_ALL: u8 = 63;

/// Les blocs des champignons geants.
pub fn is_block(b: B) -> bool {
    matches!(b, ONI_SHIITAKE | ONI_BENITENGU | KINOKO_E)
}

/// La meta d'un bloc de champignon pose en `p`, ou dont un voisin vient de changer : la chair face a chaque bloc
/// pareil (HugeMushroomBlock.getStateForPlacement et updateShape ; une face ne redevient jamais peau).
pub fn joined(get: impl Fn([i32; 3]) -> B, p: [i32; 3], b: B, m: u8) -> u8 {
    DIRS6.iter().enumerate().fold(m & FLESH_ALL, |m, (f, d)| if get([p[0] + d[0], p[1] + d[1], p[2] + d[2]]) == b { m | 1 << f } else { m })
}

/// Le sol d'ou sort un champignon geant (l'etiquette `dirt` de Minecraft) : terre, herbe, herbe enneigee, mousse,
/// terre nebari.
pub fn ground(b: B) -> bool {
    matches!(b, DIRT | GRASS | SNOW | MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI)
}

/// Le champignon geant que donne un petit champignon.
pub fn huge_of(b: B) -> Option<bool> {
    match b {
        SHIITAKE => Some(false),
        BENITENGU => Some(true),
        _ => None,
    }
}

/// Un champignon geant (`red` : le beni-tengu) dont le pied est en (0, 0, 0), a la hauteur `y0` du monde ; `at` dit
/// ce qu'il y a autour (le petit champignon compte pour de l'air). Rend ses blocs, chapeau d'abord, ou None s'il n'a
/// pas la place : le pied et, pour le shiitake, son chapeau doivent trouver de l'air ou du feuillage. Ses blocs ne
/// prennent pas la place de ce qui est solide (buches et le reste).
pub fn huge(red: bool, rng: &mut Rng, y0: i32, world_top: i32, at: &dyn Fn([i32; 3]) -> Cell) -> Option<Vec<([i32; 3], B, u8)>> {
    let mut h = rng.range(0, 3) + 4;
    if rng.range(0, 12) == 0 {
        h *= 2;
    }
    if y0 < 1 || y0 + h + 1 > world_top {
        return None;
    }
    for dy in 0..=h {
        let r = if !red && dy > 3 { 3 } else { 0 };
        for dx in -r..=r {
            for dz in -r..=r {
                if !matches!(at([dx, dy, dz]), Cell::Air | Cell::Leaves | Cell::Kept) {
                    return None;
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut put = |q: [i32; 3], b: B, m: u8| {
        if !matches!(at(q), Cell::Log | Cell::Hard | Cell::Mud | Cell::Roots) {
            out.push((q, b, m));
        }
    };
    // Les faces : +x, -x, +y, -y, +z, -z ; `skin` liste celles qui montrent la peau.
    let flesh = |skin: [bool; 6]| (0..6).filter(|f| !skin[*f]).fold(0u8, |m, f| m | 1 << f);
    if red {
        for dy in h - 3..=h {
            let r: i32 = if dy < h { 2 } else { 1 };
            for dx in -r..=r {
                for dz in -r..=r {
                    let (x_edge, z_edge) = (dx.abs() == r, dz.abs() == r);
                    if dy >= h || x_edge != z_edge {
                        put([dx, dy, dz], ONI_BENITENGU, flesh([dx > 0, dx < 0, dy >= h - 1, false, dz > 0, dz < 0]));
                    }
                }
            }
        }
    } else {
        let r: i32 = 3;
        for dx in -r..=r {
            for dz in -r..=r {
                let (x_edge, z_edge) = (dx.abs() == r, dz.abs() == r);
                if x_edge && z_edge {
                    continue;
                }
                let west = dx == -r || z_edge && dx == 1 - r;
                let east = dx == r || z_edge && dx == r - 1;
                let north = dz == -r || x_edge && dz == 1 - r;
                let south = dz == r || x_edge && dz == r - 1;
                put([dx, h, dz], ONI_SHIITAKE, flesh([east, west, true, false, south, north]));
            }
        }
    }
    for dy in 0..h {
        put([0, dy, 0], KINOKO_E, flesh([true, true, false, false, true, true]));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(p: [i32; 3]) -> Cell {
        if p[1] < 0 {
            Cell::Hard
        } else {
            Cell::Air
        }
    }

    #[test]
    fn a_brown_cap_is_flat_and_a_red_one_a_bell() {
        for seed in 1..40u64 {
            let brown = huge(false, &mut Rng::new(seed), 64, 320, &open).unwrap();
            let stems = brown.iter().filter(|x| x.1 == KINOKO_E).count() as i32;
            assert!(matches!(stems, 4..=6 | 8 | 10 | 12), "{stems}");
            let caps: Vec<_> = brown.iter().filter(|x| x.1 == ONI_SHIITAKE).collect();
            assert_eq!(caps.len(), 45);
            assert!(caps.iter().all(|c| c.0[1] == stems && c.2 & 8 != 0 && c.2 & 4 == 0));
            // Le bord ouest montre sa peau a l'ouest, le milieu sa chair ; l'encoche des coins aussi.
            let at = |x: i32, z: i32| caps.iter().find(|c| c.0[0] == x && c.0[2] == z).unwrap().2;
            assert_eq!((at(-3, 0) & 2, at(0, 0) & 2, at(-2, -3) & 2, at(0, -3) & 32), (0, 2, 0, 0));
            assert_eq!(at(0, 0), 2 | 1 | 8 | 16 | 32);
            let red = huge(true, &mut Rng::new(seed), 64, 320, &open).unwrap();
            let h = red.iter().filter(|x| x.1 == KINOKO_E).count() as i32;
            let cap: Vec<_> = red.iter().filter(|x| x.1 == ONI_BENITENGU).collect();
            // Trois anneaux de douze, un dessus de neuf.
            assert_eq!((cap.len(), cap.iter().filter(|c| c.0[1] == h).count()), (45, 9));
            assert!(cap.iter().all(|c| (h - 3..=h).contains(&c.0[1])));
            let top = cap.iter().find(|c| c.0 == [0, h, 0]).unwrap().2;
            assert_eq!(top, 1 | 2 | 8 | 16 | 32);
            assert_eq!(cap.iter().find(|c| c.0 == [2, h - 3, 0]).unwrap().2, 2 | 4 | 8 | 16 | 32);
        }
        // Le pied montre ses lamelles en haut et en bas.
        let brown = huge(false, &mut Rng::new(3), 64, 320, &open).unwrap();
        assert!(brown.iter().filter(|x| x.1 == KINOKO_E).all(|x| x.2 == 4 | 8));
    }

    #[test]
    fn it_needs_room_and_spares_what_is_solid() {
        // Un toit a 4 de haut arrete le shiitake (son chapeau est verifie) ; un mur a deux cases n'arrete pas le
        // beni-tengu, dont seul le pied est verifie, mais son chapeau le contourne.
        let roof = |p: [i32; 3]| if p[1] < 0 || p[1] == 4 { Cell::Hard } else { Cell::Air };
        assert!((1..30).all(|s| huge(false, &mut Rng::new(s), 64, 320, &roof).is_none()));
        let wall = |p: [i32; 3]| if p[1] < 0 || p[0] == 2 { Cell::Hard } else { Cell::Air };
        let red = huge(true, &mut Rng::new(5), 64, 320, &wall).unwrap();
        assert!(red.iter().all(|x| x.0[0] != 2) && red.iter().any(|x| x.0[0] == -2));
        assert!(huge(true, &mut Rng::new(5), 64, 68, &open).is_none());
        // Les feuillages ne genent pas.
        let leafy = |p: [i32; 3]| if p[1] < 0 { Cell::Hard } else { Cell::Leaves };
        assert!(huge(false, &mut Rng::new(5), 64, 320, &leafy).is_some());
    }

    #[test]
    fn faces_turn_to_flesh_against_their_own() {
        let get = |q: [i32; 3]| if q == [1, 0, 0] || q == [0, -1, 0] { ONI_SHIITAKE } else if q == [0, 1, 0] { KINOKO_E } else { 0 };
        assert_eq!(joined(get, [0, 0, 0], ONI_SHIITAKE, 0), 1 | 8);
        assert_eq!(joined(get, [0, 0, 0], ONI_SHIITAKE, 16), 1 | 8 | 16);
        assert_eq!(joined(get, [0, 0, 0], KINOKO_E, 0), 4);
        assert!(ground(GRASS) && !ground(crate::blocks::STONE) && huge_of(SHIITAKE) == Some(false));
    }

    #[test]
    fn caps_drop_a_few_mushrooms_and_stems_nothing() {
        use crate::items::{drops, drops_with};
        let mut rng = Rng::new(9);
        let mut seen = [0; 3];
        for _ in 0..9000 {
            let d = drops(ONI_BENITENGU, 0, &mut rng);
            assert!(d.iter().all(|s| s.id == BENITENGU as crate::items::Id));
            seen[d.first().map_or(0, |s| s.n as usize)] += 1;
        }
        assert!(seen[0] > 6600 && seen[0] < 7400 && seen[1] > 800 && seen[2] > 800, "{seen:?}");
        assert!(drops(KINOKO_E, 0, &mut rng).is_empty());
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert_eq!(drops_with(KINOKO_E, 12, &mut rng, silk)[0].id, KINOKO_E as crate::items::Id);
        assert_eq!(crate::items::compost_chance(ONI_SHIITAKE as crate::items::Id), 0.85);
    }
}
