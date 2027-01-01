//! La lumiere gardee, mise a jour bloc par bloc (n° 85 et 86).
//!
//! Chaque chunk garde sa lumiere (ciel dans les 4 bits hauts, blocs dans les 4 bas), calculee une fois par le fil
//! de maillage. Quand un bloc change, on ne la recalcule plus sur 48 x 384 x 48 cases : on eteint ce que le bloc
//! eclairait ou laissait passer, puis on rallume depuis les bords de la zone eteinte et les sources (l'algorithme de
//! Minecraft). Le resultat est le meme que le calcul de zero de `mesh` : chaque case a la plus forte des lumieres
//! qui lui arrivent, moins un par pas et moins l'opacite de la case ou elle entre.
use crate::mesh::opacite;
use shared::blocks::{emit, AIR, B};
use shared::chunk::{idx, Chunk, H};
use std::collections::{HashMap, VecDeque};

/// Les neuf chunks autour du bloc change, dans l'ordre (dz + 1) * 3 + dx + 1 ; les cases se comptent depuis le
/// coin du chunk du milieu, de -16 a 31 en x et z.
pub struct Area<'a> {
    pub chunks: [&'a Chunk; 9],
    pub light: [&'a mut crate::lumiere::Light; 9],
}

const SKY: usize = 0;
const BLK: usize = 1;

impl Area<'_> {
    fn at(x: i32, y: i32, z: i32) -> Option<(usize, usize)> {
        if !(-16..32).contains(&x) || !(-16..32).contains(&z) || !(0..H as i32).contains(&y) {
            return None;
        }
        let (kx, kz) = ((x + 16) as usize / 16, (z + 16) as usize / 16);
        Some((kz * 3 + kx, idx((x + 16) as usize % 16, y as usize, (z + 16) as usize % 16)))
    }

    fn get(&self, ch: usize, (k, i): (usize, usize)) -> u8 {
        let v = self.light[k].get(i);
        if ch == SKY {
            v >> 4
        } else {
            v & 15
        }
    }

    fn set(&mut self, ch: usize, (k, i): (usize, usize), l: u8) {
        let v = self.light[k].get(i);
        self.light[k].set(i, if ch == SKY { (v & 15) | l << 4 } else { (v & 0xF0) | l });
    }

    fn block(&self, (k, i): (usize, usize)) -> (B, u8) {
        let c = self.chunks[k];
        (c.b[i], c.m[i])
    }

    /// La premiere case au-dessus du dernier obstacle de la colonne : le ciel en plein, de la jusqu'en haut.
    /// `swap` : la case (y, bloc) a lire autrement (le bloc d'avant).
    fn top(&self, x: i32, z: i32, swap: Option<(i32, B)>) -> i32 {
        // Lot C5 : une colonne de monde cubique sait son toit, qui peut etre au-dessus de ce que le joueur a (ou dans un
        // cube qu'il n'a pas) : le ciel ne commence pas plus bas.
        let toit = Area::at(x, 0, z).and_then(|(k, _)| {
            let t = self.chunks[k].toit.as_ref()?;
            Some((t[(z.rem_euclid(16) * 16 + x.rem_euclid(16)) as usize].saturating_add(1)).clamp(0, H as i32))
        });
        for y in (0..H as i32).rev() {
            let b = match swap {
                Some((sy, b)) if sy == y => b,
                _ => Area::at(x, y, z).map_or(AIR, |c| self.block(c).0),
            };
            // (Sous son toit, elle ne s'eclaire qu'a travers l'eau claire qui le fait.)
            if opacite(b) != 0 || b == AIR && toit.is_some_and(|t| y < t) {
                return y + 1;
            }
        }
        0
    }

    /// La lumiere que la case donne d'elle-meme (les blocs sont deja ceux d'apres) ; `tops` garde la hauteur du
    /// ciel des colonnes deja lues.
    fn source(&self, ch: usize, c: (usize, usize), (x, y, z): (i32, i32, i32), tops: &mut HashMap<(i32, i32), i32>) -> u8 {
        if ch == SKY {
            let t = *tops.entry((x, z)).or_insert_with(|| self.top(x, z, None));
            return if y >= t { 15 } else { 0 };
        }
        let (b, m) = self.block(c);
        if b == AIR {
            0
        } else {
            emit(b, m)
        }
    }
}

const DIRS: [(i32, i32, i32); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];

