//! Le kumiki cote serveur (D17d ; les regles dans `shared::kumiki`) : son ecran, et « Generer » (JigsawPlacement) :
//! une piece tiree de sa reserve devant lui, puis les pieces accrochees niveau apres niveau.
use super::*;
use crate::hinagata::Model;
use shared::hinagata as hg;
use shared::kumiki::{self as kk, Joint};
use shared::proto::chat;

/// Une piece choisie : son modele, son origine, sa rotation, sa boite.
struct Piece {
    model: Model,
    origin: [i32; 3],
    rotation: u8,
    bbox: ([i32; 3], [i32; 3]),
}

/// Les kumiki d'un modele : (case dans le modele, meta, ce qu'il porte).
fn joints(model: &Model) -> Vec<([i32; 3], u8, Joint)> {
    model.cells.iter().filter(|c| c.1 == kk::KUMIKI).map(|c| (c.0, c.2, Joint::decode(c.3.as_deref().unwrap_or("")))).collect()
}

fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
}

impl Server {
    /// Un kumiki pose : vierge.
    pub(crate) fn kumiki_placed(&mut self, cell: [i32; 3]) {
        self.world.set_text(cell, &Joint::default().encode());
    }

    /// Un clic droit sur un kumiki, en creatif : son ecran s'ouvre.
    pub(crate) fn kumiki_use(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| c.mode == shared::rules::CREATIVE) else { return false };
        c.send(ServerMsg::EditKumiki { pos });
        true
    }

    /// Ce que l'ecran renvoie : les champs ; et, s'il le faut, la generation (niveaux, garder les kumiki).
    pub(crate) fn kumiki_msg(&mut self, id: u32, pos: [i32; 3], data: &str, generate: Option<(u8, bool)>) {
        if !self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) || self.world.get(pos).map(|x| x.0) != Some(kk::KUMIKI) {
            return;
        }
        self.world.set_text(pos, &Joint::decode(data).encode());
        if let Some((levels, keep)) = generate {
            match self.kumiki_generate(pos, levels.min(kk::MAX_LEVELS), keep) {
                Ok(s) => self.tell(id, &s, chat::INFO),
                Err(s) => self.tell(id, &s, chat::ERROR),
            }
        }
    }

    /// Une piece de la reserve `pool` dont un kumiki nomme `name`, qui s'accroche a `from` (meta, jointure), se pose en
    /// `at`, sans chevaucher les boites deja prises, a 128 blocs au plus du depart.
    fn kumiki_pick(&mut self, pool: &str, name: &str, at: [i32; 3], from: (u8, bool), taken: &[([i32; 3], [i32; 3])], start: [i32; 3]) -> Option<Piece> {
        let mut names = self.hinagata_pool(pool);
        shuffle(&mut names, &mut self.rng);
        for n in names {
            let Some(model) = self.hinagata_model(&n) else { continue };
            let mut rots = [0u8, 1, 2, 3];
            shuffle(&mut rots, &mut self.rng);
            for rot in rots {
                for (rel, m, j) in joints(&model) {
                    if j.name != name || !kk::can_attach(from.0, from.1, kk::turn(m, 0, rot)) {
                        continue;
                    }
                    let t = hg::transform(rel, 0, rot);
                    let origin = [at[0] - t[0], at[1] - t[1], at[2] - t[2]];
                    let bbox = hg::placed_box(origin, model.size, 0, rot);
                    let far = (0..3).step_by(2).any(|a| (bbox.0[a] - start[a]).abs() > kk::MAX_DISTANCE || (bbox.1[a] - start[a]).abs() > kk::MAX_DISTANCE);
                    if far || taken.iter().any(|b| kk::overlap(*b, bbox)) {
                        continue;
                    }
                    return Some(Piece { model: model.clone(), origin, rotation: rot, bbox });
                }
            }
        }
        None
    }

    /// « Generer » (JigsawBlockEntity.generate, JigsawPlacement.addPieces) : la piece de depart devant le kumiki, puis
    /// `levels` niveaux de pieces accrochees ; les kumiki poses deviennent leur bloc de remplacement, sauf `keep`.
    pub(crate) fn kumiki_generate(&mut self, pos: [i32; 3], levels: u8, keep: bool) -> Result<String, String> {
        let Some((kk::KUMIKI, m)) = self.world.get(pos) else { return Err(String::new()) };
        let me = Joint::decode(self.world.text(pos).unwrap_or(""));
        self.kumiki_grow(&me.pool, &me.target, kk::ahead(pos, m), levels, keep)
    }

    /// Fait pousser un assemblage depuis `start_at` (le kumiki, ou /batir kumiki) : une piece de `pool` dont un kumiki
    /// nomme `target` s'y pose, puis ses voisines, niveau par niveau.
    pub(crate) fn kumiki_grow(&mut self, pool: &str, target: &str, start_at: [i32; 3], levels: u8, keep: bool) -> Result<String, String> {
        // La piece de depart : une seule tiree de la reserve, tournee au hasard ; son kumiki nomme comme la cible se
        // pose au point de depart ; si elle n'en a pas, rien (JigsawPlacement.addPieces).
        let names = self.hinagata_pool(pool);
        let fail = || format!("Aucune pièce de « {pool} » ne s'accroche à « {target} »");
        let Some(name) = (!names.is_empty()).then(|| names[self.rng.range(0, names.len() as i32) as usize].clone()) else { return Err(fail()) };
        let Some(model) = self.hinagata_model(&name) else { return Err(fail()) };
        let rot = self.rng.range(0, 4) as u8;
        let named: Vec<[i32; 3]> = joints(&model).into_iter().filter(|j| j.2.name == target).map(|j| j.0).collect();
        let Some(rel) = (!named.is_empty()).then(|| named[self.rng.range(0, named.len() as i32) as usize]) else { return Err(fail()) };
        let t = hg::transform(rel, 0, rot);
        let origin = [start_at[0] - t[0], start_at[1] - t[1], start_at[2] - t[2]];
        let first = Piece { bbox: hg::placed_box(origin, model.size, 0, rot), model, origin, rotation: rot };
        let mut pieces = vec![first];
        let mut taken = vec![pieces[0].bbox];
        // (piece, niveau, priorite de pose) ; la plus prioritaire d'abord, dans l'ordre d'arrivee a egalite.
        let mut queue: Vec<(usize, u8, i32)> = vec![(0, 0, 0)];
        while !queue.is_empty() {
            let k = (0..queue.len()).max_by_key(|k| (queue[*k].2, std::cmp::Reverse(*k))).unwrap_or(0);
            let (pi, depth, _) = queue.remove(k);
            if depth >= levels {
                continue;
            }
            let (origin, rot) = (pieces[pi].origin, pieces[pi].rotation);
            let mut list: Vec<([i32; 3], u8, Joint)> = joints(&pieces[pi].model)
                .into_iter()
                .map(|(rel, m, j)| {
                    let t = hg::transform(rel, 0, rot);
                    ([origin[0] + t[0], origin[1] + t[1], origin[2] + t[2]], kk::turn(m, 0, rot), j)
                })
                .collect();
            shuffle(&mut list, &mut self.rng);
            list.sort_by_key(|j| std::cmp::Reverse(j.2.select_priority));
            for (wp, wm, j) in list {
                if j.pool.trim().is_empty() || j.pool.trim() == kk::EMPTY {
                    continue;
                }
                let at = kk::ahead(wp, wm);
                if taken.iter().any(|b| (0..3).all(|a| at[a] >= b.0[a] && at[a] < b.1[a])) {
                    continue;
                }
                if let Some(p) = self.kumiki_pick(&j.pool, &j.target, at, (wm, j.rollable), &taken, start_at) {
                    taken.push(p.bbox);
                    pieces.push(p);
                    queue.push((pieces.len() - 1, depth + 1, j.place_priority));
                }
            }
        }
        let mut rng = Rng::new(self.rng.next() as u64);
        for p in &pieces {
            self.model_place(&p.model, p.origin, 0, p.rotation, 1.0, &mut rng, true);
        }
        if !keep {
            for p in &pieces {
                for (rel, _, j) in joints(&p.model) {
                    let t = hg::transform(rel, 0, p.rotation);
                    self.world.set([p.origin[0] + t[0], p.origin[1] + t[1], p.origin[2] + t[2]], j.final_block(), 0);
                }
            }
        }
        Ok(format!("{} pièce{} posée{}", pieces.len(), if pieces.len() > 1 { "s" } else { "" }, if pieces.len() > 1 { "s" } else { "" }))
    }

    /// EPICUBE_DEMO=kumiki : deux pieces gardees (une salle et un couloir), un kumiki qui les assemble sur deux niveaux.
    pub(crate) fn demo_kumiki(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -16..=16 {
            for dz in -2..=30 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::GRASS, 0);
                for y in 0..8 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], AIR, 0);
                }
            }
        }
        let (salle, couloir) = demo_pieces();
        self.hinagata.insert("epicube:demo/salles/salle".into(), salle);
        self.hinagata.insert("epicube:demo/couloirs/couloir".into(), couloir);
        let at = [o[0], o[1], o[2] + 3];
        self.world.set(at, kk::KUMIKI, kk::meta(4, 0));
        self.world.set_text(at, &Joint { target: "entree".into(), pool: "demo/salles".into(), ..Default::default() }.encode());
        let _ = self.kumiki_generate(at, 2, false);
        self.time = 6000.0 / 24000.0;
    }
}

