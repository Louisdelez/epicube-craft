//! Les tsubu, les particules courantes (les particules de Minecraft 26.3, en nos propres mots) :
//! - ce que les blocs font d'eux-memes (`animateTick`) : vingt fois par seconde, 667 cases tirees au hasard a 16
//!   blocs et autant a 32 ; la case tiree fume, flambe, goutte ou scintille selon ce qu'elle est (torches, bougies,
//!   feu, irori, fourneaux, lave, gouttes sous les plafonds, fil de ki, voile du torii, portail celeste, autel et ses
//!   bibliotheques, feuillages qui tombent et s'egouttent sous la pluie, stele maudite, onibi, cendres de Yomi) ;
//! - ce qui arrive : le nuage d'une explosion, les eclats du bloc que l'on mine, les miettes d'un repas, le croissant
//!   d'un balayage, les coeurs sombres des degats, les tourbillons des effets.
//!
//! Une particule courante n'a pas de tuile : son numero (a partir de `BASE`) dit sa couleur, sa taille et si elle
//! luit d'elle-meme (`look`).
use glam::{IVec3, Vec3};
use shared::blocks::{self as bk, B};

pub const BASE: u16 = u16::MAX - 64;
pub const SMOKE: u16 = BASE;
pub const BIG_SMOKE: u16 = BASE + 1;
pub const FLAME: u16 = BASE + 2;
pub const SOUL_FLAME: u16 = BASE + 3;
pub const GREEN_FLAME: u16 = BASE + 4;
pub const KI: u16 = BASE + 5;
pub const DRIP_WATER: u16 = BASE + 6;
pub const DRIP_LAVA: u16 = BASE + 7;
pub const LAVA: u16 = BASE + 8;
pub const PORTAL: u16 = BASE + 9;
pub const GLYPH: u16 = BASE + 10;
pub const ASH: u16 = BASE + 11;
pub const WHITE_ASH: u16 = BASE + 12;
pub const PETAL: u16 = BASE + 13;
pub const CLOUD: u16 = BASE + 14;
pub const SWEEP: u16 = BASE + 15;
pub const DAMAGE: u16 = BASE + 16;
pub const HAPPY: u16 = BASE + 17;
pub const SPELL: u16 = BASE + 18;
pub const SPLASH: u16 = BASE + 19;
pub const CRUMB: u16 = BASE + 20;
pub const LEAF: u16 = BASE + 21;
pub const MAPLE: u16 = BASE + 22;
pub const COUNT: u16 = 23;

/// Les noms des tsubu pour la commande /particule (dans l'ordre des numeros).
pub const NAMES: [&str; COUNT as usize] = shared::proto::particle::NAMES;

/// La duree et la pesanteur d'une tsubu lancee par /particule.
pub fn defaults(tile: u16) -> (f32, f32) {
    match tile {
        SMOKE => (1.0, -0.4),
        BIG_SMOKE | CLOUD => (1.2, -0.4),
        FLAME | SOUL_FLAME | GREEN_FLAME => (0.6, -0.05),
        DRIP_WATER | DRIP_LAVA => (1.5, 10.0),
        LAVA => (1.2, 9.0),
        CRUMB | SPLASH => (0.6, 12.0),
        ASH | WHITE_ASH => (4.0, 0.0),
        PETAL | LEAF | MAPLE => (4.0, 0.04),
        SWEEP => (0.3, 0.0),
        DAMAGE => (0.6, 4.0),
        _ => (1.0, 0.0),
    }
}

/// Une particule a faire naitre : ou, sa vitesse, sa duree, sa tuile (ou son numero de tsubu), sa pesanteur.
pub struct Puff {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
    pub tile: u16,
    pub grav: f32,
}

