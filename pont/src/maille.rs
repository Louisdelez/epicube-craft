//! Le monde, resume pour un moteur qui ne dessine pas bloc par bloc : par tranche de 16 x 16 x 16, les blocs
//! qui se voient (ceux qui touchent de l'air, de l'eau, du verre...), fusionnes en grandes boites.
//! Un sous-sol plein ne coute rien ; une plaine tient en quelques dizaines de boites.
use shared::blocks::{self, Shape, B};
use shared::chunk::{Chunk, H};
use std::collections::HashMap;

/// Tranches par morceau de monde.
pub const SECTIONS: i32 = (H / 16) as i32;

pub type World = HashMap<(i32, i32), Chunk>;

/// Bloc a cet endroit ; None si le morceau n'est pas charge.
fn at(world: &World, x: i32, y: i32, z: i32) -> Option<B> {
    if y < 0 || y >= H as i32 {
        return Some(blocks::AIR);
    }
    world.get(&(x >> 4, z >> 4)).map(|c| c.get((x & 15) as usize, y as usize, (z & 15) as usize))
}

/// Bloc et meta a cet endroit ; de l'air hors du monde ou des morceaux charges.
fn at_bm(world: &World, x: i32, y: i32, z: i32) -> (B, u8) {
    if y < 0 || y >= H as i32 {
        return (blocks::AIR, 0);
    }
    match world.get(&(x >> 4, z >> 4)) {
        Some(c) => {
            let i = shared::chunk::idx((x & 15) as usize, y as usize, (z & 15) as usize);
            (c.b[i], c.m[i])
        }
        None => (blocks::AIR, 0),
    }
}

/// Les blocs que le jeu dessine a leur facon (lit, cadran, porte, tete de poussoir, voile du torii) :
/// chacun a part, avec sa meta entiere.
fn special(b: B) -> bool {
    matches!(b, blocks::BED | blocks::SUNDIAL | blocks::DOOR | blocks::PISTON_HEAD | blocks::ABYSS_PORTAL) || !matches!(blocks::shape(b), Shape::Cube | Shape::Fluid)
}

/// Ce que le dessin d'un bloc doit savoir de ses voisins (client/src/mesh.rs) : pour un fil, ses bras (bits 0
/// a 3, dans l'ordre +X, -X, +Z, -Z) et ceux qui grimpent (bits 4 a 7) ; pour une corde, 1 si elle court
/// selon x ; pour une cloture ou une cloison, ses bras (bits 0 a 3, meme ordre) ; pour des marches, leur
/// tournant (blocks::STAIR_STRAIGHT a STAIR_OUTER_RIGHT).
fn extra(world: &World, x: i32, y: i32, z: i32, b: B) -> u8 {
    let near = |dx: i32, dz: i32| at_bm(world, x + dx, y, z + dz);
    match b {
        blocks::WIRE => {
            let get = |q: [i32; 3]| at_bm(world, q[0], q[1], q[2]);
            let links = shared::signal::links(&get, [x, y, z]);
            let arms = shared::signal::pointed(links);
            (0..4).fold(0u8, |acc, k| acc | (arms[k] as u8) << k | ((links[k] == 2) as u8) << (k + 4))
        }
        blocks::TRIPWIRE => {
            let side = |dx: i32| matches!(at(world, x + dx, y, z), Some(blocks::TRIPWIRE | blocks::HOOK));
            (side(1) || side(-1)) as u8
        }
        _ => match blocks::shape(b) {
            Shape::Stairs => blocks::stair_form(at_bm(world, x, y, z).1, &near),
            Shape::Fence | Shape::Pane => blocks::arm_links(b, &near).iter().enumerate().fold(0u8, |acc, (k, on)| acc | (*on as u8) << k),
            // Le muret : ses voisins relies, puis ses cotes hauts (bit 4) et son poteau force (bit 5).
            Shape::Wall => blocks::arm_links(b, &near).iter().enumerate().fold(0u8, |acc, (k, on)| acc | (*on as u8) << k) | (at_bm(world, x, y, z).1 & 3) << 4,
            _ => 0,
        },
    }
}

