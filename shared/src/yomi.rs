//! Les blocs de Yomi (E8a : les blocs du Nether de Minecraft 26.3 qui manquaient) :
//! - la mousse asagi (le nylium biscornu), sœur bleu-vert de la mousse pourpre : sous un bloc qui cache la lumière,
//!   l'une et l'autre redeviennent roche de Yomi ; à l'engrais, elles se couvrent de leur végétation, et la roche de
//!   Yomi voisine d'une mousse en prend la couleur ;
//! - la terre des âmes (soul_soil) : on n'y enfonce pas ; elle nourrit l'onibi ;
//! - le chōchin-take (shroomlight), la lanterne des champignons géants : lumière 15 ;
//! - les blocs de reishi, rouge et asagi (les blocs de verrue ; le reishi est la verrue du Nether) : les chapeaux
//!   des champignons géants ;
//! - les champignons kurenai et asagi (fungus) : sur leur mousse, l'engrais (quatre fois sur dix) en fait un
//!   champignon géant, sa tige, son chapeau, ses lanternes et ses lianes ;
//! - les racines kurenai et asagi, les pousses de Yomi (qui ne se prennent qu'à la cisaille) ;
//! - les shidare-zuru (lianes pleureuses) qui descendent des plafonds rouges, les nejire-zuru (lianes torses) qui
//!   montent des sols bleu-vert : un bout qui pousse (âge 0 à 25, une chance sur dix au tick), un corps derrière ;
//!   on y grimpe ;
//! - le minerai de sekiei (le quartz du Nether), dont l'éclat remplace le cristal de braise dans le comparateur,
//!   l'observateur et le cadran.
use crate::blocks::{self as bl, B};
use crate::items::Id;
use crate::util::Rng;

/// La mousse asagi, apres les blocs du dōjō des épreuves.
pub const ASAGI_KOKE: B = crate::shiren::END;
/// La terre des âmes.
pub const TAMA_TSUCHI: B = ASAGI_KOKE + 1;
/// Le chōchin-take.
pub const CHOCHIN: B = ASAGI_KOKE + 2;
/// Les blocs de reishi, rouge et asagi.
pub const KOBU: B = ASAGI_KOKE + 3;
pub const KOBU_ASAGI: B = ASAGI_KOKE + 4;
/// Les champignons kurenai et asagi.
pub const KURENAI_TAKE: B = ASAGI_KOKE + 5;
pub const ASAGI_TAKE: B = ASAGI_KOKE + 6;
/// Les racines kurenai et asagi, les pousses de Yomi.
pub const KURENAI_NE: B = ASAGI_KOKE + 7;
pub const ASAGI_NE: B = ASAGI_KOKE + 8;
pub const ME: B = ASAGI_KOKE + 9;
/// Les shidare-zuru : leur bout (meta : son age), leur corps.
pub const SHIDARE: B = ASAGI_KOKE + 10;
pub const SHIDARE_PLANT: B = ASAGI_KOKE + 11;
/// Les nejire-zuru.
pub const NEJIRE: B = ASAGI_KOKE + 12;
pub const NEJIRE_PLANT: B = ASAGI_KOKE + 13;
/// Le minerai de sekiei.
pub const SEKIEI_ORE: B = ASAGI_KOKE + 14;
/// Fin (exclue).
pub const END: B = ASAGI_KOKE + 15;

/// L'eclat de sekiei (nether_quartz), apres la clé maudite.
pub const SEKIEI: Id = crate::shiren::KAGI_MAGA + 1;

/// L'age d'un bout de liane ou il cesse de pousser, et sa chance de pousser a chaque tick aleatoire.
pub const VINE_MAX_AGE: u8 = 25;
pub const VINE_GROW: f64 = 0.1;

/// Les mousses de Yomi (l'etiquette `nylium`).
pub fn is_nylium(b: B) -> bool {
    b == bl::CRIMSON_MOSS || b == ASAGI_KOKE
}

