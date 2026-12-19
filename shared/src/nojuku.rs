//! G92 : le campement abandonne de la generation 4, assemble comme l'abandoned_camp de Minecraft 26.3 : dix-huit
//! sortes, une par pays (bambouseraie, foret de shirakaba, cerisaie, foret tachetee, foret fleurie, foret, prairie,
//! vieilles taigas de pins et de sugi, vieille foret de shirakaba, jardin pale, savane, taiga enneigee, jungle
//! clairsemee, marais, taiga, foret battue des vents, badlands boises), chacune dans son pays seulement. La tente de
//! depart est tiree parmi les dix de son pays ; son connecteur, a l'ouest, appelle un campement parmi les quarante-cinq
//! communs (quinze au coffre, quinze au tonneau, quinze particuliers) et les quatre de son pays ; leurs connecteurs
//! d'arbre font pousser l'arbre de leur reservoir (chene, bouleau, epicea, pin, acacia, cerisier, chene pale, les
//! peupliers, la jungle et leurs geants, le bambou), et deviennent de la terre, du fuyodo ou du chemin. Les tailles,
//! les connecteurs et la place des coffres, des tonneaux, des feux et des coussins sont ceux des gabarits ; les dessins
//! sont a nous : une tente de toile tendue sur ses perches, ses nattes goza, une lanterne ; le foyer irori eteint au
//! milieu de sa clairiere de terre battue, ses bancs de rondins, et pour les particuliers un cercle de pierres, un
//! carre de carottes, des toiles, une lanterne sur sa perche ou une pile de bois.
use crate::blocks::*;
use crate::pays::Pays;
use crate::util::{hash, Rng};

mod gabarits;

/// Un connecteur : sa case, sa sorte (0 : vers le campement, a l'ouest ; 1 : celui du campement, a l'est ; 2 : un
/// arbre, vers le haut), l'arbre de son reservoir (`TREES`) et ce qu'il devient (0 chemin, 1 terre, 2 fuyodo, 3 air).
#[derive(Clone, Copy, Debug)]
pub struct Jig {
    pub at: [i32; 3],
    pub kind: u8,
    pub tree: u8,
    pub fin: u8,
}

pub const fn j(at: [i32; 3], kind: u8, tree: u8, fin: u8) -> Jig {
    Jig { at, kind, tree, fin }
}

/// Un gabarit : sa taille, ses connecteurs, ses coffres (vrai : un tonneau), ses feux et ses coussins.
#[derive(Clone, Copy, Debug)]
pub struct Tpl {
    pub size: [i32; 3],
    pub jigs: &'static [Jig],
    pub boxes: &'static [([i32; 3], bool)],
    pub fires: &'static [[i32; 3]],
    pub cushions: &'static [[i32; 3]],
}

/// Les dix-huit pays des campements, dans l'ordre de l'ensemble abandoned_camps.
pub const VARIANTS: [Pays; 18] = [
    Pays::BambooJungle,
    Pays::BirchForest,
    Pays::CherryGrove,
    Pays::DappledForest,
    Pays::FlowerForest,
    Pays::Forest,
    Pays::Meadow,
    Pays::OldGrowthPineTaiga,
    Pays::OldGrowthBirchForest,
    Pays::OldGrowthSpruceTaiga,
    Pays::PaleGarden,
    Pays::Savanna,
    Pays::SnowyTaiga,
    Pays::SparseJungle,
    Pays::Swamp,
    Pays::Taiga,
    Pays::WindsweptForest,
    Pays::WoodedBadlands,
];

/// La sorte de campement de ce pays.
pub fn variant(p: Pays) -> Option<usize> {
    VARIANTS.iter().position(|v| *v == p)
}

/// Les numeros des gabarits : les tentes (pays x 10), les campements des pays (pays x 4), les communs.
pub const TENT: u16 = 0;
pub const SITE: u16 = 180;
pub const COMMON: u16 = 252;
pub const TEMPLATES: u16 = 297;

