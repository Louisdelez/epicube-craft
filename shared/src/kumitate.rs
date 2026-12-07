//! G94 : l'assemblage par pieces de Minecraft 26.3 (JigsawPlacement), commun aux structures jigsaw de la generation 4
//! (la cite de Kurayami ; les ruines des pistes ont le leur, `shukuba::assemble`) :
//! - la piece de depart est posee, puis les pieces se traitent par ordre de priorite de placement (la priorite du
//!   connecteur qui les a accrochees ; a egalite, dans l'ordre ou elles se posent) ;
//! - les connecteurs d'une piece sont melanges puis ranges par priorite de selection ; chacun tire les gabarits de son
//!   reservoir, chacun autant de fois que son poids, melanges (puis ceux du repli) ; l'element vide arrete la recherche
//!   (le connecteur reste libre) ; passe la profondeur maximale, seul le repli sert ;
//! - chaque gabarit essaie ses quatre quarts de tour melanges et ses connecteurs melanges : il faut des faces opposees,
//!   le meme haut si le joint est aligne, et le nom cherche ;
//! - une piece accrochee a l'interieur de la boite de sa mere doit y tenir sans toucher ses autres filles ; les autres
//!   doivent tenir dans l'espace ou leur mere a ete posee (la portee autour du depart, ou l'interieur de la boite de sa
//!   propre mere) sans toucher ce qui y est deja (G95 : le `free` que garde chaque piece, PieceState).
use crate::util::Rng;

/// Un connecteur (bloc jigsaw) : sa case, sa face et son haut (`FACES`), son nom, le nom qu'il cherche, son reservoir
/// (`NO_POOL` : aucun), ce qu'il devient (propre a chaque structure), s'il est aligne, ses priorites de selection et de
/// placement.
#[derive(Clone, Copy, Debug)]
pub struct Conn {
    pub at: [i32; 3],
    pub front: u8,
    pub top: u8,
    pub name: u16,
    pub target: u16,
    pub pool: u16,
    pub fin: u8,
    pub aligned: bool,
    pub sel: i16,
    pub plc: i16,
}

#[allow(clippy::too_many_arguments)]
pub const fn c(at: [i32; 3], front: u8, top: u8, name: u16, target: u16, pool: u16, fin: u8, aligned: bool) -> Conn {
    Conn { at, front, top, name, target, pool, fin, aligned, sel: 0, plc: 0 }
}

/// G95 : un connecteur avec ses priorites de selection et de placement.
#[allow(clippy::too_many_arguments)]
pub const fn cp(at: [i32; 3], front: u8, top: u8, name: u16, target: u16, pool: u16, fin: u8, aligned: bool, sel: i16, plc: i16) -> Conn {
    Conn { at, front, top, name, target, pool, fin, aligned, sel, plc }
}

/// Un reservoir : ses gabarits et leurs poids (`EMPTY` : l'element vide), et son repli (`NO_POOL` : le vide).
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    pub entries: &'static [(u16, u16)],
    pub fallback: u16,
}

pub const EMPTY: u16 = u16::MAX;
pub const NO_POOL: u16 = u16::MAX;
/// Les faces : nord, sud, ouest, est, haut, bas.
pub const FACES: [[i32; 3]; 6] = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];

/// Ce que l'assemblage sait d'un gabarit : sa taille et ses connecteurs.
pub trait Shape {
    fn size(&self) -> [i32; 3];
    fn conns(&self) -> &'static [Conn];
}

/// Une piece posee : son gabarit, son origine, son quart de tour et sa profondeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub id: u16,
    pub origin: [i32; 3],
    pub rot: u8,
    pub depth: u8,
}

impl Part {
    pub fn world(&self, p: [i32; 3]) -> [i32; 3] {
        let t = crate::hinagata::transform(p, 0, self.rot);
        [self.origin[0] + t[0], self.origin[1] + t[1], self.origin[2] + t[2]]
    }

    /// La boite de la piece dans le monde, bornes comprises.
    pub fn bb(&self, size: [i32; 3]) -> ([i32; 3], [i32; 3]) {
        let (a, b) = (self.world([0, 0, 0]), self.world([size[0] - 1, size[1] - 1, size[2] - 1]));
        (std::array::from_fn(|k| a[k].min(b[k])), std::array::from_fn(|k| a[k].max(b[k])))
    }
}

pub fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
}

pub fn turn(d: u8, rot: u8) -> [i32; 3] {
    crate::hinagata::transform(FACES[d as usize], 0, rot)
}

pub fn inside(p: [i32; 3], lo: [i32; 3], hi: [i32; 3]) -> bool {
    (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k])
}

pub fn overlaps(a: ([i32; 3], [i32; 3]), b: ([i32; 3], [i32; 3])) -> bool {
    (0..3).all(|k| a.0[k] <= b.1[k] && b.0[k] <= a.1[k])
}

/// JigsawBlock.canAttach : les faces opposees, le meme haut si le joint est aligne, le nom cherche.
pub fn attach(c: &Conn, crot: u8, k: &Conn, krot: u8) -> bool {
    let (a, b) = (turn(c.front, crot), turn(k.front, krot));
    a == [-b[0], -b[1], -b[2]] && (!c.aligned || turn(c.top, crot) == turn(k.top, krot)) && c.target == k.name
}

