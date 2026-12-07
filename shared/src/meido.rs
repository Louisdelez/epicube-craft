//! Le relief de Yomi de la generation 2 (le Nether de Minecraft 26.3, en nos propres mots) :
//! - 128 blocs de haut, roche-mere en degrade au fond (pleine en 0, puis 80, 60, 40, 20 %) et au plafond (pleine en
//!   127, puis 80 a 20 % en descendant) ;
//! - la densite : un bruit 3D lent aux coins de cellules de 4 x 8 x 4 blocs, interpole, que deux glissements rendent
//!   pleine vers le plafond (de 104 a 128) et vers le fond (de −8 a 24) : de grandes cavernes, des piliers, des
//!   ponts ; la mer de lave remplit le vide sous 32 ;
//! - cinq contrees au plus proche de deux bruits climatiques (temperature, vegetation), avec leur ecart : landes de
//!   braise (0, 0), vallee des ames (0, −0,5), bois de higanbana (0,4, 0), bois d'asagi (0, 0,5 ; ecart 0,375),
//!   coulees de basalte (−0,5, 0 ; ecart 0,175) ;
//! - les sols et plafonds de chaque contree (les regles de surface) : mousses et blocs de reishi dans les bois,
//!   sable et terre des ames dans la vallee, basalte et sumi-ishi dans les coulees, sable des ames et gravier au
//!   bord de la lave dans les landes.
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::{Seed, Yomi};
use crate::util::{hash, noise2, noise3};

/// Le haut de Yomi (le dernier bloc, de roche-mere).
pub const TOP: i32 = 127;
/// La mer de lave : le vide sous ce niveau est de lave.
pub const LAVA_SEA: i32 = 32;
const CW: i32 = 4;
const CH: i32 = 8;
const LEVELS: usize = (TOP as usize + 1) / CH as usize + 1;

/// Un bruit climatique : deux octaves lentes (la premiere a 128 blocs), etirees vers la repartition de Minecraft.
fn field(seed: Seed, k: u32, x: f64, z: f64) -> f32 {
    let s = seed.wrapping_add(k);
    let n = noise2(x / 200.0, z / 200.0, s) + 0.5 * noise2(x / 100.0, z / 100.0, s.wrapping_add(7));
    (n * 0.9).clamp(-1.0, 1.0)
}

/// La contree de Yomi a cette colonne : la plus proche des cinq, ecart compris.
pub fn biome(seed: Seed, x: i32, z: i32) -> Yomi {
    let (fx, fz) = (x as f64, z as f64);
    // Le decalage des bruits (shift), pour casser les lignes droites.
    let sx = fx + noise2(fx / 96.0, fz / 96.0, seed.wrapping_add(600)) as f64 * 8.0;
    let sz = fz + noise2(fx / 96.0, fz / 96.0, seed.wrapping_add(601)) as f64 * 8.0;
    let t = field(seed, 610, sx, sz);
    let v = field(seed, 620, sx, sz);
    const POINTS: [(Yomi, f32, f32, f32); 5] = [
        (Yomi::Wastes, 0.0, 0.0, 0.0),
        (Yomi::Souls, 0.0, -0.5, 0.0),
        (Yomi::Crimson, 0.4, 0.0, 0.0),
        (Yomi::Warped, 0.0, 0.5, 0.375),
        (Yomi::Basalt, -0.5, 0.0, 0.175),
    ];
    let d = |p: &(Yomi, f32, f32, f32)| (t - p.1).powi(2) + (v - p.2).powi(2) + p.3 * p.3;
    POINTS.iter().min_by(|a, b| d(a).total_cmp(&d(b))).map_or(Yomi::Wastes, |p| p.0)
}

/// La densite brute en un coin : le bruit 3D en trois octaves, puis les glissements du plafond et du fond.
fn density(seed: Seed, x: i32, y: i32, z: i32) -> f32 {
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let s = seed.wrapping_add(630);
    let mut n = 0.0;
    let mut amp = 1.0f32;
    let mut f = 1.0f64;
    for o in 0..4u32 {
        n += noise3(fx / 64.0 * f, fy / 40.0 * f, fz / 64.0 * f, s.wrapping_add(o * 17)) * amp;
        amp *= 0.5;
        f *= 2.0;
    }
    let mut d = n * 0.85 - 0.3;
    // Le plafond : de 104 a 128, la densite glisse vers 0,9375.
    let top = ((y as f32 - 104.0) / 24.0).clamp(0.0, 1.0);
    d = d + (0.9375 - d) * top;
    // Le fond : de 24 a −8, vers 2,5.
    let bottom = ((24.0 - y as f32) / 32.0).clamp(0.0, 1.0);
    d + (2.5 - d) * bottom
}

/// Roche-mere ? Pleine en 0 et en 127, puis 80, 60, 40, 20 % en s'eloignant.
pub fn bedrock(seed: Seed, x: i32, y: i32, z: i32) -> bool {
    let k = if y <= 4 { y } else if y >= TOP - 4 { TOP - y } else { return false };
    k == 0 || (hash(x, y, z, seed.wrapping_add(640)) % 5) as i32 >= k
}

/// Le chunk de Yomi de la generation 2 : la roche, la lave, la roche-mere, puis les sols et plafonds.
pub fn chunk(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    // Les coins des cellules : 5 x 5 colonnes de 17 niveaux.
    let mut corners = [[[0.0f32; LEVELS]; 5]; 5];
    for (i, row) in corners.iter_mut().enumerate() {
        for (k, col) in row.iter_mut().enumerate() {
            for (l, d) in col.iter_mut().enumerate() {
                *d = density(seed, cx * 16 + i as i32 * CW, l as i32 * CH, cz * 16 + k as i32 * CW);
            }
        }
    }
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
            let (i, k) = (lx / CW as usize, lz / CW as usize);
            let (tx, tz) = ((lx % CW as usize) as f32 / CW as f32, (lz % CW as usize) as f32 / CW as f32);
            for y in 0..=TOP {
                let l = (y / CH) as usize;
                let ty = (y % CH) as f32 / CH as f32;
                let at = |a: usize, b: usize, c: usize| corners[i + a][k + c][l + b];
                let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let d = lerp(
                    lerp(lerp(at(0, 0, 0), at(1, 0, 0), tx), lerp(at(0, 0, 1), at(1, 0, 1), tx), tz),
                    lerp(lerp(at(0, 1, 0), at(1, 1, 0), tx), lerp(at(0, 1, 1), at(1, 1, 1), tx), tz),
                    ty,
                );
                let b = if bedrock(seed, x, y, z) {
                    BEDROCK
                } else if d > 0.0 {
                    ABYSS_ROCK
                } else if y < LAVA_SEA {
                    LAVA
                } else {
                    AIR
                };
                if b != AIR {
                    c.set(lx, y as usize, lz, b);
                }
            }
            surface(&mut c, seed, lx, lz, x, z, biome(seed, x, z));
        }
    }
    c
}

