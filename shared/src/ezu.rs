//! Les cartes ezu (D14b) : l'ezu vierge et l'ezu dessine (empty_map, filled_map et MapItem, MapItemSavedData de
//! Minecraft 26.3).
//! - L'**ezu vierge** (huit washi autour d'un hōi-ban), utilise, devient un **ezu dessine** de 128 x 128 points, a
//!   l'echelle 1:1, cale sur la grille des cartes autour de soi. Son numero est sa parure (`Stack::art`).
//! - Tenu en main (ou dans l'autre main), dans son monde, il se dessine autour de soi : une colonne de points sur
//!   seize a chaque tick, dans un rayon de 128 points (64 dans un monde a plafond). Chaque point prend le bloc le
//!   plus courant du haut de sa zone ; son ombre dit la pente vers le nord, la profondeur sous l'eau.
//! - Il montre ceux qui le portent sur eux (une fleche), au bord s'ils sont a moins de 320 points de la carte.
//! - Copie : un ezu dessine et des ezu vierges dans la grille, autant d'ezu du meme numero. Agrandissement : un ezu
//!   dessine entoure de huit washi, une echelle de plus (jusqu'a 1:16), un nouveau numero, vierge.
//! - L'**ezu-dai** (la table de cartographie, D14c) : un ezu dessine et un washi l'agrandissent, un ezu vierge le
//!   copie, une cloison shoji le fige (une copie figee, au nouveau numero, qui ne se dessine plus).
//! - Un ezu dessine frotte contre une banniere posee dans sa carte y marque (ou en efface) la banniere, de sa
//!   couleur ; la marque s'en va quand la banniere n'y est plus.
use crate::blocks::{self, B};
use crate::planete::globe;
use serde::{Deserialize, Serialize};

/// Cote de la carte, en points.
pub const SIZE: usize = 128;
/// L'echelle la plus grande : un point pour seize blocs.
pub const MAX_SCALE: u8 = 4;
/// Les ombres d'un point (MapColor.Brightness) : leur facteur sur 255.
pub const SHADES: [u32; 4] = [180, 220, 255, 135];
pub const LOW: u32 = 0;
pub const NORMAL: u32 = 1;
pub const HIGH: u32 = 2;

/// La parure d'un ezu dessine a agrandir (MapPostProcessing.SCALE) : le serveur lui donne une nouvelle carte.
pub const GROW: u64 = 1 << 32;
/// La parure d'un ezu dessine a figer (MapPostProcessing.LOCK) : le serveur lui donne une copie figee.
pub const LOCK: u64 = 1 << 33;
/// La parure d'un ezu vierge trouve dans un coffre de l'epave ou des torii engloutis : une carte au tresor que le
/// serveur trace vers le plus proche coffre des wako (ExplorationMapFunction), ou un ezu vierge s'il n'y en a pas.
pub const TREASURE: u64 = 1 << 34;

/// G7 : le genre d'une carte d'explorateur, dans la parure d'un ezu vierge `TREASURE` (bits 40 et suivants ;
/// 0 : le coffre des wako). Chacun trace vers le plus proche ouvrage de son genre (ExplorationMapFunction,
/// les cartes du cartographe et des campements abandonnes) et le marque de son embleme.
pub const KIND_SHIFT: u32 = 40;
pub const BURIED: u8 = 0;
pub const VILLAGE_PLAINS: u8 = 1;
pub const VILLAGE_DESERT: u8 = 2;
pub const VILLAGE_SAVANNA: u8 = 3;
pub const VILLAGE_SNOWY: u8 = 4;
pub const VILLAGE_TAIGA: u8 = 5;
pub const JUNGLE: u8 = 6;
pub const SWAMP: u8 = 7;
pub const MONUMENT: u8 = 8;
pub const TRIAL: u8 = 9;
pub const MANSION: u8 = 10;
pub const CAMP: u8 = 11;
pub const ANCIENT_CITY: u8 = 12;
pub const MINESHAFT: u8 = 13;
pub const DESERT_PYRAMID: u8 = 14;
pub const WARM_RUINS: u8 = 15;
pub const KINDS: u8 = 16;
/// Les emblemes des ouvrages sur la carte : `STRUCTURE + genre` (MapDecorationTypes).
pub const STRUCTURE: u8 = 40;

/// Un ezu vierge d'explorateur de ce genre, a tracer.
pub fn explorer(kind: u8) -> crate::items::Stack {
    crate::items::Stack { art: TREASURE | (kind as u64) << KIND_SHIFT, ..crate::items::Stack::new(crate::items::EZU_SHIRO, 1) }
}

/// G92 : l'ezu d'un campement d'un pays (le pays, en sorte de `nojuku::VARIANTS` plus un, aux bits 48 a 52).
pub const CAMP_SHIFT: u32 = 48;

pub fn explorer_camp(v: u8) -> crate::items::Stack {
    let mut s = explorer(CAMP);
    s.art |= (v as u64 + 1) << CAMP_SHIFT;
    s
}

/// Le pays du campement que cherche un ezu vierge, s'il en a un.
pub fn camp_variant(art: u64) -> Option<usize> {
    let v = ((art >> CAMP_SHIFT) & 31) as usize;
    (v > 0).then(|| v - 1)
}

/// Le nom de l'ezu d'un campement d'un pays (filled_map.<pays>_camp_map).
pub fn camp_name(v: usize) -> &'static str {
    match v {
        0 => "Ezu du campement de la bambouseraie",
        1 => "Ezu du campement des shirakaba",
        2 => "Ezu du campement des cerisiers",
        3 => "Ezu du campement de la forêt tachetée",
        4 => "Ezu du campement de la forêt fleurie",
        10 => "Ezu du campement du jardin pâle",
        14 => "Ezu du campement du marais",
        16 => "Ezu du campement de la forêt des vents",
        _ => "Ezu du campement de rōnin",
    }
}

