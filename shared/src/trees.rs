//! Les arbres : la forme de chacun, tiree au hasard comme dans Minecraft Java 26.3 (hauteur, tronc, branches,
//! houppier), pour le monde qui se genere comme pour les pousses qui grandissent.
//!
//! Un arbre se construit autour de son pied, la case de sa pousse, en (0, 0, 0). Il regarde ce qui l'entoure par
//! `at` (voir `Cell`), verifie qu'il a la place de monter, pose son tronc puis son houppier, et rend la liste de
//! ses blocs : a celui qui l'appelle de les ecrire dans le monde.
//!
//! Chaque arbre de Minecraft a le sien ici, sous le nom de son essence (voir `woods`) :
//! le chene, le grand chene et le chene des marais sont trois hinoki ; l'epicea, le pin et leurs deux geants,
//! quatre sugi ; le bouleau et le grand bouleau, deux shirakaba ; l'arbre de la jungle, son geant et son buisson,
//! trois kusu ; l'acacia, le matsu ; le chene noir, le keyaki ; le paletuvier et le grand paletuvier, deux hirugi ;
//! le cerisier, le sakura ; le chene pale, le yanagi ; les trois peupliers de la 26.3, les trois kaede.
use crate::blocks::B;
use crate::util::Rng;
use crate::woods;
use std::collections::HashMap;

/// Une forme d'arbre : celles du Japon, puis, a partir d'`AILLEURS`, quatre par essence des autres pays.
pub type Forme = u32;
pub const AILLEURS: Forme = 0x100;
pub const VARIANTES: Forme = 4;

/// La variante `v` de l'arbre d'une essence d'un autre pays.
pub const fn ailleurs(essence: woods::Essence, v: Forme) -> Forme {
    AILLEURS + (essence - woods::PREMIERE) * VARIANTES + v
}

/// Le hinoki (le chene) : un fut de 4 a 6, une boule de feuillage.
pub const HINOKI: Forme = 0;
/// Le grand hinoki (le grand chene) : un fut et des branches qui portent chacune leur boule.
pub const GREAT_HINOKI: Forme = 1;
/// Le hinoki des marais (le chene des marais) : plus haut, le houppier plus large.
pub const MARSH_HINOKI: Forme = 2;
/// Le shirakaba (le bouleau) et le grand shirakaba (le grand bouleau).
pub const SHIRAKABA: Forme = 3;
pub const TALL_SHIRAKABA: Forme = 4;
/// Le sugi (l'epicea) : des etages de branches qui s'elargissent vers le bas.
pub const SUGI: Forme = 5;
/// Le sugi elance (le pin) : un long fut nu, un petit houppier tout en haut.
pub const SLIM_SUGI: Forme = 6;
/// Le sugi geant (l'epicea geant) et le sugi elance geant (le pin geant) : un tronc de quatre buches.
pub const GIANT_SUGI: Forme = 7;
pub const GIANT_SLIM_SUGI: Forme = 8;
/// Le kusu (l'arbre de la jungle), le kusu geant et le buisson de kusu (un tronc de kusu, un feuillage de hinoki).
pub const KUSU: Forme = 9;
pub const GIANT_KUSU: Forme = 10;
pub const KUSU_BUSH: Forme = 11;
/// Le matsu (l'acacia) : un tronc qui penche et se fourche, deux houppiers plats.
pub const MATSU: Forme = 12;
/// Le keyaki (le chene noir) : un tronc de quatre buches, un houppier large et bas.
pub const KEYAKI: Forme = 13;
/// Le hirugi (le paletuvier) et le grand hirugi : des branches qui montent en biais, un feuillage epars.
pub const HIRUGI: Forme = 14;
pub const TALL_HIRUGI: Forme = 15;
/// Le sakura (le cerisier) : une a trois branches qui s'ecartent, un houppier large aux feuilles pendantes.
pub const SAKURA: Forme = 16;
/// Le yanagi (le chene pale) : la forme du keyaki.
pub const YANAGI: Forme = 17;
/// Les trois kaede (les peupliers rouge, orange et jaune) : un houppier en losange autour du haut du tronc.
pub const KAEDE: Forme = 18;
pub const KAEDE_ORANGE: Forme = 19;
pub const KAEDE_GOLD: Forme = 20;
pub const KINDS: Forme = 21;
/// Les champignons geants (voir `kinoko`) : ils poussent avec les arbres dans les bois sombres, sans tronc ni
/// feuillage (leurs blocs sont dans `Tree::extra`).
pub const HUGE_SHIITAKE: Forme = 21;
pub const HUGE_BENITENGU: Forme = 22;
/// L'arbre-satsuki (azalea_tree) : un tronc de hinoki de 4 a 6 qui plie d'un cote et se couche sur une ou deux
/// buches (BendingTrunkPlacer), un feuillage epars de satsuki, un sur quatre en fleurs (RandomSpreadFoliagePlacer),
/// sur une terre nebari (forceDirt).
pub const SATSUKI: Forme = 23;

/// Ce qu'un arbre trouve dans une case.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    /// De l'air.
    Air,
    /// Le feuillage d'un arbre : un tronc ou un autre feuillage prend sa place.
    Leaves,
    /// Un feuillage pose a la main : un tronc prend sa place, pas un feuillage.
    Kept,
    /// Une herbe, une fleur : ce qu'un arbre remplace (`replaceable_by_trees`).
    Soft,
    /// De l'eau : un tronc y pousse, pas un feuillage.
    Water,
    /// Un tronc.
    Log,
    /// De la boue (ou des racines boueuses) : les racines du hirugi la percent et y deviennent boueuses ; rien
    /// d'autre de l'arbre n'y entre.
    Mud,
    /// Ce que les racines du hirugi traversent sans en faire de la boue (`mangrove_roots_can_grow_through`) : ses
    /// racines, un tapis de mousse, une pousse pendue, une couche de neige. Rien d'autre de l'arbre n'y entre.
    Roots,
    /// Tout le reste : l'arbre bute dessus.
    Hard,
}

/// Un arbre construit : ses blocs, depuis son pied.
#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub kind: Forme,
    /// Sa hauteur (celle du tirage, ou celle qu'un obstacle lui a laissee).
    pub height: i32,
    /// Ses buches : la case et l'axe (la meta du bloc, voir `woods::AXIS_X`).
    pub logs: Vec<([i32; 3], u8)>,
    /// Son feuillage.
    pub leaves: Vec<[i32; 3]>,
    /// Les cases sous son tronc, qui deviennent de la terre.
    pub soil: Vec<[i32; 3]>,
    /// Les autres blocs, et leur meta : ceux d'un champignon geant, les racines du hirugi et leurs tapis de mousse.
    pub extra: Vec<([i32; 3], B, u8)>,
}

impl Tree {
    /// Le bloc de ses buches et celui de son feuillage.
    pub fn log(&self) -> B {
        woods::log(essence(self.kind))
    }

    pub fn leaf(&self) -> B {
        leaf(self.kind)
    }

    /// Le feuillage pose en `p`, la case du monde : celui de l'arbre, ou, pour l'arbre-satsuki, en fleurs une fois
    /// sur quatre (WeightedStateProvider 3 : 1), tire de la case.
    pub fn leaf_at(&self, p: [i32; 3]) -> B {
        if self.kind == SATSUKI && crate::util::hash(p[0], p[1], p[2], 0x7575u32) % 4 == 0 {
            woods::SATSUKI_HANA_LEAVES
        } else {
            self.leaf()
        }
    }

    /// Ce que devient le sol sous son tronc : de la terre, ou de la terre nebari pour l'arbre-satsuki, qui la
    /// pose meme sur la terre et la mousse.
    pub fn soil_block(&self) -> B {
        if self.kind == SATSUKI {
            crate::blocks::NE_TSUCHI
        } else {
            crate::blocks::DIRT
        }
    }

    /// Le sol `b` sous son tronc doit-il changer (TrunkPlacer.setDirtAt) ? Ce qui n'est pas de la terre, l'herbe et le
    /// kinshi deviennent de la terre ; les autres terres restent.
    pub fn turns_soil(&self, b: B) -> bool {
        use crate::blocks::{is_dirt, BEDROCK, GRASS, KINSHI, SNOW};
        b != BEDROCK && b != self.soil_block() && (self.kind == SATSUKI || !is_dirt(b) || matches!(b, GRASS | SNOW | KINSHI))
    }
}

/// L'essence du tronc d'un arbre.
pub fn essence(kind: Forme) -> woods::Essence {
    match kind {
        k if k >= AILLEURS => woods::PREMIERE + (k - AILLEURS) / VARIANTES,
        HINOKI | GREAT_HINOKI | MARSH_HINOKI | SATSUKI => woods::HINOKI,
        SHIRAKABA | TALL_SHIRAKABA => woods::SHIRAKABA,
        SUGI | SLIM_SUGI | GIANT_SUGI | GIANT_SLIM_SUGI => woods::SUGI,
        KUSU | GIANT_KUSU | KUSU_BUSH => woods::KUSU,
        MATSU => woods::MATSU,
        KEYAKI => woods::KEYAKI,
        HIRUGI | TALL_HIRUGI => woods::HIRUGI,
        SAKURA => woods::SAKURA,
        YANAGI => woods::YANAGI,
        _ => woods::KAEDE,
    }
}

/// Le feuillage d'un arbre : celui de son essence, sauf le buisson de kusu (feuillage de hinoki) et les kaede
/// orange et dore.
pub fn leaf(kind: Forme) -> B {
    match kind {
        KUSU_BUSH => woods::leaves(woods::HINOKI),
        SATSUKI => woods::SATSUKI_LEAVES,
        KAEDE_ORANGE => woods::KAEDE_ORANGE,
        KAEDE_GOLD => woods::KAEDE_GOLD,
        _ => woods::leaves(essence(kind)),
    }
}

