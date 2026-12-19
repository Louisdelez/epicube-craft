//! G105 : les entités accrochées sur le serveur (les règles dans `shared::kakeru`) : le kakejiku (Painting), la
//! tokonoma et la hotaru-tokonoma (ItemFrame, GlowItemFrame) :
//! - l'objet les accroche contre la face visée (HangingEntityItem.useOn) : le kakejiku contre un flanc, l'une des
//!   plus grandes peintures qui tiennent, au hasard (Painting.create) ; la tokonoma dans les six sens ;
//! - toutes les cent ticks, celle qui ne tient plus tombe et rend son objet (BlockAttachedEntity.tick) ;
//! - frappée, elle tombe et rend son objet (rien pour qui a l'inventaire infini) ; la tokonoma garnie ne lâche que
//!   son objet ; la fixe ne se frappe qu'en créatif, et ne rend rien ; une explosion, une flèche les font tomber ;
//! - touchée, la tokonoma vide prend un exemplaire de l'objet tenu ; garnie, son objet tourne d'un huitième
//!   (ItemFrame.interact) ; la fixe ne répond pas ;
//! - la balance onmyō lit la tokonoma derrière un bloc plein (0 vide, 1 à 8 selon le tour) ;
//! - les anciens blocs de kakejiku et de tokonoma d'un chunk chargé deviennent des entités.
use super::*;
use shared::kakeru::{self as kk, HOTARU, KAKEJIKU, TOKONOMA};
use shared::kakejiku::VARIANTS;
use shared::kazari::Data;

/// Les sons de la tokonoma (`sound::TOKONOMA`) : un objet posé, tourné, retiré ; l'entité accrochée, décrochée.
pub(crate) const S_PUT: u8 = 0;
pub(crate) const S_TURN: u8 = 1;
pub(crate) const S_POP: u8 = 2;
pub(crate) const S_HANG: u8 = 3;
pub(crate) const S_FALL: u8 = 4;

impl Server {
    /// Les entités accrochées : (numéro, genre, données).
    pub(crate) fn hangings(&self) -> Vec<(u32, shared::mobs::Espece, Data)> {
        self.mobs.iter().filter(|m| kk::is(m.kind) && !m.dead).map(|m| (m.id, m.kind, m.kazari.as_deref().cloned().unwrap_or_default())).collect()
    }

    /// Tiendrait-elle là : ses blocs, et aucune autre (sauf `skip`) ne la chevauche.
    fn hang_fits(&self, kind: shared::mobs::Espece, d: &Data, skip: Option<u32>) -> bool {
        kk::survives(kind, d, |q| self.world.get(q)) && (kk::frame(kind) && d.fixed || !self.mobs.iter().any(|m| Some(m.id) != skip && kk::is(m.kind) && !m.dead && m.kazari.as_deref().is_some_and(|o| kk::clashes(kind, d, m.kind, o))))
    }