/// L'allure d'une tsubu : sa couleur, sa demi-taille (x, y, z), si elle luit, et si c'est le coeur (tuile) tinte.
pub fn look(tile: u16, life: f32) -> Option<([u8; 4], Vec3, bool)> {
    if !(BASE..BASE + COUNT).contains(&tile) {
        return None;
    }
    let grow = (1.0 - life.min(2.0) / 2.0).max(0.0);
    Some(match tile {
        SMOKE => ([80, 80, 84, 255], Vec3::splat(0.04 + 0.03 * grow), false),
        BIG_SMOKE => ([62, 62, 66, 255], Vec3::splat(0.09 + 0.08 * grow), false),
        FLAME => ([255, 176, 64, 255], Vec3::splat(0.035 * life.clamp(0.3, 1.0)), true),
        SOUL_FLAME => ([110, 210, 255, 255], Vec3::splat(0.035 * life.clamp(0.3, 1.0)), true),
        GREEN_FLAME => ([150, 255, 150, 255], Vec3::splat(0.035 * life.clamp(0.3, 1.0)), true),
        KI => ([235, 52, 40, 255], Vec3::splat(0.025), true),
        DRIP_WATER => ([70, 120, 255, 255], Vec3::new(0.02, 0.03, 0.02), false),
        DRIP_LAVA => ([255, 120, 24, 255], Vec3::new(0.02, 0.03, 0.02), true),
        LAVA => ([255, 150, 40, 255], Vec3::splat(0.035), true),
        PORTAL => ([196, 96, 255, 255], Vec3::splat(0.03), true),
        GLYPH => ([235, 235, 255, 255], Vec3::new(0.035, 0.035, 0.01), true),
        ASH => ([56, 50, 58, 255], Vec3::splat(0.02), false),
        WHITE_ASH => ([225, 225, 225, 255], Vec3::splat(0.02), false),
        PETAL => ([255, 178, 204, 255], Vec3::new(0.045, 0.008, 0.035), false),
        CLOUD => ([238, 236, 232, 255], Vec3::splat(0.18 + 0.2 * grow), false),
        SWEEP => ([240, 244, 255, 255], Vec3::new(0.55, 0.02, 0.14), true),
        DAMAGE => ([110, 18, 24, 255], Vec3::splat(0.05), false),
        HAPPY => ([120, 255, 130, 255], Vec3::splat(0.03), true),
        SPELL => ([196, 150, 255, 255], Vec3::splat(0.03), false),
        SPLASH => ([190, 215, 255, 255], Vec3::splat(0.02), false),
        CRUMB => ([214, 170, 106, 255], Vec3::splat(0.035), false),
        LEAF => ([86, 150, 64, 255], Vec3::new(0.045, 0.008, 0.035), false),
        MAPLE => ([214, 70, 40, 255], Vec3::new(0.045, 0.008, 0.035), false),
        _ => return None,
    })
}

/// Les six faces (ordre des blocs : +x, -x, +y, -y, +z, -z).
const FACES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// Ce qui entoure la case tiree.
pub struct Around<'a> {
    pub get: &'a dyn Fn(i32, i32, i32) -> (B, u8),
    /// Pleut-il au-dessus de cette case ? (pour l'egouttement des feuillages)
    pub rain_at: &'a dyn Fn(i32, i32, i32) -> bool,
    /// La dimension (1 : Yomi, ou flottent les cendres).
    pub dim: u8,
}

fn solid(b: B) -> bool {
    b != bk::AIR && bk::opaque(b)
}

/// Combien de temps une goutte qui tombe de `y` met a toucher le sol (on regarde 32 blocs plus bas au plus).
fn fall_time(a: &Around, x: i32, y: i32, z: i32, g: f32) -> f32 {
    let mut h = 0;
    while h < 32 && (a.get)(x, y - h - 1, z).0 == bk::AIR {
        h += 1;
    }
    (2.0 * (h as f32 + 0.9) / g).sqrt()
}

