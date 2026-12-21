//! Le hinagata cote serveur (D17c ; les regles dans `shared::hinagata`) : son ecran, garder un modele, le charger,
//! detecter les coins, le ki ; les modeles vivent en memoire et dans `hinagata/` a cote du monde.
use super::*;
use serde::{Deserialize, Serialize};
use shared::hinagata::{self as hg, Data};
use shared::proto::chat;

/// Une case gardee : sa place dans la region, le bloc, sa meta, son ecrit, son contenu, ses ornements.
type Cell = ([i32; 3], blocks::B, u8, Option<String>, Option<Vec<Slot>>, u64);

/// Un modele garde (StructureTemplate) : sa taille, son auteur, ses cases, ses creatures (genre, place, regard, age).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Model {
    pub size: [i32; 3],
    pub author: String,
    pub cells: Vec<Cell>,
    pub mobs: Vec<(shared::mobs::Espece, [f64; 3], f64, f64)>,
}

/// Ce que le joueur demande a son ecran.
pub const APPLY: u8 = 0;
pub const DO_SAVE: u8 = 1;
pub const DO_LOAD: u8 = 2;
pub const DO_DETECT: u8 = 3;

/// Un point (et non une case) transforme : la case qui le porte suit `hg::transform`.
fn point(p: [f64; 3], mirror: u8, rotation: u8) -> [f64; 3] {
    let [mut x, y, mut z] = p;
    match mirror {
        1 => z = 1.0 - z,
        2 => x = 1.0 - x,
        _ => {}
    }
    for _ in 0..rotation & 3 {
        (x, z) = (1.0 - z, x);
    }
    [x, y, z]
}

/// Un regard transforme (le meme sens que les panneaux, voir `hg::turn16`).
fn yaw(y: f64, mirror: u8, rotation: u8) -> f64 {
    let y = match mirror {
        1 => std::f64::consts::PI - y,
        2 => -y,
        _ => y,
    };
    y - std::f64::consts::FRAC_PI_2 * (rotation & 3) as f64
}

impl Server {
    fn hinagata_data(&self, pos: [i32; 3]) -> Data {
        Data::decode(self.world.text(pos).unwrap_or(""))
    }

    fn hinagata_dir(&self) -> Option<std::path::PathBuf> {
        self.world.dir.as_ref().map(|d| d.join("hinagata"))
    }

    fn hinagata_path(&self, name: &str) -> Option<std::path::PathBuf> {
        let full = hg::full_name(name);
        let (ns, path) = full.split_once(':')?;
        Some(self.hinagata_dir()?.join(ns).join(format!("{path}.bin")))
    }

    /// Le modele de ce nom : en memoire, sinon sur le disque.
    pub(crate) fn hinagata_model(&mut self, name: &str) -> Option<Model> {
        let full = hg::full_name(name);
        if let Some(m) = self.hinagata.get(&full) {
            return Some(m.clone());
        }
        let bytes = std::fs::read(self.hinagata_path(name)?).ok()?;
        let m: Model = bincode::deserialize(&bytes).ok()?;
        self.hinagata.insert(full, m.clone());
        Some(m)
    }

    /// Un hinagata pose : en mode Charger, avec le nom de qui le pose (StructureBlockEntity.createdBy).
    pub(crate) fn hinagata_placed(&mut self, id: u32, cell: [i32; 3]) {
        let author = self.clients.get(&id).map(|c| c.name.clone()).unwrap_or_default();
        self.world.set_text(cell, &Data { author, ..Default::default() }.encode());
    }