/// Les pieces de la demonstration : une salle de 5 x 4 x 5 (planches, toit) avec une entree au sud et une sortie au
/// nord ; un couloir de 3 x 4 x 4 avec un bout de chaque cote.
fn demo_pieces() -> (Model, Model) {
    let joint = |name: &str, target: &str, pool: &str| Some(Joint { name: name.into(), target: target.into(), pool: pool.into(), final_state: String::new(), ..Default::default() }.encode());
    let room = |size: [i32; 3], wall: blocks::B| {
        let mut cells = Vec::new();
        for x in 0..size[0] {
            for y in 0..size[1] {
                for z in 0..size[2] {
                    let edge = x == 0 || x == size[0] - 1 || z == 0 || z == size[2] - 1;
                    let b = if y == 0 || y == size[1] - 1 || (edge && (y == 1 || x == 0 || x == size[0] - 1)) { wall } else { AIR };
                    cells.push(([x, y, z], b, 0u8, None, None, 0u64));
                }
            }
        }
        cells
    };
    let mut salle = room([5, 4, 5], blocks::PLANKS);
    let set = |cells: &mut Vec<_>, p: [i32; 3], b: blocks::B, m: u8, t: Option<String>| {
        if let Some(c) = cells.iter_mut().find(|c: &&mut ([i32; 3], blocks::B, u8, Option<String>, Option<Vec<Slot>>, u64)| c.0 == p) {
            *c = (p, b, m, t, None, 0);
        }
    };
    set(&mut salle, [2, 1, 0], kk::KUMIKI, kk::meta(5, 0), joint("entree", "", kk::EMPTY));
    set(&mut salle, [2, 1, 4], kk::KUMIKI, kk::meta(4, 0), joint("sortie", "bout", "demo/couloirs"));
    set(&mut salle, [2, 2, 0], AIR, 0, None);
    set(&mut salle, [2, 2, 4], AIR, 0, None);
    let mut couloir = room([3, 4, 4], blocks::STONE);
    set(&mut couloir, [1, 1, 0], kk::KUMIKI, kk::meta(5, 0), joint("bout", "", kk::EMPTY));
    set(&mut couloir, [1, 1, 3], kk::KUMIKI, kk::meta(4, 0), joint("bout2", "entree", "demo/salles"));
    set(&mut couloir, [1, 2, 0], AIR, 0, None);
    set(&mut couloir, [1, 2, 3], AIR, 0, None);
    (Model { size: [5, 4, 5], author: String::new(), cells: salle, mobs: Vec::new() }, Model { size: [3, 4, 4], author: String::new(), cells: couloir, mobs: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D17d : pose en creatif, ecran ; « Generer » pose la salle devant le kumiki, puis le couloir et une seconde
    /// salle ; les kumiki deviennent de l'air ; sans piece qui s'accroche, rien ; hors creatif, rien.
    #[test]
    fn the_kumiki_assembles_pieces() {
        let mut srv = Server::new(7, None);
        for cx in -1..=2 {
            for cz in -1..=3 {
                srv.world.ensure((cx, cz));
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 201.0, 8.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        let (salle, couloir) = demo_pieces();
        srv.hinagata.insert("epicube:demo/salles/salle".into(), salle);
        srv.hinagata.insert("epicube:demo/couloirs/couloir".into(), couloir);
        let at = [8, 200, 4];
        srv.world.set(at, kk::KUMIKI, kk::meta(4, 0));
        srv.kumiki_placed(at);
        assert!(srv.kumiki_use(1, at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::EditKumiki { pos } if pos == at)));
        // Sans piece qui s'accroche : rien.
        let none = Joint { target: "inconnu".into(), pool: "demo/salles".into(), ..Default::default() };
        srv.kumiki_msg(1, at, &none.encode(), Some((2, false)));
        assert!(srv.world.get([8, 200, 5]).is_some_and(|x| x.0 == AIR));
        // La salle devant lui, son entree a la case devant le kumiki ; puis le couloir, puis une seconde salle.
        let j = Joint { target: "entree".into(), pool: "demo/salles".into(), ..Default::default() };
        srv.kumiki_msg(1, at, &j.encode(), Some((2, false)));
        let count = |srv: &Server, b: blocks::B| {
            let mut n = 0;
            for x in -48..64 {
                for z in -48..64 {
                    for y in 199..206 {
                        n += (srv.world.get([x, y, z]).map(|q| q.0) == Some(b)) as usize;
                    }
                }
            }
            n
        };
        assert!(count(&srv, blocks::PLANKS) >= 2 * 50, "deux salles : {}", count(&srv, blocks::PLANKS));
        assert!(count(&srv, blocks::STONE) >= 20, "un couloir");
        // Les kumiki poses sont devenus de l'air (celui qu'on a clique reste, sauf si la salle tiree l'a recouvert).
        assert!(count(&srv, kk::KUMIKI) <= 1);
        assert_eq!(srv.world.get([8, 200, 5]).map(|x| x.0), Some(AIR));
        // Garder les kumiki : ils restent.
        let at2 = [8, 200, 140];
        srv.world.ensure((0, 8));
        srv.world.set(at2, kk::KUMIKI, kk::meta(4, 0));
        srv.world.set_text(at2, &j.encode());
        assert!(srv.kumiki_generate(at2, 0, true).is_ok());
        assert!(srv.world.get([8, 200, 141]).is_some_and(|x| x.0 == kk::KUMIKI));
        // G25 : /batir kumiki fait pousser le meme assemblage depuis un point ; /batir gabarit pose une piece.
        for cx in -1..=3 {
            for cz in 3..=9 {
                srv.world.ensure((cx, cz));
            }
        }
        let near = |srv: &Server, b: blocks::B, c: [i32; 3]| {
            let mut n = 0;
            for x in c[0] - 30..c[0] + 30 {
                for z in c[2] - 30..c[2] + 30 {
                    for y in 199..206 {
                        n += (srv.world.get([x, y, z]).map(|q| q.0) == Some(b)) as usize;
                    }
                }
            }
            n
        };
        assert!(srv.cmd_place(1, &["kumiki", "demo/salles", "inconnu", "1", "8", "200", "80"]).is_err());
        let said = srv.cmd_place(1, &["kumiki", "demo/salles", "entree", "1", "8", "200", "80"]).unwrap();
        assert!(said.contains("pièces posées"), "{said}");
        assert!(near(&srv, blocks::PLANKS, [8, 200, 80]) >= 50, "une salle");
        assert!(near(&srv, blocks::STONE, [8, 200, 80]) >= 10, "un couloir");
        assert!(srv.cmd_place(1, &["gabarit", "rien"]).is_err());
        let stones = near(&srv, blocks::STONE, [40, 200, 130]);
        srv.cmd_place(1, &["gabarit", "demo/couloirs/couloir", "40", "200", "130", "90", "gauche_droite", "1", "7"]).unwrap();
        assert!(near(&srv, blocks::STONE, [40, 200, 130]) > stones);
        assert!(srv.cmd_place(1, &["gabarit", "demo/couloirs/couloir", "40", "200", "130", "45"]).is_err(), "rotation inconnue");
        // Hors creatif : l'ecran ne s'ouvre pas, les champs ne changent pas.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        assert!(!srv.kumiki_use(1, at));
        srv.kumiki_msg(1, at, &Joint::default().encode(), None);
        assert_eq!(Joint::decode(srv.world.text(at).unwrap()).target, "entree");
    }
}
