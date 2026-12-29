//! G13 : le recueil de recettes cote serveur (voir `shared::recueil`). Il se lit a l'arrivee
//! (`recueil/<compte>.json`), s'ecrit avec la sauvegarde du joueur, s'enrichit quand un objet nouveau passe dans
//! ses mains ou quand il fabrique une recette, et remplit la grille quand il en clique une (ServerPlaceRecipe).
use crate::{Client, Server, Win};
use shared::craft;
use shared::items::{add_to, Slot};
use shared::proto::ServerMsg;
use shared::recueil as rc;
use std::path::PathBuf;

/// La grille donne-t-elle une recette que le joueur connait ? Les recettes speciales (reparer, copier une
/// banniere, teindre...) ne sont pas au recueil et se font toujours, comme dans Minecraft.
pub(crate) fn may_craft(c: &Client) -> bool {
    craft::match_grid(&c.craft).is_none_or(|r| c.recueil.contains(&rc::key(r)))
}

impl Server {
    fn recueil_path(&self, account: &shared::account::Id) -> Option<PathBuf> {
        self.world.dir.as_ref().map(|d| d.join("recueil").join(format!("{}.json", shared::account::format_id(account))))
    }

    pub(crate) fn load_recueil(&mut self, id: u32) {
        let Some(account) = self.clients.get(&id).map(|c| c.account) else { return };
        let keys: Vec<u64> = self.recueil_path(&account).and_then(|p| crate::disque::lire_seulement(&p).and_then(|d| String::from_utf8(d).ok())).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if let Some(c) = self.clients.get_mut(&id) {
            c.recueil = keys.into_iter().collect();
            c.recueil_seen.clear();
            c.inv_dirty = true;
        }
        self.recueil_send_all(id);
    }

    pub(crate) fn save_recueil(&self, id: u32) {
        let Some(c) = self.clients.get(&id).filter(|c| c.ready) else { return };
        let Some(path) = self.recueil_path(&c.account) else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut keys: Vec<u64> = c.recueil.iter().copied().collect();
        keys.sort_unstable();
        let text = serde_json::to_string(&keys).unwrap_or_default();
        crate::disque::ecrire_en_gardant_plus_tard(path, text.into_bytes());
    }

    /// Tout le recueil part au joueur (a l'arrivee, ou quand on lui en retire).
    pub(crate) fn recueil_send_all(&self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let list: Vec<shared::items::Id> = c.recueil.iter().filter_map(|k| rc::index_of(*k)).map(|i| i as shared::items::Id).collect();
        let smelts: Vec<shared::items::Id> = rc::smelt_inputs().into_iter().filter(|i| c.recueil.contains(&rc::smelt_key(*i))).collect();
        c.send(ServerMsg::Recipes { list, smelts, reset: true, toast: false });
    }

    /// Inscrit ces recettes et ces cuissons au recueil du joueur ; celles qu'il ne connaissait pas partent au
    /// client, avec la banniere si `toast`. Renvoie leur nombre.
    pub(crate) fn recueil_learn(&mut self, id: u32, lessons: Vec<usize>, smelts: Vec<shared::items::Id>, toast: bool) -> usize {
        let all = craft::recipes();
        let Some(c) = self.clients.get_mut(&id) else { return 0 };
        let mut fresh: Vec<shared::items::Id> = Vec::new();
        for i in lessons {
            if let Some(r) = all.get(i).filter(|r| rc::shown(r)) {
                if c.recueil.insert(rc::key(r)) {
                    fresh.push(i as shared::items::Id);
                }
            }
        }
        let cooked: Vec<shared::items::Id> = smelts.into_iter().filter(|i| craft::smelt(*i).is_some() && c.recueil.insert(rc::smelt_key(*i))).collect();
        let n = fresh.len() + cooked.len();
        if n > 0 {
            c.send(ServerMsg::Recipes { list: fresh, smelts: cooked, reset: false, toast });
        }
        n
    }

    /// Retire ces recettes et ces cuissons du recueil du joueur. Renvoie leur nombre.
    pub(crate) fn recueil_forget(&mut self, id: u32, lessons: Vec<usize>, smelts: Vec<shared::items::Id>) -> usize {
        let all = craft::recipes();
        let Some(c) = self.clients.get_mut(&id) else { return 0 };
        let n = lessons.iter().filter_map(|i| all.get(*i)).filter(|r| c.recueil.remove(&rc::key(r))).count() + smelts.iter().filter(|i| c.recueil.remove(&rc::smelt_key(**i))).count();
        if n > 0 {
            self.recueil_send_all(id);
        }
        n
    }