/// Le genre d'un ezu vierge d'explorateur (sa parure).
pub fn kind_of(art: u64) -> u8 {
    ((art >> KIND_SHIFT) as u8).min(KINDS - 1)
}

/// Ce que cherche chaque genre : l'ensemble de placement (`haichi`), et pour les villages leur style.
pub fn explorer_set(kind: u8) -> (usize, Option<crate::structures::Style>) {
    use crate::haichi as h;
    use crate::structures::Style;
    match kind {
        VILLAGE_PLAINS => (h::VILLAGES, Some(Style::Plains)),
        VILLAGE_DESERT => (h::VILLAGES, Some(Style::Desert)),
        VILLAGE_SAVANNA => (h::VILLAGES, Some(Style::Savanna)),
        VILLAGE_SNOWY => (h::VILLAGES, Some(Style::Snowy)),
        VILLAGE_TAIGA => (h::VILLAGES, Some(Style::Taiga)),
        JUNGLE => (h::JUNGLE_TEMPLES, None),
        SWAMP => (h::SWAMP_HUTS, None),
        MONUMENT => (h::MONUMENTS, None),
        TRIAL => (h::TRIAL_CHAMBERS, None),
        MANSION => (h::MANSIONS, None),
        CAMP => (h::CAMPS, None),
        ANCIENT_CITY => (h::ANCIENT_CITIES, None),
        MINESHAFT => (h::MINESHAFTS, None),
        DESERT_PYRAMID => (h::PYRAMIDS, None),
        WARM_RUINS => (h::OCEAN_RUINS, None),
        _ => (h::BURIED_TREASURES, None),
    }
}

/// Le nom d'une carte d'explorateur, une fois tracee.
pub fn explorer_name(kind: u8) -> &'static str {
    match kind {
        VILLAGE_PLAINS => "Ezu du village des plaines",
        VILLAGE_DESERT => "Ezu du village des dunes",
        VILLAGE_SAVANNA => "Ezu du village d'Aso",
        VILLAGE_SNOWY => "Ezu du village des neiges",
        VILLAGE_TAIGA => "Ezu du village de Kiso",
        JUNGLE => "Ezu du temple de la bambouseraie",
        SWAMP => "Ezu de la cabane de la yamauba",
        MONUMENT => "Ezu du Ryūgū-jō",
        TRIAL => "Ezu du dōjō des épreuves",
        MANSION => "Ezu du yashiki hanté",
        CAMP => "Ezu du campement de rōnin",
        ANCIENT_CITY => "Ezu de Kurayami",
        MINESHAFT => "Ezu des galeries de mine",
        DESERT_PYRAMID => "Ezu du kofun des dunes",
        WARM_RUINS => "Ezu des torii engloutis",
        _ => "Ezu au trésor",
    }
}

/// L'echelle de la carte tracee : 1:2 pour le coffre des wako, 1:4 pour les autres (ExplorationMapFunction.zoom).
pub fn explorer_scale(kind: u8) -> u8 {
    if kind == BURIED {
        1
    } else {
        2
    }
}

/// L'ezu-dai, la table de cartographie, apres la jishaku-ishi.
pub const EZUDAI: B = crate::hoiban::END;
/// Fin (exclue).
pub const END: B = EZUDAI + 1;

/// Les marques des bannieres : `BANNER + couleur`.
pub const BANNER: u8 = 16;

/// Une banniere marquee sur une carte (MapBanner) : sa place et sa couleur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Banner {
    pub pos: [i32; 3],
    pub color: u8,
}

/// Les marques que montre une carte (MapDecorationTypes) : le joueur, le joueur hors de la carte (pres du bord).
pub const PLAYER: u8 = 0;
pub const PLAYER_OFF_MAP: u8 = 1;
pub const PLAYER_OFF_LIMITS: u8 = 2;
/// La croix rouge des cartes au tresor (MapDecorationTypes.RED_X).
pub const TARGET_X: u8 = 3;
/// G24 : la tokonoma ou la carte est exposee (MapDecorationTypes.FRAME), une pointe verte.
pub const FRAME: u8 = 4;
/// Une marque fixe se range parmi les bannieres, sa couleur a `FIXED` + son genre : la serveur ne l'efface pas.
pub const FIXED: u8 = 64;

/// Un point de carte : le bloc, et son ombre dans les deux bits du haut.
pub const OMBRE: u32 = 30;
pub const BLOC: u32 = (1 << OMBRE) - 1;

/// Les points d'une carte sur le disque : seize bits chacun (bloc sur 14, ombre sur 2), comme ils l'ont toujours ete,
/// si tous les blocs y tiennent ; sinon deux fois plus de nombres, le bas puis le haut de chaque point.
mod points {
    use super::{BLOC, OMBRE, SIZE};
    use serde::{Deserialize, Serialize};

    pub fn serialize<S: serde::Serializer>(px: &[u32], s: S) -> Result<S::Ok, S::Error> {
        let mots: Vec<u16> = if px.iter().all(|v| v & BLOC < 1 << 14) {
            px.iter().map(|v| (v & BLOC | v >> OMBRE << 14) as u16).collect()
        } else {
            px.iter().flat_map(|v| [*v as u16, (v >> 16) as u16]).collect()
        };
        mots.serialize(s)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<u32>, D::Error> {
        let mots = Vec::<u16>::deserialize(d)?;
        Ok(if mots.len() == 2 * SIZE * SIZE {
            mots.chunks(2).map(|c| c[0] as u32 | (c[1] as u32) << 16).collect()
        } else {
            mots.iter().map(|v| (v & 0x3fff) as u32 | (*v as u32 >> 14) << OMBRE).collect()
        })
    }
}

/// Une carte : son centre, son echelle, son monde, si elle est figee, et ses points (bloc | ombre << 30, ligne par
/// ligne du nord au sud ; 0 : pas encore vu).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapData {
    pub center: [i32; 2],
    pub scale: u8,
    #[serde(with = "crate::registre::court")]
    pub dim: crate::terre::Terre,
    pub locked: bool,
    #[serde(with = "points")]
    pub px: Vec<u32>,
    /// Les bannieres marquees.
    pub banners: Vec<Banner>,
}