/// Les sols et plafonds d'une colonne (les regles de surface du Nether) : sous chaque sol (la roche qui a de l'air
/// ou de la lave au-dessus) et au-dessus de chaque plafond, une couche d'environ trois blocs (de 0 a 6, selon un
/// bruit) prend la matiere de sa contree. Les bruits de surface se lisent a plat, comme dans Minecraft.
fn surface(c: &mut Chunk, seed: Seed, lx: usize, lz: usize, x: i32, z: i32, biome: Yomi) {
    let flat = |k: u32, scale: f64| noise2(x as f64 / scale, z as f64 / scale, seed.wrapping_add(k));
    let depth = (3.0 + flat(650, 16.0) * 2.75 + (hash(x, 0, z, seed.wrapping_add(651)) % 4) as f32 * 0.0625) as i32;
    // Le selecteur (basalte ou sumi-ishi, sable ou terre des ames), les taches de gravier, la couche de sable des
    // ames au bord de la lave, les trous nus des bois et leurs taches de reishi.
    let selector = flat(652, 16.0) > 0.0;
    let gravel = flat(653, 32.0) > 0.0;
    let soul_layer = flat(654, 64.0) > 0.0;
    let gravel_layer = flat(655, 32.0) > 0.05;
    let bare = flat(656, 8.0) > 0.4;
    let wart = flat(657, 8.0) > 0.62;
    let solid = |b: B| b == ABYSS_ROCK || b == BEDROCK;
    let mut y = 0;
    while y <= TOP {
        if !solid(c.get(lx, y as usize, lz)) {
            y += 1;
            continue;
        }
        let lo = y;
        while y < TOP && solid(c.get(lx, y as usize + 1, lz)) {
            y += 1;
        }
        let hi = y;
        y += 1;
        let (open_above, open_below) = (hi < TOP, lo > 0);
        for v in lo..=hi {
            if c.get(lx, v as usize, lz) != ABYSS_ROCK {
                continue;
            }
            let above = hi - v;
            let below = v - lo;
            let floor = open_above && above <= depth;
            let on_floor = open_above && above == 0;
            let ceil = open_below && below <= depth;
            let near_lava = (30..=35).contains(&v);
            let to = match biome {
                Yomi::Basalt if ceil => BASALT,
                Yomi::Basalt if floor => {
                    if gravel && near_lava {
                        GRAVEL
                    } else if selector {
                        BASALT
                    } else {
                        crate::ishi::block(crate::ishi::SUMI)
                    }
                }
                Yomi::Souls if ceil || floor => {
                    if floor && gravel && near_lava {
                        GRAVEL
                    } else if selector {
                        SOUL_SAND
                    } else {
                        crate::yomi::TAMA_TSUCHI
                    }
                }
                Yomi::Crimson | Yomi::Warped if on_floor && v >= 31 && !bare => {
                    let warped = biome == Yomi::Warped;
                    match (wart, warped) {
                        (true, false) => crate::yomi::KOBU,
                        (true, true) => crate::yomi::KOBU_ASAGI,
                        (false, false) => CRIMSON_MOSS,
                        (false, true) => crate::yomi::ASAGI_KOKE,
                    }
                }
                Yomi::Wastes if floor && soul_layer && near_lava && !on_floor => SOUL_SAND,
                Yomi::Wastes if on_floor && gravel_layer && (31..=35).contains(&v) => GRAVEL,
                Yomi::Wastes if on_floor && soul_layer && near_lava => SOUL_SAND,
                _ => continue,
            };
            c.set(lx, v as usize, lz, to);
        }
    }
}

/// Le chunk de Yomi de la generation 2, decore : son relief et celui de ses huit voisins, ou l'on rejoue le decor
/// de chacun (ce qui deborde d'un voisin tombe aussi ici), puis ses minerais et ses sources.
pub fn generate(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut r = Region::with(cx, cz, TOP + 1, ABYSS_ROCK, |x, z| chunk(seed, x, z));
    // Les etapes de Minecraft : les ouvrages de surface (deltas, colonnes, piliers), les decorations souterraines
    // (amas, feu, braise, champignons), puis la vegetation.
    for stage in 0..3 {
        for ncz in cz - 1..=cz + 1 {
            for ncx in cx - 1..=cx + 1 {
                decorate(&mut r, seed, ncx, ncz, stage);
            }
        }
    }
    // Les ouvrages : les torii en ruine et les fossiles de la vallee des ames.
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            if let Some(ruin) = ruin_at(seed, ncx, ncz) {
                place_ruin(&mut r, &ruin);
            }
            fossil(&mut r, seed, ncx, ncz);
        }
    }
    let mut c = r.center();
    ores(&mut c, seed, cx, cz);
    springs(&mut c, seed, cx, cz);
    c
}

/// Trois chunks sur trois (de Yomi, de Takamagahara), ou se pose le decor : le chunk du milieu et ses huit voisins,
/// sur `rh` blocs de haut.
pub(crate) struct Region {
    x0: i32,
    z0: i32,
    rh: i32,
    /// Ce qu'on lit hors de la region (la roche en Yomi, ou rien ne pousse ; le vide au Zenith).
    outside: B,
    b: Vec<B>,
    m: Vec<u8>,
}

const RW: i32 = 48;

impl Region {
    /// La region autour du chunk (cx, cz), chaque chunk fait par `make`.
    pub(crate) fn with(cx: i32, cz: i32, rh: i32, outside: B, make: impl Fn(i32, i32) -> Chunk) -> Region {
        let n = (RW * RW * rh) as usize;
        let mut r = Region { x0: (cx - 1) * 16, z0: (cz - 1) * 16, rh, outside, b: vec![AIR; n], m: vec![0; n] };
        for dz in 0..3 {
            for dx in 0..3 {
                let c = make(cx - 1 + dx, cz - 1 + dz);
                for y in 0..rh {
                    for lz in 0..16 {
                        for lx in 0..16 {
                            let i = r.idx(dx * 16 + lx, y, dz * 16 + lz);
                            r.b[i] = c.get(lx as usize, y as usize, lz as usize);
                        }
                    }
                }
            }
        }
        r
    }
    pub(crate) fn idx(&self, x: i32, y: i32, z: i32) -> usize {
        ((y * RW + z) * RW + x) as usize
    }
    fn local(&self, p: [i32; 3]) -> Option<usize> {
        let (x, z) = (p[0] - self.x0, p[2] - self.z0);
        ((0..RW).contains(&x) && (0..self.rh).contains(&p[1]) && (0..RW).contains(&z)).then(|| self.idx(x, p[1], z))
    }
    pub(crate) fn get(&self, p: [i32; 3]) -> B {
        self.local(p).map_or(if p[1] < 0 { BEDROCK } else { self.outside }, |i| self.b[i])
    }
    pub(crate) fn set(&mut self, p: [i32; 3], b: B, m: u8) {
        if let Some(i) = self.local(p) {
            self.b[i] = b;
            self.m[i] = m;
        }
    }
    /// L'acces des fonctions de `shared::yomi` : lire (None) ou poser.
    pub(crate) fn world(&mut self) -> impl FnMut([i32; 3], Option<(B, u8)>) -> B + '_ {
        move |p, set| match set {
            Some((b, m)) => {
                self.set(p, b, m);
                b
            }
            None => self.get(p),
        }
    }
    pub(crate) fn center(&self) -> Chunk {
        let mut c = Chunk::new();
        for y in 0..self.rh {
            for lz in 0..16 {
                for lx in 0..16 {
                    let i = self.idx(16 + lx, y, 16 + lz);
                    let j = crate::chunk::idx(lx as usize, y as usize, lz as usize);
                    c.b[j] = self.b[i];
                    c.m[j] = self.m[i];
                }
            }
        }
        c
    }
}