/// Ce que le pied d'un champignon, de racines ou de pousses accepte (FungusBlock, RootsBlock, NetherSproutsBlock) :
/// les mousses de Yomi, le kinshi, la terre des âmes, et la terre de la surface.
pub fn plant_soil(b: B) -> bool {
    is_nylium(b) || b == TAMA_TSUCHI || b == bl::FARMLAND || bl::is_dirt(b)
}

/// Les plantes de Yomi qui se posent sur un sol (champignons, racines, pousses).
pub fn is_floor_plant(b: B) -> bool {
    matches!(b, KURENAI_TAKE | ASAGI_TAKE | KURENAI_NE | ASAGI_NE | ME)
}

/// Les lianes de Yomi, bout ou corps.
pub fn is_vine(b: B) -> bool {
    matches!(b, SHIDARE | SHIDARE_PLANT | NEJIRE | NEJIRE_PLANT)
}

/// Le bout d'une liane, son corps ; et le sens ou elle pousse (-1 vers le bas, +1 vers le haut).
pub fn vine_head(b: B) -> B {
    if matches!(b, NEJIRE | NEJIRE_PLANT) {
        NEJIRE
    } else {
        SHIDARE
    }
}

pub fn vine_body(b: B) -> B {
    vine_head(b) + 1
}

pub fn vine_dir(b: B) -> i32 {
    if vine_head(b) == NEJIRE {
        1
    } else {
        -1
    }
}

/// Une liane tient-elle a cette place (GrowingPlantBlock.canSurvive) ? Ce qui la porte (au-dessus pour les
/// shidare, au-dessous pour les nejire) doit etre une liane de la meme sorte, ou avoir sa face pleine.
pub fn vine_holds(b: B, support: B, support_m: u8) -> bool {
    let dir = vine_dir(b);
    if vine_head(support) == vine_head(b) && is_vine(support) {
        return true;
    }
    crate::tsuta::full_face(support, support_m, [0, dir, 0])
}

/// Ce qui remplace une liane quand elle n'est plus un bout : le bout qui a une liane devant lui devient corps, le
/// corps sans liane devant redevient bout (GrowingPlantBodyBlock.updateShape).
pub fn vine_shape(b: B, ahead: B) -> B {
    if vine_head(ahead) == vine_head(b) && is_vine(ahead) {
        vine_body(b)
    } else {
        vine_head(b)
    }
}

/// Le champignon de la mousse, et la mousse du champignon.
pub fn fungus_nylium(fungus: B) -> B {
    if fungus == ASAGI_TAKE {
        ASAGI_KOKE
    } else {
        bl::CRIMSON_MOSS
    }
}

/// Les blocs d'un champignon geant : sa tige, son chapeau, sa lanterne.
pub struct Fungus {
    pub stem: B,
    pub hat: B,
    pub warped: bool,
}

pub fn fungus_kind(fungus: B) -> Fungus {
    if fungus == ASAGI_TAKE {
        Fungus { stem: crate::woods::log(crate::woods::ASAGI), hat: KOBU_ASAGI, warped: true }
    } else {
        Fungus { stem: crate::woods::log(crate::woods::KURENAI), hat: KOBU, warped: false }
    }
}

/// Ce qu'un champignon geant peut recouvrir (canBeReplaced) : l'air, les herbes, les plantes de Yomi, le feu.
pub fn replaceable(b: B) -> bool {
    b == bl::AIR || matches!(b, KURENAI_NE | ASAGI_NE | ME | KURENAI_TAKE | ASAGI_TAKE) || crate::props::props(b).is_some_and(|p| p.replaceable)
}

/// Une colonne de shidare-zuru qui descend de `pos` (WeepingVinesFeature.placeWeepingVinesColumn) : jusqu'a
/// `height` blocs dans l'air, un bout d'age `lo` a `hi` au bas.
pub fn vine_column(world: &mut impl FnMut([i32; 3], Option<(B, u8)>) -> B, rng: &mut Rng, mut pos: [i32; 3], height: i32, lo: u8, hi: u8, up: bool) {
    let (head, body, dy) = if up { (NEJIRE, NEJIRE_PLANT, 1) } else { (SHIDARE, SHIDARE_PLANT, -1) };
    for i in 0..=height {
        if world(pos, None) != bl::AIR {
            break;
        }
        let next = [pos[0], pos[1] + dy, pos[2]];
        if i == height || world(next, None) != bl::AIR {
            world(pos, Some((head, rng.range(lo as i32, hi as i32 + 1) as u8)));
            break;
        }
        world(pos, Some((body, 0)));
        pos = next;
    }
}