impl MapData {
    /// Cette colonne est-elle sur la carte ?
    pub fn contient(&self, x: f64, z: f64) -> bool {
        let demi = (64i32 << self.scale) as f64;
        let (u, v) = self.ecart(x, z);
        u.abs() < demi && v.abs() < demi
    }

    /// De combien de blocs cette colonne est a droite et en bas du centre. Sur la Terre, a l'est et au sud, en metres :
    /// le nord est en haut, sur quelque face que l'on soit ; infiniment loin de l'autre cote de la planete.
    pub fn ecart(&self, x: f64, z: f64) -> (f64, f64) {
        let c = [self.center[0] as f64, self.center[1] as f64];
        if !crate::terre::globe(self.dim) {
            return (x - c[0], z - c[1]);
        }
        // Au coeur de la Terre, il n'y a plus ni nord ni surface.
        if globe::au_coeur(z) {
            return (f64::INFINITY, f64::INFINITY);
        }
        let (c, d) = (globe::direction(c[0], c[1]), globe::direction(x, z));
        let k = c.dot(d);
        if k < 0.5 {
            return (f64::INFINITY, f64::INFINITY);
        }
        let ([est, sud], r) = (globe::est_sud(c), globe::mer(c, 0.0) / k);
        (d.dot(est) * r, d.dot(sud) * r)
    }

    /// Le lacet d'un regard, tel que la carte le montre : 0 vers le bas, un quart de tour vers la droite.
    fn lacet(&self, x: f64, z: f64, yaw: f64) -> f64 {
        if !crate::terre::globe(self.dim) {
            return yaw;
        }
        let v = globe::repere(glam::DVec3::new(x, 0.0, z)) * glam::DVec3::new(yaw.sin(), 0.0, yaw.cos());
        let [est, sud] = globe::est_sud(globe::direction(x, z));
        v.dot(est).atan2(v.dot(sud))
    }

    /// La latitude et la longitude de son centre, pour une carte de la Terre.
    pub fn latlon(&self) -> Option<[f64; 2]> {
        let (la, lo) = globe::latlon_de(self.center[0] as f64, self.center[1] as f64);
        crate::terre::globe(self.dim).then_some([la, lo])
    }
}

/// Le centre de la carte d'echelle `scale` qui couvre `x` : les cartes forment une grille alignee sur -64.
pub fn center(x: i32, scale: u8) -> i32 {
    let i = 128 << scale;
    (x + 64).div_euclid(i) * i + i / 2 - 64
}

/// Le centre d'une carte de la Terre : des rangees de meme latitude, ou les cartes se touchent d'ouest en est.
fn centre_terre(x: i32, z: i32, scale: u8) -> [i32; 2] {
    let (la, lo) = globe::latlon_de(x as f64 + 0.5, z as f64 + 0.5);
    // Un degre de grand cercle, en metres.
    let degre = globe::GRAND_AXE.to_radians();
    let milieu = |v: f64| center(v.floor() as i32, scale) as f64;
    let la = (milieu(la * degre) / degre).clamp(-90.0, 90.0);
    let tour = degre * la.to_radians().cos().max(1e-4);
    let (cx, cz) = globe::colonne_de(la, milieu(lo * tour) / tour);
    [cx.floor() as i32, cz.floor() as i32]
}

impl MapData {
    /// Une carte neuve autour de (`x`, `z`) (MapItemSavedData.createFresh).
    pub fn fresh(x: i32, z: i32, scale: u8, dim: crate::terre::Terre) -> MapData {
        let scale = scale.min(MAX_SCALE);
        let center = if crate::terre::globe(dim) { centre_terre(x, z, scale) } else { [center(x, scale), center(z, scale)] };
        MapData { center, scale, dim, locked: false, px: vec![0; SIZE * SIZE], banners: Vec::new() }
    }

    /// La carte agrandie : une echelle de plus, vierge, calee sur la grille (MapItemSavedData.scaled).
    pub fn scaled(&self) -> MapData {
        MapData::fresh(self.center[0], self.center[1], self.scale + 1, self.dim)
    }

    /// La copie figee (MapItemSavedData.locked) : les memes points et les memes bannieres, qui ne bougent plus.
    pub fn locked_copy(&self) -> MapData {
        MapData { locked: true, ..self.clone() }
    }

    /// Le bloc (`x`, `z`) est-il dans la carte, a la facon des marques (a moins de 63 points du centre) ?
    pub fn covers(&self, x: i32, z: i32) -> bool {
        let i = (1 << self.scale) as f64;
        let (f, g) = self.ecart(x as f64 + 0.5, z as f64 + 0.5);
        let (f, g) = (f / i, g / i);
        (-63.0..=63.0).contains(&f) && (-63.0..=63.0).contains(&g)
    }

