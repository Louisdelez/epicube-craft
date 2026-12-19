//! L'akagane ouvrage, qui verdit avec le temps comme le cuivre de Minecraft (WeatheringCopper, ChangeOverTimeBlock,
//! HoneycombItem, CopperBulbBlock, LightningRodBlock, l'eclair qui le nettoie) : quinze formes, chacune en quatre
//! etats de patine (neuf, terni, patine, rokusho, le vert-de-gris des toits de temples), cirees ou non.
//!
//! - A chaque tick au hasard, un bloc non cire tente sa chance une fois sur 17,6 (0,05688889). Il regarde les
//!   blocs d'akagane non cires a 4 pas au plus (distance de Manhattan) : un seul plus jeune que lui et il attend ;
//!   sinon sa chance vaut ((plus vieux + 1) / (plus vieux + meme age + 1))², fois 0,75 s'il est encore neuf.
//! - Le rayon de miel (mitsuro) le cire : il ne bouge plus. La hache retire la cire, ou sinon gratte un etat.
//! - La foudre qui le frappe le remet a neuf, puis fait reculer d'un etat 3 a 5 chemins de 1 a 8 pas autour.
//! - L'ampoule bascule a chaque front montant du ki ; allumee, elle donne 15, 12, 8 ou 4 de lumiere selon sa
//!   patine, et 15 a la balance qui la lit.
//! - Le koshi (barreaux), le kusari (chaine), le tsuri-doro (lanterne) et le hiraishin (paratonnerre) verdissent
//!   eux aussi ; le hiraishin attire la foudre a 128 blocs et donne 15 de ki un instant quand elle le frappe.
//! - La porte et la trappe d'akagane s'ouvrent a la main comme au ki.
//! - Le tansu d'akagane est la reserve ou puise le karakuri (le golem d'akagane), qui verdit lui aussi et, rokusho,
//!   finit en statue (CopperGolemStatueBlock) : quatre poses, et la hache la ranime tant qu'elle est neuve.
use crate::blocks::*;

/// Les formes, dans l'ordre des numeros.
pub const BLOCK: u8 = 0;
pub const CUT: u8 = 1;
pub const CHISELED: u8 = 2;
pub const GRATE: u8 = 3;
pub const SLAB: u8 = 4;
pub const STAIRS: u8 = 5;
pub const BULB: u8 = 6;
pub const BARS: u8 = 7;
pub const CHAIN: u8 = 8;
pub const LANTERN: u8 = 9;
pub const ROD: u8 = 10;
pub const DOOR: u8 = 11;
pub const TRAPDOOR: u8 = 12;
/// Le tansu d'akagane : un coffre de 27 cases, celui ou le golem d'akagane prend ce qu'il transporte.
pub const CHEST: u8 = 13;
/// La statue de karakuri : le golem d'akagane fige (meta : son sens en bits 0-1, sa pose en bits 2-3).
pub const STATUE: u8 = 14;
pub const FORMS: u8 = 15;
/// Hors des formes de l'akagane : le modele de la tama du Ryujin (`blocks::RYU_TAMA`).
pub const EGG: u8 = 20;
/// Le jūbako (voir `jubako`).
pub const JUBAKO: u8 = 21;
/// Le crane (voir `dokuro`).
pub const SKULL: u8 = 22;
/// Le shakujo celeste (voir `shakujo`).
pub const SHAKUJO: u8 = 23;
/// La tige et le bouton de la glycine celeste (voir `glycine`).
pub const GLYCINE: u8 = 24;
pub const GLYCINE_BUD: u8 = 25;
/// Le kanju (voir `kanju`).
pub const KANJU: u8 = 26;
/// Les umi-hotaru (voir `umihotaru`).
pub const PICKLE: u8 = 27;
/// La concretion de shōnyū (voir `shonyu`).
pub const DRIPSTONE: u8 = 28;
/// Les pousses de suishō et le cristal de roche, de 29 (petite) a 32 (le cristal) (voir `suisho`).
pub const BUD: u8 = 29;
/// Le cœur de fer (voir `shiren`).
pub const CORE: u8 = 33;
/// G8 : le chemin de terre battue (15/16), le daiza du sanctuaire (13/16, et son oeil), la meule toishi (au sol, au
/// mur, au plafond).
pub const PATH: u8 = 34;
pub const DAIZA: u8 = 35;
pub const GRINDSTONE: u8 = 36;
/// Etats de patine : 0 neuf, 1 terni, 2 patine, 3 rokusho.
pub const AGES: u8 = 4;
/// Fin (exclue) des numeros de l'akagane ouvrage.
pub const END: B = HIGH.start + FORMS as B * 8;
/// Numeros gardes a l'akagane ouvrage (seize formes) : les blocs suivants commencent la.
pub const RESERVED_END: B = HIGH.start + 16 * 8;