/// Le n-ieme sol (depuis le haut) d'une colonne : une case d'air (ou de lave pour `lava`) sur un bloc plein
/// (CountOnEveryLayerPlacement).
fn layer(r: &Region, x: i32, z: i32, n: usize) -> Option<i32> {
    let mut k = 0;
    let mut y = TOP - 1;
    while y > 0 {
        let here = r.get([x, y, z]);
        let below = r.get([x, y - 1, z]);
        if here == AIR && below != AIR && below != LAVA && solid_ground(below) {
            if k == n {
                return Some(y);
            }
            k += 1;
            // Sauter ce sol : descendre jusqu'au prochain vide sous lui.
            y -= 1;
            while y > 0 && r.get([x, y, z]) != AIR {
                y -= 1;
            }
            continue;
        }
        y -= 1;
    }
    None
}

fn solid_ground(b: B) -> bool {
    !matches!(b, AIR | LAVA | FIRE | ONIBI) && !crate::yomi::is_floor_plant(b) && !crate::yomi::is_vine(b)
}

/// Les origines « a chaque etage » de `count` essais par etage, jusqu'au premier etage ou aucun ne trouve de sol.
fn every_layer(r: &Region, rng: &mut crate::util::Rng, x0: i32, z0: i32, count: usize) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for n in 0..32 {
        let mut any = false;
        for _ in 0..count {
            let (x, z) = (x0 + rng.range(0, 16), z0 + rng.range(0, 16));
            if let Some(y) = layer(r, x, z, n) {
                out.push([x, y, z]);
                any = true;
            }
        }
        if !any {
            break;
        }
    }
    out
}

/// Le decor d'un chunk voisin (ou de celui-ci), a une etape donnee.
fn decorate(r: &mut Region, seed: Seed, cx: i32, cz: i32, stage: u32) {
    use crate::yomi as y;
    let mut rng = crate::util::Rng::new((hash(cx, stage as i32, cz, seed.wrapping_add(660)) as u64) << 20 | 1);
    let (x0, z0) = (cx * 16, cz * 16);
    let here = biome(seed, x0 + 8, z0 + 8);
    let at = |p: [i32; 3]| biome(seed, p[0], p[2]);
    let pick = |rng: &mut crate::util::Rng, lo: i32, hi: i32| [x0 + rng.range(0, 16), rng.range(lo, hi + 1), z0 + rng.range(0, 16)];
    match stage {
        0 => {
            if here == Yomi::Basalt {
                // Les deltas de lave et leur rebord de roche ardente, 40 par etage.
                for p in every_layer(r, &mut rng, x0, z0, 40) {
                    if at(p) == Yomi::Basalt {
                        delta(r, &mut rng, [p[0], p[1] - 1, p[2]]);
                    }
                }
                // Les petites colonnes (4 par etage) et les grandes (2 par etage).
                for (count, reach, lo, hi) in [(4, (1, 1), 1, 4), (2, (2, 3), 5, 10)] {
                    for p in every_layer(r, &mut rng, x0, z0, count) {
                        if at(p) == Yomi::Basalt {
                            let reach = rng.range(reach.0, reach.1 + 1);
                            columns(r, &mut rng, p, reach, lo, hi);
                        }
                    }
                }
            }
            if here == Yomi::Souls {
                // Les piliers de basalte de la vallee, du plafond au sol (10 essais).
                for _ in 0..10 {
                    let p = pick(&mut rng, 0, TOP);
                    if at(p) == Yomi::Souls {
                        pillar(r, &mut rng, p);
                    }
                }
            }
        }
        1 => {
            if here == Yomi::Basalt {
                // Les amas de basalte (75) et de sumi-ishi (25) dans la roche.
                for (count, to) in [(75, BASALT), (25, crate::ishi::block(crate::ishi::SUMI))] {
                    for _ in 0..count {
                        let p = pick(&mut rng, 0, TOP);
                        let radius = rng.range(3, 8);
                        blob(r, &mut rng, p, radius, to);
                    }
                }
            }
            // Le feu sur la roche (de 0 a 5 touffes), le feu des ames sur les sables et terres des ames de la vallee.
            for soul in [false, true] {
                if soul && here != Yomi::Souls {
                    continue;
                }
                let n = rng.range(0, 6);
                for _ in 0..n {
                    let o = pick(&mut rng, 4, TOP - 4);
                    for _ in 0..96 {
                        let p = [o[0] + rng.range(0, 8) - rng.range(0, 8), o[1] + rng.range(0, 4) - rng.range(0, 4), o[2] + rng.range(0, 8) - rng.range(0, 8)];
                        let below = r.get([p[0], p[1] - 1, p[2]]);
                        let ok = if soul { matches!(below, SOUL_SAND) || below == y::TAMA_TSUCHI } else { below == ABYSS_ROCK };
                        if r.get(p) == AIR && ok {
                            r.set(p, if soul { ONIBI } else { FIRE }, 0);
                        }
                    }
                }
            }
            // La braise des plafonds : en plus (0 a 9, vers le bas) et ordinaire (10).
            let extra = { let k = rng.range(0, 10); rng.range(0, k + 1) };
            for (n, lo, hi) in [(extra, 4, TOP - 4), (10, 0, TOP)] {
                for _ in 0..n {
                    let p = pick(&mut rng, lo, hi);
                    glowstone(r, &mut rng, p);
                }
            }
            // Les champignons, une fois sur deux chacun.
            for m in [SHIITAKE, BENITENGU] {
                if rng.range(0, 2) == 0 {
                    let o = pick(&mut rng, 0, TOP);
                    for _ in 0..96 {
                        let p = [o[0] + rng.range(0, 8) - rng.range(0, 8), o[1] + rng.range(0, 4) - rng.range(0, 4), o[2] + rng.range(0, 8) - rng.range(0, 8)];
                        if r.get(p) == AIR && solid_ground(r.get([p[0], p[1] - 1, p[2]])) && r.get([p[0], p[1] - 1, p[2]]) != FIRE {
                            r.set(p, m, 0);
                        }
                    }
                }
            }
        }
        _ => match here {
            Yomi::Crimson | Yomi::Warped => {
                let warped = here == Yomi::Warped;
                // Les champignons geants (8 par etage), la vegetation (6, ou 5), les pousses (4, l'asagi).
                let fungus = if warped { y::ASAGI_TAKE } else { y::KURENAI_TAKE };
                for p in every_layer(r, &mut rng, x0, z0, 8) {
                    if at(p) == here {
                        let mut w = r.world();
                        y::huge_fungus(&mut w, &mut rng, p, fungus, false, TOP);
                    }
                }
                for p in every_layer(r, &mut rng, x0, z0, if warped { 5 } else { 6 }) {
                    if at(p) == here {
                        let mut w = r.world();
                        y::vegetation(&mut w, &mut rng, p, warped, false, 8, 4);
                    }
                }
                if warped {
                    for p in every_layer(r, &mut rng, x0, z0, 4) {
                        if at(p) == here {
                            let mut w = r.world();
                            y::vegetation(&mut w, &mut rng, p, true, true, 8, 4);
                        }
                    }
                }
                // Les lianes : shidare-zuru sous les plafonds du kurenai, nejire-zuru sur les sols de l'asagi (10).
                for _ in 0..10 {
                    let p = pick(&mut rng, 0, TOP);
                    if at(p) != here {
                        continue;
                    }
                    if warped {
                        let mut w = r.world();
                        y::twisting(&mut w, &mut rng, p, 8, 4, 8);
                    } else {
                        weeping(r, &mut rng, p);
                    }
                }
            }
            _ => {}
        },
    }
}

