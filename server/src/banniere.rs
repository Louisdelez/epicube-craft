//! Les bannieres nobori et le metier hataori, comme les bannieres et le metier a tisser de Minecraft 26.3
//! (BannerBlock, WallBannerBlock, StandingAndWallBlockItem, LoomMenu, BannerDuplicateRecipe,
//! CauldronInteractions) :
//! - la banniere se dresse sur un bloc massif, face a qui la pose (seize sens), ou s'accroche a un mur ; elle
//!   garde les motifs de son objet (`World::art`) et les lui rend quand elle tombe ;
//! - le metier tisse un motif a la fois : une banniere et une teinture s'en vont, le katagami reste ;
//! - a l'etabli, une banniere a motifs se copie sur une banniere nue de la meme couleur, et reste ;
//! - le kama plein d'eau lave le dernier motif (voir `chaudron`) ;
//! - a l'etabli, un bouclier prend le fond et les motifs d'une banniere (`shared::nobori::decorate`).
//!
//! Les regles des motifs sont dans `shared::nobori`.
use super::*;

impl Server {
    /// Ou se pose une banniere tenue, et dans quel sens (StandingAndWallBlockItem, BannerBlock, WallBannerBlock) :
    /// on suit les directions du regard, de la plus proche a la plus lointaine, celle du bloc clique d'abord ; vers
    /// le bas, elle se dresse sur un bloc massif, face au joueur ; de cote, elle s'accroche au premier mur massif
    /// que le regard rencontre, dos a lui. Rend le bloc et sa metadonnee, ou rien si elle ne tient nulle part.
    pub(crate) fn banner_state(&self, cell: [i32; 3], face: Option<[i32; 3]>, look: [f64; 3], yaw: f64, standing: blocks::B) -> Option<(blocks::B, u8)> {
        use shared::signal::{add, neg, DIRS4};
        let mut dirs = shared::nobori::nearest_directions(look);
        if let Some(i) = face.and_then(|n| dirs.iter().position(|d| *d == neg(n))) {
            dirs[..=i].rotate_right(1);
        }
        let massive = |d: [i32; 3]| self.world.get(add(cell, d)).is_some_and(|(b, m)| blocks::massive(b, m));
        let color = shared::dyes::banner_any(standing)?;
        let wall = dirs.iter().find(|d| d[1] == 0 && massive(**d)).and_then(|d| DIRS4.iter().position(|f| *f == neg(*d))).map(|f| (shared::dyes::wall_banner(color), f as u8));
        for d in dirs {
            match d {
                [0, 1, 0] => {}
                [0, -1, 0] if massive(d) => return Some((shared::dyes::banner(color), shared::nobori::rotation(yaw))),
                [0, -1, 0] => {}
                _ if wall.is_some() => return wall,
                _ => {}
            }
        }
        None
    }

    /// Le metier hataori apres un geste dans sa fenetre : le motif choisi suit ce que portent ses cases
    /// (LoomMenu.slotsChanged) ; `pick` : le joueur vient d'en choisir un (clickMenuButton).
    pub(crate) fn loom_settle(&mut self, id: u32, pick: Option<u8>) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if !matches!(c.window, Win::Loom(_)) || c.dead {
            return;
        }
        let before = c.loom;
        if let Some(p) = pick.filter(|p| shared::nobori::selectable(c.craft[2]).contains(p)) {
            c.loom = Some(p);
        }
        c.loom = shared::nobori::selection(c.loom, c.craft[0], c.craft[1], c.craft[2]);
        if c.loom != before || pick.is_some() {
            c.send(ServerMsg::LoomPick { pattern: c.loom });
            c.inv_dirty = true;
        }
    }
}