/// Un champignon geant (HugeFungusFeature) au-dessus de `origin` (la place du champignon). `world(p, None)` lit un
/// bloc, `world(p, Some(b))` le pose. `planted` : ne de l'engrais (il casse ce qu'il remplace et n'a jamais la
/// grande taille). Rend faux si le sol n'est pas la bonne mousse.
pub fn huge_fungus(world: &mut impl FnMut([i32; 3], Option<(B, u8)>) -> B, rng: &mut Rng, origin: [i32; 3], fungus: B, planted: bool, top: i32) -> bool {
    let f = fungus_kind(fungus);
    let ground = world([origin[0], origin[1] - 1, origin[2]], None);
    if ground != fungus_nylium(fungus) {
        return false;
    }
    let mut height = rng.range(4, 14);
    if rng.range(0, 12) == 0 {
        height *= 2;
    }
    if !planted && origin[1] + height + 1 >= top {
        return false;
    }
    let huge = !planted && rng.f() < 0.06;
    world(origin, Some((bl::AIR, 0)));
    // La tige : une colonne, ou un pilier de trois sur trois aux coins clairsemes.
    let r = huge as i32;
    for dx in -r..=r {
        for dz in -r..=r {
            let corner = huge && dx.abs() == r && dz.abs() == r;
            for dy in 0..height {
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                let here = world(p, None);
                if !(replaceable(here) || (planted && here == fungus)) {
                    continue;
                }
                if !corner || rng.f() < 0.1 {
                    world(p, Some((f.stem, 0)));
                }
            }
        }
    }
    // Le chapeau.
    let hat_h = (rng.range(0, 1 + height / 3) + 5).min(height);
    let start = height - hat_h;
    for dy in start..=height {
        let mut radius: i32 = if dy < height - rng.range(0, 3) { 2 } else { 1 };
        if hat_h > 8 && dy < start + 4 {
            radius = 3;
        }
        if huge {
            radius += 1;
        }
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let (edge_x, edge_z) = (dx.abs() == radius, dz.abs() == radius);
                let inner = !edge_x && !edge_z && dy != height;
                let corner = edge_x && edge_z;
                let low = dy < start + 3;
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                if !replaceable(world(p, None)) {
                    continue;
                }
                if low {
                    if !inner {
                        // Le bord du bas pend : il ne tient que sous du chapeau, ou une fois sur sept environ.
                        let below = world([p[0], p[1] - 1, p[2]], None);
                        if below == f.hat {
                            world(p, Some((f.hat, 0)));
                        } else if rng.f() < 0.15 {
                            world(p, Some((f.hat, 0)));
                            if !f.warped && rng.range(0, 11) == 0 {
                                hang(world, rng, p);
                            }
                        }
                    }
                } else {
                    let (decor, hat, vine) = if inner {
                        (0.1, 0.2, if f.warped { 0.0 } else { 0.1 })
                    } else if corner {
                        (0.01, 0.7, if f.warped { 0.0 } else { 0.083 })
                    } else {
                        (5.0e-4, 0.98, if f.warped { 0.0 } else { 0.07 })
                    };
                    if rng.f() < decor {
                        world(p, Some((CHOCHIN, 0)));
                    } else if rng.f() < hat {
                        world(p, Some((f.hat, 0)));
                        if rng.f() < vine {
                            hang(world, rng, p);
                        }
                    }
                }
            }
        }
    }
    true
}