/// Ce que fait la case `p` quand le hasard la tire (`r` donne des nombres de 0 a 1).
pub fn animate(p: IVec3, a: &Around, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    let (b, m) = (a.get)(p.x, p.y, p.z);
    let c = p.as_vec3() + Vec3::splat(0.5);
    let mut puff = |pos: Vec3, vel: Vec3, life: f32, tile: u16, grav: f32| out.push(Puff { pos, vel, life, tile, grav });
    match b {
        bk::AIR => {
            // Les cendres de Yomi, dans l'air (les ambiances des contrees du Nether).
            if a.dim == 1 && r() < 0.012 {
                let pos = p.as_vec3() + Vec3::new(r(), r(), r());
                puff(pos, Vec3::new(r() - 0.5, -0.1, r() - 0.5) * 0.3, 4.0 + r() * 3.0, if r() < 0.3 { WHITE_ASH } else { ASH }, 0.0);
            }
        }
        bk::TORCH | bk::COPPER_TORCH | shared::tamashii::TORCH => {
            // Au mur, la flamme est plus haut, contre lui.
            let at = shared::signal::attach_of(m);
            let low = if b == bk::TORCH { 0.2 } else { 0.1 };
            let top = c + if at == [0, -1, 0] { Vec3::Y * low } else { Vec3::new(at[0] as f32 * 0.3, low + 0.2, at[2] as f32 * 0.3) };
            let flame = match b {
                bk::TORCH => FLAME,
                bk::COPPER_TORCH => GREEN_FLAME,
                _ => SOUL_FLAME,
            };
            puff(top, Vec3::ZERO, 0.6 + r() * 0.8, SMOKE, -0.4);
            puff(top, Vec3::ZERO, 0.4 + r() * 0.4, flame, -0.05);
        }
        bk::SIGTORCH if m & 1 == 1 => {
            let at = shared::signal::attach_of(m);
            let off = if at == [0, -1, 0] { Vec3::Y * 0.2 } else { Vec3::new(-at[0] as f32 * 0.27, 0.42, -at[2] as f32 * 0.27) };
            puff(c + off + Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5) * 0.1, Vec3::ZERO, 0.5 + r() * 0.5, KI, 0.0);
        }
        bk::WIRE if m & 15 > 0 && r() * 15.0 < (m & 15) as f32 => {
            puff(p.as_vec3() + Vec3::new(r(), 0.06, r()), Vec3::Y * 0.1, 0.5 + r() * 0.4, KI, 0.0);
        }
        _ if bk::is_candle(b) && m & bk::CANDLE_LIT != 0 => {
            puff(c + Vec3::new((r() - 0.5) * 0.3, 0.05, (r() - 0.5) * 0.3), Vec3::ZERO, 0.4, FLAME, -0.05);
            if r() < 0.3 {
                puff(c + Vec3::Y * 0.1, Vec3::ZERO, 0.8, SMOKE, -0.4);
            }
        }
        bk::FIRE => {
            for _ in 0..3 {
                puff(p.as_vec3() + Vec3::new(r(), r() * 0.5 + 0.5, r()), Vec3::ZERO, 0.8 + r() * 0.6, BIG_SMOKE, -0.6);
            }
        }
        // L'irori allume (le feu de camp) : une colonne de fumee qui monte haut, et parfois une braise ; sur une botte
        // de paille, c'est un signal, sa fumee monte bien plus haut (CampfireBlock.SIGNAL_FIRE).
        _ if shared::tamashii::is_irori(b) && m & 1 == 1 => {
            let signal = (a.get)(p.x, p.y - 1, p.z).0 == bk::WARA;
            let life = if signal { 12.0 + r() * 6.0 } else { 5.0 + r() * 3.0 };
            puff(c + Vec3::new((r() - 0.5) * 0.6, 0.4, (r() - 0.5) * 0.6), Vec3::new(0.0, 1.2, 0.0), life, BIG_SMOKE, -0.05);
            if r() < 0.3 {
                let ember = if b == shared::tamashii::IRORI { SOUL_FLAME } else { LAVA };
                puff(c + Vec3::Y * 0.4, Vec3::new(r() - 0.5, 2.0, r() - 0.5), 1.0, ember, 4.0);
            }
        }
        // L'obsidienne en larmes : une larme violette tombe parfois de son dessous (DRIPPING_OBSIDIAN_TEAR).
        shared::tamashii::NAMIDA if r() < 0.1 && (a.get)(p.x, p.y - 1, p.z).0 == bk::AIR => {
            let life = fall_time(a, p.x, p.y, p.z, 10.0);
            puff(p.as_vec3() + Vec3::new(0.2 + r() * 0.6, -0.05, 0.2 + r() * 0.6), Vec3::ZERO, life, PORTAL, 10.0);
        }
        // Le tōrō de rappel charge : des volutes violettes qui montent (RespawnAnchorBlock.animateTick).
        shared::tamashii::ANCHOR if shared::tamashii::charge(m) > 0 && r() < 0.3 => {
            puff(p.as_vec3() + Vec3::new(r(), 1.0, r()), Vec3::new(0.0, 0.6 + r() * 0.4, 0.0), 1.0 + r(), PORTAL, 0.0);
        }
        // Fourneau, tatara et shichirin allumes : de la fumee et une flamme devant la gueule.
        _ if shared::ro::is_oven(b) && m & shared::ro::LIT != 0 && r() < 0.6 => {
            let f = FACES[shared::ro::front(m)];
            let pos = c + Vec3::new(f[0] as f32 * 0.52, (r() * 6.0 - 3.0) / 16.0 - 0.15, f[2] as f32 * 0.52) + Vec3::new(f[2] as f32, 0.0, f[0] as f32) * (r() - 0.5) * 0.6;
            puff(pos, Vec3::ZERO, 0.8, SMOKE, -0.4);
            puff(pos, Vec3::ZERO, 0.5, FLAME, -0.05);
        }
        // La stele maudite : fumee et flamme sans arret.
        bk::SPAWNER => {
            puff(p.as_vec3() + Vec3::new(r(), r(), r()), Vec3::ZERO, 0.8, SMOKE, -0.4);
            puff(p.as_vec3() + Vec3::new(r(), r(), r()), Vec3::ZERO, 0.5, FLAME, -0.05);
        }
        bk::ONIBI => {
            puff(c + Vec3::new(r() - 0.5, 0.0, r() - 0.5) * 0.6, Vec3::Y * 0.3, 0.8 + r() * 0.6, SOUL_FLAME, -0.1);
        }
        // Le voile du torii (le portail du Nether) : quatre points violets qui s'en echappent.
        bk::ABYSS_PORTAL if m & 2 != 0 => {
            for _ in 0..4 {
                let pos = p.as_vec3() + Vec3::new(r(), r(), r());
                puff(pos, Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5) * 1.0, 0.6 + r() * 0.8, PORTAL, 0.0);
            }
        }
        // Le portail celeste (celui de l'End) : une fumee a sa surface.
        bk::ZENITH_PORTAL => {
            puff(p.as_vec3() + Vec3::new(r(), 0.8, r()), Vec3::ZERO, 0.8, SMOKE, -0.2);
        }
        // L'autel : des glyphes partent des bibliotheques a deux pas et filent vers lui.
        bk::ENCHANT_TABLE => {
            for dz in -2..=2i32 {
                for dx in -2..=2i32 {
                    if dx.abs() != 2 && dz.abs() != 2 {
                        continue;
                    }
                    for dy in 0..=1 {
                        if (a.get)(p.x + dx, p.y + dy, p.z + dz).0 == bk::BOOKSHELF && r() < 1.0 / 16.0 {
                            let from = c + Vec3::new(dx as f32 + r() - 0.5, dy as f32 + r() * 0.5, dz as f32 + r() - 0.5);
                            let to = c + Vec3::Y * 0.7;
                            puff(from, (to - from) / 1.1, 1.1, GLYPH, 0.0);
                        }
                    }
                }
            }
        }
        bk::LAVA => {
            // Une bulle de lave saute de la surface (une fois sur cent).
            if (a.get)(p.x, p.y + 1, p.z).0 == bk::AIR && r() < 0.01 {
                puff(p.as_vec3() + Vec3::new(r(), 1.0, r()), Vec3::new(r() - 0.5, 2.5 + r() * 1.5, r() - 0.5), 1.2, LAVA, 9.0);
            }
            drip(p, a, r, out, DRIP_LAVA);
        }
        bk::WATER => drip(p, a, r, out, DRIP_WATER),
        _ if shared::woods::is_leaves(b) => {
            let below = (a.get)(p.x, p.y - 1, p.z).0;
            if below == bk::AIR || !solid(below) {
                // Sous la pluie, un feuillage s'egoutte (une fois sur quinze).
                if (a.rain_at)(p.x, p.y + 1, p.z) && r() < 1.0 / 15.0 {
                    let life = fall_time(a, p.x, p.y, p.z, 10.0);
                    puff(p.as_vec3() + Vec3::new(r(), -0.05, r()), Vec3::ZERO, life, DRIP_WATER, 10.0);
                }
                // Une feuille tombe (les sakura bien plus souvent, en petales).
                let sakura = shared::woods::leaves_of(b) == Some(shared::woods::SAKURA);
                if r() < if sakura { 0.1 } else { 0.01 } {
                    let tile = if sakura {
                        PETAL
                    } else if b == bk::MAPLE_LEAVES {
                        MAPLE
                    } else {
                        LEAF
                    };
                    let life = fall_time(a, p.x, p.y, p.z, 0.5).min(12.0);
                    puff(p.as_vec3() + Vec3::new(r(), -0.05, r()), Vec3::new(r() - 0.5, -0.3, r() - 0.5) * 0.6, life, tile, 0.04);
                }
            }
        }
        _ => {}
    }
}

