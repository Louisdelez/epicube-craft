//! Les bourses kinchaku (G7, les regles dans `shared::kinchaku`) : le serveur garde leurs contenus sous leur cle,
//! dans `kinchaku.bin` a cote du monde ; il fait les gestes de la bourse dans les fenetres, la vide devant soi, et
//! repand le contenu d'une bourse detruite au sol.
use super::*;
use shared::kinchaku as kc;

/// Le fichier des contenus, a cote du monde.
const FILE: &str = "kinchaku.bin";

/// Les bruits de la bourse (`sound::KINCHAKU`).
pub const S_IN: u8 = 0;
pub const S_OUT: u8 = 1;
pub const S_FAIL: u8 = 2;
pub const S_DROP: u8 = 3;

/// Les contenus gardes dans la sauvegarde (aucun si elle n'en a pas, ou s'il est illisible).
pub(crate) fn load(dir: &Option<PathBuf>) -> HashMap<u64, Vec<Stack>> {
    let Some(data) = dir.as_ref().and_then(|d| std::fs::read(d.join(FILE)).ok()) else { return HashMap::new() };
    bincode::deserialize::<Vec<(u64, Vec<Stack>)>>(&data).map(|v| v.into_iter().collect()).unwrap_or_default()
}

/// Le poids du contenu de cle `key`, et celui des bourses qu'il contient.
pub(crate) fn weight_of(bags: &HashMap<u64, Vec<Stack>>, key: u64) -> u32 {
    fn go(bags: &HashMap<u64, Vec<Stack>>, key: u64, depth: u32) -> u32 {
        if key == 0 || depth > 16 {
            return 0;
        }
        let Some(list) = bags.get(&key) else { return 0 };
        kc::load(list, &|k| go(bags, k, depth + 1))
    }
    go(bags, key, 0)
}

/// Le contenu de la bourse `bag` (vide s'il n'est pas connu).
fn contents(bags: &HashMap<u64, Vec<Stack>>, bag: &Stack) -> Vec<Stack> {
    bags.get(&bag.art).cloned().unwrap_or_default()
}

/// Garde un contenu et rend la bourse qui le porte.
fn store(bags: &mut HashMap<u64, Vec<Stack>>, bag: Stack, list: Vec<Stack>) -> Stack {
    let key = kc::key(&list);
    if key != 0 {
        bags.entry(key).or_insert(list);
    }
    Stack { art: key, ..bag }
}

/// Un clic sur une case `t`, le curseur tenant `cur`, quand une bourse est en jeu (BundleItem.overrideStackedOnOther,
/// overrideOtherStackedOnMe). Rend le bruit a faire, ou None si ce n'est pas un geste de bourse.
pub(crate) fn click(bags: &mut HashMap<u64, Vec<Stack>>, t: &mut Slot, cur: &mut Slot, right: bool, take_only: bool, pick: Option<usize>) -> Option<u8> {
    if take_only {
        return None;
    }
    match (*cur, *t) {
        // La bourse au curseur : clic gauche sur un objet, elle le range ; clic droit sur une case vide, elle y pose
        // un objet repris.
        (Some(bag), other) if kc::is(bag.id) && bag.n == 1 => match (right, other) {
            (false, Some(mut st)) => {
                let mut list = contents(bags, &bag);
                let n = {
                    let w = |k: u64| weight_of(bags, k);
                    kc::insert(&mut list, &mut st, &w)
                };
                if n == 0 {
                    return Some(S_FAIL);
                }
                *cur = Some(store(bags, bag, list));
                *t = (st.n > 0).then_some(st);
                Some(S_IN)
            }
            (true, None) => {
                let mut list = contents(bags, &bag);
                let out = kc::remove(&mut list, pick)?;
                *t = Some(out);
                *cur = Some(store(bags, bag, list));
                Some(S_OUT)
            }
            _ => None,
        },
        // La bourse dans la case : l'objet tenu, clic gauche, y entre ; la main vide, clic droit, on en reprend un.
        (other, Some(bag)) if kc::is(bag.id) && bag.n == 1 => match (right, other) {
            (false, Some(mut st)) => {
                let mut list = contents(bags, &bag);
                let n = {
                    let w = |k: u64| weight_of(bags, k);
                    kc::insert(&mut list, &mut st, &w)
                };
                if n == 0 {
                    return Some(S_FAIL);
                }
                *t = Some(store(bags, bag, list));
                *cur = (st.n > 0).then_some(st);
                Some(S_IN)
            }
            (true, None) => {
                let mut list = contents(bags, &bag);
                let out = kc::remove(&mut list, pick)?;
                *cur = Some(out);
                *t = Some(store(bags, bag, list));
                Some(S_OUT)
            }
            _ => None,
        },
        _ => None,
    }
}

impl Server {
    /// Ecrit les contenus a cote du monde.
    pub(crate) fn save_bags(&self) {
        let Some(dir) = &self.save_dir else { return };
        let list: Vec<(&u64, &Vec<Stack>)> = self.bags.iter().collect();
        if let Ok(body) = bincode::serialize(&list) {
            if let Err(e) = disque::ecrire_en_gardant(&dir.join(FILE), &body) {
                eprintln!("Echec de la sauvegarde des kinchaku : {e}");
            }
        }
    }

