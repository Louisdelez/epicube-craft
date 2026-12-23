//! Les cartes ezu (les regles dans `shared::ezu`) : le serveur garde les cartes dans `ezu.bin` a cote du monde, en
//! fait une d'un ezu vierge que l'on utilise, dessine celles que l'on tient a chaque tick, donne une nouvelle carte a
//! l'ezu agrandi ou fige, marque les bannieres (et les efface quand elles s'en vont), et envoie a chacun les colonnes
//! nouvelles des cartes qu'il porte et leurs marques.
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
    pub(crate) fn new(data: MapData) -> Map {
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
    let Some(data) = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(FILE))) else { return Maps::default() };
    let (next, list) = bincode::deserialize::<(u32, Vec<(u32, MapData)>)>(&data).unwrap_or_default();
    Maps { next, all: list.into_iter().filter(|(_, m)| m.px.len() == ezu::SIZE * ezu::SIZE).map(|(k, m)| (k, Map::new(m))).collect() }
}

/// La couleur d'une banniere posee, debout ou au mur.
fn banner_color(b: shared::blocks::B) -> Option<u8> {
    shared::dyes::banner_color(b).or_else(|| shared::dyes::wall_banner_color(b))
}

/// Ce que porte un joueur : les numeros des ezu dessines de son sac, de sa main gauche et de ses atlas.
fn carried(c: &Client, bags: &HashMap<u64, Vec<Stack>>) -> Vec<u32> {
    let sac = c.inv.iter().chain(std::iter::once(&c.offhand)).flatten();
    let atlas = sac.clone().filter(|s| s.id == shared::apport::ATLAS).filter_map(|s| bags.get(&s.art)).flatten();
    let mut ids: Vec<u32> = sac.chain(atlas).filter(|s| s.id == items::EZU && s.art & ezu::GROW == 0).map(|s| s.art as u32).collect();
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
            disque::ecrire_en_gardant_plus_tard(dir.join(FILE), body);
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
        if shared::terre::globe(dim) && shared::planete::globe::au_coeur(pos[2]) {
            return false;
        }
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

    /// Le clic droit d'un ezu dessine sur une banniere posee dans sa carte, dans son monde : il la marque, ou l'efface
    /// (MapItem.useOn). Vrai s'il a servi.
    pub(crate) fn ezu_banner(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) -> bool {
        let Some((pos, _)) = target.filter(|(p, _)| self.in_reach(id, *p)) else { return false };
        let Some(color) = self.world.get(pos).and_then(|(b, _)| banner_color(b)) else { return false };
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]).filter(|s| s.id == items::EZU && s.art >> 32 == 0) else { return false };
        let dim = self.dim;
        let Some(m) = self.maps.all.get_mut(&(st.art as u32)).filter(|m| m.data.dim == dim) else { return false };
        m.data.toggle_banner(ezu::Banner { pos, color })
    }

    /// A chaque tick, dans ce monde : chacun dessine les cartes de ce monde qu'il tient en main (MapItem.update) ;
    /// tous les dix ticks, l'ezu agrandi recoit sa nouvelle carte et chacun recoit les colonnes nouvelles des cartes
    /// qu'il porte ; tous les cinq, leurs marques.
    pub(crate) fn tick_ezu(&mut self) {
        let dim = self.dim;
        let ceiling = shared::terre::plafond(dim);
        let world = &self.world;
        let ground = |x: i32, z: i32| world.map_column(x, z);
        for c in self.clients.values_mut().filter(|c| c.ready && !c.dead && c.dim == dim) {
            c.ezu_step = c.ezu_step.wrapping_add(1);
            let held = [c.inv[c.sel], c.offhand];
            // L'atlas tenu dessine sa page ouverte.
            let page = c.gestes.page.filter(|_| held.iter().flatten().any(|s| s.id == shared::apport::ATLAS));
            for k in held.into_iter().flatten().filter(|s| s.id == items::EZU && s.art & ezu::GROW == 0).map(|s| s.art as u32).chain(page) {
                let Some(m) = self.maps.all.get_mut(&k).filter(|m| m.data.dim == dim) else { continue };
                let changed = ezu::explore(&mut m.data, c.pos[0], c.pos[2], c.ezu_step, ceiling, &ground);
                // Les bannieres marquees qui ne sont plus la s'effacent (MapItemSavedData.checkBanners).
                if c.ezu_step % 20 == 0 {
                    m.data.banners.retain(|b| b.color >= ezu::FIXED || world.get(b.pos).is_none_or(|(x, _)| banner_color(x) == Some(b.color)));
                }
                if !changed.is_empty() {
                    m.rev += 1;
                    for x in changed {
                        m.cols[x] = m.rev;
                    }
                }
            }
        }
        if self.tick % 20 == 7 {
            self.draw_treasure_maps();
        }
        if self.tick % 10 == 3 {
            self.settle_maps();
            self.send_maps();
        }
        if self.tick % 5 == 1 {
            self.send_marks();
        }
    }

    /// Les cartes au tresor (`ezu::TREASURE`) que l'on vient de trouver se tracent (ExplorationMapFunction) : vers le
    /// plus proche coffre des wako a 50 chunks de celui qui la porte, a l'echelle 1:2, l'apercu de ses eaux et la
    /// croix rouge ; sans coffre a portee (ou hors du monde d'en haut), un ezu vierge.
    pub(crate) fn draw_treasure_maps(&mut self) {
        let dim = self.dim;
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in ids {
            let Some(c) = self.clients.get(&id).filter(|c| c.ready && c.dim == dim) else { continue };
            let pos = c.pos;
            let slots: Vec<usize> = (0..=c.inv.len()).filter(|k| {
                let st = if *k < c.inv.len() { c.inv[*k] } else { c.offhand };
                st.is_some_and(|s| s.id == items::EZU_SHIRO && s.art & ezu::TREASURE != 0)
            }).collect();
            for k in slots {
                let (x, z) = (pos[0].floor() as i32, pos[2].floor() as i32);
                // G7 : le genre de la carte (le coffre des wako, ou l'ouvrage d'une carte d'explorateur), cherche a 50
                // chunks pour le coffre, a 100 pour les autres (search_radius) ; un village, de son style.
                let Some(c) = self.clients.get(&id) else { break };
                let art = if k < c.inv.len() { c.inv[k] } else { c.offhand }.map_or(0, |s| s.art);
                let kind = ezu::kind_of(art);
                let reach = if kind == ezu::BURIED { 800 } else { 1600 };
                let st = self.chart_explorer(art, x, z, dim, ezu::explorer_scale(kind), None, reach);
                let Some(c) = self.clients.get_mut(&id) else { break };
                let slot = if k < c.inv.len() { &mut c.inv[k] } else { &mut c.offhand };
                *slot = Some(st);
                c.inv_dirty = true;
            }
        }
    }

    /// G7 : la carte d'explorateur d'un ezu vierge `art`, tracee depuis (x, z) vers le plus proche ouvrage de son
    /// genre a `reach` blocs, a l'echelle `scale`, marquee de son embleme (ou de `mark`) ; sans ouvrage, un ezu vierge
    /// (ExplorationMapFunction ; G100 : la fonction d'objet `exploration_map`).
    pub(crate) fn chart_explorer(&mut self, art: u64, x: i32, z: i32, dim: shared::terre::Terre, scale: u8, mark: Option<u8>, reach: i32) -> Stack {
        let seed = self.world.graine();
        let kind = ezu::kind_of(art);
        let (set, style) = ezu::explorer_set(kind);
        // G92 : l'ezu d'un campement d'un pays cherche un campement de ce pays.
        let pays = ezu::camp_variant(art).map(|v| shared::nojuku::VARIANTS[v]);
        let target = (dim == shared::terre::JAPON && seed.deep()).then(|| shared::structures::sites_in(seed, &[set], x, z, reach).into_iter().find(|l| style.is_none_or(|s| l.style == s) && pays.is_none_or(|p| l.pays == p)).map(|l| l.site)).flatten();
        match target {
            Some(t) => {
                let mut data = MapData::fresh(t.x, t.z, scale, dim);
                data.preview(|x, z| {
                    use shared::pays::Pays::*;
                    let p = shared::gen::pays_at(seed, x, z);
                    p.is_ocean() || matches!(p, River | FrozenRiver | Swamp | MangroveSwamp)
                });
                let mark = mark.unwrap_or(if kind == ezu::BURIED { ezu::TARGET_X } else { ezu::STRUCTURE + kind });
                data.banners.push(ezu::Banner { pos: [t.x, t.y, t.z], color: ezu::FIXED + mark });
                let map = self.new_map(data);
                // Elle porte le nom de ce qu'elle montre (son item_name), comme un nom donne.
                let label = ezu::camp_variant(art).map_or(ezu::explorer_name(kind), ezu::camp_name).to_string();
                let key = shared::nafuda::key(&label);
                self.names.entry(key).or_insert(label);
                Stack { art: map as u64, name: key, ..Stack::new(items::EZU, 1) }
            }
            None => Stack::new(items::EZU_SHIRO, 1),
        }
    }

    /// L'ezu agrandi (sa parure porte `ezu::GROW`) recoit sa nouvelle carte, une echelle de plus
    /// (MapItem.scaleMap) ; l'ezu fige (`ezu::LOCK`), sa copie figee (MapItem.lockMap). Celui qui ne peut plus l'etre
    /// redevient tel quel.
    fn settle_maps(&mut self) {
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in ids {
            let Some(c) = self.clients.get(&id) else { continue };
            let slots: Vec<usize> = (0..=c.inv.len()).filter(|k| c.inv.get(*k).copied().unwrap_or(c.offhand).is_some_and(|s| s.id == items::EZU && s.art >> 32 != 0)).collect();
            for k in slots {
                let Some(c) = self.clients.get(&id) else { break };
                let Some(st) = c.inv.get(k).copied().unwrap_or(c.offhand) else { continue };
                let old = st.art as u32;
                let art = match self.maps.all.get(&old).map(|m| m.data.clone()) {
                    Some(m) if st.art & ezu::GROW != 0 && m.scale < ezu::MAX_SCALE && !m.locked => self.new_map(m.scaled()) as u64,
                    Some(m) if st.art & ezu::LOCK != 0 && !m.locked => self.new_map(m.locked_copy()) as u64,
                    _ => old as u64,
                };
                let Some(c) = self.clients.get_mut(&id) else { break };
                let slot = if k < c.inv.len() { &mut c.inv[k] } else { &mut c.offhand };
                *slot = Some(Stack { art, ..st });
                c.inv_dirty = true;
            }
        }
    }

    /// G24 : les ezu exposes dans les tokonoma des chunks a `r` chunks de `p` : leur place, leur carte, leur meta.
    /// G105 : les tokonoma sont des entites (voir `kakeru`).
    pub(crate) fn framed_maps(&self, p: [f64; 3], r: i32) -> Vec<([i32; 3], u32, u8)> {
        let (cx, cz) = ((p[0].floor() as i32) >> 4, (p[2].floor() as i32) >> 4);
        self.mobs
            .iter()
            .filter(|m| shared::kakeru::frame(m.kind) && !m.dead)
            .filter_map(|m| {
                let d = m.kazari.as_deref()?;
                let st = m.hand.filter(|s| s.id == items::EZU)?;
                let near = ((d.cell[0] >> 4) - cx).abs() <= r && ((d.cell[2] >> 4) - cz).abs() <= r;
                near.then_some((d.cell, st.art as u32, d.meta))
            })
            .collect()
    }

    /// G24 : ce que chacun regarde : les cartes qu'il porte et celles exposees autour de lui (dans la portee des
    /// cadres, ItemFrame : 10 chunks, sans depasser ce qu'il voit) ; et toutes les cartes exposees vues.
    fn watched_maps(&self) -> (HashMap<u32, Vec<u32>>, Vec<([i32; 3], u32, u8)>) {
        let mut all: Vec<([i32; 3], u32, u8)> = Vec::new();
        let mut each = HashMap::new();
        for (id, c) in self.clients.iter().filter(|(_, c)| c.ready) {
            let mut ids = carried(c, &self.bags);
            if c.dim == self.dim {
                for f in self.framed_maps(c.pos, c.view.clamp(1, 10)) {
                    ids.push(f.1);
                    if !all.iter().any(|g| g.0 == f.0) {
                        all.push(f);
                    }
                }
            }
            ids.sort_unstable();
            ids.dedup();
            each.insert(*id, ids);
        }
        (each, all)
    }

    /// Les colonnes nouvelles des cartes que chacun porte ou voit exposees (toutes, la premiere fois).
    fn send_maps(&mut self) {
        let (mut watched, _) = self.watched_maps();
        for (cid, c) in self.clients.iter_mut().filter(|(_, c)| c.ready) {
            for id in watched.remove(cid).unwrap_or_default() {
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
                c.send(ServerMsg::Ezu { id, scale: m.data.scale, locked: m.data.locked, lieu: m.data.latlon(), x0: x0 as u8, w: w as u8, data });
            }
        }
    }

    /// Les marques des cartes que chacun porte : ceux qui portent la meme carte, dans son monde
    /// (MapItemSavedData.tickCarriedBy).
    fn send_marks(&mut self) {
        let carriers: Vec<(Vec<u32>, shared::terre::Terre, [f64; 3], f64)> = self.clients.values().filter(|c| c.ready && !c.dead).map(|c| (carried(c, &self.bags), c.dim, c.pos, c.yaw)).collect();
        let tick = self.tick;
        let dim = self.dim;
        let (mut watched, frames) = self.watched_maps();
        for (cid, c) in self.clients.iter_mut().filter(|(_, c)| c.ready) {
            for id in watched.remove(cid).unwrap_or_default() {
                let Some(m) = self.maps.all.get(&id) else { continue };
                let spin = (shared::terre::plafond(m.data.dim)).then_some(tick);
                let mut marks = m.data.banner_marks();
                marks.extend(carriers.iter().filter(|k| k.1 == m.data.dim && k.0.contains(&id)).filter_map(|k| ezu::mark(&m.data, k.2[0], k.2[2], k.3, spin)));
                // G24 : les tokonoma ou elle est exposee, tournees comme elles regardent (MapItemSavedData,
                // frameMarkers) ; dans la carte seulement.
                for (pos, _, meta) in frames.iter().filter(|f| f.1 == id && m.data.dim == dim) {
                    let d = shared::tokonoma::face(*meta);
                    let yaw = if d[1] != 0 { std::f64::consts::FRAC_PI_2 } else { (d[0] as f64).atan2(d[2] as f64) };
                    if let Some([ezu::PLAYER, x, z, rot]) = ezu::mark(&m.data, pos[0] as f64 + 0.5, pos[2] as f64 + 0.5, yaw, None) {
                        marks.push([ezu::FRAME, x, z, rot]);
                    }
                }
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
        // Un ezu-dai, et une banniere rouge que la carte marque.
        self.world.set([o[0] - 2, o[1], o[2] + 3], ezu::EZUDAI, 0);
        let toward = if ezu::center(o[0], 0) > o[0] { 6 } else { -6 };
        let flag = [o[0] + toward, o[1], o[2] + 12];
        self.world.set(flag, shared::dyes::banner(shared::dyes::RED), 0);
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
            m.data.toggle_banner(ezu::Banner { pos: flag, color: shared::dyes::RED });
        }
        // G24 : la meme carte exposee dans deux tokonoma sur un mur, l'une droite, l'autre tournee d'un quart.
        for (dx, turn) in [(-1, 0u8), (1, 2)] {
            for dy in 0..3 {
                self.world.set([o[0] + dx, o[1] + dy, o[2] + 5], blocks::STONE, 0);
            }
            let pos = [o[0] + dx, o[1] + 1, o[2] + 4];
            let st = Stack { art: id as u64, ..Stack::new(items::EZU, 1) };
            let d = shared::kazari::Data { cell: pos, meta: shared::tokonoma::meta([0, 0, -1], turn), ..Default::default() };
            self.hang(shared::kakeru::TOKONOMA, d, Some(st));
        }
        self.time = 5000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G24 : l'ezu dessine pose dans une tokonoma garde sa carte ; ceux qui sont autour la recoivent sans la porter,
    /// et la carte marque la tokonoma d'une pointe verte.
    #[test]
    fn the_framed_ezu_shows_its_map() {
        let mut srv = Server::new(7, None);
        for cx in -2..2 {
            for cz in -2..2 {
                srv.world.ensure((cx, cz));
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 200.0, 8.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(items::EZU_SHIRO, 1));
        srv.clients.insert(1, c);
        assert!(srv.ezu_use(1));
        let k = srv.clients[&1].inv.iter().position(|s| s.is_some_and(|s| s.id == items::EZU)).unwrap();
        let mid = srv.clients[&1].inv[k].unwrap().art as u32;
        srv.clients.get_mut(&1).unwrap().sel = k;
        let pos = [10, 150, 8];
        let meta = shared::tokonoma::meta([0, 0, 1], 0);
        let frame = srv.hang(shared::kakeru::TOKONOMA, shared::kazari::Data { cell: pos, meta, ..Default::default() }, None);
        assert!(srv.hang_use(1, frame));
        let shown = srv.mobs.iter().find(|m| m.id == frame).and_then(|m| m.kazari.as_deref().cloned()).unwrap();
        assert_eq!((shown.item, shown.art), (items::EZU, mid as u64));
        assert_eq!(srv.framed_item(pos).map(|s| (s.id, s.art)), Some((items::EZU, mid as u64)));
        assert!(carried(&srv.clients[&1], &srv.bags).is_empty(), "il ne la porte plus");
        assert_eq!(srv.framed_maps([8.5, 200.0, 8.5], 2), vec![(pos, mid, meta)]);
        srv.send_maps();
        srv.send_marks();
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Ezu { id, .. } if *id == mid)), "la carte exposee part");
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::EzuMarks { id, marks } if *id == mid && marks.iter().any(|k| k[0] == ezu::FRAME))), "la pointe verte");
    }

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
        assert_eq!(m.px[p * ezu::SIZE + o] & ezu::BLOC, top.0);
        let mut px = vec![0; ezu::SIZE * ezu::SIZE];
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
        srv.settle_maps();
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

    /// E7e : la carte au tresor trouvee dans l'epave se trace vers le plus proche coffre des wako : apercu des eaux,
    /// croix rouge qui ne s'efface pas.
    #[test]
    fn the_treasure_map_points_to_the_wako_chest() {
        let mut srv = Server::new(7, None);
        let seed = srv.world.graine();
        let t = shared::structures::sites_in(seed, &[shared::haichi::BURIED_TREASURES], 0, 0, 4000)[0].site;
        let (tx, _) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [t.x as f64 + 150.5, 150.0, t.z as f64 + 0.5]);
        c.ready = true;
        c.inv[3] = Some(Stack { art: ezu::TREASURE, ..Stack::new(items::EZU_SHIRO, 1) });
        srv.clients.insert(1, c);
        srv.draw_treasure_maps();
        let st = srv.clients[&1].inv[3].unwrap();
        assert_eq!(st.id, items::EZU);
        let m = &srv.maps.all[&(st.art as u32)].data;
        assert_eq!(m.scale, 1);
        assert!(m.covers(t.x, t.z));
        assert!(m.px.iter().any(|v| *v != 0), "l'apercu des eaux");
        let marks = m.banner_marks();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0][0], ezu::TARGET_X);
    }

    /// G7 : la carte d'explorateur du cartographe se trace vers le plus proche ouvrage de son genre (un village de
    /// son style), a l'echelle 1:4, marquee de son embleme, et porte son nom.
    #[test]
    fn the_explorer_maps_find_their_structures() {
        let mut srv = Server::new(7, None);
        let seed = srv.world.graine();
        let mut drawn = 0;
        for kind in [ezu::MONUMENT, ezu::VILLAGE_PLAINS, ezu::CAMP] {
            let (set, style) = ezu::explorer_set(kind);
            let near = shared::structures::sites_in(seed, &[set], 0, 0, 1500);
            let Some(t) = near.iter().find(|l| style.is_none_or(|s| l.style == s)).map(|l| l.site) else { continue };
            let (tx, _) = std::sync::mpsc::channel();
            let mut c = Client::new(tx, [t.x as f64 + 40.5, 150.0, t.z as f64 + 0.5]);
            c.ready = true;
            c.inv[3] = Some(ezu::explorer(kind));
            srv.clients.insert(1, c);
            srv.draw_treasure_maps();
            let st = srv.clients[&1].inv[3].unwrap();
            assert_eq!(st.id, items::EZU, "{kind}");
            assert_eq!(srv.names.get(&st.name).map(|n| n.as_str()), Some(ezu::explorer_name(kind)));
            let m = &srv.maps.all[&(st.art as u32)].data;
            assert_eq!(m.scale, 2);
            assert!(m.covers(t.x, t.z));
            assert_eq!(m.banner_marks().first().map(|k| k[0]), Some(ezu::STRUCTURE + kind));
            drawn += 1;
        }
        assert!(drawn >= 2, "{drawn}");
    }

    /// D14c : l'ezu-dai fige une copie (au nouveau numero) et en donne deux d'un ezu vierge ; l'ezu marque une
    /// banniere, que l'on voit dans ses marques, et qui s'efface quand on la casse.
    #[test]
    fn the_ezudai_locks_and_the_banners_mark() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 200.0, 8.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(items::EZU_SHIRO, 1));
        srv.clients.insert(1, c);
        assert!(srv.ezu_use(1));
        let map = srv.clients[&1].inv[0].unwrap();
        let mid = map.art as u32;
        // La banniere marquee.
        let flag = [9, 200, 10];
        srv.world.set(flag, shared::dyes::banner(shared::dyes::RED), 0);
        assert!(srv.ezu_banner(1, Some((flag, [0, 1, 0]))));
        assert_eq!(srv.maps.all[&mid].data.banners, vec![ezu::Banner { pos: flag, color: shared::dyes::RED }]);
        srv.send_marks();
        let marks: Vec<Vec<[u8; 4]>> = rx.try_iter().filter_map(|m| if let ServerMsg::EzuMarks { marks, .. } = m { Some(marks) } else { None }).collect();
        assert!(marks.last().is_some_and(|m| m.iter().any(|k| k[0] == ezu::BANNER + shared::dyes::RED)));
        // On la casse : la carte tenue l'oublie.
        srv.world.set(flag, AIR, 0);
        for _ in 0..21 {
            srv.tick += 1;
            srv.tick_ezu();
        }
        assert!(srv.maps.all[&mid].data.banners.is_empty());
        // L'ezu-dai : une cloison shoji fige une copie.
        let table = [8, 200, 12];
        srv.world.set(table, ezu::EZUDAI, 0);
        srv.open_window(1, Win::Ezudai(table));
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.craft[0] = Some(Stack { n: 2, ..map });
            c.craft[1] = Some(Stack::new(shared::blocks::SHOJI as items::Id, 1));
            c.inv[0] = None;
        }
        srv.click(1, SlotRef::CraftOut, false, true);
        let c = &srv.clients[&1];
        assert_eq!(c.craft[0].map(|s| s.n), Some(1), "un ezu s'en va");
        assert_eq!(c.craft[1], None);
        let k = c.inv.iter().position(|s| s.is_some_and(|s| s.art & ezu::LOCK != 0)).unwrap();
        srv.settle_maps();
        let locked = srv.clients[&1].inv[k].unwrap();
        assert_ne!(locked.art as u32, mid);
        assert!(srv.maps.all[&(locked.art as u32)].data.locked && !srv.maps.all[&mid].data.locked);
        // Un ezu vierge : deux du meme numero.
        srv.clients.get_mut(&1).unwrap().craft[1] = Some(Stack::new(items::EZU_SHIRO, 1));
        srv.click(1, SlotRef::CraftOut, false, false);
        assert_eq!(srv.clients[&1].cursor, Some(Stack { n: 2, ..Stack::new(items::EZU, 1) }).map(|s| Stack { art: mid as u64, ..s }));
    }
}
