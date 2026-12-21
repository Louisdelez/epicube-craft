//! Le sous-sol de la Suisse (lot A5) : la pierre a batir de chaque region, le sel du pied des Alpes, l'asphalte du
//! Jura, l'or de filon du sud, et les fours a cristaux, ces poches creuses dans la roche dure dont les parois portent
//! le cristal de roche, et plus haut le quartz fume et la fluorite rose. Les minerais communs du jeu restent, aussi
//! frequents qu'ailleurs (`gen::ores_deep`).
use super::regions::Region;
use crate::apport::*;
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::Seed;
use crate::ishi;
use crate::util::{hash, Rng};

/// Un gisement : le bloc, les regions ou il se trouve, combien d'essais par chunk (pour cent), sa taille, et a quelle
/// profondeur sous le sol.
pub(crate) struct Gisement {
    pub bloc: B,
    pub ou_: &'static [Region],
    pub pour_cent: i32,
    pub taille: i32,
    pub fond: (i32, i32),
}

const R: Region = Region::Jura;
const fn p(fam: usize) -> B {
    ishi::NEUVES + (fam - ishi::SEVENTH) as B * 4
}

pub(crate) const GISEMENTS: &[Gisement] = &[
    Gisement { bloc: SEL_GEMME, ou_: &[Region::Prealpes, Region::GrandesVallees], pour_cent: 90, taille: 20, fond: (12, 60) },
    Gisement { bloc: ROCHE_ASPHALTE, ou_: &[R], pour_cent: 140, taille: 16, fond: (3, 30) },
    Gisement { bloc: OR_FILON, ou_: &[Region::AlpesDuSud, Region::GrandesVallees], pour_cent: 120, taille: 7, fond: (6, 50) },
    // Les pierres a batir en grandes poches : le marbre du sud, la serpentine des hautes vallees, l'ardoise noire des
    // Prealpes.
    Gisement { bloc: p(ishi::MARBRE_BLANC), ou_: &[Region::Tessin, Region::GrandesVallees], pour_cent: 40, taille: 28, fond: (4, 40) },
    Gisement { bloc: p(ishi::SERPENTINE), ou_: &[Region::AlpesDuSud, Region::HautesAlpes], pour_cent: 35, taille: 28, fond: (3, 40) },
    Gisement { bloc: p(ishi::ARDOISE_NOIRE), ou_: &[Region::Prealpes], pour_cent: 35, taille: 28, fond: (3, 40) },
];

/// Les fours a cristaux : les regions de roche dure, et la part des chunks qui en ont un (pour cent).
pub(crate) const FOURS: (&[Region], i32) = (&[Region::HautesAlpes, Region::AlpesDuSud, Region::GrandesVallees], 45);