/// L'arbre a-t-il un tronc de quatre buches (deux sur deux, son pied au coin nord-ouest) ?
pub fn wide(kind: Forme) -> bool {
    matches!(kind, GIANT_SUGI | GIANT_SLIM_SUGI | GIANT_KUSU | KEYAKI | YANAGI) || kind >= AILLEURS && crate::usa::arbres::large(kind)
}

/// La hauteur et le rayon du houppier d'une forme d'un autre pays, a peu pres (le lointain) ; None pour le Japon.
pub fn taille(kind: Forme) -> Option<(i32, i32)> {
    (kind >= AILLEURS).then(|| crate::usa::arbres::taille(kind))
}

/// Jusqu'ou un arbre de cette sorte peut s'etendre autour de son pied, en cases.
pub fn reach(kind: Forme) -> i32 {
    match kind {
        k if k >= AILLEURS => crate::usa::arbres::portee(k),
        HINOKI | SHIRAKABA | TALL_SHIRAKABA | KUSU | KUSU_BUSH | HUGE_BENITENGU => 2,
        MARSH_HINOKI | SUGI | SLIM_SUGI | HUGE_SHIITAKE => 3,
        GIANT_SUGI | GIANT_SLIM_SUGI | SATSUKI => 6,
        MATSU | KEYAKI | YANAGI => 7,
        // Le hirugi : ses racines s'eloignent jusqu'a huit cases.
        HIRUGI | TALL_HIRUGI | SAKURA | KAEDE | KAEDE_ORANGE | KAEDE_GOLD => 8,
        _ => 10,
    }
}

/// Le plus large des houppiers : voir `crown`.
pub const WIDEST_CROWN: i32 = 5;

/// Jusqu'ou le houppier d'un arbre couvre le sol autour de son pied, en cases : rien d'autre ne pousse dessous
/// quand le monde se genere (dans Minecraft, un essai d'arbre qui tombe sur un feuillage echoue).
pub fn crown(kind: Forme) -> i32 {
    match kind {
        k if k >= AILLEURS => crate::usa::arbres::houppier(k),
        HINOKI | SHIRAKABA | TALL_SHIRAKABA | SUGI | SLIM_SUGI | KUSU | KUSU_BUSH => 2,
        MARSH_HINOKI | GIANT_SLIM_SUGI | HIRUGI => 3,
        GIANT_KUSU => WIDEST_CROWN,
        HUGE_SHIITAKE => 3,
        HUGE_BENITENGU => 2,
        _ => 4,
    }
}

/// Les arbres qui peuvent porter un nid de mitsubachi : les hinoki, les shirakaba et le sakura.
pub fn bees(kind: Forme) -> bool {
    matches!(kind, HINOKI | GREAT_HINOKI | SHIRAKABA | TALL_SHIRAKABA | SAKURA)
}

/// Ou accrocher un nid de mitsubachi a cet arbre (BeehiveDecorator) : contre une buche, a la hauteur juste sous
/// le feuillage (une case au-dessus du pied au moins), a l'est, a l'ouest ou au sud d'elle, jamais au nord, la
/// ou il y a de l'air pour le nid et devant lui (au sud : il regarde toujours de ce cote).
pub fn nest(tree: &Tree, rng: &mut Rng, air: &dyn Fn([i32; 3]) -> bool) -> Option<[i32; 3]> {
    let low = tree.logs.iter().map(|l| l.0[1]).min()?;
    let top = tree.logs.iter().map(|l| l.0[1]).max()?;
    let y = match tree.leaves.iter().map(|p| p[1]).min() {
        Some(leaf) => (leaf - 1).max(low + 1),
        None => (low + 1 + rng.range(0, 3)).min(top),
    };
    let mut spots: Vec<[i32; 3]> = tree.logs.iter().filter(|l| l.0[1] == y).flat_map(|l| [[1, 0], [-1, 0], [0, 1]].map(|d| [l.0[0] + d[0], y, l.0[2] + d[1]])).collect();
    for i in (1..spots.len()).rev() {
        spots.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    spots.into_iter().find(|p| air(*p) && air([p[0], p[1], p[2] + 1]))
}

/// Les lianes tsuta d'un arbre (TrunkVineDecorator, LeaveVineDecorator) : la case et la face (meta de
/// `crate::tsuta`), depuis son pied. Le kusu de la jungle et le kusu geant en couvrent leur tronc (chaque cote de
/// chaque buche, deux fois sur trois) et en laissent pendre de leurs feuilles (une fois sur quatre par cote libre,
/// jusqu'a cinq cases de long) ; le hinoki des marais aussi de ses feuilles, le hirugi une fois sur huit. Le kusu
/// ne en pousse (`grown`) n'en a pas, le kusu geant si. `air` dit ou il y a de l'air autour de l'arbre.
/// Les cabosses de kakao d'un kusu des jungles (CocoaDecorator, une chance de 0,2) : pas sur celui qui a pousse
/// d'une pousse ; une fois sur cinq, contre les buches a deux cases au plus de la plus basse, de chaque cote une
/// fois sur quatre, dans l'air, d'un age au hasard. Rend les cases et leur meta (voir `kakao`).
pub fn pods(tree: &Tree, rng: &mut Rng, grown: bool, air: &dyn Fn([i32; 3]) -> bool) -> Vec<([i32; 3], u8)> {
    if grown || tree.kind != KUSU || rng.f() >= 0.2 {
        return vec![];
    }
    let own: std::collections::HashSet<[i32; 3]> = tree.logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()).collect();
    let Some(low) = tree.logs.iter().map(|l| l.0[1]).min() else { return vec![] };
    let mut out = Vec::new();
    for (p, _) in tree.logs.iter().filter(|l| l.0[1] - low <= 2) {
        for (k, d) in crate::signal::DIRS4.iter().enumerate() {
            if rng.f() > 0.25 {
                continue;
            }
            let q = [p[0] + d[0], p[1], p[2] + d[2]];
            if !own.contains(&q) && air(q) && !out.iter().any(|(o, _)| *o == q) {
                // La cabosse regarde le tronc : le cote oppose a `d`.
                out.push((q, crate::kakao::meta((k ^ 1) as u8, rng.range(0, 3) as u8)));
            }
        }
    }
    out
}

pub fn vines(tree: &Tree, rng: &mut Rng, grown: bool, air: &dyn Fn([i32; 3]) -> bool) -> Vec<([i32; 3], u8)> {
    let (trunk, leaves) = match tree.kind {
        KUSU if !grown => (true, 0.25),
        GIANT_KUSU => (true, 0.25),
        MARSH_HINOKI => (false, 0.25),
        HIRUGI | TALL_HIRUGI => (false, 0.125),
        _ => return vec![],
    };
    let own: std::collections::HashSet<[i32; 3]> = tree.logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()).collect();
    let mut out: Vec<([i32; 3], u8)> = Vec::new();
    let mut taken = std::collections::HashSet::new();
    let free = |q: [i32; 3], taken: &std::collections::HashSet<[i32; 3]>| !own.contains(&q) && !taken.contains(&q) && air(q);
    // De l'ouest, de l'est, du nord, du sud : la face tournee vers la buche ou la feuille.
    let sides = [[-1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1]];
    let mut logs: Vec<[i32; 3]> = tree.logs.iter().map(|l| l.0).collect();
    logs.sort_by_key(|p| p[1]);
    if trunk {
        for p in &logs {
            for d in sides {
                if rng.range(0, 3) > 0 {
                    let q = [p[0] + d[0], p[1], p[2] + d[2]];
                    if free(q, &taken) {
                        taken.insert(q);
                        out.push((q, crate::tsuta::bit([-d[0], 0, -d[2]])));
                    }
                }
            }
        }
    }
    let mut leaf: Vec<[i32; 3]> = tree.leaves.clone();
    leaf.sort_by_key(|p| p[1]);
    for p in &leaf {
        for d in sides {
            if rng.f() < leaves {
                let mut q = [p[0] + d[0], p[1], p[2] + d[2]];
                if !free(q, &taken) {
                    continue;
                }
                let face = crate::tsuta::bit([-d[0], 0, -d[2]]);
                taken.insert(q);
                out.push((q, face));
                for _ in 0..4 {
                    q[1] -= 1;
                    if !free(q, &taken) {
                        break;
                    }
                    taken.insert(q);
                    out.push((q, face));
                }
            }
        }
    }
    out
}

/// La hauteur d'un arbre : sa base, plus deux tirages (TrunkPlacer.getTreeHeight).
fn heights(kind: Forme) -> (i32, i32, i32) {
    match kind {
        HINOKI | SATSUKI => (4, 2, 0),
        GREAT_HINOKI => (3, 11, 0),
        MARSH_HINOKI => (5, 3, 0),
        SHIRAKABA => (5, 2, 0),
        TALL_SHIRAKABA => (5, 2, 6),
        SUGI => (5, 2, 1),
        SLIM_SUGI => (6, 4, 0),
        GIANT_SUGI | GIANT_SLIM_SUGI => (13, 2, 14),
        KUSU => (4, 8, 0),
        GIANT_KUSU => (10, 2, 19),
        KUSU_BUSH => (1, 0, 0),
        MATSU => (5, 2, 2),
        KEYAKI | YANAGI => (6, 2, 1),
        HIRUGI => (2, 1, 4),
        TALL_HIRUGI => (4, 1, 9),
        SAKURA => (7, 1, 0),
        _ => (7, 4, 0),
    }
}