/// Le gabarit de ce numero.
pub fn tpl(id: u16) -> &'static Tpl {
    match id {
        0..180 => &gabarits::TENTS[id as usize / 10][id as usize % 10],
        180..252 => &gabarits::SITES[(id - SITE) as usize / 4][(id - SITE) as usize % 4],
        _ => &gabarits::COMMON[(id - COMMON) as usize],
    }
}

/// Les reservoirs d'arbres (trees/<nom>) : notre arbre, et la chance d'un nid de mitsubachi (`_bees_002` : 0,002).
/// `BAMBOO_SHOOT` : une tige de bambou (bamboo_in_structure).
pub const BAMBOO_SHOOT: crate::trees::Forme = 255;
pub const TREES: [(crate::trees::Forme, f32); 21] = {
    use crate::trees as t;
    [
        (t::MATSU, 0.0),
        (BAMBOO_SHOOT, 0.0),
        (t::SHIRAKABA, 0.0),
        (t::SHIRAKABA, 0.002),
        (t::SAKURA, 0.0),
        (t::SAKURA, 0.05),
        (t::GREAT_HINOKI, 0.0),
        (t::GREAT_HINOKI, 0.002),
        (t::KUSU, 0.0),
        (t::GIANT_KUSU, 0.0),
        (t::GIANT_SLIM_SUGI, 0.0),
        (t::HINOKI, 0.0),
        (t::KAEDE_ORANGE, 0.0),
        (t::YANAGI, 0.0),
        (t::SLIM_SUGI, 0.0),
        (t::KAEDE, 0.0),
        (t::SUGI, 0.0),
        (t::SUGI, 0.0),
        (t::TALL_SHIRAKABA, 0.0002),
        (t::GIANT_SUGI, 0.0),
        (t::KAEDE_GOLD, 0.0),
    ]
};

/// Le bois et la toile de chaque pays (a nous).
fn palette(v: usize) -> (crate::woods::Essence, u8) {
    use crate::dyes::*;
    use crate::woods as w;
    [
        (w::TAKE, LIME),
        (w::SHIRAKABA, WHITE),
        (w::SAKURA, PINK),
        (w::HINOKI, YELLOW),
        (w::HINOKI, MAGENTA),
        (w::HINOKI, WHITE),
        (w::HINOKI, LIGHT_BLUE),
        (w::SUGI, BROWN),
        (w::SHIRAKABA, LIGHT_GRAY),
        (w::SUGI, GRAY),
        (w::YANAGI, LIGHT_GRAY),
        (w::MATSU, ORANGE),
        (w::SUGI, WHITE),
        (w::KUSU, GREEN),
        (w::HIRUGI, BROWN),
        (w::SUGI, RED),
        (w::HINOKI, CYAN),
        (w::MATSU, RED),
    ][v]
}

/// Le coffre du campement (abandoned_camp_common_chest) et ses tonneaux (abandoned_camp_barrel), dans les bits 4 a 7
/// de la meta du taru.
pub const LOOT_CHEST: u8 = 23;
pub const BARREL_LOOT: u8 = 1;

type Cell = Option<(B, u8)>;

fn finish(fin: u8) -> Cell {
    Some((
        match fin {
            0 => crate::tsuika::MICHI,
            1 => DIRT,
            2 => FUYODO,
            _ => AIR,
        },
        0,
    ))
}

fn container(barrel: bool) -> Cell {
    if barrel {
        Some((crate::blocks::TARU, 2 | BARREL_LOOT << 4))
    } else {
        Some((CHEST, LOOT_CHEST))
    }
}