    /// Un clic droit sur un hinagata, en creatif : son ecran s'ouvre.
    pub(crate) fn hinagata_use(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| c.mode == shared::rules::CREATIVE) else { return false };
        c.send(ServerMsg::EditHinagata { pos });
        true
    }

    /// Ce que l'ecran renvoie : le mode et les champs ; puis, s'il le faut, garder, charger ou detecter.
    pub(crate) fn hinagata_msg(&mut self, id: u32, pos: [i32; 3], mode: u8, text: &str, action: u8) {
        if !self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) {
            return;
        }
        let Some((hg::HINAGATA, m)) = self.world.get(pos) else { return };
        let old = self.hinagata_data(pos);
        let mut d = Data::decode(text);
        d.author = old.author;
        self.world.set(pos, hg::HINAGATA, (m & hg::POWERED) | (mode & 3));
        self.world.set_text(pos, &d.encode());
        let out = match (action, mode & 3) {
            (DO_SAVE, hg::SAVE) => Some(self.hinagata_save(pos, true, Some(id))),
            (DO_LOAD, hg::LOAD) => Some(self.hinagata_load(pos, false)),
            (DO_DETECT, hg::SAVE) => Some(self.hinagata_detect(pos)),
            _ => None,
        };
        match out {
            Some(Ok(s)) => self.tell(id, &s, chat::INFO),
            Some(Err(s)) => self.tell(id, &s, chat::ERROR),
            None => {}
        }
    }

    /// Garde la region (StructureBlockEntity.saveStructure) : chaque case sauf les kuhaku, les creatures si on le
    /// demande ; `disk` : l'ecrit aussi dans `hinagata/`.
    pub(crate) fn hinagata_save(&mut self, pos: [i32; 3], disk: bool, by: Option<u32>) -> Result<String, String> {
        let mut d = self.hinagata_data(pos);
        if !hg::valid_name(&d.name) {
            return Err(format!("Nom de modèle invalide : « {} »", d.name));
        }
        if d.size.iter().any(|v| *v <= 0) {
            return Err(format!("Impossible de garder « {} » : la région est vide", d.name));
        }
        let o = d.origin(pos);
        let mut cells = Vec::new();
        for x in 0..d.size[0] {
            for y in 0..d.size[1] {
                for z in 0..d.size[2] {
                    let p = [o[0] + x, o[1] + y, o[2] + z];
                    let (b, m) = self.world.get(p).unwrap_or((AIR, 0));
                    if b == hg::KUHAKU {
                        continue;
                    }
                    cells.push(([x, y, z], b, m, self.world.text(p).map(str::to_string), self.world.chests.get(&p).cloned(), self.world.art(p) | if self.world.wet(p) { shared::mizu::WET } else { 0 }));
                }
            }
        }
        let inside = |v: Vec3| (0..3).all(|a| v[a] >= o[a] as f64 && v[a] < (o[a] + d.size[a]) as f64);
        let mobs = if d.entities { self.mobs.iter().filter(|m| inside(m.pos)).map(|m| (m.kind, [m.pos.x - o[0] as f64, m.pos.y - o[1] as f64, m.pos.z - o[2] as f64], m.yaw, m.age)).collect() } else { Vec::new() };
        if let Some(name) = by.and_then(|id| self.clients.get(&id)).map(|c| c.name.clone()) {
            d.author = name;
            self.world.set_text(pos, &d.encode());
        }
        let model = Model { size: d.size, author: d.author.clone(), cells, mobs };
        if disk {
            let path = self.hinagata_path(&d.name);
            if let Some(path) = path {
                let bytes = bincode::serialize(&model).map_err(|e| e.to_string())?;
                let ok = path.parent().is_some_and(|p| std::fs::create_dir_all(p).is_ok()) && crate::disque::ecrire(&path, &bytes).is_ok();
                if !ok {
                    return Err(format!("Impossible de garder « {} »", d.name));
                }
            }
        }
        self.hinagata.insert(hg::full_name(&d.name), model);
        Ok(format!("Modèle gardé sous « {} »", d.name))
    }

    /// Charge le modele (StructureBlockEntity.placeStructureIfSameSize) : d'une autre taille, la region en prend
    /// d'abord la taille ; sinon il est pose, transforme, a l'integrite voulue. `exact` : ne poser que si la taille
    /// est deja la bonne (le ki).
    pub(crate) fn hinagata_load(&mut self, pos: [i32; 3], exact: bool) -> Result<String, String> {
        let mut d = self.hinagata_data(pos);
        if !hg::valid_name(&d.name) {
            return Err(format!("Nom de modèle invalide : « {} »", d.name));
        }
        let Some(model) = self.hinagata_model(&d.name) else { return Err(format!("Le modèle « {} » n'existe pas", d.name)) };
        if model.size != d.size {
            if exact {
                return Err(String::new());
            }
            d.size = model.size;
            d.author = model.author.clone();
            self.world.set_text(pos, &d.encode());
            return Ok(format!("Région prête pour « {} »", d.name));
        }
        let o = d.origin(pos);
        let mut rng = if d.seed == 0 { Rng::new(self.rng.next() as u64) } else { Rng::new(d.seed as u64) };
        self.model_place(&model, o, d.mirror, d.rotation, d.integrity, &mut rng, d.entities);
        Ok(format!("Modèle « {} » chargé", d.name))
    }

    /// Pose un modele en `o` (StructureTemplate.placeInWorld) : miroir, rotation, integrite ; ses creatures si
    /// `entities`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn model_place(&mut self, model: &Model, o: [i32; 3], mirror: u8, rotation: u8, integrity: f32, rng: &mut Rng, entities: bool) {
        for (rel, b, m, text, slots, art) in &model.cells {
            if !hg::kept(integrity, rng.f()) {
                continue;
            }
            let t = hg::transform(*rel, mirror, rotation);
            let p = [o[0] + t[0], o[1] + t[1], o[2] + t[2]];
            self.world.ensure((p[0] >> 4, p[2] >> 4));
            self.world.chests.remove(&p);
            self.world.set(p, *b, hg::turn_meta(*b, *m, mirror, rotation));
            self.world.set_text(p, text.as_deref().unwrap_or(""));
            if let Some(s) = slots {
                self.world.chests.insert(p, s.clone());
            }
            if *art != 0 {
                self.world.set_art(p, *art);
            }
            // L'eau gardee dans le bloc suit le modele (voir `shared::mizu`).
            self.world.set_wet(p, *art & shared::mizu::WET != 0);
        }
        if entities {
            for (kind, at, y, age) in &model.mobs {
                let q = point(*at, mirror, rotation);
                let mob = self.next_drop;
                self.spawn_mob(*kind, Vec3::new(o[0] as f64 + q[0], o[1] as f64 + q[1], o[2] as f64 + q[2]), *age, shared::mobs::max_hp(*kind));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    m.yaw = yaw(*y, mirror, rotation);
                }
            }
        }
    }

    /// Les modeles d'une reserve (voir `shared::kumiki::in_pool`) : ceux en memoire et ceux du disque.
    pub(crate) fn hinagata_pool(&mut self, pool: &str) -> Vec<String> {
        let mut names: Vec<String> = self.hinagata.keys().filter(|n| shared::kumiki::in_pool(pool, n)).cloned().collect();
        let full = hg::full_name(pool.trim_end_matches('/'));
        if let (Some(dir), Some((ns, path))) = (self.hinagata_dir(), full.split_once(':')) {
            let mut todo = vec![(dir.join(ns).join(path), format!("{ns}:{path}"))];
            while let Some((d, prefix)) = todo.pop() {
                let Ok(entries) = std::fs::read_dir(&d) else { continue };
                for e in entries.flatten() {
                    let file = e.file_name().to_string_lossy().to_string();
                    if e.path().is_dir() {
                        todo.push((e.path(), format!("{prefix}/{file}")));
                    } else if let Some(stem) = file.strip_suffix(".bin") {
                        names.push(format!("{prefix}/{stem}"));
                    }
                }
            }
        }
        names.sort();
        names.dedup();
        names
    }

    /// Cale la region entre les coins du meme nom (StructureBlockEntity.detectSize), a 80 blocs au plus.
    pub(crate) fn hinagata_detect(&mut self, pos: [i32; 3]) -> Result<String, String> {
        let mut d = self.hinagata_data(pos);
        let r = hg::CORNER_RANGE;
        let mut corners = Vec::new();
        for (&(cx, cz), ch) in &self.world.chunks {
            if (cx * 16 + 15) < pos[0] - r || cx * 16 > pos[0] + r || (cz * 16 + 15) < pos[2] - r || cz * 16 > pos[2] + r {
                continue;
            }
            for (&i, text) in &ch.c.text {
                let i = i as usize;
                let p = [cx * 16 + (i % 16) as i32, ch.c.y0() + (i / 256) as i32, cz * 16 + (i / 16 % 16) as i32];
                if p == pos || (0..3).any(|a| (p[a] - pos[a]).abs() > r) {
                    continue;
                }
                let (b, m) = (ch.c.b[i], ch.c.m[i]);
                if b == hg::HINAGATA && hg::mode(m) == hg::CORNER && Data::decode(text).name == d.name {
                    corners.push(p);
                }
            }
        }
        match hg::detect(pos, &corners) {
            Some((offset, size)) => {
                d.offset = offset;
                d.size = size;
                self.world.set_text(pos, &d.encode());
                Ok(format!("Taille détectée pour « {} »", d.name))
            }
            None => Err("Impossible de détecter la taille : posez des coins du même nom".to_string()),
        }
    }

    /// Le ki arrive sur un hinagata (StructureBlock.trigger) : Garder garde (en memoire), Charger pose si la taille
    /// est la bonne.
    pub(crate) fn hinagata_trigger(&mut self, pos: [i32; 3]) {
        match self.world.get(pos) {
            Some((hg::HINAGATA, m)) if hg::mode(m) == hg::SAVE => {
                let _ = self.hinagata_save(pos, false, None);
            }
            Some((hg::HINAGATA, m)) if hg::mode(m) == hg::LOAD => {
                let _ = self.hinagata_load(pos, true);
            }
            _ => {}
        }
    }

    /// EPICUBE_DEMO=hinagata : un petit pavillon entre deux coins, son hinagata en mode Garder qui montre sa boite,
    /// un second en mode Charger a cote, qui le pose tourne d'un quart ; des kuhaku dans le pavillon.
    pub(crate) fn demo_hinagata(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -12..=12 {
            for dz in -2..=14 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::GRASS, 0);
                for y in 0..8 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], AIR, 0);
                }
            }
        }
        // Le pavillon : quatre piliers, un toit de planches, une marche devant.
        let base = [o[0] - 7, o[1], o[2] + 6];
        for (x, z) in [(0, 0), (3, 0), (0, 3), (3, 3)] {
            for y in 0..3 {
                self.world.set([base[0] + x, base[1] + y, base[2] + z], blocks::LOG, 0);
            }
        }
        for x in 0..4 {
            for z in 0..4 {
                self.world.set([base[0] + x, base[1] + 3, base[2] + z], blocks::PLANKS, 0);
            }
        }
        let stairs = shared::woods::id(shared::woods::STAIRS, shared::woods::HINOKI);
        self.world.set([base[0] + 1, base[1], base[2] - 1], stairs, 3);
        self.world.set([base[0] + 2, base[1], base[2] - 1], stairs, 3);
        self.world.set([base[0] + 1, base[1], base[2] + 1], hg::KUHAKU, 0);
        // Le hinagata qui garde, et ses deux coins.
        let save = [base[0] - 1, base[1] - 1, base[2] - 2];
        let name = "demo/pavillon".to_string();
        self.world.set(save, hg::HINAGATA, hg::SAVE);
        self.world.set_text(save, &Data { name: name.clone(), offset: [1, 1, 1], size: [4, 4, 5], ..Default::default() }.encode());
        let corner = [base[0] + 4, base[1] + 4, base[2] + 4];
        self.world.set(corner, hg::HINAGATA, hg::CORNER);
        self.world.set_text(corner, &Data { name: name.clone(), ..Default::default() }.encode());
        let _ = self.hinagata_save(save, false, None);
        // Celui qui charge, a droite, tourne d'un quart.
        let load = [o[0] + 3, o[1] - 1, o[2] + 4];
        self.world.set(load, hg::HINAGATA, hg::LOAD);
        self.world.set_text(load, &Data { name, offset: [5, 1, 1], size: [4, 4, 5], rotation: 1, ..Default::default() }.encode());
        let _ = self.hinagata_load(load, true);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D17c : on garde une region (sans ses kuhaku), on la charge ailleurs tournee d'un quart ; une autre taille ne
    /// fait que se caler ; les coins calent la region ; le ki garde et charge ; hors creatif, rien.
    #[test]
    fn the_hinagata_saves_and_loads_a_region() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 201.0, 8.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        // Une region de 2 x 1 x 3 : une marche vers +x, un tonneau plein, un kuhaku.
        let o = [2, 200, 2];
        let stairs = shared::woods::id(shared::woods::STAIRS, shared::woods::HINOKI);
        for x in 0..2 {
            for z in 0..3 {
                srv.world.set([o[0] + x, o[1], o[2] + z], AIR, 0);
            }
        }
        srv.world.set(o, stairs, 0);
        srv.world.set([o[0] + 1, o[1], o[2]], blocks::CHEST, 0);
        srv.world.chests.insert([o[0] + 1, o[1], o[2]], vec![Some(Stack::new(items::STICK, 5))]);
        srv.world.set([o[0], o[1], o[2] + 2], hg::KUHAKU, 0);
        let at = [1, 199, 1];
        srv.world.set(at, hg::HINAGATA, 0);
        srv.hinagata_placed(1, at);
        assert_eq!(srv.hinagata_data(at).author, srv.clients[&1].name);
        assert!(srv.hinagata_use(1, at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::EditHinagata { pos } if pos == at)));
        let d = Data { name: "essai".into(), offset: [1, 1, 1], size: [2, 1, 3], ..Default::default() };
        srv.hinagata_msg(1, at, hg::SAVE, &d.encode(), DO_SAVE);
        let model = srv.hinagata.get("epicube:essai").cloned().unwrap();
        assert_eq!((model.size, model.cells.len()), ([2, 1, 3], 5));
        assert_eq!(srv.world.get(at), Some((hg::HINAGATA, hg::SAVE)));
        // Ailleurs, en mode Charger : la taille d'abord, puis la pose, tournee d'un quart.
        let to = [1, 199, 9];
        srv.world.set(to, hg::HINAGATA, 0);
        let l = Data { name: "essai".into(), offset: [3, 1, 1], rotation: 1, ..Default::default() };
        srv.hinagata_msg(1, to, hg::LOAD, &l.encode(), DO_LOAD);
        assert_eq!(srv.hinagata_data(to).size, [2, 1, 3]);
        let lo = [4, 200, 10];
        srv.world.set([lo[0] - 1, lo[1], lo[2] + 1], blocks::STONE, 0);
        srv.world.set([lo[0] - 2, lo[1], lo[2]], blocks::STONE, 0);
        srv.hinagata_msg(1, to, hg::LOAD, &srv.hinagata_data(to).encode(), DO_LOAD);
        // (x, z) devient (-z, x) : la marche reste a l'origine et regarde vers +z ; le tonneau passe en (0, 1).
        assert_eq!(srv.world.get(lo), Some((stairs, 2)));
        assert_eq!(srv.world.get([lo[0], lo[1], lo[2] + 1]).map(|x| x.0), Some(blocks::CHEST));
        assert_eq!(srv.world.chests.get(&[lo[0], lo[1], lo[2] + 1]).and_then(|s| s[0]).map(|s| s.n), Some(5));
        // La case du kuhaku n'est pas gardee : la pierre posee la reste ; l'air garde remplace la pierre.
        assert_eq!(srv.world.get([lo[0] - 2, lo[1], lo[2]]).map(|x| x.0), Some(blocks::STONE));
        assert_eq!(srv.world.get([lo[0] - 1, lo[1], lo[2] + 1]).map(|x| x.0), Some(AIR));
        // Les coins : un hinagata en mode Coin du meme nom cale la region.
        let corner = [6, 203, 7];
        srv.world.set(corner, hg::HINAGATA, hg::CORNER);
        srv.world.set_text(corner, &Data { name: "essai".into(), ..Default::default() }.encode());
        srv.hinagata_msg(1, at, hg::SAVE, &srv.hinagata_data(at).encode(), DO_DETECT);
        let dd = srv.hinagata_data(at);
        assert_eq!((dd.offset, dd.size), ([1, 1, 1], [4, 3, 5]));
        // Le ki : Garder garde en memoire.
        srv.hinagata.clear();
        srv.world.set([0, 199, 1], blocks::LEVER, 1);
        for _ in 0..3 {
            srv.tick_signal();
        }
        assert_eq!(srv.hinagata.get("epicube:essai").map(|m| m.size), Some([4, 3, 5]));
        // Hors creatif, l'ecran ne s'ouvre pas et rien ne change.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        assert!(!srv.hinagata_use(1, at));
        srv.hinagata_msg(1, at, hg::DATA, &Data::default().encode(), APPLY);
        assert_eq!(srv.world.get(at).map(|x| hg::mode(x.1)), Some(hg::SAVE));
        // Un point et un regard tournent comme les cases.
        assert_eq!(point([0.25, 0.0, 0.5], 0, 1), [0.5, 0.0, 0.25]);
        assert!((yaw(std::f64::consts::FRAC_PI_2, 0, 1)).abs() < 1e-9);
    }
}
