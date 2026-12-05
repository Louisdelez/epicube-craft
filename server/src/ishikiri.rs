//! L'ishikiri-dai, la tailleuse de pierre (StonecutterMenu ; les recettes sont dans `shared::ishikiri`) : une case
//! pour la pierre, une recette choisie qui se garde tant que la pierre reste de la meme sorte.
//! La kajiba (SmithingMenu ; les regles dans `shared::kajiba`) n'a pas de choix a garder : ses trois cases suffisent.
use super::*;

impl Server {
    /// La tailleuse apres un geste dans sa fenetre : une autre pierre (ou plus de pierre) efface la recette choisie
    /// (StonecutterMenu.setupRecipeList) ; `pick` : le joueur vient d'en choisir une (clickMenuButton).
    pub(crate) fn cut_settle(&mut self, id: u32, pick: Option<u8>) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if !matches!(c.window, Win::Ishikiri(_)) || c.dead {
            return;
        }
        let before = c.cut;
        let from = c.craft[0].map_or(0, |s| s.id);
        if from != c.cut_from {
            (c.cut, c.cut_from) = (None, from);
        }
        if let Some(p) = pick.filter(|p| (*p as usize) < shared::ishikiri::cuts(from).len()) {
            c.cut = Some(p);
        }
        if c.cut != before || pick.is_some() {
            c.send(ServerMsg::CutPick { recipe: c.cut });
            c.inv_dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{ISHIKIRI, STONE, STONE_SLAB, STONE_STAIRS};
    use shared::ishi;
    use std::sync::mpsc;

    /// D8c : l'ishikiri-dai s'ouvre d'un clic, n'accepte que la pierre, propose ses coupes ; on prend un demi-bloc
    /// double pour une pierre, Maj-clic taille tout ; une autre pierre efface le choix.
    #[test]
    fn the_stonecutter_offers_cuts_and_keeps_the_pick() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let at = [8, 301, 8];
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=5 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.set(at, ISHIKIRI, 2);
        srv.world.updates.clear();
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 6.5]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        let click = |srv: &mut Server, slot: SlotRef, shift: bool| srv.on_msg(1, ClientMsg::Click { slot, right: false, shift });
        let picks = |rx: &mpsc::Receiver<ServerMsg>| rx.try_iter().filter_map(|m| if let ServerMsg::CutPick { recipe } = m { Some(recipe) } else { None }).collect::<Vec<_>>();
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        assert_eq!(srv.clients[&1].window, Win::Ishikiri(at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Window { kind: WindowKind::Stonecutter })));
        // Un baton n'y va pas ; la pierre, si (Maj-clic depuis l'inventaire).
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.cursor = Some(Stack::new(items::STICK, 1));
        click(&mut srv, SlotRef::Craft(0), false);
        assert!(srv.clients[&1].craft[0].is_none());
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.cursor = None;
        cl.inv[3] = Some(Stack::new(STONE as items::Id, 5));
        click(&mut srv, SlotRef::Inv(3), true);
        assert_eq!(srv.clients[&1].craft[0], Some(Stack::new(STONE as items::Id, 5)));
        // Rien de choisi : rien a prendre. Puis le demi-bloc (la premiere recette).
        click(&mut srv, SlotRef::CraftOut, false);
        assert!(srv.clients[&1].cursor.is_none());
        srv.on_msg(1, ClientMsg::Cut { recipe: 99 });
        assert_eq!(srv.clients[&1].cut, None);
        srv.on_msg(1, ClientMsg::Cut { recipe: 0 });
        assert_eq!(picks(&rx).last(), Some(&Some(0)));
        click(&mut srv, SlotRef::CraftOut, false);
        let cl = &srv.clients[&1];
        assert_eq!(cl.cursor, Some(Stack::new(STONE_SLAB as items::Id, 2)));
        assert_eq!((cl.craft[0].map(|s| s.n), cl.cut), (Some(4), Some(0)));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::SAW, .. })));
        // Les marches, Maj-clic : les quatre pierres restantes, vers l'inventaire ; puis plus de choix.
        srv.clients.get_mut(&1).unwrap().cursor = None;
        srv.on_msg(1, ClientMsg::Cut { recipe: 1 });
        click(&mut srv, SlotRef::CraftOut, true);
        let cl = &srv.clients[&1];
        assert_eq!(cl.inv.iter().flatten().filter(|s| s.id == STONE_STAIRS as items::Id).map(|s| s.n).sum::<u8>(), 4);
        assert_eq!((cl.craft[0], cl.cut), (None, None));
        // Une autre pierre efface le choix ; la meme le garde.
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack::new(STONE as items::Id, 2));
        srv.on_msg(1, ClientMsg::Cut { recipe: 2 });
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack::new(STONE as items::Id, 3));
        srv.cut_settle(1, None);
        assert_eq!(srv.clients[&1].cut, Some(2));
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack::new(ishi::block(ishi::MIKAGE), 3));
        srv.cut_settle(1, None);
        assert_eq!(srv.clients[&1].cut, None);
        // Fermee, elle rend la pierre ; cassee, sa fenetre se ferme.
        srv.close_window(1);
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == ishi::block(ishi::MIKAGE)));
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        srv.world.set(at, AIR, 0);
        srv.tick();
        assert_eq!(srv.clients[&1].window, Win::None);
    }

    /// D8d : la kajiba forge une epee de diamant enchantee en tamahagane ; le gabarit, le lingot et l'epee s'en vont.
    #[test]
    fn the_forge_upgrades_with_its_template() {
        use shared::items::{tool_id, SWORD, TAMAHAGANE, TAMA_GABARIT};
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let at = [8, 301, 8];
        srv.world.set([8, 300, 8], STONE, 0);
        srv.world.set(at, shared::blocks::KAJIBA, 0);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 6.5]);
        cl.ready = true;
        let sword = Stack { ench: shared::ench::Ench::NONE.with(shared::ench::SHARPNESS, 4), ..Stack::new(tool_id(SWORD, 3), 1) };
        cl.inv[0] = Some(sword);
        cl.inv[1] = Some(Stack::new(TAMA_GABARIT, 2));
        cl.inv[2] = Some(Stack::new(TAMAHAGANE, 1));
        srv.clients.insert(1, cl);
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        assert_eq!(srv.clients[&1].window, Win::Kajiba(at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Window { kind: WindowKind::Smithing })));
        // Maj-clic : chacun dans sa case.
        for k in 0..3 {
            srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Inv(k), right: false, shift: true });
        }
        let cl = &srv.clients[&1];
        assert_eq!((cl.craft[0].map(|s| s.n), cl.craft[1].map(|s| s.id), cl.craft[2].map(|s| s.id)), (Some(2), Some(tool_id(SWORD, 3)), Some(TAMAHAGANE)));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::CraftOut, right: false, shift: false });
        let cl = &srv.clients[&1];
        assert_eq!(cl.cursor.map(|s| (s.id, s.ench)), Some((tool_id(SWORD, 4), sword.ench)));
        assert_eq!((cl.craft[0].map(|s| s.n), cl.craft[1], cl.craft[2]), (Some(1), None, None));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::SMITH, .. })));
        // Un baton ne va pas dans la case du metal (un lingot de fer, si : il laque une garniture maki-e).
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.cursor = Some(Stack::new(items::STICK, 1));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Craft(2), right: false, shift: false });
        assert!(srv.clients[&1].craft[2].is_none());
    }
}
