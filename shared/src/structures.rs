//! Structures de la surface : villages, sanctuaires, tombes kofun, temples moussus, torii en ruine.
//!
//! Comme dans Minecraft, le monde est decoupe en regions carrees ; chacune tire au sort, d'apres la
//! graine, si elle porte une structure, laquelle, et ou. Le site est choisi assez loin des bords pour
//! que l'ouvrage tienne tout entier dans sa region : un chunk n'a donc qu'une region a consulter,
//! et la structure sort identique quel que soit l'ordre dans lequel ses chunks sont engendres.
//! Chaque batiment est decrit par une fonction (position relative) -> bloc, ce qui le rend
//! insensible aux frontieres de chunks.
use crate::blocks::*;
use crate::chunk::{idx, Chunk, H};
use crate::gen::{column, Biome};
use crate::util::{hash, Rng};

/// Cote d'une region, en blocs (10 chunks).
pub const REGION: i32 = 160;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Village,
    /// Sanctuaire shinto : torii, allee, pavillon.
    Shrine,
    /// Tombe ancienne sous son tertre, piegee.
    Kofun,
    /// Temple moussu de la bambouseraie, garde par un piege a fleches.
    Temple,
    /// Torii d'obsidienne effondre.
    Ruin,
    /// Cabane de la yamauba, sur pilotis dans le marais (la cabane de la sorciere).
    Hut,
    /// Kamakura, la hutte de neige (l'igloo), et parfois sa cave.
    Kamakura,
    /// Yagura des ronin, la tour de guet des nobushi (l'avant-poste des pillards).
    Yagura,
    /// Campement de ronin abandonne (le campement abandonne des forets).
    Camp,
    /// Yashiki hante d'Aokigahara (le manoir des bois sombres).
    Yashiki,
    /// Chika-jingū, le sanctuaire souterrain du portail de lune (le fort).
    Jingu,
    /// Ryūgū-jō, le palais englouti du roi dragon (le monument des oceans).
    Ryugu,
    /// Cite de Kurayami, la capitale oubliee du gouffre (la cite ancienne).
    Kurayami,
    /// Dōjō des épreuves, sous terre (les chambres d'epreuves).
    Dojo,
    /// Épave de kitamaebune, au fond de la mer ou echouee sur une plage (l'epave).
    Epave,
    /// Coffre des wakō, enterre sur une plage (le tresor enfoui).
    Wako,
    /// Torii engloutis, les sanctuaires que la mer a pris (les ruines sous-marines).
    Minasoko,
    /// Relais de poste enseveli (les ruines des pistes).
    Shukuba,
    /// Galeries de mine abandonnees (et, sous les badlands, les galeries de Shigaraki).
    Kozan,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Village => "Village",
            Kind::Shrine => "Sanctuaire",
            Kind::Kofun => "Tombe kofun",
            Kind::Temple => "Temple moussu",
            Kind::Ruin => "Torii en ruine",
            Kind::Hut => "Cabane de la yamauba",
            Kind::Kamakura => "Kamakura",
            Kind::Yagura => "Yagura des rōnin",
            Kind::Camp => "Campement de rōnin abandonné",
            Kind::Yashiki => "Yashiki hanté",
            Kind::Jingu => "Chika-jingū",
            Kind::Ryugu => "Ryūgū-jō",
            Kind::Kurayami => "Cité de Kurayami",
            Kind::Dojo => "Dōjō des épreuves",
            Kind::Epave => "Épave de kitamaebune",
            Kind::Wako => "Coffre des wakō",
            Kind::Minasoko => "Torii engloutis",
            Kind::Shukuba => "Relais de poste enseveli",
            Kind::Kozan => "Galeries de mine",
        }
    }
}

/// Butins des coffres : la metadonnee du coffre dit lequel tirer.
pub const LOOT_MINE: u8 = 0;
pub const LOOT_HOUSE: u8 = 1;
pub const LOOT_SHRINE: u8 = 2;
pub const LOOT_TOMB: u8 = 3;
pub const LOOT_TEMPLE: u8 = 4;
pub const LOOT_RUIN: u8 = 5;
pub const LOOT_IGLOO: u8 = 6;
pub const LOOT_OUTPOST: u8 = 7;
pub const LOOT_CAMP: u8 = 8;
pub const LOOT_MANSION: u8 = 9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    /// Niveau du sol au centre.
    pub y: i32,
    /// Graine propre a la structure.
    pub seed: u32,
}

/// Structure de la region (rx, rz), s'il y en a une (generation 1 ; la generation 2 suit `haichi`) : le biome du site decide de ce qui peut s'y dresser,
/// et le terrain doit etre assez plat.
pub fn site(seed: crate::gen::Seed, rx: i32, rz: i32) -> Option<Site> {
    if seed.deep() {
        return None;
    }
    let own = hash(rx, 19, rz, seed.wrapping_add(96));
    let mut rng = Rng::new(own as u64);
    let (x, z) = (rx * REGION + rng.range(40, 121), rz * REGION + rng.range(40, 121));
    let (y, biome) = column(seed, x, z);
    if y <= seed.sea() + 2 || y > 170 {
        return None;
    }
    let roll = rng.f();
    let pick = |table: &[(f32, Kind)]| table.iter().find(|(limit, _)| roll < *limit).map(|(_, k)| *k);
    let kind = match biome {
        Biome::Plains => pick(&[(0.34, Kind::Village), (0.44, Kind::Shrine), (0.54, Kind::Kofun), (0.64, Kind::Ruin)]),
        Biome::Forest | Biome::Maple => pick(&[(0.26, Kind::Village), (0.42, Kind::Shrine), (0.54, Kind::Ruin)]),
        Biome::Cedar | Biome::Snow => pick(&[(0.28, Kind::Shrine), (0.42, Kind::Ruin)]),
        Biome::Desert => pick(&[(0.32, Kind::Kofun), (0.46, Kind::Ruin)]),
        Biome::Bamboo => pick(&[(0.38, Kind::Temple), (0.5, Kind::Ruin)]),
        _ => pick(&[(0.2, Kind::Ruin)]),
    }?;
    // Un village veut un terrain presque plat sur toute son etendue ; le reste se contente de moins.
    let (reach, slope) = if kind == Kind::Village { (20, 5) } else { (7, 4) };
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
        let (h, _) = column(seed, x + dx * reach, z + dz * reach);
        if (h - y).abs() > slope || h <= seed.sea() + 1 {
            return None;
        }
    }
    Some(Site { kind, x, z, y, seed: own })
}

/// Parcelle d'un village.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lot {
    /// Maison ; le numero choisit le metier de son habitant et le meuble qui va avec.
    House(u8),
    /// Champ ; le numero choisit la culture.
    Farm(u8),
}

/// Parcelles d'un village : (parcelle, x, z, niveau du sol). Huit emplacements autour du puits ;
/// les trois premiers portent toujours une maison.
pub fn lots(seed: crate::gen::Seed, s: &Site) -> Vec<(Lot, i32, i32, i32)> {
    let mut rng = Rng::new(s.seed.wrapping_add(1) as u64);
    let mut out = Vec::new();
    let mut k = 0;
    for gz in -1..=1 {
        for gx in -1..=1 {
            if gx == 0 && gz == 0 {
                continue;
            }
            let roll = rng.f();
            let variant = rng.range(0, 60) as u8;
            let (x, z) = (s.x + gx * 14, s.z + gz * 14);
            let (y, _) = column(seed, x, z);
            let lot = if k < 3 || roll < 0.5 {
                Lot::House(variant)
            } else if roll < 0.8 {
                Lot::Farm(variant % 4)
            } else {
                k += 1;
                continue;
            };
            k += 1;
            if y > seed.sea() + 1 {
                out.push((lot, x, z, y));
            }
        }
    }
    out
}

type Cell = Option<(B, u8)>;

fn some(b: B) -> Cell {
    Some((b, 0))
}

/// Maison minka de 7 x 7 : poteaux de bois, cloisons de planches, fenetres de papier, toit de tuiles.
/// Dedans : un futon, un coffre, une lanterne, et le meuble du metier. `corner` : le bois des poteaux.
fn house(dx: i32, dy: i32, dz: i32, variant: u8, corner: B, loot: u8) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    match dy {
        0 if m <= 3 => some(PLANKS),
        1..=3 if m == 3 => {
            if ax == 3 && az == 3 {
                some(corner)
            } else if dx == 0 && dz == -3 && dy <= 2 {
                // La fusuma du mur nord, tournee vers le sud (vers qui entre), sa moitie haute au-dessus.
                Some((DOOR, 2 << DOOR_FACING | if dy == 2 { DOOR_UPPER } else { 0 }))
            } else if dy == 2 && ((ax == 3 && dz == 0) || (dz == 3 && dx == 0)) {
                some(GLASS)
            } else {
                some(PLANKS)
            }
        }
        1..=3 if m < 3 => match (dx, dy, dz) {
            // Le futon, le long du mur : le pied, puis le chevet au fond (vers +z).
            (2, 1, 1) => Some((BED, bed_meta(2, false))),
            (2, 1, 2) => Some((BED, bed_meta(2, true))),
            (-2, 1, 2) => Some((CHEST, loot)),
            (-2, 1, -2) => some(TORCH),
            // Le poste de travail de l'habitant (voir `trade::job_site`).
            (2, 1, -2) => some([COMPOSTER, SMOKER, TATARA, KENDAI, TARU, YUMISHI, LOOM, ISHIKIRI, KAJIBA, TOISHI, KAMA, YAKUEN, crate::ezu::EZUDAI][variant as usize % 13]),
            _ => some(AIR),
        },
        // L'avant-toit deborde d'un bloc : on degage dessous.
        1..=3 if m == 4 => some(AIR),
        4 if m <= 4 => some(BRICK),
        5 if m <= 2 => some(BRICK),
        6 if m == 0 => some(BRICK),
        _ => None,
    }
}

/// Puits couvert, au centre du village.
fn well(dx: i32, dy: i32, dz: i32) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    match dy {
        // Le bonsho du village, sous l'avancee du toit, a l'est du puits.
        1 if dx == 2 && dz == 0 => Some((BONSHO, 2)),
        -3..=0 if dx == 2 && dz == 0 => some(COBBLE),
        -2..=0 if m == 0 => some(WATER),
        -3..=0 if m <= 1 => some(COBBLE),
        1 | 2 if ax == 1 && az == 1 => some(LOG),
        1 | 2 if m <= 1 => some(AIR),
        3 if m <= 2 => some(BRICK),
        _ => None,
    }
}

/// Champ de 7 x 7 borde de troncs, une rigole au milieu.
fn farm(dx: i32, dy: i32, dz: i32, crop: u8, r: u32) -> Cell {
    let m = dx.abs().max(dz.abs());
    match dy {
        0 if m == 3 => some(LOG),
        0 if dx == 0 && m < 3 => some(WATER),
        0 if m < 3 => some(FARMLAND),
        1 if m < 3 && dx != 0 => match [WHEAT, CARROT, SOY, KABU][crop as usize % 4] {
            // Le kabu a quatre ages ; les autres, quatre des huit stades.
            KABU => Some((KABU, crop_meta((r % 4) as u8))),
            b => Some((b, (r % 4) as u8)),
        },
        1..=3 if m <= 3 => some(AIR),
        _ => None,
    }
}

/// Torii de bois laque vermillon, dans l'axe X.
fn torii(dx: i32, dy: i32) -> Cell {
    let ax = dx.abs();
    match dy {
        1..=4 if ax == 2 => some(VERMILION),
        4 if ax < 2 => some(VERMILION),
        5 if ax <= 3 => some(VERMILION),
        1..=3 if ax < 2 => some(AIR),
        _ => None,
    }
}

/// Sanctuaire : torii, allee de pierre, deux gardiens de pierre, pavillon sureleve.
fn shrine(dx: i32, dy: i32, dz: i32) -> Cell {
    if dz == -10 {
        return torii(dx, dy);
    }
    if (-9..=-4).contains(&dz) {
        return match (dx.abs(), dy) {
            (0, 0) => some(COBBLE),
            (2, 1) if dz == -5 => some(COBBLE),
            (2, 2) if dz == -5 => some(MOSS),
            (0..=2, 1..=3) => some(AIR),
            _ => None,
        };
    }
    if dy == 0 && dx.abs().max(dz.abs()) <= 4 {
        return some(COBBLE);
    }
    house(dx, dy, dz, 3, VERMILION, LOOT_SHRINE).map(|(b, m)| match (b, dx, dz) {
        // Ni futon ni lanterne de papier : une lampe et le coffre des offrandes.
        (BED, ..) | (TORCH, ..) => (AIR, 0),
        (PLANKS, _, _) if dy == 0 => (COBBLE, 0),
        _ => (b, m),
    })
}

/// Tertre funeraire : dome de terre, chambre de pierre, quatre coffres, et sous la dalle
/// centrale une charge de feux d'artifice qui n'attend qu'un pas. Au desert (la pyramide du desert de Minecraft),
/// le sable du tertre cache, autour de la chambre, du sable a fouiller (D16i).
fn kofun(dx: i32, dy: i32, dz: i32, sandy: bool, seed: u32, nine: bool) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    let inside = |y: i32| dx * dx + dz * dz + (y * 8 / 5).pow(2) <= 49;
    if !(-2..=5).contains(&dy) || !inside(dy.max(0)) {
        return None;
    }
    // Couloir d'entree, au sud.
    if dx == 0 && (-7..=-3).contains(&dz) && (1..=2).contains(&dy) {
        return some(AIR);
    }
    if m <= 3 && dy <= 4 {
        return match dy {
            -2 => some(COBBLE),
            // Cinq charges en croix (generation 1), ou neuf en carre comme la pyramide de Minecraft.
            -1 if m == 0 || (ax + az == 1) || (nine && m == 1) => some(EXPLOSIVE),
            -1 => some(COBBLE),
            0 => some(COBBLE),
            1..=3 if m <= 2 => match (ax, dy, az) {
                (0, 1, 0) => some(PLATE),
                (2, 1, 2) => Some((CHEST, LOOT_TOMB)),
                _ => some(AIR),
            },
            _ => some(COBBLE),
        };
    }
    if dy < 0 {
        return None;
    }
    let skin = !inside(dy + 1);
    if sandy && !skin && (1..=3).contains(&dy) && hash(dx, dy, dz, seed ^ 0x6B0F) % 5 == 0 {
        return Some((crate::hakkutsu::HORI_SUNA, crate::hakkutsu::meta(crate::hakkutsu::KOFUN)));
    }
    some(match (sandy, skin) {
        (true, _) => SAND,
        (false, true) => GRASS,
        (false, false) => DIRT,
    })
}

/// Temple moussu : une longue salle de pierre. A mi-chemin, une corde tendue entre deux piquets
/// declenche deux distributeurs charges de fleches ; le coffre est au fond.
fn temple(dx: i32, dy: i32, dz: i32, r: u32, deep: bool) -> Cell {
    if deep {
        if let Some(c) = temple_cache(dx, dy, dz, r) {
            return c;
        }
    }
    let (ax, az) = (dx.abs(), dz.abs());
    if ax > 3 || az > 8 || !(0..=5).contains(&dy) {
        return None;
    }
    let stone = if r % 3 == 0 { MOSS } else { COBBLE };
    let wall = ax == 3 || az == 8;
    if dy == 0 || dy == 5 {
        return some(stone);
    }
    if wall {
        return match (dx, dy, dz) {
            (0, 1 | 2, -8) => some(AIR),
            // Distributeurs dans les murs, au-dessus des blocs que chargent les piquets.
            (-3, 2, -2) => Some((DISPENSER, 0)),
            (3, 2, -2) => Some((DISPENSER, 1)),
            // Le bloc qui porte un piquet doit conduire : pierre nue, pas de mousse.
            (_, 1, -2) => some(COBBLE),
            _ => some(stone),
        };
    }
    match (dx, dy, dz) {
        (-2, 1, -2) => Some((HOOK, 2 << 1)),
        (2, 1, -2) => Some((HOOK, 1 << 1)),
        (-1..=1, 1, -2) => some(TRIPWIRE),
        (0, 1, 7) => Some((CHEST, LOOT_TEMPLE)),
        (-2 | 2, 1, 7) => some(TORCH),
        _ => some(AIR),
    }
}

/// La cabane de la yamauba (swamp_hut) : une piece de planches de sugi sur quatre pilotis, un porche, un toit de
/// chaume ; dedans, un etabli et un chaudron.
fn hut(dx: i32, dy: i32, dz: i32) -> Cell {
    use crate::woods::{self as w, id};
    let (ax, az) = (dx.abs(), dz);
    let (log, planks, fence) = (id(w::LOG, w::SUGI), id(w::PLANKS, w::SUGI), id(w::FENCE, w::SUGI));
    if !(-3..=3).contains(&dx) || !(-4..=4).contains(&dz) {
        return None;
    }
    match dy {
        // Les pilotis, jusqu'au fond du marais.
        -6..=-1 if ax == 2 && (az == -2 || az == 3) => some(log),
        -6..=-1 => None,
        0 if ax <= 2 && (-3..=3).contains(&az) => some(planks),
        1..=3 if ax == 2 && (az == -2 || az == 3) => some(log),
        // Les fenetres a barreaux de bois, la porte ouverte.
        2 if ax == 2 && az == 1 => some(fence),
        1 | 2 if dx == 0 && az == -2 => some(AIR),
        1..=3 if (ax == 2 && (-2..=3).contains(&az)) || ((az == -2 || az == 3) && ax <= 2) => some(planks),
        // La rambarde du porche.
        1 if az == -3 && ax == 2 => some(fence),
        1..=3 if ax <= 2 && (-3..=3).contains(&az) => match (dx, dy, az) {
            (-1, 1, 2) => some(CRAFT),
            (1, 1, 2) => some(KAMA),
            _ => some(AIR),
        },
        4 if ax <= 3 => some(WARA),
        5 if ax <= 1 => some(WARA),
        _ => None,
    }
}

/// La kamakura (igloo) : un dome de neige tassee, son tunnel au sud, deux fenetres de glace ; dedans, un futon, un
/// etabli, un four et une lanterne. Une sur deux a sa cave : une trappe, un puits a echelle de 12 a 33 cases, une
/// salle de pierre moussue (alambic, chaudron, coffre) et deux geoles a barreaux (un villageois, un tsukimono).
/// `depth` : la profondeur du puits, 0 sans cave.
fn kamakura(dx: i32, dy: i32, dz: i32, depth: i32, r: u32, g4: bool) -> Cell {
    let ax = dx.abs();
    if dy >= 0 {
        let flat = (dx * dx + dz * dz) as f32;
        let d = (flat + ((dy - 1).max(0) as f32 * 1.3).powi(2)).sqrt();
        // Le tunnel d'entree.
        if dx == 0 && (-4..=-2).contains(&dz) && (1..=2).contains(&dy) {
            return some(AIR);
        }
        if dz == -4 && ((ax == 1 && (1..=2).contains(&dy)) || (dx == 0 && dy == 3) || (ax <= 1 && dy == 0)) {
            return some(SNOW_BLOCK);
        }
        return match dy {
            0 if flat <= 13.0 => Some(if depth > 0 && (dx, dz) == (0, 1) { (TRAPDOOR, 0) } else { (SNOW_BLOCK, 0) }),
            0 => None,
            _ if d <= 2.5 => match (dx, dy, dz) {
                (1, 1, 1) => Some((BED, bed_meta(2, false))),
                (1, 1, 2) => Some((BED, bed_meta(2, true))),
                (-1, 1, 2) => some(CRAFT),
                (-2, 1, 0) => some(FURNACE),
                (2, 1, -1) => some(TORCH),
                _ => some(AIR),
            },
            2 if ax == 3 && dz == 0 => some(ICE),
            _ if d <= 3.7 => some(SNOW_BLOCK),
            _ => None,
        };
    }
    if depth == 0 {
        return None;
    }
    // G77 : en generation 4, la cave est d'ishigaki (les briques de pierre du sous-sol de l'igloo), moussues, fendues
    // ou sculptees par endroits, et une pierre sur dix-sept y loge un ishi-mushi (9 sur 157 dans Minecraft).
    let stone = if g4 {
        use crate::ishi::{block, ISHIGAKI, ISHIGAKI_FENDU, ISHIGAKI_MOUSSU, ISHIGAKI_SCULPTE};
        let k = hash(dx, dy, dz, r ^ 0x1C3) % 157;
        let host = block(match k {
            0..=16 => ISHIGAKI_MOUSSU,
            17..=24 => ISHIGAKI_FENDU,
            25..=31 => ISHIGAKI_SCULPTE,
            _ => ISHIGAKI,
        });
        if hash(dx, dy, dz, r ^ 0x1C4) % 157 < 9 {
            crate::mushi::infested(host).unwrap_or(host)
        } else {
            host
        }
    } else if r % 3 == 0 {
        MOSS
    } else {
        COBBLE
    };
    // Le puits : l'echelle accrochee au mur nord.
    if dy >= -depth {
        return match (dx, dz) {
            (0, 1) => Some((ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1)),
            (0, 0) | (0, 2) | (1, 1) | (-1, 1) => some(stone),
            _ => None,
        };
    }
    // La salle : plancher, plafond et murs de pierre, trois cases de haut.
    let f = -depth - 4;
    if dy < f || !(-4..=4).contains(&dx) || !(-3..=7).contains(&dz) {
        return None;
    }
    if dy == f || dy == -depth || ax == 4 || dz == -3 || dz == 7 {
        return some(if dy == -depth && (dx, dz) == (0, 1) { AIR } else { stone });
    }
    let h = dy - f;
    match (dx, h, dz) {
        (-2, 1, 0) => Some((YAKUEN, IGLOO_BREW)),
        (-2, 1, 1) => some(KAMA),
        (2, 1, 0) => Some((CHEST, LOOT_IGLOO)),
        (-3 | 3, 1, 2) => some(TORCH),
        // G77 : le panneau flechee entre les deux geoles, sur le mur du milieu, tourne vers la salle (`IGLOO_SIGN`).
        (0, 2, 3) if g4 => Some((crate::woods::id(crate::woods::WALL_SIGN, crate::woods::SUGI), 3)),
        // Les geoles : un mur au milieu, des barreaux devant.
        (-1..=1, _, 4..=6) => some(stone),
        (_, 1 | 2, 4) => some(IRON_BARS),
        (_, 3, 4) => some(stone),
        _ => some(AIR),
    }
}

/// G36 : la meta de l'alambic de la kamakura : le serveur y met une fiole eclatante de faiblesse, dans la case du
/// milieu (le gabarit igloo/bottom de Minecraft).
pub const IGLOO_BREW: u8 = 1;

/// G77 : le texte du panneau de la cave de l'igloo : une fleche vers chaque geole.
pub fn igloo_sign() -> String {
    let mut s = crate::kanban::Sign::default();
    s.sides[0].lines[1] = "<----".to_string();
    s.sides[0].lines[2] = "---->".to_string();
    s.encode()
}

/// La profondeur du puits d'une kamakura (de 12 a 33 cases, 0 sans cave, une fois sur deux), assez haut au-dessus de la
/// roche-mere.
pub fn kamakura_depth(p: &Placed) -> i32 {
    if (p.seed >> 8) % 2 == 1 {
        return 0;
    }
    (3 * (4 + (p.seed % 8) as i32)).min(p.origin[1] - 16).max(0)
}

/// Les habitants qu'une structure de la generation 2 pose dans le chunk (cx, cz) quand il nait : la yamauba et son
/// neko tout noir dans la cabane, le villageois et le tsukimono dans les geoles de la kamakura.
pub fn residents(seed: crate::gen::Seed, cx: i32, cz: i32) -> Vec<([f64; 3], crate::mobs::Espece)> {
    let mut out = Vec::new();
    if !seed.deep() {
        return out;
    }
    for l in near_chunk(seed, cx, cz) {
        out.extend(layout_residents(seed, &l, cx, cz));
    }
    out
}