/// La place qu'il faut autour du tronc, a la hauteur `y` d'un arbre haut de `h` (FeatureSize.getSizeAtHeight) :
/// le rayon du carre que rien ne doit encombrer.
fn room(kind: Forme, h: i32, y: i32) -> i32 {
    // (limite, rayon dessous, rayon dessus)
    let (limit, lower, upper) = match kind {
        GREAT_HINOKI | KUSU_BUSH => (0, 0, 0),
        SUGI | SLIM_SUGI => (2, 0, 2),
        GIANT_SUGI | GIANT_SLIM_SUGI | GIANT_KUSU => (1, 1, 2),
        MATSU | SAKURA | KAEDE | KAEDE_ORANGE | KAEDE_GOLD => (1, 0, 2),
        HIRUGI => (2, 0, 2),
        TALL_HIRUGI => (3, 0, 2),
        // Le keyaki et le yanagi : trois etages (0 au pied, 1 au milieu, 2 au sommet).
        KEYAKI | YANAGI => return if y < 1 { 0 } else if y >= h - 1 { 2 } else { 1 },
        _ => (1, 0, 1),
    };
    if y < limit {
        lower
    } else {
        upper
    }
}

/// Les quatre directions, dans l'ordre de Minecraft : nord, est, sud, ouest.
const DIRS: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];

/// L'axe d'une buche couchee dans la direction `d`.
fn lying(d: [i32; 2]) -> u8 {
    if d[0] != 0 {
        woods::AXIS_X
    } else {
        woods::AXIS_Z
    }
}

/// Un tirage entre `lo` et `hi` compris.
fn uni(rng: &mut Rng, lo: i32, hi: i32) -> i32 {
    rng.range(lo, hi + 1)
}

/// La ou un houppier s'attache : la case, ce qu'elle ajoute au rayon, et si le tronc y fait deux buches de large.
#[derive(Clone, Copy)]
struct Knot {
    pos: [i32; 3],
    wider: i32,
    double: bool,
}

struct Work<'a> {
    at: &'a dyn Fn([i32; 3]) -> Cell,
    /// Ce que l'arbre a deja pose : vrai pour une buche, faux pour un feuillage.
    set: HashMap<[i32; 3], bool>,
    /// Les racines du hirugi et leurs tapis, poses avant tout le reste : rien de l'arbre n'y entre.
    roots: HashMap<[i32; 3], B>,
    tree: Tree,
    /// La hauteur du pied dans le monde (le houppier des geants depend de la parite des etages).
    y0: i32,
}