    /// Fait naître une entité accrochée, tenant `item` (une tokonoma) ; son numéro.
    pub(crate) fn hang(&mut self, kind: shared::mobs::Espece, d: Data, item: Option<Stack>) -> u32 {
        let id = self.next_drop;
        let at = kk::center(kind, &d);
        self.spawn_mob(kind, Vec3::from(at), 0.0, 1.0);
        let f = kk::face(kind, &d);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.yaw = (f[0] as f64).atan2(f[2] as f64);
            m.hand = item;
            m.kazari = Some(Box::new(Data { item: item.map_or(0, |s| s.id), art: item.map_or(0, |s| s.art), ..d }));
        }
        self.kazari_send(id);
        id
    }

    /// Les données d'une entité accrochée qui vient de naître sans elles (/invoquer) : sa case, celle où elle est ;
    /// tournée vers le sud.
    pub(crate) fn hang_defaults(m: &mut crate::mobs::Mob) {
        if kk::is(m.kind) && m.kazari.is_none() {
            let cell = [m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32];
            let meta = if m.kind == KAKEJIKU { kk::painting_meta([0, 0, 1]) } else { shared::tokonoma::meta([0, 0, 1], 0) };
            m.kazari = Some(Box::new(Data { cell, meta, ..Data::default() }));
        }
    }

    /// Après /donnees : la place de l'entité suit sa case et son sens, et l'objet de la tokonoma suit ses données.
    pub(crate) fn hang_written(&mut self, mob: u32, item_given: bool) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && kk::is(m.kind)) else { return };
        let Some(d) = m.kazari.as_deref_mut() else { return };
        if item_given {
            m.hand = (d.item != 0).then(|| Stack::new(d.item, 1));
        }
        let at = kk::center(m.kind, d);
        m.pos = Vec3::from(at);
        let f = kk::face(m.kind, d);
        m.yaw = (f[0] as f64).atan2(f[2] as f64);
        let (pos, yaw) = (m.pos.to_array(), m.yaw);
        self.broadcast(ServerMsg::MobPos { id: mob, pos, yaw }, None);
    }

    /// L'objet tenu accroché contre la face `normal`, dans la case `cell` (HangingEntityItem.useOn). Faux s'il ne
    /// tient pas.
    pub(crate) fn hang_place(&mut self, id: u32, st: Stack, cell: [i32; 3], normal: [i32; 3]) -> bool {
        let Some(kind) = kk::of_item(st.id) else { return false };
        // Le kakejiku ne se pose ni au sol ni au plafond.
        if kind == KAKEJIKU && normal[1] != 0 {
            return false;
        }
        let d = if kind == KAKEJIKU {
            let base = Data { cell, meta: kk::painting_meta(normal), ..Data::default() };
            let ok: Vec<usize> = (0..VARIANTS.len()).filter(|k| VARIANTS[*k].placeable && self.hang_fits(kind, &Data { variant: *k as u8, ..base.clone() }, None)).collect();
            let best = ok.iter().map(|k| VARIANTS[*k].w as u32 * VARIANTS[*k].h as u32).max().unwrap_or(0);
            let list: Vec<usize> = ok.into_iter().filter(|k| VARIANTS[*k].w as u32 * VARIANTS[*k].h as u32 == best).collect();
            if list.is_empty() {
                return false;
            }
            let k = list[self.rng.range(0, list.len() as i32) as usize];
            Data { variant: k as u8, ..base }
        } else {
            let d = Data { cell, meta: shared::tokonoma::meta(normal, 0), ..Data::default() };
            if !self.hang_fits(kind, &d, None) {
                return false;
            }
            d
        };
        if !self.mod_allows("place", id, cell, st.id as blocks::B) {
            return false;
        }
        self.hang(kind, d, None);
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
        self.sound(cell, shared::proto::sound::TOKONOMA, S_HANG);
        true
    }

    /// L'entité s'en va (kill) et rend ce qu'elle rend (dropItem) : son objet, et celui de la tokonoma. `infinite` :
    /// la faute à qui a l'inventaire infini (rien ne tombe) ; `frame` : la tokonoma tombe aussi (sinon, seulement
    /// son objet, et elle reste).
    fn hang_drop(&mut self, mob: u32, infinite: bool, frame: bool) {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob) else { return };
        let (kind, d, item, pos) = (m.kind, m.kazari.as_deref().cloned().unwrap_or_default(), m.hand, m.pos);
        // La fixe ne cède à rien de cela (canHurtWhenFixed).
        if kk::frame(kind) && d.fixed {
            return;
        }
        let drops = self.game.on(shared::gamerules::ENTITY_DROPS) && !infinite;
        if frame {
            self.hang_remove(mob);
            if drops {
                self.spawn_drop(pos, Vec3::ZERO, Stack::new(kk::item(kind), 1), 0.4);
            }
        } else if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.hand = None;
            if let Some(x) = m.kazari.as_deref_mut() {
                x.item = 0;
                x.art = 0;
            }
            self.kazari_send(mob);
        }
        if let Some(st) = item.filter(|_| drops && kk::frame(kind)) {
            let f = kk::face(kind, &d);
            self.spawn_drop(pos + Vec3::new(f[0] as f64, f[1] as f64, f[2] as f64) * 0.15, Vec3::ZERO, st, 0.4);
        }
        let cell = d.cell;
        self.sound(cell, shared::proto::sound::TOKONOMA, if frame { S_FALL } else { S_POP });
    }

    fn hang_remove(&mut self, mob: u32) {
        self.mobs.retain(|m| m.id != mob);
        self.broadcast(ServerMsg::MobRemove { id: mob }, None);
    }

    /// Un coup de joueur sur une entité accrochée (hurtServer) ; vrai si c'en est une (le coup s'arrête là).
    pub(crate) fn hang_hit(&mut self, id: u32, mob: u32) -> bool {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob && kk::is(m.kind)) else { return false };
        let (kind, fixed, full) = (m.kind, m.kazari.as_deref().is_some_and(|d| d.fixed), m.hand.is_some());
        let Some(c) = self.clients.get(&id) else { return true };
        if c.dead || c.mode == shared::rules::SPECTATOR {
            return true;
        }
        let creative = c.mode == shared::rules::CREATIVE;
        if kk::frame(kind) && fixed {
            // La fixe ne cède qu'au créatif, sans rien rendre.
            if creative {
                self.hang_remove(mob);
            }
            return true;
        }
        // La tokonoma garnie ne lâche que son objet.
        self.hang_drop(mob, creative, !(kk::frame(kind) && full));
        true
    }

    /// Un clic droit sur une entité accrochée (ItemFrame.interact) ; vrai si elle a répondu.
    pub(crate) fn hang_use(&mut self, id: u32, mob: u32) -> bool {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob && kk::frame(m.kind)) else { return false };
        let (fixed, full) = (m.kazari.as_deref().is_some_and(|d| d.fixed), m.hand.is_some());
        let Some(c) = self.clients.get(&id) else { return false };
        if fixed || c.dead || c.mode == shared::rules::SPECTATOR {
            return false;
        }
        let (held, creative, sel) = (c.inv[c.sel], c.mode == shared::rules::CREATIVE, c.sel);
        let cell = m.kazari.as_deref().map_or([0; 3], |d| d.cell);
        if full {
            if let Some(d) = self.mobs.iter_mut().find(|m| m.id == mob).and_then(|m| m.kazari.as_deref_mut()) {
                d.meta = shared::tokonoma::turned(d.meta);
            }
            self.kazari_send(mob);
            self.sound(cell, shared::proto::sound::TOKONOMA, S_TURN);
            return true;
        }
        let Some(st) = held else { return false };
        let one = Stack { n: 1, ..st };
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.hand = Some(one);
            if let Some(d) = m.kazari.as_deref_mut() {
                d.item = one.id;
                d.art = one.art;
            }
        }
        self.kazari_send(mob);
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
        }
        self.sound(cell, shared::proto::sound::TOKONOMA, S_PUT);
        true
    }

    /// L'objet exposé dans la tokonoma de la case `cell` (la première trouvée).
    #[cfg(test)]
    pub(crate) fn framed_item(&self, cell: [i32; 3]) -> Option<Stack> {
        self.mobs.iter().find(|m| kk::frame(m.kind) && !m.dead && m.kazari.as_deref().is_some_and(|d| d.cell == cell)).and_then(|m| m.hand)
    }

    /// Ce que lit une balance de la tokonoma en `q` tournée vers `dir` (ComparatorBlock.getItemFrame).
    pub(crate) fn frame_signal(&self, q: [i32; 3], dir: [i32; 3]) -> Option<u8> {
        self.mobs.iter().filter(|m| kk::frame(m.kind) && !m.dead).find_map(|m| {
            let d = m.kazari.as_deref()?;
            (d.cell == q && shared::tokonoma::face(d.meta) == dir).then(|| shared::tokonoma::signal(m.hand.is_some(), d.meta))
        })
    }

    /// Toutes les cent ticks, chacune vérifie qu'elle tient ; sinon elle tombe (BlockAttachedEntity.tick).
    pub(crate) fn tick_hanging(&mut self) {
        let tick = self.tick;
        let due: Vec<(u32, shared::mobs::Espece, Data)> = self.hangings().into_iter().filter(|(id, _, _)| (tick + *id as u64) % 100 == 0).collect();
        for (id, kind, d) in due {
            // Hors des chunks chargés, rien ne bouge.
            if self.world.get(d.cell).is_none() {
                continue;
            }
            if !self.hang_fits(kind, &d, Some(id)) {
                self.hang_drop(id, false, true);
            }
        }
    }

    /// Une explosion qui l'atteint la fait tomber, objet compris (ItemFrame : l'explosion ne fait pas que vider).
    pub(crate) fn hang_blast(&mut self, mob: u32) {
        self.hang_drop(mob, false, true);
    }

    /// Un tir (flèche, boule de neige...) qui la touche la fait tomber, ou vide la tokonoma garnie.
    pub(crate) fn hang_shot(&mut self, mob: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob) else { return };
        let full = kk::frame(m.kind) && m.hand.is_some();
        if kk::frame(m.kind) && m.kazari.as_deref().is_some_and(|d| d.fixed) {
            return;
        }
        self.hang_drop(mob, false, !full);
    }

    /// Les anciens blocs de kakejiku et de tokonoma d'un chunk qui vient d'être chargé deviennent des entités
    /// (`World::old_hangings`) : une peinture par ensemble de cases, l'objet de la tokonoma avec elle.
    pub(crate) fn settle_hangings(&mut self) {
        for (p, b, m, art) in std::mem::take(&mut self.world.old_hangings) {
            let Some(kind) = kk::of_block(b) else { continue };
            // Posee a l'instant : on la lit sur place, et le bloc s'en va.
            let art = match art {
                Some(a) => a,
                None if self.world.get(p).is_some_and(|x| x.0 == b) => {
                    let a = self.world.art(p);
                    self.world.set_art(p, 0);
                    self.world.set(p, AIR, 0);
                    a
                }
                None => continue,
            };
            if kind == KAKEJIKU {
                let Some((k, col, row)) = shared::kakejiku::read(art) else { continue };
                let cell = shared::kakejiku::anchor(p, m, k, col, row);
                let d = Data { cell, variant: k as u8, meta: m & 3, ..Data::default() };
                let face = kk::face(kind, &d);
                if self.mobs.iter().any(|x| x.kind == KAKEJIKU && x.kazari.as_deref().is_some_and(|o| o.cell == cell && kk::face(KAKEJIKU, o) == face)) {
                    continue;
                }
                self.hang(kind, d, None);
            } else {
                let item = match self.world.chests.remove(&p) {
                    Some(s) => s.first().copied().flatten(),
                    // Une tokonoma garnie par la génération (la robe du navire céleste) : son objet n'est que dans la
                    // parure ; un ezu dessiné garde le numéro de sa carte, plus un, au-dessus de seize bits.
                    None => match art & 0xFFFF {
                        0 => None,
                        // Un objet de pays : son numero entier, au-dessus de seize bits.
                        0xFFFF => Some(Stack::new((art >> 16) as items::Id, 1)),
                        a => Some(Stack { art: if a as items::Id == items::EZU { (art >> 16).saturating_sub(1) } else { 0 }, ..Stack::new(a as items::Id, 1) }),
                    },
                };
                self.cont_dirty.remove(&p);
                self.hang(kind, Data { cell: p, meta: m & 63, ..Data::default() }, item);
            }
        }
    }

    /// EPICUBE_DEMO=kakejiku : un long mur, et chaque peinture accrochée, des plus petites aux plus grandes, en
    /// rangs.
    pub(crate) fn demo_kakejiku(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let row = std::env::var("KAKEJIKU_RANG").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        for z in -2..=12 {
            for x in -40..=40 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..14 {
                    self.world.set([p[0], o[1] + dy, p[2]], if z == 9 { blocks::PLANKS } else { AIR }, 0);
                }
            }
        }
        // Les peintures d'un rang (0 : jusqu'aux deux-sur-deux, 1 : les grandes), de droite à gauche pour qui
        // regarde le mur depuis le point d'apparition (vers +z) : la droite est -x.
        let list: Vec<usize> = (0..VARIANTS.len()).filter(|k| (VARIANTS[*k].w as u32 * VARIANTS[*k].h as u32 > 4) == (row == 1)).collect();
        let (mut x, mut y, mut tallest) = (o[0] + 12, o[1] + 1, 0);
        for k in list {
            let (w, h) = (VARIANTS[k].w as i32, VARIANTS[k].h as i32);
            if x - w < o[0] - 12 {
                x = o[0] + 12;
                y += tallest + 1;
                tallest = 0;
            }
            // L'ancre : la colonne (w - 1) / 2 depuis la gauche, la rangée h / 2 depuis le haut.
            let cell = [x - (w - 1) / 2, y + (h - 1) - h / 2, o[2] + 8];
            self.hang(KAKEJIKU, Data { cell, variant: k as u8, meta: kk::painting_meta([0, 0, -1]), ..Data::default() }, None);
            x -= w + 1;
            tallest = tallest.max(h);
        }
        self.time = 6000.0 / 24000.0;
    }

    /// EPICUBE_DEMO=tokonoma : un mur de tokonoma garnies (des objets, des blocs, tournés), une hotaru-tokonoma
    /// dans l'ombre d'un auvent, et deux posées au sol.
    pub(crate) fn demo_tokonoma(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=10 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], if z == 6 && dy < 5 { blocks::PLANKS } else { AIR }, 0);
                }
            }
        }
        let goods: [(items::Id, u8); 10] = [
            (items::tool_id(items::SWORD, 3), 0),
            (items::tool_id(items::SWORD, 3), 1),
            (items::APPLE, 0),
            (items::YUMI, 7),
            (blocks::BOOKSHELF as items::Id, 0),
            (items::DIAMOND, 0),
            (items::tool_id(items::PICK, 2), 2),
            (shared::dokuro::ONI as items::Id, 0),
            (items::BOWL, 0),
            (blocks::GLASS as items::Id, 0),
        ];
        for (k, (id, turn)) in goods.iter().enumerate() {
            let p = [o[0] - 4 + (k as i32 % 5) * 2, o[1] + 1 + 2 * (k as i32 / 5), o[2] + 5];
            let kind = if k == 9 { HOTARU } else { TOKONOMA };
            self.hang(kind, Data { cell: p, meta: shared::tokonoma::meta([0, 0, -1], *turn), ..Data::default() }, Some(Stack::new(*id, 1)));
        }
        // Au sol, une vide et une garnie.
        self.hang(TOKONOMA, Data { cell: [o[0] - 1, o[1], o[2] + 3], meta: shared::tokonoma::meta([0, 1, 0], 0), ..Data::default() }, None);
        self.hang(HOTARU, Data { cell: [o[0] + 1, o[1], o[2] + 3], meta: shared::tokonoma::meta([0, 1, 0], 1), ..Data::default() }, Some(Stack::new(items::GLOW_INK, 1)));
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(srv: &mut Server, y: i32) {
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for yy in y - 1..y + 8 {
                    srv.world.set([x, yy, z], if yy == y - 1 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
    }

    fn player(srv: &mut Server, at: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        c.name = "Hana".into();
        srv.clients.insert(1, c);
    }

    fn of(srv: &Server, kind: shared::mobs::Espece) -> Vec<(u32, Data)> {
        srv.hangings().into_iter().filter(|h| h.1 == kind).map(|h| (h.0, h.2)).collect()
    }

    /// G105 : le kakejiku est une entité : contre un mur de deux sur deux, un deux-sur-deux ; on passe au travers ;
    /// frappé, il tombe et rend un kakejiku ; un appui retiré, il tombe à la centième tick ; rien contre le sol ; un
    /// bloc posé dans sa case le fait tomber ; deux ne se chevauchent pas.
    #[test]
    fn the_kakejiku_is_an_entity() {
        let mut srv = Server::new(7, None);
        let y = 200;
        room(&mut srv, y);
        for (x, yy) in [(4, y), (5, y), (4, y + 1), (5, y + 1)] {
            srv.world.set([x, yy, 6], blocks::STONE, 0);
        }
        player(&mut srv, [4.5, y as f64, 2.5]);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(shared::kakejiku::KAKEJIKU as items::Id, 4));
        // Contre le sol : rien.
        assert!(!srv.place(1, [4, y - 1, 3], [4, y, 3]));
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        let list = of(&srv, KAKEJIKU);
        assert_eq!(list.len(), 1);
        let (mob, d) = list[0].clone();
        assert_eq!((VARIANTS[d.variant as usize].w, VARIANTS[d.variant as usize].h), (2, 2));
        assert_eq!(kk::bounds(KAKEJIKU, &d), [4.0, y as f64, 6.0 - 1.0 / 16.0, 6.0, y as f64 + 2.0, 6.0]);
        // Ce n'est pas un bloc : la case est libre.
        assert_eq!(srv.world.get([5, y, 5]).map(|x| x.0), Some(AIR));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(3));
        // Un second ne tient plus là (il chevaucherait le premier).
        assert!(!srv.place(1, [5, y, 6], [5, y, 5]));
        // Frappé, il tombe et rend un kakejiku.
        assert!(srv.hang_hit(1, mob));
        assert!(of(&srv, KAKEJIKU).is_empty());
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == shared::kakejiku::KAKEJIKU as items::Id).count(), 1);
        // Raccroché, puis un appui retiré : il tient jusqu'à la vérification (cent ticks), puis tombe.
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        srv.world.set([4, y + 1, 6], AIR, 0);
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_hanging();
        }
        assert!(of(&srv, KAKEJIKU).is_empty());
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == shared::kakejiku::KAKEJIKU as items::Id).count(), 2);
        // Il reste un mur en L : un deux-sur-un ou un un-sur-deux.
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        let (mob, d) = of(&srv, KAKEJIKU)[0].clone();
        let v = VARIANTS[d.variant as usize];
        assert_eq!(v.w * v.h, 2);
        // Une pierre posée dans sa case : il tombe à la vérification.
        let cell = kk::cells(KAKEJIKU, &d)[0].0;
        srv.world.set(cell, blocks::STONE, 0);
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_hanging();
        }
        assert!(!srv.mobs.iter().any(|m| m.id == mob));
        // Le créatif le décroche sans rien rendre.
        srv.world.set(cell, AIR, 0);
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        let before = srv.drops.len();
        let mob = of(&srv, KAKEJIKU)[0].0;
        assert!(srv.hang_hit(1, mob));
        assert_eq!(srv.drops.len(), before);
    }

    /// G105 : la tokonoma est une entité : poser, tourner, faire tomber l'objet, décrocher ; deux dans la même case
    /// tournées autrement (un coin) ; la balance derrière le mur ; l'appui retiré ; la fixe ; /invoquer et /donnees.
    #[test]
    fn the_tokonoma_is_an_entity() {
        let mut srv = Server::new(7, None);
        let y = 200;
        room(&mut srv, y);
        let wall = [5, y, 5];
        srv.world.set(wall, blocks::STONE, 0);
        srv.world.set([4, y, 6], blocks::STONE, 0);
        player(&mut srv, [2.5, y as f64, 5.5]);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv[0] = Some(Stack::new(shared::tokonoma::TOKONOMA as items::Id, 3));
            c.inv[1] = Some(Stack::new(items::APPLE, 5));
        }
        assert!(srv.place(1, wall, [4, y, 5]));
        let spot = [4, y, 5];
        let (mob, d) = of(&srv, TOKONOMA)[0].clone();
        assert_eq!((d.cell, kk::face(TOKONOMA, &d)), (spot, [-1, 0, 0]));
        assert_eq!(srv.world.get(spot).map(|x| x.0), Some(AIR));
        // Une seconde dans la même case, contre le mur sud (elle regarde vers -z) : un coin.
        assert!(srv.place(1, [4, y, 6], [4, y, 5]));
        assert_eq!(of(&srv, TOKONOMA).len(), 2);
        // Mais pas une seconde contre le même mur.
        assert!(!srv.place(1, wall, [4, y, 5]));
        // Une pomme y va, une seule.
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(srv.hang_use(1, mob));
        assert_eq!(srv.framed_item(spot).map(|s| (s.id, s.n)), Some((items::APPLE, 1)));
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(4));
        // Garnie, elle tourne ; huit tours la ramènent.
        for k in 1..=9u8 {
            assert!(srv.hang_use(1, mob));
            let d = of(&srv, TOKONOMA).into_iter().find(|h| h.0 == mob).unwrap().1;
            assert_eq!(shared::tokonoma::turn(d.meta), k % 8);
        }
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(4), "tourner ne prend rien");
        // La balance à l'est du mur, son entrée vers l'ouest : elle lit 2 (le tour 1).
        assert_eq!(srv.frame_signal(spot, [-1, 0, 0]), Some(2));
        let comp = [6, y, 5];
        for k in [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]] {
            srv.world.set(comp, blocks::COMPARATOR, shared::signal::index4(k));
            let m = srv.world.get(comp).unwrap().1;
            let f = shared::signal::facing4(m);
            if shared::signal::add(comp, shared::signal::neg(f)) == wall {
                assert_eq!(srv.comparator_inputs(comp, m).0, 2);
            }
        }
        // Frappée : la pomme tombe, la tokonoma reste ; frappée vide, elle tombe.
        let before = srv.drops.len();
        assert!(srv.hang_hit(1, mob));
        assert!(srv.mobs.iter().any(|m| m.id == mob));
        assert!(srv.framed_item(spot).is_none());
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == items::APPLE));
        assert!(srv.hang_hit(1, mob));
        assert!(!srv.mobs.iter().any(|m| m.id == mob));
        assert!(srv.drops.iter().any(|d| d.stack.id == shared::tokonoma::TOKONOMA as items::Id));
        // L'appui retiré : celle du coin tombe avec son objet à la vérification.
        let (other, _) = of(&srv, TOKONOMA)[0].clone();
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(srv.hang_use(1, other));
        srv.world.set([4, y, 6], AIR, 0);
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_hanging();
        }
        assert!(of(&srv, TOKONOMA).is_empty());
        assert!(srv.drops.iter().filter(|d| d.stack.id == items::APPLE).count() >= 2);
        // /invoquer : une tokonoma fixe, en l'air, garnie d'une pomme ; elle tient, ne se tourne ni ne se vide.
        srv.rules.cheats = true;
        srv.command(1, "Hana", "invoquer item_frame 8 202 8 {Facing:3b,Fixed:1b,Item:{id:\"pomme\",count:1}}").unwrap();
        let (fixed, d) = of(&srv, TOKONOMA)[0].clone();
        assert_eq!((d.cell, kk::face(TOKONOMA, &d), d.fixed, d.item), ([8, 202, 8], [0, 0, 1], true, items::APPLE));
        assert_eq!(srv.framed_item([8, 202, 8]).map(|s| s.id), Some(items::APPLE));
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_hanging();
        }
        assert!(!srv.hang_use(1, fixed));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        assert!(srv.hang_hit(1, fixed));
        assert!(srv.mobs.iter().any(|m| m.id == fixed));
        // /donnees : la tourner, la défaire de sa fixité ; un kakejiku invoqué prend sa peinture.
        srv.command(1, "Hana", "donnees fusionner entite @e[type=item_frame,limit=1] {ItemRotation:3b,Fixed:0b}").unwrap();
        let d = of(&srv, TOKONOMA)[0].1.clone();
        assert_eq!((shared::tokonoma::turn(d.meta), d.fixed), (3, false));
        srv.command(1, "Hana", "invoquer painting 3 203 3 {variant:\"fuji\",facing:2b}").unwrap();
        let d = of(&srv, KAKEJIKU)[0].1.clone();
        assert_eq!((d.cell, d.variant, kk::face(KAKEJIKU, &d)), ([3, 203, 3], 16, [0, 0, -1]));
        let m = srv.mobs.iter().find(|m| m.kind == KAKEJIKU).unwrap();
        assert!((m.pos.z - (4.0 - 1.0 / 32.0)).abs() < 1e-9, "{:?}", m.pos);
    }

    /// G105 : la vitrine des tokonoma tient : douze entités, garnies, après plusieurs vérifications.
    #[test]
    fn the_tokonoma_showcase_holds() {
        let mut srv = Server::new(7, None);
        srv.spawn = [8.5, 200.0, 8.5];
        srv.demo_tokonoma();
        assert_eq!(srv.hangings().len(), 12);
        for _ in 0..250 {
            srv.tick += 1;
            srv.tick_hanging();
        }
        assert_eq!(srv.hangings().len(), 12, "{:?}", srv.hangings().iter().map(|h| (h.1, h.2.cell, h.2.meta)).collect::<Vec<_>>());
        assert!(srv.mob_msgs().iter().filter(|m| matches!(m, ServerMsg::Kazari { .. })).count() >= 12);
    }

    /// G105 : les anciens blocs d'un monde deviennent des entités, la peinture une seule fois, l'objet de la
    /// tokonoma avec elle ; une explosion les fait tomber.
    #[test]
    fn old_blocks_become_hanging_entities() {
        let mut srv = Server::new(7, None);
        let y = 200;
        room(&mut srv, y);
        let d = [0, 0, -1];
        let m = shared::signal::index4([0.0, 0.0, -1.0]);
        for (q, col, row) in shared::kakejiku::cells([5, y, 5], d, 2, 2) {
            srv.world.old_hangings.push((q, shared::kakejiku::KAKEJIKU, m, Some(shared::kakejiku::art(16, col, row))));
        }
        srv.world.chests.insert([8, y, 5], vec![Some(Stack::new(items::APPLE, 1))]);
        srv.world.old_hangings.push(([8, y, 5], shared::tokonoma::TOKONOMA, shared::tokonoma::meta(d, 2), Some(items::APPLE as u64)));
        // Une tokonoma posee par une commande : elle devient une entite, et la case se vide.
        srv.world.set([10, y, 5], shared::tokonoma::HOTARU, shared::tokonoma::meta(d, 0));
        srv.settle_hangings();
        let p = of(&srv, KAKEJIKU);
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].1.cell, p[0].1.variant), ([5, y, 5], 16));
        assert_eq!(srv.framed_item([8, y, 5]).map(|s| s.id), Some(items::APPLE));
        assert!(!srv.world.chests.contains_key(&[8, y, 5]));
        assert_eq!(of(&srv, HOTARU).len(), 1);
        assert_eq!(srv.world.get([10, y, 5]).map(|x| x.0), Some(AIR));
        // Une explosion devant le mur : tout tombe, la pomme aussi.
        srv.explode(Vec3::new(6.5, y as f64 + 0.5, 3.5), 3.0);
        assert!(srv.hangings().is_empty());
        assert!(srv.drops.iter().any(|d| d.stack.id == items::APPLE));
        assert!(srv.drops.iter().any(|d| d.stack.id == shared::kakejiku::KAKEJIKU as items::Id));
    }
}