/// Une case d'un gabarit (ses coordonnees), pour le campement de ce pays ; `None` laisse le monde tel quel.
pub fn cell(id: u16, v: usize, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    let t = tpl(id);
    let [sx, sy, sz] = t.size;
    if !(0..sx).contains(&x) || !(0..sy).contains(&y) || !(0..sz).contains(&z) {
        return None;
    }
    if let Some(jg) = t.jigs.iter().find(|jg| jg.at == [x, y, z]) {
        return finish(jg.fin);
    }
    if let Some((_, barrel)) = t.boxes.iter().find(|b| b.0 == [x, y, z]) {
        return container(*barrel);
    }
    // Au-dessus d'un connecteur d'arbre, la place du tronc et de ses premieres branches (sous la tente, l'arbre lui sert
    // de mat et la toile s'ouvre autour de lui).
    if t.jigs.iter().any(|k| k.kind == 2 && (k.at[0] - x).abs() <= 1 && (k.at[2] - z).abs() <= 1 && y > k.at[1] && (y > k.at[1] + 1 || (k.at[0], k.at[2]) == (x, z))) {
        return Some((AIR, 0));
    }
    if id < SITE {
        tent(t, v, x, y, z)
    } else {
        site(id, t, v, x, y, z, seed)
    }
}

/// La tente : une toile a deux pans tendue d'avant en arriere (l'entree a l'ouest, du cote du campement), son faite a
/// quatre cases, fermee au fond, deux perches a l'entree ; deux nattes goza, une lanterne pendue au faite. Le sol de
/// terre battue, de la terre au bord ; de l'air partout ailleurs dans la boite.
fn tent(t: &Tpl, v: usize, x: i32, y: i32, z: i32) -> Cell {
    use crate::woods as w;
    let (wood, color) = palette(v);
    let sx = t.size[0];
    if y == 0 {
        let edge = x == 0 || x == sx - 1 || z == 0 || z == 7;
        return Some((if edge && !(x == 0 && z == 3) { DIRT } else { crate::tsuika::MICHI }, 0));
    }
    let air = Some((AIR, 0));
    if x == 0 || x == sx - 1 {
        return air;
    }
    // Le profil des pans : la hauteur de la toile sur chaque rangee.
    let roof = [1, 2, 3, 4, 4, 3, 2, 1][z as usize];
    let cloth = crate::dyes::wool(color);
    if y == roof {
        return if roof == 4 { Some((cloth, 0)) } else { Some((crate::dyes::wool_stairs(color), if z < 4 { 2 } else { 3 })) };
    }
    if y > roof {
        return air;
    }
    if x == sx - 2 {
        return Some((cloth, 0));
    }
    if x == 1 && (z == 2 || z == 5) {
        return Some((w::id(w::FENCE, wood), 0));
    }
    let (head, foot) = (sx - 3, sx - 4);
    if y == 1 && (z == 2 || z == 5) && (x == head || x == foot) && !t.boxes.iter().any(|b| b.0[0] == x && b.0[2] == z) {
        return Some((GOZA, bed_meta(0, x == head)));
    }
    if (x, y, z) == (sx / 2, 3, 3) {
        return Some((LANTERN, 1));
    }
    air
}