/// Une goutte sous un plafond : de l'eau ou de la lave posee sur un bloc plein qui surplombe le vide (une fois sur
/// dix).
fn drip(p: IVec3, a: &Around, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>, tile: u16) {
    if r() >= 0.1 {
        return;
    }
    let roof = (a.get)(p.x, p.y - 1, p.z).0;
    if !solid(roof) || (a.get)(p.x, p.y - 2, p.z).0 != bk::AIR {
        return;
    }
    let g = 10.0;
    let life = fall_time(a, p.x, p.y - 1, p.z, g);
    out.push(Puff { pos: p.as_vec3() + Vec3::new(0.2 + r() * 0.6, -1.05, 0.2 + r() * 0.6), vel: Vec3::ZERO, life, tile, grav: g });
}

/// Le nuage d'une explosion : des volutes blanches qui s'etalent (l'EXPLOSION_EMITTER de Minecraft).
pub fn explosion(at: Vec3, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    for _ in 0..24 {
        let d = Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5);
        out.push(Puff { pos: at + d * 4.0, vel: d * 1.5 + Vec3::Y * 0.3, life: 0.6 + r() * 0.8, tile: CLOUD, grav: -0.2 });
    }
    for _ in 0..12 {
        let d = Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5);
        out.push(Puff { pos: at + d, vel: d * 6.0, life: 0.5 + r() * 0.5, tile: BIG_SMOKE, grav: -0.3 });
    }
}