/// Un delta : une flaque de lave sur un sol plat, bordee de roche ardente (DeltaFeature : 3 a 7 de large, rebord
/// de 0 a 2, neuf fois sur dix). `p` est le sol.
fn delta(r: &mut Region, rng: &mut crate::util::Rng, p: [i32; 3]) {
    let rimmed = rng.f() < 0.9;
    let (ri, rj) = if rimmed { (rng.range(0, 3), rng.range(0, 3)) } else { (0, 0) };
    let rim = rimmed && ri != 0 && rj != 0;
    let (k, l) = (rng.range(3, 8), rng.range(3, 8));
    let reach = k.max(l);
    let clear = |r: &Region, q: [i32; 3]| {
        let b = r.get(q);
        if matches!(b, LAVA | BEDROCK | AIR) || r.get([q[0], q[1] + 1, q[2]]) != AIR {
            return false;
        }
        [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]].iter().all(|d| {
            let n = r.get([q[0] + d[0], q[1] + d[1], q[2] + d[2]]);
            n != AIR && solid_ground(n)
        })
    };
    for dz in -l..=l {
        for dx in -k..=k {
            if dx.abs() + dz.abs() > reach {
                continue;
            }
            let q = [p[0] + dx, p[1], p[2] + dz];
            if clear(r, q) {
                if rim {
                    r.set(q, crate::awa::ARDENT, 0);
                }
                let lq = [q[0] + ri, q[1], q[2] + rj];
                if clear(r, lq) || !rim {
                    r.set(lq, LAVA, 0);
                }
            }
        }
    }
}

/// Des colonnes de basalte qui montent du sol (BasaltColumnsFeature) : dans `reach` autour du point, de `lo` a `hi`
/// de haut, jusqu'au plafond.
fn columns(r: &mut Region, rng: &mut crate::util::Rng, p: [i32; 3], reach: i32, lo: i32, hi: i32) {
    let height = rng.range(lo, hi + 1);
    let n = 1 + reach * 2 + rng.range(0, 1 + reach * reach);
    for _ in 0..n {
        let (dx, dz) = (rng.range(-reach, reach + 1), rng.range(-reach, reach + 1));
        let h = (height - (dx.abs() + dz.abs()) * rng.range(0, 2)).max(1);
        let mut q = [p[0] + dx, p[1] + 2, p[2] + dz];
        // Descendre jusqu'au sol de la colonne (pas plus de quatre).
        let mut steps = 0;
        while steps < 6 && matches!(r.get([q[0], q[1] - 1, q[2]]), AIR | LAVA) {
            q[1] -= 1;
            steps += 1;
        }
        if !solid_ground(r.get([q[0], q[1] - 1, q[2]])) {
            continue;
        }
        for k in 0..h {
            let c = [q[0], q[1] + k, q[2]];
            if !matches!(r.get(c), AIR | LAVA | FIRE) {
                break;
            }
            r.set(c, BASALT, 0);
        }
    }
}

/// Un pilier de basalte de la vallee des ames (BasaltPillarFeature) : sous un plafond, une colonne qui descend
/// jusqu'au sol, avec quelques blocs de basalte accroches a son sommet et a son pied.
fn pillar(r: &mut Region, rng: &mut crate::util::Rng, p: [i32; 3]) {
    if r.get(p) != AIR || r.get([p[0], p[1] + 1, p[2]]) == AIR {
        return;
    }
    let mut q = p;
    let mut top_extra = [true; 4];
    let mut bottom_extra = [true; 4];
    while r.get(q) == AIR {
        r.set(q, BASALT, 0);
        for (k, d) in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().enumerate() {
            if top_extra[k] && rng.range(0, 3) == 0 {
                let s = [q[0] + d[0], q[1], q[2] + d[2]];
                if r.get(s) == AIR {
                    r.set(s, BASALT, 0);
                }
            } else {
                top_extra[k] = false;
            }
        }
        q[1] -= 1;
        if q[1] <= 1 {
            return;
        }
    }
    for (k, d) in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().enumerate() {
        if bottom_extra[k] && rng.range(0, 3) == 0 {
            let s = [q[0] + d[0], q[1] + 1, q[2] + d[2]];
            if r.get(s) == AIR {
                r.set(s, BASALT, 0);
            }
        } else {
            bottom_extra[k] = false;
        }
    }
}

/// Un amas qui change la roche de Yomi en `to` dans une boule de `radius` (ReplaceBlobsFeature).
fn blob(r: &mut Region, rng: &mut crate::util::Rng, p: [i32; 3], radius: i32, to: B) {
    // L'amas part de la roche la plus proche sous le point.
    let mut c = p;
    while c[1] > 1 && r.get(c) != ABYSS_ROCK {
        c[1] -= 1;
    }
    if r.get(c) != ABYSS_ROCK {
        return;
    }
    let (rx, ry, rz) = (radius + rng.range(-1, 2), radius + rng.range(-1, 2), radius + rng.range(-1, 2));
    let m = rx.max(ry).max(rz);
    for dy in -ry..=ry {
        for dz in -rz..=rz {
            for dx in -rx..=rx {
                if dx.abs() + dy.abs() + dz.abs() > m {
                    continue;
                }
                let q = [c[0] + dx, c[1] + dy, c[2] + dz];
                if r.get(q) == ABYSS_ROCK {
                    r.set(q, to, 0);
                }
            }
        }
    }
}

/// Une grappe de braise qui pend d'un plafond de roche (GlowstoneFeature : 1500 essais, chacun prend s'il ne touche
/// qu'un bloc de braise).
fn glowstone(r: &mut Region, rng: &mut crate::util::Rng, p: [i32; 3]) {
    if r.get(p) != AIR || r.get([p[0], p[1] + 1, p[2]]) != ABYSS_ROCK {
        return;
    }
    r.set(p, EMBER, 0);
    for _ in 0..1500 {
        let q = [p[0] + rng.range(0, 8) - rng.range(0, 8), p[1] - rng.range(0, 12), p[2] + rng.range(0, 8) - rng.range(0, 8)];
        if r.get(q) != AIR {
            continue;
        }
        let n = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].iter().filter(|d| r.get([q[0] + d[0], q[1] + d[1], q[2] + d[2]]) == EMBER).count();
        if n == 1 {
            r.set(q, EMBER, 0);
        }
    }
}