/// Ce bloc se voit-il ? Un cube plein est cache quand ses six voisins sont des cubes opaques ; un liquide
/// ne montre que sa surface. Un voisin pas encore charge compte comme opaque : on ne dessine pas de murs
/// qui disparaitront a l'arrivee du morceau voisin.
fn shows(world: &World, x: i32, y: i32, z: i32, b: B) -> bool {
    let fluid = blocks::shape(b) == Shape::Fluid;
    for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
        // Sous le monde, rien a voir.
        if y + dy < 0 {
            continue;
        }
        match at(world, x + dx, y + dy, z + dz) {
            None => {}
            Some(n) if fluid => {
                if n != b && !blocks::opaque(n) {
                    return true;
                }
            }
            Some(n) => {
                if !blocks::opaque(n) {
                    return true;
                }
            }
        }
    }
    false
}

/// Octets par boite.
pub const BOX: usize = 11;

/// Les faces d'une boite qui se voient, un bit par face dans l'ordre du jeu (+X, -X, +Y, -Y, +Z, -Z) : une
/// face se voit si l'un des blocs qu'elle touche laisse passer le regard. L'experience ne revet que celles-la.
fn faces(world: &World, start: [i32; 3], size: [i32; 3], b: B) -> u8 {
    let fluid = blocks::shape(b) == Shape::Fluid;
    let open = |x: i32, y: i32, z: i32| match at(world, x, y, z) {
        None => false,
        Some(n) if fluid => n != b && !blocks::opaque(n),
        Some(n) => !blocks::opaque(n),
    };
    let [x0, y0, z0] = start;
    let [sx, sy, sz] = size;
    let mut mask = 0u8;
    for (bit, axis, side) in [(0, 0, sx), (1, 0, -1), (2, 1, sy), (3, 1, -1), (4, 2, sz), (5, 2, -1)] {
        let (ua, va) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let (us, vs) = ([sx, sy, sz][ua], [sx, sy, sz][va]);
        'face: for u in 0..us {
            for v in 0..vs {
                let mut c = [x0, y0, z0];
                c[axis] += side;
                c[ua] += u;
                c[va] += v;
                // Sous le monde, rien a voir.
                if c[1] < 0 {
                    continue;
                }
                if open(c[0], c[1], c[2]) {
                    mask |= 1 << bit;
                    break 'face;
                }
            }
        }
    }
    mask
}

