//! Les cartes ezu (les regles dans `shared::ezu`) : le serveur garde les cartes dans `ezu.bin` a cote du monde, en
//! fait une d'un ezu vierge que l'on utilise, dessine celles que l'on tient a chaque tick, donne une nouvelle carte a
//! l'ezu agrandi, et envoie a chacun les colonnes nouvelles des cartes qu'il porte et leurs marques.
use super::*;
use shared::ezu::{self, MapData};

/// Le fichier des cartes, a cote du monde.
const FILE: &str = "ezu.bin";

/// Une carte, et ce qui en a change : le numero de revision de chaque colonne.
pub(crate) struct Map {
    pub(crate) data: MapData,
    cols: Vec<u32>,
    rev: u32,
}

impl Map {
    fn new(data: MapData) -> Map {
        Map { data, cols: vec![1; ezu::SIZE], rev: 1 }
    }
}

/// Toutes les cartes de la partie (MapId), et le prochain numero.
#[derive(Default)]
pub(crate) struct Maps {
    next: u32,
    pub(crate) all: HashMap<u32, Map>,
}

/// Les cartes gardees dans la sauvegarde.
pub(crate) fn load(dir: &Option<PathBuf>) -> Maps {
    let Some(data) = dir.as_ref().and_then(|d| std::fs::read(d.join(FILE)).ok()) else { return Maps::default() };
    let (next, list) = bincode::deserialize::<(u32, Vec<(u32, MapData)>)>(&data).unwrap_or_default();
    Maps { next, all: list.into_iter().filter(|(_, m)| m.px.len() == ezu::SIZE * ezu::SIZE).map(|(k, m)| (k, Map::new(m))).collect() }
}