/// Les shidare-zuru d'un plafond (WeepingVinesFeature) : sous la roche ou un bloc de reishi, des blocs de reishi
/// accroches (200 essais), puis des lianes qui en pendent (100 essais).
fn weeping(r: &mut Region, rng: &mut crate::util::Rng, p: [i32; 3]) {
    use crate::yomi as y;
    let roof = |b: B| b == ABYSS_ROCK || b == y::KOBU;
    if r.get(p) != AIR || !roof(r.get([p[0], p[1] + 1, p[2]])) {
        return;
    }
    r.set(p, y::KOBU, 0);
    for _ in 0..200 {
        let q = [p[0] + rng.range(0, 6) - rng.range(0, 6), p[1] + rng.range(0, 2) - rng.range(0, 5), p[2] + rng.range(0, 6) - rng.range(0, 6)];
        if r.get(q) != AIR {
            continue;
        }
        let n = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].iter().filter(|d| roof(r.get([q[0] + d[0], q[1] + d[1], q[2] + d[2]]))).count();
        if n == 1 {
            r.set(q, y::KOBU, 0);
        }
    }
    for _ in 0..100 {
        let q = [p[0] + rng.range(0, 8) - rng.range(0, 8), p[1] + rng.range(0, 2) - rng.range(0, 7), p[2] + rng.range(0, 8) - rng.range(0, 8)];
        if r.get(q) != AIR || !roof(r.get([q[0], q[1] + 1, q[2]])) {
            continue;
        }
        let mut h = rng.range(1, 9);
        if rng.range(0, 6) == 0 {
            h *= 2;
        }
        if rng.range(0, 5) == 0 {
            h = 1;
        }
        let mut w = r.world();
        y::vine_column(&mut w, rng, q, h, 17, 25, false);
    }
}

/// Un torii en ruine de Yomi (ruined_portal_nether) : sa place, s'il est geant, son orientation, sa poche d'air.
#[derive(Clone, Copy, Debug)]
pub struct Ruin {
    pub origin: [i32; 3],
    pub giant: bool,
    pub turned: bool,
    pub pocket: bool,
    pub seed: u32,
    /// G90 : son dessin (un des dix, ou des trois geants, en generation 4).
    pub design: crate::structures::RuinDesign,
}

/// Le torii en ruine dont la place tombe dans ce chunk : un par region de 40 chunks, a 15 au moins de ses voisins
/// (le placement des portails en ruine), sa hauteur tiree comme dans le Nether (IN_NETHER) : dans sa poche d'air de
/// 32 a 100 une fois sur deux, sinon de 27 a 29 ou de 29 a 100.
pub fn ruin_at(seed: Seed, cx: i32, cz: i32) -> Option<Ruin> {
    let (rx, rz) = (cx.div_euclid(40), cz.div_euclid(40));
    let mut rng = crate::util::Rng::new((hash(rx, 690, rz, seed.wrapping_add(34222645)) as u64) << 12 | 7);
    let (ox, oz) = (rx * 40 + rng.range(0, 25), rz * 40 + rng.range(0, 25));
    if (ox, oz) != (cx, cz) {
        return None;
    }
    let (x, z) = (cx * 16 + rng.range(4, 12), cz * 16 + rng.range(4, 12));
    let pocket = rng.f() < 0.5;
    let y = if pocket {
        rng.range(32, 101)
    } else if rng.f() < 0.5 {
        rng.range(27, 30)
    } else {
        rng.range(29, 101)
    };
    let (giant, turned, own) = (rng.range(0, 20) == 0, rng.range(0, 2) == 0, rng.next());
    let design = crate::structures::ruin_design(giant, seed.gen() >= 4, own);
    Some(Ruin { origin: [x, y, z], giant, turned, pocket, seed: own, design })
}

/// Pose un torii en ruine de Yomi : sa poche d'air, son sol de roche de Yomi semee de roche ardente, de sumi-ishi
/// au bord (les pierres que Minecraft change en pierre noire), sa case de lave, un pied de roche qui descend
/// jusqu'au sol s'il flotte ; son cadre d'obsidienne incomplet, ses eclats, son or et son coffre.
fn place_ruin(r: &mut Region, ruin: &Ruin) {
    let d = ruin.design;
    let (a, b, top) = (d.a, d.b, d.top);
    let [x0, y0, z0] = ruin.origin;
    // (along, across) -> monde : le cadre court le long de x, ou de z s'il est tourne.
    let w = |u: i32, v: i32, y: i32| if ruin.turned { [x0 + v, y, z0 + u] } else { [x0 + u, y, z0 + v] };
    let roll = |u: i32, v: i32, k: i32| (hash(u, k, v, ruin.seed) % 1000) as f32 / 1000.0;
    if ruin.pocket {
        for v in -2..=2 {
            for u in a - 2..=b + 2 {
                for dy in 1..=top + 1 {
                    let p = w(u, v, y0 + dy);
                    if r.get(p) != BEDROCK {
                        r.set(p, AIR, 0);
                    }
                }
            }
        }
    }
    let mid = (a + b) as f32 / 2.0;
    let reach = if ruin.giant { 6.0 } else { 4.5 };
    let sumi = crate::ishi::block(crate::ishi::SUMI);
    let bricks = crate::ishi::block(crate::ishi::SUMI_BRIQUES);
    for v in -7..=7 {
        for u in a - 7..=b + 7 {
            let dist = ((u as f32 - mid).powi(2) + (v * v) as f32).sqrt();
            if dist > reach || roll(u, v, 1) >= 1.0 - dist / reach * 0.7 {
                continue;
            }
            let blk = if (u, v) == (b, -2) {
                LAVA
            } else if dist > reach * 0.6 && roll(u, v, 3) < 0.4 {
                if roll(u, v, 4) < 0.5 { sumi } else { bricks }
            } else if roll(u, v, 2) < 0.07 {
                crate::awa::ARDENT
            } else {
                ABYSS_ROCK
            };
            let p = w(u, v, y0);
            if r.get(p) == BEDROCK {
                continue;
            }
            r.set(p, blk, 0);
            // Le pied : la roche descend jusqu'au sol (ou la mer de lave), en s'amincissant.
            let depth = ((reach - dist) * 2.0) as i32 + 1;
            for k in 1..=depth {
                let q = w(u, v, y0 - k);
                if !matches!(r.get(q), AIR | LAVA) {
                    break;
                }
                r.set(q, ABYSS_ROCK, 0);
            }
        }
    }
    for u in a - d.eave..=b + d.eave {
        for dy in 0..=top {
            // Debout dans son plan, ou couche sur son sol (G90).
            let [cu, cv, cy] = d.cell(u, dy);
            let p = w(cu, cv, y0 + cy);
            match d.frame(u, dy, ruin.seed) {
                Some(true) if r.get(p) != BEDROCK => r.set(p, crate::structures::ruin_frame_block(u, dy, ruin.seed), 0),
                Some(false) if dy > 0 && !d.lying && r.get(p) != BEDROCK => r.set(p, AIR, 0),
                _ => {}
            }
        }
    }
    let gold = if ruin.giant { [(a - 2, -1), (b + 2, 2)] } else { [(a - 2, -1), (a - 2, -1)] };
    for (u, v) in [(b + 1, 1), (a - 1, 1), (b - 1, -1), gold[0], gold[1]] {
        let p = w(u, v, y0 + 1);
        if r.get(p) != AIR {
            continue;
        }
        if (u, v) == (b + 1, 1) {
            r.set(p, CHEST, crate::structures::LOOT_RUIN);
        } else if gold.contains(&(u, v)) {
            if roll(u, v, 6) < 0.7 {
                r.set(p, GOLD_BLOCK, 0);
            }
        } else if roll(u, v, 5) < 0.5 {
            r.set(p, OBSIDIAN, 0);
        }
    }
}