/// Le croissant d'un balayage, devant celui qui frappe.
pub fn sweep(at: Vec3, out: &mut Vec<Puff>) {
    out.push(Puff { pos: at, vel: Vec3::ZERO, life: 0.3, tile: SWEEP, grav: 0.0 });
}

/// Les coeurs sombres des degats : un pour deux points (au moins un, au plus dix).
pub fn damage(at: Vec3, amount: f32, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    for _ in 0..((amount * 0.5) as usize).clamp(1, 10) {
        out.push(Puff { pos: at + Vec3::new(r() - 0.5, r() * 0.5, r() - 0.5) * 0.8, vel: Vec3::new(r() - 0.5, 1.5, r() - 0.5), life: 0.6, tile: DAMAGE, grav: 4.0 });
    }
}

/// Les miettes d'un repas, devant la bouche.
pub fn crumbs(mouth: Vec3, look: Vec3, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    for _ in 0..5 {
        let d = look * 0.4 + Vec3::new(r() - 0.5, r() * 0.3, r() - 0.5) * 0.3;
        out.push(Puff { pos: mouth + look * 0.35, vel: d * 2.0 + Vec3::Y * 1.2, life: 0.5, tile: CRUMB, grav: 12.0 });
    }
}

/// Un eclat du bloc que l'on mine, sur la face frappee.
pub fn crack(p: IVec3, face: IVec3, tile: u16, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    let f = face.as_vec3();
    let c = p.as_vec3() + Vec3::splat(0.5) + f * 0.55;
    let spread = (Vec3::ONE - f.abs()) * Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5) * 0.9;
    out.push(Puff { pos: c + spread, vel: f * 0.8 + Vec3::Y * 0.6, life: 0.4 + r() * 0.3, tile, grav: 12.0 });
}