/// Le campement : la clairiere de terre battue autour du foyer, le sentier vers la tente ; dans les campements des pays
/// (plus grands), des bancs de rondins et, une fois sur quatre, une mare bordee de sable ; dans les particuliers, un
/// cercle de pierres, un carre de carottes, des toiles, une lanterne sur sa perche ou une pile de bois.
fn site(id: u16, t: &Tpl, v: usize, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    use crate::woods as w;
    let (wood, _) = palette(v);
    let end = t.jigs.iter().find(|jg| jg.kind == 1).map_or([t.size[0] - 1, 0, 4], |jg| jg.at);
    let g = end[1];
    let fire = t.fires.first().copied().unwrap_or([t.size[0] / 2, g + 1, t.size[2] / 2]);
    let (dx, dz) = (x - fire[0], z - fire[2]);
    let d2 = dx * dx + dz * dz;
    let big = id < COMMON;
    let reach = if big { 12 } else { 6 };
    let clearing = d2 <= reach;
    let trail = (z == end[2] || z == end[2] + 1) && x >= fire[0].min(end[0]) && x <= end[0];
    let seat = |p: [i32; 3]| t.cushions.iter().any(|c| c[0] == p[0] && c[2] == p[2]) || t.boxes.iter().any(|b| b.0[0] == p[0] && b.0[2] == p[2]) || t.jigs.iter().any(|jg| jg.at[0] == p[0] && jg.at[2] == p[2]);
    let special = id >= COMMON + 30;
    let motif = id.saturating_sub(COMMON) % 5;
    if [x, y, z] == fire {
        return Some((IRORI, 0));
    }
    if y < g {
        return if clearing || trail { Some((DIRT, 0)) } else { None };
    }
    if y == g {
        if special && motif == 0 && (3..=4).contains(&d2) {
            return Some((COBBLE, 0));
        }
        if special && motif == 1 && (1..=3).contains(&(x - fire[0] - 2)) && (1..=2).contains(&(z - fire[2])) {
            return Some((FARMLAND, 7));
        }
        // La mare d'un campement de pays sur quatre, a l'oppose du sentier.
        if big && (id - SITE) % 4 == 0 {
            let (px, pz) = (fire[0] - 3, fire[2] - 3);
            if (px..=px + 1).contains(&x) && (pz..=pz + 2).contains(&z) && !seat([x, y, z]) {
                return Some((WATER, 0));
            }
            if (px - 1..=px + 2).contains(&x) && (pz - 1..=pz + 3).contains(&z) && !seat([x, y, z]) {
                return Some((SAND, 0));
            }
        }
        return if clearing || trail { Some((crate::tsuika::MICHI, 0)) } else { None };
    }
    if y == g + 1 {
        if special && motif == 1 && (1..=3).contains(&(x - fire[0] - 2)) && (1..=2).contains(&(z - fire[2])) {
            return Some((CARROT, 7));
        }
        if special && motif == 2 && clearing && d2 >= 2 && hash(x, y, z, seed) % 5 == 0 && !seat([x, y, z]) {
            return Some((COBWEB, 0));
        }
        // La lanterne sur sa perche, au bord de la clairiere.
        if special && motif == 3 && (dx, dz) == (2, -2) && !seat([x, y, z]) {
            return Some((w::id(w::FENCE, wood), 0));
        }
        // La pile de bois : trois rondins couches, deux en bas, un dessus.
        if special && motif == 4 && dz == -2 && (-1..=0).contains(&dx) && !seat([x, y, z]) {
            return Some((w::id(w::LOG, wood), w::AXIS_Z));
        }
        // Les bancs : un rondin couche de trois cases de chaque cote du foyer, la ou personne ne s'assoit.
        let bench = |bx: i32| dx == bx && (-1..=1).contains(&dz) && (-1..=1).all(|k| !seat([x, y, fire[2] + k]));
        if (big || id < COMMON + 15) && (bench(-3) || (big && bench(3) && x < end[0] - 1)) {
            return Some((w::id(w::LOG, wood), w::AXIS_Z));
        }
    }
    if y == g + 2 {
        if special && motif == 3 && (dx, dz) == (2, -2) && !seat([x, y, z]) {
            return Some((LANTERN, 0));
        }
        if special && motif == 4 && dz == -2 && dx == 0 && !seat([x, y, z]) {
            return Some((w::id(w::LOG, wood), w::AXIS_Z));
        }
    }
    if clearing && y <= g + 3 {
        return Some((AIR, 0));
    }
    None
}

/// Une piece posee du campement : son gabarit, son origine, son quart de tour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub id: u16,
    pub origin: [i32; 3],
    pub rot: u8,
}

impl Part {
    pub fn world(&self, p: [i32; 3]) -> [i32; 3] {
        let t = crate::hinagata::transform(p, 0, self.rot);
        [self.origin[0] + t[0], self.origin[1] + t[1], self.origin[2] + t[2]]
    }

    /// Sa boite : coin bas, coin haut compris.
    pub fn bb(&self) -> ([i32; 3], [i32; 3]) {
        let s = tpl(self.id).size;
        let (lo, hi) = crate::hinagata::placed_box(self.origin, s, 0, self.rot);
        (lo, [hi[0] - 1, hi[1] - 1, hi[2] - 1])
    }
}