    /// Marque ou efface la banniere `b` (MapItemSavedData.toggleBanner) : la meme, au meme endroit, s'efface ; une
    /// autre y prend sa place. Vrai si la carte a change ; rien hors de la carte ou au-dela de 256 marques.
    pub fn toggle_banner(&mut self, b: Banner) -> bool {
        if !self.covers(b.pos[0], b.pos[2]) {
            return false;
        }
        if let Some(k) = self.banners.iter().position(|x| *x == b) {
            self.banners.remove(k);
            return true;
        }
        self.banners.retain(|x| x.pos != b.pos);
        if self.banners.len() >= 256 {
            return false;
        }
        self.banners.push(b);
        true
    }

    /// Les marques des bannieres (tournees d'un demi-tour, comme dans Minecraft).
    pub fn banner_marks(&self) -> Vec<[u8; 4]> {
        self.banners.iter().filter_map(|b| mark(self, b.pos[0] as f64 + 0.5, b.pos[2] as f64 + 0.5, std::f64::consts::PI, None).filter(|m| m[0] == PLAYER).map(|m| [if b.color >= FIXED { b.color - FIXED } else { BANNER + (b.color & 15) }, m[1], m[2], m[3]])).collect()
    }

    /// L'apercu des eaux d'une carte d'explorateur (MapItem.renderBiomePreviewMap) : l'eau en orange, ondulee au
    /// large, la cote en brun, le reste blanc. `water` : le pays de ce bloc a-t-il ses eaux tracees (mers, rivieres,
    /// marais) ?
    pub fn preview(&mut self, water: impl Fn(i32, i32) -> bool) {
        let i = 1 << self.scale;
        let (l, m) = (self.center[0] / i - 64, self.center[1] / i - 64);
        let wet: Vec<bool> = (0..SIZE * SIZE).map(|k| water((l + (k % SIZE) as i32) * i, (m + (k / SIZE) as i32) * i)).collect();
        let at = |n: i32, o: i32| (0..SIZE as i32).contains(&n) && (0..SIZE as i32).contains(&o) && wet[n as usize * SIZE + o as usize];
        let (orange, brown) = (crate::woods::planks(crate::woods::MATSU), crate::woods::planks(crate::woods::KEYAKI));
        for n in 1..127i32 {
            for o in 1..127i32 {
                let p = (-1..2).flat_map(|q| (-1..2).map(move |r| (q, r))).filter(|&(q, r)| (q, r) != (0, 0) && at(n + q, o + r)).count();
                let mut shade = 3u32;
                let mut color = None;
                if at(n, o) {
                    color = Some(orange);
                    if p > 7 && o % 2 == 0 {
                        shade = match ((n + ((o as f32).sin() * 7.0) as i32) / 8).rem_euclid(5) {
                            0 | 4 => 0,
                            1 | 3 => 1,
                            _ => 2,
                        };
                    } else if p > 7 {
                        color = None;
                    } else if p > 5 {
                        shade = 1;
                    } else if p > 1 {
                        shade = 0;
                    }
                } else if p > 0 {
                    color = Some(brown);
                    shade = if p > 3 { 1 } else { 3 };
                }
                if let Some(c) = color {
                    self.px[n as usize * SIZE + o as usize] = c | shade << OMBRE;
                }
            }
        }
    }

    /// Le point de la carte (colonne, ligne) ou tombe le bloc (`x`, `z`), s'il y est.
    pub fn pixel(&self, x: i32, z: i32) -> Option<(usize, usize)> {
        let i = 1 << self.scale;
        let (o, p) = (x.div_euclid(i) - self.center[0] / i + 64, z.div_euclid(i) - self.center[1] / i + 64);
        ((0..128).contains(&o) && (0..128).contains(&p)).then_some((o as usize, p as usize))
    }
}

/// Un bloc se voit-il sur une carte (MapColor.NONE : l'air, le verre, ce qui n'a pas de forme) ?
pub fn seen(b: B) -> bool {
    b != blocks::AIR && b != blocks::GLASS && blocks::shape(b) != blocks::Shape::None
}

/// Le haut d'une colonne, vu d'au-dessus : (le bloc, sa hauteur, l'epaisseur d'eau). `get` donne le bloc d'une
/// hauteur de la colonne ; `top` la plus haute case non vide.
pub fn column(get: impl Fn(i32) -> B, top: i32) -> (B, i32, i32) {
    column_from(get, top, 0).unwrap_or((blocks::BEDROCK, 0, 0))
}

/// La meme, au-dessus de `bas` ; None si rien ne s'y voit.
pub fn column_from(get: impl Fn(i32) -> B, top: i32, bas: i32) -> Option<(B, i32, i32)> {
    let mut y = top;
    while y > bas && !seen(get(y)) {
        y -= 1;
    }
    let b = get(y);
    if y <= bas {
        return None;
    }
    let mut depth = 0;
    if blocks::shape(b) == blocks::Shape::Fluid {
        let mut k = y - 1;
        loop {
            depth += 1;
            if k <= bas || blocks::shape(get(k)) != blocks::Shape::Fluid {
                break;
            }
            k -= 1;
        }
    }
    Some((b, y, depth))
}

/// Ce que voit d'un monde l'explorateur : le haut de la colonne (`column`), ou rien si elle n'est pas chargee.
pub trait Ground {
    fn column(&self, x: i32, z: i32) -> Option<(B, i32, i32)>;
}

impl<F: Fn(i32, i32) -> Option<(B, i32, i32)>> Ground for F {
    fn column(&self, x: i32, z: i32) -> Option<(B, i32, i32)> {
        self(x, z)
    }
}