/// Les boites d'une tranche : pour chacune, onze octets (x, y, z dans la tranche, largeur, hauteur,
/// profondeur, bloc sur deux octets (poids faible d'abord), faces qui se voient, meta, voisinage). Seuls les cubes et les liquides de meme
/// apparence fusionnent ; plantes, petits objets et blocs de forme particuliere restent seuls.
pub fn section(world: &World, cx: i32, cz: i32, sy: i32) -> Vec<u8> {
    let Some(chunk) = world.get(&(cx, cz)) else { return Vec::new() };
    let (bx, by, bz) = (cx * 16, sy * 16, cz * 16);
    let idx = |x: usize, y: usize, z: usize| (y * 16 + z) * 16 + x;
    // Ce qui se voit dans la tranche (0 : rien) : le bloc, et la meta qui compte pour son dessin.
    let mut grid = [0u32; 4096];
    let mut any = false;
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let i = shared::chunk::idx(x, by as usize + y, z);
                let (b, m) = (chunk.b[i], chunk.m[i]);
                if b != blocks::AIR && shows(world, bx + x as i32, by + y as i32, bz + z as i32, b) {
                    let m = if special(b) || blocks::shape(b) == Shape::Fluid { m } else { blocks::look_meta(b, m) };
                    grid[idx(x, y, z)] = b as u32 | (m as u32) << 16;
                    any = true;
                }
            }
        }
    }
    let mut out = Vec::with_capacity(BOX * 16);
    if !any {
        return out;
    }
    let merges = |b: B| matches!(blocks::shape(b), Shape::Cube | Shape::Fluid) && !special(b);
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let key = grid[idx(x, y, z)];
                if key == 0 {
                    continue;
                }
                let (b, m) = ((key & 0xffff) as B, (key >> 16) as u8);
                let (mut sx, mut sy_, mut sz) = (1, 1, 1);
                if merges(b) {
                    while x + sx < 16 && grid[idx(x + sx, y, z)] == key {
                        sx += 1;
                    }
                    let row = |g: &[u32; 4096], yy: usize, zz: usize| (x..x + sx).all(|xx| g[idx(xx, yy, zz)] == key);
                    while z + sz < 16 && row(&grid, y, z + sz) {
                        sz += 1;
                    }
                    while y + sy_ < 16 && (z..z + sz).all(|zz| row(&grid, y + sy_, zz)) {
                        sy_ += 1;
                    }
                }
                for yy in y..y + sy_ {
                    for zz in z..z + sz {
                        for xx in x..x + sx {
                            grid[idx(xx, yy, zz)] = 0;
                        }
                    }
                }
                let mask = if merges(b) { faces(world, [bx + x as i32, by + y as i32, bz + z as i32], [sx as i32, sy_ as i32, sz as i32], b) } else { 0x3f };
                let near = if merges(b) { 0 } else { extra(world, bx + x as i32, by + y as i32, bz + z as i32, b) };
                let [lo, hi] = b.to_le_bytes();
                out.extend_from_slice(&[x as u8, y as u8, z as u8, sx as u8, sy_ as u8, sz as u8, lo, hi, mask, m, near]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(height: usize) -> Chunk {
        let mut c = Chunk::new();
        for y in 0..height {
            for z in 0..16 {
                for x in 0..16 {
                    c.set(x, y, z, if y + 1 == height { blocks::GRASS } else { blocks::STONE });
                }
            }
        }
        c
    }

    #[test]
    fn a_plain_is_one_box_and_its_depths_cost_nothing() {
        let mut world = World::new();
        for cx in -1..=1 {
            for cz in -1..=1 {
                world.insert((cx, cz), flat(40));
            }
        }
        // Le sous-sol, entoure de pierre : rien a dessiner.
        assert!(section(&world, 0, 0, 0).is_empty());
        assert!(section(&world, 0, 0, 1).is_empty());
        // La surface : une seule boite d'herbe, de 16 x 1 x 16, a la hauteur 39 (7 dans sa tranche).
        // Seul le dessus se voit : les voisins sont pleins, le dessous aussi.
        assert_eq!(section(&world, 0, 0, 2), [0, 7, 0, 16, 1, 16, blocks::GRASS as u8, 0, 0b000100, 0, 0]);
        // Au-dessus : de l'air.
        assert!(section(&world, 0, 0, 3).is_empty());
    }

    #[test]
    fn a_hole_shows_its_walls_and_missing_neighbours_show_nothing() {
        let mut world = World::new();
        for cx in -1..=1 {
            for cz in -1..=1 {
                world.insert((cx, cz), flat(40));
            }
        }
        // On creuse un puits de deux blocs : ses parois et son fond apparaissent.
        world.get_mut(&(0, 0)).unwrap().set(5, 39, 5, blocks::AIR);
        world.get_mut(&(0, 0)).unwrap().set(5, 38, 5, blocks::AIR);
        let boxes = section(&world, 0, 0, 2);
        let stone: usize = boxes.chunks(BOX).filter(|b| b[6] == blocks::STONE as u8).map(|b| b[3] as usize * b[4] as usize * b[5] as usize).sum();
        assert_eq!(stone, 5, "quatre parois et le fond : {boxes:?}");
        let grass: usize = boxes.chunks(BOX).filter(|b| b[6] == blocks::GRASS as u8).map(|b| b[3] as usize * b[4] as usize * b[5] as usize).sum();
        assert_eq!(grass, 255);
        // Les parois du puits ne montrent que leur face tournee vers le trou.
        for b in boxes.chunks(BOX).filter(|b| b[6] == blocks::STONE as u8 && b[3] * b[4] * b[5] == 1) {
            assert_eq!(b[8].count_ones(), 1, "{b:?}");
        }
        // Un morceau seul, sans voisins charges : ses flancs ne sont pas dessines.
        let mut alone = World::new();
        alone.insert((0, 0), flat(40));
        assert_eq!(section(&alone, 0, 0, 2), [0, 7, 0, 16, 1, 16, blocks::GRASS as u8, 0, 0b000100, 0, 0]);
        assert!(section(&alone, 0, 0, 1).is_empty());
    }

    #[test]
    fn water_shows_only_its_surface_and_plants_stand_alone() {
        let mut world = World::new();
        let mut c = flat(32);
        for y in 32..36 {
            for z in 0..16 {
                for x in 0..16 {
                    c.set(x, y, z, blocks::WATER);
                }
            }
        }
        world.insert((0, 0), c);
        let boxes = section(&world, 0, 0, 2);
        // Une seule nappe : la surface de l'eau (hauteur 35, soit 3 dans la tranche).
        assert_eq!(boxes, [0, 3, 0, 16, 1, 16, blocks::WATER as u8, 0, 0b000100, 0, 0]);
        // Deux fleurs cote a cote ne fusionnent pas.
        let mut world = World::new();
        let mut c = flat(40);
        c.set(3, 40, 3, blocks::FLOWER);
        c.set(4, 40, 3, blocks::FLOWER);
        world.insert((0, 0), c);
        let flowers = section(&world, 0, 0, 2).chunks(BOX).filter(|b| b[6] == blocks::FLOWER as u8).count();
        assert_eq!(flowers, 2);
    }

    /// Les blocs ajoutes au-dela de 2048 (l'akagane ouvrage) partent sur deux octets, l'ampoule avec son etat.
    #[test]
    fn high_blocks_travel_on_two_bytes() {
        let mut world = World::new();
        let mut c = flat(40);
        c.set(3, 40, 3, blocks::COPPER_BULB + 2);
        c.m[shared::chunk::idx(3, 40, 3)] = 3;
        world.insert((0, 0), c);
        let boxes = section(&world, 0, 0, 2);
        let bulb: Vec<&[u8]> = boxes.chunks(BOX).filter(|b| u16::from_le_bytes([b[6], b[7]]) == blocks::COPPER_BULB + 2).collect();
        assert_eq!(bulb.len(), 1, "{boxes:?}");
        assert_eq!((bulb[0][0], bulb[0][1], bulb[0][2], bulb[0][9]), (3, 8, 3, 3));
    }

    /// Clotures et marches partent avec ce que leur dessin doit a leurs voisins : les bras, le tournant.
    #[test]
    fn fences_send_their_arms_and_stairs_their_turn() {
        use shared::woods;
        let mut world = World::new();
        let mut c = flat(40);
        // Trois kakine en equerre : celui du coin se lie vers +x et vers +z.
        for (x, z) in [(3, 3), (4, 3), (3, 4)] {
            c.set(x, 40, z, woods::fence(woods::SUGI));
        }
        // Deux marches en equerre : la premiere monte vers +x, sa voisine de devant vers +z.
        c.set(8, 40, 8, woods::stairs(woods::SUGI));
        c.set(9, 40, 8, woods::stairs(woods::SUGI));
        c.m[shared::chunk::idx(9, 40, 8)] = 2;
        world.insert((0, 0), c);
        let boxes = section(&world, 0, 0, 2);
        let near = |x: u8, z: u8| boxes.chunks(BOX).find(|b| (b[0], b[1], b[2]) == (x, 8, z)).map(|b| b[10]);
        assert_eq!(near(3, 3), Some(0b0101), "le coin : +x et +z");
        assert_eq!(near(4, 3), Some(0b0010), "le bout : -x");
        assert_eq!(near(3, 4), Some(0b1000), "le bout : -z");
        let turn = near(8, 8).unwrap();
        assert!(matches!(turn, blocks::STAIR_OUTER_LEFT | blocks::STAIR_OUTER_RIGHT), "un coin sortant : {turn}");
        assert_eq!(near(9, 8), Some(blocks::STAIR_STRAIGHT), "sa voisine reste droite");
    }
}