/// Chance, a chaque tick au hasard, qu'un bloc non cire essaie de vieillir (une fois par jour en moyenne).
pub const TICK_CHANCE: f32 = 0.056_888_89;
/// Distance (de Manhattan) a laquelle un bloc regarde ses voisins avant de vieillir.
pub const SCAN: i32 = 4;
/// Lumiere de l'ampoule allumee, selon sa patine.
pub const BULB_LIGHT: [u8; 4] = [15, 12, 8, 4];

/// Une variante d'akagane ouvrage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Copper {
    pub form: u8,
    pub age: u8,
    pub waxed: bool,
}

/// Forme, patine et cire d'un bloc d'akagane ouvrage (None pour un autre bloc).
pub fn of(b: B) -> Option<Copper> {
    if !(COPPER_BLOCK..END).contains(&b) {
        return None;
    }
    let k = b - COPPER_BLOCK;
    Some(Copper { form: (k / 8) as u8, age: (k % 4) as u8, waxed: k % 8 >= 4 })
}

/// Le numero d'une variante.
pub fn id(form: u8, age: u8, waxed: bool) -> B {
    COPPER_BLOCK + form.min(FORMS - 1) as B * 8 + if waxed { 4 } else { 0 } + age.min(AGES - 1) as B
}

pub fn is_bulb(b: B) -> bool {
    of(b).is_some_and(|c| c.form == BULB)
}

pub fn is_grate(b: B) -> bool {
    of(b).is_some_and(|c| c.form == GRATE)
}

/// La forme d'un bloc d'akagane ouvrage.
pub fn form(b: B) -> Option<u8> {
    of(b).map(|c| c.form)
}

pub fn is_rod(b: B) -> bool {
    form(b) == Some(ROD)
}

/// L'age d'un bloc qui vieillit encore ou a fini de vieillir (non cire) : c'est lui que ses voisins comptent.
pub fn weathering(b: B) -> Option<u8> {
    of(b).filter(|c| !c.waxed).map(|c| c.age)
}

/// L'etat suivant d'un bloc non cire, s'il n'est pas deja rokusho.
pub fn next(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed && c.age + 1 < AGES)?;
    Some(id(c.form, c.age + 1, false))
}

/// L'etat precedent d'un bloc non cire (ce que gratte la hache), s'il n'est pas neuf.
pub fn previous(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed && c.age > 0)?;
    Some(id(c.form, c.age - 1, false))
}

/// Le bloc remis a neuf (non cire seulement).
pub fn first(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed)?;
    Some(id(c.form, 0, false))
}

/// Le meme bloc, cire (None s'il l'est deja).
pub fn waxed(b: B) -> Option<B> {
    let c = of(b).filter(|c| !c.waxed)?;
    Some(id(c.form, c.age, true))
}

/// Le meme bloc sans sa cire (None s'il n'en a pas).
pub fn unwaxed(b: B) -> Option<B> {
    let c = of(b).filter(|c| c.waxed)?;
    Some(id(c.form, c.age, false))
}

/// La chance qu'un bloc d'age `own` passe a l'etat suivant, vu les ages des blocs non cires autour de lui
/// (None : l'un d'eux est plus jeune, il le retient).
pub fn chance(own: u8, neighbours: impl IntoIterator<Item = u8>) -> Option<f32> {
    let (mut older, mut same) = (0u32, 0u32);
    for a in neighbours {
        if a < own {
            return None;
        }
        if a > own {
            older += 1;
        } else {
            same += 1;
        }
    }
    let c = (older + 1) as f32 / (older + same + 1) as f32;
    Some(c * c * if own == 0 { 0.75 } else { 1.0 })
}