/// Le campement assemble : la tente, le campement, et les pieds de ses arbres (case, reservoir).
#[derive(Clone, Debug)]
pub struct Camp {
    pub variant: usize,
    pub parts: Vec<Part>,
    pub trees: Vec<([i32; 3], u8)>,
}

/// Assemble le campement du pays `v` parti du coin (x, z) d'un chunk (JigsawPlacement, profondeur 2) : la tente tiree,
/// tournee au hasard, posee au sol du milieu de sa boite ; le campement accroche a son connecteur, tourne pour lui
/// faire face ; les arbres de leurs connecteurs.
pub fn assemble(rng: &mut Rng, v: usize, corner: [i32; 2], ground: &dyn Fn(i32, i32) -> i32) -> Camp {
    let tent = TENT + v as u16 * 10 + rng.range(0, 10) as u16;
    let rot = rng.range(0, 4) as u8;
    let mut first = Part { id: tent, origin: [corner[0], 0, corner[1]], rot };
    let (lo, hi) = first.bb();
    first.origin[1] = ground((lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2);
    let mut parts = vec![first];
    let mut trees = Vec::new();
    // Le reservoir : les communs et ceux du pays ; un gabarit sans connecteur vers la tente (le deuxieme du jardin pale)
    // ne s'accroche jamais.
    let pool: Vec<u16> = (COMMON..TEMPLATES).chain(SITE + v as u16 * 4..SITE + v as u16 * 4 + 4).filter(|id| tpl(*id).jigs.iter().any(|k| k.kind == 1)).collect();
    for jg in tpl(tent).jigs {
        let wc = first.world(jg.at);
        if jg.kind == 2 {
            trees.push(([wc[0], wc[1] + 1, wc[2]], jg.tree));
            continue;
        }
        if jg.kind != 0 {
            continue;
        }
        let wd = crate::hinagata::transform([-1, 0, 0], 0, rot);
        let tc = [wc[0] + wd[0], wc[1], wc[2] + wd[2]];
        let id = pool[rng.range(0, pool.len() as i32) as usize];
        let Some(end) = tpl(id).jigs.iter().find(|k| k.kind == 1) else { continue };
        let r = (0..4u8).find(|r| crate::hinagata::transform([1, 0, 0], 0, *r) == [-wd[0], 0, -wd[2]]).unwrap();
        let ka = crate::hinagata::transform(end.at, 0, r);
        let camp = Part { id, origin: [tc[0] - ka[0], tc[1] - ka[1], tc[2] - ka[2]], rot: r };
        for k in tpl(id).jigs.iter().filter(|k| k.kind == 2) {
            let w = camp.world(k.at);
            trees.push(([w[0], w[1] + 1, w[2]], k.tree));
        }
        parts.push(camp);
    }
    Camp { variant: v, parts, trees }
}

/// Ce que les pieces posent, case par case du monde (les dernieres l'emportent), pour faire pousser les arbres.
fn raster(c: &Camp, seed: u32) -> std::collections::HashMap<[i32; 3], B> {
    let mut out = std::collections::HashMap::new();
    for p in &c.parts {
        let [sx, sy, sz] = tpl(p.id).size;
        for x in 0..sx {
            for y in 0..sy {
                for z in 0..sz {
                    if let Some((b, _)) = cell(p.id, c.variant, x, y, z, seed) {
                        out.insert(p.world([x, y, z]), b);
                    }
                }
            }
        }
    }
    out
}

/// Les arbres du campement : chaque bloc (case du monde, bloc, meta) et s'il est une buche (sinon un feuillage).
pub fn grove(c: &Camp, seed: u32) -> Vec<([i32; 3], B, u8, bool)> {
    let solid = raster(c, seed);
    let mut out = Vec::new();
    for (i, (foot, pool)) in c.trees.iter().enumerate() {
        let (kind, bees) = TREES[*pool as usize];
        let mut rng = Rng::new(hash(foot[0], foot[1], foot[2], seed ^ 0x6e6f6a75) as u64 | (i as u64) << 40);
        let free = |q: [i32; 3]| solid.get(&q).is_none_or(|b| *b == AIR);
        if kind == BAMBOO_SHOOT {
            // Une tige de bambou de 5 a 16 (BambooFeature), si sa case est libre.
            if !free(*foot) {
                continue;
            }
            let n = rng.range(5, 17);
            for k in 0..n {
                let q = [foot[0], foot[1] + k, foot[2]];
                if !free(q) {
                    break;
                }
                let top = n - 1 - k;
                let meta = match top {
                    0 => bamboo_meta(true, BAMBOO_LARGE, true),
                    1 => bamboo_meta(true, BAMBOO_LARGE, false),
                    2 => bamboo_meta(true, BAMBOO_SMALL, false),
                    _ => BAMBOO_THICK,
                };
                out.push((q, BAMBOO, meta, true));
            }
            continue;
        }
        let at = |q: [i32; 3]| match solid.get(&[foot[0] + q[0], foot[1] + q[1], foot[2] + q[2]]) {
            None | Some(&AIR) => crate::trees::Cell::Air,
            Some(_) => crate::trees::Cell::Hard,
        };
        let Some(tree) = crate::trees::build(kind, &mut rng, foot[1], crate::chunk::H as i32, &at) else { continue };
        for p in &tree.leaves {
            let q = [foot[0] + p[0], foot[1] + p[1], foot[2] + p[2]];
            out.push((q, tree.leaf_at(q), crate::woods::LEAF_WILD, false));
        }
        for (p, axis) in &tree.logs {
            out.push(([foot[0] + p[0], foot[1] + p[1], foot[2] + p[2]], tree.log(), *axis, true));
        }
        if bees > 0.0 && rng.chance(bees) {
            let own: std::collections::HashSet<[i32; 3]> = tree.logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()).collect();
            if let Some(n) = crate::trees::nest(&tree, &mut rng, &|q| !own.contains(&q) && at(q) == crate::trees::Cell::Air) {
                out.push(([foot[0] + n[0], foot[1] + n[1], foot[2] + n[2]], BEE_NEST, 2, true));
            }
        }
    }
    out
}