    /// Une recette cliquee au recueil : ce que porte la grille retourne a l'inventaire, puis la grille se remplit
    /// d'un jeu de plus de cette recette (Maj : d'autant de jeux que possible, une pile au plus par case). S'il
    /// manque de quoi en faire un, la grille reste vide et le client dessine la recette en filigrane.
    pub(crate) fn fill_grid(&mut self, id: u32, index: usize, all: bool) {
        let Some(r) = craft::recipes().get(index) else { return };
        let Some(c) = self.clients.get_mut(&id) else { return };
        let table = match c.window {
            Win::Table => true,
            Win::Inventory => false,
            _ => return,
        };
        if c.dead || !rc::shown(r) || !c.recueil.contains(&rc::key(r)) || rc::layout(r, table).is_none() {
            return;
        }
        let now = rc::sets_in(r, &c.craft);
        let mut inv = c.inv;
        for st in c.craft.iter().flatten() {
            // L'inventaire n'a pas la place de reprendre la grille : rien ne bouge.
            if add_to(&mut inv, *st).is_some() {
                return;
            }
        }
        let want = if all { 64 } else { now.saturating_add(1) };
        let k = rc::most(r, &inv, table, want);
        let mut grid: [Slot; 9] = [None; 9];
        if k > 0 {
            if let Some(g) = rc::place(r, &mut inv, table, k) {
                grid = g;
            }
        }
        c.inv = inv;
        c.craft = grid;
        c.inv_dirty = true;
    }

    /// Une cuisson cliquee au recueil du four : ce que porte sa case d'entree, si c'est autre chose, retourne a
    /// l'inventaire ; puis un objet de plus y passe (Maj : jusqu'a la pile pleine).
    pub(crate) fn fill_furnace(&mut self, id: u32, input: shared::items::Id, all: bool) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Win::Furnace(p) = c.window else { return };
        let kind = self.world.bloc_de(p);
        let machine = shared::apport::machine_de(kind);
        if c.dead || !shared::ro::accepte(kind, input) || !machine && !c.recueil.contains(&rc::smelt_key(input)) {
            return;
        }
        let Some(f) = self.world.furnaces.get_mut(&p) else { return };
        if let Some(old) = f.input.filter(|s| s.id != input) {
            let mut inv = c.inv;
            if add_to(&mut inv, old).is_some() {
                return;
            }
            c.inv = inv;
            f.input = None;
        }
        let have = f.input.map_or(0, |s| s.n);
        let room = shared::items::max_stack(input).saturating_sub(have);
        let mut want = if all { room } else { room.min(1) };
        for slot in c.inv.iter_mut() {
            let Some(st) = slot.as_mut().filter(|s| want > 0 && s.id == input && f.input.is_none_or(|i| shared::items::same(&i, s))) else { continue };
            let moved = st.n.min(want);
            f.input = Some(shared::items::Stack { n: f.input.map_or(0, |i| i.n) + moved, ..*st });
            st.n -= moved;
            want -= moved;
            if st.n == 0 {
                *slot = None;
            }
        }
        c.inv_dirty = true;
        self.cont_dirty.insert(p);
    }

    /// `/recette donner|retirer <cibles> <*|objet>` (`/recipe give|take`) : toutes les recettes, ou celles qui
    /// donnent cet objet (et les cuissons qui le donnent).
    pub(crate) fn cmd_recipe(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let give = match args.first().copied() {
            Some("donner" | "give") => true,
            Some("retirer" | "take") => false,
            _ => return Err("Usage : /recette donner|retirer <cibles> <*|objet>".into()),
        };
        let who = self.targets(id, args.get(1))?;
        let what = args.get(2).copied().ok_or("Il manque la recette (* pour toutes)")?;
        let (pick, cook) = recipes_of(what)?;
        let mut total = 0;
        for w in &who {
            total += if give { self.recueil_learn(*w, pick.clone(), cook.clone(), true) } else { self.recueil_forget(*w, pick.clone(), cook.clone()) };
        }
        if total == 0 {
            return Err(if give { "Ces recettes étaient déjà connues".into() } else { "Ces recettes n'étaient pas connues".into() });
        }
        let whom = if who.len() == 1 { self.clients.get(&who[0]).map(|c| c.name.clone()).unwrap_or_default() } else { format!("{} joueurs", who.len()) };
        Ok(if give { format!("{total} recette(s) apprise(s) à {whom}") } else { format!("{total} recette(s) retirée(s) à {whom}") })
    }
}