/// Dessine la carte autour de qui la tient en (`x`, `z`), au pas `step` de son compteur (MapItem.update). Les
/// mondes a plafond montrent un brouillage de terre et de pierre. Rend les colonnes qui ont change.
pub fn explore(m: &mut MapData, x: f64, z: f64, step: u32, ceiling: bool, ground: &impl Ground) -> Vec<usize> {
    let mut changed = Vec::new();
    if m.locked {
        return changed;
    }
    let i = 1i32 << m.scale;
    let (j, k) = (m.center[0], m.center[1]);
    let (u0, v0) = m.ecart(x, z);
    if !u0.is_finite() {
        return changed;
    }
    let l = u0.floor() as i32 / i + 64;
    let mm = v0.floor() as i32 / i + 64;
    // La colonne du bloc (v, w) du point (o, p). Sur la Terre, a partir d'ou l'on est : a cette echelle, la grille est droite,
    // et l'on reste dans celle du joueur meme au-dela d'une arete.
    let inverse = crate::terre::globe(m.dim).then(|| {
        let pas = |a: f64, b: f64| glam::DVec2::from(m.ecart(x + a, z + b)) - glam::DVec2::from(m.ecart(x - a, z - b));
        (glam::DMat2::from_cols(pas(32.0, 0.0), pas(0.0, 32.0)) * (1.0 / 64.0)).inverse()
    });
    let colonne = |o: i32, p: i32, v: i32, w: i32| match inverse {
        Some(t) => {
            let d = t * glam::DVec2::new(((o - 64) * i + v) as f64 + 0.5 - u0, ((p - 64) * i + w) as f64 + 0.5 - v0);
            ((x + d.x).floor() as i32, (z + d.y).floor() as i32)
        }
        None => ((j / i + o - 64) * i + v, (k / i + p - 64) * i + w),
    };
    let mut n = 128 / i;
    if ceiling {
        n /= 2;
    }
    let mut forced = false;
    for o in l - n + 1..l + n {
        if (o & 15) != (step & 15) as i32 && !forced {
            continue;
        }
        forced = false;
        let mut d = 0.0;
        for p in mm - n - 1..mm + n {
            if !(o >= 0 && p >= -1 && o < 128 && p < 128) {
                continue;
            }
            let q = (o - l) * (o - l) + (p - mm) * (p - mm);
            let edge = q > (n - 2) * (n - 2);
            let (r, s) = colonne(o, p, 0, 0);
            let mut counts: Vec<(B, u32)> = Vec::new();
            let (mut depth, mut e) = (0i32, 0.0f64);
            let mut loaded = true;
            if ceiling {
                if ground.column(r, s).is_none() {
                    continue;
                }
                let mut u = r.wrapping_add(s.wrapping_mul(231871));
                u = u.wrapping_mul(u).wrapping_mul(31287121).wrapping_add(u.wrapping_mul(11));
                counts.push(if (u >> 20) & 1 == 0 { (blocks::DIRT, 10) } else { (blocks::STONE, 100) });
                e = 100.0;
            } else {
                for v in 0..i {
                    for w in 0..i {
                        let (r, s) = colonne(o, p, v, w);
                        let Some((b, y, dep)) = ground.column(r, s) else {
                            loaded = false;
                            continue;
                        };
                        depth += dep;
                        e += y as f64 / (i * i) as f64;
                        match counts.iter_mut().find(|c| c.0 == b) {
                            Some(c) => c.1 += 1,
                            None => counts.push((b, 1)),
                        }
                    }
                }
            }
            if !loaded && counts.is_empty() {
                continue;
            }
            depth /= i * i;
            // Le plus courant ; a egalite, le premier vu (LinkedHashMultiset).
            let mut best = (blocks::AIR, 0);
            for c in &counts {
                if c.1 > best.1 {
                    best = *c;
                }
            }
            let b = best.0;
            let odd = ((o + p) & 1) as f64;
            let shade = if b == blocks::WATER {
                let f = depth as f64 * 0.1 + odd * 0.2;
                if f < 0.5 {
                    HIGH
                } else if f > 0.9 {
                    LOW
                } else {
                    NORMAL
                }
            } else {
                let f = (e - d) * 4.0 / (i + 4) as f64 + (odd - 0.5) * 0.4;
                if f > 0.6 {
                    HIGH
                } else if f < -0.6 {
                    LOW
                } else {
                    NORMAL
                }
            };
            d = e;
            if p >= 0 && q < n * n && (!edge || (o + p) & 1 != 0) {
                let v = if b == blocks::AIR { 0 } else { b | shade << OMBRE };
                let at = p as usize * SIZE + o as usize;
                if m.px[at] != v {
                    m.px[at] = v;
                    forced = true;
                    if changed.last() != Some(&(o as usize)) {
                        changed.push(o as usize);
                    }
                }
            }
        }
    }
    changed
}

/// La marque d'un joueur en (`x`, `z`), qui regarde selon `yaw` (0 vers +z, positif vers +x) : (genre, x, z,
/// rotation en seiziemes de tour), aux coordonnees de la carte (deux par point, de -128 a 127). Rien s'il est trop
/// loin. `spin` : la rotation folle des mondes a plafond (MapItemSavedData.addDecoration).
pub fn mark(m: &MapData, x: f64, z: f64, yaw: f64, spin: Option<u64>) -> Option<[u8; 4]> {
    let i = (1 << m.scale) as f64;
    let (f, g) = m.ecart(x, z);
    let (f, g) = ((f / i) as f32, (g / i) as f32);
    let yaw = m.lacet(x, z, yaw);
    let mut bx = (f * 2.0 + 0.5) as i32 as i8;
    let mut bz = (g * 2.0 + 0.5) as i32 as i8;
    if (-63.0..=63.0).contains(&f) && (-63.0..=63.0).contains(&g) {
        let rot = match spin {
            Some(t) => {
                let k = (t / 10) as i32;
                (k.wrapping_mul(k).wrapping_mul(34187121).wrapping_add(k.wrapping_mul(121)) >> 15 & 15) as u8
            }
            None => ((yaw / std::f64::consts::TAU * 16.0).round() as i32).rem_euclid(16) as u8,
        };
        return Some([PLAYER, bx as u8, bz as u8, rot]);
    }
    if f.abs() >= 320.0 || g.abs() >= 320.0 {
        return None;
    }
    if f <= -63.0 {
        bx = -128;
    }
    if g <= -63.0 {
        bz = -128;
    }
    if f >= 63.0 {
        bx = 127;
    }
    if g >= 63.0 {
        bz = 127;
    }
    Some([PLAYER_OFF_MAP, bx as u8, bz as u8, 0])
}