/// Le bloc (`x`, `y`, `z`) (depuis le coin du chunk du milieu) vient de passer de `old` a ce que disent les chunks :
/// la lumiere des neuf chunks est remise a jour. Rend les cases dont la lumiere a change.
pub fn relight(a: &mut Area, (x, y, z): (i32, i32, i32), old: (B, u8)) -> Vec<(i32, i32, i32)> {
    let Some(here) = Area::at(x, y, z) else { return Vec::new() };
    let (b, m) = a.block(here);
    let (op_old, op_new) = (opacite(old.0), opacite(b));
    let emit_old = if old.0 == AIR { 0 } else { emit(old.0, old.1) };
    let emit_new = if b == AIR { 0 } else { emit(b, m) };
    if op_old == op_new && emit_old == emit_new {
        return Vec::new();
    }
    // La hauteur du ciel de la colonne, avant et apres : les cases entre les deux changent de source.
    let (t_old, t_new) = (a.top(x, z, Some((y, old.0))), a.top(x, z, None));
    let mut tops: HashMap<(i32, i32), i32> = HashMap::from([((x, z), t_new)]);
    let mut first: HashMap<(usize, usize), (u8, (i32, i32, i32))> = HashMap::new();
    fn touch(a: &Area, c: (usize, usize), p: (i32, i32, i32), first: &mut HashMap<(usize, usize), (u8, (i32, i32, i32))>) {
        first.entry(c).or_insert((a.light[c.0].get(c.1), p));
    }
    for ch in [SKY, BLK] {
        // Le ciel ne change que si l'opacite change.
        if ch == SKY && op_old == op_new {
            continue;
        }
        let mut seeds = vec![(x, y, z)];
        if ch == SKY {
            for sy in t_old.min(t_new)..t_old.max(t_new) {
                if sy != y {
                    seeds.push((x, sy, z));
                }
            }
        }
        let mut rem: VecDeque<((i32, i32, i32), u8)> = VecDeque::new();
        let mut add: VecDeque<(i32, i32, i32)> = VecDeque::new();
        let mut dark: Vec<(i32, i32, i32)> = Vec::new();
        for &s in &seeds {
            let Some(c) = Area::at(s.0, s.1, s.2) else { continue };
            let l = a.get(ch, c);
            touch(a, c, s, &mut first);
            a.set(ch, c, 0);
            rem.push_back((s, l));
            dark.push(s);
        }
        // Eteindre : tout ce qui a pu recevoir sa lumiere d'une case eteinte ; ce qui en a autant ou plus, eclaire
        // autrement, rallumera la zone.
        while let Some((p, l)) = rem.pop_front() {
            for d in DIRS {
                let n = (p.0 + d.0, p.1 + d.1, p.2 + d.2);
                let Some(c) = Area::at(n.0, n.1, n.2) else { continue };
                let ln = a.get(ch, c);
                if ln == 0 {
                    continue;
                }
                if ln < l {
                    touch(a, c, n, &mut first);
                    a.set(ch, c, 0);
                    rem.push_back((n, ln));
                    dark.push(n);
                } else {
                    add.push_back(n);
                }
            }
        }
        // Les sources de la zone eteinte se rallument.
        for &p in &dark {
            let Some(c) = Area::at(p.0, p.1, p.2) else { continue };
            let s = a.source(ch, c, p, &mut tops);
            if s > a.get(ch, c) {
                a.set(ch, c, s);
                add.push_back(p);
            }
        }
        // Rallumer, comme `mesh::flood`.
        while let Some(p) = add.pop_front() {
            let Some(c) = Area::at(p.0, p.1, p.2) else { continue };
            let l = a.get(ch, c);
            if l <= 1 {
                continue;
            }
            for d in DIRS {
                let n = (p.0 + d.0, p.1 + d.1, p.2 + d.2);
                let Some(cn) = Area::at(n.0, n.1, n.2) else { continue };
                let op = opacite(a.block(cn).0);
                if op >= 15 {
                    continue;
                }
                let nl = l.saturating_sub(1 + op);
                if nl > a.get(ch, cn) {
                    touch(a, cn, n, &mut first);
                    a.set(ch, cn, nl);
                    add.push_back(n);
                }
            }
        }
    }
    first.into_iter().filter(|(c, (was, _))| a.light[c.0].get(c.1) != *was).map(|(_, (_, p))| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;

    /// Le jour traverse la mer jusqu'au fond, toit ou non ; il n'entre pas sous un toit que l'on n'a pas encore recu.
    #[test]
    fn le_jour_traverse_l_eau() {
        let mut chunks: HashMap<(i32, i32), Chunk> = HashMap::new();
        for k in 0..9 {
            let mut c = Chunk::new();
            for i in 0..256 {
                for y in 0..60 {
                    c.set(i % 16, y, i / 16, if y < 40 { STONE } else { WATER });
                }
            }
            c.toit = Some(std::sync::Arc::new([59; 256]));
            chunks.insert((k % 3 - 1, k / 3 - 1), c);
        }
        let la = |chunks: &HashMap<(i32, i32), Chunk>, y: usize| crate::mesh::mesh_chunk(chunks, 0, 0, None).unwrap().light.get(idx(8, y, 8)) >> 4;
        assert_eq!((la(&chunks, 40), la(&chunks, 59), la(&chunks, 39)), (15, 15, 0));
        for c in chunks.values_mut() {
            c.toit = Some(std::sync::Arc::new([150; 256]));
            for i in 0..256 {
                c.set(i % 16, 59, i / 16, STONE);
                c.set(i % 16, 62, i / 16, WATER);
            }
        }
        assert_eq!((la(&chunks, 40), la(&chunks, 70)), (0, 0));
    }

    /// La lumiere gardee puis mise a jour bloc par bloc est la meme que celle calculee de zero.
    #[test]
    fn la_lumiere_mise_a_jour_est_celle_calculee_de_zero() {
        // Sept chunks sur sept : les vingt-cinq du milieu ont tous leurs voisins.
        let mut chunks: HashMap<(i32, i32), Chunk> = HashMap::new();
        for cz in -3..4 {
            for cx in -3..4 {
                let mut c = Chunk::new();
                for z in 0..16 {
                    for x in 0..16 {
                        for y in 0..60 {
                            c.set(x, y, z, STONE);
                        }
                    }
                }
                chunks.insert((cx, cz), c);
            }
        }
        let lights = |chunks: &HashMap<(i32, i32), Chunk>| -> HashMap<(i32, i32), crate::lumiere::Light> {
            let mut out = HashMap::new();
            for cz in -2..3 {
                for cx in -2..3 {
                    out.insert((cx, cz), crate::mesh::mesh_chunk(chunks, cx, cz, None).map(|m| m.light).unwrap_or_default());
                }
            }
            out
        };
        let mut kept = lights(&chunks);
        // Des changements : un toit, une grotte, une torche, un trou, de l'eau, des feuilles, puis le toit retire.
        let changes: Vec<((i32, i32, i32), B)> = vec![
            ((4, 70, 4), STONE),
            ((5, 70, 4), STONE),
            ((4, 59, 4), AIR),
            ((4, 58, 4), AIR),
            ((5, 58, 4), AIR),
            ((5, 58, 5), TORCH),
            ((6, 58, 4), LANTERN),
            ((4, 58, 4), STONE),
            ((-3, 59, 15), AIR),
            ((15, 64, 15), WATER),
            ((16, 61, 0), shared::woods::leaves(shared::woods::HINOKI)),
            ((4, 70, 4), AIR),
            ((5, 58, 5), AIR),
            ((0, 59, 0), AIR),
            ((0, 59, 1), AIR),
            ((0, 59, 0), LANTERN),
            ((6, 58, 4), AIR),
        ];
        for ((x, y, z), nb) in changes {
            let key = (x.div_euclid(16), z.div_euclid(16));
            let (lx, lz) = (x.rem_euclid(16) as usize, z.rem_euclid(16) as usize);
            let c = chunks.get_mut(&key).unwrap();
            let i = idx(lx, y as usize, lz);
            let old = (c.b[i], c.m[i]);
            c.set(lx, y as usize, lz, nb);
            // La zone : le chunk du changement au milieu (ici toujours dans les neuf du milieu, ou a cote).
            let around: Vec<(i32, i32)> = (-1..2).flat_map(|dz| (-1..2).map(move |dx| (key.0 + dx, key.1 + dz))).collect();
            if around.iter().any(|k| !kept.contains_key(k)) {
                continue;
            }
            let mut taken: Vec<crate::lumiere::Light> = around.iter().map(|k| kept.remove(k).unwrap()).collect();
            {
                let mut it = taken.iter_mut();
                let light: [&mut crate::lumiere::Light; 9] = std::array::from_fn(|_| it.next().unwrap());
                let refs: [&Chunk; 9] = std::array::from_fn(|k| &chunks[&around[k]]);
                let mut a = Area { chunks: refs, light };
                relight(&mut a, (lx as i32, y, lz as i32), old);
            }
            for (k, l) in around.iter().zip(taken) {
                kept.insert(*k, l);
            }
            let fresh = lights(&chunks);
            for (k, l) in &fresh {
                if let Some(had) = kept.get(k) {
                    let diff = (0..16 * 16 * H).position(|i| had.get(i) != l.get(i));
                    if let Some(i) = diff {
                        let (x, y, z) = (i % 16, i / 256, (i / 16) % 16);
                        panic!("apres {nb} en ({x}, {y}, {z}) : chunk {k:?}, case ({x}, {y}, {z}) : {} au lieu de {}", had.get(i), l.get(i));
                    }
                }
            }
        }
        // Le maillage fait avec la lumiere gardee est celui fait en la recalculant.
        for key in [(0, 0), (1, 0), (-1, -1)] {
            let around: Vec<(i32, i32)> = (-1..2).flat_map(|dz| (-1..2).map(move |dx| (key.0 + dx, key.1 + dz))).collect();
            let lights: [&crate::lumiere::Light; 9] = std::array::from_fn(|k| &kept[&around[k]]);
            let with = crate::mesh::mesh_sections(&chunks, key.0, key.1, None, Some(lights), crate::mesh::ALL_SECTIONS).unwrap();
            let whole = crate::mesh::mesh_chunk(&chunks, key.0, key.1, None).unwrap();
            let (a, b) = (crate::gfx::pack(&with, 0.0, 0.0), crate::gfx::pack(&whole, 0.0, 0.0));
            assert!(a.ov == b.ov && a.tv == b.tv && a.marks == b.marks, "chunk {key:?}");
            assert!(with.light.is_empty());
        }
    }
}