/// Les tourbillons d'un effet autour de soi (de temps en temps, comme les particules d'effet de Minecraft).
pub fn swirl(at: Vec3, r: &mut dyn FnMut() -> f32, out: &mut Vec<Puff>) {
    out.push(Puff { pos: at + Vec3::new(r() - 0.5, r() * 1.8, r() - 0.5) * 0.8, vel: Vec3::Y * 0.4, life: 0.9, tile: SPELL, grav: -0.1 });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn rng() -> impl FnMut() -> f32 {
        let s = Cell::new(0x1234_5678u32);
        move || {
            let mut x = s.get();
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            s.set(x);
            (x >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    /// F4 : les torches fument et flambent, l'eau goutte sous le plafond, les bibliotheques envoient des glyphes,
    /// chaque tsubu a son allure.
    #[test]
    fn blocks_smoke_drip_and_glow() {
        let world = |x: i32, y: i32, z: i32| -> (B, u8) {
            match (x, y, z) {
                (0, 70, 0) => (bk::TORCH, 0),
                (5, 70, 0) => (bk::WATER, 0),
                (5, 69, 0) => (bk::STONE, 0),
                (10, 70, 0) => (bk::ENCHANT_TABLE, 0),
                (12, 70, 0) => (bk::BOOKSHELF, 0),
                (_, y, _) if y < 60 => (bk::STONE, 0),
                _ => (bk::AIR, 0),
            }
        };
        let a = Around { get: &world, rain_at: &|_, _, _| false, dim: 0 };
        let mut r = rng();
        let mut out = Vec::new();
        animate(IVec3::new(0, 70, 0), &a, &mut r, &mut out);
        assert_eq!(out.iter().map(|p| p.tile).collect::<Vec<_>>(), vec![SMOKE, FLAME]);
        out.clear();
        for _ in 0..200 {
            animate(IVec3::new(5, 70, 0), &a, &mut r, &mut out);
        }
        assert!(!out.is_empty() && out.iter().all(|p| p.tile == DRIP_WATER && p.pos.y < 69.0), "gouttes : {}", out.len());
        // Elle tombe de 68,95 au sol (59 + 1) en un peu plus de 1,3 s.
        assert!((out[0].life - (2.0f32 * 9.9 / 10.0).sqrt()).abs() < 0.01);
        out.clear();
        for _ in 0..200 {
            animate(IVec3::new(10, 70, 0), &a, &mut r, &mut out);
        }
        assert!(out.iter().any(|p| p.tile == GLYPH && p.vel.x < 0.0));
        for t in BASE..BASE + COUNT {
            assert!(look(t, 1.0).is_some(), "tsubu sans allure : {t}");
        }
        assert!(look(bk::t::HEART, 1.0).is_none());
        assert_eq!(NAMES.len(), COUNT as usize);
    }
}