/// Les gabarits d'un reservoir, chacun autant de fois que son poids, melanges.
fn shuffled(pool: &Pool, rng: &mut Rng) -> Vec<u16> {
    let mut v: Vec<u16> = pool.entries.iter().flat_map(|(t, w)| std::iter::repeat_n(*t, *w as usize)).collect();
    shuffle(&mut v, rng);
    v
}

/// Assemble une structure depuis `start` (deja posee), dans la portee `reach` autour de `center` (en x et z ; en y
/// aussi, bornee au monde moins `pad` en haut et en bas, dimension_padding), jusqu'a la profondeur `size`.
#[allow(clippy::too_many_arguments)]
pub fn assemble<T: Shape>(templates: &[T], pools: &[Pool], start: Part, center: [i32; 3], reach: i32, size: u8, pad: i32, rng: &mut Rng) -> Vec<Part> {
    let sz = |p: &Part| templates[p.id as usize].size();
    let pad = pad.max(1);
    let (glo, ghi) = ([center[0] - reach, (center[1] - reach).max(pad), center[2] - reach], [center[0] + reach, (center[1] + reach).min(crate::chunk::H as i32 - 1 - pad), center[2] + reach]);
    let mut parts = vec![start];
    let mut boxes = vec![start.bb(sz(&start))];
    // Les espaces libres : (bornes, boites prises) ; le premier, la portee moins le depart. Chaque piece garde celui ou
    // elle a ete posee, et a l'interieur de sa boite le sien, fait a la demande.
    type Space = ([i32; 3], [i32; 3], Vec<([i32; 3], [i32; 3])>);
    let mut spaces: Vec<Space> = vec![(glo, ghi, vec![boxes[0]])];
    let mut ctx: Vec<usize> = vec![0];
    let mut own: Vec<Option<usize>> = vec![None];
    // La file : (priorite, rang d'arrivee, piece) ; la plus haute priorite d'abord, puis la plus ancienne.
    let mut queue: Vec<(i16, usize, usize)> = vec![(0, 0, 0)];
    let mut seq = 1;
    while !queue.is_empty() {
        let best = (0..queue.len()).max_by(|&a, &b| queue[a].0.cmp(&queue[b].0).then(queue[b].1.cmp(&queue[a].1))).unwrap();
        let (_, _, i) = queue.remove(best);
        let parent = parts[i];
        let (plo, phi) = boxes[i];
        let mut conns: Vec<&Conn> = templates[parent.id as usize].conns().iter().collect();
        shuffle(&mut conns, rng);
        conns.sort_by_key(|c| -c.sel);
        'conn: for c in conns {
            if c.pool == NO_POOL {
                continue;
            }
            let pool = &pools[c.pool as usize];
            let (wc, wd) = (parent.world(c.at), turn(c.front, parent.rot));
            let tc = [wc[0] + wd[0], wc[1] + wd[1], wc[2] + wd[2]];
            let sp = if inside(tc, plo, phi) {
                if own[i].is_none() {
                    spaces.push((plo, phi, Vec::new()));
                    own[i] = Some(spaces.len() - 1);
                }
                own[i].unwrap()
            } else {
                ctx[i]
            };
            let mut list = Vec::new();
            if parent.depth != size {
                list.extend(shuffled(pool, rng));
            }
            if pool.fallback != NO_POOL {
                list.extend(shuffled(&pools[pool.fallback as usize], rng));
            }
            for t in list {
                if t == EMPTY {
                    continue 'conn;
                }
                let mut rots = [0u8, 1, 2, 3];
                shuffle(&mut rots, rng);
                for r in rots {
                    let mut ks: Vec<&Conn> = templates[t as usize].conns().iter().collect();
                    shuffle(&mut ks, rng);
                    // G95 : ceux de l'enfant aussi, ranges par priorite de selection (getShuffledJigsawBlocks).
                    ks.sort_by_key(|k| -k.sel);
                    for k in ks {
                        if !attach(c, parent.rot, k, r) {
                            continue;
                        }
                        let ka = crate::hinagata::transform(k.at, 0, r);
                        let child = Part { id: t, origin: [tc[0] - ka[0], tc[1] - ka[1], tc[2] - ka[2]], rot: r, depth: parent.depth + 1 };
                        let b = child.bb(templates[t as usize].size());
                        let (lo, hi, taken) = &spaces[sp];
                        if !inside(b.0, *lo, *hi) || !inside(b.1, *lo, *hi) || taken.iter().any(|o| overlaps(*o, b)) {
                            continue;
                        }
                        spaces[sp].2.push(b);
                        parts.push(child);
                        boxes.push(b);
                        ctx.push(sp);
                        own.push(None);
                        if child.depth <= size {
                            queue.push((c.plc, seq, parts.len() - 1));
                            seq += 1;
                        }
                        continue 'conn;
                    }
                }
            }
        }
    }
    parts
}
