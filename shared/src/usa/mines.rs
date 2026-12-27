//! Les pierres et les minerais propres aux USA (lot T8) : ou ils sont, ce qu'ils rendent, et la batee.
use super::contrees as c;
use crate::apport::*;
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::{Pays, Seed};
use crate::items::{self, Stack};
use crate::util::{hash, Rng};

/// Un gisement : le bloc, les contrees ou il se trouve, combien d'essais par chunk (pour cent), sa taille, et a quelle
/// profondeur sous le sol.
struct Gisement {
    bloc: B,
    ou_: &'static [Pays],
    pour_cent: i32,
    taille: i32,
    fond: (i32, i32),
}

const GISEMENTS: &[Gisement] = &[
    Gisement { bloc: MINERAI_TURQUOISE, ou_: &[c::PLATEAU_ROUGE, c::SONORA, c::MESA, c::GRAND_BASSIN, c::GRAND_CANYON], pour_cent: 420, taille: 7, fond: (4, 46) },
    Gisement { bloc: MINERAI_BORAX, ou_: &[c::DESERT_DE_SEL, c::VALLEE_BRULANTE], pour_cent: 500, taille: 12, fond: (1, 12) },
    Gisement { bloc: GYPSE, ou_: &[c::DESERT_DE_SEL, c::GYPSE_BLANC, c::VALLEE_BRULANTE, c::GEYSERS], pour_cent: 300, taille: 24, fond: (4, 30) },
    Gisement { bloc: CUIVRE_NATIF, ou_: &[c::GRAND_LAC, c::BOIS_DU_NORD, c::MANOOMIN], pour_cent: 300, taille: 8, fond: (1, 18) },
    Gisement { bloc: SUINTEMENT, ou_: &[c::HERBES_COURTES, c::TEXAS, c::COTE_DU_GOLFE, c::VALLEE_CENTRALE, c::CHAPARRAL], pour_cent: 130, taille: 20, fond: (12, 60) },
    // O15 : l'argile des briques, de l'adobe et du beton, sous les bas pays et les vallees.
    Gisement { bloc: NENDO, ou_: &[c::PINEDE, c::MARAIS_SALES, c::CORNOUILLERS, c::MANOOMIN, c::CHENES, c::SAVANE, c::BAYOU, c::EVERGLADES, c::MANGROVE, c::COTE_DU_GOLFE, c::HERBES_HAUTES, c::BADLANDS, c::TEXAS, c::SONORA, c::MESA, c::VALLEE_CENTRALE, c::COLLINES_DOREES], pour_cent: 160, taille: 26, fond: (3, 14) },
];

/// Pose les gisements d'un chunk. Chacun tient dans son chunk : deux voisins n'ont rien a se dire.
pub fn poser(ch: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], ville: &dyn Fn(i32, i32) -> bool) {
    for (k, g) in GISEMENTS.iter().enumerate() {
        let mut rng = Rng::new((hash(cx, 0x2D00 + k as i32, cz, seed.n) as u64) << 32 | hash(cz, 0x2D20 + k as i32, cx, seed.n) as u64);
        let n = g.pour_cent / 100 + (rng.range(0, 100) < g.pour_cent % 100) as i32;
        for _ in 0..n {
            let (x, z) = (rng.range(0, 16), rng.range(0, 16));
            let y = hs[z as usize][x as usize] - rng.range(g.fond.0, g.fond.1 + 1);
            let sub = rng.next() as u64;
            if !g.ou_.contains(&pays[z as usize][x as usize]) {
                continue;
            }
            let clip = ([-x, 1 - y, -z], [15 - x, 300 - y, 15 - z]);
            for d in crate::gen::rock_blob_dans(&mut Rng::new(sub), g.taille, Some(clip)) {
                let (lx, ly, lz) = ((x + d[0]) as usize, (y + d[1]) as usize, (z + d[2]) as usize);
                if matches!(ch.get(lx, ly, lz), AIR | WATER | LAVA | BEDROCK) || !opaque(ch.get(lx, ly, lz)) || ly as i32 > hs[lz][lx] {
                    continue;
                }
                ch.set(lx, ly, lz, g.bloc);
            }
        }
    }
    // Le petrole qui affleure : une flaque noire de loin en loin.
    let r = hash(cx, 0x2D40, cz, seed.n);
    if r % 60 == 0 && GISEMENTS[4].ou_.contains(&pays[8][8]) {
        for (x, z) in (4..13usize).flat_map(|x| (4..13usize).map(move |z| (x, z))) {
            let d = (x as i32 - 8).pow(2) + (z as i32 - 8).pow(2);
            let h = hs[z][x];
            if d <= 4 + (hash(x as i32, 1, z as i32, r) % 9) as i32 && h > seed.sea() && ch.get(x, h as usize, z) != AIR && !ville(cx * 16 + x as i32, cz * 16 + z as i32) {
                ch.set(x, h as usize, z, SUINTEMENT);
            }
        }
    }
}