/// Ce que porte un joueur : les numeros des ezu dessines de son sac et de sa main gauche.
fn carried(c: &Client) -> Vec<u32> {
    let mut ids: Vec<u32> = c.inv.iter().chain(std::iter::once(&c.offhand)).flatten().filter(|s| s.id == items::EZU && s.art & ezu::GROW == 0).map(|s| s.art as u32).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

impl Server {
    /// Ecrit les cartes a cote du monde.
    pub(crate) fn save_ezu(&self) {
        let Some(dir) = &self.save_dir else { return };
        if self.maps.all.is_empty() {
            return;
        }
        let mut list: Vec<(u32, &MapData)> = self.maps.all.iter().map(|(k, m)| (*k, &m.data)).collect();
        list.sort_by_key(|x| x.0);
        if let Ok(body) = bincode::serialize(&(self.maps.next, list)) {
            if let Err(e) = disque::ecrire_en_gardant(&dir.join(FILE), &body) {
                eprintln!("Echec de la sauvegarde des ezu : {e}");
            }
        }
    }

    /// Une carte neuve : son numero.
    pub(crate) fn new_map(&mut self, data: MapData) -> u32 {
        let id = self.maps.next;
        self.maps.next += 1;
        self.maps.all.insert(id, Map::new(data));
        id
    }

    /// Le clic droit d'un ezu vierge : il devient un ezu dessine autour de soi, a l'echelle 1:1 (EmptyMapItem.use).
    /// Un seul d'une pile ; l'ezu dessine va dans le sac, ou tombe a terre.
    pub(crate) fn ezu_use(&mut self, id: u32) -> bool {
        let dim = self.dim;
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == items::EZU_SHIRO) else { return false };
        let (pos, creative) = (c.pos, c.mode == shared::rules::CREATIVE);
        let map = self.new_map(MapData::fresh(pos[0].floor() as i32, pos[2].floor() as i32, 0, dim));
        let drawn = Stack { art: map as u64, ..Stack::new(items::EZU, 1) };
        let Some(c) = self.clients.get_mut(&id) else { return false };
        c.inv_dirty = true;
        if st.n > 1 || creative {
            if !creative {
                c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
            }
            self.give(id, drawn);
        } else {
            c.inv[c.sel] = Some(drawn);
        }
        let at = [pos[0].floor() as i32, pos[1].floor() as i32 + 1, pos[2].floor() as i32];
        self.sound(at, shared::proto::sound::EZU, 0);
        true
    }

    /// A chaque tick, dans ce monde : chacun dessine les cartes de ce monde qu'il tient en main (MapItem.update) ;
    /// tous les dix ticks, l'ezu agrandi recoit sa nouvelle carte et chacun recoit les colonnes nouvelles des cartes
    /// qu'il porte ; tous les cinq, leurs marques.
    pub(crate) fn tick_ezu(&mut self) {
        let dim = self.dim;
        let ceiling = dim == 1;
        let world = &self.world;
        let ground = |x: i32, z: i32| world.map_column(x, z);
        for c in self.clients.values_mut().filter(|c| c.ready && !c.dead && c.dim == dim) {
            c.ezu_step = c.ezu_step.wrapping_add(1);
            let held = [c.inv[c.sel], c.offhand];
            for st in held.into_iter().flatten().filter(|s| s.id == items::EZU && s.art & ezu::GROW == 0) {
                let Some(m) = self.maps.all.get_mut(&(st.art as u32)).filter(|m| m.data.dim == dim) else { continue };
                let changed = ezu::explore(&mut m.data, c.pos[0], c.pos[2], c.ezu_step, ceiling, &ground);
                if !changed.is_empty() {
                    m.rev += 1;
                    for x in changed {
                        m.cols[x] = m.rev;
                    }
                }
            }
        }
        if self.tick % 10 == 3 {
            self.grow_maps();
            self.send_maps();
        }
        if self.tick % 5 == 1 {
            self.send_marks();
        }
    }

    /// L'ezu agrandi (sa parure porte `ezu::GROW`) recoit sa nouvelle carte, une echelle de plus
    /// (MapItem.scaleMap) ; celui qui ne peut plus l'etre redevient tel quel.
    fn grow_maps(&mut self) {
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in ids {
            let Some(c) = self.clients.get(&id) else { continue };
            let slots: Vec<usize> = (0..=c.inv.len()).filter(|k| c.inv.get(*k).copied().unwrap_or(c.offhand).is_some_and(|s| s.id == items::EZU && s.art & ezu::GROW != 0)).collect();
            for k in slots {
                let Some(c) = self.clients.get(&id) else { break };
                let Some(st) = c.inv.get(k).copied().unwrap_or(c.offhand) else { continue };
                let old = (st.art & !ezu::GROW) as u32;
                let art = match self.maps.all.get(&old).map(|m| m.data.clone()) {
                    Some(m) if m.scale < ezu::MAX_SCALE && !m.locked => self.new_map(m.scaled()) as u64,
                    _ => old as u64,
                };
                let Some(c) = self.clients.get_mut(&id) else { break };
                let slot = if k < c.inv.len() { &mut c.inv[k] } else { &mut c.offhand };
                *slot = Some(Stack { art, ..st });
                c.inv_dirty = true;
            }
        }
    }

    /// Les colonnes nouvelles des cartes que chacun porte (toutes, la premiere fois).
    fn send_maps(&mut self) {
        for c in self.clients.values_mut().filter(|c| c.ready) {
            for id in carried(c) {
                let Some(m) = self.maps.all.get(&id) else { continue };
                let seen = c.ezu_seen.get(&id).copied();
                if seen == Some(m.rev) {
                    continue;
                }
                let new: Vec<usize> = (0..ezu::SIZE).filter(|x| seen.is_none_or(|s| m.cols[*x] > s)).collect();
                c.ezu_seen.insert(id, m.rev);
                let (Some(&x0), Some(&x1)) = (new.first(), new.last()) else { continue };
                let w = x1 + 1 - x0;
                let data = ezu::pack(&m.data.px, x0, w);
                c.send(ServerMsg::Ezu { id, scale: m.data.scale, locked: m.data.locked, x0: x0 as u8, w: w as u8, data });
            }
        }
    }

    /// Les marques des cartes que chacun porte : ceux qui portent la meme carte, dans son monde
    /// (MapItemSavedData.tickCarriedBy).
    fn send_marks(&mut self) {
        let carriers: Vec<(Vec<u32>, u8, [f64; 3], f64)> = self.clients.values().filter(|c| c.ready && !c.dead).map(|c| (carried(c), c.dim, c.pos, c.yaw)).collect();
        let tick = self.tick;
        for c in self.clients.values_mut().filter(|c| c.ready) {
            for id in carried(c) {
                let Some(m) = self.maps.all.get(&id) else { continue };
                let spin = (m.data.dim == 1).then_some(tick);
                let marks: Vec<[u8; 4]> = carriers.iter().filter(|k| k.1 == m.data.dim && k.0.contains(&id)).filter_map(|k| ezu::mark(&m.data, k.2[0], k.2[2], k.3, spin)).collect();
                if c.ezu_marks.get(&id) != Some(&marks) {
                    c.ezu_marks.insert(id, marks.clone());
                    c.send(ServerMsg::EzuMarks { id, marks });
                }
            }
        }
    }

    /// Les cartes pour la photo : un paysage varie (une colline, un etang, un chemin), et l'ezu deja dessine en main.
    pub(crate) fn demo_ezu(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -12..=24 {
            for x in -16..=16 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let pond = (x - 6) * (x - 6) + (z - 10) * (z - 10) < 20;
                self.world.set(p, if pond { blocks::WATER } else if x == -3 { blocks::SAND } else { blocks::GRASS }, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for z in 14i32..22 {
            for x in -14i32..-6 {
                let h = 4 - ((x + 10).abs().max((z - 18).abs()));
                for dy in 0..h {
                    self.world.set([o[0] + x, o[1] + dy, o[2] + z], blocks::STONE, 0);
                }
            }
        }
        // La carte de la photo, la premiere : dessinee d'un coup autour du point d'apparition.
        let map = MapData::fresh(o[0], o[2], 0, 0);
        for cx in (map.center[0] - 64) >> 4..=(map.center[0] + 63) >> 4 {
            for cz in (map.center[1] - 64) >> 4..=(map.center[1] + 63) >> 4 {
                self.world.ensure((cx, cz));
            }
        }
        let id = self.new_map(map);
        let world = &self.world;
        if let Some(m) = self.maps.all.get_mut(&id) {
            for step in 0..16 {
                ezu::explore(&mut m.data, o[0] as f64 + 0.5, o[2] as f64 + 0.5, step, false, &|x: i32, z: i32| world.map_column(x, z));
            }
        }
        self.time = 5000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D14b : l'ezu vierge devient une carte autour de soi ; elle se dessine en main et part au client par colonnes ;
    /// les marques ; la copie garde le numero ; l'agrandissement donne une nouvelle carte ; la sauvegarde.
    #[test]
    fn the_ezu_maps_the_world() {
        let dir = std::env::temp_dir().join(format!("epicube_ezu_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut srv = Server::new(7, Some(dir.clone()));
        for cx in -2..2 {
            for cz in -2..2 {
                srv.world.ensure((cx, cz));
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 200.0, 8.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(items::EZU_SHIRO, 2));
        srv.clients.insert(1, c);
        assert!(srv.ezu_use(1));
        let c = &srv.clients[&1];
        assert_eq!(c.inv[0].map(|s| (s.id, s.n)), Some((items::EZU_SHIRO, 1)));
        let drawn = c.inv.iter().flatten().find(|s| s.id == items::EZU).copied().unwrap();
        let mid = drawn.art as u32;
        assert_eq!(srv.maps.all[&mid].data.center, [0, 0]);
        // La seconde : elle prend la place de l'ezu vierge.
        assert!(srv.ezu_use(1));
        assert_eq!(srv.clients[&1].inv[0].map(|s| (s.id, s.art)), Some((items::EZU, mid as u64 + 1)));
        // Tenue seize ticks, la carte se dessine ; le client en recoit tout, puis seulement ce qui change.
        let sel = srv.clients[&1].inv.iter().position(|s| s.is_some_and(|s| s.art == mid as u64 && s.id == items::EZU)).unwrap();
        srv.clients.get_mut(&1).unwrap().sel = sel;
        for _ in 0..16 {
            srv.tick += 1;
            srv.tick_ezu();
        }
        srv.send_maps();
        let m = &srv.maps.all[&mid].data;
        let (o, p) = m.pixel(8, 8).unwrap();
        let top = srv.world.map_column(8, 8).unwrap();
        assert_eq!(m.px[p * ezu::SIZE + o] & 0x3fff, top.0);
        let mut px = vec![0u16; ezu::SIZE * ezu::SIZE];
        let mut marks = None;
        for msg in rx.try_iter() {
            match msg {
                ServerMsg::Ezu { id, x0, w, data, .. } if id == mid => assert!(ezu::unpack(&mut px, x0 as usize, w as usize, &data)),
                ServerMsg::EzuMarks { id, marks: k } if id == mid => marks = Some(k),
                _ => {}
            }
        }
        assert_eq!(px, srv.maps.all[&mid].data.px);
        assert_eq!(marks.map(|k| k.len()), Some(1), "sa propre fleche");
        // Plus rien de neuf : rien n'est renvoye.
        srv.send_maps();
        assert!(!rx.try_iter().any(|m| matches!(m, ServerMsg::Ezu { .. })));
        // Un bloc change sous ses yeux : sa colonne repart.
        let y = top.1 + 1;
        srv.world.set([8, y, 8], blocks::PLANKS, 0);
        for _ in 0..16 {
            srv.tick += 1;
            srv.tick_ezu();
        }
        srv.send_maps();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Ezu { w, .. } if w < 128)));
        // L'agrandissement : une nouvelle carte, une echelle de plus.
        srv.clients.get_mut(&1).unwrap().inv[sel] = Some(Stack { art: mid as u64 | ezu::GROW, ..Stack::new(items::EZU, 1) });
        srv.grow_maps();
        let grown = srv.clients[&1].inv[sel].unwrap();
        assert_ne!(grown.art as u32, mid);
        assert_eq!(srv.maps.all[&(grown.art as u32)].data.scale, 1);
        // La sauvegarde : relue, les memes cartes.
        srv.save_ezu();
        let back = load(&Some(dir.clone()));
        assert_eq!(back.next, srv.maps.next);
        assert_eq!(back.all[&mid].data, srv.maps.all[&mid].data);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