/// Des shidare-zuru qui pendent sous un bloc de chapeau (HugeFungusFeature.tryPlaceWeepingVines).
fn hang(world: &mut impl FnMut([i32; 3], Option<(B, u8)>) -> B, rng: &mut Rng, p: [i32; 3]) {
    let below = [p[0], p[1] - 1, p[2]];
    if world(below, None) == bl::AIR {
        let mut h = rng.range(1, 6);
        if rng.range(0, 7) == 0 {
            h *= 2;
        }
        vine_column(world, rng, below, h, 23, 25, false);
    }
}

/// La vegetation d'une foret de Yomi (NetherForestVegetationFeature) autour de `origin`, posee sur sa mousse :
/// `width` et `height` sont son etalement (3 et 1 a l'engrais, 8 et 4 dans le monde). Rend le nombre de plantes.
pub fn vegetation(world: &mut impl FnMut([i32; 3], Option<(B, u8)>) -> B, rng: &mut Rng, origin: [i32; 3], warped: bool, sprouts: bool, width: i32, height: i32) -> u32 {
    if !is_nylium(world([origin[0], origin[1] - 1, origin[2]], None)) {
        return 0;
    }
    let mut n = 0;
    for _ in 0..width * width {
        let p = [origin[0] + rng.range(0, width) - rng.range(0, width), origin[1] + rng.range(0, height) - rng.range(0, height), origin[2] + rng.range(0, width) - rng.range(0, width)];
        let b = if sprouts { ME } else { pick(rng, warped) };
        if world(p, None) == bl::AIR && plant_soil(world([p[0], p[1] - 1, p[2]], None)) {
            world(p, Some((b, 0)));
            n += 1;
        }
    }
    n
}

/// La plante tiree au sort pour une foret (les fournisseurs ponderes de Minecraft).
fn pick(rng: &mut Rng, warped: bool) -> B {
    let table: &[(B, i32)] = if warped { &[(ASAGI_NE, 85), (KURENAI_NE, 1), (ASAGI_TAKE, 13), (KURENAI_TAKE, 1)] } else { &[(KURENAI_NE, 87), (KURENAI_TAKE, 11), (ASAGI_TAKE, 1)] };
    let total: i32 = table.iter().map(|t| t.1).sum();
    let mut r = rng.range(0, total);
    for (b, w) in table {
        if r < *w {
            return *b;
        }
        r -= w;
    }
    table[0].0
}

/// Les nejire-zuru d'une foret asagi (TwistingVinesFeature) : des colonnes qui montent des sols de mousse ou de
/// blocs de reishi asagi, `width` d'etalement, `height` de difference de niveau, jusqu'a `max_h` de haut.
pub fn twisting(world: &mut impl FnMut([i32; 3], Option<(B, u8)>) -> B, rng: &mut Rng, origin: [i32; 3], width: i32, height: i32, max_h: i32) -> bool {
    let base = world([origin[0], origin[1] - 1, origin[2]], None);
    if !matches!(base, ASAGI_KOKE | KOBU_ASAGI) {
        return false;
    }
    for _ in 0..width * width {
        let mut p = [origin[0] + rng.range(-width, width + 1), origin[1] + rng.range(-height, height + 1), origin[2] + rng.range(-width, width + 1)];
        // Descendre jusqu'au sol, s'il est la.
        let mut found = false;
        for _ in 0..=height * 2 {
            let below = world([p[0], p[1] - 1, p[2]], None);
            if world(p, None) == bl::AIR && matches!(below, ASAGI_KOKE | KOBU_ASAGI) {
                found = true;
                break;
            }
            p[1] -= 1;
        }
        if !found {
            continue;
        }
        let mut h = rng.range(1, max_h + 1);
        if rng.range(0, 6) == 0 {
            h *= 2;
        }
        vine_column(world, rng, p, h, 17, 25, true);
    }
    true
}