impl Server {
    /// Aide au developpement (EPICUBE_DEMO=bannieres) : une rangee de bannieres a motifs tournees vers le joueur,
    /// un mur qui en porte quatre, et un metier hataori.
    pub(crate) fn demo_banners(&mut self) {
        use shared::blocks::{AIR, GRASS, LOOM, PLANKS};
        use shared::dyes as d;
        use shared::nobori as n;
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let put = |srv: &mut Server, x: i32, dy: i32, z: i32, b: shared::blocks::B, m: u8, art: u64| {
            let p = [o[0] + x, o[1] + dy, o[2] + z];
            srv.world.ensure((p[0] >> 4, p[2] >> 4));
            srv.world.set(p, b, m);
            if art != 0 {
                srv.world.set_art(p, art);
            }
        };
        for z in -8..=12 {
            for x in -1..=13 {
                put(self, x, -1, z, GRASS, 0, 0);
                for dy in 0..9 {
                    put(self, x, dy, z, AIR, 0, 0);
                }
            }
        }
        let standing: [(u8, u8, &[(u8, u8)]); 7] = [
            (d::WHITE, 8, &[(n::CIRCLE, d::RED)]),
            (d::RED, 7, &[(n::KIKU, d::YELLOW)]),
            (d::BLUE, 9, &[(n::GRADIENT, d::WHITE), (n::TOMOE, d::WHITE)]),
            (d::BLACK, 8, &[(n::YAMAGATA, d::WHITE), (n::DOKURO, d::WHITE)]),
            (d::GREEN, 8, &[(n::STRIPE_CENTER, d::YELLOW), (n::BORDER, d::BLACK)]),
            (d::PURPLE, 6, &[(n::CROSS, d::WHITE), (n::RHOMBUS, d::ORANGE), (n::TRIANGLES_BOTTOM, d::BLACK)]),
            (d::YELLOW, 10, &[(n::ISHIGAKI, d::BROWN), (n::INOSHISHI, d::BLACK)]),
        ];
        for (k, (color, turn, layers)) in standing.into_iter().enumerate() {
            put(self, 2 * k as i32, 0, 2, d::banner(color), turn, n::pack(layers));
        }
        for x in 0..=12 {
            for dy in 0..4 {
                put(self, x, dy, 7, PLANKS, 0, 0);
            }
        }
        let hung: [(u8, &[(u8, u8)]); 4] = [
            (d::LIGHT_BLUE, &[(n::UZUMAKI, d::WHITE)]),
            (d::WHITE, &[(n::KAZE, d::CYAN), (n::STRIPE_BOTTOM, d::CYAN)]),
            (d::ORANGE, &[(n::CHOCHIN, d::BLACK)]),
            (d::LIME, &[(n::GLOBE, d::BLUE), (n::BORDER, d::BLUE)]),
        ];
        for (k, (color, layers)) in hung.into_iter().enumerate() {
            put(self, 1 + 3 * k as i32, 2, 6, d::wall_banner(color), 3, n::pack(layers));
        }
        put(self, 12, 0, 4, LOOM, 3, 0);
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 6.5, o[1] as f64, o[2] as f64 - 3.5];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{KAMA, LOOM, STONE};
    use shared::nobori::{self, BORDER, CIRCLE, KIKU};
    use shared::{dyes, signal::DIRS4};
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.world.art_changes.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.on_ground = true;
        cl.sent.insert((0, 0));
        srv.clients.insert(1, cl);
        rx
    }

    fn hold(srv: &mut Server, st: Option<Stack>) {
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.sel = 0;
        cl.inv[0] = st;
    }

    /// Le regard du joueur : `yaw` (0 vers +z, pi/2 vers +x) et `pitch` (negatif vers le bas).
    fn look(srv: &mut Server, yaw: f64, pitch: f64) {
        let cl = srv.clients.get_mut(&1).unwrap();
        (cl.yaw, cl.pitch) = (yaw, pitch);
    }

    /// La banniere se dresse sur le bloc clique par le dessus, face au joueur ; cliquee contre un mur, elle s'y
    /// accroche ; sous un plafond, elle cherche un mur dans le sens du regard ; elle garde ses motifs, poses puis
    /// rendus.
    #[test]
    fn banners_stand_or_hang_and_keep_their_patterns() {
        use std::f64::consts::PI;
        let (mut srv, c) = lab();
        let rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.5]);
        let (red, wall) = (dyes::banner(dyes::RED), dyes::wall_banner(dyes::RED));
        let art = nobori::pack(&[(CIRCLE, dyes::WHITE), (BORDER, dyes::BLACK)]);
        let up = [c[0], c[1] + 1, c[2]];
        // Sur le sol, en regardant vers +z : debout, tournee vers le joueur (le sens 8, vers -z).
        look(&mut srv, 0.0, -0.3);
        hold(&mut srv, Some(Stack { art, ..Stack::new(red as shared::items::Id, 3) }));
        assert!(srv.place(1, c, up));
        assert_eq!(srv.world.get(up), Some((red, 8)));
        assert_eq!((srv.world.art(up), srv.clients[&1].inv[0].map(|s| (s.n, s.art))), (art, Some((2, art))));
        srv.flush();
        let got: Vec<ServerMsg> = rx.try_iter().collect();
        let block = got.iter().position(|m| matches!(m, ServerMsg::BlockChange { pos, b, .. } if *pos == up && *b == red));
        let adorned = got.iter().position(|m| matches!(m, ServerMsg::Art { pos, art: a } if *pos == up && *a == art));
        assert!(block.is_some() && adorned > block, "les motifs suivent le bloc");
        // Le regard tourne d'un huitieme de tour vers +x : un sens de plus sur seize, deux fois.
        srv.world.set(up, AIR, 0);
        look(&mut srv, PI / 4.0, -0.3);
        assert!(srv.place(1, c, up));
        assert_eq!(srv.world.get(up), Some((red, 10)));
        // Cassee, elle rend son objet et ses motifs ; en creatif (sans recolte), rien.
        srv.break_block(up, true);
        assert_eq!(srv.world.get(up), Some((AIR, 0)));
        assert_eq!(srv.world.art(up), 0);
        assert_eq!(srv.drops.iter().map(|d| (d.stack.id, d.stack.n, d.stack.art)).collect::<Vec<_>>(), vec![(red as shared::items::Id, 1, art)]);
        srv.drops.clear();
        // Contre un mur a +z : accrochee, dos au mur (elle regarde -z, le sens 3 de DIRS4).
        let (w1, w2) = ([c[0], c[1] + 2, c[2] + 3], [c[0], c[1] + 2, c[2] + 2]);
        srv.world.set(w1, STONE, 0);
        look(&mut srv, 0.0, 0.0);
        assert!(srv.place(1, w1, w2));
        assert_eq!(srv.world.get(w2), Some((wall, 3)));
        assert_eq!((DIRS4[3], srv.world.art(w2)), ([0, 0, -1], art));
        assert_eq!(items::support_dir(wall, 3), [0, 0, 1]);
        // Le mur s'en va : elle tombe, en banniere debout (le seul objet), avec ses motifs.
        srv.world.set(w1, AIR, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(w2), Some((AIR, 0)));
        assert_eq!(srv.drops.iter().map(|d| (d.stack.id, d.stack.art)).collect::<Vec<_>>(), vec![(red as shared::items::Id, art)]);
        srv.drops.clear();
        // Sous un plafond, sans mur ni sol a portee : elle ne tient pas. Avec un mur dans le sens du regard, elle
        // s'y accroche.
        hold(&mut srv, Some(Stack::new(red as shared::items::Id, 4)));
        let (roof, under) = ([c[0], c[1] + 4, c[2]], [c[0], c[1] + 3, c[2]]);
        srv.world.set(roof, STONE, 0);
        assert!(!srv.place(1, roof, under));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(4));
        srv.world.set([c[0] + 1, c[1] + 3, c[2]], STONE, 0);
        look(&mut srv, PI / 2.0 - 0.2, 0.1);
        assert!(srv.place(1, roof, under));
        assert_eq!(srv.world.get(under), Some((wall, 1)), "dos au mur de +x : elle regarde -x");
        assert_eq!(srv.world.art(under), 0);
        // Une banniere sans motifs par-dessus une autre : pas de parure fantome.
        srv.world.set(under, AIR, 0);
        // Sur le sol clique de cote (une case d'herbe remplacee n'a pas de face) : le regard decide.
        srv.world.set(up, blocks::TALLGRASS, 0);
        look(&mut srv, 0.0, -1.2);
        assert!(srv.place(1, up, [up[0], up[1] + 1, up[2]]));
        assert_eq!(srv.world.get(up).map(|x| x.0), Some(red));
        // Le sol s'en va : la banniere debout tombe.
        srv.world.set(c, AIR, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(up), Some((AIR, 0)));
        // Un poussoir ne la deplace pas ; elle ne retient pas les corps.
        assert_eq!(shared::props::props(red).map(|p| p.piston), Some(shared::props::P_BLOQUE));
        assert!(!blocks::solid(red, 0) && !blocks::solid(wall, 0));
    }

    /// Le metier hataori : une banniere, une teinture, un motif choisi ; chaque banniere tissee prend une banniere
    /// et une teinture ; le katagami reste ; six motifs au plus.
    #[test]
    fn the_loom_weaves_patterns() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 1.5]);
        let at = [c[0], c[1] + 1, c[2]];
        srv.world.set(at, LOOM, 2);
        let white = dyes::banner(dyes::WHITE) as shared::items::Id;
        let click = |srv: &mut Server, slot: SlotRef, right: bool, shift: bool| srv.on_msg(1, ClientMsg::Click { slot, right, shift });
        let picks = |rx: &mpsc::Receiver<ServerMsg>| rx.try_iter().filter_map(|m| if let ServerMsg::LoomPick { pattern } = m { Some(pattern) } else { None }).collect::<Vec<_>>();
        let out = |srv: &mut Server, rx: &mpsc::Receiver<ServerMsg>| {
            srv.clients.get_mut(&1).unwrap().inv_dirty = true;
            srv.flush();
            rx.try_iter().filter_map(|m| if let ServerMsg::Inventory { craft_out, .. } = m { Some(craft_out) } else { None }).last().flatten()
        };
        // Le clic droit sur le metier ouvre sa fenetre.
        hold(&mut srv, None);
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        assert_eq!(srv.clients[&1].window, Win::Loom(at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Window { kind: WindowKind::Loom })));
        // Chaque case n'accepte que ce qu'elle attend.
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.inv[0] = Some(Stack::new(white, 5));
        cl.inv[1] = Some(Stack::new(dyes::dye(dyes::RED), 3));
        cl.inv[2] = Some(Stack::new(nobori::katagami_of(KIKU).unwrap(), 1));
        cl.cursor = Some(Stack::new(dyes::dye(dyes::RED), 1));
        click(&mut srv, SlotRef::Craft(0), false, false);
        click(&mut srv, SlotRef::Craft(2), false, false);
        assert!(srv.clients[&1].craft[0].is_none() && srv.clients[&1].craft[2].is_none(), "une teinture ne va ni a la banniere ni au katagami");
        click(&mut srv, SlotRef::Craft(1), false, false);
        assert_eq!(srv.clients[&1].craft[1].map(|s| s.n), Some(1));
        assert!(srv.clients[&1].cursor.is_none());
        // Maj-clic : la banniere, la teinture et le katagami vont chacun dans leur case.
        for k in 0..3 {
            click(&mut srv, SlotRef::Inv(k), false, true);
        }
        let cl = &srv.clients[&1];
        assert_eq!((cl.craft[0].map(|s| (s.id, s.n)), cl.craft[1].map(|s| s.n), cl.craft[2].map(|s| s.id)), (Some((white, 5)), Some(4), nobori::katagami_of(KIKU)));
        // Un katagami pose : son motif est choisi d'office.
        assert_eq!(picks(&rx).last(), Some(&Some(KIKU)));
        assert_eq!(out(&mut srv, &rx).map(|s| (s.id, s.n, nobori::unpack(s.art))), Some((white, 1, vec![(KIKU, dyes::RED)])));
        // On retire le katagami : plus rien de choisi, puis on choisit le disque.
        click(&mut srv, SlotRef::Craft(2), false, true);
        assert!(srv.clients[&1].craft[2].is_none());
        assert_eq!(picks(&rx).last(), Some(&None));
        assert!(out(&mut srv, &rx).is_none());
        srv.on_msg(1, ClientMsg::Loom { pattern: KIKU });
        assert_eq!(picks(&rx).last(), Some(&None), "le chrysantheme demande son katagami");
        srv.on_msg(1, ClientMsg::Loom { pattern: CIRCLE });
        assert_eq!(picks(&rx).last(), Some(&Some(CIRCLE)));
        // On prend la banniere tissee : une banniere et une teinture de moins, le motif reste choisi.
        click(&mut srv, SlotRef::CraftOut, false, false);
        let cl = &srv.clients[&1];
        assert_eq!(cl.cursor.map(|s| (s.id, s.n, nobori::unpack(s.art))), Some((white, 1, vec![(CIRCLE, dyes::RED)])));
        assert_eq!((cl.craft[0].map(|s| s.n), cl.craft[1].map(|s| s.n), cl.loom), (Some(4), Some(3), Some(CIRCLE)));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::LOOM, .. })));
        // Une seconde, pareille, s'ajoute a celle du curseur.
        click(&mut srv, SlotRef::CraftOut, false, false);
        assert_eq!(srv.clients[&1].cursor.map(|s| s.n), Some(2));
        // Maj-clic : tout ce que la teinture permet (il en reste deux), vers l'inventaire.
        srv.clients.get_mut(&1).unwrap().cursor = None;
        click(&mut srv, SlotRef::CraftOut, false, true);
        let cl = &srv.clients[&1];
        assert_eq!((cl.craft[0].map(|s| s.n), cl.craft[1], cl.loom), (Some(1), None, None));
        assert_eq!(cl.inv.iter().flatten().filter(|s| s.id == white && s.art != 0).map(|s| s.n as u32).sum::<u32>(), 2);
        assert!(out(&mut srv, &rx).is_none(), "plus de teinture : plus rien a tisser");
        // Six motifs : le metier ne propose plus rien.
        let full = nobori::pack(&[(CIRCLE, 0); 6]);
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack { art: full, ..Stack::new(white, 1) });
        cl.craft[1] = Some(Stack::new(dyes::dye(dyes::BLUE), 1));
        srv.on_msg(1, ClientMsg::Loom { pattern: BORDER });
        assert_eq!(srv.clients[&1].loom, None);
        assert!(out(&mut srv, &rx).is_none());
        click(&mut srv, SlotRef::CraftOut, false, false);
        assert!(srv.clients[&1].cursor.is_none());
        // La fenetre fermee rend ce que portaient les cases ; le metier casse, elle se ferme.
        srv.close_window(1);
        let cl = &srv.clients[&1];
        assert!(cl.craft.iter().all(|s| s.is_none()) && cl.inv.iter().flatten().any(|s| s.art == full));
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        assert_eq!(srv.clients[&1].window, Win::Loom(at));
        srv.world.set(at, AIR, 0);
        srv.tick();
        assert_eq!(srv.clients[&1].window, Win::None);
    }

    /// A l'etabli, une banniere a motifs se copie sur une banniere nue de la meme couleur et reste dans sa case ; le
    /// kama plein d'eau lave le dernier motif et baisse d'un niveau.
    /// G7 : une piece de cuir et des teintures a l'etabli, la piece teinte ; portee, les autres le voient ; le kama
    /// la lave.
    #[test]
    fn leather_is_dyed_and_washed() {
        let (mut srv, c) = lab();
        let (tx2, rx2) = mpsc::channel();
        let mut other = Client::new(tx2, [c[0] as f64 + 3.5, c[1] as f64 + 1.0, c[2] as f64 + 3.5]);
        other.ready = true;
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 1.5]);
        srv.clients.insert(2, other);
        let cap = shared::items::armor_id(shared::items::HEAD, 0);
        srv.open_window(1, Win::Table);
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack::new(cap, 1));
        cl.craft[1] = Some(Stack::new(dyes::dye(dyes::BLUE), 1));
        srv.click(1, SlotRef::CraftOut, false, false);
        let dyed = srv.clients[&1].cursor.expect("le bonnet teint");
        assert_eq!(shared::somekawa::color(&dyed), Some(dyes::RGB[dyes::BLUE as usize]));
        srv.clients.get_mut(&1).unwrap().cursor = None;
        srv.close_window(1);
        // Porte, il est annonce aux autres.
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(dyed);
        srv.flush();
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::Tints { id: 1, mob: false, tints } if shared::somekawa::rgb_of(tints[0]).is_some())));
        // Le kama le lave.
        srv.clients.get_mut(&1).unwrap().armor[0] = None;
        let kama = [c[0], c[1] + 1, c[2]];
        srv.world.set(kama, KAMA, chaudron::kama_meta(chaudron::KAMA_WATER, 3));
        hold(&mut srv, Some(dyed));
        assert!(srv.leather_wash(1, kama, 3));
        assert_eq!(srv.world.get(kama), Some((KAMA, chaudron::kama_meta(chaudron::KAMA_WATER, 2))));
        assert_eq!(srv.clients[&1].inv[0].and_then(|s| shared::somekawa::color(&s)), None);
    }

    #[test]
    fn banners_are_copied_and_washed() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 1.5]);
        let white = dyes::banner(dyes::WHITE) as shared::items::Id;
        let art = nobori::pack(&[(CIRCLE, dyes::RED), (BORDER, dyes::BLACK)]);
        srv.open_window(1, Win::Table);
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack { art, ..Stack::new(white, 1) });
        cl.craft[4] = Some(Stack::new(white, 3));
        srv.click(1, SlotRef::CraftOut, false, false);
        let cl = &srv.clients[&1];
        assert_eq!(cl.cursor.map(|s| (s.id, s.n, s.art)), Some((white, 1, art)));
        assert_eq!((cl.craft[0].map(|s| (s.n, s.art)), cl.craft[4].map(|s| s.n)), (Some((1, art)), Some(2)), "la banniere a motifs reste");
        // Maj-clic : les deux bannieres nues qui restent, copiees elles aussi.
        srv.clients.get_mut(&1).unwrap().cursor = None;
        srv.click(1, SlotRef::CraftOut, false, true);
        let cl = &srv.clients[&1];
        assert_eq!((cl.craft[0].map(|s| s.art), cl.craft[4]), (Some(art), None));
        assert_eq!(cl.inv.iter().flatten().filter(|s| s.id == white && s.art == art).map(|s| s.n as u32).sum::<u32>(), 2);
        srv.close_window(1);
        for s in srv.clients.get_mut(&1).unwrap().inv.iter_mut() {
            *s = None;
        }
        // Le kama plein d'eau : un motif de moins, un niveau de moins ; la banniere nue n'y fait rien.
        let kama = [c[0], c[1] + 1, c[2]];
        srv.world.set(kama, KAMA, chaudron::kama_meta(chaudron::KAMA_WATER, 3));
        hold(&mut srv, Some(Stack { art, ..Stack::new(white, 1) }));
        assert!(srv.kama_use(1, kama, chaudron::kama_meta(chaudron::KAMA_WATER, 3)));
        assert_eq!(srv.world.get(kama), Some((KAMA, chaudron::kama_meta(chaudron::KAMA_WATER, 2))));
        assert_eq!(srv.clients[&1].inv[0].map(|s| (s.n, nobori::unpack(s.art))), Some((1, vec![(CIRCLE, dyes::RED)])));
        // D'une pile de trois : une seule est lavee, et rejoint le sac.
        hold(&mut srv, Some(Stack { art, ..Stack::new(white, 3) }));
        assert!(srv.kama_use(1, kama, chaudron::kama_meta(chaudron::KAMA_WATER, 2)));
        let cl = &srv.clients[&1];
        assert_eq!(cl.inv[0].map(|s| (s.n, s.art)), Some((2, art)));
        assert!(cl.inv[1..].iter().flatten().any(|s| s.id == white && s.n == 1 && nobori::count(s.art) == 1));
        assert_eq!(srv.world.get(kama), Some((KAMA, chaudron::kama_meta(chaudron::KAMA_WATER, 1))));
        hold(&mut srv, Some(Stack::new(white, 1)));
        assert!(!srv.kama_use(1, kama, chaudron::kama_meta(chaudron::KAMA_WATER, 1)), "rien a laver");
        // Un kama vide ne lave rien.
        srv.world.set(kama, KAMA, 0);
        hold(&mut srv, Some(Stack { art, ..Stack::new(white, 1) }));
        assert!(!srv.kama_use(1, kama, 0));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.art), Some(art));
    }
    /// Un bouclier et une banniere a l'etabli : le bouclier pare garde son usure, la banniere est prise ; ceux qui
    /// le voient recoivent sa parure, en main droite comme en main gauche.
    #[test]
    fn a_shield_takes_a_banner() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 1.5]);
        let white = dyes::banner(dyes::WHITE) as shared::items::Id;
        let art = nobori::pack(&[(CIRCLE, dyes::RED), (BORDER, dyes::BLACK)]);
        srv.open_window(1, Win::Table);
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.craft[0] = Some(Stack { art, ..Stack::new(white, 2) });
        cl.craft[1] = Some(Stack { dur: 77, ..Stack::new(items::SHIELD, 1) });
        srv.click(1, SlotRef::CraftOut, false, false);
        let cl = &srv.clients[&1];
        let adorned = cl.cursor.expect("le bouclier pare");
        assert_eq!((adorned.id, adorned.dur, nobori::shield_base(adorned.art), nobori::layers(adorned.art)), (items::SHIELD, 77, Some(dyes::WHITE), art));
        assert_eq!((cl.craft[0].map(|s| (s.n, s.art)), cl.craft[1]), (Some((1, art)), None), "la banniere et le bouclier sont pris");
        // Pare de motifs, il ne se pare plus : la grille ne rend rien.
        srv.clients.get_mut(&1).unwrap().cursor = None;
        srv.clients.get_mut(&1).unwrap().craft[1] = Some(adorned);
        srv.click(1, SlotRef::CraftOut, false, false);
        assert!(srv.clients[&1].cursor.is_none());
        srv.close_window(1);
        for s in srv.clients.get_mut(&1).unwrap().inv.iter_mut() {
            *s = None;
        }
        // Tenu de la main droite, puis de la gauche : sa parure suit la tenue annoncee.
        hold(&mut srv, Some(adorned));
        srv.flush();
        let gear = |rx: &mpsc::Receiver<ServerMsg>| rx.try_iter().filter_map(|m| if let ServerMsg::Gear { held, off, art, .. } = m { Some((held, off, art)) } else { None }).last();
        assert_eq!(gear(&rx), Some((items::SHIELD, 0, [adorned.art, 0])));
        let cl = srv.clients.get_mut(&1).unwrap();
        (cl.inv[0], cl.offhand) = (None, Some(adorned));
        srv.flush();
        assert_eq!(gear(&rx), Some((0, items::SHIELD, [0, adorned.art])));
        // Jete au sol, il garde sa parure, et ceux qui le voient la recoivent.
        let cl = srv.clients.get_mut(&1).unwrap();
        (cl.inv[0], cl.offhand) = (Some(adorned), None);
        srv.on_msg(1, ClientMsg::DropItem { all: true });
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::DropSpawn { item, art: a, .. } if item == items::SHIELD && a == adorned.art)));
    }

    /// G49 : la tete de joueur a profil (`/donner @s player_head[profile="Kuro"]`) porte le nom de son joueur, le
    /// garde posee et cassee, et le client l'apprend.
    #[test]
    fn player_heads_keep_their_profile() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.5]);
        srv.cmd_give(1, &["tete_de_joueur[profile={name:\"Kuro\"}]"]).unwrap();
        let head = srv.clients[&1].inv.iter().flatten().find(|s| s.id == shared::dokuro::HITO as shared::items::Id).copied().unwrap();
        assert_eq!(head.art, shared::dokuro::profile_key("Kuro"));
        assert_eq!(srv.names.get(&head.art).and_then(|t| shared::dokuro::profile_label(t)).as_deref(), Some("Tête de Kuro"));
        srv.clients.get_mut(&1).unwrap().inv_dirty = true;
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::ItemName { key, ref name } if key == head.art && name == "profil:Kuro")));
        // Portee, les autres l'apprennent avec la tenue.
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(head);
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Gear { head: h, .. } if h == head.art)));
        let up = [c[0], c[1] + 1, c[2]];
        look(&mut srv, 0.0, -0.3);
        hold(&mut srv, Some(head));
        assert!(srv.place(1, c, up));
        assert_eq!((srv.world.get(up).map(|b| b.0), srv.world.art(up)), (Some(shared::dokuro::HITO), head.art));
        srv.break_block(up, true);
        assert_eq!(srv.drops.iter().map(|d| (d.stack.id, d.stack.art)).collect::<Vec<_>>(), vec![(head.id, head.art)]);
        // Sans profil, rien a garder ; le composant ne vaut que pour la tete de joueur.
        srv.cmd_give(1, &["crane_de_samourai_squelette[profile=\"Kuro\"]"]).unwrap();
        assert!(srv.clients[&1].inv.iter().flatten().all(|s| s.id == shared::dokuro::HITO as shared::items::Id || s.art == 0));
    }
}
