//! L'akagane ouvrage dans le monde (voir shared::copper) : la patine qui gagne au hasard des ticks, la cire du
//! rayon de miel, la hache qui retire la cire ou gratte la patine, la foudre qui nettoie le metal, et le
//! hiraishin qui l'attire.
use super::*;
use shared::blocks::{self, B};
use shared::copper;
use shared::signal::add;

impl Server {
    /// Un bloc d'akagane non cire passe a la patine suivante, a son heure : brun en quelques annees, vert en quelques
    /// dizaines (`temps::patine`). Il garde sa meta (sa position de demi-bloc ou de marche, l'etat de l'ampoule).
    pub(crate) fn tick_copper(&mut self, p: [i32; 3], b: B, m: u8, next: B) {
        // Une porte ne vieillit que par sa moitie basse, qui entraine la haute (WeatheringCopperDoorBlock).
        if blocks::shape(b) == blocks::Shape::Door && m & blocks::DOOR_UPPER != 0 {
            return;
        }
        let Some(own) = copper::weathering(b) else { return };
        // Chacun a son heure : un toit neuf devient une mosaique, puis tout verdit.
        if self.arrive(shared::temps::patine(own)) {
            self.set_copper(p, next, m);
        }
    }

    /// Le clic droit sur l'akagane ouvrage : le rayon de miel le cire (il ne vieillit plus), la hache retire la
    /// cire ou, sinon, gratte une patine (le HoneycombItem et la hache de Minecraft). Il faut pouvoir batir ; avec
    /// un bouclier dans l'autre main, la hache ne gratte qu'accroupi, pour laisser le bouclier se lever. Le rayon
    /// se consomme, la hache s'use d'un cran (rien en creatif). Renvoie vrai si l'objet a servi.
    pub(crate) fn work_copper(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        let Some((b, m)) = self.world.get(pos) else { return false };
        if copper::of(b).is_none() || !shared::rules::builds(c.mode) {
            return false;
        }
        let axe = matches!(items::tool(st.id), Some((items::AXE, _)));
        let (new, what) = if st.id == items::MITSURO {
            match copper::waxed(b) {
                Some(w) => (w, 0),
                None => return false,
            }
        } else if axe {
            if c.offhand.is_some_and(|o| o.id == items::SHIELD) && !c.sneaking {
                return false;
            }
            match (copper::unwaxed(b), copper::previous(b)) {
                (Some(u), _) => (u, 1),
                (None, Some(p)) => (p, 2),
                _ => return false,
            }
        } else {
            return false;
        };
        if !self.set_copper(pos, new, m) {
            return false;
        }
        self.sound(pos, shared::proto::sound::COPPER, what);
        // L'emaki : cire posee, cire otee, lampe de cuivre ravivee.
        let feat = match what {
            0 => Some(shared::emaki::ev::WAX_ON),
            1 => Some(shared::emaki::ev::WAX_OFF),
            _ if copper::of(b).is_some_and(|k| k.form == copper::BULB) => Some(shared::emaki::ev::LIGHTEN_UP),
            _ => None,
        };
        if let Some(f) = feat {
            self.emaki_event(id, f);
        }
        if axe {
            self.wear_held(id);
        } else if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
            c.inv_dirty = true;
        }
        true
    }

    /// Ou tombe la foudre qui vise la colonne de `center` (le premier bloc d'air au-dessus du sol) : sur le
    /// hiraishin le plus proche a 128 blocs, s'il est le plus haut bloc de sa colonne ; sinon sur une creature ou
    /// un joueur a 3 blocs de la colonne, sous le ciel ; sinon au sol (ServerLevel.findLightningTargetAround).
    pub(crate) fn lightning_target(&mut self, center: [i32; 3]) -> [i32; 3] {
        // Le cerf-volant d'orage l'attire de plus loin encore qu'un hiraishin.
        if let Some(voile) = self.cerf_volant(center) {
            return [voile[0], voile[1] + 1, voile[2]];
        }
        if shared::terre::globe(self.dim) {
            return self.ce_qui_depasse(center);
        }
        if let Some(rod) = self.nearest_rod(center) {
            return [rod[0], rod[1] + 1, rod[2]];
        }
        let (x0, z0) = (center[0] as f64 - 3.0, center[2] as f64 - 3.0);
        let inside = |p: [f64; 3]| p[0] >= x0 && p[0] <= x0 + 7.0 && p[2] >= z0 && p[2] <= z0 + 7.0 && p[1] >= center[1] as f64 - 3.0;
        let cell = |p: [f64; 3]| [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
        let mut found: Vec<[i32; 3]> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim && inside(c.pos)).map(|c| cell(c.pos)).collect();
        found.extend(self.mobs.iter().filter(|m| m.hp > 0.0 && !shared::mobs::vehicle(m.kind) && inside(m.pos.to_array())).map(|m| cell(m.pos.to_array())));
        found.retain(|p| self.top_solid_any(p[0], p[2]).is_none_or(|top| top < p[1]));
        if found.is_empty() {
            return center;
        }
        found[self.rng.range(0, found.len() as i32) as usize]
    }

    /// Sur la vraie Terre, l'eclair descend au-dessus de `center` et s'attache au premier point dont sa pointe passe a quarante-cinq metres (le
    /// modele electrogeometrique) : ce qui depasse, un arbre, un toit, un hiraishin, ou un homme debout au milieu d'un pre.
    fn ce_qui_depasse(&self, center: [i32; 3]) -> [i32; 3] {
        const PORTEE: f64 = 45.0;
        let rang = |p: [i32; 3], haut: f64| {
            let d2 = ((p[0] - center[0]) as f64).powi(2) + ((p[2] - center[2]) as f64).powi(2);
            if d2 < PORTEE * PORTEE { haut + (PORTEE * PORTEE - d2).sqrt() } else { f64::MIN }
        };
        let colonne = |x: i32, z: i32| self.top_solid_any(x, z).map(|t| [x, t + 1, z]);
        let mut mieux = (rang(center, center[1] as f64), center);
        let mut essaie = |p: [i32; 3], haut: f64| {
            let r = rang(p, haut);
            if r > mieux.0 {
                mieux = (r, p);
            }
        };
        for (x, z) in (-45..=45).flat_map(|x| (-45..=45).map(move |z| (x, z))).filter(|(x, z)| x * x + z * z < 45 * 45) {
            if let Some(p) = colonne(center[0] + x, center[2] + z) {
                essaie(p, p[1] as f64);
            }
        }
        let gens = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim).map(|c| (Vec3::from(c.pos), c.h()));
        let betes = self.mobs.iter().filter(|m| m.hp > 0.0 && !shared::mobs::vehicle(m.kind)).map(|m| (m.pos, m.dims().1));
        for (p, h) in gens.chain(betes) {
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            if self.top_solid_any(c[0], c[2]).is_none_or(|top| top < c[1]) {
                essaie(c, p.y + h);
            }
        }
        mieux.1
    }

    /// Le cerf-volant d'orage le plus proche, a 192 blocs au plus, qui vole a ciel ouvert : la case de sa voile.
    fn cerf_volant(&self, center: [i32; 3]) -> Option<[i32; 3]> {
        const PORTEE: i64 = 192;
        let mut mieux: Option<(i64, [i32; 3])> = None;
        for (&(cx, cz), ch) in &self.world.chunks {
            let (dx, dz) = ((cx * 16 + 8 - center[0]) as i64, (cz * 16 + 8 - center[2]) as i64);
            if dx * dx + dz * dz > (PORTEE + 12) * (PORTEE + 12) {
                continue;
            }
            for (i, _) in ch.c.b.iter().enumerate().filter(|(_, b)| **b == shared::apport::CERF_VOLANT) {
                if ch.c.m[i] & blocks::DOOR_UPPER == 0 {
                    continue;
                }
                let (x, z, y) = (i % 16, (i / 16) % 16, i / 256);
                // Lot C7 : la colonne d'un monde cubique commence a son premier cube charge.
                let p = [cx * 16 + x as i32, ch.c.y0() + y as i32, cz * 16 + z as i32];
                let d = ((p[0] - center[0]) as i64).pow(2) + ((p[2] - center[2]) as i64).pow(2);
                let libre = (1..6).all(|k| self.world.get([p[0], p[1] + k, p[2]]).is_none_or(|(b, m)| !blocks::solid(b, m)));
                if d <= PORTEE * PORTEE && libre && mieux.is_none_or(|(b, _)| d < b) {
                    mieux = Some((d, p));
                }
            }
        }
        mieux.map(|x| x.1)
    }

    /// Le hiraishin le plus proche de `center`, a 128 blocs au plus, qui soit le plus haut bloc de sa colonne.
    fn nearest_rod(&self, center: [i32; 3]) -> Option<[i32; 3]> {
        const RANGE: i32 = 128;
        let rods = copper::id(copper::ROD, 0, false)..copper::id(copper::ROD, 0, false) + 8;
        let mut best: Option<(i64, [i32; 3])> = None;
        let (k0, k1) = ((center[0] - RANGE) >> 4, (center[0] + RANGE) >> 4);
        let (j0, j1) = ((center[2] - RANGE) >> 4, (center[2] + RANGE) >> 4);
        for (&(cx, cz), ch) in self.world.chunks.iter().filter(|(k, _)| (k0..=k1).contains(&k.0) && (j0..=j1).contains(&k.1)) {
            for (i, b) in ch.c.b.iter().enumerate() {
                if !rods.contains(b) {
                    continue;
                }
                let (x, z, y) = (i % 16, (i / 16) % 16, i / 256);
                let p = [cx * 16 + x as i32, y as i32, cz * 16 + z as i32];
                let d: i64 = (0..3).map(|a| ((p[a] - center[a]) as i64).pow(2)).sum();
                if d <= (RANGE as i64).pow(2) && best.is_none_or(|(bd, _)| d < bd) && ch.c.top(x, z) == Some(y) {
                    best = Some((d, p));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// Change un bloc d'akagane ; une porte change ses deux moities ensemble, comme l'autre moitie recopie
    /// celle qui a change dans Minecraft (DoorBlock.updateShape).
    fn set_copper(&mut self, p: [i32; 3], new: B, m: u8) -> bool {
        if !self.world.set(p, new, m) {
            return false;
        }
        if blocks::shape(new) == blocks::Shape::Door {
            let q = add(p, [0, if m & blocks::DOOR_UPPER != 0 { -1 } else { 1 }, 0]);
            if let Some((_, qm)) = self.world.get(q).filter(|(qb, qm)| copper::form(*qb) == Some(copper::DOOR) && (qm ^ m) & blocks::DOOR_UPPER != 0) {
                self.world.set(q, new, qm);
            }
        }
        true
    }

    /// La foudre frappe un hiraishin : il donne 15 de ki pendant 8 ticks (LightningRodBlock.onLightningStrike).
    pub(crate) fn strike_rod(&mut self, p: [i32; 3]) {
        let Some((b, m)) = self.world.get(p).filter(|(b, _)| copper::is_rod(*b)) else { return };
        self.world.set(p, b, m | 1);
        self.world.pending.push(crate::world::Pending { due: self.world.rt + crate::signal::ROD_BEATS, pos: p, kind: crate::signal::K_BUTTON_OFF, val: 0 });
        self.world.signal_dirty = true;
    }

    /// La foudre frappe le bloc `struck` : de l'akagane non cire redevient neuf ; s'il est d'akagane (cire ou
    /// non), 3 a 5 chemins partent de lui, chacun de 1 a 8 pas : a chaque pas, l'un de dix blocs tires dans le
    /// cube de 3 x 3 x 3 autour, s'il est d'akagane non cire, perd une patine et devient le pas suivant
    /// (LightningBolt.clearCopperOnLightningStrike).
    pub(crate) fn lightning_cleans_copper(&mut self, struck: [i32; 3]) {
        let Some((b, m)) = self.world.get(struck) else { return };
        if copper::of(b).is_none() {
            return;
        }
        if let Some(f) = copper::first(b) {
            self.set_copper(struck, f, m);
        }
        let walks = self.rng.range(3, 6);
        for _ in 0..walks {
            let steps = self.rng.range(1, 9);
            let mut at = struck;
            for _ in 0..steps {
                let mut found = None;
                for _ in 0..10 {
                    let q = [at[0] + self.rng.range(-1, 2), at[1] + self.rng.range(-1, 2), at[2] + self.rng.range(-1, 2)];
                    if let Some((qb, qm)) = self.world.get(q).filter(|(qb, _)| copper::weathering(*qb).is_some()) {
                        if let Some(prev) = copper::previous(qb) {
                            self.set_copper(q, prev, qm);
                        }
                        found = Some(q);
                        break;
                    }
                }
                match found {
                    Some(q) => at = q,
                    None => break,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;
    use std::sync::mpsc::{self, Receiver};

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> (u32, Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        (1, rx)
    }

    /// Un bloc seul finit rokusho, en passant par chaque patine ; un bloc cire ne bouge plus ; un voisin plus
    /// jeune retient les plus vieux.
    #[test]
    fn copper_weathers_step_by_step() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(0.2 * shared::temps::AN);
        let p = [c[0], c[1] + 1, c[2]];
        srv.world.set(p, CUT_COPPER_STAIRS, 5);
        let mut seen = vec![CUT_COPPER_STAIRS];
        for _ in 0..4000 {
            srv.random_tick(p);
            let (b, m) = srv.world.get(p).unwrap();
            assert_eq!(m, 5, "la marche garde son sens");
            if *seen.last().unwrap() != b {
                seen.push(b);
            }
        }
        assert_eq!(seen, [CUT_COPPER_STAIRS, CUT_COPPER_STAIRS + 1, CUT_COPPER_STAIRS + 2, CUT_COPPER_STAIRS + 3]);
        // Cire, il reste neuf.
        let waxed = copper::waxed(COPPER_BLOCK).unwrap();
        srv.world.set(p, waxed, 0);
        for _ in 0..4000 {
            srv.random_tick(p);
        }
        assert_eq!(srv.world.get(p).unwrap().0, waxed);
        // Du neuf au vert, il faut une vie d'homme, pas une saison.
        srv.world.set(p, COPPER_BLOCK, 0);
        let mut ans = 0.0;
        while srv.world.get(p).unwrap().0 != COPPER_BLOCK + 3 {
            srv.random_tick(p);
            ans += 0.2;
        }
        assert!((3.0..200.0).contains(&ans), "{ans} ans");
    }

    /// Une porte d'akagane verdit par sa moitie basse et cire ses deux moities d'un coup ; accroupi, le rayon
    /// de miel cire au lieu d'ouvrir.
    #[test]
    fn copper_doors_change_as_one() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(0.2 * shared::temps::AN);
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        let low = [c[0], c[1] + 1, c[2]];
        let up = [low[0], low[1] + 1, low[2]];
        let door = copper::id(copper::DOOR, 0, false);
        srv.world.set(low, door, 2 << DOOR_FACING);
        srv.world.set(up, door, 2 << DOOR_FACING | DOOR_UPPER);
        for _ in 0..4000 {
            srv.random_tick(up);
        }
        assert_eq!(srv.world.get(up).unwrap().0, door, "la moitie haute ne vieillit pas seule");
        for _ in 0..4000 {
            srv.random_tick(low);
            srv.tick_updates();
            assert_eq!(srv.world.get(low).unwrap().0, srv.world.get(up).unwrap().0);
        }
        let old = srv.world.get(low).unwrap().0;
        assert_eq!(old, door + 3);
        // Accroupi avec le rayon : la porte est ciree, pas ouverte ; debout, elle s'ouvre.
        {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.inv[0] = Some(Stack::new(items::MITSURO, 2));
            cl.sneaking = true;
        }
        srv.use_item(id, Some((up, [up[0], up[1], up[2] + 1])));
        srv.tick_updates();
        let waxed = copper::waxed(old).unwrap();
        assert_eq!(srv.world.get(low), Some((waxed, 2 << DOOR_FACING)));
        assert_eq!(srv.world.get(up), Some((waxed, 2 << DOOR_FACING | DOOR_UPPER)));
        srv.clients.get_mut(&id).unwrap().sneaking = false;
        srv.use_item(id, Some((up, [up[0], up[1], up[2] + 1])));
        srv.tick_updates();
        assert_eq!(srv.world.get(low).unwrap().1 & DOOR_OPEN, DOOR_OPEN);
        assert_eq!(srv.clients[&id].inv[0].unwrap().n, 1);
    }

    /// Le rayon de miel cire et se consomme ; la hache retire la cire, puis gratte la patine, et s'use ; rien
    /// sur un bloc neuf non cire, ni en aventure.
    #[test]
    fn honeycomb_waxes_and_axe_scrapes() {
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let p = [c[0] + 1, c[1] + 1, c[2]];
        let up = [p[0], p[1] + 1, p[2]];
        srv.world.set(p, CUT_COPPER_SLAB + 2, 1);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::MITSURO, 3));
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p), Some((CUT_COPPER_SLAB + 6, 1)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().n, 2);
        // Deja cire : le rayon ne sert plus.
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().n, 2);
        let axe = items::tool_id(items::AXE, 1);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(axe, 1));
        for want in [CUT_COPPER_SLAB + 2, CUT_COPPER_SLAB + 1, CUT_COPPER_SLAB] {
            srv.use_item(id, Some((p, up)));
            assert_eq!(srv.world.get(p), Some((want, 1)));
        }
        let worn = srv.clients[&id].inv[0].unwrap().dur;
        assert!(worn < items::max_dur(axe), "la hache s'use");
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p), Some((CUT_COPPER_SLAB, 1)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().dur, worn, "rien a gratter, rien d'use");
        let heard: Vec<(u8, u8)> = rx.try_iter().filter_map(|m| if let ServerMsg::Sound { kind, pitch, .. } = m { Some((kind, pitch)) } else { None }).collect();
        let copper_sounds: Vec<u8> = heard.iter().filter(|(k, _)| *k == shared::proto::sound::COPPER).map(|(_, p)| *p).collect();
        assert_eq!(copper_sounds, [0, 1, 2, 2]);
        // Un bouclier dans l'autre main : la hache ne gratte qu'accroupi.
        srv.world.set(p, COPPER_BLOCK + 3, 0);
        srv.clients.get_mut(&id).unwrap().offhand = Some(Stack::new(items::SHIELD, 1));
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p).unwrap().0, COPPER_BLOCK + 3);
        srv.clients.get_mut(&id).unwrap().sneaking = true;
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p).unwrap().0, COPPER_BLOCK + 2);
        // En aventure, on ne touche a rien.
        srv.clients.get_mut(&id).unwrap().mode = shared::rules::ADVENTURE;
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p).unwrap().0, COPPER_BLOCK + 2);
    }

    /// Le hiraishin le plus proche, s'il est le plus haut de sa colonne et a 128 blocs, attire la foudre ;
    /// sinon elle tombe sur un joueur pres de la colonne, ou au sol. Frappe, il redevient neuf et donne son ki.
    #[test]
    fn lightning_rod_attracts_and_powers() {
        let (mut srv, c) = lab();
        let rod = [c[0] + 5, c[1] + 1, c[2]];
        srv.world.set(rod, LIGHTNING_ROD + 2, 0);
        let center = [c[0], c[1] + 1, c[2]];
        assert_eq!(srv.lightning_target(center), [rod[0], rod[1] + 1, rod[2]]);
        // Un toit sur le hiraishin : il n'attire plus rien.
        srv.world.set([rod[0], rod[1] + 2, rod[2]], STONE, 0);
        assert_eq!(srv.lightning_target(center), center);
        srv.world.set([rod[0], rod[1] + 2, rod[2]], AIR, 0);
        // Trop loin : rien.
        assert_eq!(srv.lightning_target([c[0] + 200, c[1] + 1, c[2]]), [c[0] + 200, c[1] + 1, c[2]]);
        // Frappe : le ki pendant quatre battements, la patine effacee, pas de feu sur sa pointe.
        srv.lightning([rod[0], rod[1] + 1, rod[2]]);
        assert_eq!(srv.world.get(rod), Some((LIGHTNING_ROD, 1)));
        assert_ne!(srv.world.get([rod[0], rod[1] + 1, rod[2]]).map(|x| x.0), Some(FIRE));
        for _ in 0..crate::signal::ROD_BEATS + 1 {
            srv.tick_signal();
        }
        assert_eq!(srv.world.get(rod), Some((LIGHTNING_ROD, 0)));
        // Sans hiraishin, un joueur a deux blocs de la colonne, sous le ciel, prend la foudre.
        srv.world.set(rod, AIR, 0);
        let (_id, _rx) = player(&mut srv, [c[0] as f64 + 2.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        assert_eq!(srv.lightning_target(center), [c[0] + 2, c[1] + 1, c[2]]);
    }

    /// Sur la Terre, elle frappe ce qui depasse : le mat a vingt metres, pas celui a quarante-quatre ; l'homme debout dans un pre, sauf s'il a un
    /// arbre pres de lui.
    #[test]
    fn la_foudre_frappe_ce_qui_depasse() {
        let (mut srv, c) = lab();
        for (x, z) in [(1, 0), (2, 0), (3, 0)] {
            srv.world.ensure((x, z));
        }
        for (x, z) in (-6..56).flat_map(|x| (-6..=6).map(move |z| (x, z))) {
            srv.world.set([c[0] + x, c[1], c[2] + z], STONE, 0);
        }
        let la = [c[0], c[1] + 1, c[2]];
        assert_eq!(srv.ce_qui_depasse(la), la, "rien ne depasse");
        let mat = |srv: &mut Server, x: i32| {
            for y in 1..=12 {
                srv.world.set([c[0] + x, c[1] + y, c[2] + 2], STONE, 0);
            }
        };
        mat(&mut srv, 44);
        assert_eq!(srv.ce_qui_depasse(la), la, "trop loin pour lui");
        let (_id, _rx) = player(&mut srv, [c[0] as f64 + 5.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        assert_eq!(srv.ce_qui_depasse(la), [c[0] + 5, c[1] + 1, c[2]], "l'homme seul dans le pre");
        mat(&mut srv, 20);
        assert_eq!(srv.ce_qui_depasse(la), [c[0] + 20, c[1] + 13, c[2] + 2], "le mat le protege");
    }

    /// La pose : la chaine suit l'axe de la face visee, le hiraishin s'adosse au bloc vise, le tsuri-doro pend
    /// si l'on regarde en haut sous un plafond, se pose sinon, et tombe quand on lui retire son appui.
    #[test]
    fn chains_rods_and_lanterns_are_placed() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        let wall = [c[0] + 2, c[1] + 2, c[2]];
        srv.world.set(wall, STONE, 0);
        let give = |srv: &mut Server, item: B| srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(item as shared::items::Id, 4));
        // Contre le flanc -X du bloc : la chaine couchee selon x, le hiraishin pointe vers -X.
        let side = [wall[0] - 1, wall[1], wall[2]];
        give(&mut srv, IRON_CHAIN);
        srv.use_item(id, Some((wall, side)));
        assert_eq!(srv.world.get(side), Some((IRON_CHAIN, 1)));
        srv.world.set(side, AIR, 0);
        give(&mut srv, LIGHTNING_ROD);
        srv.use_item(id, Some((wall, side)));
        assert_eq!(srv.world.get(side), Some((LIGHTNING_ROD, 1 << 1)), "adosse vers +X");
        // Sous le bloc, en regardant en haut : pendu.
        let under = [wall[0], wall[1] - 1, wall[2]];
        srv.clients.get_mut(&id).unwrap().pitch = 0.6;
        give(&mut srv, COPPER_LANTERN);
        srv.use_item(id, Some((wall, under)));
        assert_eq!(srv.world.get(under), Some((COPPER_LANTERN, 1)));
        // Casser le sol sous lui ne le fait pas tomber ; sans plafond, il tombe.
        srv.break_block([under[0], under[1] - 1, under[2]], true);
        srv.tick_updates();
        assert_eq!(srv.world.get(under), Some((COPPER_LANTERN, 1)));
        srv.world.set(wall, AIR, 0);
        srv.tick_updates();
        assert_eq!(srv.world.get(under).map(|x| x.0), Some(AIR));
        // Au sol, en regardant en bas : pose.
        let floor = [c[0] + 1, c[1], c[2]];
        let on = [floor[0], floor[1] + 1, floor[2]];
        srv.clients.get_mut(&id).unwrap().pitch = -0.6;
        give(&mut srv, LANTERN);
        srv.use_item(id, Some((floor, on)));
        assert_eq!(srv.world.get(on), Some((LANTERN, 0)));
        assert_eq!(blocks::emit(LANTERN, 0), 15);
    }

    /// La foudre remet a neuf le bloc frappe et nettoie l'akagane autour, jamais la cire.
    #[test]
    fn lightning_cleans_copper() {
        let (mut srv, c) = lab();
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.set([c[0] + dx, c[1] + 1, c[2] + dz], COPPER_BLOCK + 3, 0);
            }
        }
        let waxed = [c[0] + 1, c[1] + 1, c[2]];
        srv.world.set(waxed, COPPER_BLOCK + 7, 0);
        let struck = [c[0], c[1] + 1, c[2]];
        srv.lightning_cleans_copper(struck);
        assert_eq!(srv.world.get(struck).unwrap().0, COPPER_BLOCK);
        assert_eq!(srv.world.get(waxed).unwrap().0, COPPER_BLOCK + 7);
        let cleaned = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))).filter(|(dx, dz)| srv.world.get([c[0] + dx, c[1] + 1, c[2] + dz]).unwrap().0 < COPPER_BLOCK + 3).count();
        assert!(cleaned >= 2, "au moins un pas en plus du bloc frappe ({cleaned})");
        // Sur de la pierre, rien.
        srv.world.set(struck, STONE, 0);
        srv.lightning_cleans_copper(struck);
        assert_eq!(srv.world.get(struck).unwrap().0, STONE);
    }
}