/// La mousse que prend la roche de Yomi a l'engrais (NetherrackBlock.performBonemeal) : celle de ses voisines
/// (dans le cube de trois), au hasard si les deux y sont. None si aucune mousse ne la touche.
pub fn netherrack_bonemeal(around: &[B], rng: &mut Rng) -> Option<B> {
    let red = around.iter().any(|b| *b == bl::CRIMSON_MOSS);
    let blue = around.iter().any(|b| *b == ASAGI_KOKE);
    match (red, blue) {
        (true, true) => Some(if rng.range(0, 2) == 0 { bl::CRIMSON_MOSS } else { ASAGI_KOKE }),
        (true, false) => Some(bl::CRIMSON_MOSS),
        (false, true) => Some(ASAGI_KOKE),
        _ => None,
    }
}

/// Les lianes que l'engrais fait pousser d'un coup (NetherVines.getBlocksToGrowWhenBonemealed).
pub fn vine_bonemeal(rng: &mut Rng) -> i32 {
    let mut n = 1;
    while rng.d() < 0.826 {
        n += 1;
    }
    n
}

/// Ce que rend une liane cassee sans cisaille ni Toucher de soie : une chance sur trois, plus avec la Fortune.
pub fn vine_drop_chance(fortune: u8) -> f64 {
    [0.33, 0.55, 0.77, 1.0][fortune.min(3) as usize]
}

/// La chaleur au composteur des blocs de Yomi.
pub fn compost(id: Id) -> Option<f32> {
    match id as B {
        KURENAI_TAKE | ASAGI_TAKE | KURENAI_NE | ASAGI_NE | CHOCHIN => Some(0.65),
        ME | SHIDARE | NEJIRE => Some(0.5),
        KOBU | KOBU_ASAGI => Some(0.85),
        _ => None,
    }
}

/// La tuile d'une face d'un bloc de Yomi.
pub fn tile(b: B, _m: u8, f: usize) -> Option<crate::blocks::Tile> {
    use crate::blocks::t;
    use crate::woods::{tile_of, ASAGI, KURENAI, T_GOLD, T_LEAVES, T_MOSAIC, T_ORANGE, T_SAPLING};
    Some(match b {
        ASAGI_KOKE => match f {
            2 => t::YOMI0,
            3 => t::ABYSS_ROCK,
            _ => t::YOMI0 + 2,
        },
        TAMA_TSUCHI => t::YOMI0 + 3,
        CHOCHIN => t::YOMI0 + 4,
        KOBU => tile_of(KURENAI, T_LEAVES),
        KOBU_ASAGI => tile_of(ASAGI, T_LEAVES),
        KURENAI_TAKE => tile_of(KURENAI, T_SAPLING),
        ASAGI_TAKE => tile_of(ASAGI, T_SAPLING),
        KURENAI_NE => tile_of(KURENAI, T_MOSAIC),
        ASAGI_NE => tile_of(ASAGI, T_MOSAIC),
        ME => t::YOMI0 + 5,
        SHIDARE => tile_of(KURENAI, T_ORANGE),
        SHIDARE_PLANT => tile_of(KURENAI, T_GOLD),
        NEJIRE => tile_of(ASAGI, T_ORANGE),
        NEJIRE_PLANT => tile_of(ASAGI, T_GOLD),
        SEKIEI_ORE => t::YOMI0 + 6,
        _ => return None,
    })
}

/// L'icone de l'eclat de sekiei.
pub const SEKIEI_ICON: crate::blocks::Tile = crate::blocks::t::YOMI0 + 7;