/// Les cases a 4 pas au plus (distance de Manhattan) de la case du bloc, sans elle.
pub fn scan_offsets() -> impl Iterator<Item = [i32; 3]> {
    (-SCAN..=SCAN).flat_map(|dx| {
        (-SCAN..=SCAN).flat_map(move |dy| {
            (-SCAN..=SCAN).filter_map(move |dz| (dx.abs() + dy.abs() + dz.abs() <= SCAN && (dx, dy, dz) != (0, 0, 0)).then_some([dx, dy, dz]))
        })
    })
}

/// Tuile d'une variante sur sa face `f` ; pour l'ampoule, `m` dit si elle est allumee (bit 0) et alimentee
/// (bit 1) ; pour la chaine, son axe (`chain_tile`). Le hiraishin est fait de metal plein, la lanterne a une
/// face avant et un dessus de metal.
pub fn tile(b: B, m: u8, f: usize) -> crate::blocks::Tile {
    let Some(c) = of(b) else { return 0 };
    let base = t::COPPER0 + c.age as crate::blocks::Tile * 8;
    let more = t::COPPER1 + c.age as crate::blocks::Tile * 5;
    let doors = t::COPPER_DOOR0 + c.age as crate::blocks::Tile * 3;
    match c.form {
        DOOR if m & DOOR_UPPER != 0 => doors + 1,
        DOOR => doors,
        TRAPDOOR => doors + 2,
        CHEST => t::COPPER_CHEST0 + c.age as crate::blocks::Tile,
        BLOCK | ROD | STATUE => base,
        CUT | SLAB | STAIRS => base + 1,
        CHISELED => base + 2,
        GRATE => base + 3,
        BULB => base + 4 + (m & 3) as crate::blocks::Tile,
        BARS => more,
        CHAIN => chain_tile(m, f, more + 1, more + 2, base),
        _ if f == 2 || f == 3 => base,
        _ => more + 3,
    }
}

/// L'icone d'une variante : celle du hiraishin le montre debout, avec sa pointe ; celle de la porte, entiere.
pub fn icon(b: B) -> Option<crate::blocks::Tile> {
    let c = of(b)?;
    match c.form {
        ROD => Some(t::COPPER1 + c.age as crate::blocks::Tile * 5 + 4),
        DOOR => Some(t::DOOR_ICONS + 2 + c.age as crate::blocks::Tile),
        _ => None,
    }
}

/// La tuile d'une face de chaine (ou de ce qui s'etire le long d'un axe) : les maillons debout `v` si l'axe
/// court le long de la hauteur de la tuile sur cette face, couches `h` s'il court sur sa largeur, et `end`
/// pour les bouts. L'axe est dans `m` (0 y, 1 x, 2 z) ; les faces sont dans l'ordre +X, -X, +Y, -Y, +Z, -Z.
pub fn chain_tile(m: u8, f: usize, v: crate::blocks::Tile, h: crate::blocks::Tile, end: crate::blocks::Tile) -> crate::blocks::Tile {
    // Pour chaque face, l'axe de sa largeur et celui de sa hauteur (0 x, 1 y, 2 z) : voir client/src/mesh.rs.
    const UV: [(u8, u8); 6] = [(2, 1), (2, 1), (0, 2), (0, 2), (0, 1), (0, 1)];
    let axis = chain_axis(m);
    let (u, w) = UV[f.min(5)];
    if axis == w {
        v
    } else if axis == u {
        h
    } else {
        end
    }
}

/// L'axe d'une chaine (0 x, 1 y, 2 z) d'apres sa meta (0 debout, 1 selon x, 2 selon z).
pub fn chain_axis(m: u8) -> u8 {
    match m & 3 {
        1 => 0,
        2 => 2,
        _ => 1,
    }
}