/// Ce que tient un tonneau du campement (abandoned_camp_barrel) : quatre a huit tirages parmi quatorze, puis un parmi
/// trois.
pub fn barrel_loot(rng: &mut Rng) -> Vec<Option<crate::items::Stack>> {
    use crate::items::{self as it, Stack};
    let n = |rng: &mut Rng, id: it::Id, lo: i32, hi: i32| Stack::new(id, rng.range(lo, hi + 1).min(it::max_stack(id) as i32) as u8);
    let mut slots = vec![None; 27];
    let mut put = |rng: &mut Rng, s: Stack| {
        let free: Vec<usize> = (0..27).filter(|k| slots[*k].is_none()).collect();
        if let Some(k) = free.get(rng.range(0, free.len().max(1) as i32) as usize) {
            slots[*k] = Some(s);
        }
    };
    for _ in 0..rng.range(4, 9) {
        let s = match rng.range(0, 14) {
            0 => n(rng, it::ARROW, 1, 3),
            1 => n(rng, it::BONE, 2, 4),
            2 => n(rng, it::BOWL, 1, 2),
            3 => n(rng, it::BREAD, 1, 3),
            4 => n(rng, it::COAL, 2, 4),
            5 => Stack::new(COBWEB as it::Id, 1),
            6 => n(rng, it::TOKKURI, 1, 3),
            7 => n(rng, it::LEATHER, 1, 3),
            8 => n(rng, it::USAGI_HIDE, 1, 4),
            9 => n(rng, it::STRING, 1, 2),
            10 => n(rng, it::WHEAT_ITEM, 1, 4),
            11 => n(rng, crate::dyes::candle(crate::dyes::WHITE) as it::Id, 1, 3),
            12 => n(rng, crate::zabuton::ZABUTON, 1, 2),
            _ => n(rng, GOZA as it::Id, 2, 4),
        };
        put(rng, s);
    }
    let s = match rng.range(0, 3) {
        0 => Stack::new(crate::kinchaku::KINCHAKU, 1),
        1 => Stack::new(it::tool_id(it::AXE, 0), 1),
        _ => Stack::new(it::FISHING_ROD, 1),
    };
    put(rng, s);
    slots
}