/// Le nom d'un bloc de Yomi.
pub fn name(b: B) -> Option<&'static str> {
    Some(match b {
        ASAGI_KOKE => "Mousse asagi",
        TAMA_TSUCHI => "Terre des âmes",
        CHOCHIN => "Chōchin-take",
        KOBU => "Bloc de reishi",
        KOBU_ASAGI => "Bloc de reishi asagi",
        KURENAI_TAKE => "Champignon kurenai",
        ASAGI_TAKE => "Champignon asagi",
        KURENAI_NE => "Racines kurenai",
        ASAGI_NE => "Racines asagi",
        ME => "Pousses de Yomi",
        SHIDARE | SHIDARE_PLANT => "Shidare-zuru",
        NEJIRE | NEJIRE_PLANT => "Nejire-zuru",
        SEKIEI_ORE => "Minerai de sekiei",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct W(HashMap<[i32; 3], (B, u8)>);
    impl W {
        fn at(&mut self) -> impl FnMut([i32; 3], Option<(B, u8)>) -> B + '_ {
            |p, set| {
                if let Some(v) = set {
                    self.0.insert(p, v);
                    v.0
                } else {
                    self.0.get(&p).map_or(bl::AIR, |v| v.0)
                }
            }
        }
    }

    /// E8a : le champignon geant pousse sur sa mousse, pas ailleurs ; sa tige, son chapeau, ses lanternes.
    #[test]
    fn huge_fungi_grow_on_their_moss() {
        let mut grown = 0;
        for seed in 0..40u64 {
            for fungus in [KURENAI_TAKE, ASAGI_TAKE] {
                let mut w = W(HashMap::new());
                for x in -8..=8 {
                    for z in -8..=8 {
                        w.0.insert([x, 0, z], (fungus_nylium(fungus), 0));
                    }
                }
                w.0.insert([0, 1, 0], (fungus, 0));
                let mut rng = Rng::new(seed);
                assert!(huge_fungus(&mut w.at(), &mut rng, [0, 1, 0], fungus, true, 256));
                let f = fungus_kind(fungus);
                assert_eq!(w.0[&[0, 1, 0]].0, f.stem);
                let hats = w.0.values().filter(|v| v.0 == f.hat).count();
                assert!(hats > 10, "{hats} blocs de chapeau");
                grown += w.0.values().filter(|v| v.0 == CHOCHIN).count();
                if fungus == ASAGI_TAKE {
                    assert!(!w.0.values().any(|v| v.0 == SHIDARE), "pas de shidare sous l'asagi");
                }
            }
        }
        assert!(grown > 0, "des chōchin-take");
        // Sur la mauvaise mousse, rien.
        let mut w = W(HashMap::new());
        w.0.insert([0, 0, 0], (bl::CRIMSON_MOSS, 0));
        assert!(!huge_fungus(&mut w.at(), &mut Rng::new(1), [0, 1, 0], ASAGI_TAKE, true, 256));
    }

    /// Les lianes : sens, forme, appui ; la vegetation de l'engrais ; la roche qui prend la mousse.
    #[test]
    fn vines_vegetation_and_wart() {
        assert_eq!((vine_dir(SHIDARE), vine_dir(NEJIRE_PLANT)), (-1, 1));
        assert_eq!((vine_shape(SHIDARE, SHIDARE), vine_shape(SHIDARE_PLANT, bl::AIR)), (SHIDARE_PLANT, SHIDARE));
        assert!(vine_holds(SHIDARE, KOBU, 0) && vine_holds(SHIDARE, SHIDARE_PLANT, 0) && !vine_holds(SHIDARE, NEJIRE, 0) && !vine_holds(NEJIRE, bl::AIR, 0));
        let mut w = W(HashMap::new());
        for x in -4..=4 {
            for z in -4..=4 {
                w.0.insert([x, 0, z], (ASAGI_KOKE, 0));
            }
        }
        let n = vegetation(&mut w.at(), &mut Rng::new(3), [0, 1, 0], true, false, 3, 1);
        assert!(n > 0 && w.0.values().any(|v| v.0 == ASAGI_NE));
        assert!(twisting(&mut w.at(), &mut Rng::new(5), [0, 1, 0], 3, 1, 2));
        assert!(w.0.values().any(|v| v.0 == NEJIRE));
        let mut rng = Rng::new(9);
        assert_eq!(netherrack_bonemeal(&[bl::ABYSS_ROCK, ASAGI_KOKE], &mut rng), Some(ASAGI_KOKE));
        assert_eq!(netherrack_bonemeal(&[bl::ABYSS_ROCK], &mut rng), None);
        assert!(plant_soil(TAMA_TSUCHI) && plant_soil(bl::CRIMSON_MOSS) && !plant_soil(bl::ABYSS_ROCK));
        assert!((1..10).contains(&vine_bonemeal(&mut Rng::new(2))));
    }
}