/// Les boites d'une chaine, d'un tsuri-doro ou d'un hiraishin, en seiziemes de bloc (comme les modeles de
/// Minecraft) puis en blocs : `collide` pour les corps. La chaine suit son axe ; le tsuri-doro se pose (bit 0
/// a 0) ou pend (bit 0 a 1) ; le hiraishin pointe a l'oppose de son support (`attach` dans les bits 1 a 3).
pub fn model_boxes(kind: u8, m: u8, collide: bool) -> Vec<Box6> {
    let px = |b: [f32; 6]| b.map(|v| v / 16.0);
    match kind {
        CHAIN => {
            let b = px([6.5, 0.0, 6.5, 9.5, 16.0, 9.5]);
            vec![along(b, chain_axis(m))]
        }
        LANTERN if m & 1 == 1 => vec![px([5.0, 1.0, 5.0, 11.0, 8.0, 11.0]), px([6.0, 8.0, 6.0, 10.0, 10.0, 10.0])],
        LANTERN => vec![px([5.0, 0.0, 5.0, 11.0, 7.0, 11.0]), px([6.0, 7.0, 6.0, 10.0, 9.0, 10.0])],
        // La statue : une colonne de 10 sur 14 pour les corps ; a voir, le karakuri dans sa pose.
        STATUE if collide => vec![px([3.0, 0.0, 3.0, 13.0, 14.0, 13.0])],
        STATUE => statue_boxes(m).into_iter().map(|b| facing(px(b), m & 3)).collect(),
        // La tama du Ryujin : un oeuf en huit tranches (DragonEggBlock), qui arrete les corps sur 14 de large.
        EGG if collide => vec![px([1.0, 0.0, 1.0, 15.0, 16.0, 15.0])],
        // Le jūbako : son corps et son couvercle (voir `jubako`).
        JUBAKO => crate::jubako::boxes(m, collide),
        SKULL => crate::dokuro::boxes(m),
        SHAKUJO => crate::shakujo::boxes(m, collide),
        GLYCINE => crate::glycine::boxes(false, m),
        GLYCINE_BUD => crate::glycine::boxes(true, m),
        // Le kanju : un cube de six seiziemes au milieu de sa case (ConduitBlock.SHAPE).
        KANJU => vec![px([5.0, 5.0, 5.0, 11.0, 11.0, 11.0])],
        // Le cœur de fer : un cube de huit seiziemes pose au milieu (HeavyCoreBlock.SHAPE).
        CORE => vec![px([4.0, 0.0, 4.0, 12.0, 8.0, 12.0])],
        // Les umi-hotaru : une a quatre colonies ; pour les corps, le pave qui les tient (SeaPickleBlock.*_AABB).
        DRIPSTONE => crate::shonyu::boxes(m, collide),
        // Le chemin de terre battue : quinze seiziemes (DirtPathBlock.SHAPE).
        PATH => vec![[0.0, 0.0, 0.0, 1.0, crate::tsuika::PATH_HEIGHT, 1.0]],
        // Le daiza : treize seiziemes (EndPortalFrameBlock.BASE_SHAPE), l'oeil pose dessus (EYE_SHAPE).
        DAIZA if crate::jingu::has_eye(m) => vec![px([0.0, 0.0, 0.0, 16.0, 13.0, 16.0]), px([4.0, 13.0, 4.0, 12.0, 16.0, 12.0])],
        DAIZA => vec![px([0.0, 0.0, 0.0, 16.0, 13.0, 16.0])],
        GRINDSTONE => grindstone_boxes(m),
        BUD..=32 => crate::suisho::boxes(crate::suisho::of_stage(kind - BUD), m, collide),
        PICKLE if collide => vec![px([[6.0, 0.0, 6.0, 10.0, 6.0, 10.0], [3.0, 0.0, 3.0, 13.0, 6.0, 13.0], [2.0, 0.0, 2.0, 14.0, 6.0, 14.0], [2.0, 0.0, 2.0, 14.0, 7.0, 14.0]][(m & 3) as usize])],
        PICKLE => match m & 3 {
            0 => vec![px([6.0, 0.0, 6.0, 10.0, 6.0, 10.0])],
            1 => vec![px([3.0, 0.0, 3.0, 7.0, 6.0, 7.0]), px([9.0, 0.0, 8.0, 13.0, 4.0, 12.0])],
            2 => vec![px([6.0, 0.0, 9.0, 10.0, 6.0, 13.0]), px([2.0, 0.0, 2.0, 6.0, 4.0, 6.0]), px([9.0, 0.0, 3.0, 13.0, 6.0, 7.0])],
            _ => vec![px([2.0, 0.0, 2.0, 6.0, 6.0, 6.0]), px([10.0, 0.0, 2.0, 14.0, 4.0, 6.0]), px([2.0, 0.0, 10.0, 6.0, 7.0, 14.0]), px([9.0, 0.0, 9.0, 13.0, 5.0, 13.0])],
        },
        EGG => [(6.0, 15.0, 16.0), (5.0, 14.0, 15.0), (4.0, 13.0, 14.0), (3.0, 11.0, 13.0), (2.0, 8.0, 11.0), (1.0, 3.0, 8.0), (2.0, 1.0, 3.0), (3.0, 0.0, 1.0)]
            .into_iter()
            .map(|(i, y0, y1)| px([i, y0, i, 16.0 - i, y1, 16.0 - i]))
            .collect(),
        _ => {
            let up = crate::signal::neg(crate::signal::attach_of(m));
            let parts = if collide { vec![px([6.0, 0.0, 6.0, 10.0, 16.0, 10.0])] } else { vec![px([7.0, 0.0, 7.0, 9.0, 12.0, 9.0]), px([6.0, 12.0, 6.0, 10.0, 16.0, 10.0])] };
            parts.into_iter().map(|b| pointing(b, up)).collect()
        }
    }
}