impl Work<'_> {
    fn cell(&self, p: [i32; 3]) -> Cell {
        match self.set.get(&p) {
            Some(true) => Cell::Log,
            Some(false) => Cell::Leaves,
            None if self.roots.contains_key(&p) => Cell::Roots,
            None => (self.at)(p),
        }
    }

    /// Un tronc peut-il se poser ici (TreeFeature.validTreePos) ?
    fn valid(&self, p: [i32; 3]) -> bool {
        !matches!(self.cell(p), Cell::Log | Cell::Hard | Cell::Mud | Cell::Roots)
    }

    /// La case laisse-t-elle passer l'arbre (TrunkPlacer.isFree) ?
    fn free(&self, p: [i32; 3]) -> bool {
        !matches!(self.cell(p), Cell::Hard | Cell::Mud | Cell::Roots)
    }

    fn log(&mut self, p: [i32; 3], axis: u8) -> bool {
        if !self.valid(p) {
            return false;
        }
        // Une buche prend la place d'un feuillage de l'arbre (les branches du kaede).
        if self.set.insert(p, true) == Some(false) {
            self.tree.leaves.retain(|q| *q != p);
        }
        self.tree.logs.push((p, axis));
        true
    }

    fn leaf(&mut self, p: [i32; 3]) -> bool {
        if !matches!(self.cell(p), Cell::Air | Cell::Leaves | Cell::Soft) {
            return false;
        }
        if self.set.insert(p, false).is_none() {
            self.tree.leaves.push(p);
        }
        true
    }

    fn soil(&mut self, wide: bool) {
        self.tree.soil.push([0, -1, 0]);
        if wide {
            self.tree.soil.extend([[1, -1, 0], [0, -1, 1], [1, -1, 1]]);
        }
    }

    /// Une rangee de feuillage : le carre de rayon `r` autour de `o`, a la hauteur `o.y + y`, moins les cases que
    /// `skip` ecarte (il recoit l'ecart au centre, en x et en z).
    fn row(&mut self, rng: &mut Rng, o: [i32; 3], r: i32, y: i32, double: bool, skip: &mut dyn FnMut(&mut Rng, i32, i32) -> bool) {
        let more = double as i32;
        for dx in -r..=r + more {
            for dz in -r..=r + more {
                if !skip(rng, dx, dz) {
                    self.leaf([o[0] + dx, o[1] + y, o[2] + dz]);
                }
            }
        }
    }

    // ------------------------------------------------------------------ les troncs

    /// Un fut droit ; le houppier au-dessus de la derniere buche.
    fn straight(&mut self, h: i32) -> Vec<Knot> {
        self.soil(false);
        for y in 0..h {
            self.log([0, y, 0], 0);
        }
        vec![Knot { pos: [0, h, 0], wider: 0, double: false }]
    }

    /// L'arbre-satsuki (BendingTrunkPlacer 4, 2, 0, 3, 1 a 2) : un fut qui fait un pas de cote a son sommet (ou
    /// deux, sur ses deux dernieres buches), puis une a deux buches de plus qui s'en vont dans ce sens, debout ; un
    /// feuillage sur chaque buche a partir de la quatrieme.
    fn bending(&mut self, rng: &mut Rng, h: i32) -> Vec<Knot> {
        self.soil(false);
        let d = DIRS[rng.range(0, 4) as usize];
        let top = h - 1;
        let mut p = [0, 0, 0];
        let mut knots = Vec::new();
        for j in 0..=top {
            if j + 1 >= top + rng.range(0, 2) {
                p = [p[0] + d[0], p[1], p[2] + d[1]];
            }
            self.log(p, 0);
            if j >= 3 {
                knots.push(Knot { pos: p, wider: 0, double: false });
            }
            p[1] += 1;
        }
        for _ in 0..=uni(rng, 1, 2) {
            self.log(p, 0);
            knots.push(Knot { pos: p, wider: 0, double: false });
            p = [p[0] + d[0], p[1], p[2] + d[1]];
        }
        knots
    }

    /// Le matsu : le tronc penche d'un cote sur ses dernieres buches, et une branche part souvent de l'autre.
    fn forking(&mut self, rng: &mut Rng, h: i32) -> Vec<Knot> {
        self.soil(false);
        let mut knots = Vec::new();
        let lean = DIRS[rng.range(0, 4) as usize];
        let lean_at = h - rng.range(0, 4) - 1;
        let mut steps = 3 - rng.range(0, 3);
        let (mut x, mut z) = (0, 0);
        let mut top = None;
        for y in 0..h {
            if y >= lean_at && steps > 0 {
                x += lean[0];
                z += lean[1];
                steps -= 1;
            }
            if self.log([x, y, z], 0) {
                top = Some(y + 1);
            }
        }
        if let Some(y) = top {
            knots.push(Knot { pos: [x, y, z], wider: 1, double: false });
        }
        let branch = DIRS[rng.range(0, 4) as usize];
        if branch != lean {
            let mut y = lean_at - rng.range(0, 2) - 1;
            let mut steps = 1 + rng.range(0, 3);
            let (mut x, mut z) = (0, 0);
            let mut top = None;
            while y < h && steps > 0 {
                if y >= 1 {
                    x += branch[0];
                    z += branch[1];
                    if self.log([x, y, z], 0) {
                        top = Some(y + 1);
                    }
                }
                y += 1;
                steps -= 1;
            }
            if let Some(y) = top {
                knots.push(Knot { pos: [x, y, z], wider: 0, double: false });
            }
        }
        knots
    }

    /// Le keyaki et le yanagi : quatre buches de front, qui penchent un peu en haut, et de courtes branches autour
    /// du sommet.
    fn broad(&mut self, rng: &mut Rng, h: i32) -> Vec<Knot> {
        self.soil(true);
        let lean = DIRS[rng.range(0, 4) as usize];
        let lean_at = h - rng.range(0, 4);
        let mut steps = 2 - rng.range(0, 3);
        let (mut x, mut z) = (0, 0);
        let top = h - 1;
        for y in 0..h {
            if y >= lean_at && steps > 0 {
                x += lean[0];
                z += lean[1];
                steps -= 1;
            }
            if matches!(self.cell([x, y, z]), Cell::Air | Cell::Leaves | Cell::Kept) {
                for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    self.log([x + dx, y, z + dz], 0);
                }
            }
        }
        let mut knots = vec![Knot { pos: [x, top, z], wider: 0, double: true }];
        for ox in -1..=2 {
            for oz in -1..=2 {
                if (!(0..=1).contains(&ox) || !(0..=1).contains(&oz)) && rng.range(0, 3) == 0 {
                    for k in 0..rng.range(0, 3) + 2 {
                        self.log([ox, top - k - 1, oz], 0);
                    }
                    knots.push(Knot { pos: [ox, top, oz], wider: 0, double: false });
                }
            }
        }
        knots
    }

    /// Les geants : quatre buches de front ; trois d'entre elles s'arretent une case plus bas.
    fn giant(&mut self, h: i32) -> Vec<Knot> {
        self.soil(true);
        for y in 0..h {
            self.log([0, y, 0], 0);
            if y < h - 1 {
                for (dx, dz) in [(1, 0), (1, 1), (0, 1)] {
                    self.log([dx, y, dz], 0);
                }
            }
        }
        vec![Knot { pos: [0, h, 0], wider: 0, double: true }]
    }

    /// Le kusu geant : le tronc des geants, et des branches qui partent en biais dans sa moitie haute.
    fn giant_kusu(&mut self, rng: &mut Rng, h: i32) -> Vec<Knot> {
        let mut knots = self.giant(h);
        let mut at = h - 2 - rng.range(0, 4);
        while at > h / 2 {
            let angle = rng.f() * std::f32::consts::TAU;
            let (mut bx, mut bz) = (0, 0);
            for b in 0..5 {
                bx = (1.5 + angle.cos() * b as f32) as i32;
                bz = (1.5 + angle.sin() * b as f32) as i32;
                self.log([bx, at - 3 + b / 2, bz], 0);
            }
            knots.push(Knot { pos: [bx, at, bz], wider: -2, double: false });
            at -= 2 + rng.range(0, 4);
        }
        knots
    }

    /// Le sakura : un tronc, puis une branche (ou deux, a l'oppose l'une de l'autre) qui s'ecarte et remonte ;
    /// a trois houppiers, le tronc monte jusqu'en haut.
    fn cherry(&mut self, rng: &mut Rng, h: i32) -> Vec<Knot> {
        self.soil(false);
        let first = (h - 1 + uni(rng, -4, -3)).max(0);
        let mut second = (h - 1 - 4).max(0);
        if second >= first {
            second += 1;
        }
        let count = uni(rng, 1, 3);
        let (middle, both) = (count == 3, count >= 2);
        let trunk = if middle {
            h
        } else if both {
            first.max(second) + 1
        } else {
            first + 1
        };
        for y in 0..trunk {
            self.log([0, y, 0], 0);
        }
        let mut knots = Vec::new();
        if middle {
            knots.push(Knot { pos: [0, trunk, 0], wider: 0, double: false });
        }
        let dir = DIRS[rng.range(0, 4) as usize];
        knots.push(self.cherry_branch(rng, h, dir, first, first < trunk - 1));
        if both {
            knots.push(self.cherry_branch(rng, h, [-dir[0], -dir[1]], second, second < trunk - 1));
        }
        knots
    }

    fn cherry_branch(&mut self, rng: &mut Rng, h: i32, dir: [i32; 2], from: i32, trunk_goes_on: bool) -> Knot {
        let mut p = [0, from, 0];
        let end_y = h - 1 + uni(rng, -1, 0);
        let extend = trunk_goes_on || end_y < from;
        let dist = uni(rng, 2, 4) + extend as i32;
        let end = [dir[0] * dist, end_y, dir[1] * dist];
        for _ in 0..if extend { 2 } else { 1 } {
            p[0] += dir[0];
            p[2] += dir[1];
            self.log(p, lying(dir));
        }
        let up = if end[1] > p[1] { 1 } else { -1 };
        loop {
            let left = (end[0] - p[0]).abs() + (end[1] - p[1]).abs() + (end[2] - p[2]).abs();
            if left == 0 {
                return Knot { pos: [end[0], end[1] + 1, end[2]], wider: 0, double: false };
            }
            if rng.f() < (end[1] - p[1]).abs() as f32 / left as f32 {
                p[1] += up;
                self.log(p, 0);
            } else {
                p[0] += dir[0];
                p[2] += dir[1];
                self.log(p, lying(dir));
            }
        }
    }

    /// Le hirugi : chaque buche du tronc, une fois sur deux, lance une branche qui monte en biais.
    fn branching(&mut self, rng: &mut Rng, h: i32, max_steps: i32, base: i32) -> Vec<Knot> {
        let mut knots = Vec::new();
        for y in 0..h {
            if self.log([0, base + y, 0], 0) && y < h - 1 && rng.f() < 0.5 {
                let dir = DIRS[rng.range(0, 4) as usize];
                let length = uni(rng, 0, 1);
                let from = (length - uni(rng, 0, 1) - 1).max(0);
                let mut steps = uni(rng, 1, max_steps);
                let (mut x, mut z) = (0, 0);
                let mut tip = base + y + from;
                let mut k = from;
                while k < h && steps > 0 {
                    if k >= 1 {
                        let py = base + y + k;
                        x += dir[0];
                        z += dir[1];
                        tip = py;
                        if self.log([x, py, z], 0) {
                            tip = py + 1;
                        }
                        knots.push(Knot { pos: [x, py, z], wider: 0, double: false });
                    }
                    k += 1;
                    steps -= 1;
                }
                if tip - (base + y) > 1 {
                    knots.push(Knot { pos: [x, tip, z], wider: 0, double: false });
                    knots.push(Knot { pos: [x, tip - 2, z], wider: 0, double: false });
                }
            }
            if y == h - 1 {
                knots.push(Knot { pos: [0, base + y + 1, 0], wider: 0, double: false });
            }
        }
        knots
    }

    /// Le kaede : un fut droit, et une a quatre buches couchees contre lui, la ou commence le houppier.
    fn poplar(&mut self, rng: &mut Rng, h: i32) -> Vec<Knot> {
        self.soil(false);
        let crown = h - 4;
        for y in 0..h {
            self.log([0, y, 0], 0);
            if y == crown - 1 {
                // Les directions, melangees.
                let mut dirs = DIRS;
                for k in (1..4).rev() {
                    dirs.swap(k, rng.range(0, k as i32 + 1) as usize);
                }
                for d in dirs.iter().take(uni(rng, 1, 4) as usize) {
                    self.log([d[0], y, d[1]], lying(*d));
                }
            }
        }
        vec![Knot { pos: [0, crown, 0], wider: 0, double: false }]
    }

    /// Le grand hinoki : un fut qui s'arrete aux deux tiers, et des branches qui partent en etoile vers des
    /// houppiers repartis sur une demi-sphere.
    fn fancy(&mut self, rng: &mut Rng, tree_height: i32) -> Vec<Knot> {
        let height = tree_height + 2;
        let trunk = (height as f64 * 0.618).floor() as i32;
        self.soil(false);
        let mut y = height - 5;
        // Chaque houppier : sa case, et la hauteur ou sa branche quitte le tronc.
        let mut crowns: Vec<([i32; 3], i32)> = vec![([0, y, 0], trunk)];
        while y >= 0 {
            let spread = fancy_spread(height, y);
            if spread >= 0.0 {
                let radius = spread as f64 * (rng.f() as f64 + 0.328);
                let angle = rng.f() as f64 * std::f64::consts::TAU;
                let start = [(radius * angle.sin() + 0.5).floor() as i32, y - 1, (radius * angle.cos() + 0.5).floor() as i32];
                if self.limb(start, [start[0], start[1] + 5, start[2]], false) {
                    let far = ((start[0] * start[0] + start[2] * start[2]) as f64).sqrt();
                    let rise = start[1] as f64 - far * 0.381;
                    let base = if rise > trunk as f64 { trunk } else { rise.floor() as i32 };
                    if self.limb([0, base, 0], start, false) {
                        crowns.push((start, base));
                    }
                }
            }
            y -= 1;
        }
        self.limb([0, 0, 0], [0, trunk, 0], true);
        // Les branches trop basses (sous le cinquieme de la hauteur) ne poussent pas, ni leur houppier.
        let kept = |base: i32| base as f64 >= height as f64 * 0.2;
        for (pos, base) in &crowns {
            if [0, *base, 0] != *pos && kept(*base) {
                self.limb([0, *base, 0], *pos, true);
            }
        }
        crowns.iter().filter(|(_, base)| kept(*base)).map(|(pos, _)| Knot { pos: *pos, wider: 0, double: false }).collect()
    }

    /// Une branche droite de `a` a `b` : posee, ou seulement essayee (vrai si rien ne la gene).
    fn limb(&mut self, a: [i32; 3], b: [i32; 3], place: bool) -> bool {
        if !place && a == b {
            return true;
        }
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let steps = d.iter().map(|v| v.abs()).max().unwrap_or(0);
        let part = |v: i32, i: i32| if steps == 0 { 0 } else { (0.5 + i as f32 * (v as f32 / steps as f32)).floor() as i32 };
        for i in 0..=steps {
            let p = [a[0] + part(d[0], i), a[1] + part(d[1], i), a[2] + part(d[2], i)];
            if place {
                // La buche se couche dans le sens ou la branche s'est le plus ecartee de son depart.
                let (dx, dz) = ((p[0] - a[0]).abs(), (p[2] - a[2]).abs());
                let axis = if dx.max(dz) == 0 {
                    0
                } else if dx >= dz {
                    woods::AXIS_X
                } else {
                    woods::AXIS_Z
                };
                self.log(p, axis);
            } else if !self.free(p) {
                return false;
            }
        }
        true
    }

    // ------------------------------------------------------------------ les houppiers

    /// La boule (hinoki, shirakaba, kusu) : `h` + 1 rangees, les deux du haut plus etroites, les coins rognes.
    fn blob(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        for y in (offset - h..=offset).rev() {
            let r = (radius + k.wider - 1 - y / 2).max(0);
            self.row(rng, k.pos, r, y, k.double, &mut |rng, dx, dz| {
                let (dx, dz) = (fold(dx, k.double), fold(dz, k.double));
                dx == r && dz == r && (rng.range(0, 2) == 0 || y == 0)
            });
        }
    }

    /// Le buisson : trois rangees qui s'elargissent vers le sol.
    fn bush(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        for y in (offset - h..=offset).rev() {
            let r = radius + k.wider - 1 - y;
            self.row(rng, k.pos, r, y, k.double, &mut |rng, dx, dz| fold(dx, k.double) == r && fold(dz, k.double) == r && rng.range(0, 2) == 0);
        }
    }

    /// Les houppiers du grand hinoki : cinq rangees rondes, celles du milieu plus larges.
    fn round(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        for y in (offset - h..=offset).rev() {
            let r = radius + (y != offset && y != offset - h) as i32;
            self.row(rng, k.pos, r, y, k.double, &mut |_, dx, dz| {
                let (dx, dz) = (fold(dx, k.double) as f32 + 0.5, fold(dz, k.double) as f32 + 0.5);
                dx * dx + dz * dz > (r * r) as f32
            });
        }
    }

    /// Le sugi : des etages qui s'elargissent vers le bas, en dents de scie.
    fn tiers(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        let (mut r, mut max, mut min) = (rng.range(0, 2), 1, 0);
        for y in (-h..=offset).rev() {
            self.row(rng, k.pos, r, y, k.double, &mut |_, dx, dz| fold(dx, k.double) == r && fold(dz, k.double) == r && r > 0);
            if r >= max {
                r = min;
                min = 1;
                max = (max + 1).min(radius + k.wider);
            } else {
                r += 1;
            }
        }
    }

    /// Le sugi elance : un petit cone tout en haut.
    fn cone(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        let mut r = 0;
        for y in (offset - h..=offset).rev() {
            self.row(rng, k.pos, r, y, k.double, &mut |_, dx, dz| fold(dx, k.double) == r && fold(dz, k.double) == r && r > 0);
            if r >= 1 && y == offset - h + 1 {
                r -= 1;
            } else if r < radius + k.wider {
                r += 1;
            }
        }
    }

    /// Les sugi geants : un long cone en dents de scie.
    fn spire(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        let mut before = 0;
        for y in k.pos[1] - h + offset..=k.pos[1] + offset {
            let down = k.pos[1] - y;
            let smooth = radius + k.wider + (down as f32 / h as f32 * 3.5).floor() as i32;
            let r = if down > 0 && smooth == before && (self.y0 + y) & 1 == 0 { smooth + 1 } else { smooth };
            self.row(rng, [k.pos[0], y, k.pos[2]], r, 0, k.double, &mut |_, dx, dz| disc(fold(dx, k.double), fold(dz, k.double), r));
            before = smooth;
        }
    }

    /// Le kusu geant : des disques qui s'elargissent vers le bas, au sommet et au bout de chaque branche.
    fn discs(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        let tall = if k.double { h } else { 1 + rng.range(0, 2) };
        for y in (offset - tall..=offset).rev() {
            let r = radius + k.wider + 1 - y;
            self.row(rng, k.pos, r, y, k.double, &mut |_, dx, dz| disc(fold(dx, k.double), fold(dz, k.double), r));
        }
    }

    /// Le matsu : deux rangees plates, celle du dessus plus petite.
    fn flat(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32) {
        let o = [k.pos[0], k.pos[1] + offset, k.pos[2]];
        let mut one = |w: &mut Self, r: i32, y: i32| {
            w.row(rng, o, r, y, k.double, &mut |_, dx, dz| {
                let (dx, dz) = (fold(dx, k.double), fold(dz, k.double));
                if y == 0 {
                    (dx > 1 || dz > 1) && dx != 0 && dz != 0
                } else {
                    dx == r && dz == r && r > 0
                }
            });
        };
        one(self, radius + k.wider, -1);
        one(self, radius - 1, 0);
        one(self, radius + k.wider - 1, 0);
    }

    /// Le keyaki et le yanagi : trois larges rangees (et parfois une petite au-dessus) sur le tronc, deux petites
    /// au bout de chaque branche.
    fn canopy(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32) {
        let o = [k.pos[0], k.pos[1] + offset, k.pos[2]];
        let double = k.double;
        let one = |w: &mut Self, rng: &mut Rng, r: i32, y: i32| {
            w.row(rng, o, r, y, double, &mut |_, dx, dz| {
                // Les coins de la plus large rangee sont rognes.
                if y == 0 && double && (dx == -r || dx >= r) && (dz == -r || dz >= r) {
                    return true;
                }
                let (dx, dz) = (fold(dx, double), fold(dz, double));
                if y == -1 && !double {
                    dx == r && dz == r
                } else if y == 1 {
                    dx + dz > r * 2 - 2
                } else {
                    false
                }
            });
        };
        if double {
            one(self, rng, radius + 2, -1);
            one(self, rng, radius + 3, 0);
            one(self, rng, radius + 2, 1);
            if rng.range(0, 2) == 0 {
                one(self, rng, radius, 2);
            }
        } else {
            one(self, rng, radius + 2, -1);
            one(self, rng, radius + 1, 0);
        }
    }

    /// Le sakura : un dome large, troue par endroits, d'ou pendent des feuilles.
    fn dome(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        let o = [k.pos[0], k.pos[1] + offset, k.pos[2]];
        let r = radius + k.wider - 1;
        let double = k.double;
        let one = |w: &mut Self, rng: &mut Rng, r: i32, y: i32| {
            w.row(rng, o, r, y, double, &mut |rng, dx, dz| {
                let (dx, dz) = (fold(dx, double), fold(dz, double));
                if y == -1 && (dx == r || dz == r) && rng.f() < 0.25 {
                    return true;
                }
                let corner = dx == r && dz == r;
                if r > 2 {
                    corner || (dx + dz > r * 2 - 2 && rng.f() < 0.25)
                } else {
                    corner && rng.f() < 0.25
                }
            });
        };
        one(self, rng, r - 2, h - 3);
        one(self, rng, r - 1, h - 4);
        for y in (0..=h - 5).rev() {
            one(self, rng, r, y);
        }
        for (r, y) in [(r, -1), (r - 1, -2)] {
            one(self, rng, r, y);
            // Sous le bord de la rangee, une feuille pend une fois sur six, et une seconde une fois sur trois.
            let more = double as i32;
            let below = [o[0], o[1] - 1, o[2]];
            for (i, along) in DIRS.iter().enumerate() {
                let side = DIRS[(i + 1) % 4];
                let out = if side[0] + side[1] > 0 { r + more } else { r };
                let mut p = [o[0] + side[0] * out - along[0] * r, o[1] + y - 1, o[2] + side[1] * out - along[1] * r];
                for _ in -r..r + more {
                    let hung = self.set.get(&[p[0], p[1] + 1, p[2]]) == Some(&false);
                    if hung && self.hang(rng, 1.0 / 6.0, below, p) {
                        self.hang(rng, 1.0 / 3.0, below, [p[0], p[1] - 1, p[2]]);
                    }
                    p[0] += along[0];
                    p[2] += along[1];
                }
            }
        }
    }

    fn hang(&mut self, rng: &mut Rng, chance: f32, from: [i32; 3], p: [i32; 3]) -> bool {
        let far = (p[0] - from[0]).abs() + (p[1] - from[1]).abs() + (p[2] - from[2]).abs();
        far < 7 && rng.f() <= chance && self.leaf(p)
    }

    /// Le hirugi : des feuilles semees au hasard autour de chaque attache.
    fn spread(&mut self, rng: &mut Rng, k: Knot, radius: i32, h: i32, tries: i32) {
        for _ in 0..tries {
            let p = [
                k.pos[0] + rng.range(0, radius) - rng.range(0, radius),
                k.pos[1] + rng.range(0, h) - rng.range(0, h),
                k.pos[2] + rng.range(0, radius) - rng.range(0, radius),
            ];
            self.leaf(p);
        }
    }

    /// Le kaede : des losanges empiles, un coin sur deux rogne, autour des quatre dernieres buches du tronc ; a
    /// la rangee la plus large, des buches couchees prolongent les branches.
    fn rhombus(&mut self, rng: &mut Rng, k: Knot, radius: i32, offset: i32, h: i32) {
        let o = [k.pos[0], k.pos[1] + offset, k.pos[2]];
        let r = radius + k.wider - 1;
        let flip = rng.range(0, 2) == 0;
        // Ce qu'on rogne du losange dans ce quartier : un coin sur deux est plus petit, et les deux rangees du
        // haut plus etroites.
        let cut = move |dx: i32, dz: i32, r: i32, narrow: bool| {
            let small = if flip { (dx > 0 && dz > 0) || (dz < 0 && dx < 0) } else { (dx > 0 && dz < 0) || (dz > 0 && dx < 0) };
            if small {
                r - 1
            } else if narrow {
                r + 1
            } else {
                r
            }
        };
        let narrow = |y: i32| y == h - 1 || y == h - 2;
        let one = |w: &mut Self, rng: &mut Rng, r: i32, y: i32| {
            w.row(rng, o, r, y, k.double, &mut |rng, dx, dz| {
                if narrow(y) && (dx.abs() == r || dz.abs() == r) {
                    return true;
                }
                let hole = (rng.f() <= 0.15) as i32;
                dx.abs() + dz.abs() > r * 2 - (cut(dx, dz, r, narrow(y)) + hole)
            });
        };
        one(self, rng, r - 2, h - 1);
        one(self, rng, r - 1, h - 2);
        one(self, rng, r - 1, h - 3);
        for y in (1..=h - 4).rev() {
            one(self, rng, r, y);
        }
        let y = h - 4;
        for dx in -r..=r {
            for dz in -r..=r {
                let on_axis = (dz == 0 && r - dx.abs() >= 4) || (dx == 0 && r - dz.abs() >= 4);
                let p = [o[0] + dx, o[1] + y, o[2] + dz];
                if on_axis && dx.abs() + dz.abs() <= r * 2 - (cut(dx, dz, r, narrow(y)) + 2) && self.set.get(&p) == Some(&false) {
                    self.log(p, if dz == 0 { woods::AXIS_X } else { woods::AXIS_Z });
                }
            }
        }
        one(self, rng, r - 1, 0);
        one(self, rng, (r - 2).clamp(1, 2), -1);
    }
}