/// Les formes des fossiles de la vallee des ames : (longueur de l'echine, pas des cotes (0 : aucune), hauteur des
/// cotes, crane (0 aucun, 1 petit, 2 grand), couche sur le flanc (les cotes d'un seul cote), echine arquee). Les six
/// premieres sont celles de la generation 2 ; la generation 4 en a quatorze, autant que les gabarits de Minecraft
/// (G78), tirees a parts egales.
const FOSSILS: [(i32, i32, i32, u8, bool, bool); 14] = [
    (3, 2, 2, 1, false, false),
    (5, 2, 3, 0, false, false),
    (7, 2, 2, 1, false, false),
    (3, 2, 3, 0, false, false),
    (5, 2, 2, 1, false, false),
    (7, 0, 3, 0, false, false),
    (5, 1, 3, 1, false, false),
    (7, 1, 2, 0, false, false),
    (1, 0, 2, 2, false, false),
    (3, 2, 3, 1, true, false),
    (7, 2, 2, 1, false, true),
    (9, 2, 3, 0, false, false),
    (5, 2, 2, 2, false, false),
    (3, 1, 2, 0, true, false),
];

/// Les os d'un fossile de forme `shape`, l'echine le long de (dx, dz) a partir de l'origine, au niveau 1.
fn fossil_bones(shape: usize, dx: i32, dz: i32) -> Vec<[i32; 3]> {
    let (len, step, h, skull, flank, arch) = FOSSILS[shape];
    let mut out = Vec::new();
    for k in 0..len {
        let lift = (arch && k >= len / 3 && k < len - len / 3) as i32;
        let s = [dx * k, 1 + lift, dz * k];
        out.push(s);
        // Les cotes : un arceau tous les `step` pas, de `h` de haut.
        if step > 0 && k % step == step - 1 {
            for side in if flank { &[1][..] } else { &[-1, 1][..] } {
                for up in 0..h {
                    let off = if up == h - 1 { *side } else { side * 2 };
                    out.push([s[0] + dz * off, s[1] + up - (up == 0) as i32, s[2] + dx * off]);
                }
            }
        }
    }
    // Le crane, au bout de l'echine : deux de haut, d'un ou deux blocs d'epaisseur.
    if skull > 0 {
        let e = [dx * len, 1, dz * len];
        let wide = if skull == 2 { [-1, 0, 1].as_slice() } else { [0].as_slice() };
        for w in wide {
            for (a, b, c) in [(0, 0, 0), (0, 1, 0), (dx, 0, dz), (dx, 1, dz)] {
                out.push([e[0] + a + dz * w, e[1] + b, e[2] + c + dx * w]);
            }
        }
    }
    out
}

/// Un fossile de la vallee des ames (nether_fossil : une place tous les deux chunks, a un pres) : sur un sol de
/// sable ou de terre des ames entre 32 et 120, un squelette d'os a demi enfoui — une echine, des cotes en arceaux,
/// parfois un crane — de l'une de six formes (quatorze en generation 4), tourne au hasard.
fn fossil(r: &mut Region, seed: Seed, cx: i32, cz: i32) {
    let (rx, rz) = (cx.div_euclid(2), cz.div_euclid(2));
    let mut rng = crate::util::Rng::new((hash(rx, 700, rz, seed.wrapping_add(14357921)) as u64) << 12 | 9);
    let (ox, oz) = (rx * 2 + rng.range(0, 1), rz * 2 + rng.range(0, 1));
    if (ox, oz) != (cx, cz) {
        return;
    }
    let (x, z) = (cx * 16 + rng.range(0, 16), cz * 16 + rng.range(0, 16));
    if biome(seed, x, z) != Yomi::Souls {
        return;
    }
    // Le sol : en descendant d'une hauteur tiree de 32 a 120, la premiere case d'air sur un bloc plein.
    let mut y = rng.range(32, 121);
    while y > 32 && !(r.get([x, y, z]) == AIR && solid_ground(r.get([x, y - 1, z]))) {
        y -= 1;
    }
    if y <= 32 {
        return;
    }
    let shape = rng.range(0, if seed.gen() >= 4 { 14 } else { 6 }) as usize;
    let (dx, dz) = if rng.range(0, 2) == 0 { (1, 0) } else { (0, 1) };
    let sunk = rng.range(0, 2);
    let base = y - sunk;
    for [a, b, c] in fossil_bones(shape, dx, dz) {
        let p = [x + a, base + b, z + c];
        if matches!(r.get(p), AIR | ABYSS_ROCK | SOUL_SAND) || r.get(p) == crate::yomi::TAMA_TSUCHI {
            r.set(p, BONE_BLOCK, 0);
        }
    }
}