/// Pose les gisements et les fours d'un chunk. Chacun tient dans son chunk.
pub fn poser(ch: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], regions: &[[Region; 16]; 16]) {
    let mer = seed.sea();
    for (k, g) in GISEMENTS.iter().enumerate() {
        let mut rng = Rng::new((hash(cx, 0x5D00 + k as i32, cz, seed.n) as u64) << 32 | hash(cz, 0x5D20 + k as i32, cx, seed.n) as u64);
        let n = g.pour_cent / 100 + (rng.range(0, 100) < g.pour_cent % 100) as i32;
        for _ in 0..n {
            let (x, z) = (rng.range(0, 16), rng.range(0, 16));
            let y = hs[z as usize][x as usize] - rng.range(g.fond.0, g.fond.1 + 1);
            let sub = rng.next() as u64;
            if !g.ou_.contains(&regions[z as usize][x as usize]) || y < 8 {
                continue;
            }
            let clip = ([-x, 1 - y, -z], [15 - x, 300 - y, 15 - z]);
            for d in crate::gen::rock_blob_dans(&mut Rng::new(sub), g.taille, Some(clip)) {
                let (lx, ly, lz) = ((x + d[0]) as usize, (y + d[1]) as usize, (z + d[2]) as usize);
                if matches!(ch.get(lx, ly, lz), AIR | WATER | LAVA | BEDROCK) || !opaque(ch.get(lx, ly, lz)) || ly as i32 >= hs[lz][lx] - 1 {
                    continue;
                }
                ch.set(lx, ly, lz, g.bloc);
            }
        }
    }
    // Un four a cristaux : une poche ronde, a quelques blocs du jour, ses parois tapissees de fentes.
    let r = hash(cx, 0x5D40, cz, seed.n);
    let (x, z) = (3 + (r >> 8) as i32 % 10, 3 + (r >> 12) as i32 % 10);
    let reg = regions[z as usize][x as usize];
    if (r % 100) as i32 >= FOURS.1 || !FOURS.0.contains(&reg) {
        return;
    }
    let h = hs[z as usize][x as usize];
    let y = h - 6 - (r >> 16) as i32 % 18;
    if y < mer - 40 || y < 12 {
        return;
    }
    // Plus haut, plus rare : le quartz fume, puis la fluorite rose.
    let haut = h - mer;
    let fente = |k: u32| match k % 10 {
        0 if haut > 120 => FENTE_FLUORITE,
        1 | 2 if haut > 80 => FENTE_FUME,
        _ => FENTE_CRISTAL,
    };
    let (rx, ry, rz) = (2 + (r >> 20) as i32 % 2, 1 + (r >> 22) as i32 % 2, 2 + (r >> 24) as i32 % 2);
    for dy in -ry - 1..=ry + 1 {
        for dz in -rz - 1..=rz + 1 {
            for dx in -rx - 1..=rx + 1 {
                let (lx, ly, lz) = (x + dx, y + dy, z + dz);
                if !(0..16).contains(&lx) || !(0..16).contains(&lz) || ly >= hs[lz as usize][lx as usize] - 2 {
                    continue;
                }
                let d = (dx * dx) as f32 / (rx * rx) as f32 + (dy * dy) as f32 / (ry * ry) as f32 + (dz * dz) as f32 / (rz * rz) as f32;
                let (ux, uy, uz) = (lx as usize, ly as usize, lz as usize);
                let cur = ch.get(ux, uy, uz);
                if d < 1.0 {
                    if !matches!(cur, WATER | LAVA | BEDROCK) {
                        ch.set(ux, uy, uz, AIR);
                    }
                } else if d < 2.1 && opaque(cur) && cur != BEDROCK && hash(lx, ly, lz, r) % 3 != 0 {
                    ch.set(ux, uy, uz, fente(hash(lz, ly, lx, r)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};

    /// A5 : la frequence de chaque matiere, mesuree sur mille chunks de ses regions.
    #[test]
    fn la_frequence_des_matieres() {
        let seed = graine(Seed::current(2026), SUISSE);
        // Mille chunks le long d'une traversee, d'ouest en est en zigzag.
        let places: Vec<(i32, i32)> = (0..1000).map(|k| ((k % 25) * 5 - 60, (k / 25) * 11 - 80)).collect();
        let comptes = crate::util::en_parallele(&places, |&(cx, cz)| {
            let c = super::super::chunk(seed, cx, cz);
            let region = super::super::regions::lieu(seed, cx * 16 + 8, cz * 16 + 8).region;
            let mut n = std::collections::HashMap::<B, u32>::new();
            for b in c.b.iter() {
                if [SEL_GEMME, ROCHE_ASPHALTE, OR_FILON, FENTE_CRISTAL, FENTE_FUME, FENTE_FLUORITE, p(ishi::MARBRE_BLANC), p(ishi::SERPENTINE), p(ishi::ARDOISE_NOIRE)].contains(b) {
                    *n.entry(*b).or_default() += 1;
                }
            }
            (region, n)
        });
        let mut par: std::collections::HashMap<B, (u32, u32)> = Default::default();
        for (region, n) in &comptes {
            for g in GISEMENTS {
                let e = par.entry(g.bloc).or_default();
                if g.ou_.contains(region) {
                    e.0 += 1;
                    e.1 += n.get(&g.bloc).copied().unwrap_or(0);
                }
            }
            if FOURS.0.contains(region) {
                let e = par.entry(FENTE_CRISTAL).or_default();
                e.0 += 1;
                e.1 += n.get(&FENTE_CRISTAL).copied().unwrap_or(0);
            }
        }
        let mut lignes = Vec::new();
        for (b, (chunks, blocs)) in &par {
            let moyenne = *blocs as f64 / (*chunks).max(1) as f64;
            lignes.push(format!("{} : {moyenne:.1} par chunk sur {chunks}", crate::props::props(*b).map_or("?", |p| p.key)));
            assert!(*chunks >= 40, "trop peu de chunks pour {b}");
            // Une pierre a batir est aussi la roche de quelques contrees : seul son minimum compte.
            let pierre = crate::ishi::of(*b).is_some();
            assert!(moyenne > 0.5 && (pierre || moyenne < 400.0), "{}", lignes.last().unwrap());
        }
        // Les fentes rares viennent aussi, haut dans les Alpes.
        let rares: u32 = comptes.iter().map(|(_, n)| n.get(&FENTE_FUME).copied().unwrap_or(0) + n.get(&FENTE_FLUORITE).copied().unwrap_or(0)).sum();
        assert!(rares > 0, "ni quartz fume ni fluorite");
        println!("{}", lignes.join("\n"));
    }
}
