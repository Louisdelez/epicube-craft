//! Le carnet du pelerin cote serveur (voir `shared::kiroku`) : il se lit a l'arrivee, s'ecrit avec la sauvegarde du
//! joueur, compte le temps a chaque tick et les distances a chaque pas, et part au client quand il l'ouvre.
use crate::{Server, Win};
use glam::DVec3 as Vec3;
use shared::kiroku::{self as k, Stats};
use shared::proto::ServerMsg;
use std::path::PathBuf;

impl Server {
    /// Le fichier du carnet d'un compte : `kiroku/<compte>.json`, a cote du dossier des joueurs.
    pub(crate) fn kiroku_path(&self, account: &shared::account::Id) -> Option<PathBuf> {
        self.world.dir.as_ref().map(|d| d.join("kiroku").join(format!("{}.json", shared::account::format_id(account))))
    }

    pub(crate) fn load_kiroku(&mut self, id: u32) {
        let Some(account) = self.clients.get(&id).map(|c| c.account) else { return };
        let stats = self.kiroku_path(&account).and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Stats::from_json(&t)).unwrap_or_default();
        if let Some(c) = self.clients.get_mut(&id) {
            c.kiroku = stats;
        }
    }

    pub(crate) fn save_kiroku(&self, id: u32) {
        let Some(c) = self.clients.get(&id).filter(|c| c.ready) else { return };
        let Some(path) = self.kiroku_path(&c.account) else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = crate::disque::ecrire_en_gardant(&path, c.kiroku.to_json().as_bytes()) {
            eprintln!("Echec de l'ecriture du carnet de {} : {e}", c.name);
        }
    }

    /// Ajoute `n` a un compteur general du joueur.
    pub(crate) fn stat(&mut self, id: u32, key: u16, n: u64) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.kiroku.add(key, n);
        }
    }

    /// Ajoute `n` a une colonne d'objet du joueur (voir `shared::kiroku::MINED`...).
    pub(crate) fn stat_item(&mut self, id: u32, item: u16, col: usize, n: u32) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.kiroku.item(item, col, n);
        }
    }

    /// Le carnet part au joueur qui l'ouvre.
    pub(crate) fn send_kiroku(&mut self, id: u32) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.kiroku.set(k::TIME_SINCE_REST, c.rest as u64);
            c.send(ServerMsg::Kiroku { stats: c.kiroku.clone() });
        }
    }

    /// Un tick de chaque joueur de cette dimension : temps de jeu, dans le monde, depuis la mort, accroupi.
    pub(crate) fn kiroku_tick(&mut self, dim: u8) {
        for c in self.clients.values_mut().filter(|c| c.ready && c.dim == dim) {
            c.kiroku.add(k::PLAY_TIME, 1);
            c.kiroku.add(k::TOTAL_WORLD_TIME, 1);
            if !c.dead {
                c.kiroku.add(k::TIME_SINCE_DEATH, 1);
                if c.sneaking {
                    c.kiroku.add(k::SNEAK_TIME, 1);
                }
            }
        }
    }

    /// Le chemin d'un pas, range selon la facon d'avancer (Player.checkMovementStatistics), en centimetres.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn kiroku_move(&mut self, id: u32, from: [f64; 3], to: [f64; 3], on_ground: bool, in_water: bool, head_wet: bool, on_ladder: bool) {
        let ride = self.clients.get(&id).and_then(|c| c.riding).and_then(|v| self.mobs.iter().find(|m| m.id == v)).map(|m| m.kind);
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead || c.mode == shared::rules::SPECTATOR {
            return;
        }
        let d = Vec3::from(to) - Vec3::from(from);
        let (flat, all) = ((d.x * d.x + d.z * d.z).sqrt(), d.length());
        let cm = |v: f64| (v * 100.0).round() as u64;
        use shared::mobs as mk;
        let (key, dist) = if let Some(kind) = ride {
            (
                match kind {
                    mk::BOAT | mk::CHEST_BOAT => k::BOAT,
                    mk::CART | mk::CHEST_CART | mk::HOPPER_CART | mk::TNT_CART | mk::FURNACE_CART => k::MINECART,
                    mk::PIG => k::PIG,
                    k2 if mk::equine(k2) => k::HORSE,
                    _ => k::RIDE,
                },
                all,
            )
        } else if c.gliding {
            (k::AVIATE, all)
        } else if c.fly {
            (k::FLY, all)
        } else if in_water && c.sprinting {
            (k::SWIM, all)
        } else if in_water && head_wet {
            (k::WALK_UNDER_WATER, all)
        } else if in_water {
            (k::WALK_ON_WATER, flat)
        } else if on_ladder && d.y > 0.0 {
            (k::CLIMB, d.y)
        } else if on_ground {
            (if c.sneaking { k::CROUCH } else if c.sprinting { k::SPRINT } else { k::WALK }, flat)
        } else if d.y < 0.0 {
            (k::FALL, -d.y)
        } else {
            return;
        };
        c.kiroku.add(key, cm(dist));
    }

    /// Ce qu'une fenetre ouverte compte : coffres, shinbitsu, ateliers (Player.awardStat a l'ouverture).
    pub(crate) fn kiroku_window(&mut self, id: u32, win: Win) {
        // L'emaki : un coffre d'Onigashima ouvert (loot_bastion).
        if let Win::Chest(p) = win {
            if self.dim == shared::gen::ABYSS && shared::onigashima::inside(self.world.graine(), p) {
                self.emaki_event(id, shared::emaki::ev::LOOT_BASTION);
            }
        }
        let key = match win {
            Win::Chest(p) if self.world.get(p).is_some_and(|(b, _)| shared::blocks::is_store(b)) => k::OPEN_CHEST,
            Win::Shinbitsu(_) => k::OPEN_ENDERCHEST,
            Win::Table => k::CRAFTING_TABLE,
            Win::Furnace(_) => k::FURNACE,
            Win::Anvil(_) => k::ANVIL,
            Win::Brewing(_) => k::BREWING,
            Win::Grindstone(_) => k::GRINDSTONE,
            Win::Loom(_) => k::LOOM,
            Win::Ishikiri(_) => k::STONECUTTER,
            Win::Kajiba(_) => k::SMITHING,
            Win::Toro(_) => k::BEACON,
            Win::Ezudai(_) => k::CARTOGRAPHY,
            Win::Trade(_) => k::TALKED,
            _ => return,
        };
        self.stat(id, key, 1);
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server};
    use shared::kiroku as k;
    use shared::proto::{ClientMsg, ServerMsg};

    /// F5a : le carnet compte les pas, le temps, les sauts et les objets, part au client, se garde et se relit.
    #[test]
    fn the_notebook_counts_and_keeps() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-kiroku-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut srv = Server::new(7, Some(dir.clone()));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.ready = true;
        c.account = [3; 16];
        srv.clients.insert(1, c);
        // Trois blocs a pied, deux en courant, une chute de quatre.
        srv.kiroku_move(1, [0.0, 300.0, 0.0], [3.0, 300.0, 0.0], true, false, false, false);
        srv.clients.get_mut(&1).unwrap().sprinting = true;
        srv.kiroku_move(1, [3.0, 300.0, 0.0], [3.0, 300.0, 2.0], true, false, false, false);
        srv.kiroku_move(1, [3.0, 300.0, 2.0], [3.0, 296.0, 2.0], false, false, false, false);
        for _ in 0..40 {
            srv.kiroku_tick(0);
        }
        srv.on_msg(1, ClientMsg::Jump);
        srv.stat_item(1, 12, k::MINED, 2);
        let st = &srv.clients[&1].kiroku;
        assert_eq!((st.get(k::WALK), st.get(k::SPRINT), st.get(k::FALL)), (300, 200, 400));
        assert_eq!((st.get(k::PLAY_TIME), st.get(k::JUMP), st.items[&12][k::MINED]), (40, 1, 2));
        // Le joueur ouvre l'ecran : le carnet part.
        rx.try_iter().for_each(drop);
        srv.on_msg(1, ClientMsg::AskStats);
        let sent = rx.try_iter().find_map(|m| if let ServerMsg::Kiroku { stats } = m { Some(stats) } else { None }).expect("le carnet part");
        assert_eq!(sent.get(k::WALK), 300);
        // Garde, oublie, relu.
        srv.save_kiroku(1);
        srv.clients.get_mut(&1).unwrap().kiroku = Default::default();
        srv.load_kiroku(1);
        assert_eq!(srv.clients[&1].kiroku.get(k::SPRINT), 200);
        assert_eq!(srv.clients[&1].kiroku.items[&12][k::MINED], 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