/// Une roche que le sol des USA porte telle quelle (hors la pierre et l'ardoise).
pub fn roche_mere(b: B) -> bool {
    (0..23).any(|y| c::strate(y) == b) || (0..c::CONTREES.len() as u32).any(|k| c::terrain(Pays::Autre(crate::registre::PAYS + k)).roche == b)
}

/// Ce que rend un bloc seul d'Amerique quand on le casse (sans Toucher de soie).
pub fn rend(b: B, m: u8, rng: &mut Rng, fortune: i32) -> Vec<Stack> {
    if culture_de(b) {
        return super::cultures::recolte(b, m, rng, fortune);
    }
    if let Some(v) = crate::suisse::fromage::rend(b, m) {
        return v;
    }
    if let Some(v) = crate::suisse::foin::rend(b) {
        return v;
    }
    if let Some(v) = crate::planete::richesses::rend(b, rng, fortune) {
        return v;
    }
    if let Some(v) = super::plantes::rend(b, m, rng, fortune) {
        return v;
    }
    let foi = |rng: &mut Rng, a: i32, z: i32| {
        let n = rng.range(a, z + 1);
        (n * ((rng.range(0, fortune.max(0) + 2) - 1).max(0) + 1)).min(64) as u8
    };
    // Le lit se ramasse par son chevet.
    if lit_de(b) && m & (BED_PAIR | BED_HEAD) == BED_PAIR {
        return vec![];
    }
    match b {
        MINERAI_TURQUOISE => vec![Stack::new(TURQUOISE, foi(rng, 1, 2))],
        MINERAI_BORAX => vec![Stack::new(BORAX, foi(rng, 2, 4))],
        // Des pepites a meme la roche : de l'akagane sans four.
        CUIVRE_NATIF => vec![Stack::new(items::COPPER_INGOT, foi(rng, 1, 2))],
        CROUTE_SEL => vec![Stack::new(SEL, foi(rng, 2, 4))],
        // La Suisse (A5).
        FENTE_CRISTAL => vec![Stack::new(CRISTAL_ROCHE, foi(rng, 1, 3))],
        FENTE_FUME => vec![Stack::new(QUARTZ_FUME, foi(rng, 1, 2))],
        FENTE_FLUORITE => vec![Stack::new(FLUORITE, foi(rng, 1, 2))],
        SEL_GEMME => vec![Stack::new(SEL, foi(rng, 2, 4))],
        ROCHE_ASPHALTE => vec![Stack::new(ASPHALTE, foi(rng, 1, 3))],
        OR_FILON => vec![Stack::new(items::RAW_GOLD, foi(rng, 1, 1))],
        SUINTEMENT => vec![Stack::new(PETROLE, foi(rng, 1, 3))],
        // L'or s'eparpille a la pelle : il faut la batee (`laver`).
        GRAVIER_OR => vec![Stack::new(GRAVEL, 1)],
        CANNEBERGE => vec![Stack::new(BAIES_CANNEBERGE, rng.range(1, 4) as u8)],
        QUENOUILLE | RUDBECKIE | ECHINACEE | LUPIN | CASTILLEJA | PAVOT | TRILLE | ANCOLIE | RHODODENDRON | SARRACENIE | YUCCA | MOUSSE_ESPAGNOLE | ARMOISE | FOUGERE_EPEE => {
            if haute(b) && m & DOOR_UPPER != 0 { vec![] } else { vec![Stack::new(b, 1)] }
        }
        // Les herbes rendent parfois les graines des champs d'Amerique, comme les hautes herbes rendent le riz.
        HERBE_BISON | BARBON | SPARTINE => {
            if m & DOOR_UPPER != 0 || !rng.chance(0.125) {
                return vec![];
            }
            let g = [GRAINS_MAIS, HARICOTS, GRAINES_COURGE, GRAINS_BLE, GRAINES_COTON, GRAINES_TOURNESOL, TOPINAMBOUR_TUBERCULE];
            vec![Stack::new(g[rng.range(0, g.len() as i32) as usize], 1 + (rng.range(0, fortune.max(0) * 2 + 1)) as u8)]
        }
        _ => vec![Stack::new(b, 1)],
    }
}

