//! L'eau gardee dans les blocs (G5, voir `shared::mizu`) : le seau qui en gorge un bloc, et ce qu'elle y eteint.
//! La pose dans une source, le seau vide, l'ecoulement, l'eponge et la casse passent par `place`, `use_item`,
//! `sim`, `kaimen` et `World::set`.
use crate::Server;
use shared::proto::sound;

impl Server {
    /// Gorge d'eau le bloc en `p` : l'irori et les bougies allumes s'y eteignent (CampfireBlock.placeLiquid,
    /// AbstractCandleBlock). Vrai s'il ne la gardait pas encore et peut la garder.
    pub(crate) fn waterlog(&mut self, p: [i32; 3]) -> bool {
        if !self.world.set_wet(p, true) {
            return false;
        }
        self.douse_irori(p);
        self.snuff_candle(p);
        self.sound(p, sound::SPLASH, 0);
        // Le hoshi-momen rempli au seau se regonfle (DriedGhastBlock.placeLiquid).
        if self.world.get(p).is_some_and(|(b, _)| b == shared::momen::HOSHI_MOMEN) {
            self.sound(p, sound::ITTAN, crate::mobs::ittan::S_PLACE_WET);
            self.world.schedule(p, shared::momen::HOSHI_MOMEN, self.en_ticks(shared::momen::HYDRATATION), 0);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server, Stack};
    use shared::blocks::{AIR, STONE, WATER};
    use shared::items;

    fn pool() -> Server {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for y in 199..=204 {
                    srv.world.set([x, y, z], if y == 199 { STONE } else { AIR }, 0);
                }
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 200.0, 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv
    }

    /// Une marche posee dans une source s'en gorge ; casse, elle laisse sa source ; le seau vide l'y reprend et le
    /// seau d'eau la lui rend ; un demi-bloc complete en bloc plein chasse l'eau.
    #[test]
    fn the_stairs_keep_their_water() {
        let mut srv = pool();
        let stairs = shared::woods::stairs(0);
        let at = [8, 200, 8];
        srv.world.set(at, WATER, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(stairs as items::Id, 8));
        assert!(srv.place(1, [8, 199, 8], at));
        assert_eq!(srv.world.get(at).map(|x| x.0), Some(stairs));
        assert!(srv.world.wet(at) && srv.world.water(at), "gorgee d'eau");
        // Une marche posee a sec ne l'est pas.
        assert!(srv.place(1, [9, 199, 8], [9, 200, 8]));
        assert!(!srv.world.wet([9, 200, 8]));

        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        srv.use_item(1, Some((at, [8, 201, 8])));
        assert!(!srv.world.wet(at) && srv.world.get(at).map(|x| x.0) == Some(stairs), "le seau la reprend");
        assert_eq!(srv.clients[&1].inv[0].unwrap().id, items::WATER_BUCKET);
        srv.use_item(1, Some((at, [8, 201, 8])));
        assert!(srv.world.wet(at), "le seau la rend");
        assert_eq!(srv.world.get([8, 201, 8]).map(|x| x.0), Some(AIR), "pas d'eau a cote");

        srv.break_block(at, false);
        assert_eq!(srv.world.get(at), Some((WATER, 0)), "sa source reste");

        // Le demi-bloc gorge d'eau, complete, devient plein et sec.
        let slab = shared::woods::slab(0);
        let s = [4, 200, 4];
        srv.world.set(s, slab, 0);
        assert!(srv.world.set_wet(s, true));
        srv.world.set(s, slab, 2);
        assert!(!srv.world.wet(s) && srv.world.get(s) == Some((slab, 2)));
        // Un bloc plein ne la garde pas.
        assert!(!srv.world.set_wet([4, 199, 4], true));
    }

    /// L'eau gardee coule comme une source, sauf par la face fermee ; la lave qui la touche fige.
    #[test]
    fn the_wet_slab_spills_like_a_source() {
        let mut srv = pool();
        let slab = shared::woods::slab(0);
        // Un demi-bloc du haut, gorge d'eau, sur deux cases de vide : l'eau tombe par-dessous et coule de cote.
        let top = [8, 202, 8];
        srv.world.set(top, slab, 1);
        assert!(srv.world.set_wet(top, true));
        srv.run_updates(60);
        assert_eq!(srv.world.get([8, 201, 8]).map(|x| x.0), Some(WATER), "elle tombe");
        assert_eq!(srv.world.get([10, 200, 8]).map(|x| x.0), Some(WATER), "et s'etale en bas");
        assert_ne!(srv.world.get([8, 203, 8]).map(|x| x.0), Some(WATER), "jamais vers le haut");

        // Un demi-bloc du bas, gorge d'eau, sur une case de vide cernee de pierre : son dessous est ferme.
        let mut srv = pool();
        for x in 0..16 {
            for z in 0..16 {
                if (x, z) != (8, 8) {
                    srv.world.set([x, 200, z], STONE, 0);
                }
            }
        }
        let low = [8, 201, 8];
        srv.world.set(low, slab, 0);
        assert!(srv.world.set_wet(low, true));
        srv.run_updates(60);
        assert_ne!(srv.world.get([8, 200, 8]).map(|x| x.0), Some(WATER), "rien ne passe par dessous");
        assert_eq!(srv.world.get([7, 201, 8]).map(|x| x.0), Some(WATER), "les cotes sont ouverts");
        // Vide, l'eau qu'il a versee s'en va.
        srv.world.set_wet(low, false);
        srv.run_updates(200);
        assert!((5..12).all(|x| srv.world.get([x, 201, 8]).is_some_and(|(b, _)| b != WATER)), "l'eau s'est retiree");

        // La lave a cote d'une marche gorgee d'eau fige.
        let mut srv = pool();
        let stairs = shared::woods::stairs(0);
        srv.world.set([8, 200, 8], stairs, 0);
        srv.world.set_wet([8, 200, 8], true);
        srv.world.set([8, 200, 10], STONE, 0);
        srv.world.set([7, 200, 10], STONE, 0);
        srv.world.set([9, 200, 10], STONE, 0);
        srv.world.set([8, 200, 11], STONE, 0);
        srv.world.set([8, 200, 9], shared::blocks::LAVA, 0);
        srv.run_updates(10);
        assert_eq!(srv.world.get([8, 200, 9]).map(|x| x.0), Some(shared::blocks::OBSIDIAN));
    }

    /// G6 : sur la terre des ames, la lave qui touche l'aogori devient basalte ; ailleurs, non. Le feu se consume
    /// plus vite dans les contrees humides.
    #[test]
    fn soul_soil_and_blue_ice_make_basalt() {
        let mut srv = pool();
        let lava = [8, 200, 8];
        srv.world.set([8, 199, 8], shared::yomi::TAMA_TSUCHI, 0);
        srv.world.set([9, 200, 8], shared::kori::AOGORI, 0);
        srv.world.set(lava, shared::blocks::LAVA, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(lava).map(|x| x.0), Some(shared::blocks::BASALT));
        let mut srv = pool();
        srv.world.set([9, 200, 8], shared::kori::AOGORI, 0);
        srv.world.set(lava, shared::blocks::LAVA, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(lava).map(|x| x.0), Some(shared::blocks::LAVA), "sans la terre des ames, rien");

        let seed = srv.world.graine();
        let find = |want: shared::gen::Pays| (0..600).flat_map(|r: i32| (-r..=r).map(move |a| (a * 16, r * 16))).find(|&(x, z)| shared::gen::pays_at(seed, x, z) == want).unwrap();
        let (sx, sz) = find(shared::gen::Pays::Swamp);
        let (px, pz) = find(shared::gen::Pays::Plains);
        assert!(srv.humid([sx, 100, sz]) && !srv.humid([px, 100, pz]));
    }

    /// L'irori allume que l'eau gorge s'eteint, et ne se rallume pas tant qu'il la garde ; le kaimen l'asseche.
    #[test]
    fn water_douses_and_the_kaimen_drinks() {
        let mut srv = pool();
        let irori = shared::tamashii::IRORI;
        let at = [8, 200, 8];
        srv.world.set(at, irori, 1);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        srv.use_item(1, Some((at, [8, 201, 8])));
        assert!(srv.world.wet(at) && srv.world.get(at) == Some((irori, 0)), "eteint et gorge");
        assert!(!srv.light_irori(at), "ne se rallume pas dans l'eau");
        srv.world.set([8, 200, 9], shared::kaimen::KAIMEN, 0);
        srv.run_updates(5);
        assert!(!srv.world.wet(at), "le kaimen l'a bue");
        assert_eq!(srv.world.get([8, 200, 9]).map(|x| x.0), Some(shared::kaimen::NURE));
        assert!(srv.light_irori(at), "a sec, il se rallume");
    }
}
