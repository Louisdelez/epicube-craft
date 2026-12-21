//! Les arbres : la pousse qui devient un arbre (TreeGrower), et le feuillage qui tombe loin de tout tronc
//! (LeavesBlock). La forme de chaque arbre vient de `shared::trees`, la meme que celle du monde qui se genere.
use super::*;
use shared::blocks::*;
use shared::trees::{self, Cell};
use shared::woods;

/// Ce qu'un arbre trouve dans une case du monde (voir `trees::Cell`) : il remplace l'air, les herbes, les fleurs
/// et les feuillages venus d'un arbre ; son tronc traverse aussi l'eau et les feuillages poses a la main.
pub(crate) fn cell(b: B, m: u8) -> Cell {
    if b == AIR {
        Cell::Air
    } else if woods::is_leaves(b) && m & woods::LEAF_WILD != 0 {
        Cell::Leaves
    } else if foliage(b) {
        Cell::Kept
    } else if woods::is_log(b) {
        Cell::Log
    } else if matches!(b, DORO | DORO_NE) {
        Cell::Mud
    } else if matches!(b, HIRUGI_NE | MOSS_CARPET | HIRUGI_TSURI | SNOW_LAYER) {
        Cell::Roots
    } else if b == WATER && !is_kelp(b, m) {
        Cell::Water
    } else if matches!(b, TALLGRASS | HIGENE) || shared::flowers::any(b) || (shared::kusa::any(b) && b != HOTARUBUKURO) || matches!(shared::apport::genre(b), Some(shared::apport::Genre::Plante | shared::apport::Genre::Haute | shared::apport::Genre::Seche | shared::apport::Genre::Pendante)) {
        Cell::Soft
    } else {
        Cell::Hard
    }
}

impl Server {
    /// Transforme une pousse en arbre s'il y a la place (TreeGrower.growTree). Quatre pousses pareilles en carre
    /// donnent un geant, pour les essences qui en ont un ; le keyaki et le yanagi ne poussent qu'ainsi. Une pousse
    /// seule donne l'arbre de son essence, avec un nid de mitsubachi une fois sur vingt s'il y a des fleurs tout
    /// pres. Rend vrai si l'arbre a pousse ; sinon les pousses restent.
    pub(crate) fn grow_tree(&mut self, p: [i32; 3]) -> bool {
        let Some((sapling, _)) = self.world.get(p) else { return false };
        let Some(essence) = woods::sapling_of(sapling) else { return false };
        // Le carre de quatre pousses dont celle-ci est un coin, repere par son coin nord-ouest.
        let square = |o: [i32; 3]| [o, [o[0] + 1, o[1], o[2]], [o[0], o[1], o[2] + 1], [o[0] + 1, o[1], o[2] + 1]];
        let four = if trees::grows_by_four(essence) {
            [[0, 0], [0, -1], [-1, 0], [-1, -1]].into_iter().map(|d| [p[0] + d[0], p[1], p[2] + d[1]]).find(|o| square(*o).iter().all(|q| self.world.get(*q).is_some_and(|x| x.0 == sapling)))
        } else {
            None
        };
        let Some(kind) = trees::grown(essence, four.is_some(), &mut self.rng) else { return false };
        // Des fleurs a deux cases autour de la pousse, une au-dessus ou au-dessous (TreeGrower.hasFlowers) ?
        let flowers = four.is_none()
            && trees::bees(kind)
            && (-2..=2).any(|dx| (-2..=2).any(|dz| (-1..=1).any(|dy| self.world.get([p[0] + dx, p[1] + dy, p[2] + dz]).is_some_and(|x| shared::flowers::bee_food(x.0)))));
        let origin = four.unwrap_or(p);
        let own: Vec<[i32; 3]> = if four.is_some() { square(origin).to_vec() } else { vec![p] };
        self.plant_tree(origin, kind, &own, flowers)
    }

    /// Fait pousser l'arbre `kind` au pied `origin` (les cases `own`, des pousses, lui cedent la place) ; `flowers` :
    /// des fleurs pres de la pousse (un nid d'abeilles possible). Aussi pour `/batir arbre` (G12).
    pub(crate) fn plant_tree(&mut self, origin: [i32; 3], kind: trees::Forme, own: &[[i32; 3]], flowers: bool) -> bool {
        let essence = trees::essence(kind);
        let place = |q: [i32; 3]| [origin[0] + q[0], origin[1] + q[1], origin[2] + q[2]];
        let world = &self.world;
        // Les pousses cedent la place a l'arbre ; un chunk qui n'est pas charge l'arrete.
        let at = |q: [i32; 3]| {
            let w = place(q);
            if own.contains(&w) {
                return Cell::Air;
            }
            world.get(w).map_or(Cell::Hard, |(b, m)| cell(b, m))
        };
        let Some(tree) = trees::build(kind, &mut self.rng, origin[1], self.world.plafond(), &at) else { return false };
        for q in own {
            self.world.set(*q, AIR, 0);
        }
        // Sous le tronc, le sol devient de la terre (l'herbe, la terre labouree).
        for s in &tree.soil {
            let w = place(*s);
            if self.world.get(w).is_some_and(|(b, _)| tree.turns_soil(b)) {
                self.world.set(w, tree.soil_block(), 0);
            }
        }
        for q in &tree.leaves {
            self.set_tree_block(place(*q), tree.leaf_at(place(*q)), woods::LEAF_WILD);
        }
        for (q, axis) in &tree.logs {
            self.set_tree_block(place(*q), tree.log(), *axis);
        }
        // Le nid, contre le tronc, tourne vers le sud, avec deux ou trois mitsubachi.
        if flowers && self.rng.f() < 0.05 {
            let world = &self.world;
            let spot = trees::nest(&tree, &mut self.rng, &|q| world.get(place(q)).is_some_and(|x| x.0 == AIR));
            if let Some(w) = spot.map(place) {
                self.world.set(w, BEE_NEST, 2);
                let n = 2 + self.rng.range(0, 2) as usize;
                let bees = (0..n).map(|k| crate::mobs::abeilles::Occupant { nectar: false, ticks: 300 * k as u32, min: 600, hp: shared::mobs::max_hp(shared::mobs::BEE) }).collect();
                self.world.hives.insert(w, bees);
            }
        }
        // Les racines du hirugi, boueuses dans la boue, et leurs tapis de mousse.
        for (q, b, m) in &tree.extra {
            self.set_tree_block(place(*q), *b, *m);
        }
        // Ses lianes tsuta (le kusu geant et le hirugi ; pas le kusu ne d'une pousse seule).
        let world = &self.world;
        let vines = trees::vines(&tree, &mut self.rng, true, &|q| world.get(place(q)).is_some_and(|x| x.0 == AIR));
        for (q, face) in vines {
            self.world.set(place(q), TSUTA, face);
        }
        // Ses saru-no-koshikake (le kaede).
        let world = &self.world;
        let logs: Vec<[i32; 3]> = tree.logs.iter().map(|l| l.0).collect();
        let shelves = shared::saru::shelves(kind, &logs, &mut self.rng, &|q| world.get(place(q)).is_some_and(|x| x.0 == AIR));
        for (q, m) in shelves {
            self.world.set(place(q), SARU, m);
        }
        // L'humus fuyodo au pied des sugi geants.
        if matches!(kind, trees::GIANT_SUGI | trees::GIANT_SLIM_SUGI) {
            let world = &self.world;
            let dirt = |q: [i32; 3]| world.get(place(q)).is_some_and(|x| is_dirt(x.0));
            let air = |q: [i32; 3]| world.get(place(q)).is_some_and(|x| x.0 == AIR);
            for q in trees::podzol(&tree, &mut self.rng, &dirt, &air) {
                self.world.set(place(q), FUYODO, 0);
            }
        }
        // Ses pousses pendues, apres ses lianes.
        if essence == woods::HIRUGI {
            let world = &self.world;
            let hanging = shared::hirugi::hanging(&tree.leaves, &mut self.rng, &|q| world.get(place(q)).is_some_and(|x| x.0 == AIR));
            for (q, age) in hanging {
                self.world.set(place(q), HIRUGI_TSURI, age);
            }
        }
        true
    }