/// Les minerais de Yomi, dans la roche du chunk (les ore_*_nether de Minecraft) : sekiei (16, taille 14 ; 32 dans
/// les coulees), or (10, taille 10 ; 20), sable de fer (un amas de 3 vers le fond et un de 2, caches), roche ardente
/// (4 de 33 autour de la mer de lave), gravier (2 de 33), sumi-ishi (2 de 33), sable des ames (12 de 12, la vallee).
fn ores(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let mut rng = crate::util::Rng::new((hash(cx, 670, cz, seed.n) as u64) << 16 | 3);
    let deltas = biome(seed, cx * 16 + 8, cz * 16 + 8) == Yomi::Basalt;
    let souls = biome(seed, cx * 16 + 8, cz * 16 + 8) == Yomi::Souls;
    let lode = |c: &mut Chunk, ore: B, meta: u8, count: i32, lo: i32, hi: i32, size: i32, hidden: bool, rng: &mut crate::util::Rng| {
        for _ in 0..count {
            let (mut x, mut y, mut z) = (rng.range(1, 15), rng.range(lo, hi + 1), rng.range(1, 15));
            for _ in 0..size {
                let (ux, uy, uz) = (x.clamp(1, 14) as usize, y.clamp(1, TOP - 1) as usize, z.clamp(1, 14) as usize);
                let open = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
                    .iter()
                    .any(|(dx, dy, dz)| matches!(c.get((ux as i32 + dx) as usize, (uy as i32 + dy) as usize, (uz as i32 + dz) as usize), AIR | LAVA));
                if c.get(ux, uy, uz) == ABYSS_ROCK && !(hidden && open) {
                    let i = crate::chunk::idx(ux, uy, uz);
                    c.b[i] = ore;
                    c.m[i] = meta;
                }
                match rng.range(0, 3) {
                    0 => x += rng.range(-1, 2),
                    1 => y += rng.range(-1, 2),
                    _ => z += rng.range(-1, 2),
                }
            }
        }
    };
    lode(c, crate::awa::ARDENT, 0, 4, 27, 36, 33, false, &mut rng);
    lode(c, GRAVEL, 0, 2, 5, 41, 33, false, &mut rng);
    lode(c, crate::ishi::block(crate::ishi::SUMI), 0, 2, 5, 31, 33, false, &mut rng);
    if souls {
        lode(c, SOUL_SAND, 0, 12, 0, 31, 12, false, &mut rng);
    }
    lode(c, GOLD_ORE, 2, if deltas { 20 } else { 10 }, 10, TOP - 10, 10, false, &mut rng);
    lode(c, crate::yomi::SEKIEI_ORE, 0, if deltas { 32 } else { 16 }, 10, TOP - 10, 14, false, &mut rng);
    // Le sable de fer : un amas vers le fond (8 a 24, en triangle), un autre n'importe ou de 8 a 119.
    let deep = 8 + rng.range(0, 9) + rng.range(0, 9);
    lode(c, SATETSU, 0, 1, deep, deep, 3, true, &mut rng);
    lode(c, SATETSU, 0, 1, 8, TOP - 8, 2, true, &mut rng);
}