/// L'ecart au tronc : a un tronc de deux buches de large, on compte depuis la plus proche.
fn fold(d: i32, double: bool) -> i32 {
    if double {
        d.abs().min((d - 1).abs())
    } else {
        d.abs()
    }
}

/// Hors du disque de rayon `r` (et jamais a sept cases ou plus en comptant les deux ecarts) ?
fn disc(dx: i32, dz: i32, r: i32) -> bool {
    dx + dz >= 7 || dx * dx + dz * dz > r * r
}

/// Jusqu'ou les branches du grand hinoki s'ecartent a la hauteur `y` : rien sous les trois dixiemes, puis une
/// demi-sphere.
fn fancy_spread(height: i32, y: i32) -> f32 {
    if (y as f32) < height as f32 * 0.3 {
        return -1.0;
    }
    let radius = height as f32 / 2.0;
    let adjacent = radius - y as f32;
    let mut far = (radius * radius - adjacent * adjacent).sqrt();
    if adjacent == 0.0 {
        far = radius;
    } else if adjacent.abs() >= radius {
        return 0.0;
    }
    far * 0.5
}

/// Construit un arbre de la sorte `kind`, le pied en (0, 0, 0), a la hauteur `y0` du monde, qui en compte
/// `world_top` ; `at` dit ce qu'il y a dans chaque case autour de lui (les cases de ses pousses comptent pour de
/// l'air). None s'il n'a pas la place de pousser.
pub fn build(kind: Forme, rng: &mut Rng, y0: i32, world_top: i32, at: &dyn Fn([i32; 3]) -> Cell) -> Option<Tree> {
    if kind >= AILLEURS {
        return crate::usa::arbres::construire(kind, rng, y0, world_top, at);
    }
    if matches!(kind, HUGE_SHIITAKE | HUGE_BENITENGU) {
        let extra = crate::kinoko::huge(kind == HUGE_BENITENGU, rng, y0, world_top, at)?;
        let height = extra.iter().map(|e| e.0[1]).max().unwrap_or(0);
        return Some(Tree { kind, height, extra, ..Tree::default() });
    }
    let (base, a, b) = heights(kind);
    let h = base + rng.range(0, a + 1) + rng.range(0, b + 1);
    // La hauteur du houppier et son rayon, tires avant tout le reste.
    let crown = match kind {
        HINOKI | MARSH_HINOKI | SHIRAKABA | TALL_SHIRAKABA | KUSU => 3,
        GREAT_HINOKI => 4,
        SUGI => (h - uni(rng, 1, 2)).max(4),
        SLIM_SUGI => uni(rng, 3, 4),
        GIANT_SUGI => uni(rng, 13, 17),
        GIANT_SLIM_SUGI => uni(rng, 3, 7),
        GIANT_KUSU | KUSU_BUSH | HIRUGI | TALL_HIRUGI | SATSUKI => 2,
        MATSU => 0,
        KEYAKI | YANAGI => 4,
        SAKURA => 5,
        _ => uni(rng, 5, 6),
    };
    let radius = match kind {
        MARSH_HINOKI | HIRUGI | TALL_HIRUGI | SATSUKI => 3,
        SUGI => uni(rng, 2, 3),
        // Le houppier du sugi elance s'elargit avec la longueur du fut nu.
        SLIM_SUGI => 1 + rng.range(0, (h - crown + 1).max(1)),
        GIANT_SUGI | GIANT_SLIM_SUGI | KEYAKI | YANAGI => 0,
        SAKURA => 4,
        // Le kaede : 5 ou 6 le plus souvent, 7 ou 8 une fois sur six.
        KAEDE | KAEDE_ORANGE | KAEDE_GOLD => [5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 7, 8][rng.range(0, 12) as usize],
        _ => 2,
    };
    // Le hirugi se dresse sur ses racines, a quelques cases du sol (RootPlacer.getTrunkOrigin).
    let lift = match kind {
        HIRUGI => uni(rng, 1, 3),
        TALL_HIRUGI => uni(rng, 3, 7),
        _ => 0,
    };
    if y0 < 1 || y0 + lift + h + 1 > world_top {
        return None;
    }
    let mut w = Work { at, set: HashMap::new(), roots: HashMap::new(), tree: Tree { kind, ..Tree::default() }, y0 };
    // La place : a chaque hauteur, un carre libre autour du tronc. Un obstacle rabaisse l'arbre sous lui, ce que
    // seul le grand hinoki accepte (jusqu'a 4 de haut).
    let mut clipped = h;
    'check: for y in 0..=h + 1 {
        let r = room(kind, h, y);
        for dx in -r..=r {
            for dz in -r..=r {
                if !w.free([dx, lift + y, dz]) {
                    clipped = y - 2;
                    break 'check;
                }
            }
        }
    }
    if clipped < h && !(kind == GREAT_HINOKI && clipped >= 4) {
        return None;
    }
    let h = clipped;
    w.tree.height = h;
    // Ses racines, avant son tronc (TreeFeature.doPlace) : sans elles, pas d'arbre.
    if lift > 0 {
        for (p, b) in crate::hirugi::roots(rng, lift, at)? {
            w.roots.insert(p, b);
            w.tree.extra.push((p, b, 0));
        }
    }
    let knots = match kind {
        GREAT_HINOKI => w.fancy(rng, h),
        GIANT_SUGI | GIANT_SLIM_SUGI => w.giant(h),
        GIANT_KUSU => w.giant_kusu(rng, h),
        MATSU => w.forking(rng, h),
        KEYAKI | YANAGI => w.broad(rng, h),
        HIRUGI => w.branching(rng, h, 4, lift),
        TALL_HIRUGI => w.branching(rng, h, 6, lift),
        SAKURA => w.cherry(rng, h),
        KAEDE | KAEDE_ORANGE | KAEDE_GOLD => w.poplar(rng, h),
        SATSUKI => w.bending(rng, h),
        _ => w.straight(h),
    };
    for k in knots {
        match kind {
            HINOKI | MARSH_HINOKI | SHIRAKABA | TALL_SHIRAKABA | KUSU => w.blob(rng, k, radius, 0, crown),
            GREAT_HINOKI => w.round(rng, k, radius, 4, crown),
            SUGI => {
                let offset = uni(rng, 0, 2);
                w.tiers(rng, k, radius, offset, crown)
            }
            SLIM_SUGI => w.cone(rng, k, radius, 1, crown),
            GIANT_SUGI | GIANT_SLIM_SUGI => w.spire(rng, k, radius, 0, crown),
            GIANT_KUSU => w.discs(rng, k, radius, 0, crown),
            KUSU_BUSH => w.bush(rng, k, radius, 1, crown),
            MATSU => w.flat(rng, k, radius, 0),
            KEYAKI | YANAGI => w.canopy(rng, k, radius, 0),
            HIRUGI | TALL_HIRUGI => w.spread(rng, k, radius, crown, 70),
            SATSUKI => w.spread(rng, k, radius, crown, 50),
            SAKURA => w.dome(rng, k, radius, 0, crown),
            _ => w.rhombus(rng, k, radius, 0, crown),
        }
    }
    Some(w.tree)
}