/// Un tour de batee dans un gravier ou un sable au bord de l'eau : ce qui reste au fond.
pub fn laver(b: B, rng: &mut Rng) -> Option<Vec<Stack>> {
    let un = |id, n| Some(vec![Stack::new(id, n)]);
    match b {
        GRAVIER_OR => {
            let mut v = vec![Stack::new(items::GOLD_NUGGET, rng.range(2, 6) as u8)];
            if rng.chance(0.08) {
                v.push(Stack::new(items::RAW_GOLD, 1));
            }
            Some(v)
        }
        GRAVEL => if rng.chance(0.12) { un(items::GOLD_NUGGET, 1) } else if rng.chance(0.12) { un(items::FLINT, 1) } else { Some(vec![]) },
        SAND => if rng.chance(0.04) { un(items::GOLD_NUGGET, 1) } else { Some(vec![]) },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T8 : la frequence de chaque minerai, mesuree sur mille chunks de ses contrees ; et le Japon n'en a pas.
    #[test]
    fn la_frequence_des_minerais() {
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::USA);
        let attendu = |b: B, ou_: &[Pays], bas: f64, haut: f64| {
            let mut places = Vec::new();
            'cherche: for r in 0..4000i32 {
                let (cx, cz) = (-((crate::util::hash(r, 1, 0, 7) % 768) as i32), (crate::util::hash(r, 2, 0, 7) % 256) as i32 - 128);
                if ou_.contains(&super::super::colonne(seed, cx * 16 + 8, cz * 16 + 8).1) {
                    places.push((cx, cz));
                    if places.len() == 170 {
                        break 'cherche;
                    }
                }
            }
            assert!(places.len() >= 40, "{} chunks seulement", places.len());
            let n: usize = crate::util::en_parallele(&places, |(cx, cz)| crate::gen::generate(crate::terre::USA, seed, *cx, *cz).b.iter().filter(|x| **x == b).count()).into_iter().sum();
            let f = n as f64 / places.len() as f64;
            let lits = places.iter().map(|(cx, cz)| (0..256).filter(|k| super::super::relief::colonne(seed, cx * 16 + k % 16, cz * 16 + k / 16).riviere).count()).sum::<usize>();
            eprintln!("{} : {f:.2} par chunk sur {} ({lits} colonnes de lit)", crate::props::props(b).unwrap().key, places.len());
            assert!(f >= bas && f <= haut, "{} : {f:.2} par chunk sur {}", crate::props::props(b).unwrap().key, places.len());
        };
        attendu(MINERAI_TURQUOISE, GISEMENTS[0].ou_, 4.0, 30.0);
        attendu(MINERAI_BORAX, GISEMENTS[1].ou_, 10.0, 90.0);
        attendu(CUIVRE_NATIF, GISEMENTS[3].ou_, 3.0, 30.0);
        attendu(SUINTEMENT, GISEMENTS[4].ou_, 4.0, 40.0);
        attendu(GYPSE, GISEMENTS[2].ou_, 20.0, 4000.0);
        attendu(NENDO, GISEMENTS[5].ou_, 8.0, 200.0);
        attendu(GRAVIER_OR, &[c::SEQUOIAS, c::GRANITE, c::COLLINES_DOREES, c::VALLEE_CENTRALE], 0.2, 40.0);
        // La base est la meme qu'au Japon.
        attendu(IRON_ORE, &[c::HERBES_HAUTES, c::CHENES], 30.0, 400.0);
        attendu(COAL_ORE, &[c::HERBES_HAUTES, c::CHENES], 60.0, 600.0);
        attendu(DIAMOND_ORE, &[c::HERBES_HAUTES, c::CHENES], 1.0, 30.0);
    }
}
