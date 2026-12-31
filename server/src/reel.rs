//! La Terre n'a rien d'invente (lots R de `docs/plan-terre/09-pays-et-astral.md`) : ce qu'un joueur y apporte de magique,
//! ou y fabrique, passe dans sa besace astrale, et lui revient dans l'Astral et dans les autres mondes.
use super::*;
use shared::fictif;

/// Tous les combien de ticks les poches se regardent.
const TOUR: u64 = 10;

/// Cette pile n'a-t-elle rien a faire sur la Terre ?
fn magique(s: &Stack) -> bool {
    fictif::chose(s.id) || !shared::forge::de_forge(s)
}

impl Server {
    /// Le monde actif est-il la vraie Terre, ou rien d'invente n'existe ?
    pub(crate) fn sur_la_terre(&self) -> bool {
        self.dim == shared::terre::GLOBE
    }

    /// Un bloc magique ne fait rien sur la Terre. Vrai si le clic s'arrete la.
    pub(crate) fn sans_pouvoir(&mut self, id: u32, b: blocks::B) -> bool {
        let inerte = self.sur_la_terre() && fictif::chose(b);
        if inerte {
            self.info(id, "Ceci n'a aucun pouvoir sur la Terre");
        }
        inerte
    }

    pub(crate) fn tick_besaces(&mut self) {
        if self.tick % TOUR != 3 {
            return;
        }
        let ici: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim).map(|(id, _)| *id).collect();
        for id in ici {
            if self.sur_la_terre() {
                self.ranger_la_magie(id);
            } else {
                self.rendre_la_besace(id);
            }
        }
    }

    fn ranger_la_magie(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let mut pris: Vec<Stack> = Vec::new();
        for s in c.inv.iter_mut().chain(&mut c.armor).chain(&mut c.craft).chain([&mut c.offhand, &mut c.cursor]) {
            if s.as_ref().is_some_and(magique) {
                pris.extend(s.take());
            }
        }
        if pris.is_empty() {
            return;
        }
        c.inv_dirty = true;
        // En creatif, tout se reprend au catalogue.
        if c.mode == shared::rules::CREATIVE {
            return;
        }
        let Some(qui) = self.compte_de(id) else { return };
        self.vie.besaces.entry(qui).or_default().extend(pris);
        self.info(id, "Ce qui n'existe pas sur la Terre vous attend dans votre besace astrale");
    }

    /// Hors de la Terre, la besace se vide dans les poches, autant qu'elles en prennent.
    fn rendre_la_besace(&mut self, id: u32) {
        let Some(qui) = self.compte_de(id) else { return };
        let Some(sac) = self.vie.besaces.remove(&qui) else { return };
        let Some(c) = self.clients.get_mut(&id) else { return };
        let reste: Vec<Stack> = sac.into_iter().filter_map(|s| add_to(&mut c.inv, s)).collect();
        c.inv_dirty = true;
        if !reste.is_empty() {
            self.vie.besaces.insert(qui, reste);
        }
    }

    /// Les echanges d'un habitant de la Terre : rien d'invente, rien d'enchante.
    pub(crate) fn offres_vraies(offres: &mut Vec<shared::trade::Offer>) {
        offres.retain_mut(|o| {
            o.out.ench = Default::default();
            ![Some(&o.cost), o.cost2.as_ref(), Some(&o.out)].into_iter().flatten().any(|s| fictif::chose(s.id))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une perle et une epee enchantee ne restent pas sur la Terre ; elles reviennent ailleurs, entieres. Une lame bien trempee, si.
    #[test]
    fn la_besace_garde_ce_qui_est_magique() {
        let mut srv = Server::new(7, None);
        let (tx, _rx) = mpsc::channel();
        let id = 1;
        srv.clients.insert(id, Client::new(tx, [0.5, 300.0, 0.5]));
        let mut epee = Stack::new(items::tool_id(items::SWORD, 3), 1);
        epee.ench = epee.ench.with(shared::ench::SHARPNESS, 3).with(shared::ench::FIRE_ASPECT, 1);
        let mut trempee = Stack::new(items::tool_id(items::SWORD, 2), 1);
        trempee.ench = trempee.ench.with(shared::ench::SHARPNESS, 4).with(shared::ench::UNBREAKING, 2).with_work(3);
        let c = srv.clients.get_mut(&id).unwrap();
        (c.inv, c.mode) = ([None; 36], shared::rules::SURVIVAL);
        (c.inv[0], c.inv[1], c.inv[2], c.inv[3]) = (Some(Stack::new(items::PEARL, 5)), Some(epee), Some(Stack::new(items::APPLE, 2)), Some(trempee));
        srv.ranger_la_magie(id);
        let poches = |srv: &Server| srv.clients[&id].inv.iter().flatten().copied().collect::<Vec<_>>();
        assert_eq!(poches(&srv), vec![Stack::new(items::APPLE, 2), trempee]);
        srv.rendre_la_besace(id);
        let la = poches(&srv);
        assert!(la.len() == 4 && la.contains(&epee) && la.contains(&Stack::new(items::PEARL, 5)) && srv.vie.besaces.is_empty());
    }
}