/// L'arbre que donne une pousse (TreeGrower) : `essence` de la pousse, `four` si quatre pousses pareilles se
/// touchent en carre. None : cette pousse ne grandit pas ainsi (le keyaki et le yanagi ne poussent qu'a quatre).
pub fn grown(essence: woods::Essence, four: bool, rng: &mut Rng) -> Option<Forme> {
    if essence >= woods::PREMIERE {
        return crate::usa::arbres::pousse(essence, four, rng);
    }
    Some(match (essence, four) {
        (woods::SUGI, true) => [GIANT_SUGI, GIANT_SLIM_SUGI][rng.range(0, 2) as usize],
        (woods::KUSU, true) => GIANT_KUSU,
        (woods::KEYAKI, true) => KEYAKI,
        (woods::YANAGI, true) => YANAGI,
        (woods::KEYAKI | woods::YANAGI, false) => return None,
        // Un hinoki sur dix devient un grand hinoki.
        (woods::HINOKI, _) => {
            if rng.range(0, 10) == 0 {
                GREAT_HINOKI
            } else {
                HINOKI
            }
        }
        (woods::SUGI, _) => SUGI,
        (woods::SHIRAKABA, _) => SHIRAKABA,
        (woods::KUSU, _) => KUSU,
        (woods::MATSU, _) => MATSU,
        // Le hirugi : grand 85 fois sur 100.
        (woods::HIRUGI, _) => {
            if rng.f() < 0.85 {
                TALL_HIRUGI
            } else {
                HIRUGI
            }
        }
        (woods::SAKURA, _) => SAKURA,
        // Le kaede : rouge, orange ou dore, a chances egales.
        _ => [KAEDE, KAEDE_ORANGE, KAEDE_GOLD][rng.range(0, 3) as usize],
    })
}

/// L'humus fuyodo au pied d'un sugi geant (AlterGroundDecorator) : autour de chaque buche du bas, quatre ronds de
/// cinq sur cinq sans leurs coins, et cinq essais d'un rond de plus sur le pourtour d'un carre de huit. Dans chaque
/// colonne d'un rond, de deux cases au-dessus a trois au-dessous, la premiere terre (`dirt`) le recoit, sauf si un
/// bloc qui n'est pas de l'air l'arrete sous la buche. Rend les cases, depuis le pied.
pub fn podzol(tree: &Tree, rng: &mut Rng, dirt: &dyn Fn([i32; 3]) -> bool, air: &dyn Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    let Some(low) = tree.logs.iter().map(|l| l.0[1]).min() else { return out };
    let circle = |o: [i32; 3], out: &mut Vec<[i32; 3]>| {
        for dx in -2..=2i32 {
            for dz in -2..=2i32 {
                if dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                for y in (-3..=2).rev() {
                    let q = [o[0] + dx, o[1] + y, o[2] + dz];
                    if dirt(q) {
                        if !out.contains(&q) {
                            out.push(q);
                        }
                        break;
                    }
                    if !air(q) && y < 0 {
                        break;
                    }
                }
            }
        }
    };
    for (p, _) in tree.logs.iter().filter(|l| l.0[1] == low) {
        for (dx, dz) in [(-1, -1), (2, -1), (-1, 2), (2, 2)] {
            circle([p[0] + dx, p[1], p[2] + dz], &mut out);
        }
        for _ in 0..5 {
            let k = rng.range(0, 64);
            let (x, z) = (k % 8, k / 8);
            if x == 0 || x == 7 || z == 0 || z == 7 {
                circle([p[0] - 3 + x, p[1], p[2] - 3 + z], &mut out);
            }
        }
    }
    out
}