/// Ce que tient le coffre du campement (abandoned_camp_common_chest) : quatre a six tirages parmi seize, deux parmi
/// dix, et l'ezu d'un campement d'un des huit autres pays (bambouseraie, cerisaie, foret de shirakaba, foret tachetee,
/// foret fleurie, jardin pale, marais, foret battue des vents ; jamais celui du pays ou l'on est).
pub fn chest_loot(rng: &mut Rng, here: Option<Pays>) -> Vec<Option<crate::items::Stack>> {
    use crate::items::{self as it, Stack};
    let n = |rng: &mut Rng, id: it::Id, lo: i32, hi: i32| Stack::new(id, rng.range(lo, hi + 1).min(it::max_stack(id) as i32) as u8);
    let mut slots = vec![None; 27];
    let mut put = |rng: &mut Rng, s: Stack| {
        let free: Vec<usize> = (0..27).filter(|k| slots[*k].is_none()).collect();
        if let Some(k) = free.get(rng.range(0, free.len().max(1) as i32) as usize) {
            slots[*k] = Some(s);
        }
    };
    for _ in 0..rng.range(4, 7) {
        let s = match rng.range(0, 16) {
            0 => Stack::new(it::ARROW, 4),
            1 => Stack::new(it::EZU_SHIRO, 1),
            2 => n(rng, it::BONE, 2, 4),
            3 => Stack::new(COBWEB as it::Id, 1),
            4 => Stack::new(it::HOIBAN, 1),
            5 => n(rng, it::EZU_SHIRO, 1, 2),
            6 => n(rng, it::SPORE, 2, 4),
            7 => Stack::new(it::FISHING_ROD, 1),
            8 => Stack::new(it::LIGHTER, 1),
            9 => n(rng, it::TOKKURI, 1, 4),
            10 => n(rng, it::TSUNA, 1, 3),
            11 => n(rng, it::LEATHER, 1, 4),
            12 => Stack::new(crate::kinchaku::KINCHAKU, 1),
            13 => n(rng, it::USAGI_HIDE, 1, 4),
            14 => Stack::new(it::SADDLE, 1),
            _ => n(rng, crate::dyes::candle(crate::dyes::WHITE) as it::Id, 1, 3),
        };
        put(rng, s);
    }
    for _ in 0..2 {
        let s = match rng.range(0, 10) {
            0 => Stack::new(it::YUMI, 1),
            1 => Stack::new(it::BUCKET, 1),
            2 => Stack::new(it::tool_id(it::AXE, 5), 1),
            3 => Stack::new(it::armor_id(it::FEET, 6), 1),
            4 => Stack::new(it::armor_id(it::BODY, 6), 1),
            5 => Stack::new(it::armor_id(it::LEGS, 6), 1),
            6 => Stack::new(it::HOKO_COPPER, 1),
            7 => Stack::new(it::tool_id(it::SWORD, 5), 1),
            8 => Stack::new(it::TOMEGANE, 1),
            _ => Stack::new(it::SHEARS, 1),
        };
        put(rng, s);
    }
    let maps: Vec<usize> = MAPPED.iter().copied().filter(|v| Some(VARIANTS[*v]) != here).collect();
    let v = maps[rng.range(0, maps.len() as i32) as usize];
    put(rng, crate::ezu::explorer_camp(v as u8));
    slots
}

/// Les pays des campements que montrent les ezu des coffres.
pub const MAPPED: [usize; 8] = [0, 2, 1, 3, 4, 10, 14, 16];

#[cfg(test)]
mod tests {
    use super::*;