    /// La bourse tenue, clic droit maintenu (BundleItem.onUseTick) : un objet sort devant soi, le premier de suite,
    /// les suivants tous les deux ticks passe les dix premiers, dix secondes au plus.
    pub(crate) fn unbag(&mut self, id: u32) {
        let tick = self.tick;
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(bag) = c.inv[c.sel].filter(|s| kc::is(s.id) && s.art != 0) else { return };
        if c.dead {
            return;
        }
        // Une nouvelle serie quand le clic droit a ete lache (plus de quatre ticks sans demande) ; dans une serie, rien
        // avant dix ticks, puis un objet tous les deux ticks.
        let (asked, first, last) = c.unbag.unwrap_or((0, 0, 0));
        let fresh = c.unbag.is_none() || tick > asked + 4 || tick < asked;
        c.unbag = Some((tick, if fresh { tick } else { first }, last));
        if !fresh && (tick < first + 10 || tick < last + 2 || tick > first + 200) {
            return;
        }
        c.unbag = Some((tick, if fresh { tick } else { first }, tick));
        let mut list = self.bags.get(&bag.art).cloned().unwrap_or_default();
        let Some(out) = kc::remove(&mut list, None) else { return };
        let Some(c) = self.clients.get_mut(&id) else { return };
        let key = kc::key(&list);
        if key != 0 {
            self.bags.entry(key).or_insert(list);
        }
        c.inv[c.sel] = Some(Stack { art: key, ..bag });
        c.inv_dirty = true;
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let pos = c.eye() - Vec3::Y * 0.3;
        let at = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
        self.spawn_drop(pos, dir * 6.0 + Vec3::Y * 1.5, out, 2.0);
        self.sound(at, shared::proto::sound::KINCHAKU, S_DROP);
    }

    /// Une bourse detruite au sol (brulee, au cactus) repand son contenu (BundleItem.onDestroyed).
    pub(crate) fn spill_bag(&mut self, pos: Vec3, st: &Stack) {
        if !kc::is(st.id) {
            return;
        }
        for out in self.bags.get(&st.art).cloned().unwrap_or_default() {
            self.spawn_drop(pos, Vec3::ZERO, out, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server, Stack, Win};
    use shared::blocks::STONE;
    use shared::items::{self, Id};
    use shared::kinchaku as kc;
    use shared::proto::{ClientMsg, ServerMsg, SlotRef};

    fn srv() -> (Server, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 200.0, 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        (srv, rx)
    }

    fn click(srv: &mut Server, slot: SlotRef, right: bool) {
        srv.on_msg(1, ClientMsg::Click { slot, right, shift: false });
    }

    /// La bourse au curseur range ce qu'on clique ; l'objet tenu entre dans la bourse cliquee ; clic droit, on en
    /// reprend ; tenue en main, elle se vide devant soi ; le client apprend son contenu.
    #[test]
    fn the_bundle_takes_and_gives() {
        let (mut srv, rx) = srv();
        srv.open_window(1, Win::Inventory);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv[0] = Some(Stack::new(kc::KINCHAKU, 1));
            c.inv[1] = Some(Stack::new(STONE as Id, 40));
            c.inv[2] = Some(Stack::new(items::PEARL, 16));
        }
        // La bourse au curseur, clic gauche sur les pierres : elles y entrent toutes.
        click(&mut srv, SlotRef::Inv(0), false);
        click(&mut srv, SlotRef::Inv(1), false);
        assert!(srv.clients[&1].inv[1].is_none());
        // Sur les perles : 6 seulement (24 parts sur les 64).
        click(&mut srv, SlotRef::Inv(2), false);
        assert_eq!(srv.clients[&1].inv[2].map(|s| s.n), Some(10));
        let bag = srv.clients[&1].cursor.unwrap();
        assert_eq!(super::weight_of(&srv.bags, bag.art), 64);
        // La bourse reposee ; la main vide, clic droit : les perles (en tete) reviennent au curseur.
        click(&mut srv, SlotRef::Inv(0), false);
        click(&mut srv, SlotRef::Inv(0), true);
        assert_eq!(srv.clients[&1].cursor.map(|s| (s.id, s.n)), Some((items::PEARL, 6)));
        // L'objet tenu, clic gauche sur la bourse : il y rentre.
        click(&mut srv, SlotRef::Inv(0), false);
        assert!(srv.clients[&1].cursor.is_none());
        // Le client apprend le contenu.
        srv.clients.get_mut(&1).unwrap().inv_dirty = true;
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Bag { ref items, .. } if items.len() == 2)));
        // Tenue en main, clic droit maintenu : elle se vide, un objet a la fois.
        srv.close_window(1);
        srv.clients.get_mut(&1).unwrap().sel = 0;
        let before = srv.drops.len();
        srv.on_msg(1, ClientMsg::Unbag);
        srv.on_msg(1, ClientMsg::Unbag);
        assert_eq!(srv.drops.len(), before + 1, "pas deux de suite");
        for _ in 0..12 {
            srv.tick += 1;
            srv.on_msg(1, ClientMsg::Unbag);
        }
        assert_eq!(srv.drops.len(), before + 2);
        let bag = srv.clients[&1].inv[0].unwrap();
        assert_eq!(bag.art, 0, "vide");
    }
}