/// Les sources de lave des parois de Yomi (spring_open : 8, quatre roches et un trou ; spring_closed : 16, cinq
/// roches), de 10 a 117 : le serveur les fait couler au chargement.
fn springs(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let mut rng = crate::util::Rng::new((hash(cx, 680, cz, seed.n) as u64) << 16 | 5);
    for (n, holes) in [(8, 1), (16, 0)] {
        for _ in 0..n {
            let (lx, y, lz) = (rng.range(1, 15), rng.range(10, TOP - 9), rng.range(1, 15));
            let at = |dx: i32, dy: i32, dz: i32| c.get((lx + dx) as usize, (y + dy) as usize, (lz + dz) as usize);
            if at(0, 1, 0) != ABYSS_ROCK || !matches!(at(0, 0, 0), AIR | ABYSS_ROCK) {
                continue;
            }
            let around = [at(1, 0, 0), at(-1, 0, 0), at(0, 0, 1), at(0, 0, -1), at(0, -1, 0)];
            let rocks = around.iter().filter(|b| **b == ABYSS_ROCK).count();
            let air = around.iter().filter(|b| **b == AIR).count();
            if rocks == 5 - holes && air == holes {
                let i = crate::chunk::idx(lx as usize, y as usize, lz as usize);
                c.b[i] = LAVA;
                c.m[i] = crate::gen::SPRING;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: Seed = Seed::new(12345, 2);

    /// E8b : roche-mere en degrade en haut et en bas, mer de lave sous 32, de grandes cavernes, les cinq contrees
    /// en parts raisonnables, et leurs sols.
    #[test]
    fn yomi_of_the_second_generation() {
        let mut counts = std::collections::HashMap::new();
        for i in 0..80 {
            for k in 0..80 {
                *counts.entry(biome(SEED, i * 40 - 1600, k * 40 - 1600)).or_insert(0) += 1;
            }
        }
        for y in [Yomi::Wastes, Yomi::Souls, Yomi::Crimson, Yomi::Warped, Yomi::Basalt] {
            let n = counts.get(&y).copied().unwrap_or(0);
            println!("{y:?} : {n} sur 6400");
            assert!((500..2600).contains(&n), "{y:?} : {n} sur 6400");
        }
        let (mut air, mut lava, mut total) = (0, 0, 0);
        let mut found = std::collections::HashSet::new();
        for cx in -6..6 {
            for cz in -6..6 {
                let c = chunk(SEED, cx * 9, cz * 9);
                for lz in 0..16 {
                    for lx in 0..16 {
                        assert_eq!(c.get(lx, 0, lz), BEDROCK);
                        assert_eq!(c.get(lx, TOP as usize, lz), BEDROCK);
                        assert_ne!(c.get(lx, 5, lz), BEDROCK);
                        assert_ne!(c.get(lx, TOP as usize - 5, lz), BEDROCK);
                        for y in 1..TOP as usize {
                            let b = c.get(lx, y, lz);
                            total += 1;
                            if b == AIR {
                                air += 1;
                                assert!(y >= LAVA_SEA as usize);
                            }
                            if b == LAVA {
                                lava += 1;
                            }
                            found.insert(b);
                        }
                        assert_eq!(c.get(lx, 128, lz), AIR);
                    }
                }
            }
        }
        let open = (air + lava) as f32 / total as f32;
        assert!((0.2..0.6).contains(&open), "vide {open}");
        for b in [CRIMSON_MOSS, crate::yomi::ASAGI_KOKE, SOUL_SAND, crate::yomi::TAMA_TSUCHI, BASALT, GRAVEL] {
            assert!(found.contains(&b), "{:?} manque", crate::props::key(b));
        }
    }

    /// E8c : le decor de chaque contree, les minerais et les sources, sans couture au bord des chunks.
    #[test]
    fn yomi_is_decorated() {
        use crate::woods;
        use crate::yomi as y;
        let find = |want: Yomi| {
            (0..400).flat_map(|i| (0..400).map(move |k| (i * 16 - 3200, k * 16 - 3200))).find(|&(x, z)| (-24..=24).step_by(8).all(|a| (-24..=24).step_by(8).all(|b| biome(SEED, x + a, z + b) == want))).unwrap()
        };
        let count = |want: Yomi, what: &dyn Fn(B) -> bool| {
            let (x, z) = find(want);
            let (cx, cz) = (x.div_euclid(16), z.div_euclid(16));
            let mut n = 0;
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let c = generate(SEED, cx + dx, cz + dz);
                    n += c.b.iter().filter(|b| what(**b)).count();
                }
            }
            n
        };
        let t = std::time::Instant::now();
        assert!(count(Yomi::Crimson, &|b| b == woods::log(woods::KURENAI)) > 20, "tiges kurenai");
        assert!(count(Yomi::Crimson, &|b| b == y::SHIDARE || b == y::SHIDARE_PLANT) > 0, "shidare");
        assert!(count(Yomi::Crimson, &|b| b == y::KURENAI_NE) > 10, "racines");
        assert!(count(Yomi::Warped, &|b| b == woods::log(woods::ASAGI)) > 20, "tiges asagi");
        assert!(count(Yomi::Warped, &|b| b == y::ME) > 10, "pousses");
        assert!(count(Yomi::Basalt, &|b| b == BASALT) > 2000, "basalte");
        assert!(count(Yomi::Basalt, &|b| b == crate::awa::ARDENT) > 20, "deltas");
        assert!(count(Yomi::Souls, &|b| b == ONIBI) > 0, "feu des ames");
        assert!(count(Yomi::Wastes, &|b| b == y::SEKIEI_ORE) > 100, "sekiei");
        assert!(count(Yomi::Wastes, &|b| b == EMBER) > 0, "braise");
        println!("{:?} pour 54 chunks", t.elapsed());
        // Des fossiles dans la vallee des ames : bien des places restent vides (pas de sol entre 32 et la hauteur
        // tiree), mais pas toutes.
        let bones = (0..400)
            .map(|k| (k % 20 * 2, k / 20 * 2))
            .filter(|&(cx, cz)| biome(SEED, cx * 16 + 8, cz * 16 + 8) == Yomi::Souls)
            .take(12)
            .map(|(cx, cz)| generate(SEED, cx, cz).b.iter().filter(|b| **b == BONE_BLOCK).count())
            .sum::<usize>();
        assert!(bones > 10, "fossiles {bones}");
        // G78 : quatorze formes en generation 4 (les quatorze gabarits de Minecraft), toutes differentes ; les six
        // premieres sont celles de la generation 2 (echine de 3, 5 ou 7, cotes tous les deux pas, crane une fois sur deux).
        let forms: std::collections::HashSet<Vec<[i32; 3]>> = (0..14)
            .map(|s| {
                let mut v = fossil_bones(s, 1, 0);
                v.sort();
                v.dedup();
                v
            })
            .collect();
        assert_eq!(forms.len(), 14);
        for s in 0..6 {
            let (len, step, h, skull, flank, arch) = FOSSILS[s];
            let k = s as i32;
            assert_eq!((len, step, skull, flank, arch), (3 + k % 3 * 2, if s == 5 { 0 } else { 2 }, (s % 2 == 0) as u8, false, false));
            assert!(s == 5 || h == 2 + k % 2);
        }
        assert_eq!(fossil_bones(11, 0, 1).len(), fossil_bones(11, 1, 0).len());
        // Le meme chunk se refait a l'identique.
        let (x, z) = find(Yomi::Crimson);
        let (cx, cz) = (x.div_euclid(16), z.div_euclid(16));
        let a = generate(SEED, cx, cz);
        let b = generate(SEED, cx, cz);
        assert!(a.b == b.b && a.m == b.m);
    }

    /// E8d : un torii en ruine par region de 40 chunks, son cadre incomplet, son coffre, sa lave.
    #[test]
    fn yomi_has_ruined_torii() {
        let mut found = 0;
        for rx in -2..2 {
            for rz in -2..2 {
                let hits: Vec<Ruin> = (0..40).flat_map(|i| (0..40).map(move |k| (rx * 40 + i, rz * 40 + k))).filter_map(|(cx, cz)| ruin_at(SEED, cx, cz)).collect();
                assert_eq!(hits.len(), 1);
                let ruin = hits[0];
                assert!((27..=100).contains(&ruin.origin[1]));
                if found < 3 {
                    let c = generate(SEED, ruin.origin[0].div_euclid(16), ruin.origin[2].div_euclid(16));
                    let n = |b: B| c.b.iter().filter(|x| **x == b).count();
                    assert!(n(OBSIDIAN) >= 4, "obsidienne {}", n(OBSIDIAN));
                    found += 1;
                }
            }
        }
    }

    /// Une coupe de Yomi et la carte de ses contrees, pour les regarder : SORTIE=dossier
    /// cargo test -p shared --lib coupe_de_yomi -- --ignored
    #[test]
    #[ignore]
    fn coupe_de_yomi() {
        let dir = std::env::var("SORTIE").unwrap();
        let color = |b: B| -> [u8; 3] {
            match b {
                AIR => [20, 12, 14],
                LAVA => [240, 110, 20],
                BEDROCK => [60, 60, 60],
                ABYSS_ROCK => [110, 40, 40],
                CRIMSON_MOSS => [180, 30, 40],
                SOUL_SAND => [90, 70, 55],
                BASALT => [80, 80, 90],
                GRAVEL => [140, 130, 125],
                _ if b == crate::yomi::ASAGI_KOKE => [30, 150, 140],
                _ if b == crate::yomi::TAMA_TSUCHI => [70, 55, 45],
                _ if b == crate::yomi::KOBU => [130, 10, 20],
                _ if b == crate::yomi::KOBU_ASAGI => [20, 110, 100],
                _ if b == crate::woods::log(crate::woods::KURENAI) => [230, 120, 140],
                _ if b == crate::woods::log(crate::woods::ASAGI) => [120, 230, 220],
                _ if crate::yomi::is_vine(b) => [255, 255, 0],
                _ if crate::yomi::is_floor_plant(b) => [255, 255, 255],
                _ if b == crate::yomi::CHOCHIN => [255, 200, 100],
                _ if b == crate::yomi::SEKIEI_ORE => [240, 240, 240],
                EMBER => [255, 230, 120],
                FIRE | ONIBI => [255, 0, 255],
                _ if b == crate::awa::ARDENT => [200, 60, 0],
                _ => [40, 40, 45],
            }
        };
        let (w, h) = (768usize, 128usize);
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        let mut z0: i32 = std::env::var("Z").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let mut x0: i32 = std::env::var("X").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        // RUINE : la coupe passe par le torii en ruine de la premiere region.
        if std::env::var("RUINE").is_ok() {
            let ruin = (0..40).flat_map(|i| (0..40).map(move |k| (i, k))).find_map(|(cx, cz)| ruin_at(SEED, cx, cz)).unwrap();
            println!("{ruin:?}");
            (x0, z0) = (ruin.origin[0] - 384, ruin.origin[2]);
        }
        let chunks: Vec<Chunk> = (0..w as i32 / 16).map(|cx| generate(SEED, x0.div_euclid(16) + cx, z0.div_euclid(16))).collect();
        for y in (0..h).rev() {
            for x in 0..w {
                out.extend(color(chunks[x / 16].get(x % 16, y, z0.rem_euclid(16) as usize)));
            }
        }
        std::fs::write(format!("{dir}/coupe.ppm"), out).unwrap();
        let n = 512usize;
        let mut out = format!("P6 {n} {n} 255\n").into_bytes();
        for z in 0..n {
            for x in 0..n {
                out.extend(match biome(SEED, x as i32 * 4, z as i32 * 4) {
                    Yomi::Wastes => [150, 50, 40],
                    Yomi::Souls => [100, 80, 60],
                    Yomi::Crimson => [200, 20, 40],
                    Yomi::Warped => [30, 160, 150],
                    Yomi::Basalt => [90, 90, 100],
                });
            }
        }
        std::fs::write(format!("{dir}/contrees.ppm"), out).unwrap();
    }
}
