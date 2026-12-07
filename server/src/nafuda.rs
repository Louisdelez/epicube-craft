//! Les noms (G7, les regles dans `shared::nafuda`) : le serveur garde les noms sous leur cle, dans `noms.bin` a cote
//! du monde ; il les dit aux clients qui en voient, renomme a l'enclume et nomme les creatures a la nafuda.
use super::*;
use shared::mobs as mk;
use shared::nafuda;

/// Le fichier des noms, a cote du monde.
const FILE: &str = "noms.bin";

/// Les noms gardes dans la sauvegarde (aucun si elle n'en a pas, ou s'il est illisible).
pub(crate) fn load(dir: &Option<PathBuf>) -> HashMap<u64, String> {
    let Some(data) = dir.as_ref().and_then(|d| std::fs::read(d.join(FILE)).ok()) else { return HashMap::new() };
    bincode::deserialize::<Vec<(u64, String)>>(&data).map(|v| v.into_iter().collect()).unwrap_or_default()
}

/// Ce que le client doit savoir des objets parmi `stacks` qu'il ne connait pas encore : le titre des soshi, le nom
/// des objets renommes, le contenu des bourses (et de ce qu'elles contiennent) ; G42 : celui des jūbako-objets,
/// pour leur info-bulle, sous la meme forme.
pub(crate) fn tell<'a>(srv: (&HashMap<u64, shared::soshi::Book>, &HashMap<u64, String>, &HashMap<u64, Vec<Stack>>, &HashMap<u64, Vec<Slot>>), c: &mut Client, stacks: impl Iterator<Item = &'a Slot>) {
    let (books, names, bags, boxes) = srv;
    let mut todo: Vec<Stack> = stacks.flatten().copied().collect();
    soshi::tell_titles(books, c, todo.iter().map(|s| Some(*s)).collect::<Vec<Slot>>().iter());
    let mut guard = 0;
    while let Some(st) = todo.pop() {
        guard += 1;
        if guard > 4096 {
            break;
        }
        // Le nom, et les droits d'aventure (G11), gardes avec les noms.
        for key in [st.name, st.rights] {
            if key != 0 && c.titles.insert(key) {
                if let Some(n) = names.get(&key) {
                    c.send(ServerMsg::ItemName { key, name: n.clone() });
                }
            }
        }
        if shared::kinchaku::is(st.id) && st.art != 0 && c.titles.insert(st.art) {
            if let Some(list) = bags.get(&st.art) {
                c.send(ServerMsg::Bag { key: st.art, items: list.clone() });
                todo.extend(list.iter().copied());
            }
        }
        // G49 : le joueur d'une tete de joueur.
        if st.id == shared::dokuro::HITO as items::Id && st.art != 0 && c.titles.insert(st.art) {
            if let Some(n) = names.get(&st.art) {
                c.send(ServerMsg::ItemName { key: st.art, name: n.clone() });
            }
        }
        if shared::jubako::is_item(st.id) && st.art != 0 && c.titles.insert(st.art) {
            if let Some(list) = boxes.get(&st.art) {
                let items: Vec<Stack> = list.iter().flatten().copied().collect();
                todo.extend(items.iter().copied());
                c.send(ServerMsg::Bag { key: st.art, items });
            }
        }
    }
}

impl Server {
    /// Ecrit les noms a cote du monde.
    pub(crate) fn save_names(&self) {
        let Some(dir) = &self.save_dir else { return };
        let list: Vec<(&u64, &String)> = self.names.iter().collect();
        if let Ok(body) = bincode::serialize(&list) {
            if let Err(e) = disque::ecrire_en_gardant(&dir.join(FILE), &body) {
                eprintln!("Echec de la sauvegarde des noms : {e}");
            }
        }
    }

    /// G11 : les droits d'aventure d'un objet (can_break, can_place_on), s'il en porte.
    pub(crate) fn rights_of(&self, st: &Stack) -> Option<shared::aventure::Rights> {
        (st.rights != 0).then(|| self.names.get(&st.rights).and_then(|t| shared::aventure::parse(t).ok())).flatten()
    }

    /// Donne des droits d'aventure a un objet : leur texte se garde avec les noms.
    pub(crate) fn with_rights(&mut self, st: Stack, r: &shared::aventure::Rights) -> Stack {
        if r.is_empty() {
            return Stack { rights: 0, ..st };
        }
        let key = shared::aventure::key(r);
        if self.names.insert(key, r.text()).is_none() {
            self.save_names();
        }
        Stack { rights: key, ..st }
    }