    /// Le champignon en `p` devient un champignon geant (MushroomBlock.growMushroom) : sur la terre, s'il a la place ;
    /// sinon il reste tel quel. Rend vrai s'il a pousse.
    pub(crate) fn grow_mushroom(&mut self, p: [i32; 3], b: B) -> bool {
        let Some(red) = shared::kinoko::huge_of(b) else { return false };
        if !self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(g, _)| shared::kinoko::ground(g)) {
            return false;
        }
        let world = &self.world;
        let place = |q: [i32; 3]| [p[0] + q[0], p[1] + q[1], p[2] + q[2]];
        let at = |q: [i32; 3]| if q == [0, 0, 0] { Cell::Air } else { world.get(place(q)).map_or(Cell::Hard, |(b, m)| cell(b, m)) };
        let Some(blocks) = shared::kinoko::huge(red, &mut self.rng, p[1], self.world.plafond(), &at) else { return false };
        self.world.set(p, AIR, 0);
        for (q, nb, m) in blocks {
            self.set_tree_block(place(q), nb, m);
        }
        true
    }

    /// Le satsuki en `p` devient un arbre-satsuki (AzaleaBlock.performBonemeal, AzaleaTreeGrower) s'il a la place ;
    /// sinon il reste. Rend vrai s'il a pousse.
    pub(crate) fn grow_satsuki(&mut self, p: [i32; 3]) -> bool {
        let world = &self.world;
        let place = |q: [i32; 3]| [p[0] + q[0], p[1] + q[1], p[2] + q[2]];
        let at = |q: [i32; 3]| if q == [0, 0, 0] { Cell::Air } else { world.get(place(q)).map_or(Cell::Hard, |(b, m)| cell(b, m)) };
        let Some(tree) = trees::build(trees::SATSUKI, &mut self.rng, p[1], self.world.plafond(), &at) else { return false };
        self.world.set(p, AIR, 0);
        for s in &tree.soil {
            let w = place(*s);
            if self.world.get(w).is_some_and(|(b, _)| tree.turns_soil(b)) {
                self.world.set(w, tree.soil_block(), 0);
            }
        }
        for q in &tree.leaves {
            self.set_tree_block(place(*q), tree.leaf_at(place(*q)), woods::LEAF_WILD);
        }
        for (q, axis) in &tree.logs {
            self.set_tree_block(place(*q), tree.log(), *axis);
        }
        true
    }

    /// Pose un bloc d'arbre. Une grande fleur dont une moitie cede la place perd l'autre.
    fn set_tree_block(&mut self, w: [i32; 3], b: B, m: u8) {
        if let Some((old, om)) = self.world.get(w).filter(|x| shared::kusa::double(x.0)) {
            let other = [w[0], w[1] + if om & shared::flowers::UPPER != 0 { -1 } else { 1 }, w[2]];
            if self.world.get(other).is_some_and(|x| x.0 == old) {
                self.world.set(other, AIR, 0);
            }
        }
        self.world.set(w, b, m);
    }

    /// Un feuillage tient-il encore a un tronc ? De feuille en feuille, a six cases au plus (la `distance` de
    /// LeavesBlock : a 7, il tombe). Pres d'un chunk qui n'est pas charge, on ne sait pas : il reste.
    pub(crate) fn leaf_holds(&self, p: [i32; 3]) -> bool {
        const R: i32 = woods::LEAF_REACH as i32;
        const SIDE: usize = 2 * woods::LEAF_REACH as usize + 1;
        let mut seen = [false; SIDE * SIDE * SIDE];
        let slot = |q: [i32; 3]| ((q[0] - p[0] + R) as usize * SIDE + (q[1] - p[1] + R) as usize) * SIDE + (q[2] - p[2] + R) as usize;
        seen[slot(p)] = true;
        let mut ring = vec![p];
        for _ in 0..R {
            let mut next = Vec::new();
            for q in ring {
                for d in shared::signal::DIRS6 {
                    let n = [q[0] + d[0], q[1] + d[1], q[2] + d[2]];
                    let Some((b, _)) = self.world.get(n) else { return true };
                    if woods::is_log(b) {
                        return true;
                    }
                    if woods::is_leaves(b) && !seen[slot(n)] {
                        seen[slot(n)] = true;
                        next.push(n);
                    }
                }
            }
            if next.is_empty() {
                return false;
            }
            ring = next;
        }
        false
    }

    /// La hache ecorce d'un clic droit un tronc ou un bois (le `block_transformer` de la hache de Minecraft) : il
    /// garde son axe, la hache s'use d'un cran (rien en creatif). Il faut pouvoir batir ; avec un bouclier dans
    /// l'autre main, la hache n'ecorce qu'accroupi, pour laisser le bouclier se lever. Vrai si la hache a servi.
    pub(crate) fn strip_log(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some((b, m)) = self.world.get(pos) else { return false };
        let Some(bare) = woods::stripped(b) else { return false };
        let axe = c.inv[c.sel].is_some_and(|st| matches!(shared::items::tool(st.id), Some((shared::items::AXE, _))));
        if !axe || !shared::rules::builds(c.mode) || (c.offhand.is_some_and(|o| o.id == shared::items::SHIELD) && !c.sneaking) {
            return false;
        }
        if !self.world.set(pos, bare, m) {
            return false;
        }
        self.sound(pos, shared::proto::sound::STRIP, 0);
        // Le bouleau a papier laisse une bande d'ecorce : de quoi faire un canoe.
        if let Some(ecorce) = shared::usa::machines::ecorce(b) {
            self.drop_at_block(pos, shared::items::Stack::new(ecorce, 1));
        }
        self.wear_held(id);
        true
    }

    /// Aide au developpement. EPICUBE_DEMO=bois : la vitrine des dix essences ; pour chacune, de bas en haut, son
    /// tronc debout, couche de travers puis de face (ses cernes), et son feuillage ; devant, ses planches et sa
    /// pousse. EPICUBE_DEMO=arbres : une rangee d'arbres, ceux d'EPICUBE_ARBRES (leurs numeros
    /// dans `shared::trees`, separes par des virgules).
    pub(crate) fn demo_woods(&mut self, kinds: Option<Vec<trees::Forme>>) {
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let (wide, deep, high) = if kinds.is_some() { (50, 44, 44) } else { (10, 12, 9) };
        for z in -12..=deep {
            for x in 6 - wide..=6 + wide {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..high {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        match kinds {
            None => {
                for e in 0..woods::COUNT {
                    let x = o[0] + 1 + e as i32;
                    let column = [(woods::log(e), 0), (woods::log(e), woods::AXIS_X), (woods::log(e), woods::AXIS_Z), (woods::leaves(e), 0)];
                    for (dy, (b, m)) in column.into_iter().enumerate() {
                        self.world.set([x, o[1] + dy as i32, o[2] + 5], b, m);
                    }
                    self.world.set([x, o[1], o[2] + 3], woods::planks(e), 0);
                    self.world.set([x, o[1], o[2] + 1], woods::sapling(e), 0);
                    // Derriere le joueur : le tronc ecorce debout, couche de travers puis de face, et les deux bois.
                    let bare = [(woods::stripped_log(e), 0), (woods::stripped_log(e), woods::AXIS_X), (woods::stripped_log(e), woods::AXIS_Z), (woods::wood(e), 0), (woods::stripped_wood(e), 0)];
                    for (dy, (b, m)) in bare.into_iter().enumerate() {
                        self.world.set([x, o[1] + dy as i32, o[2] - 9], b, m);
                    }
                }
                for (k, b) in [woods::KAEDE_ORANGE, woods::KAEDE_GOLD].into_iter().enumerate() {
                    self.world.set([o[0] + 11 + k as i32, o[1] + 3, o[2] + 5], b, 0);
                }
            }
            Some(kinds) => {
                for (i, kind) in kinds.iter().copied().enumerate() {
                    let foot = [o[0] + 6 + (2 * i as i32 + 1 - kinds.len() as i32) * 6, o[1], o[2] + 28];
                    let world = &self.world;
                    let at = |q: [i32; 3]| world.get([foot[0] + q[0], foot[1] + q[1], foot[2] + q[2]]).map_or(Cell::Hard, |(b, m)| cell(b, m));
                    let Some(tree) = trees::build(kind, &mut self.rng, foot[1], self.world.plafond(), &at) else { continue };
                    for q in &tree.leaves {
                        self.world.set([foot[0] + q[0], foot[1] + q[1], foot[2] + q[2]], tree.leaf_at([foot[0] + q[0], foot[1] + q[1], foot[2] + q[2]]), woods::LEAF_WILD);
                    }
                    for (q, axis) in &tree.logs {
                        self.world.set([foot[0] + q[0], foot[1] + q[1], foot[2] + q[2]], tree.log(), *axis);
                    }
                }
            }
        }
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 6.5, o[1] as f64, o[2] as f64 - 3.5];
    }

    /// EPICUBE_DEMO=tsuta : un mur de pierre ou une liane s'est etendue, un auvent de feuillage d'ou elle pend, un
    /// auvent de pierre aux lianes hozuki, un kusu geant et un hirugi pousses avec leurs lianes.
    /// Pour les photos (EPICUBE_DEMO=kusa) : devant le joueur, des rangees de chaque herbe, sur l'herbe ou le sable.
    pub(crate) fn demo_grasses(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let rows = [TALLGRASS, WARABI, KAYA, ZENMAI, SASA, HOTARUBUKURO, KAREKI, KARESHIBA, KARE_SUSUKI];
        for z in -6..=14 {
            for x in -14..=14 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let k = (x + 9).div_euclid(2);
                let dry = (0..rows.len() as i32).contains(&k) && matches!(rows[k as usize], KAREKI | KARESHIBA | KARE_SUSUKI);
                self.world.set(p, if dry { SAND } else { GRASS }, 0);
                for dy in 0..12 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (k, b) in rows.into_iter().enumerate() {
            for z in 2..10 {
                let p = [o[0] - 9 + 2 * k as i32, o[1], o[2] + z];
                self.world.set(p, b, 0);
                if shared::kusa::double(b) {
                    self.world.set([p[0], p[1] + 1, p[2]], b, shared::flowers::UPPER);
                }
            }
        }
    }

    /// Pour les photos (EPICUBE_DEMO=satsuki) : devant le joueur, deux arbres-satsuki nes de la poudre d'os, des
    /// buissons satsuki simples et en fleurs, et un auvent de terre nebari d'ou pendent des racines higene.
    pub(crate) fn demo_satsuki(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=24 {
            for x in -14..=14 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, if (x + z).rem_euclid(5) == 0 { MOSS } else { GRASS }, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (dx, dz) in [(-6, 15), (6, 17)] {
            let p = [o[0] + dx, o[1], o[2] + dz];
            for _ in 0..30 {
                self.world.set(p, SATSUKI, 0);
                if self.grow_satsuki(p) {
                    break;
                }
            }
        }
        for x in -5..=5 {
            self.world.set([o[0] + x, o[1], o[2] + 4], if x % 2 == 0 { SATSUKI_HANA } else { SATSUKI }, 0);
        }
        // L'auvent : deux piliers de pierre, un toit de terre nebari, des racines dessous.
        for y in 0..3 {
            self.world.set([o[0] - 2, o[1] + y, o[2] + 8], STONE, 0);
            self.world.set([o[0] + 2, o[1] + y, o[2] + 8], STONE, 0);
        }
        for x in -2..=2 {
            self.world.set([o[0] + x, o[1] + 3, o[2] + 8], NE_TSUCHI, 0);
            if x.abs() < 2 {
                self.world.set([o[0] + x, o[1] + 2, o[2] + 8], HIGENE, 0);
            }
        }
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=fuki) : devant le joueur, une mare d'argile bordee de mousse ; des fuki, des
    /// akita-buki de toutes les hauteurs, leurs feuilles tournees vers lui, droites, penchees ou basculees.
    pub(crate) fn demo_fuki(&mut self) {
        use shared::fuki::{with_tilt, FULL, NONE, PARTIAL};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=20 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let pool = (x * x) as f32 / 30.0 + ((z - 11) * (z - 11)) as f32 / 12.0 < 1.0;
                self.world.set([p[0], p[1] - 1, p[2]], NENDO, 0);
                self.world.set(p, if pool { WATER } else if (x + z).rem_euclid(3) == 0 { NENDO } else { MOSS }, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // Face au joueur : la feuille regarde vers -z (indice 3).
        let d = 3;
        for (x, z, h, t) in [(-4, 6, 1, NONE), (-2, 6, 2, PARTIAL), (0, 6, 1, FULL), (2, 6, 2, NONE), (4, 6, 1, NONE), (-7, 12, 4, NONE), (7, 12, 5, NONE)] {
            let p = [o[0] + x, o[1], o[2] + z];
            for k in 0..h - 1 {
                self.world.set([p[0], p[1] + k, p[2]], AKITABUKI_E, d);
            }
            self.world.set([p[0], p[1] + h - 1, p[2]], AKITABUKI, with_tilt(d, t));
        }
        for x in [-5, -1, 1, 5] {
            let p = [o[0] + x, o[1], o[2] + 3];
            self.world.set([p[0], p[1] - 1, p[2]], NENDO, 0);
            self.world.set(p, FUKI, d);
            self.world.set([p[0], p[1] + 1, p[2]], FUKI, d | shared::blocks::DOOR_UPPER);
        }
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=saru) : devant le joueur, trois troncs de kaede portant des saru-no-koshikake,
    /// petits et grands, tournes vers le tronc ; un mur de pierre en porte en escalier.
    pub(crate) fn demo_saru(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=14 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let log = shared::woods::log(shared::woods::KAEDE);
        for (k, x) in [-4, 0, 4].into_iter().enumerate() {
            let p = [o[0] + x, o[1], o[2] + 6];
            for dy in 0..6 {
                self.world.set([p[0], p[1] + dy, p[2]], log, 0);
            }
            // Face au joueur (-z) et sur les cotes, petits et grands.
            for (dy, d, big) in [(1, 3usize, k != 1), (3, 3, k == 1), (2, 0, k == 2), (4, 1, k == 0)] {
                let q = [p[0] + shared::signal::DIRS4[d][0], p[1] + dy, p[2] + shared::signal::DIRS4[d][2]];
                self.world.set(q, SARU, shared::saru::meta((d ^ 1) as u8, big));
            }
        }
        // Un mur de pierre, a droite, et ses consoles en escalier.
        for dy in 0..6 {
            for z in 2..6 {
                self.world.set([o[0] + 8, o[1] + dy, o[2] + z], STONE, 0);
            }
        }
        for (k, z) in (2..6).enumerate() {
            self.world.set([o[0] + 7, o[1] + k as i32, o[2] + z], SARU, shared::saru::meta(0, k % 2 == 1));
        }
        // Au pied du joueur, un muret qui en porte, petits et grands, pour voir leur chapeau d'en haut.
        for x in -2..=2 {
            self.world.set([o[0] + x, o[1], o[2] + 2], STONE, 0);
            self.world.set([o[0] + x, o[1], o[2] + 1], SARU, shared::saru::meta(2, x % 2 == 0));
        }
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=kakao) : devant le joueur, trois troncs de kusu portant des cabosses de kakao
    /// a leurs trois ages, tournees vers le tronc.
    pub(crate) fn demo_kakao(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=14 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let log = shared::woods::log(shared::woods::KUSU);
        for (k, x) in [-4, 0, 4].into_iter().enumerate() {
            let p = [o[0] + x, o[1], o[2] + 6];
            for dy in 0..5 {
                self.world.set([p[0], p[1] + dy, p[2]], log, 0);
            }
            // Face au joueur (-z), sur le cote, et plus haut l'age suivant.
            for (dy, d, age) in [(1, 3usize, k), (2, 0, (k + 1) % 3), (3, 1, (k + 2) % 3), (0, 3, 2 - k)] {
                let q = [p[0] + shared::signal::DIRS4[d][0], p[1] + dy, p[2] + shared::signal::DIRS4[d][2]];
                self.world.set(q, KAKAO, shared::kakao::meta((d ^ 1) as u8, age as u8));
            }
        }
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=haigoke) : devant le joueur, un sol de haigoke et ses tapis ; contre un mur de
    /// pierre, des tapis bas, et d'autres coiffes d'un tapis du haut ; sous un auvent, des haigoke pendantes.
    pub(crate) fn demo_haigoke(&mut self) {
        use shared::haigoke::{with_side, LOW, TALL};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let mut rng = shared::util::Rng::new(6);
        for z in -6..=14 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, HAIGOKE, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
                if z > 0 && z < 7 && rng.range(0, 3) == 0 {
                    self.world.set([p[0], o[1], p[2]], if rng.range(0, 3) == 0 { TALLGRASS } else { HAIGOKE_SHIKI }, 0);
                }
            }
        }
        // Le mur (au sud, +z : le pan 2) et ses tapis.
        for x in -7..=7 {
            for dy in 0..4 {
                self.world.set([o[0] + x, o[1] + dy, o[2] + 8], STONE, 0);
            }
            let tall = x % 3 == 0;
            self.world.set([o[0] + x, o[1], o[2] + 7], HAIGOKE_SHIKI, with_side(0, 2, if tall { TALL } else { LOW }));
            if tall {
                self.world.set([o[0] + x, o[1] + 1, o[2] + 7], HAIGOKE_SHIKI_UE, with_side(0, 2, LOW));
            }
        }
        // L'auvent et ses pendantes.
        for x in -9..=-3 {
            for z in 1..=4 {
                self.world.set([o[0] + x, o[1] + 5, o[2] + z], STONE, 0);
                if (x + z) % 2 == 0 {
                    let n = rng.range(1, 4);
                    for k in 1..=n {
                        self.world.set([o[0] + x, o[1] + 5 - k, o[2] + z], HAIGOKE_TARE, (k == n) as u8);
                    }
                }
            }
        }
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=hotaru) : a minuit, devant le joueur, un pre semé de hotarubukuro au bord d'une
    /// mare, pour voir leurs lucioles.
    pub(crate) fn demo_hotaru(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let mut rng = shared::util::Rng::new(8);
        for z in -6..=14 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let pond = (x * x + (z - 9) * (z - 9)) < 12;
                self.world.set(p, if pond { WATER } else { GRASS }, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
                if !pond && z > 0 && rng.range(0, 4) == 0 {
                    self.world.set([p[0], o[1], p[2]], if rng.range(0, 3) == 0 { TALLGRASS } else { HOTARUBUKURO }, 0);
                }
            }
        }
        self.time = 0.75;
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=kodama) : l'apres-midi, devant le joueur, trois troncs de yanagi : un coeur
    /// endormi, un coeur eveille, un coeur deracine pose seul ; des amas d'urushi sur les troncs, un bloc d'urushi.
    pub(crate) fn demo_kodama(&mut self) {
        use shared::kodama::{with_state, AWAKE, DORMANT, UPROOTED};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=14 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, HAIGOKE, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let log = shared::woods::log(shared::woods::YANAGI);
        for (x, state) in [(-4, DORMANT), (0, AWAKE)] {
            for dy in 0..5 {
                self.world.set([o[0] + x, o[1] + dy, o[2] + 5], log, 0);
            }
            self.world.set([o[0] + x, o[1] + 2, o[2] + 5], KODAMA, with_state(0, state));
        }
        self.world.set([o[0] + 4, o[1], o[2] + 5], KODAMA, with_state(0, UPROOTED));
        let face = shared::hotaru::bit([0, 0, 1]);
        for (x, y) in [(-4, 0), (-4, 3), (0, 1), (0, 4)] {
            self.world.set([o[0] + x, o[1] + y, o[2] + 4], URUSHI_KAI, face);
        }
        self.world.set([o[0] + 2, o[1], o[2] + 3], URUSHI_KAI, shared::hotaru::DOWN);
        self.world.set([o[0] - 7, o[1], o[2] + 5], URUSHI, 0);
        // Un kodama, ne sans coeur, devant le tronc eveille : sous le regard du joueur, il se fige.
        let id = self.next_drop;
        self.spawn_mob(shared::mobs::KODAMA_MOB, Vec3::new(o[0] as f64 + 2.5, o[1] as f64, o[2] as f64 + 7.5), 0.0, 1.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.yaw = std::f64::consts::PI;
        }
        self.time = 0.4;
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=hirugi) : devant le joueur, un sol de boue ou pousse un hirugi sur ses racines ;
    /// a gauche, la boue, la boue tassee, les racines et les racines boueuses ; a droite, sous une rangee de feuillage,
    /// les cinq ages de la pousse pendue.
    pub(crate) fn demo_hirugi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=18 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set([p[0], p[1] - 1, p[2]], STONE, 0);
                self.world.set(p, DORO, 0);
                for dy in 0..30 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let foot = [o[0], o[1], o[2] + 9];
        let sapling = woods::sapling(woods::HIRUGI);
        for _ in 0..60 {
            self.world.set(foot, sapling, 0);
            if self.grow_tree(foot) {
                break;
            }
        }
        for (k, b) in [DORO, DORO_KATAME, HIRUGI_NE, DORO_NE].into_iter().enumerate() {
            self.world.set([o[0] - 8 + k as i32, o[1], o[2] + 2], b, 0);
        }
        let leaves = woods::leaves(woods::HIRUGI);
        for k in 0..5 {
            let p = [o[0] + 4 + k, o[1] + 4, o[2] + 2];
            self.world.set(p, leaves, woods::LEAF_WILD);
            self.world.set([p[0], p[1] - 1, p[2]], HIRUGI_TSURI, k as u8);
        }
        for k in [-1, 5] {
            for dy in 0..5 {
                self.world.set([o[0] + 4 + k, o[1] + dy, o[2] + 2], woods::log(woods::HIRUGI), 0);
            }
        }
        self.time = 0.3;
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=terres) : devant le joueur, un sugi geant ne de quatre pousses sur l'herbe, son
    /// humus fuyodo autour ; a gauche, la terre aretsuchi, l'humus et le kinshi ; a droite, un feuillage enneige.
    pub(crate) fn demo_terres(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=18 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..40 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let foot = [o[0], o[1], o[2] + 9];
        let sapling = woods::sapling(woods::SUGI);
        for _ in 0..20 {
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                self.world.set([foot[0] + dx, foot[1], foot[2] + dz], sapling, 0);
            }
            if self.grow_tree(foot) {
                break;
            }
        }
        for (k, b) in [ARETSUCHI, FUYODO, KINSHI].into_iter().enumerate() {
            self.world.set([o[0] - 7 + 2 * k as i32, o[1], o[2] + 2], b, 0);
        }
        let leaves = woods::leaves(woods::SUGI);
        for dx in 0..3 {
            self.world.set([o[0] + 5 + dx, o[1], o[2] + 2], leaves, woods::LEAF_WILD);
            self.world.set([o[0] + 5 + dx, o[1] + 1, o[2] + 2], SNOW_LAYER, 0);
        }
        self.time = 0.3;
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=ochiba) : devant le joueur, de la litiere ochiba d'une a quatre feuilles,
    /// tournee au hasard, autour de deux troncs de kaede.
    pub(crate) fn demo_ochiba(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let mut rng = shared::util::Rng::new(5);
        for z in -6..=14 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
                if z > 0 && rng.range(0, 3) > 0 {
                    self.world.set([p[0], o[1], p[2]], OCHIBA, rng.range(0, 4) as u8 | (rng.range(0, 4) as u8) << 2);
                }
            }
        }
        let log = shared::woods::log(shared::woods::KAEDE);
        for x in [-4, 4] {
            for dy in 0..5 {
                self.world.set([o[0] + x, o[1] + dy, o[2] + 8], log, 0);
            }
        }
        self.world.updates.clear();
    }

    /// Pour les photos (EPICUBE_DEMO=kinoko) : devant le joueur, des champignons geants nes de la poudre d'os, un
    /// shiitake et un beni-tengu a leur pied, et un muret de blocs de champignon poses a la main.
    pub(crate) fn demo_mushrooms(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=24 {
            for x in -14..=14 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (dx, dz, b) in [(-6, 12, SHIITAKE), (5, 10, BENITENGU), (0, 19, BENITENGU), (-9, 19, SHIITAKE)] {
            let p = [o[0] + dx, o[1], o[2] + dz];
            for _ in 0..200 {
                self.world.set(p, b, 0);
                if self.grow_mushroom(p, b) {
                    break;
                }
            }
        }
        self.world.set([o[0] - 2, o[1], o[2] + 6], SHIITAKE, 0);
        self.world.set([o[0] + 2, o[1], o[2] + 6], BENITENGU, 0);
        for (k, b) in [ONI_SHIITAKE, ONI_SHIITAKE, KINOKO_E, ONI_BENITENGU, ONI_BENITENGU].into_iter().enumerate() {
            let p = [o[0] - 2 + k as i32, o[1], o[2] + 4];
            let m = shared::kinoko::joined(|q| self.world.get(q).map_or(AIR, |x| x.0), p, b, 0);
            self.world.set(p, b, m);
        }
        // Un mur de pierre a droite, couvert de lichen hotaru par l'engrais.
        for z in 2..12 {
            for y in 0..5 {
                self.world.set([o[0] + 9, o[1] + y, o[2] + z], STONE, 0);
            }
        }
        self.world.set([o[0] + 8, o[1] + 2, o[2] + 6], HOTARU, shared::hotaru::bit([1, 0, 0]));
        for _ in 0..60 {
            let world = &self.world;
            let get = |q: [i32; 3]| world.get(q).unwrap_or((STONE, 0));
            let mut spots = Vec::new();
            for z in 1..13 {
                for y in -1..6 {
                    for x in 6..9 {
                        let p = [o[0] + x, o[1] + y, o[2] + z];
                        if let (HOTARU, m) = get(p) {
                            spots.push((p, m));
                        }
                    }
                }
            }
            let (p, m) = spots[self.rng.range(0, spots.len() as i32) as usize];
            if let Some((q, n)) = shared::hotaru::spread(&get, p, m, &mut self.rng) {
                self.world.set(q, HOTARU, n);
            }
        }
    }

    pub(crate) fn demo_vines(&mut self) {
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=24 {
            for x in -10..=26 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..34 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // Le mur, face au joueur (vers -z), et une liane en son milieu qu'on laisse s'etendre.
        for x in 0..12 {
            for y in 0..7 {
                self.world.set([o[0] + x, o[1] + y, o[2] + 8], STONE, 0);
            }
        }
        self.world.set([o[0] + 5, o[1] + 4, o[2] + 7], TSUTA, shared::tsuta::bit([0, 0, 1]));
        for _ in 0..240 {
            let mut changes = Vec::new();
            {
                let world = &self.world;
                let get = |q: [i32; 3]| world.get(q).unwrap_or((AIR, 0));
                for x in -2..14 {
                    for y in -1..9 {
                        for z in 5..8 {
                            let p = [o[0] + x, o[1] + y, o[2] + z];
                            if let (TSUTA, m) = get(p) {
                                changes.extend(shared::tsuta::spread(&get, p, m, &mut self.rng, 0, shared::chunk::H as i32));
                            }
                        }
                    }
                }
            }
            for (q, n) in changes {
                if q[1] >= o[1] {
                    self.world.set(q, TSUTA, n);
                }
            }
        }
        // L'auvent : un rang de feuillage de hinoki a quatre de haut, des lianes qui en pendent, une au plafond.
        for x in -8..-2 {
            self.world.set([o[0] + x, o[1] + 4, o[2] + 4], woods::leaves(woods::HINOKI), woods::LEAF_WILD);
        }
        for (x, len) in [(-8, 4), (-6, 2), (-4, 3)] {
            for dy in 0..len {
                self.world.set([o[0] + x, o[1] + 4 - dy, o[2] + 3], TSUTA, shared::tsuta::bit([0, 0, 1]));
            }
        }
        self.world.set([o[0] - 5, o[1] + 3, o[2] + 4], TSUTA, shared::tsuta::UP);
        // Un auvent de pierre d'ou pendent des lianes hozuki de toutes longueurs, nues ou mures.
        for x in 13..19 {
            for z in 0..4 {
                self.world.set([o[0] + x, o[1] + 6, o[2] + z], STONE, 0);
            }
        }
        for (k, (len, ripe)) in [(2, 0u8), (5, 0b10010), (3, 0b100), (6, 0b101010), (4, 0)].into_iter().enumerate() {
            let x = o[0] + 13 + k as i32;
            for dy in 0..len {
                let lit = if ripe >> dy & 1 != 0 { HOZUKI_LIT } else { 0 };
                let b = if dy == len - 1 { HOZUKI } else { HOZUKI_PLANT };
                self.world.set([x, o[1] + 5 - dy, o[2] + 1 + (k as i32 & 1)], b, lit | if b == HOZUKI { 24 } else { 0 });
            }
        }
        // Un kusu geant de quatre pousses, et un hirugi.
        let k = woods::sapling(woods::KUSU);
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.world.set([o[0] + 18 + dx, o[1], o[2] + 14 + dz], k, 0);
        }
        self.grow_tree([o[0] + 18, o[1], o[2] + 14]);
        self.world.set([o[0] - 6, o[1], o[2] + 16], woods::sapling(woods::HIRUGI), 0);
        self.grow_tree([o[0] - 6, o[1], o[2] + 16]);
    }

    /// EPICUBE_DEMO=bambou : un bosquet, de la pousse au bambou de seize ; devant, la botte (debout, couchee de
    /// travers puis de face), ecorcee, les planches, la mosaique, ses demi-planchers et ses marches ; a cote, la
    /// porte, la trappe, la palissade et son kido, le kanban et le tana du bambou.
    pub(crate) fn demo_bamboo(&mut self) {
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -12..=14 {
            for x in -6..=20 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let t = woods::TAKE;
        // Le bosquet : une pousse, puis des tiges de 2, 3, 5, 8, 12 et 16, poussees comme au tick.
        self.world.set([o[0], o[1], o[2] + 7], TAKENOKO, 0);
        for (k, height) in [2, 3, 5, 8, 12, 16].into_iter().enumerate() {
            let foot = [o[0] + 2 + 2 * k as i32, o[1], o[2] + 7];
            self.world.set(foot, BAMBOO, 0);
            for tall in 1..height {
                self.grow_bamboo([foot[0], foot[1] + tall - 1, foot[2]], tall);
            }
        }
        let row = [
            (woods::log(t), 0),
            (woods::log(t), woods::AXIS_X),
            (woods::log(t), woods::AXIS_Z),
            (woods::stripped_log(t), 0),
            (woods::stripped_log(t), woods::AXIS_X),
            (woods::planks(t), 0),
            (woods::mosaic(woods::MOSAIC), 0),
            (woods::mosaic(woods::MOSAIC_SLAB), 0),
            (woods::mosaic(woods::MOSAIC_STAIRS), 2),
            (woods::slab(t), 0),
            (woods::stairs(t), 2),
        ];
        for (k, (b, m)) in row.into_iter().enumerate() {
            self.world.set([o[0] + k as i32, o[1], o[2] + 3], b, m);
        }
        let x = o[0] + 12;
        self.world.set([x, o[1], o[2] + 3], woods::trapdoor(t), 2 << DOOR_FACING);
        for (dy, half) in [(0, 0), (1, shared::blocks::DOOR_UPPER)] {
            self.world.set([x + 1, o[1] + dy, o[2] + 3], woods::door(t), 2 << DOOR_FACING | half);
        }
        self.world.set([x + 2, o[1], o[2] + 3], PALISADE, 0);
        self.world.set([x + 3, o[1], o[2] + 3], woods::gate(t), 2 << DOOR_FACING);
        self.world.set([x + 4, o[1], o[2] + 3], PALISADE, 0);
        self.world.set([x + 5, o[1], o[2] + 3], woods::sign(t), 8);
        self.world.set([x + 6, o[1], o[2] + 3], woods::shelf(t), 3);
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 6.5, o[1] as f64, o[2] as f64 - 3.5];
    }

    /// EPICUBE_DEMO=menuiserie : devant le joueur, pour chaque essence, son plancher rossignol, son sceau, son
    /// demi-plancher, ses marches, son kakine, son kido (un rang ferme, un rang ouvert), son age-buta et sa fusuma ;
    /// a cote, un tour de marches dont les coins tournent tout seuls.
    pub(crate) fn demo_joinery(&mut self) {
        use shared::blocks::{DOOR_FACING, DOOR_OPEN};
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -12..=14 {
            for x in -6..=20 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..9 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for e in 0..woods::COUNT {
            let x = o[0] + 1 + e as i32;
            self.world.set([x, o[1], o[2] + 1], woods::slab(e), 0);
            self.world.set([x, o[1], o[2] + 3], woods::stairs(e), 2);
            self.world.set([x, o[1], o[2] + 5], woods::fence(e), 0);
            // Un kido sur deux essences, entre les kakine des autres : ferme au premier rang, ouvert au second.
            for (dz, open) in [(7, 0), (9, DOOR_OPEN)] {
                let (b, m) = if e % 2 == 1 { (woods::gate(e), 2 << DOOR_FACING | open) } else { (woods::fence(e), 0) };
                self.world.set([x, o[1], o[2] + dz], b, m);
            }
        }
        // Devant, le plancher rossignol et le sceau de chaque essence ; au fond, son age-buta puis sa fusuma.
        for e in 0..woods::COUNT {
            let x = o[0] + 1 + e as i32;
            self.world.set([x, o[1], o[2] - 1], woods::plate(e), 0);
            self.world.set([x, o[1], o[2]], woods::button(e), 0);
            self.world.set([x, o[1], o[2] + 11], woods::trapdoor(e), 2 << DOOR_FACING);
            for (dy, half) in [(0, 0), (1, shared::blocks::DOOR_UPPER)] {
                self.world.set([x, o[1] + dy, o[2] + 12], woods::door(e), 2 << DOOR_FACING | half);
            }
        }
        // Le tour de marches : chaque cote monte vers le milieu, les quatre coins se forment d'eux-memes.
        let c = [o[0] + 14, o[1], o[2] + 4];
        self.world.set(c, woods::planks(woods::SUGI), 0);
        for (dx, dz) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            let m = if dz < 0 { 2 } else if dz > 0 { 3 } else if dx < 0 { 0 } else { 1 };
            self.world.set([c[0] + dx, c[1], c[2] + dz], woods::stairs(woods::SUGI), m);
        }
        // Le joueur regarde le tout de haut, depuis un pilier.
        for dy in 0..3 {
            self.world.set([o[0] + 6, o[1] + dy, o[2] - 4], woods::planks(woods::HINOKI), 0);
        }
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 6.5, o[1] as f64 + 3.0, o[2] as f64 - 3.5];
    }

    /// Le feuillage au tick aleatoire (LeavesBlock.randomTick) : venu d'un arbre et loin de tout tronc, il tombe,
    /// et laisse ce que laisse un feuillage casse a la main. Pose par un joueur, il ne tombe jamais.
    pub(crate) fn tick_leaves(&mut self, p: [i32; 3], m: u8) {
        if m & woods::LEAF_WILD != 0 && !self.leaf_holds(p) {
            self.break_block(p, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::woods as w;

    /// Un sol d'herbe a l'air libre, 31 x 31, en altitude ; les chunks voisins sont charges.
    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -15..=15 {
            for dx in -15..=15 {
                srv.world.set([8 + dx, 300, 8 + dz], GRASS, 0);
                for dy in 1..=60 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.time = 0.25;
        srv.weather = crate::meteo::Weather::default();
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn count(srv: &Server, what: impl Fn(B, u8) -> bool) -> usize {
        let mut n = 0;
        for y in 300..372 {
            for z in -8..24 {
                for x in -8..24 {
                    n += srv.world.get([x, y, z]).is_some_and(|(b, m)| what(b, m)) as usize;
                }
            }
        }
        n
    }

    /// Chaque essence qui pousse seule donne son arbre : son tronc a la place de la pousse, son feuillage venu
    /// d'un arbre, de la terre sous le pied.
    #[test]
    fn every_sapling_grows_its_tree() {
        for essence in [w::HINOKI, w::SUGI, w::SHIRAKABA, w::KUSU, w::MATSU, w::HIRUGI, w::SAKURA, w::KAEDE] {
            let (mut srv, c) = lab();
            srv.world.set(c, w::sapling(essence), 8);
            assert!(srv.grow_tree(c), "la pousse de {} grandit", w::NAMES[essence as usize]);
            // Un tronc au pied ; le hirugi, lui, se dresse sur ses racines.
            if essence == w::HIRUGI {
                assert!(count(&srv, |b, _| b == HIRUGI_NE) >= 5, "le hirugi a ses racines");
            } else {
                assert_eq!(srv.world.get(c).unwrap().0, w::log(essence), "{}", w::NAMES[essence as usize]);
            }
            let logs = count(&srv, |b, _| b == w::log(essence));
            let wild = count(&srv, |b, m| w::is_leaves(b) && m == w::LEAF_WILD);
            assert!(logs >= 4 && wild >= 20, "{} : {logs} buches, {wild} feuilles", w::NAMES[essence as usize]);
            assert_eq!(count(&srv, |b, m| w::is_leaves(b) && m != w::LEAF_WILD), 0);
            assert_eq!(count(&srv, |b, _| w::is_sapling(b)), 0);
            // Le hirugi garde son sol (ses racines s'en chargeront).
            let soil = if essence == w::HIRUGI { GRASS } else { DIRT };
            assert_eq!(srv.world.get([c[0], c[1] - 1, c[2]]).unwrap().0, soil, "{}", w::NAMES[essence as usize]);
            // Le feuillage est celui de l'essence : rose pour le sakura, l'un des trois kaede...
            let own = count(&srv, |b, _| match essence {
                w::KAEDE => matches!(b, MAPLE_LEAVES | w::KAEDE_ORANGE | w::KAEDE_GOLD),
                _ => b == w::leaves(essence),
            });
            assert_eq!(own, wild, "{}", w::NAMES[essence as usize]);
            // Tout le feuillage tient a son tronc.
            for y in 300..372 {
                for z in -8..24 {
                    for x in -8..24 {
                        if srv.world.get([x, y, z]).is_some_and(|(b, _)| w::is_leaves(b)) && essence != w::HIRUGI {
                            assert!(srv.leaf_holds([x, y, z]), "{} : une feuille en l'air", w::NAMES[essence as usize]);
                        }
                    }
                }
            }
        }
    }

    /// Le keyaki et le yanagi ne poussent qu'a quatre ; le sugi et le kusu donnent alors leur geant. On peut partir
    /// de n'importe laquelle des quatre pousses.
    #[test]
    fn four_saplings_grow_a_giant() {
        for essence in [w::KEYAKI, w::YANAGI, w::SUGI, w::KUSU] {
            for corner in 0..4 {
                let (mut srv, c) = lab();
                let four = [c, [c[0] + 1, c[1], c[2]], [c[0], c[1], c[2] + 1], [c[0] + 1, c[1], c[2] + 1]];
                // Seule, la pousse du keyaki ou du yanagi ne donne rien.
                srv.world.set(four[corner], w::sapling(essence), 8);
                if matches!(essence, w::KEYAKI | w::YANAGI) {
                    assert!(!srv.grow_tree(four[corner]));
                    assert_eq!(srv.world.get(four[corner]), Some((w::sapling(essence), 8)));
                }
                for q in four {
                    srv.world.set(q, w::sapling(essence), 8);
                }
                assert!(srv.grow_tree(four[corner]), "{} depuis le coin {corner}", w::NAMES[essence as usize]);
                for q in four {
                    assert_eq!(srv.world.get(q).unwrap().0, w::log(essence), "un tronc de quatre buches");
                    // De la terre sous le tronc ; l'humus fuyodo sous le sugi geant, et tout autour.
                    let soil = if essence == w::SUGI { FUYODO } else { DIRT };
                    assert_eq!(srv.world.get([q[0], q[1] - 1, q[2]]).unwrap().0, soil);
                }
                if essence == w::SUGI {
                    assert!(count(&srv, |b, _| b == FUYODO) >= 30);
                }
                let logs = count(&srv, |b, _| b == w::log(essence));
                assert!(logs >= 24, "{} : {logs} buches", w::NAMES[essence as usize]);
            }
        }
        // Trois pousses ne font pas un carre : le sugi pousse seul, les deux autres restent.
        let (mut srv, c) = lab();
        for q in [c, [c[0] + 1, c[1], c[2]], [c[0], c[1], c[2] + 1]] {
            srv.world.set(q, w::sapling(w::SUGI), 8);
        }
        assert!(srv.grow_tree(c));
        assert_eq!(count(&srv, |b, _| b == w::sapling(w::SUGI)), 2);
    }

    /// Sans la place, la pousse reste une pousse ; un toit trop bas arrete l'arbre.
    #[test]
    fn a_tree_needs_room() {
        let (mut srv, c) = lab();
        srv.world.set(c, SAPLING, 8);
        srv.world.set([c[0], c[1] + 3, c[2]], STONE, 0);
        for _ in 0..20 {
            assert!(!srv.grow_tree(c));
        }
        assert_eq!(srv.world.get(c), Some((SAPLING, 8)));
        srv.world.set([c[0], c[1] + 3, c[2]], AIR, 0);
        assert!(srv.grow_tree(c));
        // L'arbre remplace les herbes et les fleurs, pas la pierre : une grande fleur part tout entiere.
        let (mut srv, c) = lab();
        let flower = shared::flowers::HIMAWARI;
        srv.world.set([c[0] + 1, c[1] + 3, c[2]], flower, 0);
        srv.world.set([c[0] + 1, c[1] + 4, c[2]], flower, shared::flowers::UPPER);
        srv.world.set([c[0] - 2, c[1] + 4, c[2]], STONE, 0);
        srv.world.set(c, w::sapling(w::SHIRAKABA), 8);
        assert!(srv.grow_tree(c));
        assert_eq!(count(&srv, |b, _| b == flower), 0, "pas de demi-fleur");
        assert_eq!(srv.world.get([c[0] - 2, c[1] + 4, c[2]]).unwrap().0, STONE);
        // Une pierre contre le tronc, plus haut que le pied, et le shirakaba n'a plus sa place.
        let (mut srv, c) = lab();
        srv.world.set([c[0] - 1, c[1] + 4, c[2]], STONE, 0);
        srv.world.set(c, w::sapling(w::SHIRAKABA), 8);
        assert!((0..20).all(|_| !srv.grow_tree(c)));
    }

    /// Un nid de mitsubachi vient parfois avec l'arbre, s'il y a des fleurs pres de la pousse ; jamais sans.
    #[test]
    fn flowers_bring_a_nest() {
        let mut nests = 0;
        for with in [false, true] {
            let (mut srv, c) = lab();
            for k in 0..300 {
                // Une table rase a chaque essai.
                for y in 301..330 {
                    for z in 0..17 {
                        for x in 0..17 {
                            srv.world.set([x, y, z], AIR, 0);
                        }
                    }
                }
                srv.world.hives.clear();
                if with {
                    srv.world.set([c[0] + 2, c[1], c[2] - 2], shared::flowers::TANPOPO, 0);
                }
                srv.world.set(c, w::sapling(if k % 2 == 0 { w::HINOKI } else { w::SHIRAKABA }), 8);
                assert!(srv.grow_tree(c));
                let found = count(&srv, |b, _| b == BEE_NEST);
                assert!(found <= 1);
                if found == 1 {
                    nests += 1;
                    assert!(with, "pas de nid sans fleurs");
                    let (at, bees) = srv.world.hives.iter().next().expect("le nid a ses mitsubachi");
                    assert!((2..=3).contains(&bees.len()));
                    assert_eq!(srv.world.get(*at), Some((BEE_NEST, 2)), "tourne vers le sud");
                    // Contre le tronc, a l'est, a l'ouest ou au sud.
                    assert!([[1, 0], [-1, 0], [0, 1]].contains(&[at[0] - c[0], at[2] - c[2]]), "{at:?}");
                }
            }
        }
        assert!((3..40).contains(&nests), "{nests} nids pour 300 arbres pres de fleurs");
    }

    /// Le feuillage venu d'un arbre tombe quand il ne tient plus a un tronc, a six cases au plus de feuille en
    /// feuille ; celui qu'un joueur a pose ne tombe jamais.
    #[test]
    fn leaves_fall_far_from_a_trunk() {
        let (mut srv, c) = lab();
        let leaf = w::leaves(w::HINOKI);
        // Une rangee de feuilles au bout d'une buche : six tiennent, la septieme tombe.
        srv.world.set(c, LOG, 0);
        for k in 1..=7 {
            srv.world.set([c[0] + k, c[1], c[2]], leaf, w::LEAF_WILD);
        }
        assert!(srv.leaf_holds([c[0] + 6, c[1], c[2]]) && !srv.leaf_holds([c[0] + 7, c[1], c[2]]));
        for k in 1..=7 {
            srv.random_tick([c[0] + k, c[1], c[2]]);
        }
        assert_eq!(count(&srv, |b, _| b == leaf), 6);
        // Le tronc coupe, tout tombe, de proche en proche ou non.
        srv.world.set(c, AIR, 0);
        for k in 1..=6 {
            srv.random_tick([c[0] + k, c[1], c[2]]);
        }
        assert_eq!(count(&srv, |b, _| b == leaf), 0);
        // Un feuillage pose a la main reste, meme seul ; un feuillage d'une autre essence fait le pont.
        srv.world.set([c[0], c[1] + 5, c[2]], leaf, 0);
        for _ in 0..50 {
            srv.random_tick([c[0], c[1] + 5, c[2]]);
        }
        assert_eq!(srv.world.get([c[0], c[1] + 5, c[2]]), Some((leaf, 0)));
        srv.world.set(c, w::log(w::KUSU), w::AXIS_X);
        srv.world.set([c[0] + 1, c[1], c[2]], LEAVES, 0);
        srv.world.set([c[0] + 2, c[1], c[2]], leaf, w::LEAF_WILD);
        srv.random_tick([c[0] + 2, c[1], c[2]]);
        assert_eq!(srv.world.get([c[0] + 2, c[1], c[2]]).unwrap().0, leaf);
        // Un arbre abattu perd tout son feuillage, qui laisse parfois une pousse ou des batons.
        let (mut srv, c) = lab();
        srv.world.set(c, SAPLING, 8);
        assert!(srv.grow_tree(c));
        let leaves = count(&srv, |b, _| b == LEAVES);
        assert!(leaves > 40, "{leaves} feuilles de sakura");
        for y in 300..372 {
            for z in -8..24 {
                for x in -8..24 {
                    if srv.world.get([x, y, z]).is_some_and(|(b, _)| w::is_log(b)) {
                        srv.world.set([x, y, z], AIR, 0);
                    }
                }
            }
        }
        for _ in 0..3 {
            for y in 300..372 {
                for z in -8..24 {
                    for x in -8..24 {
                        srv.random_tick([x, y, z]);
                    }
                }
            }
        }
        assert_eq!(count(&srv, |b, _| b == LEAVES), 0);
        let saplings: u32 = srv.drops.iter().filter(|d| d.stack.id == SAPLING as shared::items::Id).map(|d| d.stack.n as u32).sum();
        assert!((1..=leaves as u32 / 5).contains(&saplings), "{saplings} pousses pour {leaves} feuilles");
    }

    /// Les ciseaux rendent le feuillage tel quel ; a la main, il ne laisse que ses miettes.
    #[test]
    fn shears_keep_the_leaves() {
        let (mut srv, c) = lab();
        let leaf = w::leaves(w::KEYAKI);
        for k in 0..40 {
            srv.world.set([c[0] + k % 8, c[1] + 2, c[2] + k / 8], leaf, w::LEAF_WILD);
        }
        srv.dig_tool = Some(items::SHEARS);
        for k in 0..20 {
            srv.break_block([c[0] + k % 8, c[1] + 2, c[2] + k / 8], true);
        }
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == leaf).count(), 20);
        srv.dig_tool = None;
        for k in 20..40 {
            srv.break_block([c[0] + k % 8, c[1] + 2, c[2] + k / 8], true);
        }
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == leaf).count(), 20, "rien de plus a la main");
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> (u32, std::sync::mpsc::Receiver<ServerMsg>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        (1, rx)
    }

    /// La hache ecorce d'un clic droit un tronc ou un bois : il garde son axe, la hache s'use d'un cran et l'on
    /// entend l'ecorce partir. Rien sur un tronc deja ecorce, rien sans hache, rien en aventure ; en creatif la
    /// hache ne s'use pas ; avec un bouclier dans l'autre main, il faut s'accroupir. Ecorce, le tronc retient
    /// toujours son feuillage.
    #[test]
    fn an_axe_strips_logs_and_wood() {
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        let p = [c[0] + 1, c[1], c[2]];
        let up = [p[0], p[1] + 1, p[2]];
        let axe = items::tool_id(items::AXE, 1);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(axe, 1));
        let mut dur = items::max_dur(axe);
        let state = |srv: &Server| (srv.world.get(p), srv.clients[&id].inv[0].map(|st| st.dur));
        for e in 0..w::COUNT {
            for (from, to) in [(w::log(e), w::stripped_log(e)), (w::wood(e), w::stripped_wood(e))] {
                for axis in [0, w::AXIS_X, w::AXIS_Z] {
                    srv.world.set(p, from, axis);
                    srv.use_item(id, Some((p, up)));
                    dur -= 1;
                    assert_eq!(state(&srv), (Some((to, axis)), Some(dur)), "{}", items::name(from));
                    // Deja ecorce : la hache n'a plus rien a faire.
                    srv.use_item(id, Some((p, up)));
                    assert_eq!(state(&srv), (Some((to, axis)), Some(dur)), "{}", items::name(to));
                }
            }
        }
        // Le tronc ecorce retient toujours son feuillage.
        let leaf = [p[0], p[1], p[2] + 1];
        srv.world.set(leaf, w::leaves(w::KAEDE), w::LEAF_WILD);
        assert!(srv.leaf_holds(leaf));
        srv.world.set(p, PLANKS, 0);
        assert!(!srv.leaf_holds(leaf));
        // Des planches ne s'ecorcent pas ; une pioche n'ecorce rien.
        srv.use_item(id, Some((p, up)));
        assert_eq!(state(&srv), (Some((PLANKS, 0)), Some(dur)));
        let log = w::log(w::MATSU);
        srv.world.set(p, log, w::AXIS_X);
        {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.inv[1] = Some(Stack::new(items::tool_id(items::PICK, 1), 1));
            cl.sel = 1;
        }
        srv.use_item(id, Some((p, up)));
        assert_eq!(state(&srv), (Some((log, w::AXIS_X)), Some(dur)));
        // Un bouclier dans l'autre main : la hache n'ecorce qu'accroupi.
        {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.sel = 0;
            cl.offhand = Some(Stack::new(items::SHIELD, 1));
        }
        srv.use_item(id, Some((p, up)));
        assert_eq!(state(&srv), (Some((log, w::AXIS_X)), Some(dur)), "le bouclier se leve, la hache attend");
        srv.clients.get_mut(&id).unwrap().sneaking = true;
        srv.use_item(id, Some((p, up)));
        assert_eq!(state(&srv), (Some((w::stripped_log(w::MATSU), w::AXIS_X)), Some(dur - 1)));
        // En creatif, la hache ne s'use pas ; en aventure, on ne touche a rien.
        {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.offhand = None;
            cl.sneaking = false;
            cl.mode = shared::rules::CREATIVE;
        }
        srv.world.set(p, w::wood(w::YANAGI), 0);
        srv.use_item(id, Some((p, up)));
        assert_eq!(state(&srv), (Some((w::stripped_wood(w::YANAGI), 0)), Some(dur - 1)));
        srv.clients.get_mut(&id).unwrap().mode = shared::rules::ADVENTURE;
        srv.world.set(p, w::log(w::YANAGI), 0);
        srv.use_item(id, Some((p, up)));
        assert_eq!(state(&srv), (Some((w::log(w::YANAGI), 0)), Some(dur - 1)));
        let heard = rx.try_iter().filter(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::STRIP, .. })).count();
        assert_eq!(heard, 60 + 2, "un bruit d'ecorce par tronc ecorce");
    }
}