/// G73 : les habitants que la structure `l` pose dans le chunk (cx, cz) (aussi pour `/batir structure`).
pub fn layout_residents(seed: crate::gen::Seed, l: &Layout, cx: i32, cz: i32) -> Vec<([f64; 3], crate::mobs::Espece)> {
    let mut out = Vec::new();
    {
        for p in &l.pieces {
            let mut put = |d: [i32; 3], kind: crate::mobs::Espece| {
                let w = p.world(d);
                if w[0].div_euclid(16) == cx && w[2].div_euclid(16) == cz {
                    out.push(([w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], kind));
                }
            };
            match p.t {
                // G76 : les betes des enclos, de l'ecurie, du boucher et du berger, et les chats des maisons.
                P_HOUSE if seed.gen() >= 4 => {
                    for (at, kind) in lodge_animals(l.style, p.seed) {
                        put(at, kind);
                    }
                }
                // G92 : les zabuton des campements, la ou les gabarits ont leurs coussins.
                P_NOJUKU => {
                    for q in crate::nojuku::tpl((p.seed & 0xffff) as u16).cushions {
                        put(*q, crate::mobs::ZABUTON);
                    }
                }
                P_HUT => {
                    put([0, 1, 0], crate::mobs::YAMAUBA);
                    put([0, 1, 1], crate::mobs::NEKO);
                }
                // G91 : en generation 4, ceux que les salles du manoir ont poses (les « Mage », « Warrior » et
                // « Group of Allays » de ses gabarits).
                P_YASHIKI if seed.gen() >= 4 => {
                    let m = crate::yakata::mansion(p.seed, p.origin, p.rot);
                    for (w, kind) in &m.dwellers {
                        put(p.local(*w), *kind);
                    }
                }
                // Les gens du yashiki : les sanzoku du dojo (et d'ailleurs, parfois), l'onmyoji de l'oratoire (et parfois
                // de la bibliotheque), les kesaran des geoles.
                P_YASHIKI => {
                    let plan = yashiki_plan(p.seed);
                    for f in 0..plan.floors {
                        for j in 0..plan.d {
                            for i in 0..plan.w {
                                let Some(room) = plan.room(f, i, j) else { continue };
                                let (x, y, z) = (i * 8, f * 6 + 1, j * 8);
                                let roll = hash(i, f, j, p.seed) % 100;
                                match room {
                                    Room::Dojo => {
                                        put([x + 3, y, z + 3], crate::mobs::SANZOKU);
                                        put([x + 5, y, z + 3], crate::mobs::SANZOKU);
                                    }
                                    Room::Shrine => put([x + 4, y, z + 4], crate::mobs::ONMYOJI),
                                    Room::Library if roll < 15 => put([x + 4, y, z + 3], crate::mobs::ONMYOJI),
                                    Room::Jail => {
                                        put([x + 2, y, z + 6], crate::mobs::KESARAN);
                                        put([x + 5, y, z + 6], crate::mobs::KESARAN);
                                    }
                                    Room::Hall | Room::Bedroom | Room::Storage if roll < 25 => put([x + 4, y, z + 4], crate::mobs::SANZOKU),
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                // Les trois o-shachihoko du Ryūgū-jō : un dans chaque aile, un dans le pavillon du sommet.
                // G87 : en generation 4, ou le dessin les a mises (spawnElder).
                P_RYUGU if seed.gen() >= 4 => {
                    let m = crate::ryugujo::monument(seed, l.site.x.div_euclid(16), l.site.z.div_euclid(16), p.origin[1]);
                    for e in &m.elders {
                        put([e[0] - p.origin[0], e[1] - p.origin[1], e[2] - p.origin[2]], crate::mobs::O_SHACHIHOKO);
                    }
                }
                P_RYUGU => {
                    for (a, y, b) in RYUGU_ELDERS {
                        put([a - 29, y, b - 29], crate::mobs::O_SHACHIHOKO);
                    }
                }
                // Les funayurei des torii engloutis : deux dans le grand sanctuaire, un dans une petite ruine sur deux.
                P_UMI_BIG => {
                    put([7, 2, 8], crate::mobs::FUNAYUREI);
                    put([8, 2, 5], crate::mobs::FUNAYUREI);
                }
                // Les daihachi a malle des galeries de mine.
                P_KOZAN => {
                    let mine = crate::kozan::plan_cached(seed.n, p.origin[0] >> 4, p.origin[2] >> 4, crate::sekai::structure_sea(seed), p.depth != 0);
                    for c in &mine.carts {
                        put([c[0] - p.origin[0], c[1], c[2] - p.origin[2]], crate::mobs::CHEST_CART);
                    }
                }
                P_UMI if p.seed % 2 == 0 => put([2, 1, 3], crate::mobs::FUNAYUREI),
                // Le Nio en cage et les kesaran en cage de l'avant-poste (feature_cage, feature_cage_with_allays).
                P_ORI => put([0, 1, 0], crate::mobs::NIO),
                P_KAGO => {
                    put([0, 1, 0], crate::mobs::KESARAN);
                    put([1, 1, 1], crate::mobs::KESARAN);
                }
                P_KAMAKURA => {
                    let depth = kamakura_depth(p);
                    if depth > 0 {
                        put([-3, -depth - 3, 5], crate::mobs::VILLAGER);
                        put([3, -depth - 3, 5], crate::mobs::TSUKIMONO);
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// La case (x, y, z) est-elle dans la boite d'une yagura des ronin (toutes ses pieces, de leur plus bas a leur plus
/// haut) ? Comme dans Minecraft, seul le nobushi y nait, a toute lumiere du ciel (spawn_overrides, bounding_box full).
pub fn in_outpost(seed: crate::gen::Seed, x: i32, y: i32, z: i32) -> bool {
    seed.deep()
        && near_area(seed, x, z, x, z).iter().any(|l| {
            let (lo, hi) = l.bounds();
            let (y0, y1) = (l.pieces.iter().map(|p| p.lo[1]).min().unwrap(), l.pieces.iter().map(|p| p.hi[1]).max().unwrap());
            l.set == haichi::OUTPOSTS && (lo[0]..=hi[0]).contains(&x) && (lo[1]..=hi[1]).contains(&z) && (y0..=y1).contains(&y)
        })
}

/// La case (x, y, z) est-elle dans une cabane de la yamauba ? Comme dans Minecraft, seule la yamauba y nait
/// (spawn_overrides).
pub fn in_hut(seed: crate::gen::Seed, x: i32, y: i32, z: i32) -> bool {
    seed.deep() && near_area(seed, x, z, x, z).iter().any(|l| l.pieces.iter().any(|p| p.t == P_HUT && p.covers(x, z) && (p.lo[1]..=p.hi[1]).contains(&y)))
}

/// Les pays des yagura (ceux des avant-postes de Minecraft) : plaines, prairies, desert, savane, taiga, neige, cimes et
/// cerisiers.
fn outpost_land(p: crate::pays::Pays) -> bool {
    use crate::pays::Pays::*;
    matches!(p, Plains | SunflowerPlains | Meadow | Desert | Savanna | SnowyPlains | Taiga | FrozenPeaks | JaggedPeaks | SnowySlopes | Grove | CherryGrove)
}

/// Les abords de la tour (feature_plates) : cages du Nio (deux sortes dans Minecraft), cage des kesaran, jinmaku,
/// makiwara, tas de bois.
const YAGURA_FEATURES: [(u16, i32); 5] = [(P_ORI, 2), (P_KAGO, 1), (P_JINMAKU, 2), (P_MAKIWARA, 1), (P_TAKIGI, 1)];

/// La tour au centre, puis deux a quatre abords a 9 a 19 blocs, chacun a la hauteur de son sol, sans chevauchement.
fn yagura_pieces(rng: &mut Rng, at: [i32; 3], sea: i32, ground: &dyn Fn(i32, i32) -> i32) -> Vec<Placed> {
    let rot = rng.range(0, 4) as u8;
    let mut pieces = vec![haichi::place(&VILLAGE_PLAN, P_YAGURA, at, rot, 0, rng.next())];
    let want = rng.range(2, 5) as usize + 1;
    let total: i32 = YAGURA_FEATURES.iter().map(|f| f.1).sum();
    for _ in 0..24 {
        if pieces.len() >= want {
            break;
        }
        let mut k = rng.range(0, total);
        let t = YAGURA_FEATURES.iter().find(|f| {
            k -= f.1;
            k < 0
        });
        let t = t.map_or(P_TAKIGI, |f| f.0);
        let a = rng.f() * std::f32::consts::TAU;
        let d = 9.0 + rng.f() * 10.0;
        let (fx, fz) = (at[0] + (a.cos() * d).round() as i32, at[2] + (a.sin() * d).round() as i32);
        let fy = ground(fx, fz);
        if fy <= sea + 1 || (fy - at[1]).abs() > 8 {
            continue;
        }
        let p = haichi::place(&VILLAGE_PLAN, t, [fx, fy, fz], rng.range(0, 4) as u8, 1, rng.next());
        let apart = |q: &Placed| p.hi[0] + 2 < q.lo[0] || q.hi[0] + 2 < p.lo[0] || p.hi[2] + 2 < q.lo[2] || q.hi[2] + 2 < p.lo[2];
        if pieces.iter().all(apart) {
            pieces.push(p);
        }
    }
    pieces
}

/// La yagura, tour de guet des nobushi (la tour de l'avant-poste) : un socle de pierre ou s'ouvre la porte, deux etages
/// de planches de shirakaba aux fenetres a barreaux, poteaux de keyaki ; en haut, la plate-forme de guet en
/// encorbellement, sa rambarde, le coffre du butin, et un toit de tuiles sur quatre poteaux. Une echelle de corde
/// monte le long du mur du fond.
fn yagura(dx: i32, dy: i32, dz: i32) -> Cell {
    use crate::woods::{self as w, id};
    let (log, planks, fence) = (id(w::LOG, w::KEYAKI), id(w::PLANKS, w::SHIRAKABA), id(w::FENCE, w::KEYAKI));
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    let ladder = Some((ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1));
    match dy {
        0 if m <= 3 => some(COBBLE),
        // L'echelle, de la porte a la plate-forme, a travers les planchers.
        1..=15 if (dx, dz) == (0, 2) => ladder,
        5 | 10 if m <= 2 => some(planks),
        1..=18 if ax == 3 && az == 3 => some(log),
        15 if m <= 4 => some(planks),
        // La porte, au sud.
        1 | 2 if dx == 0 && dz == -3 => some(AIR),
        1..=4 if m == 3 => some(COBBLE),
        // Les fenetres a barreaux, au milieu de chaque mur.
        7 | 8 | 12 | 13 if m == 3 && (dx == 0 || dz == 0) => some(fence),
        5..=14 if m == 3 => some(planks),
        16 if m == 4 => some(fence),
        16 if (dx, dz) == (-2, -2) => Some((CHEST, LOOT_OUTPOST)),
        19 if m <= 4 => some(BRICK),
        20 if m <= 2 => some(BRICK),
        21 if m == 0 => some(BRICK),
        1..=18 if m <= 3 => some(AIR),
        _ => None,
    }
}

/// Une cage de l'avant-poste : plancher et toit de keyaki, barreaux de bois ; le Nio enferme (ou, petite, deux kesaran).
fn ori(dx: i32, dy: i32, dz: i32, small: bool) -> Cell {
    use crate::woods::{self as w, id};
    let (planks, fence) = (id(w::PLANKS, w::KEYAKI), id(w::FENCE, w::KEYAKI));
    let m = dx.abs().max(dz.abs());
    let top = if small { 3 } else { 5 };
    match dy {
        0 => some(planks),
        _ if dy == top => some(planks),
        _ if dy < top && m == 2 => some(fence),
        _ if dy < top => some(AIR),
        _ => None,
    }
}

/// Le jinmaku, l'enceinte de toile d'un camp de guerre (la tente de l'avant-poste) : des poteaux, la toile blanche barree
/// de noir, ouverte au sud ; dedans, un etabli.
fn jinmaku(dx: i32, dy: i32, dz: i32) -> Cell {
    use crate::woods::{self as w, id};
    let fence = id(w::FENCE, w::KEYAKI);
    let (ax, az) = (dx.abs(), dz.abs());
    let edge = ax == 3 || az == 3;
    match dy {
        1..=3 if ax == 3 && az == 3 => some(fence),
        1..=3 if edge && dz == -3 && ax <= 1 => some(AIR),
        1 | 3 if edge => some(crate::dyes::wool(crate::dyes::WHITE)),
        2 if edge => some(crate::dyes::wool(crate::dyes::BLACK)),
        1 if (dx, dz) == (0, 2) => some(CRAFT),
        1..=3 => some(AIR),
        _ => None,
    }
}

/// Les makiwara, poteaux de paille ou s'exercent les archers (les cibles de l'avant-poste) : des bottes de paille
/// coiffees d'une cible.
fn makiwara(dx: i32, dy: i32, dz: i32) -> Cell {
    match (dx.rem_euclid(2), dy, dz) {
        (0, 1, 0) => some(WARA),
        (0, 2, 0) => some(TARGET),
        (1, 1, 1) => some(WARA),
        (_, 1 | 2, _) => some(AIR),
        _ => None,
    }
}

/// Le tas de bois de keyaki couche (les buches de l'avant-poste).
fn takigi(dx: i32, dy: i32, dz: i32) -> Cell {
    use crate::woods::{self as w, id};
    let log = Some((id(w::LOG, w::KEYAKI), w::AXIS_X));
    match dy {
        1 => log,
        2 if dz == 0 && dx.abs() <= 1 => log,
        2 => some(AIR),
        _ => None,
    }
}

/// Les sortes de torii en ruine de la generation 2 (les placements des portails en ruine de Minecraft) : a la surface,
/// sous terre dans sa poche d'air, ensable a demi au desert, envahi de mousse et de lianes a la jungle, a demi noye au
/// marais, enfonce dans la montagne, englouti au fond de la mer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuinKind {
    Surface,
    Underground,
    Buried,
    Overgrown,
    Sunken,
    Mountain,
    Drowned,
}

pub const RUIN_KINDS: [RuinKind; 7] = [RuinKind::Surface, RuinKind::Underground, RuinKind::Buried, RuinKind::Overgrown, RuinKind::Sunken, RuinKind::Mountain, RuinKind::Drowned];

impl RuinKind {
    /// Le torii est-il pris dans la roche, dans sa poche d'air ?
    pub fn pocket(self) -> bool {
        matches!(self, RuinKind::Underground | RuinKind::Mountain)
    }

    /// Est-il sous l'eau (la lave y devient roche ardente) ?
    pub fn wet(self) -> bool {
        matches!(self, RuinKind::Sunken | RuinKind::Drowned)
    }

    /// La part des pierres qui moussent (mossiness).
    pub fn moss(self) -> f32 {
        match self {
            RuinKind::Overgrown | RuinKind::Drowned => 0.8,
            RuinKind::Sunken => 0.5,
            RuinKind::Buried => 0.0,
            _ => 0.2,
        }
    }

    /// Des lianes pendent-elles a l'obsidienne (jungle, marais) ?
    pub fn vines(self) -> bool {
        matches!(self, RuinKind::Overgrown | RuinKind::Sunken)
    }
}

/// La sorte que le pays demande (les setups de RuinedPortalStructure) ; la plaine et la montagne tirent a pile ou face.
pub fn ruin_kind(p: crate::pays::Pays, roll: u32) -> RuinKind {
    use crate::pays::Pays::*;
    match p {
        Desert => RuinKind::Buried,
        Jungle | SparseJungle | BambooJungle => RuinKind::Overgrown,
        Swamp | MangroveSwamp => RuinKind::Sunken,
        _ if p.is_ocean() => RuinKind::Drowned,
        Badlands | ErodedBadlands | WoodedBadlands | WindsweptHills | WindsweptGravellyHills | WindsweptForest | SavannaPlateau | WindsweptSavanna | StonyShore | Meadow | FrozenPeaks | JaggedPeaks | StonyPeaks | SnowySlopes | CherryGrove => {
            if roll % 2 == 0 {
                RuinKind::Mountain
            } else {
                RuinKind::Surface
            }
        }
        _ if roll % 2 == 0 => RuinKind::Underground,
        _ => RuinKind::Surface,
    }
}

/// Le froid eteint la lave des ruines (can_be_cold) : la neige, les mers gelees, les cimes.
fn ruin_cold(p: crate::pays::Pays) -> bool {
    use crate::pays::Pays::*;
    p.family() == Biome::Snow || matches!(p, FrozenOcean | DeepFrozenOcean | FrozenRiver | FrozenPeaks | JaggedPeaks | SnowySlopes | Grove | IceSpikes)
}

/// Un torii sur vingt est geant (giant_portal, 5 %).
pub fn ruin_giant(p: &Placed) -> bool {
    p.seed % 20 == 7
}

/// Le bloc d'une case du cadre d'un torii en ruine : de l'obsidienne, en larmes une fois sur sept (les gabarits des
/// portails en ruine en melent a leur cadre).
pub(crate) fn ruin_frame_block(dx: i32, dy: i32, seed: u32) -> B {
    if hash(dx, dy, 43, seed) % 7 == 0 { crate::tamashii::NAMIDA } else { OBSIDIAN }
}

/// G90 : un dessin de torii en ruine (la place des gabarits des portails en ruine de Minecraft, dessines par nous) :
/// le cadre de `a` a `b` en largeur et de 0 a `top` en hauteur, son linteau qui deborde de `eave` cases de chaque
/// cote (le kasagi), une case sur `gap` qui manque, une moitie tombee (`half`), couche a terre (`lying`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RuinDesign {
    pub a: i32,
    pub b: i32,
    pub top: i32,
    pub eave: i32,
    pub gap: u32,
    pub half: bool,
    pub lying: bool,
    pub giant: bool,
}

const fn rd(a: i32, b: i32, top: i32, eave: i32, gap: u32, half: bool, lying: bool, giant: bool) -> RuinDesign {
    RuinDesign { a, b, top, eave, gap, half, lying, giant }
}

/// Les dix dessins de torii et les trois geants, autant que les gabarits de Minecraft (portal_1 a 10, giant_portal_1
/// a 3) ; le premier de chaque sorte est celui des generations 2 et 3.
pub const RUIN_DESIGNS: [RuinDesign; 13] = [
    rd(-1, 2, 4, 0, 4, false, false, false),
    rd(-1, 2, 4, 1, 3, false, false, false),
    rd(-1, 2, 5, 0, 4, false, false, false),
    rd(-1, 3, 4, 0, 4, false, false, false),
    rd(-1, 2, 4, 0, 5, true, false, false),
    rd(-1, 2, 4, 0, 4, false, true, false),
    rd(-1, 3, 5, 0, 3, false, true, false),
    rd(-1, 2, 5, 1, 5, false, false, false),
    rd(-1, 3, 5, 0, 3, false, false, false),
    rd(-1, 2, 4, 0, 6, true, true, false),
    rd(-2, 3, 7, 0, 4, false, false, true),
    rd(-2, 4, 8, 1, 4, false, false, true),
    rd(-2, 3, 7, 0, 3, false, true, true),
];

/// Le dessin d'un torii : en generation 4, l'un des dix (ou des trois geants, un sur vingt : 5 %) a parts egales,
/// comme le tirage du gabarit de RuinedPortalStructure ; avant, le seul dessin de sa taille.
pub fn ruin_design(giant: bool, g4: bool, seed: u32) -> RuinDesign {
    let k = (seed >> 16) as usize;
    match (g4, giant) {
        (false, false) => RUIN_DESIGNS[0],
        (false, true) => RUIN_DESIGNS[10],
        (true, false) => RUIN_DESIGNS[k % 10],
        (true, true) => RUIN_DESIGNS[10 + k % 3],
    }
}

impl RuinDesign {
    /// (dx, dy) est-il de l'obsidienne (`Some(true)`), le vide du cadre (`Some(false)`), hors du cadre (`None`) ? Il
    /// en manque toujours : jamais un cadre complet.
    pub fn frame(&self, dx: i32, dy: i32, seed: u32) -> Option<bool> {
        let (a, b, top) = (self.a, self.b, self.top);
        let lintel = dy == top && (a - self.eave..=b + self.eave).contains(&dx);
        if !lintel && (!(a..=b).contains(&dx) || !(0..=top).contains(&dy)) {
            return None;
        }
        let frame = lintel || dx == a || dx == b || dy == 0;
        let mid = (a + b + 1).div_euclid(2);
        let missing = hash(dx, dy, 41, seed) % self.gap == 0 || (dx == b && dy == top - 1) || (self.half && dx > mid && dy >= 1);
        Some(frame && !missing)
    }

    /// La case (le long, en travers, en hauteur) d'une case (dx, dy) du cadre : debout dans son plan, ou couche a
    /// terre, le linteau vers +z.
    pub fn cell(&self, dx: i32, dy: i32) -> [i32; 3] {
        if self.lying { [dx, dy - self.top / 2, 0] } else { [dx, 0, dy] }
    }

    /// Le nombre de cases d'obsidienne d'un cadre entier (le pourtour et le kasagi).
    pub fn full(&self) -> i32 {
        2 * (self.b - self.a + self.top) + 2 * self.eave
    }
}

/// Pose un torii en ruine : sa sorte vient du pays, sa hauteur de sa sorte (au plus bas du sol sous lui, quelques cases
/// sous le sable, au hasard sous terre ou dans la montagne, au fond de l'eau). La sorte va dans `depth`.
fn ruin_piece(rng: &mut Rng, pays: crate::pays::Pays, at: [i32; 3], sea: i32, ground: &dyn Fn(i32, i32) -> i32, g4: bool) -> Placed {
    let [x, g, z] = at;
    let mut kind = ruin_kind(pays, rng.next() >> 3);
    // A la surface, le torii repose la ou trois de ses quatre coins touchent le sol (findSuitableY) : au deuxieme plus
    // bas des coins, a demi pris dans la pente.
    let mut corners = [(-3, -3), (-3, 3), (3, -3), (3, 3)].map(|(a, b)| ground(x + a, z + b));
    corners.sort();
    let low = corners[1];
    if !kind.wet() && low <= sea {
        kind = RuinKind::Sunken;
    }
    let y = match kind {
        RuinKind::Buried => g - rng.range(1, 3),
        RuinKind::Underground if g - 12 > 24 => rng.range(20, g - 12),
        RuinKind::Mountain if g - 15 > sea + 6 => rng.range(sea + 5, g - 15),
        RuinKind::Underground | RuinKind::Mountain => {
            kind = RuinKind::Surface;
            low
        }
        _ => low,
    };
    let rot = rng.range(0, 4) as u8;
    let mut p = haichi::place(&VILLAGE_PLAN, P_RUIN, [x, y.clamp(4, H as i32 - 16), z], rot, kind as u8, rng.next());
    if g4 {
        // G90 : la roche de Yomi se repand jusqu'a 13 cases (de Manhattan) du centre, et coule jusqu'a 12 sous le pied.
        p.lo = [p.origin[0] - 15, p.origin[1] - 12, p.origin[2] - 15];
        p.hi = [p.origin[0] + 15, p.origin[1] + 10, p.origin[2] + 15];
    }
    p
}

/// La part d'un torii en ruine dans une colonne (x, z) du chunk : sa poche d'air, son sol de roche de Yomi (un peu de
/// roche ardente, une case de lave sauf au froid ou sous l'eau) et de pierre moussue qui epouse le terrain, son cadre
/// d'obsidienne, ses eclats, ses blocs d'or, son coffre, ses lianes ; dessous, du gravier a fouiller.
fn ruin_column(c: &mut Chunk, l: &Layout, p: &Placed, at: [usize; 2], w: [i32; 2], h: i32, sea: i32, g4: bool) {
    let [lx, lz] = at;
    let [x, z] = w;
    let kind = RUIN_KINDS[p.depth as usize % RUIN_KINDS.len()];
    let giant = ruin_giant(p);
    let design = ruin_design(giant, g4, p.seed);
    let (a, b, top) = (design.a, design.b, design.top);
    let d = p.local([x, p.origin[1], z]);
    let (dx, dz) = (d[0], d[2]);
    let y0 = p.origin[1];
    let roll = |k: i32| (hash(x, k, z, p.seed) % 1000) as f32 / 1000.0;
    let put = |c: &mut Chunk, y: i32, blk: B, m: u8| {
        if (2..H as i32 - 2).contains(&y) {
            let i = idx(lx, y as usize, lz);
            let drowned = c.b[i] == WATER && c.m[i] == 0;
            c.b[i] = blk;
            c.m[i] = if blk == CHEST { m } else { crate::hinagata::turn_meta(blk, m, 0, p.rot) };
            soak(c, i, drowned);
        }
    };
    let air = |y: i32| if kind.wet() && y <= sea { WATER } else { AIR };
    // Le cadre couche s'etend en travers ; debout, il tient dans son plan.
    let (z0, z1) = if design.lying { (-(top / 2), top - top / 2) } else { (0, 0) };
    let near = (a - 2..=b + 2).contains(&dx) && (z0 - 2..=z1 + 2).contains(&dz);
    // La poche d'air autour du torii pris dans la roche.
    if kind.pocket() && near {
        let hi = if design.lying { 3 } else { top + 1 };
        for y in y0 + 1..=y0 + hi {
            put(c, y, AIR, 0);
        }
    }
    let fy = if kind.pocket() { y0 } else { h };
    let cold = ruin_cold(l.pays);
    if g4 {
        ruin_spread(c, p, kind, design, [lx, lz], [dx, dz], h, cold, &roll);
    } else {
        // Le sol : la roche de Yomi deborde du torii et s'eclaircit en s'eloignant ; au bord, de la pierre moussue.
        let mid = (a + b) as f32 / 2.0;
        let dist = ((dx as f32 - mid).powi(2) + (dz * dz) as f32).sqrt();
        let reach = if giant { 6.0 } else { 4.5 };
        if dist <= reach && roll(1) < 1.0 - dist / reach * 0.7 {
            let blk = if (dx, dz) == (b, -2) {
                if cold || kind.wet() { crate::awa::ARDENT } else { LAVA }
            } else if dist > reach * 0.6 && roll(3) < 0.4 {
                if roll(4) < kind.moss() { MOSS } else { COBBLE }
            } else if roll(2) < 0.07 {
                crate::awa::ARDENT
            } else {
                ABYSS_ROCK
            };
            put(c, fy, blk, 0);
        }
    }
    // La case de lave du gabarit (G90) : au fond de l'eau elle devient roche ardente, au froid roche de Yomi, ailleurs
    // roche ardente une fois sur cinq (les regles de lave de RuinedPortalPiece).
    if g4 && (dx, dz) == (b, z0 - 2) {
        let blk = if kind.wet() {
            crate::awa::ARDENT
        } else if cold {
            ABYSS_ROCK
        } else if roll(7) < 0.2 {
            crate::awa::ARDENT
        } else {
            LAVA
        };
        put(c, fy, blk, 0);
    }
    // Dessous, du gravier a fouiller (les ruines enfouies), un sur vingt-trois de la table rare.
    if near {
        for y in fy - 2..fy {
            let r = hash(x, y, z, l.site.seed);
            if r % 4 == 1 && (2..H as i32).contains(&y) && natural(c.get(lx, y as usize, lz)) {
                let table = if r % 23 == 2 { crate::hakkutsu::TRAIL_RARE } else { crate::hakkutsu::TRAIL };
                put(c, y, crate::hakkutsu::HORI_JARI, crate::hakkutsu::meta(table));
            }
        }
    }
    if design.lying {
        // Couche, le cadre repose a plat sur son sol, a fleur de terre.
        let dy = dz - z0;
        if design.frame(dx, dy, p.seed) == Some(true) {
            put(c, fy, ruin_frame_block(dx, dy, p.seed), 0);
        }
    } else if dz == 0 && (a - design.eave..=b + design.eave).contains(&dx) {
        // Le cadre, debout dans son plan ; le vide du cadre ne creuse pas le sable qui l'ensevelit.
        for dy in 0..=top {
            let y = y0 + dy;
            match design.frame(dx, dy, p.seed) {
                Some(true) => put(c, y, ruin_frame_block(dx, dy, p.seed), 0),
                Some(false) if dy > 0 && (y > h || kind.pocket()) => put(c, y, air(y), 0),
                _ => {}
            }
        }
    }
    // Les lianes accrochees a l'obsidienne, de part et d'autre du cadre debout.
    if kind.vines() && !design.lying && dz.abs() == 1 && (a..=b).contains(&dx) {
        for dy in 1..=top {
            let y = y0 + dy;
            if design.frame(dx, dy, p.seed) == Some(true) && roll(10 + dy) < 0.45 && (2..H as i32 - 2).contains(&y) && c.get(lx, y as usize, lz) == AIR {
                put(c, y, TSUTA, crate::tsuta::bit([0, 0, -dz]));
            }
        }
    }
    // Les eclats d'obsidienne, l'or que le temps a laisse (sept fois sur dix : le bloc d'or part une fois sur trois),
    // le coffre.
    let gold = if giant { [(a - 2, -1), (b + 2, 2)] } else { [(a - 2, -1), (a - 2, -1)] };
    match (dx, dz) {
        (_, _) if (dx, dz) == (b + 1, 1) => put(c, fy + 1, CHEST, LOOT_RUIN),
        (_, _) if ((dx, dz) == (a - 1, 1) || (dx, dz) == (b - 1, -1)) && roll(5) < 0.5 => put(c, fy + 1, OBSIDIAN, 0),
        (_, _) if gold.contains(&(dx, dz)) && roll(6) < 0.7 => put(c, fy + 1, GOLD_BLOCK, 0),
        _ => {}
    }
}

/// G90 : la roche de Yomi que le torii repand autour de lui (spreadNetherrack de RuinedPortalPiece) : a la distance
/// de Manhattan du centre, allongee d'un tirage d'au plus 8 moins la demi-largeur, une chance de 1 jusqu'a 7, puis
/// 0,9 0,9 0,8 0,7 0,6 0,4 0,2 ; a fleur du sol pour les torii poses sur la terre ou au fond de l'eau, sinon au plus
/// bas du gabarit, jamais a plus de 3 cases de son pied ; roche ardente 7 fois sur 100 sauf au froid ; les feuilles
/// de kusu une fois sur deux au torii envahi ; dessous, une coulee qui descend tant qu'on tire pile, huit au plus.
fn ruin_spread(c: &mut Chunk, p: &Placed, kind: RuinKind, design: RuinDesign, at: [usize; 2], d: [i32; 2], h: i32, cold: bool, roll: &dyn Fn(i32) -> f32) {
    const CHANCE: [f32; 14] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.9, 0.9, 0.8, 0.7, 0.6, 0.4, 0.2];
    let [lx, lz] = at;
    let [dx, dz] = d;
    let y0 = p.origin[1];
    let (xs, zs) = (design.b - design.a + 5, if design.lying { design.top + 1 } else { 5 });
    let width = (xs + zs) / 2;
    let adjust = (hash(p.seed as i32, 90, 0, p.seed) % (8 - width / 2).max(1) as u32) as i32;
    let distance = (dx - (design.a + design.b).div_euclid(2)).abs() + dz.abs() + adjust;
    if distance >= CHANCE.len() as i32 || roll(1) >= CHANCE[distance as usize] {
        return;
    }
    let follow = matches!(kind, RuinKind::Surface | RuinKind::Overgrown | RuinKind::Sunken | RuinKind::Drowned);
    let y = if follow { h } else { y0.min(h) };
    let open = |c: &Chunk, y: i32| (2..H as i32 - 2).contains(&y) && !matches!(c.get(lx, y as usize, lz), AIR | OBSIDIAN | LAVA | BEDROCK | CHEST);
    if (y - y0).abs() > 3 || !open(c, y) {
        return;
    }
    let rock = |c: &mut Chunk, y: i32, k: i32| {
        if open(c, y) {
            let blk = if !cold && roll(k) < 0.07 { crate::awa::ARDENT } else { ABYSS_ROCK };
            c.set(lx, y as usize, lz, blk);
        }
    };
    rock(c, y, 2);
    if kind == RuinKind::Overgrown && roll(8) < 0.5 && (y + 1) < H as i32 && c.get(lx, (y + 1) as usize, lz) == AIR {
        c.set(lx, (y + 1) as usize, lz, crate::woods::leaves(crate::woods::KUSU));
    }
    // La coulee sous la roche.
    let mut at = y - 1;
    rock(c, at, 20);
    for k in 0..8 {
        if roll(30 + k) >= 0.5 {
            break;
        }
        at -= 1;
        rock(c, at, 40 + k);
    }
}

/// Le puits du desert (desert_well) : un chunk du desert sur mille, sur le sable. Un bassin de gres de cinq sur cinq,
/// l'eau en croix au milieu, une margelle aux demi-dalles, quatre piliers sous un toit de demi-dalles ; sous l'eau,
/// deux cases de sable a fouiller (la table du puits).
fn desert_well(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let r = hash(cx, 1913, cz, seed.wrapping_add(1913));
    if r % 1000 != 0 {
        return;
    }
    let (lx, lz) = (4 + ((r >> 10) % 8) as usize, 4 + ((r >> 14) % 8) as usize);
    let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
    if crate::gen::pays_at(seed, x, z) != crate::pays::Pays::Desert {
        return;
    }
    let y = hs[lz][lx];
    if c.get(lx, y as usize, lz) != SAND || y + 5 >= H as i32 {
        return;
    }
    let stone = crate::ishi::block(crate::ishi::SAGAN);
    let slab = crate::ishi::id(crate::ishi::SAGAN, crate::ishi::SLAB).unwrap_or(stone);
    let water = |dx: i32, dz: i32| dx.abs() + dz.abs() <= 1;
    for dz in -2..=2i32 {
        for dx in -2..=2i32 {
            let (px, pz) = ((lx as i32 + dx) as usize, (lz as i32 + dz) as usize);
            let m = dx.abs().max(dz.abs());
            for dy in -2..=4 {
                let b = match dy {
                    -2 | -1 => stone,
                    0 if water(dx, dz) => WATER,
                    0 => stone,
                    1 if m == 2 && (dx == 0 || dz == 0) => slab,
                    1 if m == 2 => stone,
                    1 | 2 if dx.abs() == 1 && dz.abs() == 1 => stone,
                    3 if m <= 1 && (dx, dz) == (0, 0) => stone,
                    3 if m <= 1 => slab,
                    _ => AIR,
                };
                let i = idx(px, (y + dy) as usize, pz);
                c.b[i] = b;
                c.m[i] = 0;
            }
        }
    }
    // Le sable a fouiller, sous deux des cases d'eau.
    let cross = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
    let (k1, k2) = ((r >> 18) as usize % 5, ((r >> 18) as usize + 1 + (r >> 21) as usize % 4) % 5);
    for (k, dy) in [(k1, -1), (k2, -2)] {
        let (dx, dz) = cross[k];
        let i = idx((lx as i32 + dx) as usize, (y + dy) as usize, (lz as i32 + dz) as usize);
        c.b[i] = crate::hakkutsu::HORI_SUNA;
        c.m[i] = crate::hakkutsu::meta(crate::hakkutsu::WELL);
    }
}

/// Les pays des campements abandonnes : les forets et les taigas.
/// Le Ryūgū-jō se dresse en mer profonde, la ou tout est mer ou riviere a 29 blocs alentour (le monument des
/// oceans : deep_ocean, required_biomes_around 29).
fn ryugu_land(seed: crate::gen::Seed, p: crate::pays::Pays, x: i32, z: i32) -> bool {
    use crate::pays::Pays::*;
    let wet = |p: crate::pays::Pays| p.is_ocean() || matches!(p, River | FrozenRiver);
    matches!(p, DeepOcean | DeepLukewarmOcean | DeepColdOcean | DeepFrozenOcean)
        && (-29..=29).step_by(29).all(|a| (-29..=29).step_by(29).all(|b| wet(crate::gen::pays_at(seed, x + a, z + b))))
}

/// La ou se tiennent les o-shachihoko du Ryūgū-jō (coordonnees du palais, de 0 a 57).
pub const RYUGU_ELDERS: [(i32, i32, i32); 3] = [(10, 3, 23), (47, 3, 23), (28, 17, 22)];

/// La case (x, y, z) est-elle dans un Ryūgū-jō (sa boite) ? Seul le shachihoko y nait (spawn_overrides du monument).
pub fn in_monument(seed: crate::gen::Seed, x: i32, y: i32, z: i32) -> bool {
    seed.deep()
        && near_area(seed, x, z, x, z)
            .iter()
            .any(|l| l.pieces.iter().any(|p| p.t == P_RYUGU && p.covers(x, z) && (p.origin[1]..=p.origin[1] + 22).contains(&y)))
}

/// La case (x, y, z) est-elle sous la voute d'une Cite de Kurayami ? Aucun monstre n'y nait (le gouffre).
pub fn in_city(seed: crate::gen::Seed, x: i32, y: i32, z: i32) -> bool {
    seed.deep()
        && near_area(seed, x, z, x, z)
            .iter()
            .any(|l| l.pieces.iter().any(|p| p.t == P_KURAYAMI && p.covers(x, z) && (p.origin[1]..=p.origin[1] + crate::kurayami::HEIGHT).contains(&y)))
}

/// Une case du Ryūgū-jō, le palais englouti du roi dragon (le monument des oceans) : coordonnees de 0 a 57, y de 0 a
/// 22 au-dessus de son plancher ; tout ce qui n'est pas le palais est de l'eau. Une enceinte de pierre de Ryūgū
/// crenelee et ses lanternes, la porte au sud ; dans la cour, deux ailes aux toits en gradins (une o-shachihoko dans
/// chacune, des kaimen gorges d'eau aux plafonds) ; au milieu, le donjon a trois etages : en bas, la chambre du tresor
/// muree de pierre sombre, huit blocs d'or ; au sommet, le pavillon de la troisieme o-shachihoko.
fn ryugu(x: i32, y: i32, z: i32, seed: u32) -> Cell {
    use crate::ishi::{block, RYUGU, RYUGU_BRIQUES, RYUGU_SOMBRE};
    if !(0..=57).contains(&x) || !(0..=57).contains(&z) || !(0..=22).contains(&y) {
        return None;
    }
    let (stone, bricks, dark) = (some(block(RYUGU)), some(block(RYUGU_BRIQUES)), some(block(RYUGU_SOMBRE)));
    let lantern = some(crate::ryugu::TORO);
    let water = some(WATER);
    let r = hash(x, y, z, seed);
    if y == 0 {
        return if x == 0 || z == 0 || x == 57 || z == 57 { dark } else { bricks };
    }
    // Un batiment : sa boite [x0, x1] x [z0, z1], ses murs de y 1 a h, son toit en gradins au-dessus.
    let hall = |x0: i32, x1: i32, z0: i32, z1: i32, y0: i32, h: i32, roof: i32| -> Option<Cell> {
        let inset = (y - h - 1).max(0);
        if y < y0 || y > h + roof || x < x0 + inset || x > x1 - inset || z < z0 + inset || z > z1 - inset {
            return None;
        }
        if y > h {
            return Some(dark);
        }
        let edge = x == x0 || x == x1 || z == z0 || z == z1;
        if !edge {
            return Some(if y == h && (x + z) % 6 == 0 { lantern } else { water });
        }
        let along = if x == x0 || x == x1 { z } else { x };
        Some(if (y - y0 == 2 || y - y0 == 3) && along % 4 == 2 { water } else { bricks })
    };
    // L'enceinte.
    let ring = x == 0 || z == 0 || x == 57 || z == 57;
    if ring {
        let gate = z == 57 && (25..=32).contains(&x) && y <= 5;
        return match y {
            _ if gate => water,
            1..=6 if y == 4 && (x + z) % 8 == 4 => lantern,
            1..=6 => stone,
            7 => dark,
            8 if (x + z) % 2 == 0 => dark,
            _ => water,
        };
    }
    // La chambre du tresor, muree, ses huit blocs d'or.
    if (26..=31).contains(&x) && (18..=23).contains(&z) && y <= 5 {
        if (28..=29).contains(&x) && (20..=21).contains(&z) && (2..=3).contains(&y) {
            return some(GOLD_BLOCK);
        }
        let shell = x == 26 || x == 31 || z == 18 || z == 23 || y == 1 || y == 5;
        return if shell { dark } else { water };
    }
    // Le donjon et ses deux etages ; les portes du bas au sud.
    let door = |x0: i32, x1: i32, z1: i32| z == z1 && x >= (x0 + x1) / 2 - 1 && x <= (x0 + x1) / 2 + 2 && y <= 4;
    if (20..=37).contains(&x) && (8..=38).contains(&z) && y <= 9 {
        // La porte du bas, et le puits qui monte d'etage en etage.
        if door(20, 37, 38) || (y == 9 && (28..=29).contains(&x) && (30..=31).contains(&z)) {
            return water;
        }
        return hall(20, 37, 8, 38, 1, 8, 1).unwrap_or(water);
    }
    if (23..=34).contains(&x) && (12..=34).contains(&z) && (10..=15).contains(&y) {
        if y == 15 && (28..=29).contains(&x) && (26..=27).contains(&z) {
            return water;
        }
        return hall(23, 34, 12, 34, 10, 14, 1).unwrap_or(water);
    }
    if (25..=32).contains(&x) && (15..=29).contains(&z) && y >= 16 {
        return hall(25, 32, 15, 29, 16, 20, 2).unwrap_or(water);
    }
    // Les deux ailes, leur porte vers la cour ; des kaimen gorges d'eau a leur plafond.
    for (x0, x1, inner) in [(4, 16, 16), (41, 53, 41)] {
        if (x0..=x1).contains(&x) && (6..=40).contains(&z) {
            if x == inner && (22..=24).contains(&z) && y <= 4 {
                return water;
            }
            let c = hall(x0, x1, 6, 40, 1, 9, 3);
            if c == Some(water) && y == 9 && r % 7 == 0 && hash(x0, 0, 0, seed) % 2 == 0 {
                return some(crate::kaimen::NURE);
            }
            if let Some(c) = c {
                return c;
            }
        }
    }
    // Les lanternes de la cour.
    if [(8, 48), (49, 48), (8, 50), (49, 50)].contains(&(x, z)) {
        return match y {
            1..=2 => stone,
            3 => lantern,
            _ => water,
        };
    }
    water
}

fn camp_land(p: crate::pays::Pays) -> bool {
    use crate::pays::Pays::*;
    matches!(p, Forest | FlowerForest | BirchForest | OldGrowthBirchForest | DarkForest | DappledForest | Taiga | SnowyTaiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | CherryGrove | WindsweptForest | Grove)
}

/// Le campement de ronin abandonne : un irori eteint sur la terre battue, deux troncs couches pour s'asseoir, une
/// tente de toile brune et le coffre oublie dedans, un tonneau vide et une botte de paille.
fn camp(dx: i32, dy: i32, dz: i32) -> Cell {
    use crate::woods::{self as w, id};
    let log = id(w::LOG, w::HINOKI);
    let cloth = crate::dyes::wool(crate::dyes::BROWN);
    let flat = dx * dx + dz * dz;
    match (dx, dy, dz) {
        (_, 0, _) if flat <= 5 => some(ARETSUCHI),
        (0, 1, 0) => some(IRORI),
        (-1..=1, 1, 3) => Some((log, w::AXIS_X)),
        (3, 1, -1..=1) => Some((log, w::AXIS_Z)),
        // La tente : un toit a deux pans, ouvert aux deux bouts.
        (-5 | -3, 1, -5..=-2) => some(cloth),
        (-4, 2, -5..=-2) => some(cloth),
        (-4, 1, -5) => Some((CHEST, LOOT_CAMP)),
        (-4, 1, -4..=-2) => some(AIR),
        (4, 1, 4) => Some((TARU, 2)),
        (5, 1, 4) => some(WARA),
        (_, 1..=3, _) if flat <= 25 => some(AIR),
        _ => None,
    }
}

/// Le plus grand cote d'un yashiki, en cases de huit blocs.
pub const YASHIKI_MAX: i32 = 6;

/// Les pieces du yashiki hante (les salles du manoir des bois sombres).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Room {
    /// Salle de passage, deux andon.
    Hall,
    /// Chambre : un futon.
    Bedroom,
    /// Bibliotheque : rayonnages, pupitre.
    Library,
    /// Reserve : tonneaux et coffre.
    Storage,
    /// Dojo : tatami et makiwara ; deux sanzoku s'y exercent.
    Dojo,
    /// Geole : barreaux, deux kesaran captifs.
    Jail,
    /// Salle aux toiles d'araignee, un coffre dedans.
    Webs,
    /// Oratoire : autel vermillon ; un onmyoji y officie.
    Shrine,
    /// Salle secrete, sans porte : un coffre.
    Secret,
}

/// Le plan d'un yashiki : `w` x `d` cases de huit blocs, deux ou trois etages de six blocs ; la piece de chaque case a
/// chaque etage ; la case de l'echelle et celle de l'entree (au sud, rangee 0).
pub struct Yashiki {
    pub w: i32,
    pub d: i32,
    pub floors: i32,
    rooms: Vec<Option<Room>>,
    pub stair: (i32, i32),
    pub door: i32,
}

impl Yashiki {
    pub fn room(&self, f: i32, i: i32, j: i32) -> Option<Room> {
        if f < 0 || f >= self.floors || i < 0 || i >= self.w || j < 0 || j >= self.d {
            return None;
        }
        self.rooms[((f * self.d + j) * self.w + i) as usize]
    }

    /// La colonne locale (x, z) est-elle sous le rez-de-chaussee (murs compris) ?
    pub fn footprint(&self, x: i32, z: i32) -> bool {
        let (i, j) = (x.div_euclid(8), z.div_euclid(8));
        let xs: &[i32] = if x.rem_euclid(8) == 0 { &[i - 1, i] } else { &[i] };
        let zs: &[i32] = if z.rem_euclid(8) == 0 { &[j - 1, j] } else { &[j] };
        xs.iter().any(|a| zs.iter().any(|b| self.room(0, *a, *b).is_some()))
    }

    /// Le plus haut etage de la case (i, j).
    fn top(&self, i: i32, j: i32) -> Option<i32> {
        (0..self.floors).rev().find(|f| self.room(*f, i, j).is_some())
    }
}

/// Le plan du yashiki de cette graine (garde en memoire).
pub fn yashiki_plan(seed: u32) -> std::rc::Rc<Yashiki> {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u32, std::rc::Rc<Yashiki>>> = Default::default();
    }
    if let Some(p) = CACHE.with(|c| c.borrow().get(&seed).cloned()) {
        return p;
    }
    let p = std::rc::Rc::new(make_yashiki(seed));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert(seed, p.clone());
    });
    p
}

/// Les cases d'un etage que l'on rejoint depuis l'echelle, de porte en porte (une salle secrete ne laisse pas passer).
fn reach(cells: &[bool], w: i32, d: i32, from: (i32, i32), wall: Option<(i32, i32)>) -> Vec<bool> {
    let mut seen = vec![false; cells.len()];
    let mut todo = vec![from];
    while let Some((i, j)) = todo.pop() {
        if i < 0 || j < 0 || i >= w || j >= d || Some((i, j)) == wall {
            continue;
        }
        let k = (j * w + i) as usize;
        if !cells[k] || seen[k] {
            continue;
        }
        seen[k] = true;
        todo.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
    }
    seen
}

fn make_yashiki(seed: u32) -> Yashiki {
    let mut rng = Rng::new(seed as u64 ^ 0x5a5a_1234);
    let (w, d) = (rng.range(4, YASHIKI_MAX + 1), rng.range(4, YASHIKI_MAX + 1));
    let floors = if rng.f() < 0.5 { 3 } else { 2 };
    let stair = (w / 2, d / 2);
    let door = w / 2;
    let n = (w * d) as usize;
    let ring = |i: i32, j: i32| i == 0 || j == 0 || i == w - 1 || j == d - 1;
    let mut levels: Vec<Vec<bool>> = Vec::new();
    // Le rez-de-chaussee : le rectangle, moins quelques coins.
    let mut ground = vec![true; n];
    for (i, j) in [(0, 0), (w - 1, 0), (0, d - 1), (w - 1, d - 1)] {
        if (i, j) != (door, 0) && rng.f() < 0.4 {
            ground[(j * w + i) as usize] = false;
        }
    }
    levels.push(ground);
    // Les etages : moins de cases au bord, puis, au troisieme, le coeur seul ; tout reste relie a l'echelle.
    for f in 1..floors {
        let below = levels[f as usize - 1].clone();
        let mut cells = below.clone();
        for j in 0..d {
            for i in 0..w {
                let k = (j * w + i) as usize;
                let drop = if f == 1 { ring(i, j) && rng.f() < 0.3 } else { ring(i, j) || rng.f() < 0.3 };
                if drop && (i, j) != stair {
                    cells[k] = false;
                }
            }
        }
        let linked = reach(&cells, w, d, stair, None);
        levels.push(cells.iter().zip(&linked).map(|(a, b)| *a && *b).collect());
    }
    // Les pieces.
    const DRAW: [(Room, i32); 8] = [(Room::Hall, 3), (Room::Bedroom, 3), (Room::Library, 2), (Room::Storage, 2), (Room::Dojo, 1), (Room::Jail, 1), (Room::Webs, 1), (Room::Shrine, 1)];
    let total: i32 = DRAW.iter().map(|e| e.1).sum();
    let mut rooms = vec![None; n * floors as usize];
    for (f, cells) in levels.iter().enumerate() {
        for j in 0..d {
            for i in 0..w {
                if !cells[(j * w + i) as usize] {
                    continue;
                }
                let mut k = rng.range(0, total);
                let pick = DRAW.iter().find(|e| {
                    k -= e.1;
                    k < 0
                });
                let room = if (i, j) == stair || (f == 0 && (i, j) == (door, 0)) { Room::Hall } else { pick.map_or(Room::Hall, |e| e.0) };
                rooms[(f * n) + (j * w + i) as usize] = Some(room);
            }
        }
    }
    // Une salle secrete au premier etage, la ou la murer n'isole rien.
    let upper = &levels[1];
    let mut candidates: Vec<(i32, i32)> = (0..d).flat_map(|j| (0..w).map(move |i| (i, j))).filter(|&(i, j)| upper[(j * w + i) as usize] && (i, j) != stair).collect();
    for k in (1..candidates.len()).rev() {
        candidates.swap(k, rng.range(0, k as i32 + 1) as usize);
    }
    let count = upper.iter().filter(|c| **c).count();
    if let Some(&(i, j)) = candidates.iter().find(|&&c| reach(upper, w, d, stair, Some(c)).iter().filter(|s| **s).count() == count - 1) {
        rooms[n + (j * w + i) as usize] = Some(Room::Secret);
    }
    Yashiki { w, d, floors, rooms, stair, door }
}

/// Une case du yashiki hante d'Aokigahara (le manoir des bois sombres) : par cases de huit blocs, des salles de six de
/// haut ; poteaux de keyaki, murs de shikkui blanc, poutres et planchers de keyaki, fenetres shoji ; des portes de deux
/// cases entre salles voisines (jamais dans la salle secrete) ; l'entree au sud ; une echelle de corde d'etage en
/// etage ; sur chaque case du haut, un toit de tuiles en pyramide.
fn yashiki(y: &Yashiki, x: i32, ly: i32, z: i32, r: u32) -> Cell {
    use crate::woods::{self as w, id};
    if ly < 0 || x < 0 || z < 0 || x > y.w * 8 || z > y.d * 8 {
        return None;
    }
    let (post, planks) = (id(w::LOG, w::KEYAKI), id(w::PLANKS, w::KEYAKI));
    let plaster = crate::dyes::concrete(crate::dyes::WHITE);
    let (i, j) = (x.div_euclid(8), z.div_euclid(8));
    let (ox, oz) = (x.rem_euclid(8), z.rem_euclid(8));
    let xs: Vec<i32> = if ox == 0 { vec![i - 1, i] } else { vec![i] };
    let zs: Vec<i32> = if oz == 0 { vec![j - 1, j] } else { vec![j] };
    let cells: Vec<(i32, i32)> = xs.iter().flat_map(|a| zs.iter().map(move |b| (*a, *b))).collect();
    let (f, fy) = (ly.div_euclid(6), ly.rem_euclid(6));
    let here: Vec<Option<Room>> = cells.iter().map(|&(a, b)| y.room(f, a, b)).collect();
    let ladder = Some((ROPE_LADDER, crate::signal::attach_index([-1, 0, 0]) << 1));
    if here.iter().any(|c| c.is_some()) {
        let wall_x = ox == 0;
        let wall_z = oz == 0;
        if fy == 0 {
            if wall_x && wall_z {
                return some(post);
            }
            // Le trou de l'echelle.
            if (i, j) == y.stair && (ox, oz) == (1, 6) && f > 0 {
                return ladder;
            }
            let room = if wall_x || wall_z { None } else { y.room(f, i, j) };
            return some(if room == Some(Room::Dojo) { TATAMI } else { planks });
        }
        if wall_x && wall_z {
            return some(post);
        }
        if wall_x || wall_z {
            let along = if wall_x { oz } else { ox };
            if fy == 5 {
                return some(planks);
            }
            if here.iter().all(|c| c.is_some()) {
                let secret = here.iter().any(|c| *c == Some(Room::Secret));
                return if !secret && (3..=4).contains(&along) && fy <= 2 { some(AIR) } else { some(plaster) };
            }
            // L'entree, au sud du rez-de-chaussee.
            if f == 0 && wall_z && j == 0 && i == y.door && (3..=4).contains(&ox) && fy <= 3 {
                return some(AIR);
            }
            let secret = here.iter().any(|c| *c == Some(Room::Secret));
            return some(if !secret && (2..=5).contains(&along) && (2..=3).contains(&fy) { SHOJI } else { plaster });
        }
        // Dans la salle.
        if (i, j) == y.stair && (ox, oz) == (1, 6) && y.room(f + 1, i, j).is_some() {
            return ladder;
        }
        return yashiki_room(y.room(f, i, j).unwrap_or(Room::Hall), ox, fy, oz, r);
    }
    // Les toits : une pyramide de tuiles sur chaque case du haut, en retrait d'une case a chaque rang.
    let mut out = None;
    for &(a, b) in &cells {
        let Some(t) = y.top(a, b) else { continue };
        let k = ly - (t + 1) * 6;
        if !(0..=4).contains(&k) {
            continue;
        }
        let (ex, ez) = (x - a * 8, z - b * 8);
        let edge = ex.min(8 - ex).min(ez).min(8 - ez);
        if edge == k {
            return some(if k == 4 { KAWARA_SLAB } else { BRICK });
        }
        if edge > k {
            out = some(AIR);
        }
    }
    out
}

/// Le mobilier d'une salle du yashiki (ox, oz de 1 a 7, fy de 1 a 5) ; les abords des portes restent libres.
fn yashiki_room(room: Room, ox: i32, fy: i32, oz: i32, r: u32) -> Cell {
    use crate::woods::{self as w, id};
    let door = (ox == 1 || ox == 7) && (3..=4).contains(&oz) || (oz == 1 || oz == 7) && (3..=4).contains(&ox);
    let andon = some(LANTERN);
    match (room, ox, fy, oz) {
        (Room::Hall | Room::Secret, 1, 1, 1) | (Room::Hall | Room::Secret, 7, 1, 7) => andon,
        (Room::Bedroom, 6, 1, 1) => Some((BED, bed_meta(2, false))),
        (Room::Bedroom, 6, 1, 2) => Some((BED, bed_meta(2, true))),
        (Room::Bedroom, 1, 1, 7) => andon,
        (Room::Library, 1 | 7, 1..=3, 1 | 2 | 5 | 6 | 7) => some(BOOKSHELF),
        (Room::Library, 4, 1, 5) => some(KENDAI),
        (Room::Storage, 1, 1, 1 | 2) | (Room::Storage, 1, 2, 1) | (Room::Storage, 7, 1, 6) => Some((TARU, 2)),
        (Room::Storage | Room::Webs | Room::Secret, 6, 1, 7) | (Room::Secret, 4, 1, 4) => Some((CHEST, LOOT_MANSION)),
        (Room::Dojo, 2 | 6, 1, 6) => some(WARA),
        (Room::Dojo, 2 | 6, 2, 6) => some(TARGET),
        (Room::Jail, _, 1..=3, 5) => some(IRON_BARS),
        (Room::Shrine, 3..=5, 1, 7) => some(VERMILION),
        (Room::Shrine, 3 | 5, 2, 7) => andon,
        (Room::Shrine, 4, 2, 7) => some(id(w::PLANKS, w::KEYAKI)),
        (Room::Webs, _, 1..=4, _) if !door && hash(ox, fy, oz, r) % 3 == 0 => some(COBWEB),
        _ => some(AIR),
    }
}

/// La cache du temple de la generation 2 (l'enigme des leviers du temple de la jungle de Minecraft) : trois leviers
/// dans le mur est ; la tringlerie du levier du milieu, baisse, tient deploye un poussoir gluant dont la tete retient le
/// bloc qui ferme une niche. Relever le levier du milieu lache la tringle ; mais le
/// support du premier levier touche aussi le poussoir : il faut que celui-la reste leve. Le poussoir rentre alors et
/// tire le bloc : derriere la niche, un second coffre. L'annexe de pierre (x de 4 a 6) cache le mecanisme.
pub const TEMPLE_LEVERS: [[i32; 3]; 3] = [[2, 3, 1], [2, 3, 2], [2, 3, 3]];
pub const TEMPLE_SECRET: [i32; 3] = [5, 3, -1];
pub const TEMPLE_DOOR: [i32; 3] = [4, 3, -1];

fn temple_cache(dx: i32, dy: i32, dz: i32, r: u32) -> Option<Cell> {
    use crate::signal::attach_index;
    let piston = 5 | 8;
    Some(match (dx, dy, dz) {
        // Les leviers, accroches au mur (vers +x) : celui du milieu est baisse.
        (2, 3, 1..=3) => Some((LEVER, attach_index([1, 0, 0]) << 1 | (dz == 2) as u8)),
        // Les supports des leviers conduisent.
        (3, 3, 1..=3) => some(COBBLE),
        // La niche dans le mur, et le bloc qui la ferme.
        (3, 3, -1) => some(AIR),
        (4, 3, -1) => some(COBBLE),
        // Le poussoir gluant deploye vers -z et sa tete ; la tringlerie du levier du milieu, tiree, qui le tient.
        (4, 3, 0) => Some((PISTON_HEAD, piston)),
        (4, 3, 1) => Some((STICKY_PISTON, piston)),
        (4, 3, 2) => Some((crate::apport::TRINGLERIE, 1)),
        (5, 3, -1) => Some((CHEST, LOOT_TEMPLE)),
        (4..=6, 0..=5, -1..=3) => some(if r % 3 == 0 { MOSS } else { COBBLE }),
        _ => return None,
    })
}

/// G80 : le temple moussu de la generation 4, dresse comme le temple de la jungle de Minecraft (JungleTemplePiece) :
/// 12 cases sur 15, trois etages et une salle enfouie ; deux cordes tendues font tirer deux lanceurs caches sous la
/// tsuta, un coffre au bout du couloir ; trois leviers sur trois ishigaki sculptes menent, par leurs tringles, trois
/// poussoirs gluants : le plus loin de l'escalier, puis le plus proche, rabaisser le plus proche, puis le plus loin,
/// et un bloc du sol de la grande salle est tire, ouvrant la cache du second coffre. Les murs : 4 sur 10 de pierre,
/// le reste moussu. Cases : x de -6 a 5, y de -4 a 9, z de -7 a 7 (le devant, ses marches, au sud).
pub const JUNGLE_LO: [i32; 3] = [-6, -4, -7];
pub const JUNGLE_HI: [i32; 3] = [5, 9, 7];
/// Les trois leviers, du plus proche de l'escalier au plus loin.
pub const JUNGLE_LEVERS: [[i32; 3]; 3] = [[2, -2, -5], [3, -2, -5], [4, -2, -5]];
/// Le bloc du sol de la grande salle que tire l'enigme, et le coffre cache.
pub const JUNGLE_FLOOR: [i32; 3] = [2, 0, -1];
pub const JUNGLE_SECRET: [i32; 3] = [3, -3, -3];
/// Les deux lanceurs, et une case de chaque corde.
pub const JUNGLE_DISPENSERS: [[i32; 3]; 2] = [[-3, -2, 6], [3, -2, 4]];
pub const JUNGLE_WIRES: [[i32; 3]; 2] = [[-3, -3, -1], [1, -3, 4]];

fn jungle_grid(seed: u32) -> std::rc::Rc<Vec<Cell>> {
    thread_local! {
        static CACHE: std::cell::RefCell<Vec<(u32, std::rc::Rc<Vec<Cell>>)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    if let Some(g) = CACHE.with(|c| c.borrow().iter().find(|(s, _)| *s == seed).map(|(_, g)| g.clone())) {
        return g;
    }
    let g = std::rc::Rc::new(jungle_build(seed));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 8 {
            c.remove(0);
        }
        c.push((seed, g.clone()));
    });
    g
}

/// Le temple dans les coordonnees de la piece de Minecraft (x de 0 a 11, y de -4 a 9, z de 0 a 14 ; le nord
/// des blocs vers les z croissants), case par case, dans l'ordre ou elle les pose.
fn jungle_build(seed: u32) -> Vec<Cell> {
    use crate::apport::TRINGLERIE;
    use crate::signal::attach_index;
    const W: i32 = 12;
    const D: i32 = 15;
    let mut g: Vec<Cell> = vec![None; (W * 14 * D) as usize];
    let at = |x: i32, y: i32, z: i32| ((y + 4) * W * D + z * W + x) as usize;
    let stone = |x: i32, y: i32, z: i32| some(if hash(x, y, z, seed ^ 0x7E3B) % 10 < 4 { COBBLE } else { MOSS });
    let mut put = |x: i32, y: i32, z: i32, c: Cell| g[at(x, y, z)] = c;
    let mut boxes: Vec<([i32; 3], [i32; 3], bool)> = Vec::new();
    // (de, a, pierre) : pierre ou air, dans l'ordre.
    let b = |v: &mut Vec<_>, a: [i32; 3], z: [i32; 3]| v.push((a, z, true));
    let air = |v: &mut Vec<_>, a: [i32; 3], z: [i32; 3]| v.push((a, z, false));
    b(&mut boxes, [0, -4, 0], [11, 0, 14]);
    b(&mut boxes, [2, 1, 2], [9, 2, 2]);
    b(&mut boxes, [2, 1, 12], [9, 2, 12]);
    b(&mut boxes, [2, 1, 3], [2, 2, 11]);
    b(&mut boxes, [9, 1, 3], [9, 2, 11]);
    b(&mut boxes, [1, 3, 1], [10, 6, 1]);
    b(&mut boxes, [1, 3, 13], [10, 6, 13]);
    b(&mut boxes, [1, 3, 2], [1, 6, 12]);
    b(&mut boxes, [10, 3, 2], [10, 6, 12]);
    b(&mut boxes, [2, 3, 2], [9, 3, 12]);
    b(&mut boxes, [2, 6, 2], [9, 6, 12]);
    b(&mut boxes, [3, 7, 3], [8, 7, 11]);
    b(&mut boxes, [4, 8, 4], [7, 8, 10]);
    air(&mut boxes, [3, 1, 3], [8, 2, 11]);
    air(&mut boxes, [4, 3, 6], [7, 3, 9]);
    air(&mut boxes, [2, 4, 2], [9, 5, 12]);
    air(&mut boxes, [4, 6, 5], [7, 6, 9]);
    air(&mut boxes, [5, 7, 6], [6, 7, 8]);
    air(&mut boxes, [5, 1, 2], [6, 2, 2]);
    air(&mut boxes, [5, 2, 12], [6, 2, 12]);
    air(&mut boxes, [5, 5, 1], [6, 5, 1]);
    air(&mut boxes, [5, 5, 13], [6, 5, 13]);
    for p in [[1, 5, 5], [10, 5, 5], [1, 5, 9], [10, 5, 9]] {
        air(&mut boxes, p, p);
    }
    for z in [0, 14] {
        for x in [2, 4, 7, 9] {
            b(&mut boxes, [x, 4, z], [x, 5, z]);
        }
    }
    b(&mut boxes, [5, 6, 0], [6, 6, 0]);
    for x in [0, 11] {
        for z in (2..=12).step_by(2) {
            b(&mut boxes, [x, 4, z], [x, 5, z]);
        }
        b(&mut boxes, [x, 6, 5], [x, 6, 5]);
        b(&mut boxes, [x, 6, 9], [x, 6, 9]);
    }
    for (x, z) in [(2, 2), (9, 2), (2, 12), (9, 12)] {
        b(&mut boxes, [x, 7, z], [x, 9, z]);
    }
    for (x, z) in [(4, 4), (7, 4), (4, 10), (7, 10)] {
        b(&mut boxes, [x, 9, z], [x, 9, z]);
    }
    b(&mut boxes, [5, 9, 7], [6, 9, 7]);
    for (a, z, solid) in boxes.drain(..) {
        for y in a[1]..=z[1] {
            for zz in a[2]..=z[2] {
                for x in a[0]..=z[0] {
                    put(x, y, zz, if solid { stone(x, y, zz) } else { some(AIR) });
                }
            }
        }
    }
    // Les marches de muraille : la meta porte le cote haut (l'ordre de DIRS4 : est, ouest, sud, nord), et le nord
    // des blocs de la piece est vers ses z croissants.
    let (east, west, south, north) = (Some((COBBLE_STAIRS, 0)), Some((COBBLE_STAIRS, 1)), Some((COBBLE_STAIRS, 2)), Some((COBBLE_STAIRS, 3)));
    for (x, y, z) in [(5, 9, 6), (6, 9, 6), (4, 0, 0), (5, 0, 0), (6, 0, 0), (7, 0, 0), (4, 1, 8), (4, 2, 9), (4, 3, 10), (7, 1, 8), (7, 2, 9), (7, 3, 10)] {
        put(x, y, z, north);
    }
    put(5, 9, 8, south);
    put(6, 9, 8, south);
    let mut stones: Vec<([i32; 3], [i32; 3])> = vec![([4, 1, 9], [4, 1, 9]), ([7, 1, 9], [7, 1, 9]), ([4, 1, 10], [7, 2, 10]), ([5, 4, 5], [6, 4, 5])];
    let fill = |put: &mut dyn FnMut(i32, i32, i32, Cell), v: &mut Vec<([i32; 3], [i32; 3])>| {
        for (a, z) in v.drain(..) {
            for y in a[1]..=z[1] {
                for zz in a[2]..=z[2] {
                    for x in a[0]..=z[0] {
                        put(x, y, zz, stone(x, y, zz));
                    }
                }
            }
        }
    };
    let clear = |put: &mut dyn FnMut(i32, i32, i32, Cell), a: [i32; 3], z: [i32; 3]| {
        for y in a[1]..=z[1] {
            for zz in a[2]..=z[2] {
                for x in a[0]..=z[0] {
                    put(x, y, zz, some(AIR));
                }
            }
        }
    };
    fill(&mut put, &mut stones);
    put(4, 4, 5, east);
    put(7, 4, 5, west);
    // L'escalier qui descend a la salle enfouie.
    for i in 0..4 {
        put(5, -i, 6 + i, south);
        put(6, -i, 6 + i, south);
        clear(&mut put, [5, -i, 7 + i], [6, -i, 9 + i]);
    }
    clear(&mut put, [1, -3, 12], [10, -1, 13]);
    clear(&mut put, [1, -3, 1], [3, -1, 13]);
    clear(&mut put, [1, -3, 1], [9, -1, 5]);
    for z in (1..=13).step_by(2) {
        stones.push(([1, -3, z], [1, -2, z]));
    }
    for z in (2..=12).step_by(2) {
        stones.push(([1, -1, z], [3, -1, z]));
    }
    stones.extend([([2, -2, 1], [5, -2, 1]), ([7, -2, 1], [9, -2, 1]), ([6, -3, 1], [6, -3, 1]), ([6, -1, 1], [6, -1, 1])]);
    fill(&mut put, &mut stones);
    // Les supports d'accroche : (vers le support) ; ATTACH : sol, est, ouest, sud, nord, plafond.
    let hook = |to: [i32; 3]| Some((HOOK, attach_index(to) << 1));
    let (to_e, to_w, to_s, to_n) = ([1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]);
    // Le premier piege : la corde en travers du couloir, la tringlerie jusqu'au lanceur du bout.
    put(1, -3, 8, hook(to_w));
    put(4, -3, 8, hook(to_e));
    put(2, -3, 8, some(TRIPWIRE));
    put(3, -3, 8, some(TRIPWIRE));
    for z in 1..=7 {
        put(5, -3, z, some(TRINGLERIE));
    }
    put(4, -3, 1, some(TRINGLERIE));
    put(3, -3, 1, some(TRINGLERIE));
    // Le lanceur regarde le couloir (le nord de la piece) ; la tsuta le cache (sa face au sud).
    put(3, -2, 1, Some((DISPENSER, 5)));
    put(3, -2, 2, Some((crate::blocks::TSUTA, 1 << 2)));
    // Le second piege, devant le coffre.
    put(7, -3, 1, hook(to_s));
    put(7, -3, 5, hook(to_n));
    for z in 2..=4 {
        put(7, -3, z, some(TRIPWIRE));
    }
    put(8, -3, 6, some(TRINGLERIE));
    put(9, -3, 6, some(TRINGLERIE));
    put(9, -3, 5, some(TRINGLERIE));
    put(9, -3, 4, some(MOSS));
    put(9, -2, 4, some(TRINGLERIE));
    put(9, -2, 3, Some((DISPENSER, 1)));
    put(8, -1, 3, Some((crate::blocks::TSUTA, 1)));
    put(8, -2, 3, Some((crate::blocks::TSUTA, 1)));
    put(8, -3, 3, Some((CHEST, LOOT_TEMPLE)));
    for (x, y, z) in [(9, -3, 2), (8, -3, 1), (4, -3, 5), (5, -2, 5), (5, -1, 5), (6, -3, 5), (7, -2, 5), (7, -1, 5), (8, -3, 5)] {
        put(x, y, z, some(MOSS));
    }
    stones.push(([9, -1, 1], [9, -1, 5]));
    fill(&mut put, &mut stones);
    // L'enigme : la salle des poussoirs, les trois ishigaki sculptes et leurs leviers (accroches au sud).
    clear(&mut put, [8, -3, 8], [10, -1, 10]);
    let chiseled = crate::ishi::block(crate::ishi::ISHIGAKI_SCULPTE);
    for x in 8..=10 {
        put(x, -2, 11, some(chiseled));
        put(x, -2, 12, Some((LEVER, attach_index(to_s) << 1)));
    }
    stones.extend([([8, -3, 8], [8, -3, 10]), ([10, -3, 8], [10, -3, 10])]);
    fill(&mut put, &mut stones);
    put(10, -2, 9, some(MOSS));
    put(8, -2, 9, some(TRINGLERIE));
    put(8, -2, 10, some(TRINGLERIE));
    put(10, -1, 9, some(TRINGLERIE));
    // Poussoirs gluants : vers le haut, et deux vers l'ouest (DIRS6 : est, ouest, haut, bas, sud, nord).
    put(9, -2, 8, Some((STICKY_PISTON, 2)));
    put(10, -2, 8, Some((STICKY_PISTON, 1)));
    put(10, -1, 8, Some((STICKY_PISTON, 1)));
    put(10, -2, 10, some(TRINGLERIE));
    put(9, -3, 10, Some((CHEST, LOOT_TEMPLE)));
    g
}

/// G80 : une case du temple moussu de la generation 4 (le devant au sud : z de la piece = 7 - dz).
fn jungle(dx: i32, dy: i32, dz: i32, seed: u32) -> Cell {
    let (x, z) = (dx + 6, 7 - dz);
    if !(0..12).contains(&x) || !(0..15).contains(&z) || !(-4..=9).contains(&dy) {
        return None;
    }
    jungle_grid(seed)[((dy + 4) * 12 * 15 + z * 12 + x) as usize]
}

/// Torii d'obsidienne effondre : un cadre incomplet, des eclats au sol, un coffre ; enfoui dessous, du gravier a
/// fouiller (les ruines enfouies de Minecraft, D16i), un sur vingt-trois de la table rare.
fn ruin(dx: i32, dy: i32, dz: i32, r: u32) -> Cell {
    if dy < 0 {
        let table = if r % 23 == 2 { crate::hakkutsu::TRAIL_RARE } else { crate::hakkutsu::TRAIL };
        return (r % 4 == 1).then_some((crate::hakkutsu::HORI_JARI, crate::hakkutsu::meta(table)));
    }
    if dz == 0 && (-1..=2).contains(&dx) && (0..=4).contains(&dy) {
        let frame = dx == -1 || dx == 2 || dy == 0 || dy == 4;
        // Il manque toujours des blocs : jamais un cadre complet.
        let missing = r % 4 == 0 || (dx == 2 && dy == 3);
        return if frame && !missing { some(OBSIDIAN) } else if dy > 0 { some(AIR) } else { None };
    }
    match (dx, dy, dz) {
        (3, 1, 1) => Some((CHEST, LOOT_RUIN)),
        (-2, 1, 1) | (1, 1, -1) if r % 2 == 0 => some(OBSIDIAN),
        (-3..=4, 0, -2..=2) if r % 3 != 0 => some(if r % 2 == 0 { COBBLE } else { MOSS }),
        _ => None,
    }
}

/// Inscrit dans le chunk (cx, cz) la part qui lui revient de la structure de sa region.
/// `hs` : hauteur du sol de chaque colonne du chunk.
/// Un bloc d'ouvrage pose la ou etait la mer garde son eau s'il le peut (voir `mizu`), comme les pieces de
/// Minecraft posees dans l'eau.
fn soak(c: &mut Chunk, i: usize, drowned: bool) {
    if drowned && crate::mizu::holds(c.b[i], c.m[i]) {
        c.set_wet_i(i, true);
    }
}

pub fn build(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    if seed.deep() {
        return build_deep(c, seed, cx, cz, hs);
    }
    let (x0, z0) = (cx * 16, cz * 16);
    let Some(s) = site(seed, x0.div_euclid(REGION), z0.div_euclid(REGION)) else { return };
    // Rien a faire si la structure est trop loin de ce chunk.
    if (s.x - x0 - 8).abs() > 48 || (s.z - z0 - 8).abs() > 48 {
        return;
    }
    let lots = if s.kind == Kind::Village { lots(seed, &s) } else { Vec::new() };
    let sandy = column(seed, s.x, s.z).1 == Biome::Desert;
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
            let (dx, dz) = (x - s.x, z - s.z);
            let r = hash(x, 23, z, s.seed);
            // Pose une piece : `base` est son niveau de sol, `f` la decrit. Sous la piece, on comble
            // jusqu'au terrain pour qu'elle ne flotte pas ; au-dessus, ce que la piece laisse intact reste.
            let put = |c: &mut Chunk, base: i32, lo: i32, hi: i32, solid: bool, f: &dyn Fn(i32) -> Cell| {
                if solid {
                    for y in (h + 1).max(1)..base {
                        c.set(lx, y as usize, lz, COBBLE);
                    }
                }
                for dy in lo..=hi {
                    let y = base + dy;
                    if y < 2 || y >= H as i32 - 1 {
                        continue;
                    }
                    if let Some((b, m)) = f(dy) {
                        let i = idx(lx, y as usize, lz);
                        let drowned = c.b[i] == WATER && c.m[i] == 0;
                        c.b[i] = b;
                        c.m[i] = m;
                        soak(c, i, drowned);
                    }
                }
            };
            match s.kind {
                Kind::Village => {
                    if dx.abs().max(dz.abs()) <= 2 {
                        put(c, s.y, -3, 3, dx.abs().max(dz.abs()) <= 1 || (dx, dz) == (2, 0), &|dy| well(dx, dy, dz));
                        continue;
                    }
                    let mut built = false;
                    for (lot, bx, bz, by) in &lots {
                        let (ex, ez) = (x - bx, z - bz);
                        if ex.abs().max(ez.abs()) > 4 {
                            continue;
                        }
                        let foot = ex.abs().max(ez.abs()) <= 3;
                        match lot {
                            Lot::House(v) => put(c, *by, 0, 6, foot, &|dy| house(ex, dy, ez, *v, LOG, LOOT_HOUSE)),
                            Lot::Farm(crop) => put(c, *by, 0, 3, foot, &|dy| farm(ex, dy, ez, *crop, r)),
                        }
                        built = true;
                    }
                    if built || h <= seed.sea() {
                        continue;
                    }
                    // Chemins de gravier : une allee devant chaque rangee de maisons, une traverse, des lanternes.
                    let row = [-18, -4, 10].iter().any(|rz| (dz == *rz || dz == rz - 1) && dx.abs() <= 21);
                    let cross = (dx == 7 || dx == 8) && (-21..=11).contains(&dz);
                    let lamp = dx == 10 && [-17, -3, 11].contains(&dz);
                    let top = c.get(lx, h as usize, lz);
                    if lamp {
                        put(c, h, 1, 3, false, &|dy| some(if dy == 3 { TORCH } else { LOG }));
                    } else if dz == -22 && (4..=11).contains(&dx) {
                        // Torii a l'entree du village.
                        put(c, h, 1, 5, false, &|dy| torii(dx - 7, dy));
                    } else if (row || cross) && matches!(top, GRASS | DIRT | SNOW | SAND) {
                        c.set(lx, h as usize, lz, GRAVEL);
                        for dy in 1..=2 {
                            if matches!(c.get(lx, (h + dy) as usize, lz), TALLGRASS | BAMBOO | TEA) || crate::flowers::small(c.get(lx, (h + dy) as usize, lz)) || crate::flowers::any(c.get(lx, (h + dy) as usize, lz)) {
                                c.set(lx, (h + dy) as usize, lz, AIR);
                            }
                        }
                    }
                }
                Kind::Shrine => {
                    let foot = dx.abs().max(dz.abs()) <= 4;
                    if dx.abs() <= 4 && (-10..=4).contains(&dz) {
                        put(c, if foot { s.y } else { h.min(s.y + 1).max(s.y - 1) }, 0, 6, foot, &|dy| shrine(dx, dy, dz));
                    }
                }
                Kind::Kofun => {
                    if dx.abs().max(dz.abs()) <= 7 {
                        put(c, s.y, -2, 5, dx * dx + dz * dz <= 49, &|dy| kofun(dx, dy, dz, sandy, s.seed, false));
                    }
                }
                Kind::Temple => {
                    if dx.abs() <= 3 && dz.abs() <= 8 {
                        put(c, s.y, 0, 5, true, &|dy| temple(dx, dy, dz, hash(x, dy, z, s.seed), false));
                    }
                }
                // La generation 1 n'en a pas.
                Kind::Hut | Kind::Kamakura | Kind::Yagura | Kind::Camp | Kind::Yashiki | Kind::Jingu | Kind::Ryugu | Kind::Kurayami | Kind::Dojo | Kind::Epave | Kind::Wako | Kind::Minasoko | Kind::Shukuba | Kind::Kozan => {}
                Kind::Ruin => {
                    if (-3..=4).contains(&dx) && dz.abs() <= 2 {
                        put(c, h, -2, 4, false, &|dy| ruin(dx, dy, dz, hash(x, dy, z, s.seed)));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Generation 2 (E5) : les ensembles de `haichi`, le village assemble par pieces, et le terrain qui epouse les ouvrages.

use crate::haichi::{self, Conn, Placed, Plan, Pool, Template, EMPTY, NO_POOL};

const N: [i32; 3] = [0, 0, -1];
const S: [i32; 3] = [0, 0, 1];
const E: [i32; 3] = [1, 0, 0];
const W: [i32; 3] = [-1, 0, 0];
/// Les noms des connecteurs : une rue, un batiment.
const STREET: u8 = 0;
const BUILDING: u8 = 1;
const NONE: u8 = 0xFF;
/// Les reservoirs du village.
const POOL_STREETS: u8 = 1;
const POOL_ENDS: u8 = 2;
const POOL_HOMES: u8 = 3;
const POOL_NOTHING: u8 = 4;

const fn entry(at: [i32; 3], name: u8) -> Conn {
    Conn { at, dir: N, name, target: NONE, pool: NO_POOL }
}
const fn exit(at: [i32; 3], dir: [i32; 3]) -> Conn {
    Conn { at, dir, name: NONE, target: STREET, pool: POOL_STREETS }
}
const fn side(at: [i32; 3], dir: [i32; 3]) -> Conn {
    Conn { at, dir, name: NONE, target: BUILDING, pool: POOL_HOMES }
}
const fn piece(lo: [i32; 3], hi: [i32; 3], conns: &'static [Conn], rigid: bool) -> Template {
    Template { lo, hi, conns, rigid, beard: rigid }
}

/// Les genres de pieces (indices de `PIECES`).
pub const P_CENTER: u16 = 0;
pub const P_STRAIGHT: u16 = 1;
pub const P_SHORT: u16 = 2;
pub const P_LEFT: u16 = 3;
pub const P_RIGHT: u16 = 4;
pub const P_CROSS: u16 = 5;
pub const P_TEE: u16 = 6;
pub const P_END: u16 = 7;
pub const P_GATE: u16 = 8;
pub const P_HOUSE: u16 = 9;
pub const P_FARM: u16 = 10;
pub const P_LAMP: u16 = 11;
pub const P_SHRINE: u16 = 12;
pub const P_KOFUN: u16 = 13;
pub const P_TEMPLE: u16 = 14;
pub const P_RUIN: u16 = 15;
pub const P_HUT: u16 = 16;
pub const P_KAMAKURA: u16 = 17;
pub const P_YAGURA: u16 = 18;
pub const P_ORI: u16 = 19;
pub const P_KAGO: u16 = 20;
pub const P_JINMAKU: u16 = 21;
pub const P_MAKIWARA: u16 = 22;
pub const P_TAKIGI: u16 = 23;
pub const P_CAMP: u16 = 24;
pub const P_YASHIKI: u16 = 25;
pub const P_JINGU: u16 = 26;
pub const P_RYUGU: u16 = 27;
pub const P_KURAYAMI: u16 = 28;
pub const P_DOJO: u16 = 29;
pub const P_EPAVE: u16 = 30;
pub const P_WAKO: u16 = 31;
pub const P_UMI: u16 = 32;
pub const P_UMI_BIG: u16 = 33;
pub const P_SHUKUBA: u16 = 34;
pub const P_KOZAN: u16 = 35;
/// G80 : le temple moussu de la generation 4 (celui de Minecraft).
pub const P_JUNGLE: u16 = 36;
/// G92 : les pieces du campement de la generation 4 (`nojuku`) : une tente ou un campement (son gabarit dans les bits
/// bas de sa graine, la sorte du campement dans sa profondeur), et le pied d'un arbre (son reservoir dans sa
/// profondeur).
pub const P_NOJUKU: u16 = 37;
pub const P_NOJUKU_TREE: u16 = 38;
/// G93 : une piece des ruines des pistes de la generation 4 (`shukuba::assemble`) : son gabarit dans les bits bas de sa
/// graine.
pub const P_ISEKI: u16 = 39;
/// G94 : une piece de la cite de Kurayami de la generation 4 (`kodai::assemble`) : son gabarit dans les bits bas de sa
/// graine.
pub const P_KODAI: u16 = 40;
/// G95 : une piece du dōjō des épreuves de la generation 4 (`dojo::assemble`) : son gabarit dans les bits bas de sa
/// graine.
pub const P_DOJO4: u16 = 41;

/// Les pieces : la place du puits et ses quatre rues ; les rues (droite, courte, a gauche, a droite, carrefour, en T),
/// leurs bouts (un cul-de-sac, un torii) ; maisons, champs et lanternes au bord des rues ; puis les ouvrages d'une
/// seule piece.
pub static PIECES: [Template; 42] = [
    piece([-4, -3, -4], [4, 3, 4], &[exit([0, 0, -4], N), exit([0, 0, 4], S), exit([4, 0, 0], E), exit([-4, 0, 0], W)], true),
    piece([-1, 0, 0], [1, 2, 8], &[entry([0, 0, 0], STREET), exit([0, 0, 8], S), side([1, 0, 2], E), side([1, 0, 6], E), side([-1, 0, 2], W), side([-1, 0, 6], W)], false),
    piece([-1, 0, 0], [1, 2, 4], &[entry([0, 0, 0], STREET), exit([0, 0, 4], S), side([1, 0, 2], E), side([-1, 0, 2], W)], false),
    piece([-1, 0, 0], [1, 2, 2], &[entry([0, 0, 0], STREET), exit([-1, 0, 1], W), side([1, 0, 1], E), side([0, 0, 2], S)], false),
    piece([-1, 0, 0], [1, 2, 2], &[entry([0, 0, 0], STREET), exit([1, 0, 1], E), side([-1, 0, 1], W), side([0, 0, 2], S)], false),
    piece([-1, 0, 0], [1, 2, 2], &[entry([0, 0, 0], STREET), exit([-1, 0, 1], W), exit([1, 0, 1], E), exit([0, 0, 2], S)], false),
    piece([-1, 0, 0], [1, 2, 2], &[entry([0, 0, 0], STREET), exit([-1, 0, 1], W), exit([1, 0, 1], E), side([0, 0, 2], S)], false),
    piece([-1, 0, 0], [1, 2, 0], &[entry([0, 0, 0], STREET)], false),
    piece([-3, 0, 0], [3, 5, 0], &[entry([0, 0, 0], STREET)], true),
    piece([-4, 0, -4], [4, 8, 4], &[entry([0, 0, -4], BUILDING)], true),
    piece([-3, 0, -3], [3, 3, 3], &[entry([0, 0, -3], BUILDING)], true),
    piece([0, 0, 0], [0, 3, 0], &[entry([0, 0, 0], BUILDING)], true),
    piece([-4, 0, -10], [4, 6, 4], &[], true),
    piece([-7, -2, -7], [7, 5, 7], &[], true),
    piece([-3, 0, -8], [6, 5, 8], &[], true),
    Template { lo: [-6, -3, -6], hi: [7, 9, 6], conns: &[], rigid: true, beard: false },
    Template { lo: [-3, -6, -4], hi: [3, 5, 4], conns: &[], rigid: true, beard: false },
    piece([-4, -38, -5], [4, 5, 7], &[], true),
    piece([-4, 0, -4], [4, 21, 4], &[], true),
    piece([-2, 0, -2], [2, 5, 2], &[], true),
    piece([-2, 0, -2], [2, 3, 2], &[], true),
    piece([-3, 0, -3], [3, 3, 3], &[], true),
    piece([-2, 0, -1], [2, 2, 1], &[], true),
    piece([-2, 0, -1], [2, 2, 1], &[], true),
    piece([-6, 0, -6], [6, 4, 6], &[], true),
    Template { lo: [-1, -12, -1], hi: [YASHIKI_MAX * 8 + 1, 24, YASHIKI_MAX * 8 + 1], conns: &[], rigid: true, beard: false },
    Template { lo: [0, 0, 0], hi: [crate::jingu::G * crate::jingu::S, 11, crate::jingu::G * crate::jingu::S], conns: &[], rigid: true, beard: false },
    Template { lo: [-29, 0, -29], hi: [28, 22, 28], conns: &[], rigid: true, beard: false },
    Template { lo: [-40, 0, -40], hi: [39, crate::kurayami::HEIGHT, 39], conns: &[], rigid: true, beard: false },
    Template { lo: [0, 0, 0], hi: [crate::shiren::SIZE - 1, crate::shiren::HEIGHT, crate::shiren::SIZE - 1], conns: &[], rigid: true, beard: false },
    Template { lo: crate::nanpa::LO, hi: crate::nanpa::HI, conns: &[], rigid: true, beard: false },
    Template { lo: [0, 0, 0], hi: [0, 0, 0], conns: &[], rigid: true, beard: false },
    Template { lo: crate::minasoko::SMALL_LO, hi: crate::minasoko::SMALL_HI, conns: &[], rigid: true, beard: false },
    Template { lo: crate::minasoko::BIG_LO, hi: crate::minasoko::BIG_HI, conns: &[], rigid: true, beard: false },
    Template { lo: crate::shukuba::LO, hi: crate::shukuba::HI, conns: &[], rigid: true, beard: false },
    Template { lo: [-96, 0, -96], hi: [112, 0, 112], conns: &[], rigid: true, beard: false },
    Template { lo: JUNGLE_LO, hi: JUNGLE_HI, conns: &[], rigid: true, beard: false },
    Template { lo: [0, 0, 0], hi: [22, 14, 22], conns: &[], rigid: true, beard: true },
    Template { lo: [0, 0, 0], hi: [0, 0, 0], conns: &[], rigid: false, beard: false },
    Template { lo: [0, 0, 0], hi: [14, 14, 14], conns: &[], rigid: true, beard: false },
    Template { lo: [0, 0, 0], hi: [40, 30, 40], conns: &[], rigid: true, beard: false },
    Template { lo: [0, 0, 0], hi: [40, 40, 40], conns: &[], rigid: true, beard: false },
];

static POOLS: [Pool; 5] = [
    Pool { entries: &[(P_CENTER, 1)], fallback: None },
    Pool { entries: &[(P_STRAIGHT, 6), (P_SHORT, 2), (P_LEFT, 2), (P_RIGHT, 2), (P_CROSS, 2), (P_TEE, 2)], fallback: Some(POOL_ENDS) },
    Pool { entries: &[(P_END, 3), (P_GATE, 1)], fallback: None },
    Pool { entries: &[(P_HOUSE, 6), (P_FARM, 3), (P_LAMP, 1), (EMPTY, 4)], fallback: Some(POOL_NOTHING) },
    Pool { entries: &[(EMPTY, 1)], fallback: None },
];

pub static VILLAGE_PLAN: Plan = Plan { templates: &PIECES, pools: &POOLS, flat: true };
/// Profondeur et rayon de l'assemblage d'un village (size 6, max_distance_from_center 80).
pub const VILLAGE_DEPTH: u8 = 6;
pub const VILLAGE_REACH: i32 = 80;

/// Le style d'un village, selon le pays de sa place (les villages des plaines, du desert, de la savane, de la neige et
/// de la taiga de Minecraft).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// Les minka des plaines : poteaux de hinoki, toits de tuiles.
    Plains,
    /// Les dunes de Tottori : maisons de gres a toit plat, rues de gres.
    Desert,
    /// Les eleveurs d'Aso : bois de matsu, toits de chaume.
    Savanna,
    /// Les gassho-zukuri de Shirakawa-go : grands toits de chaume en mains jointes.
    Snowy,
    /// Les bucherons de Kiso : sugi, toits lestes de pierres.
    Taiga,
}

impl Style {
    pub fn of(p: crate::pays::Pays) -> Style {
        use crate::pays::Pays::*;
        match p {
            Desert => Style::Desert,
            Savanna | SavannaPlateau | WindsweptSavanna => Style::Savanna,
            SnowyPlains | SnowyTaiga | IceSpikes => Style::Snowy,
            Taiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga => Style::Taiga,
            _ => Style::Plains,
        }
    }

    /// G76 : le bois du style (barrieres et portillons des enclos).
    pub fn wood(self) -> crate::woods::Essence {
        use crate::woods as w;
        match self {
            Style::Plains => w::HINOKI,
            Style::Desert | Style::Savanna => w::MATSU,
            Style::Snowy | Style::Taiga => w::SUGI,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Style::Plains => "Village des plaines",
            Style::Desert => "Village des dunes de Tottori",
            Style::Savanna => "Village d'éleveurs d'Aso",
            Style::Snowy => "Village de gasshō-zukuri",
            Style::Taiga => "Village de bûcherons de Kiso",
        }
    }

    /// Les materiaux : poteaux, murs, plancher, toit, pierre, rue, porte.
    pub fn palette(self) -> Palette {
        use crate::woods::{self as w, id};
        let sagan = crate::ishi::block(crate::ishi::SAGAN);
        let lisse = crate::ishi::block(crate::ishi::SAGAN_LISSE);
        match self {
            Style::Plains => Palette { post: LOG, wall: PLANKS, floor: PLANKS, roof: BRICK, stone: COBBLE, path: GRAVEL, door: DOOR },
            Style::Desert => Palette { post: crate::ishi::block(crate::ishi::SAGAN_TAILLE), wall: sagan, floor: lisse, roof: lisse, stone: sagan, path: lisse, door: id(w::DOOR, w::MATSU) },
            Style::Savanna => Palette { post: id(w::LOG, w::MATSU), wall: id(w::PLANKS, w::MATSU), floor: id(w::PLANKS, w::MATSU), roof: WARA, stone: COBBLE, path: GRAVEL, door: id(w::DOOR, w::MATSU) },
            Style::Snowy => Palette { post: id(w::LOG, w::SUGI), wall: PLANKS, floor: id(w::PLANKS, w::SUGI), roof: WARA, stone: COBBLE, path: GRAVEL, door: id(w::DOOR, w::SUGI) },
            Style::Taiga => Palette { post: id(w::LOG, w::SUGI), wall: id(w::PLANKS, w::SUGI), floor: id(w::PLANKS, w::SUGI), roof: MOSS, stone: COBBLE, path: GRAVEL, door: id(w::DOOR, w::SUGI) },
        }
    }
}

/// Les materiaux d'un style de village.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub post: B,
    pub wall: B,
    pub floor: B,
    pub roof: B,
    pub stone: B,
    pub path: B,
    pub door: B,
}

impl Palette {
    /// Un bloc du modele des plaines, dans ce style.
    fn swap(&self, c: Cell, dy: i32) -> Cell {
        c.map(|(b, m)| {
            let b = match b {
                LOG => self.post,
                PLANKS if dy == 0 => self.floor,
                PLANKS => self.wall,
                BRICK => self.roof,
                COBBLE => self.stone,
                GRAVEL => self.path,
                DOOR => self.door,
                b => b,
            };
            (b, m)
        })
    }
}

/// Une maison de village dans son style : la minka des plaines aux materiaux du style ; au desert, un toit plat a
/// creneaux sans avant-toit ; a la neige, le grand toit de chaume en mains jointes (le faite suit l'axe des z).
fn styled_house(dx: i32, dy: i32, dz: i32, variant: u8, style: Style) -> Cell {
    let pal = style.palette();
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    match style {
        Style::Desert if dy >= 4 || m == 4 => {
            return match dy {
                4 if m <= 3 => some(pal.roof),
                5 if m == 3 && (dx + dz) % 2 == 0 => some(pal.wall),
                1..=3 if m == 4 => some(AIR),
                _ => None,
            };
        }
        Style::Snowy if dy >= 4 => {
            let ridge = 8 - ax;
            return if ax <= 4 && az <= 4 && dy == ridge {
                some(pal.roof)
            } else if az == 3 && ax <= 3 && dy < ridge {
                some(pal.wall)
            } else if ax <= 4 && az <= 4 && dy < ridge {
                some(AIR)
            } else {
                None
            };
        }
        _ => {}
    }
    pal.swap(house(dx, dy, dz, variant, LOG, LOOT_HOUSE), dy)
}

/// G76 : ce que porte une parcelle de maison d'un village de la generation 4, tire avec les poids des pools « houses »
/// de Minecraft pour chaque style : petites maisons (un futon), maisons moyennes (deux), grande maison des plaines
/// (quatre, sur deux niveaux), ateliers des metiers (sans futon : on y travaille, on n'y dort pas), ecuries des plaines
/// et enclos a betes. Les champs et les places vides restent leurs propres pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lodge {
    Small,
    Medium,
    Big,
    /// L'atelier d'un metier (`trade::ARMORER`...). Le boucher et le berger travaillent dans un enclos abrite.
    Work(crate::trade::Metier),
    Stable,
    Pen,
}

impl Lodge {
    /// Les futons du logis : un par habitant.
    pub fn futons(self) -> usize {
        match self {
            Lodge::Small => 1,
            Lodge::Medium => 2,
            Lodge::Big => 4,
            _ => 0,
        }
    }
}

/// Le genre d'une parcelle de maison, de la graine de sa piece.
pub fn lodge(style: Style, seed: u32) -> Lodge {
    use crate::trade::*;
    use Lodge::*;
    const KINDS: [Lodge; 17] = [Small, Medium, Big, Work(BUTCHER), Work(TOOLSMITH), Work(FLETCHER), Work(SHEPHERD), Work(ARMORER), Work(FISHERMAN), Work(LEATHERWORKER), Work(CARTOGRAPHER), Work(LIBRARIAN), Work(MASON), Work(WEAPONSMITH), Work(CLERIC), Stable, Pen];
    // Les poids des pools « houses » de Minecraft, style par style, dans l'ordre de KINDS.
    let w: [u32; 17] = match style {
        Style::Plains => [16, 4, 2, 4, 2, 2, 2, 2, 2, 2, 1, 6, 2, 2, 4, 4, 7],
        Style::Savanna => [16, 4, 0, 4, 2, 2, 7, 1, 3, 2, 2, 2, 2, 4, 5, 0, 6],
        Style::Snowy => [17, 6, 0, 4, 2, 2, 3, 2, 2, 2, 2, 2, 4, 2, 2, 0, 4],
        Style::Taiga => [20, 8, 0, 2, 2, 2, 2, 2, 3, 2, 2, 2, 2, 4, 2, 0, 2],
        Style::Desert => [15, 4, 0, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 4, 0, 4],
    };
    let mut roll = hash(seed as i32, 76, (seed >> 16) as i32, 0x10D6) % w.iter().sum::<u32>();
    for (k, wt) in KINDS.iter().zip(w) {
        if roll < wt {
            return *k;
        }
        roll -= wt;
    }
    Small
}

/// Les betes de la generation : un tirage du pool « animals » d'un enclos (vache 7, cochon 7, cheval 5, mouton 2,
/// rien 5), de celui du boucher (vache 3, cochon 3, mouton 2) et des chats (un chat 10 fois sur 13).
fn pen_animal(r: u32) -> Option<crate::mobs::Espece> {
    use crate::mobs::*;
    match r % 26 {
        0..=6 => Some(COW),
        7..=13 => Some(PIG),
        14..=18 => Some(UMA),
        19..=20 => Some(SHEEP),
        _ => None,
    }
}

fn butcher_animal(r: u32) -> crate::mobs::Espece {
    use crate::mobs::*;
    [COW, COW, COW, PIG, PIG, PIG, SHEEP, SHEEP][(r % 8) as usize]
}

fn village_cat(r: u32) -> Option<crate::mobs::Espece> {
    (r % 13 < 10).then_some(crate::mobs::NEKO)
}

/// Les betes d'une parcelle de maison (en coordonnees de la piece) : celles des enclos, de l'ecurie, du boucher, du
/// berger, et les chats des maisons.
pub fn lodge_animals(style: Style, seed: u32) -> Vec<([i32; 3], crate::mobs::Espece)> {
    let r = |k: i32| hash(k, 77, 0, seed);
    let mut out = Vec::new();
    let mut put = |at: [i32; 3], kind: Option<crate::mobs::Espece>| {
        if let Some(k) = kind {
            out.push((at, k));
        }
    };
    match lodge(style, seed) {
        Lodge::Pen => {
            for (k, at) in [[-2, 1, -1], [2, 1, 1], [0, 1, 2]].into_iter().enumerate().take(1 + (seed % 3) as usize) {
                put(at, pen_animal(r(k as i32)));
            }
        }
        Lodge::Stable => {
            put([-2, 1, 2], pen_animal(r(0)));
            put([2, 1, 2], pen_animal(r(1)));
            put([-2, 1, -2], village_cat(r(2)));
            put([2, 1, -2], village_cat(r(3)));
        }
        Lodge::Work(crate::trade::BUTCHER) => put([2, 1, 1], Some(butcher_animal(r(0)))),
        Lodge::Work(crate::trade::SHEPHERD) => put([2, 1, 1], Some(crate::mobs::SHEEP)),
        Lodge::Work(crate::trade::FISHERMAN | crate::trade::LIBRARIAN) => put([0, 1, 0], village_cat(r(0))),
        Lodge::Small if seed % 8 == 0 => put([0, 1, 0], village_cat(r(0))),
        _ => {}
    }
    out
}

/// Une maison de 9 x 9 (moyenne, ou grande sur deux niveaux), aux materiaux des plaines que `Palette::swap` change :
/// murs pleins au bord de la piece, fusuma au nord vers la rue, futons pres du milieu (le villageois apparait a un bloc
/// et demi du chevet), coffre, lanternes ; le toit du style.
fn wide_house(dx: i32, dy: i32, dz: i32, two: bool, style: Style) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    let top = if two { 7 } else { 4 };
    let futon = |dz: i32| if dz == 0 { Some((BED, bed_meta(2, false))) } else { Some((BED, bed_meta(2, true))) };
    if dy >= top {
        return match style {
            Style::Desert => match dy - top {
                0 if m <= 4 => some(BRICK),
                1 if m == 4 && (dx + dz) % 2 == 0 => some(PLANKS),
                _ => None,
            },
            Style::Snowy => {
                let ridge = top + 4 - ax;
                if dy == ridge {
                    some(BRICK)
                } else if dy < ridge && az == 4 {
                    some(PLANKS)
                } else if dy < ridge {
                    some(AIR)
                } else {
                    None
                }
            }
            _ => match dy - top {
                0 if m <= 4 => some(BRICK),
                1 if m <= 3 => some(BRICK),
                2 if m <= 1 => some(BRICK),
                _ => None,
            },
        };
    }
    if dy == 0 {
        return (m <= 4).then(|| (PLANKS, 0));
    }
    if m == 4 {
        let story = if dy >= 4 { dy - 4 } else { dy };
        return if ax == 4 && az == 4 {
            some(LOG)
        } else if dx == 0 && dz == -4 && (1..=2).contains(&dy) {
            Some((DOOR, 2 << DOOR_FACING | if dy == 2 { DOOR_UPPER } else { 0 }))
        } else if story == 2 && (dx == 0 || dz == 0 || ax == 2 || az == 2) && !(dz == -4 && dx == 0) {
            some(GLASS)
        } else {
            some(PLANKS)
        };
    }
    // L'etage de la grande maison : un plancher, ouvert sur l'echelle.
    if two && dy == 4 {
        return if (dx, dz) == (3, 3) { Some((ROPE_LADDER, crate::signal::attach_index([1, 0, 0]) << 1)) } else { some(PLANKS) };
    }
    if two && (1..=3).contains(&dy) && (dx, dz) == (3, 3) {
        return Some((ROPE_LADDER, crate::signal::attach_index([1, 0, 0]) << 1));
    }
    let floor = if two && dy > 4 { 5 } else { 1 };
    match (dx, dy - floor + 1, dz) {
        (2 | -2, 1, 0 | 1) => futon(dz),
        (-3, 1, 3) => Some((CHEST, LOOT_HOUSE)),
        (-3, 1, -3) | (3, 1, -3) => some(TORCH),
        _ => some(AIR),
    }
}

/// Un enclos de 9 x 9 : barriere du bois du style, portillon vers la rue, abreuvoir et botte de paille ; l'ecurie a un
/// toit sur sa moitie nord ; le boucher et le berger ont leur poste sous un auvent, dans un coin.
fn pen(dx: i32, dy: i32, dz: i32, lodge: Lodge, style: Style, top: B) -> Cell {
    use crate::woods::{fence, gate};
    let wood = style.wood();
    let pal = style.palette();
    let m = dx.abs().max(dz.abs());
    let job = match lodge {
        Lodge::Work(p) => crate::trade::job_site(p),
        _ => None,
    };
    match dy {
        0 if (dx, dz) == (2, 3) || (dx, dz) == (3, 3) => some(WATER),
        0 if m == 4 || ((1..=3).contains(&dx) && (2..=3).contains(&dz)) => some(pal.stone),
        0 if m <= 4 => some(top),
        1 if dx == 0 && dz == -4 => Some((gate(wood), 2 << DOOR_FACING)),
        1 if m == 4 => some(fence(wood)),
        // L'ecurie : des poteaux et un toit sur la moitie nord.
        1..=2 if lodge == Lodge::Stable && m == 4 && dz == 0 => some(pal.post),
        2 if lodge == Lodge::Stable && m == 4 && dz < 0 => some(AIR),
        3 if lodge == Lodge::Stable && m <= 4 && dz <= 0 => some(pal.roof),
        // L'auvent du poste : deux poteaux, un toit de trois sur trois.
        1..=2 if job.is_some() && (dx, dz) == (-1, 1) => some(pal.post),
        3 if job.is_some() && (-3..=-1).contains(&dx) && (1..=3).contains(&dz) => some(pal.roof),
        1 if (dx, dz) == (-3, 2) => job.map_or(some(WARA), some),
        1 if (dx, dz) == (-2, 3) => some(WARA),
        1..=3 if m < 4 => some(AIR),
        _ => None,
    }
}

/// Une parcelle de maison d'un village de la generation 4, selon son genre.
fn lodge_cell(dx: i32, dy: i32, dz: i32, seed: u32, style: Style, top: B) -> Cell {
    let kind = lodge(style, seed);
    let pal = style.palette();
    match kind {
        Lodge::Small => styled_house(dx, dy, dz, 0, style).map(|c| if (dx, dy, dz) == (2, 1, -2) { (AIR, 0) } else { c }),
        Lodge::Medium | Lodge::Big => pal.swap(wide_house(dx, dy, dz, kind == Lodge::Big, style), dy),
        Lodge::Work(p @ (crate::trade::BUTCHER | crate::trade::SHEPHERD)) => pen(dx, dy, dz, Lodge::Work(p), style, top),
        Lodge::Stable | Lodge::Pen => pen(dx, dy, dz, kind, style, top),
        Lodge::Work(p) => styled_house(dx, dy, dz, 0, style).map(|c| match (dx, dy, dz) {
            (2, 1, 1) | (2, 1, 2) => (AIR, 0),
            (2, 1, -2) => (crate::trade::job_site(p).unwrap_or(AIR), 0),
            // La bibliotheque a ses rayonnages ; le pecheur, un second tonneau.
            (-2, 1 | 2, -1 | 0) if p == crate::trade::LIBRARIAN => (BOOKSHELF, 0),
            (1, 1, -2) if p == crate::trade::FISHERMAN => (TARU, 0),
            _ => c,
        }),
    }
}

/// Une structure de la generation 2 : son site, ses pieces, le dessus du sol que prend la terre qu'on y apporte, et le
/// style d'un village.
#[derive(Clone, Debug)]
pub struct Layout {
    pub site: Site,
    pub set: usize,
    pub pieces: Vec<Placed>,
    pub top: B,
    pub sandy: bool,
    pub style: Style,
    /// Le pays du depart.
    pub pays: crate::pays::Pays,
}

impl Layout {
    /// Les pieces et leur genre.
    pub fn parts(&self) -> impl Iterator<Item = (&Placed, &'static Template)> {
        self.pieces.iter().map(|p| (p, &PIECES[p.t as usize]))
    }

    pub fn bounds(&self) -> ([i32; 2], [i32; 2]) {
        if self.pieces.is_empty() {
            return ([self.site.x, self.site.z], [self.site.x, self.site.z]);
        }
        let lo = [self.pieces.iter().map(|p| p.lo[0]).min().unwrap(), self.pieces.iter().map(|p| p.lo[2]).min().unwrap()];
        let hi = [self.pieces.iter().map(|p| p.hi[0]).max().unwrap(), self.pieces.iter().map(|p| p.hi[2]).max().unwrap()];
        (lo, hi)
    }
}

/// Les ensembles que la generation 2 sait deja batir, et jusqu'ou (en chunks) leurs pieces et leur barbe debordent du
/// chunk de depart.
const BUILT: [(usize, i32); 19] = [(haichi::MINESHAFTS, 7), (haichi::TRAIL_RUINS, 6), (haichi::OCEAN_RUINS, 3), (haichi::SHIPWRECKS, 2), (haichi::BURIED_TREASURES, 0), (haichi::TRIAL_CHAMBERS, 10), (haichi::ANCIENT_CITIES, 10), (haichi::MONUMENTS, 3), (JINGU_SET, 3), (haichi::MANSIONS, 6), (haichi::CAMPS, 3), (haichi::OUTPOSTS, 3), (haichi::VILLAGES, 7), (haichi::PYRAMIDS, 2), (haichi::JUNGLE_TEMPLES, 2), (haichi::RUINED_PORTALS, 2), (haichi::SHRINES, 2), (haichi::SWAMP_HUTS, 1), (haichi::IGLOOS, 1)];

/// L'ensemble des Chika-jingū : leurs departs sont les chunks des anneaux (`haichi::rings`), pas une grille.
pub const JINGU_SET: usize = 100;

/// Les departs des structures de l'ensemble `set` dans les chunks [a0, a1] x [b0, b1].
fn starts(seed: crate::gen::Seed, set: usize, a0: i32, b0: i32, a1: i32, b1: i32) -> Vec<(i32, i32)> {
    // Les ouvrages du Japon ne se dressent pas sur le sol d'un autre pays.
    if crate::terre::sol(seed.terre).is_some() {
        return Vec::new();
    }
    if set != JINGU_SET {
        return haichi::starts_in(seed.n, set, a0, b0, a1, b1);
    }
    // Le premier anneau commence a 88 chunks de l'origine, et un sanctuaire n'en glisse que de sept : pas la peine de
    // calculer les anneaux pour un rectangle tout entier plus pres.
    let (dx, dz) = (a0.abs().max(a1.abs()), b0.abs().max(b1.abs()));
    if !seed.deep() || (dx as i64).pow(2) + (dz as i64).pow(2) < 78 * 78 {
        return Vec::new();
    }
    haichi::rings(seed).iter().filter(|(x, z)| (a0..=a1).contains(x) && (b0..=b1).contains(z)).copied().collect()
}

/// G86 : les departs des Chika-jingū dans les chunks [a0, a1] x [b0, b1].
pub(crate) fn jingu_starts(seed: crate::gen::Seed, a0: i32, b0: i32, a1: i32, b1: i32) -> Vec<(i32, i32)> {
    starts(seed, JINGU_SET, a0, b0, a1, b1)
}

/// Les pays ou se dresse un village (ceux des villages de Minecraft).
pub fn village_land(p: crate::pays::Pays) -> bool {
    use crate::pays::Pays::*;
    matches!(p, Plains | SunflowerPlains | Meadow | Savanna | SnowyPlains | Taiga | Desert)
}

/// Les pays des sanctuaires (et des tombes kofun hors du desert) : forets, plaines, prairies, taigas.
fn shrine_land(p: crate::pays::Pays) -> Option<bool> {
    use crate::pays::Pays::*;
    match p {
        Plains | SunflowerPlains | Meadow | Savanna => Some(true),
        Forest | FlowerForest | BirchForest | OldGrowthBirchForest | DarkForest | DappledForest | CherryGrove | Taiga | SnowyTaiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | Grove | SnowyPlains | WindsweptForest => Some(false),
        _ => None,
    }
}

/// Le dessus de la terre sur le sec, selon le pays.
fn dry_top(p: crate::pays::Pays) -> B {
    match p.family() {
        Biome::Desert => SAND,
        Biome::Snow => SNOW,
        _ => GRASS,
    }
}

/// La structure que l'ensemble `set` dresse a partir du chunk (cx, cz), s'il y en a une : le pays au depart decide,
/// les ouvrages d'une piece se posent au plus bas de leurs coins (getLowestY), le village a la hauteur du sol.
pub fn layout_at(seed: crate::gen::Seed, set: usize, cx: i32, cz: i32) -> Option<std::rc::Rc<Layout>> {
    // G69 : le type de monde et la generation comptent aussi (un tatami ne garde pas les memes ensembles).
    type Key = (u32, u8, u8, usize, i32, i32);
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<Key, Option<std::rc::Rc<Layout>>>> = Default::default();
    }
    let key = (seed.n, seed.kind(), seed.gen(), set, cx, cz);
    if let Some(l) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return l;
    }
    let l = make_layout(seed, set, cx, cz).map(std::rc::Rc::new);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert(key, l.clone());
    });
    l
}