    /// G92 : les 297 gabarits du campement (dix tentes et quatre campements par pays, quarante-cinq communs) : chaque
    /// tente a son connecteur vers le campement a l'ouest, chaque campement le sien a l'est ; l'assemblage accroche le
    /// campement face a la tente, sans chevauchement, et fait pousser un arbre a chaque connecteur d'arbre ; les coffres,
    /// tonneaux et foyers sont a leur place ; les butins sont ceux de Minecraft.
    #[test]
    fn the_abandoned_camp_is_minecraft_s() {
        for id in 0..TEMPLATES {
            let t = tpl(id);
            let want = if id < SITE { 0 } else { 1 };
            let pale_2 = id == SITE + 10 * 4 + 1;
            assert_eq!(t.jigs.iter().filter(|k| k.kind == want).count(), !pale_2 as usize, "{id}");
            assert!(!t.boxes.is_empty(), "{id}");
            assert_eq!(t.fires.len(), (id >= SITE) as usize, "{id}");
            if id < SITE {
                assert_eq!(t.jigs.iter().find(|k| k.kind == 0).unwrap().at[0], 0);
            }
            for (b, barrel) in t.boxes {
                assert_eq!(cell(id, 5, b[0], b[1], b[2], 7), container(*barrel));
            }
            for f in t.fires {
                assert_eq!(cell(id, 5, f[0], f[1], f[2], 7), Some((IRORI, 0)));
            }
        }
        let flat = |_: i32, _: i32| 140;
        let (mut trees, mut sites, mut wooded, mut grown) = (0, std::collections::HashSet::new(), 0u32, 0u32);
        for k in 0..400u64 {
            let v = (k % 18) as usize;
            let c = assemble(&mut Rng::new(k * 7919 + 1), v, [0, 0], &flat);
            assert_eq!(c.parts.len(), 2);
            let (tent, camp) = (c.parts[0], c.parts[1]);
            assert_eq!(tent.id / 10, v as u16);
            assert!(camp.id >= COMMON || (camp.id - SITE) / 4 == v as u16, "{camp:?}");
            sites.insert(camp.id);
            assert_eq!(tent.origin[1], 140);
            let conn = tent.world(tpl(tent.id).jigs.iter().find(|k| k.kind == 0).unwrap().at);
            let end = camp.world(tpl(camp.id).jigs.iter().find(|k| k.kind == 1).unwrap().at);
            assert_eq!((conn[0] - end[0]).abs() + (conn[2] - end[2]).abs(), 1);
            assert_eq!(conn[1], end[1]);
            let ((a0, a1), (b0, b1)) = (tent.bb(), camp.bb());
            assert!(a1[0] < b0[0] || b1[0] < a0[0] || a1[2] < b0[2] || b1[2] < a0[2], "{tent:?} {camp:?}");
            let jigs = tpl(tent.id).jigs.iter().chain(tpl(camp.id).jigs).filter(|k| k.kind == 2).count();
            assert_eq!(c.trees.len(), jigs);
            trees += c.trees.len();
            let g = grove(&c, k as u32);
            if c.trees.iter().any(|t| TREES[t.1 as usize].0 != BAMBOO_SHOOT) {
                wooded += 1;
                grown += g.iter().any(|q| q.3 && q.1 != crate::blocks::BAMBOO) as u32;
            }
        }
        assert!(trees > 200, "{trees}");
        assert!(grown * 2 >= wooded, "{grown} sur {wooded}");
        assert!(sites.len() > 40, "{}", sites.len());
        // Les butins.
        let mut rng = Rng::new(5);
        for _ in 0..300 {
            let here = VARIANTS[rng.range(0, 18) as usize];
            let chest = chest_loot(&mut rng, Some(here));
            let n = chest.iter().flatten().count();
            assert!((7..=9).contains(&n), "{n}");
            let map = chest.iter().flatten().find(|s| s.id == crate::items::EZU_SHIRO && crate::ezu::camp_variant(s.art).is_some()).expect("l'ezu");
            let v = crate::ezu::camp_variant(map.art).unwrap();
            assert!(MAPPED.contains(&v) && VARIANTS[v] != here);
            let barrel = barrel_loot(&mut rng);
            assert!((5..=9).contains(&barrel.iter().flatten().count()));
        }
    }
}