/// Les points de quelques colonnes (`x0`, `w` de large, toutes les lignes), serres pour l'envoi : des paires
/// (repetitions, valeur).
pub fn pack(px: &[u32], x0: usize, w: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut run: Option<(u16, u32)> = None;
    let mut put = |(n, u): (u16, u32)| {
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&u.to_le_bytes());
    };
    for x in x0..x0 + w {
        for z in 0..SIZE {
            let v = px[z * SIZE + x];
            run = match run {
                Some((n, u)) if u == v && n < u16::MAX => Some((n + 1, u)),
                Some(r) => {
                    put(r);
                    Some((1, v))
                }
                None => Some((1, v)),
            };
        }
    }
    if let Some(r) = run {
        put(r);
    }
    out
}

/// L'inverse de `pack`, dans `px`. Faux si les donnees sont abimees.
pub fn unpack(px: &mut [u32], x0: usize, w: usize, data: &[u8]) -> bool {
    if x0 + w > SIZE || px.len() < SIZE * SIZE || data.len() % 6 != 0 {
        return false;
    }
    let mut k = 0;
    for c in data.chunks(6) {
        let n = u16::from_le_bytes([c[0], c[1]]) as usize;
        let v = u32::from_le_bytes([c[2], c[3], c[4], c[5]]);
        for _ in 0..n {
            if k >= w * SIZE {
                return false;
            }
            px[(k % SIZE) * SIZE + x0 + k / SIZE] = v;
            k += 1;
        }
    }
    k == w * SIZE
}

/// Les recettes particulieres : la copie (un ezu dessine et des ezu vierges, sans forme) et l'agrandissement (un
/// ezu dessine entoure de huit washi).
pub fn craft(grid: &[Option<crate::items::Stack>]) -> Option<crate::items::Stack> {
    use crate::items::{Stack, EZU, EZU_SHIRO, WASHI};
    let used: Vec<(usize, Stack)> = grid.iter().enumerate().filter_map(|(k, s)| s.map(|s| (k, s))).collect();
    let maps: Vec<&(usize, Stack)> = used.iter().filter(|(_, s)| s.id == EZU).collect();
    if maps.len() != 1 || maps[0].1.art >> 32 != 0 {
        return None;
    }
    let map = maps[0].1;
    let blanks = used.iter().filter(|(_, s)| s.id == EZU_SHIRO).count();
    if blanks > 0 && blanks + 1 == used.len() && map.art & GROW == 0 {
        return Some(Stack { n: blanks as u8 + 1, art: map.art, ..Stack::new(EZU, 1) });
    }
    if grid.len() == 9 && maps[0].0 == 4 && used.len() == 9 && used.iter().all(|(k, s)| *k == 4 || s.id == WASHI) {
        return Some(Stack { art: map.art | GROW, ..Stack::new(EZU, 1) });
    }
    None
}

/// Ce que donne l'ezu-dai (CartographyTableMenu.setupResultSlot) : un ezu dessine en haut ; en bas, un washi
/// l'agrandit (s'il n'est ni fige ni deja a 1:16), un ezu vierge le copie (deux), une cloison shoji le fige (s'il ne
/// l'est pas deja). `info` : l'echelle de sa carte et si elle est figee (None : carte inconnue).
pub fn table(map: Option<crate::items::Stack>, extra: Option<crate::items::Stack>, info: Option<(u8, bool)>) -> Option<crate::items::Stack> {
    use crate::items::{Stack, EZU, EZU_SHIRO, WASHI};
    let (map, extra) = (map.filter(|s| s.id == EZU && s.art >> 32 == 0)?, extra?);
    let (scale, locked) = info?;
    let one = Stack { n: 1, ..map };
    match extra.id {
        WASHI if !locked && scale < MAX_SCALE => Some(Stack { art: map.art | GROW, ..one }),
        EZU_SHIRO => Some(Stack { n: 2, ..one }),
        x if x == blocks::SHOJI as crate::items::Id && !locked => Some(Stack { art: map.art | LOCK, ..one }),
        _ => None,
    }
}