/// La pose d'une statue (bits 2-3 de sa meta) : 0 debout, 1 assise, 2 en pleine course, 3 en etoile.
pub fn statue_pose(m: u8) -> u8 {
    (m >> 2) & 3
}

/// Le karakuri fige, en seiziemes, le visage vers +z : jambes, corps, bras, tete, et la petite lanterne au bout
/// de son antenne.
fn statue_boxes(m: u8) -> Vec<Box6> {
    let head = |y: f32| [[4.0, y, 4.5, 12.0, y + 5.0, 11.5], [7.5, y + 5.0, 7.5, 8.5, y + 6.0, 8.5], [6.8, y + 6.0, 6.8, 9.2, y + 7.4, 9.2]];
    let mut v: Vec<Box6> = match statue_pose(m) {
        // Assise : les jambes allongees devant, le corps au sol.
        1 => vec![
            [5.5, 0.0, 8.0, 7.5, 2.0, 13.0],
            [8.5, 0.0, 8.0, 10.5, 2.0, 13.0],
            [4.5, 0.0, 5.5, 11.5, 5.0, 10.5],
            [3.0, 1.0, 7.0, 4.5, 5.0, 9.0],
            [11.5, 1.0, 7.0, 13.0, 5.0, 9.0],
        ],
        // En course : une jambe en avant, l'autre en arriere, les bras a contretemps.
        2 => vec![
            [5.5, 0.0, 9.0, 7.5, 3.0, 11.0],
            [8.5, 0.0, 5.0, 10.5, 3.0, 7.0],
            [4.5, 3.0, 5.5, 11.5, 8.0, 10.5],
            [3.0, 4.0, 4.5, 4.5, 7.5, 6.5],
            [11.5, 4.0, 9.5, 13.0, 7.5, 11.5],
        ],
        // En etoile : bras leves, jambes ecartees.
        3 => vec![
            [3.5, 0.0, 7.0, 6.0, 3.0, 9.0],
            [10.0, 0.0, 7.0, 12.5, 3.0, 9.0],
            [4.5, 3.0, 5.5, 11.5, 8.0, 10.5],
            [2.0, 7.0, 7.0, 4.5, 11.0, 9.0],
            [11.5, 7.0, 7.0, 14.0, 11.0, 9.0],
        ],
        // Debout, les bras le long du corps.
        _ => vec![
            [5.5, 0.0, 7.0, 7.5, 3.0, 9.0],
            [8.5, 0.0, 7.0, 10.5, 3.0, 9.0],
            [4.5, 3.0, 5.5, 11.5, 8.0, 10.5],
            [3.0, 3.5, 7.0, 4.5, 7.5, 9.0],
            [11.5, 3.5, 7.0, 13.0, 7.5, 9.0],
        ],
    };
    v.extend(head(if statue_pose(m) == 1 { 5.0 } else { 8.0 }));
    v
}