fn make_layout(seed: crate::gen::Seed, set: usize, cx: i32, cz: i32) -> Option<Layout> {
    make_layout_in(seed, set, cx, cz, false)
}

/// G73 : la structure du genre `kind` dressee de force a partir du chunk (cx, cz), comme `/place structure` de
/// Minecraft : ni le pays, ni le prereglage du monde tatami, ni la hauteur du sol ne l'empechent.
pub fn forced_layout(seed: crate::gen::Seed, kind: Kind, cx: i32, cz: i32) -> Option<Layout> {
    if !seed.deep() {
        return None;
    }
    let set = match kind {
        Kind::Village => haichi::VILLAGES,
        Kind::Shrine => haichi::SHRINES,
        Kind::Kofun => haichi::PYRAMIDS,
        Kind::Temple => haichi::JUNGLE_TEMPLES,
        Kind::Ruin => haichi::RUINED_PORTALS,
        Kind::Hut => haichi::SWAMP_HUTS,
        Kind::Kamakura => haichi::IGLOOS,
        Kind::Yagura => haichi::OUTPOSTS,
        Kind::Camp => haichi::CAMPS,
        Kind::Yashiki => haichi::MANSIONS,
        Kind::Jingu => JINGU_SET,
        Kind::Ryugu => haichi::MONUMENTS,
        Kind::Kurayami => haichi::ANCIENT_CITIES,
        Kind::Dojo => haichi::TRIAL_CHAMBERS,
        Kind::Epave => haichi::SHIPWRECKS,
        Kind::Wako => haichi::BURIED_TREASURES,
        Kind::Minasoko => haichi::OCEAN_RUINS,
        Kind::Shukuba => haichi::TRAIL_RUINS,
        Kind::Kozan => haichi::MINESHAFTS,
    };
    make_layout_in(seed, set, cx, cz, true).filter(|l| l.site.kind == kind)
}