/// Les recettes et les cuissons qui donnent cet objet (`*` : toutes).
fn recipes_of(what: &str) -> Result<(Vec<usize>, Vec<shared::items::Id>), String> {
    let all = craft::recipes();
    if what == "*" {
        return Ok(((0..all.len()).filter(|&i| rc::shown(&all[i])).collect(), rc::smelt_inputs()));
    }
    let item = shared::commands::item_from(shared::selecteur::bare(what)).ok_or_else(|| format!("Recette inconnue : {what}"))?;
    let v: Vec<usize> = craft::pour(item).into_iter().filter(|&i| rc::shown(&all[i])).collect();
    let c: Vec<shared::items::Id> = rc::smelt_inputs().into_iter().filter(|i| craft::smelt(*i) == Some(item)).collect();
    if v.is_empty() && c.is_empty() {
        return Err(format!("Aucune recette ne donne {}", shared::items::name(item)));
    }
    Ok((v, c))
}

impl Server {
    /// G18 : un clic droit avec un densho : ses recettes vont au recueil, et il se consume (pas en creatif ; vide,
    /// il ne fait rien) (KnowledgeBookItem.use). Vrai si l'objet tenu est un densho.
    pub(crate) fn densho_use(&mut self, id: u32) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]).filter(|st| st.id == shared::kaseki::DENSHO) else { return false };
        let words: Vec<String> = self.names.get(&st.art).and_then(|t| t.strip_prefix("densho:")).map(|t| t.split('|').filter(|w| !w.is_empty()).map(str::to_string).collect()).unwrap_or_default();
        if words.is_empty() {
            return true;
        }
        let (mut pick, mut cook) = (Vec::new(), Vec::new());
        for w in &words {
            if let Ok((p, c)) = recipes_of(w) {
                pick.extend(p);
                cook.extend(c);
            }
        }
        self.recueil_learn(id, pick, cook, true);
        self.consume_held(id);
        self.act(id, shared::proto::act::SWING);
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use shared::items::Stack;
    use std::sync::mpsc;

    fn run(srv: &mut Server, line: &str) -> Result<String, String> {
        srv.command(1, "Ren", line.trim_start_matches('/'))
    }

    /// G18 : le densho apprend ses recettes et se consume ; vide, il ne fait rien.
    #[test]
    fn the_knowledge_book_teaches_and_is_used_up() {
        let mut srv = Server::new(7, None);
        srv.rules.cheats = true;
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [0.5, 300.0, 0.5]);
        cl.ready = true;
        cl.name = "Ren".into();
        srv.clients.insert(1, cl);
        let all = craft::recipes();
        let bench = all.iter().position(|r| r.out == CRAFT as shared::items::Id).unwrap();
        let key = shared::recueil::key(&all[bench]);
        let word = shared::commands::item_word(CRAFT as shared::items::Id);
        assert!(run(&mut srv, &format!("/donner @s densho[recettes=[\"minecraft:{word}\"]]")).is_ok());
        let slot = srv.clients[&1].inv.iter().position(|s| s.is_some_and(|s| s.id == shared::kaseki::DENSHO)).unwrap();
        srv.clients.get_mut(&1).unwrap().sel = slot;
        assert!(srv.densho_use(1));
        assert!(srv.clients[&1].recueil.contains(&key), "la recette est apprise");
        assert!(srv.clients[&1].inv[slot].is_none(), "le livre se consume");
        // Vide, il reste dans la main.
        srv.clients.get_mut(&1).unwrap().inv[slot] = Some(Stack::new(shared::kaseki::DENSHO, 1));
        assert!(srv.densho_use(1));
        assert!(srv.clients[&1].inv[slot].is_some());
        assert!(run(&mut srv, "/donner @s densho[recettes=rien_du_tout]").is_err());
    }

    #[test]
    fn the_recipe_book_learns_fills_and_limits() {
        let mut srv = Server::new(7, None);
        srv.rules.cheats = true;
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [0.5, 300.0, 0.5]);
        cl.ready = true;
        cl.name = "Ren".into();
        srv.clients.insert(1, cl);
        let planks = shared::woods::planks(0) as shared::items::Id;
        let all = craft::recipes();
        let bench = all.iter().position(|r| r.out == CRAFT as shared::items::Id).unwrap();
        let key = shared::recueil::key(&all[bench]);
        assert!(!srv.clients[&1].recueil.contains(&key));
        // Des planches en main : l'etabli s'apprend, et la banniere part au client.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(planks, 9));
        srv.clients.get_mut(&1).unwrap().inv_dirty = true;
        srv.flush();
        assert!(srv.clients[&1].recueil.contains(&key));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Recipes { ref list, reset: false, toast: true, .. } if list.contains(&(bench as shared::items::Id)))));
        // Un clic remplit la grille de l'inventaire ; un second ajoute un jeu ; Maj en met autant que possible.
        srv.clients.get_mut(&1).unwrap().window = Win::Inventory;
        srv.fill_grid(1, bench, false);
        assert_eq!(srv.clients[&1].craft[0].map(|s| (s.id, s.n)), Some((planks, 1)));
        srv.fill_grid(1, bench, false);
        assert_eq!(srv.clients[&1].craft[4].map(|s| s.n), Some(2));
        srv.fill_grid(1, bench, true);
        assert_eq!([0, 1, 3, 4].map(|k| srv.clients[&1].craft[k].map(|s| s.n)), [Some(2); 4]);
        assert_eq!(srv.clients[&1].inv.iter().flatten().map(|s| s.n).sum::<u8>(), 1);
        // La regle de fabrication limitee : une recette oubliee ne se fabrique plus.
        assert!(run(&mut srv, "/regle fabrication_limitee vrai").is_ok());
        let word = shared::commands::item_word(CRAFT as shared::items::Id);
        assert!(run(&mut srv, &format!("/recette retirer @s {word}")).is_ok());
        assert!(!srv.clients[&1].recueil.contains(&key));
        srv.click(1, SlotRef::CraftOut, false, false);
        assert!(srv.clients[&1].cursor.is_none());
        assert!(run(&mut srv, "/recette donner @s *").is_ok());
        assert!(run(&mut srv, "/recette donner @s *").is_err());
        srv.click(1, SlotRef::CraftOut, false, false);
        assert_eq!(srv.clients[&1].cursor.map(|s| s.id), Some(CRAFT as shared::items::Id));
        // La grille reprend ce qu'elle portait avant de recevoir les ingredients d'une autre recette.
        let stick = all.iter().position(|r| r.out == items::STICK && r.cells.contains(&craft::ANY_PLANKS)).unwrap();
        srv.clients.get_mut(&1).unwrap().cursor = None;
        srv.clients.get_mut(&1).unwrap().inv = [None; 36];
        srv.fill_grid(1, stick, false);
        assert_eq!([0, 3].map(|k| srv.clients[&1].craft[k].map(|s| s.id)), [Some(planks); 2]);
        assert_eq!(srv.clients[&1].inv.iter().flatten().map(|s| s.n as u32).sum::<u32>(), 2);
        // Sans de quoi la faire, la grille se vide dans l'inventaire.
        srv.clients.get_mut(&1).unwrap().inv = [None; 36];
        srv.clients.get_mut(&1).unwrap().craft = [None; 9];
        srv.clients.get_mut(&1).unwrap().craft[0] = Some(Stack::new(blocks::COBBLE as shared::items::Id, 1));
        srv.fill_grid(1, stick, false);
        assert!(srv.clients[&1].craft.iter().all(|s| s.is_none()));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(blocks::COBBLE as shared::items::Id));
        // Le recueil du four : l'argile tenue s'apprend, un clic en met un dans le four, Maj le reste.
        srv.world.ensure((0, 0));
        srv.world.set([1, 300, 1], FURNACE, 0);
        srv.world.furnaces.insert([1, 300, 1], Default::default());
        srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(items::NENDO_BALL, 10));
        srv.clients.get_mut(&1).unwrap().inv_dirty = true;
        srv.flush();
        assert!(srv.clients[&1].recueil.contains(&shared::recueil::smelt_key(items::NENDO_BALL)));
        srv.clients.get_mut(&1).unwrap().window = Win::Furnace([1, 300, 1]);
        srv.fill_furnace(1, items::NENDO_BALL, false);
        assert_eq!(srv.world.furnaces[&[1, 300, 1]].input.map(|s| s.n), Some(1));
        srv.fill_furnace(1, items::NENDO_BALL, true);
        assert_eq!(srv.world.furnaces[&[1, 300, 1]].input.map(|s| s.n), Some(10));
        assert!(srv.clients[&1].inv[5].is_none());
    }
}