/// Les arbres qui poussent a quatre pousses : leurs essences.
pub fn grows_by_four(essence: woods::Essence) -> bool {
    crate::usa::arbres::par_quatre(essence)
        || matches!(essence, woods::SUGI | woods::KUSU | woods::KEYAKI | woods::YANAGI)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un arbre pousse sur un sol plat, a l'air libre (le houppier d'un geant descend jusqu'au sol, pas dessous). Le
    /// hirugi, dont les racines n'atteignent pas toujours le sol, essaie d'autres graines.
    fn open(kind: Forme, seed: u64) -> Tree {
        let flat = |p: [i32; 3]| if p[1] < 0 { Cell::Hard } else { Cell::Air };
        let tries = if matches!(kind, HIRUGI | TALL_HIRUGI) { 20 } else { 1 };
        (0..tries).find_map(|k| build(kind, &mut Rng::new(seed + 100_000 * k), 100, 384, &flat)).unwrap_or_else(|| panic!("l'arbre {kind} ne pousse pas en plein air"))
    }

    fn span(t: &Tree) -> (i32, i32, i32) {
        let all = || t.logs.iter().map(|l| l.0).chain(t.leaves.iter().copied());
        let wide = all().map(|p| p[0].abs().max(p[2].abs())).max().unwrap_or(0);
        (wide, all().map(|p| p[1]).min().unwrap_or(0), all().map(|p| p[1]).max().unwrap_or(0))
    }

    /// Chaque arbre pousse en plein air, tient dans sa portee, et ne pose jamais deux blocs dans la meme case.
    #[test]
    fn every_tree_grows_in_the_open() {
        for kind in 0..KINDS {
            for seed in 0..200u64 {
                let t = open(kind, seed * 7 + kind as u64);
                let (width, low, _) = span(&t);
                assert!(width <= reach(kind), "arbre {kind} graine {seed} : {width} cases de large pour une portee de {}", reach(kind));
                assert!(low >= 0, "arbre {kind} : rien sous le pied");
                assert!(!t.logs.is_empty() && !t.leaves.is_empty(), "arbre {kind} graine {seed} : un tronc et un feuillage");
                let mut seen = std::collections::HashSet::new();
                for p in t.logs.iter().map(|l| l.0).chain(t.leaves.iter().copied()) {
                    assert!(seen.insert(p), "arbre {kind} graine {seed} : deux blocs en {p:?}");
                }
                // Le hirugi ne change pas le sol sous lui (ses racines s'en chargeront).
                let soil = if wide(kind) { 4 } else if matches!(kind, HIRUGI | TALL_HIRUGI) { 0 } else { 1 };
                assert_eq!(t.soil.len(), soil, "arbre {kind}");
                // Une buche au pied ; le hirugi, lui, se dresse sur une racine.
                let foot = if matches!(kind, HIRUGI | TALL_HIRUGI) { t.extra.iter().any(|x| x.0[0] == 0 && x.0[2] == 0 && x.1 == crate::blocks::HIRUGI_NE) } else { t.logs.iter().any(|l| l.0 == [0, 0, 0]) };
                assert!(foot, "arbre {kind} : une buche au pied");
                // Le grand hirugi porte son feuillage haut : son tronc part de trois a sept cases du sol, et son
                // feuillage ne descend qu'une case plus bas. (Un tout petit grand hinoki, lui, est une boule de
                // feuillage posee par terre.)
                let low = if kind == TALL_HIRUGI { 2 } else { 0 };
                assert!(t.leaves.iter().all(|p| p[1] >= low), "arbre {kind} : un feuillage trop bas");
            }
        }
    }

    /// L'humus fuyodo couvre la terre autour du pied des sugi geants, et sous lui ; rien sous la pierre.
    #[test]
    fn giant_sugi_spread_humus_at_their_foot() {
        let t = open(GIANT_SUGI, 5);
        let out = podzol(&t, &mut Rng::new(3), &|p| p[1] == -1, &|p| p[1] >= 0);
        assert!(out.len() >= 30 && out.iter().all(|p| p[1] == -1), "{}", out.len());
        assert!([[0, -1, 0], [1, -1, 1], [-3, -1, 0], [4, -1, 1]].iter().all(|p| out.contains(p)));
        assert!(out.iter().all(|p| p[0].abs().max(p[2].abs()) <= 7));
        // Sur une pente, la premiere terre de la colonne, jusqu'a trois cases plus bas.
        let low = podzol(&t, &mut Rng::new(3), &|p| p[1] == -3, &|p| p[1] >= -2);
        assert!(!low.is_empty() && low.iter().all(|p| p[1] == -3));
        assert!(podzol(&t, &mut Rng::new(3), &|p| p[1] == -4, &|p| p[1] >= 0).is_empty());
    }

    /// Les hauteurs de Minecraft : le hinoki de 4 a 6 buches, le shirakaba de 5 a 7, le sugi de 5 a 8...
    #[test]
    fn heights_follow_minecraft() {
        let range = |kind: Forme| {
            let hs: Vec<i32> = (0..400u64).map(|s| open(kind, s).height).collect();
            (*hs.iter().min().unwrap(), *hs.iter().max().unwrap())
        };
        assert_eq!(range(HINOKI), (4, 6));
        assert_eq!(range(MARSH_HINOKI), (5, 8));
        assert_eq!(range(SHIRAKABA), (5, 7));
        assert_eq!(range(TALL_SHIRAKABA), (5, 13));
        assert_eq!(range(SUGI), (5, 8));
        assert_eq!(range(SLIM_SUGI), (6, 10));
        assert_eq!(range(GIANT_SUGI), (13, 29));
        assert_eq!(range(KUSU), (4, 12));
        assert_eq!(range(GIANT_KUSU), (10, 31));
        assert_eq!(range(MATSU), (5, 9));
        assert_eq!(range(KEYAKI), (6, 9));
        assert_eq!(range(SAKURA), (7, 8));
        assert_eq!(range(KAEDE), (7, 11));
        assert_eq!(range(HIRUGI), (2, 7));
        assert_eq!(range(TALL_HIRUGI), (4, 14));
        assert_eq!(range(GREAT_HINOKI), (3, 14));
    }

    /// Le hinoki : un fut droit de la hauteur tiree, quatre rangees de feuillage (deux etroites sur deux larges),
    /// la plus haute juste au-dessus de la derniere buche.
    #[test]
    fn the_hinoki_is_a_trunk_under_a_ball() {
        for seed in 0..50 {
            let t = open(HINOKI, seed);
            let h = t.height;
            assert_eq!(t.logs, (0..h).map(|y| ([0, y, 0], 0)).collect::<Vec<_>>());
            let at = |y: i32| t.leaves.iter().filter(|p| p[1] == y).count();
            // En haut : une croix (les coins toujours rognes) ; dessous : neuf moins le tronc, moins des coins.
            assert_eq!(at(h), 5);
            assert!((4..=8).contains(&at(h - 1)), "{}", at(h - 1));
            assert!((20..=24).contains(&at(h - 2)) && (20..=24).contains(&at(h - 3)));
            assert_eq!((at(h + 1), at(h - 4)), (0, 0));
            assert_eq!((t.log(), t.leaf()), (crate::blocks::LOG, woods::leaves(woods::HINOKI)));
        }
    }

    /// Les geants ont quatre buches de front ; le sugi geant porte son houppier sur 13 a 17 de haut.
    #[test]
    fn giants_stand_on_four_logs() {
        for kind in [GIANT_SUGI, GIANT_SLIM_SUGI, GIANT_KUSU, KEYAKI, YANAGI] {
            let t = open(kind, 3);
            for p in [[0, 0, 0], [1, 0, 0], [0, 0, 1], [1, 0, 1]] {
                assert!(t.logs.iter().any(|l| l.0 == p), "arbre {kind} : buche en {p:?}");
            }
            assert_eq!(t.soil, vec![[0, -1, 0], [1, -1, 0], [0, -1, 1], [1, -1, 1]]);
        }
        let t = open(GIANT_SUGI, 5);
        let low = t.leaves.iter().map(|p| p[1]).min().unwrap();
        assert!((13..=17).contains(&(t.height - low)), "houppier de {} de haut", t.height - low);
        // Le sugi elance geant garde son fut nu : le houppier ne descend que de 3 a 7.
        let t = open(GIANT_SLIM_SUGI, 5);
        let low = t.leaves.iter().map(|p| p[1]).min().unwrap();
        assert!((3..=7).contains(&(t.height - low)));
    }

    /// Le sakura couche ses branches ; le kaede couche des buches contre son tronc et dans son houppier.
    #[test]
    fn branches_lie_along_their_way() {
        let lying = |t: &Tree| t.logs.iter().filter(|l| l.1 != 0).count();
        assert!((0..40).all(|s| lying(&open(SAKURA, s)) >= 1), "une branche couchee au moins");
        assert!((0..40).all(|s| lying(&open(KAEDE, s)) >= 1));
        assert!((0..40).all(|s| lying(&open(HINOKI, s)) == 0 && lying(&open(SUGI, s)) == 0));
        // Les buches couchees du sakura suivent la direction de la branche : toutes sur le meme axe.
        for s in 0..40 {
            let t = open(SAKURA, s);
            let axes: std::collections::HashSet<u8> = t.logs.iter().filter(|l| l.1 != 0).map(|l| l.1).collect();
            assert_eq!(axes.len(), 1, "graine {s}");
        }
        // Les trois kaede ne different que par leur feuillage.
        assert_eq!((open(KAEDE, 1).leaf(), open(KAEDE_ORANGE, 1).leaf(), open(KAEDE_GOLD, 1).leaf()), (crate::blocks::MAPLE_LEAVES, woods::KAEDE_ORANGE, woods::KAEDE_GOLD));
        assert_eq!(open(KUSU_BUSH, 1).leaf(), woods::leaves(woods::HINOKI));
        assert_eq!(open(KUSU_BUSH, 1).log(), woods::log(woods::KUSU));
    }

    /// Un plafond arrete l'arbre : il ne pousse pas ; le grand hinoki, lui, se contente de moins (4 au moins).
    #[test]
    fn a_ceiling_stops_the_tree() {
        let roof = |top: i32| move |p: [i32; 3]| if p[1] >= top { Cell::Hard } else { Cell::Air };
        // Sous un plafond a 4 cases, pas de hinoki (il lui faut sa hauteur plus une case).
        assert!((0..50).all(|s| build(HINOKI, &mut Rng::new(s), 100, 384, &roof(4)).is_none()));
        assert!((0..50).all(|s| build(HINOKI, &mut Rng::new(s), 100, 384, &roof(8)).is_some()));
        // Le grand hinoki rabaisse sa hauteur sous l'obstacle (deux cases de marge), 4 au moins.
        let low: Vec<i32> = (0..200).filter_map(|s| build(GREAT_HINOKI, &mut Rng::new(s), 100, 384, &roof(9))).map(|t| t.height).collect();
        assert!(!low.is_empty() && low.iter().all(|h| (3..=7).contains(h)), "{low:?}");
        assert!((0..100).all(|s| build(GREAT_HINOKI, &mut Rng::new(s), 100, 384, &roof(5)).is_none_or(|t| t.height == 3)));
        // Un mur contre le tronc gene les arbres qui demandent de la place en haut, pas le pied.
        let wall = |p: [i32; 3]| if p[0] == 1 && p[1] >= 2 { Cell::Hard } else { Cell::Air };
        assert!((0..50).all(|s| build(HINOKI, &mut Rng::new(s), 100, 384, &wall).is_none()));
        let low_wall = |p: [i32; 3]| if p[0] == 1 && p[1] == 0 { Cell::Hard } else { Cell::Air };
        assert!((0..50).all(|s| build(HINOKI, &mut Rng::new(s), 100, 384, &low_wall).is_some()));
        // Le haut du monde arrete tout.
        assert!(build(HINOKI, &mut Rng::new(1), 380, 384, &|_| Cell::Air).is_none());
        // Un feuillage ne remplace ni l'eau ni un feuillage pose a la main ; un tronc, si.
        let t = build(HINOKI, &mut Rng::new(1), 100, 384, &|p| if p[1] >= 1 { Cell::Water } else { Cell::Air }).unwrap();
        assert!(t.leaves.is_empty() && t.logs.len() as i32 == t.height);
        let t = build(HINOKI, &mut Rng::new(1), 100, 384, &|_| Cell::Kept).unwrap();
        assert!(t.leaves.is_empty() && t.logs.len() as i32 == t.height);
    }

    /// Le nid de mitsubachi : contre le tronc, sous le feuillage, jamais au nord, de l'air devant lui.
    #[test]
    fn a_nest_hangs_under_the_leaves() {
        for seed in 0..60 {
            let t = open(HINOKI, seed);
            let own: std::collections::HashSet<[i32; 3]> = t.logs.iter().map(|l| l.0).chain(t.leaves.iter().copied()).collect();
            let found = nest(&t, &mut Rng::new(seed), &|q| !own.contains(&q));
            // Le hinoki porte son feuillage a trois cases sous son sommet : le nid est juste dessous. Sur un
            // hinoki de quatre buches, le feuillage descend trop bas : pas de place pour un nid.
            if t.height == 4 {
                assert_eq!(found, None);
                continue;
            }
            let p = found.expect("un nid");
            assert_eq!(p[1], t.height - 4);
            assert!([[1, 0], [-1, 0], [0, 1]].contains(&[p[0], p[2]]), "{p:?}");
        }
        // Sans air devant lui, pas de nid.
        let t = open(HINOKI, 1);
        assert_eq!(nest(&t, &mut Rng::new(1), &|_| false), None);
        assert!(bees(SAKURA) && bees(SHIRAKABA) && !bees(SUGI) && !bees(KEYAKI));
        assert!((0..KINDS).all(|k| crown(k) <= WIDEST_CROWN && crown(k) <= reach(k)));
    }

    /// Les pousses : seules ou a quatre.
    #[test]
    fn saplings_grow_alone_or_by_four() {
        let mut rng = Rng::new(9);
        assert_eq!(grown(woods::KEYAKI, false, &mut rng), None);
        assert_eq!(grown(woods::YANAGI, false, &mut rng), None);
        assert_eq!(grown(woods::KEYAKI, true, &mut rng), Some(KEYAKI));
        assert_eq!(grown(woods::KUSU, true, &mut rng), Some(GIANT_KUSU));
        assert_eq!(grown(woods::SAKURA, false, &mut rng), Some(SAKURA));
        let many: Vec<Forme> = (0..300).filter_map(|_| grown(woods::HINOKI, false, &mut rng)).collect();
        let great = many.iter().filter(|k| **k == GREAT_HINOKI).count();
        assert!((10..=60).contains(&great), "{great} grands hinoki sur 300");
        let giants: std::collections::HashSet<Forme> = (0..50).filter_map(|_| grown(woods::SUGI, true, &mut rng)).collect();
        assert_eq!(giants.len(), 2);
        let colors: std::collections::HashSet<Forme> = (0..60).filter_map(|_| grown(woods::KAEDE, false, &mut rng)).collect();
        assert_eq!(colors.len(), 3);
        assert!(grows_by_four(woods::SUGI) && !grows_by_four(woods::HINOKI));
        // Chaque essence a son arbre, du bon bois.
        for e in 0..woods::COUNT {
            let kind = grown(e, true, &mut rng).or_else(|| grown(e, false, &mut rng)).unwrap();
            assert_eq!(essence(kind), e);
        }
    }

    /// D6f : l'arbre-satsuki plie d'un cote, couche une ou deux buches au sommet, porte un feuillage epars de
    /// satsuki dont un sur quatre en fleurs, sur sa terre nebari.
    #[test]
    fn jungle_kusu_carry_cocoa_pods_low_on_their_trunk() {
        let (mut with, mut count, mut ages) = (0, 0, [0; 3]);
        for seed in 0..400 {
            let t = open(KUSU, seed);
            let found = pods(&t, &mut Rng::new(seed * 7 + 1), false, &|_| true);
            assert!(pods(&t, &mut Rng::new(seed * 7 + 1), true, &|_| true).is_empty());
            with += !found.is_empty() as i32;
            for (q, m) in &found {
                // Contre une buche du bas, tournee vers elle.
                let d = crate::signal::DIRS4[crate::kakao::dir(*m) as usize];
                assert!(q[1] <= 2 && t.logs.iter().any(|l| l.0 == [q[0] + d[0], q[1], q[2] + d[2]]), "{q:?} {m}");
                ages[crate::kakao::age(*m) as usize] += 1;
                count += 1;
            }
        }
        // Un kusu sur cinq, et alors trois buches de quatre cotes a une chance sur quatre : trois cabosses en moyenne.
        assert!((50..110).contains(&with) && count > with * 2 && ages.iter().all(|a| *a > count / 5), "{with} {count} {ages:?}");
        assert!(pods_of_other_trees_are_none());
    }

    fn pods_of_other_trees_are_none() -> bool {
        (0..20).all(|s| pods(&open(HINOKI, s), &mut Rng::new(3), false, &|_| true).is_empty())
    }

    #[test]
    fn the_satsuki_tree_bends_and_blooms() {
        let (mut all, mut blooming) = (0, 0);
        for seed in 1..60 {
            let t = open(SATSUKI, seed);
            assert_eq!((t.log(), t.soil.clone(), t.soil_block()), (crate::blocks::LOG, vec![[0, -1, 0]], crate::blocks::NE_TSUCHI));
            let h = t.height;
            assert!((4..=6).contains(&h));
            // Le fut, puis deux ou trois buches au-dessus de lui, qui s'en vont du meme cote.
            assert!(matches!(t.logs.len() as i32 - h, 2 | 3), "{} buches pour {h}", t.logs.len());
            let top: Vec<_> = t.logs.iter().filter(|l| l.0[1] == h).collect();
            let side = |p: [i32; 3]| p[0].abs() + p[2].abs();
            assert!(top.iter().all(|l| l.1 == 0) && top.iter().map(|l| side(l.0)).max().unwrap() >= 2);
            assert!((1..=2).contains(&side(t.logs.iter().find(|l| l.0[1] == h - 1).unwrap().0)));
            assert!(t.logs.iter().filter(|l| l.0[1] < h - 2).all(|l| side(l.0) == 0));
            let (wide, low, _) = span(&t);
            assert!(wide <= reach(SATSUKI) && low >= 0, "{wide} {low}");
            assert!(t.leaves.len() > 20);
            for p in &t.leaves {
                all += 1;
                blooming += (t.leaf_at([p[0] + 40 * seed as i32, p[1] + 64, p[2]]) == woods::SATSUKI_HANA_LEAVES) as i32;
            }
        }
        assert!(blooming * 5 > all && blooming * 3 < all, "{blooming} sur {all}");
        // Le sol change toujours, la terre et la mousse comprises ; pas le socle.
        let t = open(SATSUKI, 1);
        assert!(t.turns_soil(crate::blocks::DIRT) && t.turns_soil(crate::blocks::MOSS) && !t.turns_soil(crate::blocks::BEDROCK));
        assert!(!open(HINOKI, 1).turns_soil(crate::blocks::MOSS));
    }
}