/// G73 : les chunks [a0, a1] x [b0, b1] que touche la structure `l` (ses pieces, ou les galeries de sa mine).
pub fn layout_chunks(seed: crate::gen::Seed, l: &Layout) -> (i32, i32, i32, i32) {
    if l.pieces.is_empty() {
        // G86 : le fort de la generation 4.
        let b = crate::kairo::fort(seed, l.site.x.div_euclid(16), l.site.z.div_euclid(16)).map_or(crate::toride::Bb { x0: l.site.x, y0: 0, z0: l.site.z, x1: l.site.x, y1: 0, z1: l.site.z }, |f| f.bb());
        return (b.x0.div_euclid(16), b.z0.div_euclid(16), b.x1.div_euclid(16), b.z1.div_euclid(16));
    }
    let p = l.pieces[0];
    let (lo, hi) = if p.t == P_KOZAN {
        let mine = crate::kozan::plan_cached(seed.n, p.origin[0] >> 4, p.origin[2] >> 4, crate::sekai::structure_sea(seed), p.depth != 0);
        let xs = mine.pieces.iter().flat_map(|q| [q.lo[0], q.hi[0]]);
        let zs = mine.pieces.iter().flat_map(|q| [q.lo[2], q.hi[2]]);
        ([xs.clone().min().unwrap(), zs.clone().min().unwrap()], [xs.max().unwrap(), zs.max().unwrap()])
    } else {
        l.bounds()
    };
    (lo[0].div_euclid(16), lo[1].div_euclid(16), hi[0].div_euclid(16), hi[1].div_euclid(16))
}

/// G73 : la hauteur du sol de chaque colonne d'un chunk deja vivant : le plus haut bloc plein du terrain, sans les
/// arbres ni les plantes (ce que `build` recoit de la generation).
pub fn ground_heights(c: &Chunk) -> [[i32; 16]; 16] {
    let mut hs = [[0; 16]; 16];
    for (lz, row) in hs.iter_mut().enumerate() {
        for (lx, h) in row.iter_mut().enumerate() {
            *h = (1..H as i32 - 1)
                .rev()
                .find(|y| {
                    let b = c.get(lx, *y as usize, lz);
                    natural(b) && !matches!(crate::woods::form(b), Some(crate::woods::LOG | crate::woods::LEAVES | crate::woods::MORE_LEAVES)) && !plant(b)
                })
                .unwrap_or(1);
        }
    }
    hs
}