/// La case `k` de l'ezu-dai (0 l'ezu dessine, 1 le washi, l'ezu vierge ou la cloison shoji) accepte-t-elle cet objet ?
pub fn table_accepts(k: u8, id: crate::items::Id) -> bool {
    use crate::items::{EZU, EZU_SHIRO, WASHI};
    match k {
        0 => id == EZU,
        1 => id == WASHI || id == EZU_SHIRO || id == blocks::SHOJI as crate::items::Id,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{Stack, EZU, EZU_SHIRO, WASHI};

    /// J3 : une carte de la Terre a le nord en haut et l'est a droite, sur les six faces, et dit son lieu ; les cartes d'une
    /// meme rangee se touchent ; ce qu'on y dessine vient de la bonne colonne, meme par-dessus une arete.
    #[test]
    fn une_carte_de_la_terre() {
        use crate::planete::globe as g;
        for (la, lo) in [(45.9763, 7.6586), (-33.9, 18.4), (35.36, 138.73), (71.0, -40.0), (-85.0, 60.0), (0.1, -78.0), (-25.3, 131.0)] {
            let (x, z) = g::colonne_de(la, lo);
            let m = MapData::fresh(x as i32, z as i32, 0, crate::terre::GLOBE);
            let [a, b] = m.latlon().unwrap();
            assert!(m.contient(x, z) && (a - la).abs() < 0.001 && g::direction_latlon(a, b).distance(g::direction_latlon(la, lo)) < 2e-5, "{la} {lo} : {a} {b}");
            let (u, v) = m.ecart(x, z);
            let au = |dla: f64, dlo: f64| { let (x, z) = g::colonne_de(la + dla, lo + dlo); let e = m.ecart(x, z); (e.0 - u, e.1 - v) };
            let (n, e) = (au(1e-4, 0.0), au(0.0, 1e-4 / la.to_radians().cos()));
            assert!(n.1 < -11.0 && n.0.abs() < 0.2 && e.0 > 11.0 && e.1.abs() < 0.2, "{la} {lo} : {n:?} {e:?}");
            // Qui regarde le nord a sa fleche vers le haut.
            assert_eq!(mark(&m, x, z, g::nord(x, z), None).unwrap()[3], 8);
            // La voisine de l'est commence ou finit celle-ci.
            let (x2, z2) = g::colonne_de(a, b + 128.0 / (g::GRAND_AXE.to_radians() * a.to_radians().cos()));
            let n = MapData::fresh(x2 as i32, z2 as i32, 0, crate::terre::GLOBE);
            let d = m.ecart(n.center[0] as f64, n.center[1] as f64);
            assert!((d.0 - 128.0).abs() < 2.0 && d.1.abs() < 2.0, "{la} {lo} : {d:?}");
        }
        // Une moitie du sol a l'est du joueur est d'herbe : elle est a droite, sur une arete aussi.
        let (x, z) = ((g::COTE - 3) as f64, 4_000_000.5);
        let mut m = MapData::fresh(x as i32, z as i32, 0, crate::terre::GLOBE);
        let (u0, _) = m.ecart(x, z);
        let vu = m.clone();
        let sol = |a: i32, b: i32| Some((if vu.ecart(a as f64 + 0.5, b as f64 + 0.5).0 > u0 { blocks::GRASS } else { blocks::STONE }, 60, 0));
        for t in 0..64 {
            explore(&mut m, x, z, t, false, &sol);
        }
        let c = (u0.floor() as i32 + 64).clamp(4, 123) as usize;
        let a = |o: usize| (0..SIZE).filter_map(|p| Some(m.px[p * SIZE + o] & BLOC).filter(|b| *b != 0)).collect::<Vec<_>>();
        assert!(!a(c + 3).is_empty() && a(c + 3).iter().all(|b| *b == blocks::GRASS) && a(c - 3).iter().all(|b| *b == blocks::STONE));
    }

    /// D14b : la grille des cartes, le dessin (le bloc, l'ombre de la pente et de l'eau, le rayon), les marques,
    /// l'envoi serre, les recettes.
    #[test]
    fn the_ezu_draws_the_land() {
        // La grille : centres a 0, 128, -128 a l'echelle 0 ; 448 a l'echelle 2 pour x = 300.
        assert_eq!((center(0, 0), center(63, 0), center(64, 0), center(-65, 0)), (0, 0, 128, -128));
        assert_eq!(center(300, 2), 192);
        let mut m = MapData::fresh(10, -10, 0, 0);
        assert_eq!(m.center, [0, 0]);
        assert_eq!(m.pixel(0, 0), Some((64, 64)));
        assert_eq!(m.pixel(-64, 63), Some((0, 127)));
        assert_eq!(m.pixel(64, 0), None);
        assert_eq!(m.scaled().scale, 1);
        // Un monde : de l'herbe a 100, une colline a 104 au nord-est (x >= 5, -30 <= z < 0), un lac de 3 de fond en x < -10.
        let ground = |x: i32, z: i32| {
            Some(if x < -10 {
                (blocks::WATER, 99, 3)
            } else if x >= 5 && (-30..0).contains(&z) {
                (blocks::STONE, 104, 0)
            } else {
                (blocks::GRASS, 100, 0)
            })
        };
        for step in 0..16 {
            explore(&mut m, 0.5, 0.5, step, false, &ground);
        }
        let at = |m: &MapData, x: i32, z: i32| {
            let (o, p) = m.pixel(x, z).unwrap();
            m.px[p * SIZE + o]
        };
        assert_eq!(at(&m, 0, 0) & BLOC, blocks::GRASS);
        assert_eq!(at(&m, 20, -20) & BLOC, blocks::STONE);
        assert_eq!(at(&m, -20, 0) & BLOC, blocks::WATER);
        // Au pied sud de la colline, l'herbe descend : ombre basse ; au nord, la pierre monte : haute ; a plat,
        // normale.
        assert_eq!(at(&m, 20, 0) >> OMBRE, LOW);
        assert_eq!(at(&m, 20, -30) >> OMBRE, HIGH);
        assert_eq!(at(&m, 20, -10) >> OMBRE, NORMAL);
        // Trois de fond : 0,3, et 0,5 un point sur deux : claire, normale.
        assert_eq!(at(&m, -20, 2) >> OMBRE, HIGH);
        assert_eq!(at(&m, -20, 3) >> OMBRE, NORMAL);
        // Hors du rayon (128 points) : rien, ici la carte entiere est dans le rayon.
        let far = MapData::fresh(1000, 1000, 0, 0);
        let mut far2 = far.clone();
        explore(&mut far2, 0.5, 0.5, 0, false, &ground);
        assert_eq!(far, far2, "loin de la carte, rien ne se dessine");
        // Dans un monde a plafond, un brouillage de terre et de pierre, dans un rayon moitie.
        let mut y = MapData::fresh(0, 0, 0, 1);
        for step in 0..16 {
            explore(&mut y, 0.5, 0.5, step, true, &ground);
        }
        let kinds: std::collections::HashSet<B> = y.px.iter().filter(|v| **v != 0).map(|v| v & BLOC).collect();
        assert!(kinds.contains(&blocks::DIRT) && kinds.contains(&blocks::STONE) && kinds.len() == 2);
        assert_eq!(at(&y, 60, 60), 0, "hors du demi-rayon");
        // Une carte figee ne change plus.
        let mut f = MapData::fresh(0, 0, 0, 0);
        f.locked = true;
        assert!(explore(&mut f, 0.5, 0.5, 0, false, &ground).is_empty());
        // A l'echelle 1:16, un point resume seize blocs de cote.
        let mut big = MapData::fresh(0, 0, 4, 0);
        for step in 0..16 {
            explore(&mut big, 0.5, 0.5, step, false, &ground);
        }
        assert_eq!(at(&big, 0, 0) & BLOC, blocks::GRASS);
        // Les marques : le joueur, au bord quand il sort, plus rien au-dela de 320 points.
        assert_eq!(mark(&m, 10.0, -20.0, 0.0, None), Some([PLAYER, 20, (-39i8) as u8, 0]));
        assert_eq!(mark(&m, 0.0, 0.0, std::f64::consts::FRAC_PI_2, None).unwrap()[3], 4);
        assert_eq!(mark(&m, 200.0, 0.0, 0.0, None), Some([PLAYER_OFF_MAP, 127, 0, 0]));
        assert_eq!(mark(&m, 400.0, 0.0, 0.0, None), None);
        // L'envoi serre.
        let data = pack(&m.px, 3, 40);
        let mut px = vec![0; SIZE * SIZE];
        assert!(unpack(&mut px, 3, 40, &data));
        assert!((0..SIZE).all(|z| (3..43).all(|x| px[z * SIZE + x] == m.px[z * SIZE + x])));
        assert!(!unpack(&mut px, 3, 41, &data));
        // Les recettes : la copie, l'agrandissement ; l'ezu vierge.
        let full = Stack { art: 7, ..Stack::new(EZU, 1) };
        let mut grid = vec![None; 9];
        grid[0] = Some(full);
        grid[5] = Some(Stack::new(EZU_SHIRO, 1));
        grid[8] = Some(Stack::new(EZU_SHIRO, 1));
        assert_eq!(crate::craft::result(&grid), Some(Stack { n: 3, art: 7, ..Stack::new(EZU, 1) }));
        let mut grid = vec![Some(Stack::new(WASHI, 1)); 9];
        grid[4] = Some(full);
        assert_eq!(crate::craft::result(&grid), Some(Stack { art: 7 | GROW, ..Stack::new(EZU, 1) }));
        grid[4] = Some(Stack::new(crate::items::HOIBAN, 1));
        assert_eq!(crate::craft::result(&grid).map(|s| s.id), Some(EZU_SHIRO));
    }

    /// D14c : l'ezu-dai agrandit, copie, fige ; les bannieres se marquent et s'effacent ; la copie figee.
    #[test]
    fn the_ezudai_and_the_banners() {
        let map = Some(Stack { art: 5, ..Stack::new(EZU, 3) });
        let paper = Some(Stack::new(WASHI, 4));
        let blank = Some(Stack::new(EZU_SHIRO, 4));
        let pane = Some(Stack::new(blocks::SHOJI as crate::items::Id, 4));
        assert_eq!(table(map, paper, Some((0, false))), Some(Stack { art: 5 | GROW, ..Stack::new(EZU, 1) }));
        assert_eq!(table(map, paper, Some((4, false))), None, "deja a 1:16");
        assert_eq!(table(map, paper, Some((0, true))), None, "figee");
        assert_eq!(table(map, blank, Some((2, true))), Some(Stack { art: 5, ..Stack::new(EZU, 2) }));
        assert_eq!(table(map, pane, Some((0, false))), Some(Stack { art: 5 | LOCK, ..Stack::new(EZU, 1) }));
        assert_eq!(table(map, pane, Some((0, true))), None);
        assert_eq!(table(map, paper, None), None, "carte inconnue");
        assert_eq!(table(paper, map, Some((0, false))), None);
        assert!(table_accepts(0, EZU) && !table_accepts(0, WASHI) && table_accepts(1, EZU_SHIRO) && table_accepts(1, blocks::SHOJI as crate::items::Id));
        // Un ezu deja en attente d'agrandissement ne se copie pas.
        let mut grid = vec![None; 9];
        grid[0] = Some(Stack { art: 5 | GROW, ..Stack::new(EZU, 1) });
        grid[1] = blank;
        assert_eq!(crate::craft::result(&grid), None);
        // Les bannieres.
        let mut m = MapData::fresh(0, 0, 0, 0);
        let b = Banner { pos: [10, 70, -20], color: 14 };
        assert!(m.toggle_banner(b));
        assert_eq!(m.banner_marks(), vec![[BANNER + 14, 21, (-38i8) as u8, 8]]);
        assert!(m.toggle_banner(Banner { color: 3, ..b }), "une autre banniere a la meme place la remplace");
        assert_eq!(m.banners.len(), 1);
        assert!(m.toggle_banner(Banner { color: 3, ..b }), "la meme s'efface");
        assert!(m.banners.is_empty());
        assert!(!m.toggle_banner(Banner { pos: [200, 70, 0], color: 1 }), "hors de la carte");
        m.toggle_banner(b);
        let f = m.locked_copy();
        assert!(f.locked && f.banners == m.banners && f.px == m.px);
    }
}