/// La meule toishi (GrindstoneBlock) : deux pieds, deux pivots et la roue ; au sol, au mur (la roue loin du mur) ou
/// au plafond (renversee) selon `grindstone_face`, tournee selon `grindstone_dir`.
pub fn grindstone_boxes(m: u8) -> Vec<Box6> {
    const PARTS: [[f32; 6]; 5] = [[12.0, 0.0, 6.0, 14.0, 7.0, 10.0], [2.0, 0.0, 6.0, 4.0, 7.0, 10.0], [12.0, 7.0, 5.0, 14.0, 13.0, 11.0], [2.0, 7.0, 5.0, 4.0, 13.0, 11.0], [4.0, 4.0, 2.0, 12.0, 16.0, 14.0]];
    PARTS
        .iter()
        .map(|p| {
            let [x0, y0, z0, x1, y1, z1] = p.map(|v| v / 16.0);
            let b = match grindstone_face(m) {
                // Au mur : le haut de la meule pointe vers +z, ses pieds contre le mur (-z).
                1 => [x0, z0, y0, x1, z1, y1],
                2 => [x0, 1.0 - y1, z0, x1, 1.0 - y0, z1],
                _ => [x0, y0, z0, x1, y1, z1],
            };
            facing(b, grindstone_dir(m))
        })
        .collect()
}

/// La face d'attache d'une meule : 0 au sol, 1 au mur, 2 au plafond (bits 2 et 3).
pub fn grindstone_face(m: u8) -> u8 {
    ((m >> 2) & 3).min(2)
}

/// Le sens d'une meule (indice dans `signal::DIRS4`, bits 0 et 1) : au mur, loin du mur.
pub fn grindstone_dir(m: u8) -> u8 {
    m & 3
}

/// Une boite dessinee face a +z, tournee pour faire face a `DIRS4[dir]` (0 +x, 1 -x, 2 +z, 3 -z).
pub(crate) fn facing(b: Box6, dir: u8) -> Box6 {
    let [x0, y0, z0, x1, y1, z1] = b;
    match dir {
        0 => [z0, y0, 1.0 - x1, z1, y1, 1.0 - x0],
        1 => [1.0 - z1, y0, x0, 1.0 - z0, y1, x1],
        3 => [1.0 - x1, y0, 1.0 - z1, 1.0 - x0, y1, 1.0 - z0],
        _ => b,
    }
}

/// Une boite dessinee debout (selon y), couchee selon l'axe `axis` (0 x, 1 y, 2 z).
fn along(b: Box6, axis: u8) -> Box6 {
    match axis {
        0 => [b[1], b[0], b[2], b[4], b[3], b[5]],
        2 => [b[0], b[2], b[1], b[3], b[5], b[4]],
        _ => b,
    }
}

/// Une boite dessinee pointe en haut, tournee pour pointer vers `d`.
pub(crate) fn pointing(b: Box6, d: [i32; 3]) -> Box6 {
    let flip = |lo: f32, hi: f32| (1.0 - hi, 1.0 - lo);
    match d {
        [0, -1, 0] => {
            let (y0, y1) = flip(b[1], b[4]);
            [b[0], y0, b[2], b[3], y1, b[5]]
        }
        [1, 0, 0] => along(b, 0),
        [-1, 0, 0] => {
            let a = along(b, 0);
            let (x0, x1) = flip(a[0], a[3]);
            [x0, a[1], a[2], x1, a[4], a[5]]
        }
        [0, 0, 1] => along(b, 2),
        [0, 0, -1] => {
            let a = along(b, 2);
            let (z0, z1) = flip(a[2], a[5]);
            [a[0], a[1], z0, a[3], a[4], z1]
        }
        _ => b,
    }
}