fn make_layout_in(seed: crate::gen::Seed, set: usize, cx: i32, cz: i32, force: bool) -> Option<Layout> {
    let (x, z) = (cx * 16 + 8, cz * 16 + 8);
    let own = hash(cx, set as i32, cz, seed.wrapping_add(97));
    let mut rng = Rng::new(own as u64 | (set as u64) << 40);
    let pays = crate::gen::pays_at(seed, x, z);
    // G69 : un monde tatami ne garde que les ensembles de son prereglage, poses sur ses couches.
    let flat = crate::sekai::flat_of(seed);
    if !force && flat.is_some_and(|f| !f.sets.contains(&set)) {
        return None;
    }
    let sea = crate::sekai::structure_sea(seed);
    let ground = |x: i32, z: i32| match flat {
        Some(f) => crate::sekai::flat_ground(f),
        None => crate::chikei::top_at(seed, x, z),
    };
    let (kind, t) = match set {
        haichi::VILLAGES if force || village_land(pays) => (Kind::Village, P_CENTER),
        haichi::PYRAMIDS if force || pays == crate::pays::Pays::Desert => (Kind::Kofun, P_KOFUN),
        haichi::JUNGLE_TEMPLES if force || matches!(pays, crate::pays::Pays::Jungle | crate::pays::Pays::BambooJungle) => (Kind::Temple, if seed.gen() >= 4 { P_JUNGLE } else { P_TEMPLE }),
        haichi::RUINED_PORTALS => (Kind::Ruin, P_RUIN),
        // G92 : en generation 4, les dix-huit pays des campements de Minecraft.
        haichi::CAMPS if force || if seed.gen() >= 4 { crate::nojuku::variant(pays).is_some() } else { camp_land(pays) } => (Kind::Camp, P_CAMP),
        haichi::MANSIONS if force || matches!(pays, crate::pays::Pays::DarkForest | crate::pays::Pays::PaleGarden) => (Kind::Yashiki, P_YASHIKI),
        haichi::SWAMP_HUTS if force || pays == crate::pays::Pays::Swamp => (Kind::Hut, P_HUT),
        haichi::IGLOOS if force || matches!(pays, crate::pays::Pays::SnowyTaiga | crate::pays::Pays::SnowyPlains | crate::pays::Pays::SnowySlopes) => (Kind::Kamakura, P_KAMAKURA),
        haichi::OUTPOSTS if force || outpost_land(pays) => (Kind::Yagura, P_YAGURA),
        JINGU_SET => (Kind::Jingu, P_JINGU),
        haichi::MONUMENTS if force || ryugu_land(seed, pays, x, z) => (Kind::Ryugu, P_RYUGU),
        // G94 : en generation 4, le gouffre se cherche au milieu du hall (verifie a l'assemblage).
        haichi::ANCIENT_CITIES if force || seed.gen() >= 4 || crate::kurayami::land(seed, x, z) => (Kind::Kurayami, P_KURAYAMI),
        haichi::TRIAL_CHAMBERS => (Kind::Dojo, P_DOJO),
        haichi::SHIPWRECKS if force || pays.is_ocean() || matches!(pays, crate::pays::Pays::Beach | crate::pays::Pays::SnowyBeach) => (Kind::Epave, P_EPAVE),
        haichi::OCEAN_RUINS if force || crate::minasoko::warm_of(pays).is_some() => (Kind::Minasoko, P_UMI),
        // G93 : en generation 4, le pays est celui du milieu de la tour (verifie a l'assemblage).
        haichi::TRAIL_RUINS if force || seed.gen() >= 4 || crate::shukuba::land(pays) => (Kind::Shukuba, P_SHUKUBA),
        haichi::MINESHAFTS => {
            // Les galeries de mine : partout ; sous les badlands, celles de Shigaraki, en keyaki, qui montent au jour.
            let mesa = matches!(pays, crate::pays::Pays::Badlands | crate::pays::Pays::ErodedBadlands | crate::pays::Pays::WoodedBadlands);
            let mine = crate::kozan::plan_cached(seed.n, cx, cz, sea, mesa);
            let room = mine.pieces[0];
            let p = haichi::place(&VILLAGE_PLAN, P_KOZAN, [cx * 16, 0, cz * 16], 0, mesa as u8, own);
            let site = Site { kind: Kind::Kozan, x: room.lo[0] + 3, z: room.lo[2] + 3, y: room.lo[1], seed: own };
            return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
        }
        haichi::BURIED_TREASURES => {
            // Le coffre des wako : au neuvieme bloc du chunk, sur une plage (BuriedTreasureStructure).
            let (bx, bz) = (cx * 16 + 9, cz * 16 + 9);
            if !force && !matches!(crate::gen::pays_at(seed, bx, bz), crate::pays::Pays::Beach | crate::pays::Pays::SnowyBeach) {
                return None;
            }
            let p = haichi::place(&VILLAGE_PLAN, P_WAKO, [bx, ground(bx, bz), bz], 0, 0, rng.next());
            let site = Site { kind: Kind::Wako, x: bx, z: bz, y: p.origin[1], seed: own };
            return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: true, style: Style::of(pays), pays });
        }
        haichi::SHRINES => match if force { Some(false) } else { shrine_land(pays) } {
            Some(open) if open && rng.f() < 0.4 => (Kind::Kofun, P_KOFUN),
            Some(_) => (Kind::Shrine, P_SHRINE),
            None => return None,
        },
        _ => return None,
    };
    let y = ground(x, z);
    // G92 : en generation 4, le campement de Minecraft (`nojuku`) : la tente et son campement assembles depuis le coin
    // du chunk, valides si la tente est dans le pays de leur sorte ; ses arbres, chacun en piece.
    if kind == Kind::Camp && seed.gen() >= 4 {
        let v = crate::nojuku::variant(pays).or(force.then_some(5))?;
        let camp = crate::nojuku::assemble(&mut rng, v, [cx * 16, cz * 16], &|x, z| ground(x, z));
        let (lo, hi) = camp.parts[0].bb();
        if !force && crate::gen::pays_at(seed, (lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2) != crate::nojuku::VARIANTS[v] {
            return None;
        }
        let mut pieces = Vec::new();
        for q in &camp.parts {
            let (lo, hi) = q.bb();
            pieces.push(haichi::Placed { t: P_NOJUKU, origin: q.origin, rot: q.rot, lo, hi, depth: v as u8, seed: q.id as u32 | (rng.next() & 0xffff_0000) });
        }
        for (foot, pool) in &camp.trees {
            let r = 6;
            pieces.push(haichi::Placed { t: P_NOJUKU_TREE, origin: *foot, rot: 0, lo: [foot[0] - r, foot[1], foot[2] - r], hi: [foot[0] + r, foot[1] + 32, foot[2] + r], depth: *pool, seed: 0 });
        }
        let site = Site { kind, x, z, y: camp.parts[0].origin[1], seed: own };
        return Some(Layout { site, set, pieces, top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // La cabane se dresse sur ses pilotis, trois cases au-dessus du sol ou de l'eau du marais.
    if kind == Kind::Hut {
        let rot = rng.range(0, 4) as u8;
        let p = haichi::place(&VILLAGE_PLAN, t, [x, y.max(sea) + 3, z], rot, 0, rng.next());
        let site = Site { kind, x, z, y: p.origin[1], seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    if kind == Kind::Ruin {
        let p = ruin_piece(&mut rng, pays, [x, y, z], sea, &ground, seed.gen() >= 4);
        let site = Site { kind, x, z, y: p.origin[1], seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: pays == crate::pays::Pays::Desert, style: Style::of(pays), pays });
    }
    // Le Chika-jingū : enfoui entre 60 et 30 blocs sous la mer, la salle de depart sur le chunk (sans rotation : ses
    // daiza regardent leur centre).
    if kind == Kind::Jingu {
        // G86 : en generation 4, le fort de Minecraft (`kairo`), pose a part ; le site est a la hauteur de la salle du
        // portail.
        if seed.gen() >= 4 && flat.is_none() {
            let f = crate::kairo::fort(seed, cx, cz)?;
            let site = Site { kind, x, z, y: f.locator()[1], seed: own };
            return Some(Layout { site, set, pieces: Vec::new(), top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
        }
        let seed_p = rng.next();
        let y0 = rng.range(sea - 60, sea - 29);
        // G69 : sous un monde tatami (mer a Y −63), Minecraft le pousse tout au fond, juste sur la roche-mere.
        let y0 = if flat.is_some() { 2 } else { y0 };
        let half = crate::jingu::G * crate::jingu::S / 2;
        let p = haichi::place(&VILLAGE_PLAN, P_JINGU, [x - half, y0, z - half], 0, 0, seed_p);
        let site = Site { kind, x, z, y: y0, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // Le Ryūgū-jō : son plancher 24 blocs sous la mer (le monument a Y 39), tourne au hasard.
    if kind == Kind::Ryugu {
        let rot = rng.range(0, 4) as u8;
        // G69 : Minecraft le pose toujours a Y 39, meme au monde des eaux.
        let y = if flat.is_some() { crate::chikei::SEA - 24 } else { sea - 24 };
        // G87 : en generation 4, le palais de Minecraft (`ryugujo`) : son coin a 29 blocs a l'ouest et au nord du chunk,
        // tourne par son propre dessin.
        let (rot, at) = if seed.gen() >= 4 { (0, [x - 8, y, z - 8]) } else { (rot, [x, y, z]) };
        let p = haichi::place(&VILLAGE_PLAN, P_RYUGU, at, rot, 0, rng.next());
        let site = Site { kind, x, z, y, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // G95 : en generation 4, le dōjō de Minecraft (`dojo`), assemble piece par piece depuis sa salle du bout, son coin
    // sur le coin du chunk, le pied de sa boite un cran sous une cote tiree entre 24 et 44 ; valide si le milieu de la
    // salle, a cette cote, n'est pas du gouffre de Kurayami.
    if kind == Kind::Dojo && seed.gen() >= 4 {
        // Le monde des nuages n'a pas de sol ou le creuser.
        if seed.kind() == crate::sekai::NUAGES {
            return None;
        }
        let y0 = rng.range(crate::dojo::Y_MIN, crate::dojo::Y_MAX + 1);
        let s = crate::dojo::start(&mut rng, [cx * 16, cz * 16], y0);
        let c = crate::dojo::center(&s, y0);
        let h = crate::chikei::top_at(seed, c[0], c[2]);
        if !force && crate::gen::cavern_at(seed, c[0], y0, c[2], h) == crate::gen::Cavern::Kurayami {
            return None;
        }
        let size = |q: &crate::kumitate::Part| crate::dojo::TEMPLATES[q.id as usize].size;
        let pieces = crate::dojo::grow(&mut rng, s, y0)
            .iter()
            .map(|q| {
                let (lo, hi) = q.bb(size(q));
                haichi::Placed { t: P_DOJO4, origin: q.origin, rot: q.rot, lo, hi, depth: q.depth, seed: q.id as u32 | (rng.next() & 0xffff_0000) }
            })
            .collect();
        let site = Site { kind, x: c[0], z: c[2], y: y0, seed: own };
        return Some(Layout { site, set, pieces, top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // Le dōjō des épreuves : son plancher entre les cotes 24 et 44 (Y −40 a −20), sans rotation (ses coffres scelles
    // regardent leurs salles) ; pas dans le gouffre de Kurayami.
    if kind == Kind::Dojo {
        let y0 = rng.range(24, 45);
        if !force && !crate::shiren::dojo_land(seed, x, y0, z) {
            return None;
        }
        let half = crate::shiren::SIZE / 2;
        let p = haichi::place(&VILLAGE_PLAN, P_DOJO, [x - half, y0, z - half], 0, 0, rng.next());
        let site = Site { kind, x, z, y: y0, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // L'epave : au fond de la mer, a la hauteur moyenne du fond sous sa coque ; sur la plage, enfouie a mi-hauteur sous
    // le plus bas du sable (ShipwreckPieces : getHeight moyen, ou le plus bas moins la moitie de la hauteur et 0 a 2).
    if kind == Kind::Epave {
        let beached = !pays.is_ocean();
        let variant = if beached { crate::nanpa::BEACHED[rng.range(0, 11) as usize] } else { rng.range(0, 20) as u8 };
        let rot = rng.range(0, 4) as u8;
        let probe = haichi::place(&VILLAGE_PLAN, P_EPAVE, [x, 0, z], rot, variant, 0);
        let hull = [probe.world([0, 0, 0]), probe.world([3, 0, 2]), probe.world([-3, 0, 2]), probe.world([0, 0, 13]), probe.world([3, 0, 18]), probe.world([-3, 0, 18]), probe.world([0, 0, 26])];
        let tops: Vec<i32> = hull.iter().map(|w| ground(w[0], w[2]) + 1).collect();
        let y0 = if beached { tops.iter().min().unwrap() - 5 - rng.range(0, 3) } else { tops.iter().sum::<i32>() / tops.len() as i32 };
        let p = haichi::place(&VILLAGE_PLAN, P_EPAVE, [x, y0, z], rot, variant, rng.next());
        let site = Site { kind, x, z, y: y0, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // Le relais de poste enseveli : le pied de sa tour quinze blocs sous la surface (start_height -15), tourne au hasard.
    // G93 : en generation 4, les ruines des pistes de Minecraft, assemblees piece par piece depuis le coin du chunk ;
    // valides si le milieu de la tour est dans leur pays.
    if kind == Kind::Shukuba && seed.gen() >= 4 {
        let parts = crate::shukuba::assemble(&mut rng, [cx * 16, cz * 16], &|x, z| ground(x, z));
        let (lo, hi) = parts[0].bb();
        if !force && !crate::shukuba::land(crate::gen::pays_at(seed, (lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2)) {
            return None;
        }
        if parts[0].origin[1] < 8 {
            return None;
        }
        let pieces = parts
            .iter()
            .map(|q| {
                let (lo, hi) = q.bb();
                haichi::Placed { t: P_ISEKI, origin: q.origin, rot: q.rot, lo, hi, depth: q.depth, seed: q.id as u32 | (rng.next() & 0xffff_0000) }
            })
            .collect();
        let site = Site { kind, x, z, y: parts[0].origin[1], seed: own };
        return Some(Layout { site, set, pieces, top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    if kind == Kind::Shukuba {
        let y0 = ground(x, z) + 1 - crate::shukuba::DEPTH;
        if y0 < 8 {
            return None;
        }
        let rot = rng.range(0, 4) as u8;
        let p = haichi::place(&VILLAGE_PLAN, P_SHUKUBA, [x, y0, z], rot, 0, rng.next());
        let site = Site { kind, x, z, y: y0, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // Les torii engloutis : trois fois sur dix le grand sanctuaire, et neuf fois sur dix sa grappe de quatre a huit
    // petites ruines ; sinon une petite seule. Chacune pose son plancher au plus bas du fond sous ses coins.
    if kind == Kind::Minasoko {
        let warm = crate::minasoko::warm_of(pays) == Some(true);
        let depth = if warm { crate::minasoko::WARM } else { 0 };
        let large = rng.f() <= 0.3;
        let put = |t: u16, at: [i32; 2], rng: &mut Rng| {
            let rot = rng.range(0, 4) as u8;
            let probe = haichi::place(&VILLAGE_PLAN, t, [at[0], 0, at[1]], rot, depth, 0);
            let low = [(probe.lo[0], probe.lo[2]), (probe.lo[0], probe.hi[2]), (probe.hi[0], probe.lo[2]), (probe.hi[0], probe.hi[2])].iter().map(|(a, b)| ground(*a, *b)).min().unwrap();
            haichi::place(&VILLAGE_PLAN, t, [at[0], low, at[1]], rot, depth, rng.next())
        };
        let mut pieces = vec![put(if large { P_UMI_BIG } else { P_UMI }, [x - 8, z - 8], &mut rng)];
        if large && rng.f() <= 0.9 {
            for off in crate::minasoko::cluster(&mut rng) {
                let p = put(P_UMI, [x - 8 + off[0], z - 8 + off[1]], &mut rng);
                if p.origin[1] < sea - 2 && pieces.iter().all(|q| p.hi[0] < q.lo[0] || p.lo[0] > q.hi[0] || p.hi[2] < q.lo[2] || p.lo[2] > q.hi[2]) {
                    pieces.push(p);
                }
            }
        }
        if !force && pieces[0].origin[1] >= sea - 2 {
            return None;
        }
        let site = Site { kind, x, z, y: pieces[0].origin[1], seed: own };
        return Some(Layout { site, set, pieces, top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    // La Cite de Kurayami : son plancher a la cote 37 (Y −27), tournee au hasard.
    // G94 : en generation 4, la cite de Minecraft (`kodai`), assemblee piece par piece depuis le hall de l'Ōmon dont
    // l'ancre tombe sur le coin du chunk ; valide si le milieu du hall, a la cote 37, est du gouffre de Kurayami.
    if kind == Kind::Kurayami && seed.gen() >= 4 {
        let hall = crate::kodai::start(&mut rng, [cx * 16, cz * 16]);
        let size = |q: &crate::kumitate::Part| crate::kodai::TEMPLATES[q.id as usize].size;
        let (lo, hi) = hall.bb(size(&hall));
        let (mx, mz) = ((lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2);
        let h = crate::chikei::top_at(seed, mx, mz);
        if !force && crate::gen::cavern_at(seed, mx, crate::kodai::START_Y, mz, h) != crate::gen::Cavern::Kurayami {
            return None;
        }
        let parts = crate::kodai::grow(&mut rng, hall);
        let pieces = parts
            .iter()
            .map(|q| {
                let (lo, hi) = q.bb(size(q));
                haichi::Placed { t: P_KODAI, origin: q.origin, rot: q.rot, lo, hi, depth: q.depth, seed: q.id as u32 | (rng.next() & 0xffff_0000) }
            })
            .collect();
        let site = Site { kind, x: mx, z: mz, y: crate::kodai::START_Y, seed: own };
        return Some(Layout { site, set, pieces, top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    if kind == Kind::Kurayami {
        let rot = rng.range(0, 4) as u8;
        let floor = crate::kurayami::FLOOR;
        let p = haichi::place(&VILLAGE_PLAN, P_KURAYAMI, [x, floor, z], rot, 0, rng.next());
        let site = Site { kind, x, z, y: floor, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    if (!force && y <= sea + 1) || y > H as i32 - 40 {
        return None;
    }
    // Le yashiki : son plan tire de sa graine, son milieu sur le depart, au plus bas des coins d'un carre de cinq
    // (getLowestY), jamais trop bas.
    // G91 : en generation 4, le manoir de Minecraft (`yakata`) : tourne au hasard, son entree a sept blocs dans le
    // chunk, au plus bas des quatre coins d'un carre de cinq pris du cote ou il s'etend (getLowestYIn5by5BoxOffset7Blocks),
    // jamais sous la cote 60 de Minecraft.
    if kind == Kind::Yashiki && seed.gen() >= 4 {
        let rot = rng.range(0, 4) as u8;
        let (ox, oz) = (cx * 16 + 7, cz * 16 + 7);
        let (i, j) = match rot {
            1 => (-5, 5),
            2 => (-5, -5),
            3 => (5, -5),
            _ => (5, 5),
        };
        let low = [(0, 0), (0, j), (i, 0), (i, j)].iter().map(|(a, b)| ground(ox + a, oz + b)).min().unwrap();
        if !force && low < 124 {
            return None;
        }
        let seed_p = rng.next();
        let m = crate::yakata::mansion(seed_p, [ox, low, oz], rot);
        let mut p = haichi::place(&VILLAGE_PLAN, P_YASHIKI, [ox, low, oz], rot, 0, seed_p);
        (p.lo, p.hi) = (m.lo, m.hi);
        let site = Site { kind, x, z, y: low, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    if kind == Kind::Yashiki {
        let seed_p = rng.next();
        let plan = yashiki_plan(seed_p);
        let rot = rng.range(0, 4) as u8;
        let low = [(-2, -2), (-2, 2), (2, -2), (2, 2)].iter().map(|(a, b)| ground(x + a, z + b)).min().unwrap();
        if !force && low <= sea + 2 {
            return None;
        }
        let half = crate::hinagata::transform([plan.w * 4, 0, plan.d * 4], 0, rot);
        let p = haichi::place(&VILLAGE_PLAN, P_YASHIKI, [x - half[0], low, z - half[2]], rot, 0, seed_p);
        let site = Site { kind, x, z, y: low, seed: own };
        return Some(Layout { site, set, pieces: vec![p], top: dry_top(pays), sandy: false, style: Style::of(pays), pays });
    }
    let pieces = if kind == Kind::Yagura {
        yagura_pieces(&mut rng, [x, y, z], sea, &ground)
    } else if kind == Kind::Village {
        let mut g = |x: i32, z: i32| ground(x, z).max(sea);
        haichi::assemble(&VILLAGE_PLAN, t, [x, y, z], VILLAGE_DEPTH, VILLAGE_REACH, &mut rng, &mut g)
    } else {
        let rot = rng.range(0, 4) as u8;
        let mut p = haichi::place(&VILLAGE_PLAN, t, [x, y, z], rot, 0, rng.next());
        if t == P_JUNGLE {
            // G80 : comme updateAverageGroundHeight de Minecraft : le sol de la piece a la hauteur moyenne du terrain
            // sous elle (le premier air au-dessus), sans regarder la mer.
            let (mut sum, mut n) = (0i64, 0i64);
            for x in p.lo[0]..=p.hi[0] {
                for z in p.lo[2]..=p.hi[2] {
                    sum += ground(x, z) as i64 + 1;
                    n += 1;
                }
            }
            p = haichi::place(&VILLAGE_PLAN, t, [x, (sum / n.max(1)) as i32, z], rot, 0, p.seed);
        } else if PIECES[t as usize].rigid {
            // Au plus bas des quatre coins.
            let low = [(p.lo[0], p.lo[2]), (p.lo[0], p.hi[2]), (p.hi[0], p.lo[2]), (p.hi[0], p.hi[2])].iter().map(|(a, b)| ground(*a, *b)).min().unwrap();
            if !force && low <= sea + 1 {
                return None;
            }
            p = haichi::place(&VILLAGE_PLAN, t, [x, low, z], rot, 0, p.seed);
        }
        vec![p]
    };
    let site = Site { kind, x, z, y: pieces[0].origin[1], seed: own };
    Some(Layout { site, set, pieces, top: dry_top(pays), sandy: pays == crate::pays::Pays::Desert, style: Style::of(pays), pays })
}

/// Les structures de la generation 2 dont les pieces ou la barbe touchent le chunk (cx, cz).
pub fn near_chunk(seed: crate::gen::Seed, cx: i32, cz: i32) -> Vec<std::rc::Rc<Layout>> {
    near_area(seed, cx * 16, cz * 16, cx * 16 + 15, cz * 16 + 15)
}

/// Les structures de la generation 2 dont les pieces ou la barbe touchent le rectangle de blocs [x0, x1] x [z0, z1].
pub fn near_area(seed: crate::gen::Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<std::rc::Rc<Layout>> {
    let mut out = Vec::new();
    for (set, reach) in BUILT {
        let (a0, b0, a1, b1) = (x0.div_euclid(16) - reach, z0.div_euclid(16) - reach, x1.div_euclid(16) + reach, z1.div_euclid(16) + reach);
        for (sx, sz) in starts(seed, set, a0, b0, a1, b1) {
            if let Some(l) = layout_at(seed, set, sx, sz).filter(|l| !l.pieces.is_empty()) {
                let (lo, hi) = l.bounds();
                if lo[0] - 7 <= x1 && hi[0] + 7 >= x0 && lo[1] - 7 <= z1 && hi[1] + 7 >= z0 {
                    out.push(l);
                }
            }
        }
    }
    out
}

/// La colonne est-elle prise par une structure (ses pieces, et la barbe autour des pieces rigides) ? Les arbres n'y
/// poussent pas : dans Minecraft, les structures se posent avant la vegetation.
pub fn claimed(near: &[std::rc::Rc<Layout>], x: i32, z: i32) -> bool {
    near.iter().any(|l| {
        l.parts().filter(|(p, _)| p.t != P_JINGU && p.t != P_KURAYAMI && p.t != P_DOJO && p.t != P_SHUKUBA && p.t != P_ISEKI && p.t != P_KODAI && p.t != P_DOJO4 && p.t != P_KOZAN).any(|(p, t)| {
            let m = if t.rigid && t.beard { 6 } else { 1 };
            x >= p.lo[0] - m && x <= p.hi[0] + m && z >= p.lo[2] - m && z <= p.hi[2] + m
        })
    })
}

/// Les structures de la generation 2 a `r` blocs au plus de (x, z), les plus proches d'abord.
pub fn sites_near(seed: crate::gen::Seed, x: i32, z: i32, r: i32) -> Vec<std::rc::Rc<Layout>> {
    sites_in(seed, &BUILT.map(|b| b.0), x, z, r)
}

/// Les ensembles d'ou peut sortir un ouvrage de ce genre.
fn sets_for(kind: Kind) -> &'static [usize] {
    match kind {
        Kind::Village => &[haichi::VILLAGES],
        Kind::Kofun => &[haichi::PYRAMIDS, haichi::SHRINES],
        Kind::Temple => &[haichi::JUNGLE_TEMPLES],
        Kind::Ruin => &[haichi::RUINED_PORTALS],
        Kind::Shrine => &[haichi::SHRINES],
        Kind::Hut => &[haichi::SWAMP_HUTS],
        Kind::Kamakura => &[haichi::IGLOOS],
        Kind::Yagura => &[haichi::OUTPOSTS],
        Kind::Camp => &[haichi::CAMPS],
        Kind::Yashiki => &[haichi::MANSIONS],
        Kind::Jingu => &[JINGU_SET],
        Kind::Ryugu => &[haichi::MONUMENTS],
        Kind::Kurayami => &[haichi::ANCIENT_CITIES],
        Kind::Dojo => &[haichi::TRIAL_CHAMBERS],
        Kind::Epave => &[haichi::SHIPWRECKS],
        Kind::Wako => &[haichi::BURIED_TREASURES],
        Kind::Minasoko => &[haichi::OCEAN_RUINS],
        Kind::Shukuba => &[haichi::TRAIL_RUINS],
        Kind::Kozan => &[haichi::MINESHAFTS],
    }
}

/// Les structures des ensembles `sets` a `r` blocs au plus de (x, z), les plus proches d'abord.
pub fn sites_in(seed: crate::gen::Seed, sets: &[usize], x: i32, z: i32, r: i32) -> Vec<std::rc::Rc<Layout>> {
    let (c0, c1) = ((x - r).div_euclid(16), (x + r).div_euclid(16));
    let (d0, d1) = ((z - r).div_euclid(16), (z + r).div_euclid(16));
    let mut out: Vec<_> = sets.iter().flat_map(|set| starts(seed, *set, c0, d0, c1, d1).into_iter().filter_map(move |(sx, sz)| layout_at(seed, *set, sx, sz))).collect();
    let dist = |l: &Layout| ((l.site.x - x) as i64).pow(2) + ((l.site.z - z) as i64).pow(2);
    out.retain(|l| dist(l) <= (r as i64).pow(2));
    out.sort_by_key(|l| dist(l));
    out
}

/// La structure la plus proche de (x, z) a `r` blocs au plus, quelle que soit la generation.
pub fn nearest(seed: crate::gen::Seed, x: i32, z: i32, r: i32) -> Option<Site> {
    if seed.deep() {
        return sites_near(seed, x, z, r).first().map(|l| l.site);
    }
    let (rx, rz) = (x.div_euclid(REGION), z.div_euclid(REGION));
    (-2..=2)
        .flat_map(|a| (-2..=2).map(move |b| (rx + a, rz + b)))
        .filter_map(|(a, b)| site(seed, a, b))
        .map(|s| (((s.x - x) as i64).pow(2) + ((s.z - z) as i64).pow(2), s))
        .filter(|(d, _)| *d <= (r as i64).pow(2))
        .min_by_key(|(d, _)| *d)
        .map(|(_, s)| s)
}

/// Le plus proche ouvrage de ce genre, cherche en anneaux de 512 blocs jusqu'a `r` (la commande de localisation).
pub fn find(seed: crate::gen::Seed, kind: Kind, x: i32, z: i32, r: i32) -> Option<Site> {
    if !seed.deep() {
        return (0..=r / REGION)
            .flat_map(|k: i32| (-k..=k).flat_map(move |a| [(a, -k), (a, k), (-k, a), (k, a)]))
            .find_map(|(a, b)| site(seed, x.div_euclid(REGION) + a, z.div_euclid(REGION) + b).filter(|s| s.kind == kind));
    }
    let mut step = 512;
    while step <= r.max(512) {
        if let Some(l) = sites_in(seed, sets_for(kind), x, z, step).into_iter().find(|l| l.site.kind == kind) {
            return Some(l.site);
        }
        step += 512;
    }
    None
}

/// La structure de la generation 2 de ce site.
pub fn layout_of(seed: crate::gen::Seed, s: &Site) -> Option<std::rc::Rc<Layout>> {
    sites_in(seed, sets_for(s.kind), s.x, s.z, 1).into_iter().find(|l| l.site == *s)
}

/// Le plus proche village de ce style (generation 2), en anneaux de 512 blocs jusqu'a `r`.
pub fn find_village(seed: crate::gen::Seed, style: Style, x: i32, z: i32, r: i32) -> Option<Site> {
    (1..=r.max(512) / 512).find_map(|k| sites_in(seed, &[haichi::VILLAGES], x, z, k * 512).into_iter().find(|l| l.style == style).map(|l| l.site))
}

/// Les maisons d'un village, chacune comme une piece posee (origine, quart de tour, graine dont le numero sort).
/// Generation 1 : les parcelles, sans tour.
pub fn homes(seed: crate::gen::Seed, s: &Site) -> Vec<Placed> {
    if !seed.deep() {
        return lots(seed, s)
            .into_iter()
            .filter_map(|(lot, x, z, y)| if let Lot::House(v) = lot { Some(haichi::place(&VILLAGE_PLAN, P_HOUSE, [x, y, z], 0, 1, v as u32)) } else { None })
            .collect();
    }
    layout_of(seed, s).map(|l| l.pieces.iter().filter(|p| p.t == P_HOUSE).copied().collect()).unwrap_or_default()
}

fn natural(b: B) -> bool {
    !matches!(b, AIR | WATER | LAVA | ICE) && crate::blocks::solid(b, 0)
}

/// Le terrain qui epouse les ouvrages (generation 2) : sous et autour de chaque piece rigide, le sol monte ou descend
/// vers son plancher (voir `haichi::beard_target`). Appele avant le decor, pour que les arbres poussent sur le terrain
/// adapte. Met `hs` a jour.
pub fn beard(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32, hs: &mut [[i32; 16]; 16]) {
    let near = near_chunk(seed, cx, cz);
    if near.is_empty() {
        return;
    }
    let sea = seed.sea();
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
            let mut best: Option<(i32, f32, B)> = None;
            for l in &near {
                if let Some((t, w)) = haichi::beard_target(l.parts(), x, z) {
                    if best.is_none_or(|b| w > b.1) {
                        best = Some((t, w, l.top));
                    }
                }
            }
            let Some((t, w, dry)) = best else { continue };
            let h = hs[lz][lx];
            let new = (h as f32 + (t - h) as f32 * w).round() as i32;
            let new = new.clamp(2, H as i32 - 3);
            if new == h {
                continue;
            }
            let top = c.get(lx, h as usize, lz);
            let under = c.get(lx, (h - 1).max(0) as usize, lz);
            let top = if !natural(top) || (h <= sea && new > sea) { dry } else { top };
            if new > h {
                let fill = if matches!(top, GRASS | SNOW) || !natural(under) { DIRT } else { under };
                for y in h..new {
                    c.set(lx, y as usize, lz, fill);
                }
            } else {
                for y in new + 1..=h {
                    c.set(lx, y as usize, lz, if y <= sea { WATER } else { AIR });
                }
            }
            c.set(lx, new as usize, lz, top);
            hs[lz][lx] = new;
        }
    }
}

/// La hauteur du sol en (x, z), qui etait `h`, une fois le terrain venu a cette structure (la Terre : voir `bourgs`).
pub fn epouse(l: &Layout, x: i32, z: i32, h: i32) -> i32 {
    haichi::beard_target(l.parts(), x, z).map_or(h, |(t, w)| ((h as f32 + (t - h) as f32 * w).round() as i32).clamp(2, H as i32 - 3))
}

/// Un village, un sanctuaire ou une tombe kofun, dresse sur le sol que dit `sol` (le plus haut bloc solide de chaque
/// colonne) au lieu de celui d'un monde. `mer` : le niveau de l'eau.
pub fn layout_sur(kind: Kind, style: Style, [x, z]: [i32; 2], graine: u32, mer: i32, sol: &dyn Fn(i32, i32) -> i32) -> Option<Layout> {
    let mut rng = Rng::new(graine as u64 | 0x5E11 << 40);
    let y = sol(x, z);
    if y <= mer + 1 {
        return None;
    }
    let (set, pieces) = match kind {
        Kind::Village => (haichi::VILLAGES, haichi::assemble(&VILLAGE_PLAN, P_CENTER, [x, y, z], VILLAGE_DEPTH, VILLAGE_REACH, &mut rng, &mut |x, z| sol(x, z).max(mer))),
        Kind::Shrine | Kind::Kofun | Kind::Temple | Kind::Yagura => {
            let t = match kind {
                Kind::Shrine => P_SHRINE,
                Kind::Kofun => P_KOFUN,
                Kind::Temple => P_TEMPLE,
                _ => P_YAGURA,
            };
            let rot = rng.range(0, 4) as u8;
            let p = haichi::place(&VILLAGE_PLAN, t, [x, y, z], rot, 0, rng.next());
            // Au plus bas des quatre coins.
            let bas = [(p.lo[0], p.lo[2]), (p.lo[0], p.hi[2]), (p.hi[0], p.lo[2]), (p.hi[0], p.hi[2])].iter().map(|(a, b)| sol(*a, *b)).min().unwrap();
            if bas <= mer + 1 || y - bas > 8 {
                return None;
            }
            (haichi::SHRINES, vec![haichi::place(&VILLAGE_PLAN, t, [x, bas, z], rot, 0, p.seed)])
        }
        _ => return None,
    };
    let pays = match style {
        Style::Plains => crate::pays::Pays::Plains,
        Style::Desert => crate::pays::Pays::Desert,
        Style::Savanna => crate::pays::Pays::Savanna,
        Style::Snowy => crate::pays::Pays::SnowyPlains,
        Style::Taiga => crate::pays::Pays::Taiga,
    };
    let site = Site { kind, x, z, y: pieces[0].origin[1], seed: graine };
    Some(Layout { site, set, pieces, top: GRASS, sandy: false, style, pays })
}

/// G74 : la maniere dont le terrain epouse une structure (le `terrain_adaptation` de Minecraft).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Adapt {
    /// beard_thin : le sol monte sous la piece et s'ouvre au-dessus, en s'adoucissant sur douze blocs.
    Thin,
    /// beard_box : de meme, mais toute la hauteur de la piece est videe.
    Box,
    /// bury : la piece est noyee dans la roche autour de son plancher.
    Bury,
    /// encapsulate : la piece est enveloppee de roche sur toute sa boite.
    Encapsulate,
}

/// G74 : le terrain de chaque genre (terrain_adaptation) : beard_thin aux villages et aux yagura (et a nos sanctuaires
/// et campements), beard_box a la Cite de Kurayami, bury au relais de poste et au Chika-jingū, encapsulate au dōjō ;
/// rien aux autres (temples, kofun, kamakura, cabane, yashiki, epaves, ruines, Ryūgū-jō, mines).
pub fn adapt_of(kind: Kind) -> Option<Adapt> {
    match kind {
        Kind::Village | Kind::Yagura | Kind::Shrine | Kind::Camp => Some(Adapt::Thin),
        Kind::Kurayami => Some(Adapt::Box),
        Kind::Shukuba | Kind::Jingu => Some(Adapt::Bury),
        Kind::Dojo => Some(Adapt::Encapsulate),
        _ => None,
    }
}

/// G74 : ce qui sculpte le terrain d'un chunk (le Beardifier de Minecraft) : les pieces rigides (boite, niveau du sol,
/// maniere) et les jonctions des pieces assemblees (x, sol, z), a douze blocs au plus du chunk.
#[derive(Default)]
pub struct Beard {
    pub rigids: Vec<([i32; 3], [i32; 3], i32, Adapt)>,
    pub junctions: Vec<[i32; 3]>,
}

impl Beard {
    pub fn is_empty(&self) -> bool {
        self.rigids.is_empty() && self.junctions.is_empty()
    }
}

/// G74 : les pieces et jonctions qui sculptent le terrain du chunk (cx, cz) (Beardifier.forStructuresInChunk).
pub fn beard_parts(seed: crate::gen::Seed, cx: i32, cz: i32) -> Beard {
    let mut b = Beard::default();
    if !seed.deep() {
        return b;
    }
    let (x0, z0, x1, z1) = (cx * 16 - 12, cz * 16 - 12, cx * 16 + 27, cz * 16 + 27);
    let near = |lo: [i32; 3], hi: [i32; 3]| lo[0] <= x1 && hi[0] >= x0 && lo[2] <= z1 && hi[2] >= z0;
    let sea = crate::sekai::structure_sea(seed);
    for l in near_area(seed, x0, z0, x1, z1) {
        let Some(a) = adapt_of(l.site.kind) else { continue };
        for (p, t) in l.parts() {
            if !t.rigid || (a == Adapt::Thin && !t.beard) {
                continue;
            }
            if near(p.lo, p.hi) {
                // Le sol d'une piece posee sur le terrain est la premiere case libre au-dessus de son plancher.
                let k = match a {
                    Adapt::Thin | Adapt::Box => p.origin[1] + 1,
                    _ => p.lo[1],
                };
                b.rigids.push((p.lo, p.hi, k, a));
            }
            // Chaque connecteur relie la piece a sa rue : une jonction au sol de la piece, une au sol de la rue.
            for c in t.conns {
                let w = p.world(c.at);
                let s = p.world([c.at[0] + c.dir[0], c.at[1] + c.dir[1], c.at[2] + c.dir[2]]);
                if near(w, w) {
                    b.junctions.push([w[0], p.origin[1] + 1, w[2]]);
                }
                if near(s, s) {
                    b.junctions.push([s[0], crate::chikei::top_at(seed, s[0], s[2]).max(sea) + 1, s[2]]);
                }
            }
        }
    }
    // G86 : les pieces du fort de la generation 4, enfouies (bury) chacune.
    for (sx, sz) in crate::kairo::near(seed, cx, cz) {
        let Some(f) = crate::kairo::fort(seed, sx, sz) else { continue };
        for p in &f.pieces {
            let (lo, hi) = ([p.bb.x0, p.bb.y0, p.bb.z0], [p.bb.x1, p.bb.y1, p.bb.z1]);
            if near(lo, hi) {
                b.rigids.push((lo, hi, lo[1], Adapt::Bury));
            }
        }
    }
    b
}

/// G74 : le noyau de la barbe (getBeardContribution) : `y` choisit la case du noyau, `yy` le signe (plein dessous,
/// vide dessus) ; rien a douze blocs et plus.
fn beard_kernel(x: i32, y: i32, z: i32, yy: i32) -> f64 {
    if !(-12..12).contains(&x) || !(-12..12).contains(&y) || !(-12..12).contains(&z) {
        return 0.0;
    }
    let d0 = yy as f64 + 0.5;
    let d1 = (x * x + z * z) as f64 + d0 * d0;
    let d2 = -d0 / (d1 / 2.0).sqrt() / 2.0;
    let yk = y as f64 + 0.5;
    d2 * (-((x * x + z * z) as f64 + yk * yk) / 16.0).exp()
}

/// G74 : l'enfouissement (getBuryContribution) : 1 au centre, 0 a six blocs.
fn bury(x: f64, y: f64, z: f64) -> f64 {
    (1.0 - (x * x + y * y + z * z).sqrt() / 6.0).clamp(0.0, 1.0)
}

/// G74 : ce que les structures ajoutent a la densite d'une case (Beardifier.compute).
pub fn beard_at(b: &Beard, x: i32, y: i32, z: i32) -> f64 {
    let mut d = 0.0;
    for &(lo, hi, k, a) in &b.rigids {
        let dx = (lo[0] - x).max(x - hi[0]).max(0);
        let dz = (lo[2] - z).max(z - hi[2]).max(0);
        let m = y - k;
        d += match a {
            Adapt::Bury => bury(dx as f64, m as f64 / 2.0, dz as f64),
            Adapt::Thin => beard_kernel(dx, m, dz, m) * 0.8,
            Adapt::Box => beard_kernel(dx, (k - y).max(y - hi[1]).max(0), dz, m) * 0.8,
            Adapt::Encapsulate => bury(dx as f64 / 2.0, (lo[1] - y).max(y - hi[1]).max(0) as f64 / 2.0, dz as f64 / 2.0) * 0.8,
        };
    }
    for j in &b.junctions {
        let dy = y - j[1];
        d += beard_kernel(x - j[0], dy, z - j[2], dy) * 0.4;
    }
    d
}

/// G74 : ajoute la barbe a la densite d'une colonne ; dit si elle a change. Seules les cases a douze blocs des pieces
/// et des jonctions sont lues.
pub fn beard_column(b: &Beard, x: i32, z: i32, dens: &mut [f32]) -> bool {
    let mut ys: Vec<(i32, i32)> = Vec::new();
    for &(lo, hi, k, a) in &b.rigids {
        let dx = (lo[0] - x).max(x - hi[0]).max(0);
        let dz = (lo[2] - z).max(z - hi[2]).max(0);
        if dx >= 12 || dz >= 12 {
            continue;
        }
        ys.push(match a {
            Adapt::Thin | Adapt::Bury => (k - 12, k + 12),
            Adapt::Box => (k - 12, hi[1] + 12),
            Adapt::Encapsulate => (lo[1] - 12, hi[1] + 12),
        });
    }
    for j in &b.junctions {
        if (x - j[0]).abs() <= 12 && (z - j[2]).abs() <= 12 {
            ys.push((j[1] - 12, j[1] + 12));
        }
    }
    if ys.is_empty() {
        return false;
    }
    let (lo, hi) = (ys.iter().map(|r| r.0).min().unwrap().max(0), ys.iter().map(|r| r.1).max().unwrap().min(dens.len() as i32 - 1));
    let mut changed = false;
    for y in lo..=hi {
        let add = beard_at(b, x, y, z);
        if add != 0.0 {
            dens[y as usize] += add as f32;
            changed = true;
        }
    }
    changed
}

/// Le coffre des wako dans sa colonne : au bas du sable, pose sur la pierre ; autour de lui, ce qui est vide devient
/// du sable, ou du gres s'il n'a rien dessous (BuriedTreasurePieces.postProcess).
fn wako_column(c: &mut Chunk, [lx, lz]: [usize; 2], h: i32) {
    let Some(y) = crate::nanpa::wako_depth(|y| c.get(lx, y as usize, lz), h.min(H as i32 - 2)) else { return };
    let above = c.get(lx, y as usize, lz);
    let fill = if above == AIR || above == WATER { SAND } else { above };
    for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0)] {
        let (px, py, pz) = (lx as i32 + dx, y + dy, lz as i32 + dz);
        if !(0..16).contains(&px) || !(0..16).contains(&pz) {
            continue;
        }
        let n = c.get(px as usize, py as usize, pz as usize);
        if n == AIR || n == WATER {
            let under = c.get(px as usize, (py - 1) as usize, pz as usize);
            let b = if (under == AIR || under == WATER) && dy != 1 { crate::ishi::block(crate::ishi::SAGAN) } else { fill };
            c.set(px as usize, py as usize, pz as usize, b);
        }
    }
    let i = idx(lx, y as usize, lz);
    c.b[i] = CHEST;
    c.m[i] = crate::nanpa::LOOT_WAKO;
}

/// Une plante qu'une rue arrache.
fn plant(b: B) -> bool {
    matches!(b, TALLGRASS | BAMBOO | TEA) || crate::flowers::small(b) || crate::flowers::any(b)
}

/// Une case d'une piece de la generation 2, en coordonnees de la piece.
fn cell(l: &Layout, p: &Placed, d: [i32; 3], r: u32, g4: bool) -> Cell {
    let [dx, dy, dz] = d;
    let pal = l.style.palette();
    match p.t {
        P_CENTER => pal.swap(
            well(dx, dy, dz).or(match dy {
                0 if dx.abs().max(dz.abs()) >= 2 => some(GRAVEL),
                1..=3 if dx.abs().max(dz.abs()) >= 2 => some(AIR),
                _ => None,
            }),
            dy,
        ),
        P_GATE => match dy {
            0 if dx.abs() <= 1 => some(pal.path),
            _ => torii(dx, dy),
        },
        // G76 : en generation 4, une parcelle de maison porte un logis, un atelier ou un enclos.
        P_HOUSE if g4 => lodge_cell(dx, dy, dz, p.seed, l.style, l.top),
        P_HOUSE => styled_house(dx, dy, dz, (p.seed % 60) as u8, l.style),
        // G76 : en generation 4, le champ a son composteur, le poste du paysan (comme les fermes de Minecraft).
        P_FARM if g4 && (dx, dy, dz) == (-3, 1, -3) => some(COMPOSTER),
        // Au desert, des champs de ble ; a la neige et a la taiga, des kabu et du soja ; ailleurs, au hasard.
        P_FARM => {
            let crop = match l.style {
                Style::Desert => 0,
                Style::Snowy | Style::Taiga => [2, 3][(p.seed % 2) as usize],
                _ => (p.seed % 4) as u8,
            };
            pal.swap(farm(dx, dy, dz, crop, r), 1)
        }
        P_LAMP => match dy {
            1 | 2 => some(pal.post),
            3 => some(TORCH),
            _ => None,
        },
        P_SHRINE => shrine(dx, dy, dz),
        P_KOFUN => kofun(dx, dy, dz, l.sandy, l.site.seed, true),
        P_TEMPLE => temple(dx, dy, dz, hash(dx, dy, dz, p.seed), true),
        P_JUNGLE => jungle(dx, dy, dz, p.seed),
        P_CAMP => camp(dx, dy, dz),
        P_NOJUKU => crate::nojuku::cell((p.seed & 0xffff) as u16, p.depth as usize, dx, dy, dz, p.seed),
        P_YASHIKI => yashiki(&yashiki_plan(p.seed), dx, dy, dz, r),
        P_JINGU => crate::jingu::block(&crate::jingu::plan(p.seed), dx, dy, dz, p.seed),
        P_RYUGU if g4 => None,
        P_RYUGU => ryugu(dx + 29, dy, dz + 29, p.seed),
        P_KURAYAMI => crate::kurayami::cell(dx + 40, dy, dz + 40, p.seed),
        P_DOJO if g4 => crate::shiren::dojo4(dx, dy, dz, p.seed),
        P_DOJO => crate::shiren::dojo(dx, dy, dz, p.seed),
        P_EPAVE => crate::nanpa::cell(dx, dy, dz, p.depth, p.seed),
        P_KODAI => crate::kodai::cell4((p.seed & 0xffff) as u16, dx, dy, dz, p.seed),
        P_DOJO4 => crate::dojo::cell4((p.seed & 0xffff) as u16, dx, dy, dz, p.seed),
        P_ISEKI => crate::shukuba::cell4((p.seed & 0xffff) as u16, dx, dy, dz, p.seed, l.site.seed),
        P_SHUKUBA if g4 => crate::shukuba::cell(&crate::shukuba::plan4(p.seed), dx, dy, dz, p.seed),
        P_SHUKUBA => crate::shukuba::cell(&crate::shukuba::plan(p.seed), dx, dy, dz, p.seed),
        P_UMI => crate::minasoko::small(dx, dy, dz, p.depth & crate::minasoko::WARM != 0, p.seed),
        P_UMI_BIG => crate::minasoko::big(dx, dy, dz, p.depth & crate::minasoko::WARM != 0, p.seed),
        P_HUT => hut(dx, dy, dz),
        P_KAMAKURA => kamakura(dx, dy, dz, kamakura_depth(p), r, g4),
        P_YAGURA => yagura(dx, dy, dz),
        P_ORI | P_KAGO => ori(dx, dy, dz, p.t == P_KAGO),
        P_JINMAKU => jinmaku(dx, dy, dz),
        P_MAKIWARA => makiwara(dx, dy, dz),
        P_TAKIGI => takigi(dx, dy, dz),
        _ => None,
    }
}

/// Inscrit dans le chunk la part qui lui revient des structures de la generation 2 qui le touchent.
fn build_deep(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    // G69 : le puits et les os de dragon sont du decor : pas dans un monde tatami qui n'en a pas.
    if crate::sekai::flat_of(seed).is_none_or(|f| f.decor) {
        desert_well(c, seed, cx, cz, hs);
        // G81 : en generation 4, les os de dragon de Minecraft (desert et marais, huit formes, a cheval sur les chunks).
        if seed.gen() >= 4 {
            crate::shukuba::fossil4(c, seed, cx, cz);
        } else {
            crate::shukuba::fossil(c, seed.n, cx, cz, hs);
        }
    }
    for l in near_chunk(seed, cx, cz) {
        place_layout(c, seed, cx, cz, hs, &l);
    }
}

/// G94 : les plaques de sasayaki-goke d'une cite de la generation 4, sur ce que ses pieces ont pose (garde en memoire).
fn kodai_patches(l: &Layout) -> std::rc::Rc<Vec<([i32; 3], B, u8)>> {
    thread_local! {
        static PATCHES: std::cell::RefCell<std::collections::HashMap<(u32, i32, i32), std::rc::Rc<Vec<([i32; 3], B, u8)>>>> = Default::default();
    }
    let key = (l.site.seed, l.site.x, l.site.z);
    if let Some(g) = PATCHES.with(|g| g.borrow().get(&key).cloned()) {
        return g;
    }
    let id = |p: &Placed| (p.seed & 0xffff) as u16;
    let sculk = |p: &Placed| crate::kodai::TEMPLATES[id(p) as usize].kind == crate::kodai::K_SCULK;
    let at = |q: [i32; 3]| -> Option<(B, u8)> {
        l.pieces.iter().rev().filter(|p| p.t == P_KODAI && !sculk(p) && (0..3).all(|k| p.lo[k] <= q[k] && q[k] <= p.hi[k])).find_map(|p| {
            let d = p.local(q);
            crate::kodai::cell4(id(p), d[0], d[1], d[2], p.seed)
        })
    };
    let mut out = Vec::new();
    for p in l.pieces.iter().filter(|p| p.t == P_KODAI && sculk(p)) {
        out.extend(crate::kodai::patch(p.origin, p.seed, &at));
    }
    let g = std::rc::Rc::new(out);
    PATCHES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 8 {
            c.clear();
        }
        c.insert(key, g.clone());
    });
    g
}

/// G92 : les arbres d'un campement de la generation 4 (garde en memoire).
fn nojuku_grove(l: &Layout) -> std::rc::Rc<Vec<([i32; 3], B, u8, bool)>> {
    thread_local! {
        static GROVES: std::cell::RefCell<std::collections::HashMap<(u32, i32, i32), std::rc::Rc<Vec<([i32; 3], B, u8, bool)>>>> = Default::default();
    }
    let key = (l.site.seed, l.site.x, l.site.z);
    if let Some(g) = GROVES.with(|g| g.borrow().get(&key).cloned()) {
        return g;
    }
    let parts = l.pieces.iter().filter(|p| p.t == P_NOJUKU).map(|p| crate::nojuku::Part { id: (p.seed & 0xffff) as u16, origin: p.origin, rot: p.rot }).collect();
    let trees = l.pieces.iter().filter(|p| p.t == P_NOJUKU_TREE).map(|p| (p.origin, p.depth)).collect();
    let v = l.pieces.first().map_or(0, |p| p.depth as usize);
    let camp = crate::nojuku::Camp { variant: v, parts, trees };
    let g = std::rc::Rc::new(crate::nojuku::grove(&camp, l.site.seed));
    GROVES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 32 {
            c.clear();
        }
        c.insert(key, g.clone());
    });
    g
}

/// G73 : inscrit dans le chunk (cx, cz) la part qui lui revient de la structure `l` (la generation, et `/batir
/// structure`).
pub fn place_layout(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], l: &Layout) {
    let sea = crate::sekai::structure_sea(seed);
    let g4 = seed.gen() >= 4;
    if g4 && l.site.kind == Kind::Ryugu {
        for p in &l.pieces {
            crate::ryugujo::build_from(c, seed, l.site.x.div_euclid(16), l.site.z.div_euclid(16), p.origin[1], cx, cz);
        }
        return;
    }
    if g4 && l.site.kind == Kind::Yashiki {
        for p in &l.pieces {
            crate::yakata::build_from(c, &crate::yakata::mansion(p.seed, p.origin, p.rot), cx, cz);
        }
        return;
    }
    if l.site.kind == Kind::Jingu && l.pieces.is_empty() {
        crate::kairo::build_from(c, seed, l.site.x.div_euclid(16), l.site.z.div_euclid(16), cx, cz);
        return;
    }
    {
        for (p, t) in l.parts() {
            if p.t == P_KOZAN {
                let mine = crate::kozan::plan_cached(seed.n, p.origin[0] >> 4, p.origin[2] >> 4, sea, p.depth != 0);
                crate::kozan::build(c, &mine, cx, cz, seed.n);
                continue;
            }
            if p.t == P_NOJUKU_TREE {
                continue;
            }
            for lz in 0..16usize {
                for lx in 0..16usize {
                    let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
                    if !p.covers(x, z) {
                        continue;
                    }
                    let h = hs[lz][lx];
                    if p.t == P_RUIN {
                        ruin_column(c, &l, p, [lx, lz], [x, z], h, sea, g4);
                        continue;
                    }
                    if p.t == P_WAKO {
                        wako_column(c, [lx, lz], h);
                        continue;
                    }
                    let street = (P_STRAIGHT..=P_END).contains(&p.t);
                    if street {
                        // La rue suit le sol : la rue du style, ou un ponton de planches au-dessus de l'eau.
                        let top = c.get(lx, h as usize, lz);
                        let y = if h < sea || matches!(top, WATER | ICE) {
                            c.set(lx, sea as usize, lz, PLANKS);
                            sea
                        } else {
                            if natural(top) && !matches!(top, LOG | PLANKS | COBBLE) {
                                c.set(lx, h as usize, lz, l.style.palette().path);
                            }
                            h
                        };
                        for dy in 1..=2 {
                            if plant(c.get(lx, (y + dy) as usize, lz)) {
                                c.set(lx, (y + dy) as usize, lz, AIR);
                            }
                        }
                        continue;
                    }
                    let base = if t.rigid { p.origin[1] } else { h };
                    let r = hash(x, 23, z, l.site.seed);
                    for y in (base + t.lo[1]).max(2)..=(base + t.hi[1]).min(H as i32 - 2) {
                        let d = p.local([x, y - base + p.origin[1], z]);
                        let d = [d[0], y - base, d[2]];
                        if let Some((b, m)) = cell(&l, p, d, r, g4) {
                            // Le creux de l'epave s'emplit d'eau sous la mer.
                            let b = if b == AIR && p.t == P_EPAVE && y < sea { WATER } else { b };
                            let i = idx(lx, y as usize, lz);
                            // Sous la mer, l'eau reste dans ce qui peut la garder.
                            let drowned = (c.b[i] == WATER && c.m[i] == 0) || (b != AIR && p.t == P_EPAVE && y < sea);
                            c.b[i] = b;
                            // Les coffres gardent leur table de butin ; le reste tourne avec la piece.
                            c.m[i] = if b == CHEST { m } else { crate::hinagata::turn_meta(b, m, 0, p.rot) };
                            if p.t == P_KAMAKURA && crate::woods::form(b) == Some(crate::woods::WALL_SIGN) {
                                c.text.insert(i as u32, igloo_sign());
                            }
                            soak(c, i, drowned);
                        }
                    }
                    // Sous le Ryūgū-jō, son mur d'enceinte et ses piliers descendent jusqu'au fond.
                    if p.t == P_RYUGU {
                        let d = p.local([x, base, z]);
                        let (a, b) = (d[0] + 29, d[2] + 29);
                        if a == 0 || b == 0 || a == 57 || b == 57 || (a % 8 == 4 && b % 8 == 4) {
                            for y in (2..base).rev() {
                                let i = idx(lx, y as usize, lz);
                                if solid(c.b[i], c.m[i]) {
                                    break;
                                }
                                c.b[i] = crate::ishi::block(crate::ishi::RYUGU);
                                c.m[i] = 0;
                            }
                        }
                    }
                    // Sous le yashiki, un soubassement de pierre jusqu'au sol (le manoir pose sur ses fondations).
                    if p.t == P_YASHIKI {
                        let d = p.local([x, base, z]);
                        if yashiki_plan(p.seed).footprint(d[0], d[2]) {
                            for y in (base - 12).max(2)..base {
                                let i = idx(lx, y as usize, lz);
                                if y >= h || !solid(c.b[i], c.m[i]) {
                                    c.b[i] = COBBLE;
                                    c.m[i] = 0;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // G92 : les arbres du campement, sur ce qui est deja la (comme les arbres du monde : le feuillage dans l'air et les
    // herbes, les buches aussi dans le feuillage et l'eau).
    if l.pieces.iter().any(|p| p.t == P_NOJUKU_TREE) {
        let soft = |b: B| matches!(b, AIR | TALLGRASS | BAMBOO | TSUTA | HIGENE | WARABI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HOTARUBUKURO) || crate::flowers::small(b) || crate::flowers::petals(b);
        for (q, b, m, log) in nojuku_grove(l).iter() {
            if q[0].div_euclid(16) != cx || q[2].div_euclid(16) != cz || !(1..H as i32 - 1).contains(&q[1]) {
                continue;
            }
            let i = idx(q[0].rem_euclid(16) as usize, q[1] as usize, q[2].rem_euclid(16) as usize);
            let cur = c.b[i];
            if soft(cur) || (*log && (crate::woods::form(cur) == Some(crate::woods::LEAVES) || cur == WATER)) {
                c.b[i] = *b;
                c.m[i] = *m;
            }
        }
    }
    // G94 : les plaques de sasayaki-goke de la cite, une fois ses pieces posees.
    if g4 && l.site.kind == Kind::Kurayami && l.pieces.iter().any(|p| p.t == P_KODAI) {
        for (q, b, m) in kodai_patches(l).iter() {
            if q[0].div_euclid(16) != cx || q[2].div_euclid(16) != cz || !(1..H as i32 - 1).contains(&q[1]) {
                continue;
            }
            let i = idx(q[0].rem_euclid(16) as usize, q[1] as usize, q[2].rem_euclid(16) as usize);
            c.b[i] = *b;
            c.m[i] = *m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::generate;
    use std::collections::HashMap;

    const SEED: crate::gen::Seed = crate::gen::Seed::v1(20251);

    /// G76 : en generation 4, les parcelles de maison des villages portent, avec les poids des pools de Minecraft, des
    /// petites maisons (un futon), des moyennes (deux), la grande maison des plaines (quatre), les ateliers des metiers
    /// (leur poste, sans futon), des enclos et des ecuries avec leurs betes.
    #[test]
    fn village_lodges_like_minecraft() {
        use crate::trade::*;
        let seed_of = |style: Style, want: Lodge| (0u32..200_000).find(|s| lodge(style, *s) == want).unwrap_or_else(|| panic!("{want:?}"));
        let blocks = |style: Style, s: u32| {
            let mut out = Vec::new();
            for dy in 0..=8 {
                for dz in -4..=4 {
                    for dx in -4..=4 {
                        if let Some(c) = lodge_cell(dx, dy, dz, s, style, GRASS) {
                            out.push(([dx, dy, dz], c));
                        }
                    }
                }
            }
            out
        };
        let heads = |b: &[([i32; 3], (B, u8))]| b.iter().filter(|(_, (k, m))| *k == BED && m & BED_HEAD != 0).count();
        let has = |b: &[([i32; 3], (B, u8))], k: B| b.iter().filter(|(_, c)| c.0 == k).count();
        for style in [Style::Plains, Style::Desert, Style::Savanna, Style::Snowy, Style::Taiga] {
            assert_eq!(heads(&blocks(style, seed_of(style, Lodge::Small))), 1, "{style:?}");
            assert_eq!(heads(&blocks(style, seed_of(style, Lodge::Medium))), 2, "{style:?}");
            for p in [ARMORER, CARTOGRAPHER, CLERIC, FISHERMAN, FLETCHER, LEATHERWORKER, LIBRARIAN, MASON, TOOLSMITH, WEAPONSMITH, BUTCHER, SHEPHERD] {
                let b = blocks(style, seed_of(style, Lodge::Work(p)));
                assert_eq!(heads(&b), 0, "{style:?} {p}");
                assert!(has(&b, job_site(p).unwrap()) >= 1, "{style:?} {p}");
            }
            let b = blocks(style, seed_of(style, Lodge::Pen));
            assert_eq!(has(&b, crate::woods::gate(style.wood())), 1);
            assert_eq!(has(&b, crate::woods::fence(style.wood())), 31);
            assert_eq!((heads(&b), has(&b, WATER)), (0, 2));
        }
        // La grande maison des plaines : quatre futons sur deux niveaux, une echelle ; ni grande maison ni ecurie ailleurs.
        let big = blocks(Style::Plains, seed_of(Style::Plains, Lodge::Big));
        assert_eq!((heads(&big), has(&big, ROPE_LADDER)), (4, 4));
        let stable = blocks(Style::Plains, seed_of(Style::Plains, Lodge::Stable));
        assert_eq!((heads(&stable), has(&stable, Style::Plains.palette().roof)), (0, 45));
        assert!((0..20_000).all(|s| !matches!(lodge(Style::Taiga, s), Lodge::Big | Lodge::Stable)));
        // Les poids : un quart de petites maisons dans les plaines (16 sur 64), plus de bergers dans la savane.
        let share = |style: Style, k: Lodge| (0..64_000u32).filter(|s| lodge(style, *s) == k).count() as f64 / 64_000.0;
        assert!((share(Style::Plains, Lodge::Small) - 0.25).abs() < 0.01);
        assert!(share(Style::Savanna, Lodge::Work(SHEPHERD)) > 3.0 * share(Style::Plains, Lodge::Work(SHEPHERD)));
        // Les betes : le berger a son mouton, le boucher une vache, un cochon ou un mouton ; un enclos jusqu'a trois.
        let shep = lodge_animals(Style::Plains, seed_of(Style::Plains, Lodge::Work(SHEPHERD)));
        assert_eq!(shep.iter().map(|a| a.1).collect::<Vec<_>>(), vec![crate::mobs::SHEEP]);
        let farm = [crate::mobs::COW, crate::mobs::PIG, crate::mobs::UMA, crate::mobs::SHEEP];
        let pens: Vec<u32> = (0..200_000u32).filter(|s| lodge(Style::Plains, *s) == Lodge::Pen).take(300).collect();
        let animals: Vec<crate::mobs::Espece> = pens.iter().flat_map(|s| lodge_animals(Style::Plains, *s)).map(|a| a.1).collect();
        assert!(animals.iter().all(|k| farm.contains(k)));
        assert!(farm.iter().all(|k| animals.contains(k)), "chaque bete de l'enclos sort un jour");
        assert!(pens.iter().all(|s| lodge_animals(Style::Plains, *s).len() <= 3));
        // Dans un vrai village : plusieurs genres de parcelles, et des betes parmi les habitants.
        let seed = crate::gen::Seed::new(20251, 4);
        let villages = sites_in(seed, &[haichi::VILLAGES], 0, 0, 4000);
        let kinds: std::collections::HashSet<_> = villages.iter().flat_map(|l| l.pieces.iter().filter(|p| p.t == P_HOUSE).map(|p| lodge(l.style, p.seed))).collect();
        assert!(kinds.len() >= 5, "{kinds:?}");
        let mut beasts = 0;
        for l in villages.iter().take(6) {
            let (lo, hi) = l.bounds();
            for cx in lo[0].div_euclid(16)..=hi[0].div_euclid(16) {
                for cz in lo[1].div_euclid(16)..=hi[1].div_euclid(16) {
                    beasts += layout_residents(seed, l, cx, cz).iter().filter(|r| farm.contains(&r.1)).count();
                }
            }
        }
        assert!(beasts > 0);
        // En generation 2, rien ne change.
        let old = crate::gen::Seed::new(20251, 2);
        let l = sites_in(old, &[haichi::VILLAGES], 0, 0, 4000).into_iter().next().unwrap();
        assert!(l.pieces.iter().all(|p| layout_residents(old, &l, p.origin[0] >> 4, p.origin[2] >> 4).iter().all(|r| !farm.contains(&r.1))));
    }

    /// G74 : en generation 4, le terrain epouse les maisons du village dans sa densite (le Beardifier) : la barbe change
    /// la densite de leurs coins, et le sol est plein sous leur plancher.
    #[test]
    fn beard_is_in_the_density() {
        let seed = crate::gen::Seed::new(20251, 4);
        let villages = sites_in(seed, &[haichi::VILLAGES], 0, 0, 4000);
        assert!(!villages.is_empty());
        let (mut under, mut total, mut changed) = (0, 0, 0);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        for l in villages.iter().take(2) {
            for p in l.pieces.iter().filter(|p| p.t == P_HOUSE) {
                for (x, z) in [(p.lo[0], p.lo[2]), (p.hi[0], p.hi[2]), (p.lo[0], p.hi[2]), (p.hi[0], p.lo[2])] {
                    let (cx, cz) = (x.div_euclid(16), z.div_euclid(16));
                    let c = cache.entry((cx, cz)).or_insert_with(|| generate(0, seed, cx, cz));
                    let b = c.get(x.rem_euclid(16) as usize, (p.origin[1] - 1) as usize, z.rem_euclid(16) as usize);
                    total += 1;
                    under += (natural(b) || b == WATER) as usize;
                    let mut d = crate::chikei::column_density(seed, x, z);
                    changed += beard_column(&beard_parts(seed, cx, cz), x, z, &mut d) as usize;
                }
            }
        }
        assert!(total >= 8 && under * 10 >= total * 9, "{under}/{total}");
        assert_eq!(changed, total);
        // Rien hors de portee : une colonne a cent blocs de toute structure ne change pas.
        assert!(!beard_column(&Beard::default(), 0, 0, &mut [0.0; 8]));
    }

    /// G73 : de force (`/batir structure`), chaque genre se dresse depuis n'importe quel chunk, hors de ses pays, et
    /// s'inscrit dans un chunk deja ne ; pas dans un vieux monde.
    #[test]
    fn forced_layouts_stand_anywhere() {
        use Kind::*;
        let seed = crate::gen::Seed::new(20251, 4);
        for kind in [Village, Shrine, Kofun, Temple, Ruin, Hut, Kamakura, Yagura, Camp, Yashiki, Jingu, Ryugu, Kurayami, Dojo, Epave, Wako, Minasoko, Shukuba, Kozan] {
            let l = forced_layout(seed, kind, 3, -5).unwrap_or_else(|| panic!("{kind:?}"));
            assert_eq!(l.site.kind, kind);
            let (a0, b0, a1, b1) = layout_chunks(seed, &l);
            assert!(a0 <= a1 && b0 <= b1 && a1 - a0 < 20 && b1 - b0 < 20, "{kind:?} : {a0} {b0} {a1} {b1}");
        }
        let l = forced_layout(seed, Shrine, 0, 0).unwrap();
        let mut c = generate(0, seed, 0, 0);
        let before = c.b.clone();
        let hs = ground_heights(&c);
        place_layout(&mut c, seed, 0, 0, &hs, &l);
        assert!(c.b != before);
        assert!(forced_layout(SEED, Village, 0, 0).is_none());
    }

    /// Premiere region portant une structure du genre demande, en spirale autour de l'origine.
    fn find(kind: Kind) -> Site {
        (0..60)
            .flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)]))
            .find_map(|(rx, rz)| site(SEED, rx, rz).filter(|s| s.kind == kind))
            .unwrap_or_else(|| panic!("aucun {kind:?} trouve"))
    }

    /// Compte les blocs dans les chunks qui entourent un site.
    fn census(s: &Site) -> HashMap<B, usize> {
        let mut n = HashMap::new();
        for cz in (s.z - 40).div_euclid(16)..=(s.z + 40).div_euclid(16) {
            for cx in (s.x - 40).div_euclid(16)..=(s.x + 40).div_euclid(16) {
                for b in generate(0, SEED, cx, cz).b {
                    *n.entry(b).or_insert(0) += 1;
                }
            }
        }
        n
    }

    // Les pieces des structures se verifient sur le relief de la generation 2, ou leurs places sont connues ; la
    // generation 3 garde les memes regles d'assemblage.
    const DEEP: crate::gen::Seed = crate::gen::Seed::new(20251, 2);

    /// Un bloc et sa meta, en engendrant (et gardant) son chunk.
    /// E6d : la yagura des ronin se dresse loin des villages, dans ses pays : la tour (socle de pierre, echelle de corde
    /// jusqu'a la plate-forme, coffre au horagai), deux a quatre abords sans chevauchement ; le Nio dans sa cage ; seul
    /// le nobushi nait dans sa boite.
    #[test]
    fn yagura_of_the_ronin() {
        use crate::woods::{self as w, id};
        let mut cache = HashMap::new();
        let all = sites_in(DEEP, &[haichi::OUTPOSTS], 0, 0, 16000);
        assert!(all.len() >= 3, "{} yagura", all.len());
        for l in &all {
            assert!(outpost_land(crate::gen::pays_at(DEEP, l.site.x, l.site.z)));
            assert!((3..=5).contains(&l.pieces.len()), "{} pieces", l.pieces.len());
            assert_eq!(l.pieces[0].t, P_YAGURA);
            for (i, a) in l.pieces.iter().enumerate() {
                for b in &l.pieces[i + 1..] {
                    assert!(a.hi[0] < b.lo[0] || b.hi[0] < a.lo[0] || a.hi[2] < b.lo[2] || b.hi[2] < a.lo[2], "chevauchement");
                }
            }
            // A plus de dix chunks de tout village (exclusion_zone).
            let (cx, cz) = (l.site.x.div_euclid(16), l.site.z.div_euclid(16));
            assert!(haichi::starts_in(DEEP.n, haichi::VILLAGES, cx - 10, cz - 10, cx + 10, cz + 10).is_empty());
        }
        let l = &all[0];
        let p = l.pieces[0];
        let at = |c: &mut HashMap<(i32, i32), Chunk>, d: [i32; 3]| block_at(c, p.world(d));
        assert_eq!(at(&mut cache, [0, 0, 0]).0, COBBLE);
        assert_eq!(at(&mut cache, [0, 1, -3]).0, AIR, "la porte");
        assert_eq!(at(&mut cache, [3, 8, 3]).0, id(w::LOG, w::KEYAKI));
        for dy in 1..=15 {
            assert_eq!(at(&mut cache, [0, dy, 2]).0, ROPE_LADDER, "l'echelle a {dy}");
        }
        assert_eq!(at(&mut cache, [4, 15, 0]).0, id(w::PLANKS, w::SHIRAKABA), "la plate-forme en encorbellement");
        assert_eq!(at(&mut cache, [-2, 16, -2]), (CHEST, LOOT_OUTPOST));
        assert_eq!(at(&mut cache, [0, 21, 0]).0, BRICK);
        let loot = crate::gen::chest_loot(0, DEEP, p.world([-2, 16, -2]), LOOT_OUTPOST);
        assert!(loot.iter().flatten().any(|st| st.id == crate::items::HORAGAI && st.art < 4));
        // Le sol affleure le socle.
        let g = ground_at(&mut cache, p.origin[0] + 6, p.origin[1] + 4, p.origin[2]);
        assert!((g - p.origin[1]).abs() <= 1, "sol {g} socle {}", p.origin[1]);
        // Le Nio en cage, debout dans la cage, pas fabrique.
        let caged = all.iter().find_map(|l| l.pieces.iter().find(|q| q.t == P_ORI).copied()).expect("une cage du Nio");
        let folk = residents(DEEP, caged.origin[0].div_euclid(16), caged.origin[2].div_euclid(16));
        let nio = folk.iter().find(|(_, k)| *k == crate::mobs::NIO).expect("le Nio");
        assert_eq!(block_at(&mut cache, [nio.0[0].floor() as i32, nio.0[1] as i32 - 1, nio.0[2].floor() as i32]).0, id(w::PLANKS, w::KEYAKI));
        assert_eq!(block_at(&mut cache, caged.world([2, 2, 0])).0, id(w::FENCE, w::KEYAKI));
        // La boite : le pied de la tour et le haut d'un abord en sont ; pas un point a 60 blocs.
        let inside = p.world([0, 1, 0]);
        assert!(in_outpost(DEEP, inside[0], inside[1], inside[2]));
        assert!(!in_outpost(DEEP, inside[0] + 60, inside[1], inside[2] + 60));
        assert!(!in_outpost(DEEP, inside[0], inside[1] + 40, inside[2]));
    }

    /// G90 : les torii en ruine de la generation 4 ont treize dessins, comme les gabarits de Minecraft (dix, et trois
    /// geants un sur vingt), dont des couches ; aucun n'est jamais entier. La roche de Yomi se repand selon la
    /// distance de Manhattan et coule sous le sol.
    #[test]
    fn the_ruined_portals_have_minecraft_s_designs() {
        assert_eq!(RUIN_DESIGNS.iter().filter(|d| !d.giant).count(), 10);
        assert_eq!(RUIN_DESIGNS.iter().filter(|d| d.giant).count(), 3);
        assert!(RUIN_DESIGNS.iter().filter(|d| d.lying).count() >= 3);
        for d in &RUIN_DESIGNS {
            for seed in 0..200u32 {
                let n = (d.a - d.eave - 1..=d.b + d.eave + 1).flat_map(|dx| (0..=d.top).map(move |dy| (dx, dy))).filter(|&(dx, dy)| d.frame(dx, dy, seed) == Some(true)).count() as i32;
                assert!(n < d.full(), "{d:?} entier");
                assert!(n >= 2, "{d:?} : {n} cases");
            }
        }
        // Avant la generation 4, le seul dessin de sa taille ; ensuite, les treize, a parts egales.
        let seen: std::collections::HashSet<_> = (0..4000u32).map(|k| ruin_design(k % 20 == 7, true, k << 14)).collect();
        assert_eq!(seen.len(), 13);
        assert_eq!(ruin_design(false, false, 12345 << 16), RUIN_DESIGNS[0]);
        assert_eq!(ruin_design(true, false, 12345 << 16), RUIN_DESIGNS[10]);

        let seed = crate::gen::Seed::new(20251, 4);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut at = |p: [i32; 3]| {
            let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, seed, p[0].div_euclid(16), p[2].div_euclid(16)));
            c.get(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize)
        };
        let ruins = sites_in(seed, &[haichi::RUINED_PORTALS], 0, 0, 6000);
        let mut lying = 0;
        let mut checked = 0;
        for l in ruins.iter().take(12) {
            let p = l.pieces[0];
            assert_eq!(p.hi[0] - p.lo[0], 30, "la roche va jusqu'a 13 cases");
            let d = ruin_design(ruin_giant(&p), true, p.seed);
            let mut obsidian = 0;
            let mut levels = std::collections::HashSet::new();
            let mut rock = 0;
            for y in p.origin[1] - 12..=p.origin[1] + 10 {
                for x in p.lo[0]..=p.hi[0] {
                    for z in p.lo[2]..=p.hi[2] {
                        let b = at([x, y, z]);
                        if b == OBSIDIAN || b == crate::tamashii::NAMIDA {
                            obsidian += 1;
                            levels.insert(y);
                        }
                        if b == ABYSS_ROCK || b == crate::awa::ARDENT {
                            rock += 1;
                        }
                    }
                }
            }
            assert!(obsidian >= 3 && obsidian <= d.full() + 1, "{d:?} : {obsidian} obsidiennes");
            assert!(rock >= 25, "{d:?} : {rock} roches de Yomi");
            if d.lying {
                lying += 1;
            } else {
                assert!(levels.len() as i32 >= d.top - 1, "{d:?} debout : {levels:?}");
            }
            checked += 1;
        }
        assert!(checked >= 8, "{checked} torii");
        assert!(lying >= 1, "un torii couche");
    }

    /// E6e : les torii en ruine de la generation 2 prennent la sorte de leur pays ; chacun a de l'obsidienne mais jamais
    /// un cadre entier, son coffre au butin de l'or, son sol de roche de Yomi ; l'ensable a le pied sous le sable, le
    /// souterrain est sous la terre dans sa poche d'air, l'englouti sous l'eau, l'envahi porte des lianes. Le puits du
    /// desert garde son eau et son sable a fouiller ; le campement abandonne, son irori eteint et son coffre.
    #[test]
    fn ruins_wells_and_camps() {
        let mut cache = HashMap::new();
        let ruins = sites_in(DEEP, &[haichi::RUINED_PORTALS], 0, 0, 9000);
        let mut seen = std::collections::HashSet::new();
        for l in &ruins {
            let p = l.pieces[0];
            let kind = RUIN_KINDS[p.depth as usize];
            assert!(kind == ruin_kind(l.pays, 0) || kind == ruin_kind(l.pays, 1) || matches!(kind, RuinKind::Surface | RuinKind::Sunken), "{kind:?} au pays {:?}", l.pays);
            if !seen.insert(kind) {
                continue;
            }
            let giant = ruin_giant(&p);
            let mut count = HashMap::new();
            let mut chest = None;
            for y in p.origin[1] - 3..=p.origin[1] + 14 {
                for x in p.lo[0]..=p.hi[0] {
                    for z in p.lo[2]..=p.hi[2] {
                        let (b, m) = block_at(&mut cache, [x, y, z]);
                        *count.entry(b).or_insert(0) += 1;
                        if b == CHEST && m == LOOT_RUIN {
                            chest = Some([x, y, z]);
                        }
                    }
                }
            }
            let obsidian = count.get(&OBSIDIAN).copied().unwrap_or(0);
            let full = if giant { 22 } else { 14 };
            assert!((4..full + 2).contains(&obsidian), "{kind:?} : {obsidian} obsidiennes");
            assert!(count.get(&ABYSS_ROCK).copied().unwrap_or(0) >= 6, "{kind:?} : la roche de Yomi");
            let chest = chest.unwrap_or_else(|| panic!("{kind:?} : le coffre"));
            let loot = crate::gen::chest_loot(0, DEEP, chest, LOOT_RUIN);
            assert!(loot.iter().flatten().count() >= 1);
            let surface = crate::chikei::top_at(DEEP, p.origin[0], p.origin[2]);
            match kind {
                RuinKind::Buried => assert!(p.origin[1] < surface, "ensable"),
                RuinKind::Underground | RuinKind::Mountain => {
                    assert!(p.origin[1] + 8 < surface, "dans la roche");
                    assert_eq!(block_at(&mut cache, p.world([0, 2, 1])).0, AIR, "la poche d'air");
                }
                RuinKind::Drowned => assert_eq!(block_at(&mut cache, p.world([0, 5, 0])).0, WATER, "sous l'eau"),
                RuinKind::Overgrown => assert!(count.get(&TSUTA).copied().unwrap_or(0) >= 1, "des lianes"),
                _ => {}
            }
        }
        assert!(seen.len() >= 5, "sortes rencontrees : {seen:?}");

        // Le puits du desert.
        let well = (-400..400)
            .flat_map(|cz| (-400..400).map(move |cx| (cx, cz)))
            .filter(|&(cx, cz)| hash(cx, 1913, cz, DEEP.wrapping_add(1913)) % 1000 == 0)
            .find_map(|(cx, cz)| {
                let c = generate(0, DEEP, cx, cz);
                (0..16 * 16 * H).find(|i| c.b[*i] == crate::hakkutsu::HORI_SUNA && c.m[*i] == crate::hakkutsu::meta(crate::hakkutsu::WELL)).map(|i| (c, i))
            });
        let (c, i) = well.expect("un puits du desert");
        let (lx, y, lz) = (i % 16, i / 256, (i / 16) % 16);
        let water = (0..4).filter_map(|k| y.checked_add(k)).any(|yy| c.get(lx, yy, lz) == WATER);
        assert!(water, "de l'eau au-dessus du sable a fouiller");
        assert!(c.b.iter().filter(|b| **b == crate::ishi::block(crate::ishi::SAGAN)).count() >= 40);

        // Le campement abandonne.
        let s = super::find(DEEP, Kind::Camp, 0, 0, 16000).expect("un campement");
        let p = layout_of(DEEP, &s).unwrap().pieces[0];
        assert!(camp_land(crate::gen::pays_at(DEEP, s.x, s.z)));
        assert_eq!(block_at(&mut cache, p.world([0, 1, 0])), (IRORI, 0), "l'irori eteint");
        assert_eq!(block_at(&mut cache, p.world([-4, 1, -5])), (CHEST, LOOT_CAMP));
        assert_eq!(block_at(&mut cache, p.world([-4, 2, -3])).0, crate::dyes::wool(crate::dyes::BROWN));
        assert!(crate::gen::chest_loot(0, DEEP, p.world([-4, 1, -5]), LOOT_CAMP).iter().flatten().count() >= 1);
        // G7 : il garde la carte d'un autre campement, et parfois une carte plus lointaine.
        let loot = crate::gen::chest_loot(0, DEEP, p.world([-4, 1, -5]), LOOT_CAMP);
        assert!(loot.iter().flatten().any(|s| s.id == crate::items::EZU_SHIRO && crate::ezu::kind_of(s.art) == crate::ezu::CAMP));
        let far = (0..200).filter(|k| crate::gen::chest_loot(0, DEEP, [*k, 70, 0], LOOT_CAMP).iter().flatten().filter(|s| s.id == crate::items::EZU_SHIRO).count() == 2).count();
        assert!((25..80).contains(&far), "une fois sur quatre : {far}");
    }

    /// G91 : en generation 4, le yashiki est le manoir de Minecraft (`yakata`) : pose au plus bas de son carre de cinq,
    /// jamais sous la cote 60 de Minecraft, dans six chunks autour de son depart ; la porte de son genkan, ses murs de
    /// shikkui, ses coffres garnis, ses fondations ; ses gens debout dans leurs salles.
    #[test]
    fn the_minecraft_mansion() {
        let seed = crate::gen::Seed::current(20251);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut block_at = |_: &mut (), p: [i32; 3]| {
            let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, seed, p[0].div_euclid(16), p[2].div_euclid(16)));
            let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let s = super::find(seed, Kind::Yashiki, 0, 0, 40000).expect("un yashiki");
        let l = layout_of(seed, &s).unwrap();
        let p = l.pieces[0];
        assert!(p.origin[1] >= 124);
        let (a0, b0, a1, b1) = layout_chunks(seed, &l);
        let (sx, sz) = (s.x.div_euclid(16), s.z.div_euclid(16));
        assert!(sx - a0 <= 6 && a1 - sx <= 6 && sz - b0 <= 6 && b1 - sz <= 6, "{:?}", (a0, b0, a1, b1, sx, sz));
        let m = crate::yakata::mansion(p.seed, p.origin, p.rot);
        let e = m.pieces.iter().find(|q| q.kind == crate::yakata::kind::ENTRANCE).unwrap();
        assert_eq!(block_at(&mut (), e.world([16, 2, 7])).0, AIR, "la porte");
        assert_eq!(block_at(&mut (), e.world([16, 2, 2])).0, crate::dyes::concrete(crate::dyes::WHITE), "le shikkui");
        assert_eq!(block_at(&mut (), e.world([0, 0, 3])).0, crate::woods::id(crate::woods::PLANKS, crate::woods::KEYAKI), "le plancher");
        let below = block_at(&mut (), e.world([8, -1, 3])).0;
        assert!(below == COBBLE || natural(below), "les fondations : {below}");
        let chests: Vec<_> = m.cells.values().flatten().filter(|(_, c)| c.0 == CHEST).map(|(w, _)| *w).collect();
        assert!(chests.len() >= 2);
        for w in chests.iter().take(4) {
            let (b, meta) = block_at(&mut (), *w);
            assert_eq!((b, meta), (CHEST, LOOT_MANSION));
            assert!(crate::gen::chest_loot(0, seed, *w, LOOT_MANSION).iter().flatten().count() >= 1);
        }
        let mut folk = 0;
        for cz in b0..=b1 {
            for cx in a0..=a1 {
                for (q, _) in residents(seed, cx, cz) {
                    let feet = [q[0].floor() as i32, q[1] as i32, q[2].floor() as i32];
                    assert_eq!(block_at(&mut (), feet).0, AIR, "debout en {feet:?}");
                    assert_ne!(block_at(&mut (), [feet[0], feet[1] - 1, feet[2]]).0, AIR, "sur le sol en {feet:?}");
                    folk += 1;
                }
            }
        }
        assert_eq!(folk, m.dwellers.len());
    }

    /// G92 : en generation 4, le campement abandonne est celui de Minecraft (`nojuku`) : dans l'un de ses dix-huit pays,
    /// la tente et son campement, leur coffre et leurs tonneaux garnis, le foyer, les zabuton aux places des coussins.
    #[test]
    fn the_minecraft_abandoned_camp() {
        let seed = crate::gen::Seed::current(20251);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut block_at = |p: [i32; 3]| {
            let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, seed, p[0].div_euclid(16), p[2].div_euclid(16)));
            let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let all = sites_in(seed, &[haichi::CAMPS], 0, 0, 6000);
        assert!(all.len() >= 3, "{} campements", all.len());
        for l in &all {
            assert!(crate::nojuku::variant(l.pays).is_some(), "{:?}", l.pays);
            assert_eq!(l.pieces.iter().filter(|p| p.t == P_NOJUKU).count(), 2);
        }
        let l = &all[0];
        let (mut boxes, mut folk) = (0, 0);
        for p in l.pieces.iter().filter(|p| p.t == P_NOJUKU) {
            let t = crate::nojuku::tpl((p.seed & 0xffff) as u16);
            for (b, barrel) in t.boxes {
                let got = block_at(p.world(*b));
                if *barrel {
                    assert_eq!((got.0, got.1 >> 4), (crate::blocks::TARU, crate::nojuku::BARREL_LOOT));
                } else {
                    assert_eq!(got, (CHEST, crate::nojuku::LOOT_CHEST));
                    assert!(crate::gen::chest_loot(0, seed, p.world(*b), crate::nojuku::LOOT_CHEST).iter().flatten().count() >= 7);
                }
                boxes += 1;
            }
            for f in t.fires {
                assert_eq!(block_at(p.world(*f)).0, IRORI);
            }
            folk += t.cushions.len();
        }
        assert!(boxes >= 2);
        let (a0, b0, a1, b1) = layout_chunks(seed, l);
        let zabuton: usize = (b0..=b1).flat_map(|cz| (a0..=a1).map(move |cx| (cx, cz))).map(|(cx, cz)| residents(seed, cx, cz).iter().filter(|r| r.1 == crate::mobs::ZABUTON).count()).sum();
        assert!(zabuton >= folk, "{zabuton} zabuton pour {folk} coussins");
    }

    /// G94 : en generation 4, la cite de Kurayami est l'ancient_city de Minecraft : dans le gouffre (au milieu du hall,
    /// a la cote 37), le hall de l'Ōmon et son ardoise scellee, des coffres a la table de la cite, des plaques de
    /// mousse et des sakebi-goke qui appellent Kuraoni, posees dans le monde.
    #[test]
    fn the_minecraft_ancient_city() {
        use crate::kodai::{TEMPLATES, K_CENTER};
        let seed = crate::gen::Seed::current(20251);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut block_at = |p: [i32; 3]| {
            let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, seed, p[0].div_euclid(16), p[2].div_euclid(16)));
            let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let all = sites_in(seed, &[haichi::ANCIENT_CITIES], 0, 0, 12000);
        assert!(!all.is_empty());
        let l = &all[0];
        let hall = l.pieces[0];
        assert!(l.pieces.iter().all(|p| p.t == P_KODAI) && l.pieces.len() > 30, "{} pieces", l.pieces.len());
        assert_eq!(TEMPLATES[(hall.seed & 0xffff) as usize].kind, K_CENTER);
        let h = crate::chikei::top_at(seed, l.site.x, l.site.z);
        assert_eq!(crate::gen::cavern_at(seed, l.site.x, 37, l.site.z, h), crate::gen::Cavern::Kurayami);
        assert_eq!(block_at(hall.world([13, 10, 9])).0, crate::kurayami::FUIN, "un pilier de l'Ōmon");
        let (mut chests, mut found) = (0, 0);
        for p in &l.pieces {
            for (b, table) in TEMPLATES[(p.seed & 0xffff) as usize].boxes.iter().filter(|b| b.1 != 0) {
                chests += 1;
                let got = block_at(p.world(*b));
                found += (got.0 == CHEST && (got.1 == crate::kurayami::LOOT_CITY || got.1 == crate::kurayami::LOOT_ICEBOX) && (got.1 == crate::kurayami::LOOT_ICEBOX) == (*table == 2)) as usize;
            }
        }
        assert!(chests >= 3 && found * 4 >= chests * 3, "{found} coffres sur {chests}");
        let patches = kodai_patches(l);
        let shriek: Vec<_> = patches.iter().filter(|e| e.1 == crate::sasayaki::SAKEBI).collect();
        assert!(!shriek.is_empty() && shriek.iter().all(|e| e.2 == crate::sasayaki::SUMMON));
        let laid = patches.iter().take(40).filter(|e| block_at(e.0) == (e.1, e.2)).count();
        assert!(laid * 4 >= patches.len().min(40) * 3, "{laid} plaques posees");
    }

    /// G95 : en generation 4, le dōjō des épreuves est celui de Minecraft : sa salle du bout au coin du chunk, le pied de
    /// sa boite un cran sous une cote de 24 a 44 ; ses autels, coffres scelles, coffres et tonneaux a leurs places.
    #[test]
    fn the_minecraft_trial_chambers() {
        use crate::dojo::{TEMPLATES, K_END, T_BARREL, T_CHEST, T_SPAWNER, T_VAULT};
        let seed = crate::gen::Seed::current(20251);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut block_at = |p: [i32; 3]| {
            let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, seed, p[0].div_euclid(16), p[2].div_euclid(16)));
            let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let all = sites_in(seed, &[haichi::TRIAL_CHAMBERS], 0, 0, 4000);
        assert!(!all.is_empty());
        let l = &all[0];
        let first = l.pieces[0];
        assert!(l.pieces.iter().all(|p| p.t == P_DOJO4) && l.pieces.len() > 40, "{} pieces", l.pieces.len());
        assert_eq!(TEMPLATES[(first.seed & 0xffff) as usize].kind, K_END);
        assert!((24..=44).contains(&l.site.y) && first.origin[1] == l.site.y - 1);
        assert_eq!((first.origin[0].rem_euclid(16), first.origin[2].rem_euclid(16)), (0, 0));
        let (mut things, mut found, mut spawners) = (0, 0, 0);
        for p in &l.pieces {
            for (at, code, _, _) in TEMPLATES[(p.seed & 0xffff) as usize].things.iter().filter(|t| matches!(t.1, T_SPAWNER | T_VAULT | T_CHEST | T_BARREL)) {
                let want = match *code {
                    T_SPAWNER => crate::shiren::SHIREN,
                    T_VAULT => crate::shiren::HOKO,
                    T_CHEST => CHEST,
                    _ => TARU,
                };
                things += 1;
                spawners += (*code == T_SPAWNER) as usize;
                found += (block_at(p.world(*at)).0 == want) as usize;
            }
        }
        assert!(spawners >= 2 && found * 4 >= things * 3, "{found} sur {things}, {spawners} autels");
    }

    /// G93 : en generation 4, les ruines des pistes sont celles de Minecraft : la tour de depart quinze blocs sous la
    /// surface, son sommet aligne sur elle, des pieces qui ne se touchent pas (sauf les chambres dans la boite de leur
    /// grande salle), a 80 blocs de la tour au plus ; les murs de doro, et le gravier a fouiller compte piece par piece.
    #[test]
    fn the_minecraft_trail_ruins() {
        use crate::shukuba::{TEMPLATES, K_TOP, K_TOWER};
        let seed = crate::gen::Seed::current(20251);
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut block_at = |p: [i32; 3]| {
            let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, seed, p[0].div_euclid(16), p[2].div_euclid(16)));
            let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let all = sites_in(seed, &[haichi::TRAIL_RUINS], 0, 0, 6000);
        assert!(all.len() >= 2, "{} ruines", all.len());
        let kind = |p: &Placed| TEMPLATES[(p.seed & 0xffff) as usize].kind;
        for l in &all {
            let tower = l.pieces[0];
            assert!(l.pieces.iter().all(|p| p.t == P_ISEKI));
            assert_eq!(kind(&tower), K_TOWER);
            let mid = [(tower.lo[0] + tower.hi[0]) / 2, (tower.lo[2] + tower.hi[2]) / 2];
            assert!(crate::shukuba::land(crate::gen::pays_at(seed, mid[0], mid[1])));
            assert_eq!(tower.origin[1], crate::chikei::top_at(seed, mid[0], mid[1]) - 15);
            let top = l.pieces.iter().find(|p| kind(p) == K_TOP).expect("le sommet de la tour");
            assert_eq!((top.rot, top.lo[1]), (tower.rot, tower.hi[1] + 1));
            for (i, a) in l.pieces.iter().enumerate() {
                assert!(a.depth <= 7);
                assert!(a.lo[0] >= mid[0] - 80 && a.hi[0] <= mid[0] + 80 && a.lo[2] >= mid[1] - 80 && a.hi[2] <= mid[1] + 80);
                for b in &l.pieces[i + 1..] {
                    let touch = (0..3).all(|k| a.lo[k] <= b.hi[k] && b.lo[k] <= a.hi[k]);
                    let nested = (0..3).all(|k| a.lo[k] <= b.lo[k] && b.hi[k] <= a.hi[k]);
                    assert!(!touch || nested, "{a:?} {b:?}");
                }
            }
        }
        let l = all.iter().max_by_key(|l| l.pieces.len()).unwrap();
        assert!(l.pieces.len() >= 8, "{} pieces", l.pieces.len());
        let tower = l.pieces[0];
        let mud = crate::ishi::block(crate::ishi::DORO_BRIQUES);
        let wall = block_at(tower.world([0, 5, 1])).0;
        assert!(wall == mud || wall == crate::blocks::DORO_KATAME, "le mur de la tour : {wall}");
        let (mut want, mut dig) = (0, 0);
        for p in &l.pieces {
            want += crate::shukuba::finds((p.seed & 0xffff) as u16, p.seed).len();
            for x in p.lo[0]..=p.hi[0] {
                for z in p.lo[2]..=p.hi[2] {
                    for y in p.lo[1]..=p.hi[1] {
                        dig += (block_at([x, y, z]).0 == crate::hakkutsu::HORI_JARI) as usize;
                    }
                }
            }
        }
        assert!(want >= 20 && dig * 4 >= want * 3, "{dig} a fouiller pour {want}");
    }

    /// E6f : le yashiki hante se dresse dans les bois sombres : deux ou trois etages de salles, toutes reliees a
    /// l'echelle sauf la salle secrete ; l'entree au sud, l'echelle d'etage en etage, les toits de tuiles, les
    /// fondations ; ses sanzoku, onmyoji et kesaran ; ses coffres.
    #[test]
    fn the_haunted_yashiki() {
        let mut cache = HashMap::new();
        let s = super::find(DEEP, Kind::Yashiki, 0, 0, 40000).expect("un yashiki");
        assert!(matches!(crate::gen::pays_at(DEEP, s.x, s.z), crate::pays::Pays::DarkForest | crate::pays::Pays::PaleGarden));
        let p = layout_of(DEEP, &s).unwrap().pieces[0];
        let plan = yashiki_plan(p.seed);
        assert!((2..=3).contains(&plan.floors) && (4..=YASHIKI_MAX).contains(&plan.w) && (4..=YASHIKI_MAX).contains(&plan.d));
        let mut rooms = HashMap::new();
        for f in 0..plan.floors {
            assert!(plan.room(f, plan.stair.0, plan.stair.1).is_some(), "l'echelle a l'etage {f}");
            let cells: Vec<bool> = (0..plan.d).flat_map(|j| (0..plan.w).map(move |i| (i, j))).map(|(i, j)| plan.room(f, i, j).is_some_and(|r| r != Room::Secret)).collect();
            let linked = reach(&cells, plan.w, plan.d, plan.stair, None);
            assert_eq!(cells, linked, "a l'etage {f}, tout est relie");
            for j in 0..plan.d {
                for i in 0..plan.w {
                    if let Some(r) = plan.room(f, i, j) {
                        *rooms.entry(r).or_insert(0) += 1;
                        assert!(f == 0 || plan.room(f - 1, i, j).is_some(), "rien ne flotte");
                    }
                }
            }
        }
        assert_eq!(rooms.get(&Room::Secret).copied(), Some(1), "{rooms:?}");
        assert!(rooms.len() >= 5, "{rooms:?}");
        let at = |c: &mut HashMap<(i32, i32), Chunk>, d: [i32; 3]| block_at(c, p.world(d));
        let (dx, (sx, sz)) = (plan.door * 8, plan.stair);
        assert_eq!(at(&mut cache, [dx + 3, 1, 0]).0, AIR, "l'entree");
        assert_eq!(at(&mut cache, [dx + 1, 1, 0]).0, crate::dyes::concrete(crate::dyes::WHITE), "le shikkui");
        assert_eq!(at(&mut cache, [dx, 2, 0]).0, crate::woods::id(crate::woods::LOG, crate::woods::KEYAKI), "le poteau");
        for ly in 1..=(plan.floors - 1) * 6 {
            assert_eq!(at(&mut cache, [sx * 8 + 1, ly, sz * 8 + 6]).0, ROPE_LADDER, "l'echelle a {ly}");
        }
        let top = plan.top(sx, sz).unwrap();
        assert_eq!(at(&mut cache, [sx * 8 + 4, (top + 1) * 6 + 4, sz * 8 + 4]).0, KAWARA_SLAB, "le faite");
        assert_eq!(at(&mut cache, [sx * 8 + 2, (top + 1) * 6 + 2, sz * 8 + 4]).0, BRICK, "le toit");
        let below = at(&mut cache, [dx + 4, -1, 4]).0;
        assert!(below == COBBLE || natural(below), "les fondations : {below}");
        // Les gens.
        let mut folk = HashMap::new();
        for cz in p.lo[2].div_euclid(16)..=p.hi[2].div_euclid(16) {
            for cx in p.lo[0].div_euclid(16)..=p.hi[0].div_euclid(16) {
                for (q, k) in residents(DEEP, cx, cz) {
                    *folk.entry(k).or_insert(0) += 1;
                    let fl = block_at(&mut cache, [q[0].floor() as i32, q[1] as i32 - 1, q[2].floor() as i32]).0;
                    assert!(matches!(fl, TATAMI) || crate::woods::form(fl) == Some(crate::woods::PLANKS), "debout sur le plancher : {fl}");
                }
            }
        }
        assert!(folk.keys().all(|k| matches!(*k, crate::mobs::SANZOKU | crate::mobs::ONMYOJI | crate::mobs::KESARAN)));
        assert!(folk.get(&crate::mobs::SANZOKU).copied().unwrap_or(0) >= 1, "{folk:?}");
        let (w, d) = (plan.w, plan.d);
        let chest = (0..plan.floors).flat_map(|f| (0..d).flat_map(move |j| (0..w).map(move |i| (f, i, j)))).find(|&(f, i, j)| matches!(plan.room(f, i, j), Some(Room::Storage | Room::Webs))).map(|(f, i, j)| [i * 8 + 6, f * 6 + 1, j * 8 + 7]);
        if let Some(c) = chest {
            assert_eq!(at(&mut cache, c), (CHEST, LOOT_MANSION));
            assert!(crate::gen::chest_loot(0, DEEP, p.world(c), LOOT_MANSION).iter().flatten().count() >= 1);
        }
    }

    fn block_at(cache: &mut HashMap<(i32, i32), Chunk>, p: [i32; 3]) -> (B, u8) {
        let c = cache.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_insert_with(|| generate(0, DEEP, p[0].div_euclid(16), p[2].div_euclid(16)));
        let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
        (c.b[i], c.m[i])
    }

    /// Le plus haut bloc plein sous `y` de la colonne.
    fn ground_at(cache: &mut HashMap<(i32, i32), Chunk>, x: i32, y: i32, z: i32) -> i32 {
        (0..=y).rev().find(|yy| natural(block_at(cache, [x, *yy, z]).0) || block_at(cache, [x, *yy, z]).0 == PLANKS).unwrap()
    }

    /// E7d : le dōjō des épreuves se creuse sous terre, son plancher entre les cotes 24 et 44 : l'autel du kamaitachi
    /// au milieu de la grande salle, huit autres dans les quatre salles, six coffres scelles et six maudits.
    #[test]
    fn the_dojo_of_trials() {
        let all = sites_in(DEEP, &[haichi::TRIAL_CHAMBERS], 0, 0, 3000);
        assert!(all.len() >= 3, "{} dōjō", all.len());
        let l = &all[0];
        assert!((24..=44).contains(&l.site.y));
        let p = l.pieces[0];
        let mut cache = HashMap::new();
        let (mut spawners, mut vaults, mut ominous) = (0, 0, 0);
        for a in 0..64 {
            for b in 0..64 {
                for y in 1..=2 {
                    let (blk, m) = block_at(&mut cache, p.world([a, y, b]));
                    spawners += (blk == crate::shiren::SHIREN) as u32;
                    if blk == crate::shiren::HOKO {
                        vaults += 1;
                        ominous += crate::shiren::vault_ominous(m) as u32;
                    }
                }
            }
        }
        assert_eq!((spawners, vaults, ominous), (9, 12, 6));
        let breeze = block_at(&mut cache, p.world([31, 2, 31]));
        assert_eq!(breeze, (crate::shiren::SHIREN, crate::shiren::spawner_meta(crate::shiren::BREEZE, false)));
        assert_eq!(block_at(&mut cache, p.world([31, 3, 18])).0, AIR, "un couloir");
    }

    /// E7e : les epaves de kitamaebune, au fond de la mer (pleines d'eau) ou echouees sur la plage, leurs coffres selon
    /// la part qui reste ; le coffre des wako, enterre au bas du sable d'une plage.
    #[test]
    fn the_wrecks_and_the_wako_chest() {
        let all = sites_in(DEEP, &[haichi::SHIPWRECKS], 0, 0, 3000);
        assert!(all.len() >= 8, "{} epaves", all.len());
        let mut cache = HashMap::new();
        let mut kinds = std::collections::HashSet::new();
        for l in all.iter().filter(|l| {
            let (lo, hi) = l.bounds();
            near_area(DEEP, lo[0], lo[1], hi[0], hi[1]).len() == 1
        }).take(6) {
            let p = l.pieces[0];
            let v = crate::nanpa::VARIANTS[p.depth as usize];
            kinds.insert(l.pays.is_ocean());
            let (mut chests, mut water) = (0, 0);
            for x in crate::nanpa::LO[0]..=crate::nanpa::HI[0] {
                for y in crate::nanpa::LO[1]..=crate::nanpa::HI[1] {
                    for z in crate::nanpa::LO[2]..=crate::nanpa::HI[2] {
                        let w = p.world([x, y, z]);
                        if !(1..H as i32).contains(&w[1]) {
                            continue;
                        }
                        let (b, m) = block_at(&mut cache, w);
                        if b == CHEST && (crate::nanpa::LOOT_MAP..=crate::nanpa::LOOT_TREASURE).contains(&m) {
                            chests += 1;
                        }
                        water += (b == WATER && crate::nanpa::cell(x, y, z, p.depth, p.seed).is_some()) as u32;
                    }
                }
            }
            let want = match v.part {
                crate::nanpa::Part::Full => 3,
                crate::nanpa::Part::Front => 1,
                crate::nanpa::Part::Back => 2,
            };
            assert_eq!(chests, want, "{v:?} en {:?}", p.origin);
            if l.pays.is_ocean() && p.origin[1] + 10 < DEEP.sea() {
                assert!(water > 20, "une coque noyee : {water}");
            }
        }
        assert!(kinds.contains(&true));
        let wako = sites_in(DEEP, &[haichi::BURIED_TREASURES], 0, 0, 3000);
        assert!(!wako.is_empty());
        let s = wako[0].site;
        let found = (2..=s.y).find(|y| block_at(&mut cache, [s.x, *y, s.z]) == (CHEST, crate::nanpa::LOOT_WAKO));
        let y = found.expect("le coffre des wako");
        assert!(y < s.y, "enterre");
        assert_eq!(super::find(DEEP, Kind::Wako, s.x + 40, s.z, 800).map(|f| (f.x, f.z)), Some((s.x, s.z)));
    }

    /// E7f : les torii engloutis au fond des mers : grands sanctuaires et leurs grappes, petites ruines seules ; la
    /// pierre selon la mer, les coffres, les funayurei.
    #[test]
    fn the_sunken_shrines_lie_under_the_sea() {
        let all = sites_in(DEEP, &[haichi::OCEAN_RUINS], 0, 0, 3000);
        assert!(all.len() >= 10, "{} ruines", all.len());
        assert!(all.iter().all(|l| l.pieces.iter().all(|p| p.origin[1] < DEEP.sea())));
        let big = all.iter().find(|l| l.pieces[0].t == P_UMI_BIG && l.pieces.len() >= 5).expect("un grand sanctuaire et sa grappe");
        assert!(all.iter().any(|l| l.pieces.len() == 1 && l.pieces[0].t == P_UMI));
        let mut cache = HashMap::new();
        let p = big.pieces[0];
        let warm = p.depth & crate::minasoko::WARM != 0;
        let (mut chests, mut stones) = (0, 0);
        for a in 0..16 {
            for b in 0..16 {
                for y in 0..=9 {
                    let (blk, m) = block_at(&mut cache, p.world([a, y, b]));
                    chests += (blk == CHEST && m == crate::minasoko::LOOT_BIG) as u32;
                    stones += (crate::ishi::of(blk).is_some_and(|(f, _)| if warm { (crate::ishi::SAGAN..=crate::ishi::SAGAN_LISSE).contains(&f) } else { (crate::ishi::ISHIGAKI..=crate::ishi::ISHIGAKI_SCULPTE).contains(&f) })) as u32;
                }
            }
        }
        assert!((1..=2).contains(&chests), "{chests} coffres");
        assert!(stones > 150, "{stones} pierres");
        let (cx, cz) = (p.world([7, 2, 8])[0].div_euclid(16), p.world([7, 2, 8])[2].div_euclid(16));
        assert!(residents(DEEP, cx, cz).iter().any(|r| r.1 == crate::mobs::FUNAYUREI));
    }

    /// E7g : le relais de poste enseveli, sa tour qui monte au sol, ses chemins et ses maisons comblees de gravier a
    /// fouiller ; les os de dragon pris dans la roche.
    #[test]
    fn the_buried_relays_and_the_dragon_bones() {
        let all = sites_in(DEEP, &[haichi::TRAIL_RUINS], 0, 0, 6000);
        assert!(all.len() >= 2, "{} relais", all.len());
        let l = &all[0];
        assert!(crate::shukuba::land(l.pays));
        let p = l.pieces[0];
        let mut cache = HashMap::new();
        let mud = crate::ishi::block(crate::ishi::DORO_BRIQUES);
        assert_eq!(block_at(&mut cache, p.world([3, 1, 0])).0, mud, "le mur de la tour");
        let top = ground_at(&mut cache, p.world([5, 0, 5])[0], H as i32 - 2, p.world([5, 0, 5])[2]);
        assert!((top - p.origin[1] - 16).abs() <= 6, "la tete de la tour pres du sol : {} et {}", p.origin[1], top);
        let dig = (-30..=30).flat_map(|a| (-30..=30).map(move |b| (a, b))).flat_map(|(a, b)| (0..4).map(move |y| [a, y, b])).filter(|d| block_at(&mut cache, p.world(*d)).0 == crate::hakkutsu::HORI_JARI).count();
        assert!(dig > 40, "{dig} a fouiller");
        // Les os de dragon : un chunk sur soixante-quatre en a, quelque part sous terre.
        let mut found = 0;
        for cx in 0..40 {
            for cz in 0..40 {
                if hash(cx, 6401, cz, DEEP.n.wrapping_add(6401)) % 64 == 0 {
                    let c = generate(0, DEEP, cx, cz);
                    found += c.b.iter().filter(|b| **b == BONE_BLOCK).count();
                }
            }
        }
        assert!(found > 40, "{found} os");
    }

    /// E7h : les galeries de mine de la generation 2 : etais de bois, rails, daihachi a malle ; les vieilles galeries ne
    /// se creusent plus.
    #[test]
    fn the_mines_of_the_second_generation() {
        let all = sites_in(DEEP, &[haichi::MINESHAFTS], 0, 0, 2500);
        assert!(all.len() >= 30, "{} mines", all.len());
        let l = all.iter().find(|l| l.pieces[0].depth == 0).unwrap();
        let p = l.pieces[0];
        let mine = crate::kozan::plan_cached(DEEP.n, p.origin[0] >> 4, p.origin[2] >> 4, DEEP.sea(), false);
        let fence = crate::woods::fence(crate::woods::HINOKI);
        let mut cache = HashMap::new();
        let mut posts = 0;
        for piece in mine.pieces.iter().take(6) {
            for x in piece.lo[0]..=piece.hi[0] {
                for z in piece.lo[2]..=piece.hi[2] {
                    for y in piece.lo[1]..=piece.hi[1] {
                        posts += (block_at(&mut cache, [x, y, z]).0 == fence) as u32;
                    }
                }
            }
        }
        assert!(posts >= 4, "{posts} poteaux");
        let carts: usize = all.iter().take(40).map(|l| {
            let p = l.pieces[0];
            crate::kozan::plan_cached(DEEP.n, p.origin[0] >> 4, p.origin[2] >> 4, DEEP.sea(), p.depth != 0).carts.len()
        }).sum();
        assert!(carts >= 3, "{carts} daihachi");
        let m = all.iter().take(40).find(|l| !crate::kozan::plan_cached(DEEP.n, l.pieces[0].origin[0] >> 4, l.pieces[0].origin[2] >> 4, DEEP.sea(), l.pieces[0].depth != 0).carts.is_empty()).unwrap();
        let mm = crate::kozan::plan_cached(DEEP.n, m.pieces[0].origin[0] >> 4, m.pieces[0].origin[2] >> 4, DEEP.sea(), m.pieces[0].depth != 0);
        let cart = mm.carts[0];
        assert!(residents(DEEP, cart[0].div_euclid(16), cart[2].div_euclid(16)).iter().any(|r| r.1 == crate::mobs::CHEST_CART));
    }

    /// E7c : la Cite de Kurayami s'etend au fond du gouffre, son plancher a la cote 37 : l'ardoise scellee de l'Ōmon,
    /// des coffres de la cite, la voute d'air ; aucun monstre n'y nait.
    #[test]
    fn the_city_of_kurayami() {
        let all = sites_in(DEEP, &[haichi::ANCIENT_CITIES], 0, 0, 20000);
        assert!(!all.is_empty(), "une cite");
        let l = &all[0];
        assert_eq!(l.site.y, crate::kurayami::FLOOR);
        let h = crate::chikei::top_at(DEEP, l.site.x, l.site.z);
        assert_eq!(crate::gen::cavern_at(DEEP, l.site.x, l.site.y, l.site.z, h), crate::gen::Cavern::Kurayami);
        let p = l.pieces[0];
        let mut cache = HashMap::new();
        let at = |c: &mut HashMap<(i32, i32), Chunk>, a: i32, y: i32, b: i32| block_at(c, p.world([a - 40, y, b - 40])).0;
        assert_eq!(at(&mut cache, 29, 10, 39), crate::kurayami::FUIN, "un pilier de l'Ōmon");
        assert_eq!(at(&mut cache, 40, 20, 40), crate::kurayami::FUIN, "sa traverse");
        assert_eq!(at(&mut cache, 39, 8, 39), AIR, "son arche");
        let mut chests = 0;
        for a in 0..80 {
            for b in 0..80 {
                for y in 1..=2 {
                    chests += (at(&mut cache, a, y, b) == CHEST) as u32;
                }
            }
        }
        assert!(chests >= 2, "{chests} coffres");
        let w = p.world([10 - 40, 3, 39 - 40]);
        assert!(in_city(DEEP, w[0], w[1], w[2]));
        assert!(!in_city(DEEP, w[0], w[1] + 40, w[2]));
    }

    /// E7b : le Ryūgū-jō se dresse en mer profonde, son plancher 24 blocs sous la mer : l'enceinte et sa porte, la
    /// chambre du tresor muree aux huit blocs d'or, le pavillon du sommet sous la surface, de l'eau partout ailleurs ;
    /// ses trois o-shachihoko ; seule sa boite est a lui.
    #[test]
    fn the_ryugu_jo() {
        let all = sites_in(DEEP, &[haichi::MONUMENTS], 0, 0, 16000);
        assert!(all.len() >= 2, "{} palais", all.len());
        for l in &all {
            assert!(matches!(crate::gen::pays_at(DEEP, l.site.x, l.site.z), crate::pays::Pays::DeepOcean | crate::pays::Pays::DeepLukewarmOcean | crate::pays::Pays::DeepColdOcean | crate::pays::Pays::DeepFrozenOcean));
            assert_eq!(l.site.y, DEEP.sea() - 24);
        }
        let p = all[0].pieces[0];
        let mut cache = HashMap::new();
        let at = |c: &mut HashMap<(i32, i32), Chunk>, a: i32, y: i32, b: i32| block_at(c, p.world([a - 29, y, b - 29])).0;
        let mut gold = 0;
        for a in 26..=31 {
            for b in 18..=23 {
                for y in 1..=5 {
                    gold += (at(&mut cache, a, y, b) == GOLD_BLOCK) as u32;
                }
            }
        }
        assert_eq!(gold, 8, "huit blocs d'or");
        let dark = crate::ishi::block(crate::ishi::RYUGU_SOMBRE);
        assert_eq!(at(&mut cache, 26, 3, 20), dark, "la chambre muree");
        assert_eq!(at(&mut cache, 0, 3, 10), crate::ishi::block(crate::ishi::RYUGU), "l'enceinte");
        assert_eq!(at(&mut cache, 28, 2, 57), WATER, "la porte");
        assert_eq!(at(&mut cache, 10, 5, 50), WATER, "la cour");
        assert_eq!(at(&mut cache, 28, 22, 22), dark, "le toit du pavillon");
        assert_eq!(block_at(&mut cache, p.world([0, 24, 0])).0, WATER, "sous la surface");
        let folk: Vec<_> = (p.lo[2].div_euclid(16)..=p.hi[2].div_euclid(16)).flat_map(|cz| (p.lo[0].div_euclid(16)..=p.hi[0].div_euclid(16)).flat_map(move |cx| residents(DEEP, cx, cz))).collect();
        assert_eq!(folk.iter().filter(|f| f.1 == crate::mobs::O_SHACHIHOKO).count(), 3);
        for (pos, _) in &folk {
            assert_eq!(block_at(&mut cache, [pos[0].floor() as i32, pos[1] as i32, pos[2].floor() as i32]).0, WATER, "dans l'eau");
        }
        let inside = p.world([10, 3, 10]);
        assert!(in_monument(DEEP, inside[0], inside[1], inside[2]));
        assert!(!in_monument(DEEP, inside[0], inside[1] + 30, inside[2]));
        assert!(!in_monument(DEEP, inside[0] + 100, inside[1], inside[2]));
    }

    /// E5 : le village de la generation 2 est assemble par pieces autour de son puits : des rues, des maisons tournees
    /// vers elles, aucune piece sur une autre, toutes dans le rayon ; chaque maison est entiere, tournee avec ses
    /// metas, et le sol affleure son plancher.
    #[test]
    fn deep_village_is_assembled_from_pieces() {
        let s = super::find(DEEP, Kind::Village, 0, 0, 6000).expect("un village");
        assert!(village_land(crate::gen::pays_at(DEEP, s.x, s.z)));
        let l = layout_of(DEEP, &s).unwrap();
        assert_eq!(l.pieces[0].t, P_CENTER);
        let count = |t: &[u16]| l.pieces.iter().filter(|p| t.contains(&p.t)).count();
        let houses = count(&[P_HOUSE]);
        assert!(count(&[P_STRAIGHT, P_SHORT, P_LEFT, P_RIGHT, P_CROSS, P_TEE]) >= 4, "{:?}", l.pieces);
        assert!(houses >= 3, "{houses} maisons");
        assert!(l.pieces.iter().all(|p| p.depth <= VILLAGE_DEPTH + 1));
        for (i, a) in l.pieces.iter().enumerate() {
            assert!((a.lo[0] - s.x).abs().max((a.hi[0] - s.x).abs()).max((a.lo[2] - s.z).abs()).max((a.hi[2] - s.z).abs()) <= VILLAGE_REACH);
            for b in &l.pieces[i + 1..] {
                assert!(!(a.lo[0] <= b.hi[0] && b.lo[0] <= a.hi[0] && a.lo[2] <= b.hi[2] && b.lo[2] <= a.hi[2]), "{a:?} sur {b:?}");
            }
        }
        let rots: std::collections::HashSet<u8> = l.pieces.iter().filter(|p| p.t == P_HOUSE).map(|p| p.rot).collect();
        assert!(rots.len() >= 2, "des maisons tournees de plusieurs cotes");
        let mut cache = HashMap::new();
        for h in homes(DEEP, &s) {
            // La porte donne sur une rue (ou la place).
            let front = h.world([0, 0, -5]);
            assert!(l.pieces.iter().any(|p| p.t < P_GATE && p.covers(front[0], front[2])), "maison sans rue : {h:?}");
            let at = |c: &mut HashMap<(i32, i32), Chunk>, d: [i32; 3]| block_at(c, h.world(d));
            let turn = |b: B, m: u8| crate::hinagata::turn_meta(b, m, 0, h.rot);
            assert_eq!(at(&mut cache, [2, 1, 1]), (BED, turn(BED, bed_meta(2, false))));
            assert_eq!(at(&mut cache, [2, 1, 2]), (BED, turn(BED, bed_meta(2, true))));
            assert_eq!(at(&mut cache, [-2, 1, 2]), (CHEST, LOOT_HOUSE));
            let pal = l.style.palette();
            assert_eq!(at(&mut cache, [0, 1, -3]), (pal.door, turn(DOOR, 2 << DOOR_FACING)));
            assert_eq!(at(&mut cache, [0, 0, 0]).0, pal.floor);
            assert_eq!(at(&mut cache, roof_of(l.style)).0, pal.roof);
            assert!(natural(at(&mut cache, [0, -1, 0]).0), "rien de creux sous le plancher");
            // Le seuil est au niveau du plancher ; un pas plus loin, a un bloc pres.
            let door = h.world([0, 0, -4]);
            assert_eq!(ground_at(&mut cache, door[0], h.origin[1] + 3, door[2]), h.origin[1]);
            let g = ground_at(&mut cache, front[0], h.origin[1] + 3, front[2]);
            assert!((g - h.origin[1]).abs() <= 1 || h.origin[1] <= DEEP.sea() + 1, "{g} {:?} {:?} {:?}", h, block_at(&mut cache, [front[0], g, front[2]]), (0..6).map(|k| block_at(&mut cache, [front[0], h.origin[1] - 3 + k, front[2]]).0).collect::<Vec<_>>());
        }
        // Les futons font les foyers : deux cases par maison dans les chunks du village.
        let (lo, hi) = l.bounds();
        let mut beds = 0;
        for cz in lo[1].div_euclid(16)..=hi[1].div_euclid(16) {
            for cx in lo[0].div_euclid(16)..=hi[0].div_euclid(16) {
                beds += cache.entry((cx, cz)).or_insert_with(|| generate(0, DEEP, cx, cz)).b.iter().filter(|b| **b == BED).count();
            }
        }
        assert_eq!(beds, houses * 2);
    }

    /// Le haut du toit d'une maison de ce style.
    fn roof_of(style: Style) -> [i32; 3] {
        match style {
            Style::Desert => [0, 4, 0],
            Style::Snowy => [0, 8, 0],
            _ => [0, 6, 0],
        }
    }

    /// E6a : chaque pays de village a son style : materiaux, toits (plat au desert, en mains jointes a la neige), rues.
    #[test]
    fn villages_take_the_style_of_their_land() {
        let mut cache = HashMap::new();
        let mut seen = std::collections::HashSet::new();
        for l in sites_in(DEEP, &[haichi::VILLAGES], 0, 0, 9000) {
            if !seen.insert(l.style) {
                continue;
            }
            assert_eq!(l.style, Style::of(crate::gen::pays_at(DEEP, l.site.x, l.site.z)));
            let pal = l.style.palette();
            let Some(h) = l.pieces.iter().find(|p| p.t == P_HOUSE) else { continue };
            let at = |c: &mut HashMap<(i32, i32), Chunk>, d: [i32; 3]| block_at(c, h.world(d)).0;
            assert_eq!(at(&mut cache, roof_of(l.style)), pal.roof, "{:?}", l.style);
            assert_eq!(at(&mut cache, [3, 2, 3]), pal.post);
            assert_eq!(at(&mut cache, [3, 2, 1]), pal.wall);
            match l.style {
                Style::Desert => assert_eq!(at(&mut cache, [0, 5, 0]), AIR, "toit plat"),
                Style::Snowy => {
                    assert_eq!(at(&mut cache, [4, 4, 0]), pal.roof, "le chaume descend jusqu'a l'avant-toit");
                    assert_eq!(at(&mut cache, [0, 5, 3]), pal.wall, "le pignon");
                }
                _ => assert_eq!(at(&mut cache, [4, 4, 4]), pal.roof),
            }
            // La place est pavee de la rue du style.
            let c = l.pieces[0];
            assert_eq!(block_at(&mut cache, c.world([3, 0, 3])).0, pal.path);
        }
        assert_eq!(seen.len(), 5, "{seen:?}");
    }

    /// E6c : la cabane de la yamauba sur ses pilotis au marais, avec sa yamauba et son neko ; la kamakura dans la neige,
    /// et sa cave : trappe, puits a echelle, salle, coffre a la pomme doree, geoles a barreaux et leurs captifs.
    #[test]
    fn hut_and_kamakura() {
        // G36 : l'alambic de la cave est marque pour sa fiole de faiblesse.
        assert_eq!(kamakura(-2, -20 - 3, 0, 20, 0, false), Some((YAKUEN, IGLOO_BREW)));
        use crate::woods::{self as w, id};
        let mut cache = HashMap::new();
        let s = super::find(DEEP, Kind::Hut, 0, 0, 12000).expect("une cabane");
        assert_eq!(crate::gen::pays_at(DEEP, s.x, s.z), crate::pays::Pays::Swamp);
        let p = layout_of(DEEP, &s).unwrap().pieces[0];
        assert!(p.origin[1] >= DEEP.sea() + 3);
        assert_eq!(block_at(&mut cache, p.world([0, 0, 0])).0, id(w::PLANKS, w::SUGI));
        assert_eq!(block_at(&mut cache, p.world([2, -1, -2])).0, id(w::LOG, w::SUGI), "les pilotis");
        assert_eq!(block_at(&mut cache, p.world([1, 1, 2])).0, KAMA);
        assert_eq!(block_at(&mut cache, p.world([0, 4, 0])).0, WARA);
        let folk = residents(DEEP, p.origin[0].div_euclid(16), p.origin[2].div_euclid(16));
        assert!(folk.iter().any(|(_, k)| *k == crate::mobs::YAMAUBA) || folk.iter().any(|(_, k)| *k == crate::mobs::NEKO));
        let inside = p.world([0, 1, 0]);
        assert!(in_hut(DEEP, inside[0], inside[1], inside[2]) && !in_hut(DEEP, inside[0] + 40, inside[1], inside[2]));

        let k = sites_in(DEEP, &[haichi::IGLOOS], 0, 0, 12000).into_iter().find(|l| kamakura_depth(&l.pieces[0]) > 0).expect("une kamakura a cave");
        assert!(matches!(crate::gen::pays_at(DEEP, k.site.x, k.site.z), crate::pays::Pays::SnowyTaiga | crate::pays::Pays::SnowyPlains | crate::pays::Pays::SnowySlopes));
        let p = k.pieces[0];
        let depth = kamakura_depth(&p);
        assert!((12..=33).contains(&depth));
        let at = |c: &mut HashMap<(i32, i32), Chunk>, d: [i32; 3]| block_at(c, p.world(d));
        assert_eq!(at(&mut cache, [0, 3, 0]).0, SNOW_BLOCK, "la voute");
        assert_eq!(at(&mut cache, [0, 1, 0]).0, AIR);
        assert_eq!(at(&mut cache, [1, 1, 2]).0, BED);
        assert_eq!(at(&mut cache, [0, 0, 1]).0, TRAPDOOR);
        for dy in -depth..0 {
            assert_eq!(at(&mut cache, [0, dy, 1]).0, ROPE_LADDER, "l'echelle a {dy}");
        }
        let f = -depth - 4;
        assert_eq!(at(&mut cache, [2, f + 1, 0]), (CHEST, LOOT_IGLOO));
        assert_eq!(at(&mut cache, [-2, f + 1, 0]).0, YAKUEN);
        assert_eq!(at(&mut cache, [-3, f + 1, 4]).0, IRON_BARS);
        let chest = p.world([2, f + 1, 0]);
        assert!(crate::gen::chest_loot(0, DEEP, chest, LOOT_IGLOO).iter().flatten().any(|st| st.id == crate::items::KIN_RINGO));
        // Les captifs, chacun dans sa geole, debout sur la pierre.
        let mut captives = Vec::new();
        for cz in (p.lo[2] - 16).div_euclid(16)..=(p.hi[2] + 16).div_euclid(16) {
            for cx in (p.lo[0] - 16).div_euclid(16)..=(p.hi[0] + 16).div_euclid(16) {
                captives.extend(residents(DEEP, cx, cz).into_iter().filter(|(q, _)| (q[1] as i32) < p.origin[1]));
            }
        }
        captives.sort_by_key(|c| c.1);
        assert_eq!(captives.iter().map(|c| c.1).collect::<Vec<_>>(), vec![crate::mobs::VILLAGER, crate::mobs::TSUKIMONO]);
        for (q, _) in captives {
            let q = [q[0].floor() as i32, q[1] as i32, q[2].floor() as i32];
            assert_eq!(block_at(&mut cache, q).0, AIR);
            assert!(natural(block_at(&mut cache, [q[0], q[1] - 1, q[2]]).0));
        }
    }

    /// G80 : en generation 4, le temple moussu est celui de Minecraft : 12 cases sur 15, trois etages et la salle
    /// enfouie, de pierre (quatre sur dix) et de pierre moussue ; deux cordes tendues et leurs lanceurs caches sous la
    /// tsuta, deux coffres, l'enigme de trois leviers poses sur l'ishigaki sculpte (trois poussoirs gluants, un relais).
    #[test]
    fn the_jungle_temple_is_minecrafts() {
        let seed = crate::gen::Seed::new(20251, 4);
        let l = sites_in(seed, &[haichi::JUNGLE_TEMPLES], 0, 0, 12000).into_iter().next().expect("un temple");
        let p = l.pieces[0];
        assert_eq!(p.t, P_JUNGLE);
        let mut n: HashMap<B, usize> = HashMap::new();
        for dy in -4..=9 {
            for dz in -7..=7 {
                for dx in -6..=5 {
                    *n.entry(jungle(dx, dy, dz, p.seed).map_or(AIR, |c| c.0)).or_default() += 1;
                }
            }
        }
        let chiseled = crate::ishi::block(crate::ishi::ISHIGAKI_SCULPTE);
        let count = |b: B| n.get(&b).copied().unwrap_or(0);
        assert_eq!((count(LEVER), count(STICKY_PISTON), count(REPEATER), count(chiseled)), (3, 3, 0, 3));
        assert_eq!((count(HOOK), count(TRIPWIRE), count(DISPENSER), count(CHEST), count(crate::blocks::TSUTA)), (4, 5, 2, 2, 3));
        let (cobble, moss) = (count(COBBLE), count(MOSS));
        assert!(cobble * 10 > (cobble + moss) * 3 && cobble * 10 < (cobble + moss) * 5, "{cobble} / {moss}");
        // Dans le monde, tourne avec la piece.
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut at = |d: [i32; 3]| {
            let w = p.world(d);
            let c = cache.entry((w[0].div_euclid(16), w[2].div_euclid(16))).or_insert_with(|| generate(0, seed, w[0].div_euclid(16), w[2].div_euclid(16)));
            let i = idx(w[0].rem_euclid(16) as usize, w[1] as usize, w[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let turn = |v: [i32; 3]| crate::hinagata::transform(v, 0, p.rot);
        for lv in JUNGLE_LEVERS {
            let (b, m) = at(lv);
            assert_eq!((b, m & 1), (LEVER, 0));
            assert_eq!(crate::signal::attach_of(m), turn([0, 0, 1]), "accroche a son ishigaki");
            assert_eq!(at([lv[0], lv[1], lv[2] + 1]).0, chiseled);
        }
        for (d, face) in JUNGLE_DISPENSERS.iter().zip([[0, 0, -1], [-1, 0, 0]]) {
            let (b, m) = at(*d);
            assert_eq!(b, DISPENSER);
            assert_eq!(crate::signal::DIRS6[(m & 7) as usize], turn(face), "le lanceur vise le couloir");
        }
        for w in JUNGLE_WIRES {
            assert_eq!(at(w).0, TRIPWIRE);
        }
        assert_eq!(at(JUNGLE_SECRET), (CHEST, LOOT_TEMPLE));
        assert_eq!(at([2, -3, 4]), (CHEST, LOOT_TEMPLE));
        assert!(matches!(at(JUNGLE_FLOOR).0, COBBLE | MOSS), "le sol de la grande salle");
        for dx in -2..=1 {
            assert_eq!(at([dx, 0, 7]).0, COBBLE_STAIRS, "les marches du devant");
        }
        // Les anciens mondes gardent leur temple.
        let old = sites_in(DEEP, &[haichi::JUNGLE_TEMPLES], 0, 0, 12000).into_iter().next().expect("un temple");
        assert_eq!(old.pieces[0].t, P_TEMPLE);
    }

    /// G77 : en generation 4, la cave de la kamakura est d'ishigaki dont une pierre sur dix-sept loge un ishi-mushi, et
    /// le panneau flechee montre les deux geoles, comme le sous-sol de l'igloo de Minecraft.
    #[test]
    fn igloo_cellar_has_its_sign_and_its_silverfish() {
        let seed = crate::gen::Seed::new(20251, 4);
        let k = sites_in(seed, &[haichi::IGLOOS], 0, 0, 12000).into_iter().find(|l| kamakura_depth(&l.pieces[0]) > 0).expect("une kamakura a cave");
        let p = k.pieces[0];
        let f = -kamakura_depth(&p) - 4;
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        let mut at = |d: [i32; 3]| {
            let w = p.world(d);
            let c = cache.entry((w[0].div_euclid(16), w[2].div_euclid(16))).or_insert_with(|| generate(0, seed, w[0].div_euclid(16), w[2].div_euclid(16)));
            let i = idx(w[0].rem_euclid(16) as usize, w[1] as usize, w[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i], c.text.get(&(i as u32)).cloned())
        };
        // Le panneau, plaque au mur du milieu, tourne vers la salle, avec ses deux fleches.
        let (b, m, text) = at([0, f + 2, 3]);
        assert_eq!(crate::woods::form(b), Some(crate::woods::WALL_SIGN));
        let sign = crate::kanban::Sign::decode(&text.expect("le texte du panneau"));
        assert_eq!((sign.sides[0].lines[1].as_str(), sign.sides[0].lines[2].as_str()), ("<----", "---->"));
        let facing = crate::signal::DIRS4[(m & 3) as usize];
        assert_eq!(p.world([0, 0, 3])[0] + facing[0], p.world([0, 0, 2])[0]);
        assert_eq!(p.world([0, 0, 3])[2] + facing[2], p.world([0, 0, 2])[2]);
        // Les murs : de l'ishigaki, et des pierres a ishi-mushi (environ une sur dix-sept).
        let (mut walls, mut infested) = (0, 0);
        for dz in -3..=7 {
            for dy in f..f + 4 {
                for dx in [-4, 4] {
                    let b = at([dx, dy, dz]).0;
                    walls += 1;
                    infested += crate::mushi::is(b) as usize;
                    let host = crate::mushi::host(b).unwrap_or(b);
                    use crate::ishi::{block, ISHIGAKI, ISHIGAKI_FENDU, ISHIGAKI_MOUSSU, ISHIGAKI_SCULPTE};
                    assert!([ISHIGAKI, ISHIGAKI_MOUSSU, ISHIGAKI_FENDU, ISHIGAKI_SCULPTE].map(block).contains(&host), "{host}");
                }
            }
        }
        assert!(infested >= 1 && infested * 6 < walls, "{infested}/{walls}");
        // En generation 2, la cave garde sa pierre et n'a pas de panneau.
        assert_eq!(kamakura(0, -20 - 2, 3, 20, 0, false), Some((AIR, 0)));
    }

    /// E5 : les autres ouvrages de la generation 2 sortent de leurs ensembles, dans leurs pays, tournes avec leurs
    /// metas : la tombe du desert, le temple de la jungle et son piege, le sanctuaire, le torii en ruine.
    #[test]
    fn deep_structures_turn_with_their_metas() {
        let mut cache = HashMap::new();
        let t = super::find(DEEP, Kind::Temple, 0, 0, 12000).expect("un temple");
        assert!(matches!(crate::gen::pays_at(DEEP, t.x, t.z), crate::pays::Pays::Jungle | crate::pays::Pays::BambooJungle));
        let p = layout_of(DEEP, &t).unwrap().pieces[0];
        assert_eq!(block_at(&mut cache, p.world([0, 1, 7])), (CHEST, LOOT_TEMPLE));
        // E6b : la cache, ses trois leviers tournes avec le temple, le poussoir gluant deploye et sa lanterne.
        assert_eq!(block_at(&mut cache, p.world(TEMPLE_SECRET)), (CHEST, LOOT_TEMPLE));
        for l in TEMPLE_LEVERS {
            let (b, m) = block_at(&mut cache, p.world(l));
            // Celui du milieu est baisse : il tient la porte fermee.
            assert_eq!((b, m & 1), (LEVER, (l == TEMPLE_LEVERS[1]) as u8));
            assert_eq!(crate::signal::attach_of(m), crate::hinagata::transform([1, 0, 0], 0, p.rot), "accroche au mur");
        }
        let (b, m) = block_at(&mut cache, p.world([4, 3, 1]));
        assert_eq!((b, m & 8), (STICKY_PISTON, 8));
        assert_eq!(crate::signal::DIRS6[(m & 7) as usize], crate::hinagata::transform([0, 0, -1], 0, p.rot));
        assert_eq!(block_at(&mut cache, p.world([4, 3, 0])).0, PISTON_HEAD);
        assert_eq!(block_at(&mut cache, p.world([-2, 1, -2])), (HOOK, crate::hinagata::turn_meta(HOOK, 2 << 1, 0, p.rot)));
        for (dx, face) in [(-3, [1, 0, 0]), (3, [-1, 0, 0])] {
            let (b, m) = block_at(&mut cache, p.world([dx, 2, -2]));
            assert_eq!(b, DISPENSER);
            assert_eq!(crate::signal::DIRS6[(m & 7) as usize], crate::hinagata::transform(face, 0, p.rot), "le lanceur vise la salle");
        }
        let k = super::find(DEEP, Kind::Kofun, 0, 0, 8000).expect("une tombe");
        let l = layout_of(DEEP, &k).unwrap();
        let p = l.pieces[0];
        assert_eq!(block_at(&mut cache, p.world([0, 1, 0])).0, PLATE);
        // E6b : neuf charges en carre sous la dalle, comme la pyramide du desert.
        for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            assert_eq!(block_at(&mut cache, p.world([dx, -1, dz])).0, EXPLOSIVE);
        }
        assert_eq!(l.sandy, l.set == crate::haichi::PYRAMIDS);
        for kind in [Kind::Shrine, Kind::Ruin] {
            let s = super::find(DEEP, kind, 0, 0, 6000).unwrap_or_else(|| panic!("{kind:?}"));
            assert_eq!(nearest(DEEP, s.x + 3, s.z - 2, 64).map(|n| n.kind), Some(kind));
        }
        let s = super::find(DEEP, Kind::Shrine, 0, 0, 6000).unwrap();
        let p = layout_of(DEEP, &s).unwrap().pieces[0];
        assert_eq!(block_at(&mut cache, p.world([2, 1, -10])).0, VERMILION, "le torii du sanctuaire");
        // La generation 1 n'en sait rien : ses regions restent les memes.
        assert_eq!(site(DEEP, 0, 0), None);
    }

    #[test]
    fn every_kind_exists_and_stays_in_its_region() {
        let mut kinds = HashMap::new();
        for rz in -25..25 {
            for rx in -25..25 {
                if let Some(s) = site(SEED, rx, rz) {
                    *kinds.entry(s.kind).or_insert(0) += 1;
                    assert_eq!((s.x.div_euclid(REGION), s.z.div_euclid(REGION)), (rx, rz));
                    // Marge : le plus grand ouvrage (le village) deborde de 36 blocs au plus.
                    assert!((40..=120).contains(&s.x.rem_euclid(REGION)) && (40..=120).contains(&s.z.rem_euclid(REGION)));
                    assert_eq!(site(SEED, rx, rz), Some(s), "le tirage ne depend que de la region");
                }
            }
        }
        assert_eq!(kinds.len(), 5, "genres rencontres : {kinds:?}");
        assert!(kinds[&Kind::Village] >= 8, "{kinds:?}");
    }

    #[test]
    fn village_has_homes_beds_fields_and_a_well() {
        let s = find(Kind::Village);
        let plots = lots(SEED, &s);
        let houses = plots.iter().filter(|p| matches!(p.0, Lot::House(_))).count();
        assert!(houses >= 3, "au moins trois maisons : {houses}");
        let n = census(&s);
        let count = |b: B| n.get(&b).copied().unwrap_or(0);
        assert_eq!(count(BED), houses * 2, "un futon de deux cases par maison");
        assert_eq!(count(DOOR), houses * 2, "une porte de deux blocs par maison");
        assert!(count(CHEST) >= houses && count(BRICK) > houses * 80 && count(GRAVEL) > 100);
        assert!(count(VERMILION) >= 10, "le torii de l'entree");
        // Le puits : de l'eau au centre, sous son toit.
        let c = generate(0, SEED, s.x.div_euclid(16), s.z.div_euclid(16));
        let (lx, lz) = (s.x.rem_euclid(16) as usize, s.z.rem_euclid(16) as usize);
        assert_eq!(c.get(lx, s.y as usize, lz), WATER);
        assert_eq!(c.get(lx, s.y as usize + 3, lz), BRICK);
        // Chaque maison est entiere, meme a cheval sur plusieurs chunks : sol, futon, coffre, toit.
        for (lot, bx, bz, by) in plots {
            let at = |dx: i32, dy: i32, dz: i32| {
                let (x, z) = (bx + dx, bz + dz);
                let c = generate(0, SEED, x.div_euclid(16), z.div_euclid(16));
                let i = idx(x.rem_euclid(16) as usize, (by + dy) as usize, z.rem_euclid(16) as usize);
                (c.b[i], c.m[i])
            };
            match lot {
                Lot::House(_) => {
                    assert_eq!((at(2, 1, 1), at(2, 1, 2)), ((BED, bed_meta(2, false)), (BED, bed_meta(2, true))));
                    assert_eq!(at(-2, 1, 2), (CHEST, LOOT_HOUSE));
                    assert_eq!(at(0, 1, -3), (DOOR, 2 << DOOR_FACING));
                    assert_eq!(at(0, 2, -3), (DOOR, 2 << DOOR_FACING | DOOR_UPPER));
                    assert_eq!(at(-3, 1, -3).0, LOG);
                    assert_eq!(at(3, 3, 3).0, LOG);
                    assert_eq!(at(4, 4, -4).0, BRICK);
                    assert_eq!(at(0, 6, 0).0, BRICK);
                    assert_eq!(at(0, 1, 0).0, AIR);
                }
                Lot::Farm(_) => {
                    assert_eq!(at(0, 0, 0).0, WATER);
                    assert_eq!(at(1, 0, 1).0, FARMLAND);
                    assert!(matches!(at(1, 1, 1).0, WHEAT | CARROT | SOY | KABU));
                }
            }
        }
    }

    #[test]
    fn shrine_tomb_temple_and_ruin() {
        let s = find(Kind::Shrine);
        let n = census(&s);
        assert!(n.get(&VERMILION).copied().unwrap_or(0) >= 20, "torii et poteaux du pavillon");
        assert!(n.get(&CHEST).copied().unwrap_or(0) >= 1);

        // Tombe : quatre coffres autour d'une dalle, la charge juste dessous.
        let s = find(Kind::Kofun);
        let c = generate(0, SEED, s.x.div_euclid(16), s.z.div_euclid(16));
        let (lx, lz, y) = (s.x.rem_euclid(16) as usize, s.z.rem_euclid(16) as usize, s.y as usize);
        assert_eq!(c.get(lx, y + 1, lz), PLATE);
        assert_eq!(c.get(lx, y, lz), COBBLE, "la dalle repose sur un bloc qui transmet la charge");
        assert_eq!(c.get(lx, y - 1, lz), EXPLOSIVE);
        let tomb = |dx: i32, dy: i32, dz: i32| {
            let (x, z) = (s.x + dx, s.z + dz);
            let c = generate(0, SEED, x.div_euclid(16), z.div_euclid(16));
            let i = idx(x.rem_euclid(16) as usize, (s.y + dy) as usize, z.rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        for (dx, dz) in [(2, 2), (-2, 2), (2, -2), (-2, -2)] {
            assert_eq!(tomb(dx, 1, dz), (CHEST, LOOT_TOMB));
        }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            assert_eq!(tomb(dx, -1, dz).0, EXPLOSIVE);
        }
        assert_eq!(tomb(0, 2, -6).0, AIR, "le couloir d'entree");
        // Au desert, le tertre cache du sable a fouiller, jamais ailleurs.
        let count = |sandy: bool| (-7..=7).flat_map(|dx| (-2..=5).flat_map(move |dy| (-7..=7).map(move |dz| (dx, dy, dz)))).filter(|&(dx, dy, dz)| kofun(dx, dy, dz, sandy, 5, false).is_some_and(|c| c.0 == crate::hakkutsu::HORI_SUNA)).count();
        assert!(count(true) >= 10 && count(false) == 0, "{}", count(true));
        // Sous le torii en ruine, du gravier a fouiller.
        let s = find(Kind::Ruin);
        assert!(census(&s).get(&crate::hakkutsu::HORI_JARI).copied().unwrap_or(0) >= 3);

        // Temple : la corde entre ses deux piquets, un distributeur au-dessus de chaque mur porteur.
        let s = find(Kind::Temple);
        let at = |dx: i32, dy: i32, dz: i32| {
            let (x, z) = (s.x + dx, s.z + dz);
            let c = generate(0, SEED, x.div_euclid(16), z.div_euclid(16));
            let i = idx(x.rem_euclid(16) as usize, (s.y + dy) as usize, z.rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        assert_eq!(at(-2, 1, -2), (HOOK, 4));
        assert_eq!(at(2, 1, -2), (HOOK, 2));
        for dx in -1..=1 {
            assert_eq!(at(dx, 1, -2).0, TRIPWIRE);
        }
        assert_eq!(at(-3, 1, -2).0, COBBLE);
        assert_eq!(at(-3, 2, -2), (DISPENSER, 0));
        assert_eq!(at(3, 2, -2), (DISPENSER, 1));
        assert_eq!(at(0, 1, 7), (CHEST, LOOT_TEMPLE));
        assert_eq!(at(0, 1, -8).0, AIR, "la porte");

        // Torii en ruine : de l'obsidienne, mais jamais un cadre complet.
        let s = find(Kind::Ruin);
        let n = census(&s);
        let obsidian = n.get(&OBSIDIAN).copied().unwrap_or(0);
        assert!((4..14).contains(&obsidian), "obsidienne : {obsidian}");
    }
}