    /// Le nom que montre un objet : le sien, ou celui de son genre.
    pub(crate) fn shown_name(&self, st: &Stack) -> String {
        self.names.get(&st.name).cloned().unwrap_or_else(|| items::label(st))
    }

    /// Le nom qu'aurait l'objet de gauche de l'enclume selon le champ du joueur (None : il garde le sien).
    pub(crate) fn anvil_rename(&self, id: u32) -> Option<u64> {
        let c = self.clients.get(&id)?;
        let field = c.anvil_name.as_ref()?;
        let left = c.craft[0]?;
        nafuda::rename(field, left.name, &self.shown_name(&left))
    }

    /// Garde le nom du champ de l'enclume du joueur, sous sa cle.
    pub(crate) fn keep_anvil_name(&mut self, id: u32) {
        let Some(name) = self.clients.get(&id).and_then(|c| c.anvil_name.clone()).filter(|n| !nafuda::blank(n)) else { return };
        let name = nafuda::clean(&name);
        self.names.entry(nafuda::key(&name)).or_insert(name);
    }

    /// La nafuda nommee tenue, sur une creature vivante : elle prend son nom, ne s'en va plus (NameTagItem,
    /// Mob.setPersistenceRequired) ; la nafuda s'use, sauf en creatif. Vrai si elle a servi.
    pub(crate) fn name_tag(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == items::NAFUDA && s.name != 0) else { return false };
        let Some(name) = self.names.get(&st.name).cloned() else { return false };
        let creative = c.mode == shared::rules::CREATIVE;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.hp > 0.0 && !mk::vehicle(m.kind)) else { return false };
        m.name = Some(name.clone());
        m.pet.kept = true;
        self.broadcast(ServerMsg::MobName { id: mob_id, name: Some(name) }, None);
        if !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server, Stack, Win};
    use shared::items;
    use shared::proto::{ClientMsg, ServerMsg};

    fn srv() -> (Server, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 200.0, 2.5]);
        cl.ready = true;
        cl.xp = 100_000;
        srv.clients.insert(1, cl);
        (srv, rx)
    }

    /// A l'enclume : le champ renomme l'objet pour un niveau ; vide, il efface le nom ; la nafuda nommee nomme la
    /// creature, qui ne s'en va plus.
    #[test]
    fn rename_at_the_anvil_and_name_a_mob() {
        let (mut srv, rx) = srv();
        srv.open_window(1, Win::Anvil([0, 0, 0]));
        let tag = Stack::new(items::NAFUDA, 1);
        srv.clients.get_mut(&1).unwrap().craft[0] = Some(tag);
        srv.on_msg(1, ClientMsg::AnvilName { name: "Shiro".into() });
        let f = shared::ench::anvil_named(Some(tag), None, false, srv.anvil_rename(1)).expect("on renomme");
        assert_eq!(f.cost, 1);
        srv.on_msg(1, ClientMsg::Forge);
        let named = srv.clients[&1].craft[0].unwrap();
        assert_eq!(named.name, shared::nafuda::key("Shiro"));
        assert_eq!(srv.shown_name(&named), "Shiro");
        // Le client apprend le nom.
        srv.clients.get_mut(&1).unwrap().inv_dirty = true;
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::ItemName { ref name, .. } if name == "Shiro")));
        // Le champ qui redit le nom ne coute rien ; vide, il l'efface.
        assert!(shared::ench::anvil_named(Some(named), None, false, srv.anvil_rename(1)).is_none());
        srv.on_msg(1, ClientMsg::AnvilName { name: String::new() });
        assert_eq!(shared::ench::anvil_named(Some(named), None, false, srv.anvil_rename(1)).map(|f| f.out.name), Some(0));

        // La nafuda sur un cerf : il porte le nom, reste ; la nafuda s'en va.
        srv.close_window(1);
        let deer = srv.next_drop;
        // Un cerf du jeu, jamais une creature de mod batie sur lui (un autre essai peut en avoir charge un).
        srv.spawn_skin(shared::mobs::COW, 0, glam::DVec3::new(9.5, 200.0, 4.5), 0.0, 10.0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(named);
        srv.interact(1, deer);
        let m = srv.mobs.iter().find(|m| m.id == deer).unwrap();
        assert_eq!(m.name.as_deref(), Some("Shiro"));
        assert!(srv.clients[&1].inv[0].is_none());
        assert!(srv.mob_msgs().iter().any(|m| matches!(m, ServerMsg::MobName { id, .. } if *id == deer)));
        // Il revient nomme de la sauvegarde.
        let saved = srv.mob_saves();
        assert!(saved.iter().any(|s| s.name.as_deref() == Some("Shiro")));
    }
}