/// Nom affiche d'une variante : sa forme, sa patine, sa cire.
pub fn name(b: B) -> Option<String> {
    let c = of(b)?;
    let form = [
        "Bloc d'akagane",
        "Akagane taille",
        "Akagane cisele",
        "Grille d'akagane",
        "Demi-bloc d'akagane taille",
        "Marches d'akagane taille",
        "Ampoule d'akagane",
        "Koshi d'akagane",
        "Kusari d'akagane",
        "Tsuri-doro d'akagane",
        "Hiraishin",
        "Porte d'akagane",
        "Trappe d'akagane",
        "Tansu d'akagane",
        "Statue de karakuri",
    ][c.form as usize];
    let age = ["", " terni", " patine", " rokusho"][c.age as usize];
    Some(format!("{form}{age}{}", if c.waxed { " cire" } else { "" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_round_trip_and_chain() {
        let mut seen = std::collections::HashSet::new();
        for form in 0..FORMS {
            for age in 0..AGES {
                for waxed in [false, true] {
                    let b = id(form, age, waxed);
                    assert!(seen.insert(b));
                    assert_eq!(of(b), Some(Copper { form, age, waxed }));
                }
            }
        }
        assert_eq!(seen.len(), 120);
        assert_eq!((id(0, 0, false), END), (COPPER_BLOCK, HIGH.start + 120));
        assert_eq!((id(CHEST, 0, false), id(STATUE, 0, false)), (COPPER_CHEST, COPPER_STATUE));
        assert_eq!((id(DOOR, 0, false), id(TRAPDOOR, 0, false)), (COPPER_DOOR, COPPER_TRAPDOOR));
        assert!(END <= RESERVED_END);
        assert_eq!((id(BARS, 0, false), id(CHAIN, 0, false), id(LANTERN, 0, false), id(ROD, 0, false)), (COPPER_BARS, COPPER_CHAIN, COPPER_LANTERN, LIGHTNING_ROD));
        assert_eq!(name(LIGHTNING_ROD + 6).as_deref(), Some("Hiraishin patine cire"));
        assert!(of(COPPER_BLOCK - 1).is_none() && of(END).is_none());
        // Le chemin de la patine, la cire, la hache.
        assert_eq!(next(COPPER_BLOCK), Some(COPPER_BLOCK + 1));
        assert_eq!(next(COPPER_BLOCK + 3), None);
        assert_eq!(next(waxed(COPPER_BLOCK).unwrap()), None);
        assert_eq!(previous(COPPER_BLOCK + 2), Some(COPPER_BLOCK + 1));
        assert_eq!(previous(COPPER_BLOCK), None);
        assert_eq!(waxed(CUT_COPPER + 2), Some(CUT_COPPER + 6));
        assert_eq!(unwaxed(CUT_COPPER + 6), Some(CUT_COPPER + 2));
        assert_eq!(first(COPPER_BULB + 3), Some(COPPER_BULB));
        assert_eq!(first(COPPER_BULB + 7), None);
        assert_eq!(weathering(COPPER_GRATE + 3), Some(3));
        assert_eq!(weathering(COPPER_GRATE + 7), None);
        assert_eq!(name(CUT_COPPER_SLAB + 6).as_deref(), Some("Demi-bloc d'akagane taille patine cire"));
        assert_eq!(name(COPPER_BLOCK).as_deref(), Some("Bloc d'akagane"));
    }

    #[test]
    fn weathering_chance_like_minecraft() {
        // Seul, un bloc neuf a 0,75 ; un bloc terni, 1.
        assert_eq!(chance(0, []), Some(0.75));
        assert_eq!(chance(1, []), Some(1.0));
        // Un voisin plus jeune le retient.
        assert_eq!(chance(1, [2, 0]), None);
        // Entoure de blocs du meme age, il vieillit lentement ; de plus vieux, vite.
        assert_eq!(chance(1, [1, 1, 1]), Some(1.0 / 16.0));
        assert_eq!(chance(1, [2, 2, 1]), Some((3.0f32 / 4.0).powi(2)));
        // La boule de distance 4 compte 128 cases autour du bloc.
        assert_eq!(scan_offsets().count(), 128);
    }

    #[test]
    fn tiles_and_shapes() {
        assert_eq!(tile(COPPER_BLOCK, 0, 0), t::COPPER0);
        assert_eq!(tile(CUT_COPPER_STAIRS + 1, 5, 4), t::COPPER0 + 9);
        assert_eq!(tile(COPPER_BULB + 7, 3, 2), t::COPPER0 + 3 * 8 + 7);
        assert_eq!(tile(COPPER_BARS + 2, 0, 4), t::COPPER1 + 10);
        assert_eq!(tile(LIGHTNING_ROD + 1, 0, 4), t::COPPER0 + 8);
        assert_eq!(icon(LIGHTNING_ROD + 1), Some(t::COPPER1 + 9));
        assert_eq!((tile(COPPER_LANTERN, 1, 4), tile(COPPER_LANTERN, 1, 2)), (t::COPPER1 + 3, t::COPPER0));
        // La chaine debout montre ses maillons debout sur les cotes, ses bouts dessus et dessous ; couchee selon x,
        // ses maillons couches sur les cotes z et dessus.
        assert_eq!((tile(COPPER_CHAIN, 0, 0), tile(COPPER_CHAIN, 0, 2)), (t::COPPER1 + 1, t::COPPER0));
        assert_eq!((tile(COPPER_CHAIN, 1, 4), tile(COPPER_CHAIN, 1, 2), tile(COPPER_CHAIN, 1, 0)), (t::COPPER1 + 2, t::COPPER1 + 2, t::COPPER0));
        assert_eq!((tile(COPPER_CHAIN, 2, 0), tile(COPPER_CHAIN, 2, 2), tile(COPPER_CHAIN, 2, 4)), (t::COPPER1 + 2, t::COPPER1 + 1, t::COPPER0));
        assert_eq!(shape(CUT_COPPER_SLAB + 5), Shape::Slab);
        assert_eq!(shape(CUT_COPPER_STAIRS + 7), Shape::Stairs);
        assert_eq!(shape(COPPER_BULB), Shape::Cube);
        assert_eq!(material(CUT_COPPER_SLAB + 6), CUT_COPPER + 6);
        assert!(opaque(COPPER_BLOCK) && !opaque(COPPER_GRATE + 2));
        assert_eq!((emit(COPPER_BULB + 1, 0), emit(COPPER_BULB + 1, 1), emit(COPPER_BULB + 7, 3)), (0, 12, 4));
        assert!(is_signal(COPPER_BULB + 5) && !is_signal(COPPER_BLOCK));
        assert!(is_signal(LIGHTNING_ROD + 3) && !is_signal(COPPER_CHAIN));
    }

    /// Les boites des modeles : la chaine suit son axe, le tsuri-doro pend ou se pose, le hiraishin pointe a
    /// l'oppose de son support, sa pointe au bout.
    #[test]
    fn model_boxes_follow_their_meta() {
        let close = |a: Box6, b: [f32; 6]| a.iter().zip(b.iter().map(|v| v / 16.0)).all(|(x, y)| (x - y).abs() < 1e-6);
        assert!(close(model_boxes(CHAIN, 0, true)[0], [6.5, 0.0, 6.5, 9.5, 16.0, 9.5]));
        assert!(close(model_boxes(CHAIN, 1, true)[0], [0.0, 6.5, 6.5, 16.0, 9.5, 9.5]));
        assert!(close(model_boxes(CHAIN, 2, true)[0], [6.5, 6.5, 0.0, 9.5, 9.5, 16.0]));
        assert!(close(model_boxes(LANTERN, 1, false)[1], [6.0, 8.0, 6.0, 10.0, 10.0, 10.0]));
        assert!(close(model_boxes(LANTERN, 0, false)[0], [5.0, 0.0, 5.0, 11.0, 7.0, 11.0]));
        // Pose au sol (attache 0, vers le bas) : debout, la pointe en haut.
        assert!(close(model_boxes(ROD, 0, false)[1], [6.0, 12.0, 6.0, 10.0, 16.0, 10.0]));
        // Au plafond (attache 5, vers le haut) : la pointe en bas.
        assert!(close(model_boxes(ROD, 5 << 1, false)[1], [6.0, 0.0, 6.0, 10.0, 4.0, 10.0]));
        // Contre un mur a l'ouest (attache 2, vers -x) : il pointe vers +x.
        assert!(close(model_boxes(ROD, 2 << 1, false)[1], [12.0, 6.0, 6.0, 16.0, 10.0, 10.0]));
        assert!(close(model_boxes(ROD, 4 << 1, true)[0], [6.0, 6.0, 0.0, 10.0, 10.0, 16.0]));
    }
}
