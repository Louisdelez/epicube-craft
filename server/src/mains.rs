//! La main secondaire et les gestes de l'inventaire, comme dans Minecraft 26.3 (Inventory, AbstractContainerMenu) :
//! - la main gauche tient un objet ; `F` l'echange avec la main droite ; le clic droit sert la main droite
//!   d'abord, puis la gauche si la droite ne fait rien ; le bouclier pare dans l'une ou l'autre ; l'arc tire
//!   d'abord les fleches de la main gauche ;
//! - dans une fenetre, les touches 1 a 9 echangent la case survolee avec la barre rapide (`F` avec la main
//!   gauche), `Q` jette depuis la case (Ctrl : toute la pile), le double-clic rassemble sur le curseur ce qui
//!   lui ressemble, glisser la pile du curseur la partage (clic gauche : a parts egales ; clic droit : un par
//!   case ; molette en creatif : une pile pleine par case), le clic molette en creatif copie une pile pleine ;
//! - ce qu'on ramasse va d'abord completer la pile tenue, puis celle de la main gauche.
use super::*;
use shared::proto::KEY_OFFHAND;

/// Les armes du clic droit tenu : arc, dokyu, lance, kunai.
pub(crate) fn ranged(id: shared::items::Id) -> bool {
    matches!(id, items::YUMI | items::DOKYU | items::SPLASH_POTION | items::LINGERING_POTION) || items::jet(id)
}

/// Deux piles du meme objet, qui pourraient n'en faire qu'une.
pub(crate) fn same(a: &Stack, b: &Stack) -> bool {
    items::same(a, b)
}

impl Client {
    /// Ajoute une pile ramassee, comme Inventory.add : la pile tenue d'abord, puis la main gauche, si elles
    /// ont deja cet objet ; ensuite le reste de l'inventaire. Renvoie ce qui n'a pas trouve de place.
    pub(crate) fn add_item(&mut self, mut st: Stack) -> Option<Stack> {
        if self.charge_reelle() {
            return self.recevoir(st);
        }
        let max = items::max_stack(st.id);
        let sel = self.sel;
        for slot in [&mut self.inv[sel], &mut self.offhand] {
            if let Some(s) = slot.as_mut().filter(|s| same(s, &st) && s.n < max) {
                let mv = (max - s.n).min(st.n);
                s.n += mv;
                st.n -= mv;
                if st.n == 0 {
                    return None;
                }
            }
        }
        add_to(&mut self.inv, st)
    }

    /// La main qui tient le bouclier (la droite d'abord), s'il y en a un.
    pub(crate) fn shield_slot(&mut self) -> Option<&mut Slot> {
        if self.held() == Some(items::SHIELD) {
            Some(&mut self.inv[self.sel])
        } else if self.offhand.is_some_and(|s| s.id == items::SHIELD) {
            Some(&mut self.offhand)
        } else {
            None
        }
    }

    pub(crate) fn has_shield(&self) -> bool {
        self.held() == Some(items::SHIELD) || self.offhand.is_some_and(|s| s.id == items::SHIELD)
    }

    /// L'arc ou l'arme de jet du clic droit : dans la main droite (faux) ou la gauche (vrai).
    pub(crate) fn ranged_hand(&self) -> Option<bool> {
        if self.held().is_some_and(ranged) {
            Some(false)
        } else if self.offhand.is_some_and(|s| ranged(s.id)) {
            Some(true)
        } else {
            None
        }
    }

    /// La fleche que l'arc tirera (getProjectile) : celle de la main gauche d'abord, puis la premiere de
    /// l'inventaire, simple, enduite ou hotaru-ya.
    pub(crate) fn next_arrow(&self) -> Option<Stack> {
        let arrow = |s: &Stack| matches!(s.id, items::ARROW | items::TIPPED_ARROW | items::HOTARU_YA);
        self.offhand.filter(arrow).or_else(|| self.inv.iter().flatten().copied().find(arrow)).map(|s| Stack { n: 1, ..s })
    }

    /// Prend une fleche pareille a `which` : dans la main gauche d'abord, puis dans l'inventaire.
    pub(crate) fn take_arrow(&mut self, which: &Stack) {
        for slot in std::iter::once(&mut self.offhand).chain(self.inv.iter_mut()) {
            if let Some(s) = slot.filter(|s| same(s, which)) {
                *slot = (s.n > 1).then_some(Stack { n: s.n - 1, ..s });
                return;
            }
        }
    }
}

impl Server {
    /// Fait agir `f` avec l'objet de la main gauche dans la case tenue, puis remet chaque chose a sa place :
    /// ce qui s'use, se vide ou se remplit reste dans la main gauche.
    pub(crate) fn with_offhand<R>(&mut self, id: u32, f: impl FnOnce(&mut Server) -> R) -> R {
        let swap = |srv: &mut Server| {
            if let Some(c) = srv.clients.get_mut(&id) {
                let sel = c.sel;
                std::mem::swap(&mut c.inv[sel], &mut c.offhand);
            }
        };
        swap(self);
        let r = f(self);
        swap(self);
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv_dirty = true;
        }
        r
    }

    /// Apres un coup : la Rafale du tetsubo relance en l'air qui vient d'asséner un coup plongeant (environ 7,
    /// 12 puis 17 blocs) ; l'Elan de la naginata le projette en avant (et creuse la faim).
    pub(crate) fn after_blow(&mut self, id: u32, held: Option<shared::items::Id>, ench: shared::ench::Ench, smashed: bool, ready: bool) {
        let Some(c) = self.clients.get(&id) else { return };
        let burst = ench.level(shared::ench::WIND_BURST) as usize;
        if smashed && held == Some(items::TETSUBO) && burst > 0 {
            // Une rafale eclate a ses pieds (rayon 3,5, recul 1,2, 1,75, 2,2) : elle l'envole, repousse sa cible et ce
            // qui l'entoure, et fait jouer portes et leviers ; sa chute repart de la (MaceItem.postHurtEnemy).
            let at = Vec3::from(c.pos);
            let knock = [0.0, 1.2, 1.75, 2.2][burst.min(3)];
            self.wind_blast(at, 3.5, knock, true, false);
            if let Some(c) = self.clients.get_mut(&id) {
                c.garde.elan(knock * 20.0);
            }
        }
        // La naginata porte l'Elan comme un hoko : un coup en garde lance en avant (voir `mobs::hoko`).
        if ready && held == Some(items::NAGINATA) {
            self.lunge(id, held, ench);
        }
    }

    /// Touche F : la main droite et la main gauche echangent ce qu'elles tiennent.
    pub(crate) fn swap_hands(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead || c.mode == shared::rules::SPECTATOR {
            return;
        }
        let sel = c.sel;
        std::mem::swap(&mut c.inv[sel], &mut c.offhand);
        c.inv_dirty = true;
        let lowered = std::mem::take(&mut c.blocking);
        let eased = std::mem::take(&mut c.aiming);
        if lowered {
            self.act(id, act::GUARD_DOWN);
        }
        if eased {
            self.act(id, act::RELEASE);
        }
    }

    /// Les cases de la fenetre ouverte, dans l'ordre de Minecraft : celles du bloc, puis le sac, la barre
    /// rapide et la main gauche (dans l'inventaire).
    fn window_slots(&self, id: u32) -> Vec<SlotRef> {
        let Some(c) = self.clients.get(&id) else { return Vec::new() };
        let mut v = Vec::new();
        match c.window {
            Win::Inventory => {
                v.extend((0..4).map(SlotRef::Armor));
            }
            Win::Loom(_) => v.extend((0..3).map(SlotRef::Craft)),
            Win::Toro(_) => v.push(SlotRef::Craft(0)),
            Win::Ezudai(_) => v.extend((0..2).map(SlotRef::Craft)),
            Win::Chest(p) => v.extend((0..crate::rangement::all_slots(&self.world, p).len() as u8).map(SlotRef::Cont)),
            Win::Jumelle(_, k) => v.extend((0..self.vie.malles.get(&k).map_or(0, |v| v.len()) as u8).map(SlotRef::Cont)),
            Win::Shinbitsu(_) => v.extend((0..c.ender.len() as u8).map(SlotRef::Cont)),
            Win::Cart(cart) | Win::Mount(cart) => v.extend((0..self.world.cargo.get(&cart).map_or(0, |ch| ch.len()) as u8).map(SlotRef::Cont)),
            _ => {}
        }
        v.extend((9..36).map(SlotRef::Inv));
        v.extend((0..9).map(SlotRef::Inv));
        if c.window == Win::Inventory {
            v.push(SlotRef::Offhand);
        }
        v
    }

    /// Peut-on poser `st` dans cette case (comme Slot.mayPlace) ?
    fn may_place(&self, id: u32, slot: SlotRef, st: &Stack) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        match slot {
            SlotRef::CraftOut => false,
            SlotRef::Armor(i) => items::armor_slot_of(st.id) == Some(i),
            // Le metier hataori : la banniere, la teinture, le katagami, chacun dans sa case.
            SlotRef::Craft(k) if matches!(c.window, Win::Loom(_)) => shared::nobori::loom_accepts(k, st.id),
            SlotRef::Craft(_) if matches!(c.window, Win::Toro(_)) => shared::toro::payment(st.id),
            SlotRef::Craft(k) if matches!(c.window, Win::Ezudai(_)) => shared::ezu::table_accepts(k, st.id),
            SlotRef::Cont(_) if matches!(c.window, Win::Chest(p) if self.world.bloc_de(p) == shared::apport::BOITE_MUSIQUE) => shared::chikuonki::disc(st.id).is_some(),
            // On ne met pas un jūbako dans un jūbako (ShulkerBoxSlot.mayPlace).
            SlotRef::Cont(_) => !self.into_jubako(c.window, st),
            _ => true,
        }
    }

    /// Porte `n` choses d'une case a l'autre (`ClientMsg::Porter`) : les memes regles qu'en cliquant, d'un seul geste.
    pub(crate) fn deplacer(&mut self, id: u32, de: SlotRef, vers: Option<SlotRef>, n: u8) {
        let Some(c) = self.clients.get_mut(&id).filter(|c| !c.dead && c.window != Win::None) else { return };
        let win = c.window;
        // Ce qu'elle tenait encore revient d'abord au sac.
        if let Some(reste) = c.cursor.take() {
            self.give(id, reste);
        }
        if vers == Some(de) || n == 0 {
            return;
        }
        if de == SlotRef::CraftOut {
            return self.click(id, de, false, vers.is_none());
        }
        let Some(st) = self.read_slot(id, de).flatten().filter(|s| s.id != items::LOCKED_SLOT) else { return };
        let Some(n) = self.porter_reel(id, de, vers, n) else { return };
        // Vers un rangement : ce qui y tient, la ou il y a la place. Une chose deja rangee ne change pas de place, mais entre dans un sac.
        if let Some((_, l)) = self.creux_ouvert(id) {
            let sac = vers.is_some_and(|v| self.read_slot(id, v).flatten().is_some_and(|x| shared::kinchaku::is(x.id)));
            let dedans = |s: SlotRef| matches!(s, SlotRef::Cont(k) if l.get(k as usize).is_none_or(|x| x.is_none_or(|x| x.id != items::LOCKED_SLOT)));
            match (dedans(de), vers) {
                (false, None) if matches!(de, SlotRef::Inv(_)) => return self.ranger_du_sac(id, de, n),
                (false, Some(v)) if dedans(v) && !sac => return self.ranger_du_sac(id, de, n),
                (true, Some(v)) if dedans(v) && !sac => return,
                _ => {}
            }
        }
        let vers = match vers {
            Some(v) => v,
            None if n >= st.n => return self.click(id, de, false, true),
            // Une part seulement, la ou cela va de soi : la premiere case ou elle entre.
            None => {
                let l = self.window_slots(id);
                let du_sac = matches!(de, SlotRef::Inv(_));
                let bon = |srv: &mut Server, s: &SlotRef, vide: bool| {
                    matches!(s, SlotRef::Inv(_)) != du_sac && srv.may_place(id, *s, &st) && match srv.read_slot(id, *s).flatten() {
                        None => vide,
                        Some(x) => !vide && items::same(&x, &st) && x.n < items::max_stack(x.id),
                    }
                };
                let Some(v) = l.iter().find(|s| bon(self, s, false)).or_else(|| l.iter().find(|s| bon(self, s, true))) else { return };
                *v
            }
        };
        if !self.may_place(id, vers, &st) {
            return;
        }
        // Une part ne va que la ou il y a sa place ; une bourse, elle, prend ce qu'elle peut.
        let la = self.read_slot(id, vers).flatten();
        let bourse = la.is_some_and(|x| shared::kinchaku::is(x.id));
        if n < st.n && !bourse && la.is_some_and(|x| !items::same(&x, &st)) {
            return;
        }
        self.click(id, de, false, false);
        if n >= st.n || bourse {
            self.click(id, vers, false, false);
        } else {
            for _ in 0..n {
                self.click(id, vers, true, false);
            }
        }
        // Ce qui n'est pas entre, ou ce qui y etait, revient d'ou l'on vient.
        if self.clients.get(&id).is_some_and(|c| c.cursor.is_some()) {
            self.click(id, de, false, false);
        }
        if let Some(reste) = self.clients.get_mut(&id).filter(|c| c.window == win).and_then(|c| c.cursor.take()) {
            self.give(id, reste);
        }
    }

    /// Range `n` choses de cette case dans ce que montre la fenetre : ce qui n'y tient pas reste ou c'etait. La selle et le caparacon d'une
    /// bete, le modele de l'artisan passent d'abord.
    pub(crate) fn ranger_du_sac(&mut self, id: u32, de: SlotRef, n: u8) {
        use mobs::montures::{gear_accepts, ARMOR_SLOT, SADDLE_SLOT};
        let Some(st) = self.read_slot(id, de).flatten() else { return };
        let Some(win) = self.clients.get(&id).map(|c| c.window) else { return };
        if self.bound(id, de) || !self.may_place(id, SlotRef::Cont(u8::MAX), &st) {
            return;
        }
        let mut part = Stack { n: n.min(st.n), ..st };
        if let Win::Mount(v) = win {
            let Some(kind) = self.mobs.iter().find(|m| m.id == v).map(|m| m.kind) else { return };
            let libre = |srv: &Server, k: usize| srv.world.cargo.get(&v).and_then(|g| g.get(k)).is_some_and(|s| s.is_none());
            if let Some(k) = [SADDLE_SLOT, ARMOR_SLOT].into_iter().find(|k| libre(self, *k) && gear_accepts(kind, *k, st.id)) {
                self.write_slot(id, SlotRef::Cont(k as u8), Some(Stack { n: 1, ..st }));
                return self.write_slot(id, de, (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
            }
            if !gear_accepts(kind, 2, st.id) {
                return;
            }
        }
        let voulu = part.n;
        part.n = self.charger(id, part).map_or(0, |r| r.n);
        let entre = voulu - part.n;
        if entre > 0 {
            self.write_slot(id, de, (st.n > entre).then_some(Stack { n: st.n - entre, ..st }));
        }
    }

    /// Un clic du curseur sur la chose `k` d'un rangement. Vrai : le geste ordinaire peut se faire, tout y tiendra. Faux : il est deja
    /// fait, autant que la place le permet, ou il ne se peut pas.
    pub(crate) fn poser_dedans(&mut self, id: u32, k: u8, right: bool) -> bool {
        let Some(cur) = self.clients.get(&id).and_then(|c| c.cursor) else { return true };
        let Some((d, mut l)) = self.creux_ouvert(id) else { return true };
        let Some(la) = l.get(k as usize).copied() else { return true };
        if la.is_some_and(|x| x.id == items::LOCKED_SLOT) {
            return true;
        }
        if !self.may_place(id, SlotRef::Cont(k), &cur) {
            return false;
        }
        let mut veut = Stack { n: if right { 1 } else { cur.n }, ..cur };
        match la {
            // Un sac dans la main ou dans le rangement : on fait le geste, et l'on revient en arriere si cela ne tient plus.
            Some(x) if shared::kinchaku::is(x.id) || shared::kinchaku::is(cur.id) => {
                let (mut t, mut c) = (Some(x), Some(cur));
                let fait = kinchaku::click(&mut self.bags, &mut t, &mut c, right, false, None).is_some();
                l[k as usize] = if fait { t } else { Some(cur) };
                shared::rangement::tient(&d, &l)
            }
            // L'une prend la place de l'autre, si elle y tient.
            Some(x) if !same(&x, &cur) => {
                l[k as usize] = Some(cur);
                shared::rangement::tient(&d, &l)
            }
            _ => {
                let place = la.map_or(u8::MAX, |x| items::max_stack(x.id).saturating_sub(x.n));
                veut.n = veut.n.min(place);
                let n = shared::rangement::combien(&d, &l, &veut);
                if n >= veut.n {
                    return true;
                }
                if n > 0 {
                    let reste = self.charger(id, Stack { n, ..cur }).map_or(0, |r| r.n);
                    if let Some(c) = self.clients.get_mut(&id) {
                        let garde = cur.n - (n - reste);
                        c.cursor = (garde > 0).then_some(Stack { n: garde, ..cur });
                        c.inv_dirty = true;
                    }
                }
                false
            }
        }
    }

    pub(crate) fn read_slot(&mut self, id: u32, slot: SlotRef) -> Option<Slot> {
        let c = self.clients.get_mut(&id)?;
        slot_mut(c, &mut self.world, &mut self.vie.malles, slot).map(|s| *s)
    }

    fn write_slot(&mut self, id: u32, slot: SlotRef, v: Slot) {
        if let Some(c) = self.clients.get_mut(&id) {
            if let Some(s) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot) {
                *s = v;
            }
            c.inv_dirty = true;
        }
        if let Some(p) = self.clients.get(&id).and_then(|c| c.window.dirty_key()) {
            self.cont_dirty.insert(p);
        }
    }

    /// Une piece d'armure maudite du lien : elle ne quitte pas sa case (sauf en creatif).
    fn bound(&self, id: u32, slot: SlotRef) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let SlotRef::Armor(i) = slot else { return false };
        c.mode != shared::rules::CREATIVE && c.armor.get(i as usize).copied().flatten().is_some_and(|st| st.ench.level(shared::ench::BINDING_CURSE) > 0)
    }

    fn window_open(&self, id: u32) -> bool {
        self.clients.get(&id).is_some_and(|c| !c.dead && c.window != Win::None)
    }

    /// Une touche sur une case : 1 a 9 l'echange avec la barre rapide, F avec la main gauche.
    pub(crate) fn slot_key(&mut self, id: u32, slot: SlotRef, key: u8) {
        if !self.window_open(id) {
            return;
        }
        let target = match key {
            0..=8 => SlotRef::Inv(key),
            KEY_OFFHAND => SlotRef::Offhand,
            _ => return,
        };
        if slot == target || self.bound(id, slot) {
            return;
        }
        let Some(b) = self.read_slot(id, target) else { return };
        if slot == SlotRef::CraftOut {
            return;
        }
        let Some(a) = self.read_slot(id, slot) else { return };
        if a.is_none() && b.is_none() {
            return;
        }
        // La case ne prend que ce qu'elle accepte ; la sortie du four ne fait que donner.
        if b.is_some_and(|st| !self.may_place(id, slot, &st) || st.n > items::max_stack(st.id)) {
            return;
        }
        if let (SlotRef::Cont(k), Some(st), Some((d, mut l))) = (slot, b, self.creux_ouvert(id)) {
            let libre = l.get(k as usize).is_some_and(|s| s.is_none_or(|x| x.id != items::LOCKED_SLOT));
            if libre {
                l[k as usize] = Some(st);
                if !shared::rangement::tient(&d, &l) {
                    return;
                }
            }
        }
        self.write_slot(id, slot, b);
        self.write_slot(id, target, a);
    }

    /// Double-clic : le curseur rassemble ce qui lui ressemble, les piles entamees d'abord.
    pub(crate) fn collect(&mut self, id: u32) {
        if !self.window_open(id) {
            return;
        }
        let Some(mut cur) = self.clients.get(&id).and_then(|c| c.cursor) else { return };
        let max = items::max_stack(cur.id);
        let slots = self.window_slots(id);
        for pass in 0..2 {
            for &slot in &slots {
                if cur.n >= max {
                    break;
                }
                let Some(Some(s)) = self.read_slot(id, slot) else { continue };
                if !same(&s, &cur) || (pass == 0 && s.n >= max) {
                    continue;
                }
                let mv = (max - cur.n).min(s.n);
                cur.n += mv;
                self.write_slot(id, slot, if s.n > mv { Some(Stack { n: s.n - mv, ..s }) } else { None });
            }
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.cursor = Some(cur);
            c.inv_dirty = true;
        }
    }

    /// Touche Q sur une case : jette un objet (ou toute la pile) devant soi.
    /// G16 : un clic hors de la fenetre jette ce que tient le curseur, toute la pile ou une seule unite
    /// (AbstractContainerScreen, clic en dehors : ClickType.THROW).
    pub(crate) fn throw_cursor(&mut self, id: u32, all: bool) {
        if !self.window_open(id) {
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(st) = c.cursor else { return };
        let n = if all { st.n } else { 1 };
        c.cursor = (st.n > n).then_some(Stack { n: st.n - n, ..st });
        c.inv_dirty = true;
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let pos = c.eye() - Vec3::Y * 0.3;
        self.stat(id, shared::kiroku::DROP, 1);
        self.stat_item(id, st.id, shared::kiroku::DROPPED, n as u32);
        self.spawn_drop(pos, crate::lache(dir, &Stack { n, ..st }), Stack { n, ..st }, 1.5);
    }

    pub(crate) fn throw_slot(&mut self, id: u32, slot: SlotRef, all: bool) {
        if !self.window_open(id) || self.clients.get(&id).is_some_and(|c| c.cursor.is_some()) {
            return;
        }
        let mut out = Vec::new();
        if slot != SlotRef::CraftOut {
            if self.bound(id, slot) {
                return;
            }
            let Some(Some(st)) = self.read_slot(id, slot) else { return };
            let n = if all { st.n } else { 1 };
            self.write_slot(id, slot, if st.n > n { Some(Stack { n: st.n - n, ..st }) } else { None });
            out.push(Stack { n, ..st });
        }
        let Some(c) = self.clients.get(&id) else { return };
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let pos = c.eye() - Vec3::Y * 0.3;
        for st in out {
            self.stat(id, shared::kiroku::DROP, 1);
            self.stat_item(id, st.id, shared::kiroku::DROPPED, st.n as u32);
            self.spawn_drop(pos, crate::lache(dir, &st), st, 1.5);
        }
    }

    /// Glisser la pile du curseur sur des cases (le « quickcraft » de Minecraft).
    pub(crate) fn spread(&mut self, id: u32, slots: Vec<SlotRef>, mode: u8) {
        if !self.window_open(id) || mode > 2 {
            return;
        }
        let Some(c) = self.clients.get(&id) else { return };
        let Some(mut cur) = c.cursor else { return };
        if mode == 2 && c.mode != shared::rules::CREATIVE {
            return;
        }
        let max = items::max_stack(cur.id);
        // Les cases retenues : sans doublon, qui acceptent l'objet et ont encore de la place.
        let mut picked: Vec<SlotRef> = Vec::new();
        for slot in slots {
            if picked.contains(&slot) || !self.may_place(id, slot, &cur) {
                continue;
            }
            match self.read_slot(id, slot) {
                Some(None) => {}
                Some(Some(s)) if same(&s, &cur) && s.n < max => {}
                _ => continue,
            }
            picked.push(slot);
        }
        if picked.is_empty() {
            return;
        }
        let each = match mode {
            0 => cur.n as usize / picked.len(),
            1 => 1,
            _ => max as usize,
        };
        if each == 0 {
            return;
        }
        for slot in picked {
            if mode != 2 && cur.n == 0 {
                break;
            }
            let have = self.read_slot(id, slot).flatten().map_or(0, |s| s.n as usize);
            let room = max as usize - have;
            let mut give = if mode == 2 { room } else { each.min(room).min(cur.n as usize) };
            if let (SlotRef::Cont(_), Some((d, l))) = (slot, self.creux_ouvert(id)) {
                give = give.min(shared::rangement::combien(&d, &l, &Stack { n: give as u8, ..cur }) as usize);
                if give == 0 {
                    continue;
                }
            }
            self.write_slot(id, slot, Some(Stack { n: (have + give) as u8, ..cur }));
            if mode != 2 {
                cur.n -= give as u8;
            }
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.cursor = (cur.n > 0).then_some(cur);
            c.inv_dirty = true;
        }
    }

    /// Clic molette en creatif : une pile pleine de l'objet de la case, sur le curseur vide.
    pub(crate) fn clone_slot(&mut self, id: u32, slot: SlotRef) {
        if !self.window_open(id) || self.clients.get(&id).is_none_or(|c| c.mode != shared::rules::CREATIVE || c.cursor.is_some()) {
            return;
        }
        let Some(Some(st)) = self.read_slot(id, slot) else { return };
        if let Some(c) = self.clients.get_mut(&id) {
            c.cursor = Some(Stack { n: items::max_stack(st.id), ..st });
            c.inv_dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Porter : tout, une part, la ou cela va de soi ; ce qui y etait vient a la place ; rien ne reste au bout de la main.
    #[test]
    fn on_porte_d_une_place_a_l_autre() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let coffre = [9, 200, 2];
        srv.world.set(coffre, blocks::CHEST, 0);
        srv.world.chests.insert(coffre, vec![None; 27]);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 200.0, 2.5]);
        c.ready = true;
        c.inv = [None; 36];
        c.inv[3] = Some(Stack::new(items::STICK, 20));
        c.inv[4] = Some(Stack::new(items::COAL, 7));
        srv.clients.insert(1, c);
        srv.open_window(1, Win::Chest(coffre));
        let va = |srv: &mut Server, de, vers, n| {
            srv.on_msg(1, ClientMsg::Porter { de, vers, n });
            assert!(srv.clients[&1].cursor.is_none());
        };
        let sac = |srv: &Server, k: usize| srv.clients[&1].inv[k].map(|s| (s.id, s.n));
        let la = |srv: &Server, id| items::count(&srv.world.chests[&coffre], id);
        let ou = |srv: &Server, id| srv.world.chests[&coffre].iter().position(|s| s.is_some_and(|s| s.id == id)).unwrap() as u8;
        va(&mut srv, SlotRef::Inv(3), None, 8);
        assert_eq!((sac(&srv, 3), la(&srv, items::STICK)), (Some((items::STICK, 12)), 8));
        // Un coffre n'a pas de places a lui : la ou on la lache, elle se range.
        va(&mut srv, SlotRef::Inv(3), Some(SlotRef::Cont(5)), 1);
        assert_eq!((sac(&srv, 3), la(&srv, items::STICK)), (Some((items::STICK, 11)), 9));
        // Du charbon, des quartiers de 80 cm : un seul y entre, le reste ne quitte pas le sac.
        va(&mut srv, SlotRef::Inv(4), Some(SlotRef::Cont(5)), 2);
        assert_eq!((sac(&srv, 4), la(&srv, items::COAL)), (Some((items::COAL, 6)), 1));
        va(&mut srv, SlotRef::Inv(4), None, 255);
        assert_eq!((sac(&srv, 4), la(&srv, items::COAL)), (Some((items::COAL, 6)), 1));
        // (Cent cinquante kilos : on ne le reprend pas d'un bloc, il reste au coffre.)
        let k = ou(&srv, items::COAL);
        va(&mut srv, SlotRef::Cont(k), None, 255);
        assert_eq!((items::count(&srv.clients[&1].inv, items::COAL), la(&srv, items::COAL)), (6, 1));
        va(&mut srv, SlotRef::Cont(9), None, 255);
        va(&mut srv, SlotRef::Inv(20), Some(SlotRef::Cont(1)), 3);
    }

    use shared::blocks::{STONE, TORCH};
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -5..=5 {
            for dx in -5..=5 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=5 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, c: [i32; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        rx
    }

    fn me(srv: &mut Server) -> &mut Client {
        srv.clients.get_mut(&1).unwrap()
    }

    #[test]
    fn f_swaps_the_hands_and_the_left_hand_serves_when_the_right_does_nothing() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c);
        let pick = items::tool_id(items::PICK, 1);
        me(&mut srv).inv[0] = Some(Stack::new(pick, 1));
        me(&mut srv).offhand = Some(Stack::new(TORCH as shared::items::Id, 5));
        // Clic droit sur le sol avec une pioche : la lanterne de la main gauche se pose.
        let ground = [c[0] + 2, c[1] - 1, c[2]];
        srv.on_msg(1, ClientMsg::Use { target: Some((ground, [ground[0], ground[1] + 1, ground[2]])), hit: [128; 3] });
        assert_eq!(srv.world.get([ground[0], ground[1] + 1, ground[2]]).map(|x| x.0), Some(TORCH));
        assert_eq!(me(&mut srv).offhand.map(|s| s.n), Some(4), "la lanterne vient de la main gauche");
        assert_eq!(me(&mut srv).inv[0].map(|s| s.id), Some(pick), "la pioche reste dans la main droite");
        // F : les mains echangent.
        srv.on_msg(1, ClientMsg::SwapHands);
        assert_eq!(me(&mut srv).inv[0].map(|s| s.id), Some(TORCH as shared::items::Id));
        assert_eq!(me(&mut srv).offhand.map(|s| s.id), Some(pick));
    }

    #[test]
    fn shield_in_the_left_hand_parries_and_wears() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c);
        me(&mut srv).inv[0] = Some(Stack::new(items::tool_id(items::SWORD, 2), 1));
        me(&mut srv).offhand = Some(Stack::new(items::SHIELD, 1));
        let full = me(&mut srv).offhand.unwrap().dur;
        srv.on_msg(1, ClientMsg::Block(true));
        assert!(me(&mut srv).blocking, "le bouclier se leve de la main gauche");
        me(&mut srv).block_since = Instant::now() - Duration::from_secs(1);
        srv.hurt_player(1, 5.0, Vec3::new(0.0, 3.0, -6.0));
        assert_eq!(me(&mut srv).hp, 20.0, "le coup de face est pare");
        assert_eq!(me(&mut srv).offhand.unwrap().dur, full - 6, "et le bouclier s'use");
    }

    #[test]
    fn the_bow_shoots_the_left_hand_arrows_first() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c);
        me(&mut srv).inv[0] = Some(Stack::new(items::YUMI, 1));
        me(&mut srv).inv[5] = Some(Stack::new(items::ARROW, 10));
        me(&mut srv).offhand = Some(Stack::new(items::ARROW, 2));
        me(&mut srv).last_hit = Instant::now() - Duration::from_secs(2);
        srv.on_msg(1, ClientMsg::Shoot { charge: 1.0 });
        assert_eq!(me(&mut srv).offhand.map(|s| s.n), Some(1));
        assert_eq!(me(&mut srv).inv[5].map(|s| s.n), Some(10));
        // L'arc dans la main gauche tire aussi, quand la droite n'a pas d'arme de jet.
        let mut srv2 = lab().0;
        let _rx2 = player(&mut srv2, c);
        me(&mut srv2).inv[0] = Some(Stack::new(TORCH as shared::items::Id, 3));
        me(&mut srv2).offhand = Some(Stack::new(items::YUMI, 1));
        me(&mut srv2).inv[5] = Some(Stack::new(items::ARROW, 4));
        me(&mut srv2).last_hit = Instant::now() - Duration::from_secs(2);
        srv2.on_msg(1, ClientMsg::Shoot { charge: 1.0 });
        assert_eq!(me(&mut srv2).inv[5].map(|s| s.n), Some(3), "une fleche est partie");
        assert_eq!(me(&mut srv2).offhand.map(|s| s.id), Some(items::YUMI), "l'arc reste a gauche");
        assert_eq!(me(&mut srv2).inv[0].map(|s| s.n), Some(3));
    }

    #[test]
    fn window_gestures_work_like_minecraft() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c);
        srv.on_msg(1, ClientMsg::OpenInventory);
        let iron_helmet = items::armor_id(0, 2);
        me(&mut srv).inv[12] = Some(Stack::new(items::COAL, 20));
        me(&mut srv).inv[0] = Some(Stack::new(iron_helmet, 1));
        // 3 sur une case du sac : elle passe dans la barre rapide (case 3), et inversement.
        srv.on_msg(1, ClientMsg::SlotKey { slot: SlotRef::Inv(12), key: 2 });
        assert_eq!(me(&mut srv).inv[2].map(|s| s.n), Some(20));
        assert!(me(&mut srv).inv[12].is_none());
        // F sur une case : elle passe dans la main gauche.
        srv.on_msg(1, ClientMsg::SlotKey { slot: SlotRef::Inv(2), key: shared::proto::KEY_OFFHAND });
        assert_eq!(me(&mut srv).offhand.map(|s| s.id), Some(items::COAL));
        // Une case d'armure n'accepte que sa piece : le charbon n'y va pas, le casque si.
        srv.on_msg(1, ClientMsg::SlotKey { slot: SlotRef::Armor(0), key: shared::proto::KEY_OFFHAND });
        assert!(me(&mut srv).armor[0].is_none(), "pas de charbon sur la tete");
        srv.on_msg(1, ClientMsg::SlotKey { slot: SlotRef::Armor(0), key: 0 });
        assert_eq!(me(&mut srv).armor[0].map(|s| s.id), Some(iron_helmet));

        // Glisser 20 charbons sur 3 cases : 6 chacune, 2 restent au curseur.
        me(&mut srv).cursor = me(&mut srv).offhand.take();
        srv.on_msg(1, ClientMsg::Spread { slots: vec![SlotRef::Inv(20), SlotRef::Inv(21), SlotRef::Inv(22), SlotRef::Inv(21)], mode: 0 });
        assert_eq!([20, 21, 22].map(|i| me(&mut srv).inv[i].map_or(0, |s| s.n)), [6, 6, 6]);
        assert_eq!(me(&mut srv).cursor.map(|s| s.n), Some(2));
        // Clic droit glisse : une par case.
        srv.on_msg(1, ClientMsg::Spread { slots: vec![SlotRef::Inv(23), SlotRef::Inv(24)], mode: 1 });
        assert_eq!([23, 24].map(|i| me(&mut srv).inv[i].map_or(0, |s| s.n)), [1, 1]);
        assert!(me(&mut srv).cursor.is_none());

        // Double-clic : le curseur rassemble, les piles entamees d'abord, jusqu'a 64.
        me(&mut srv).cursor = Some(Stack::new(items::COAL, 1));
        srv.on_msg(1, ClientMsg::Collect { slot: SlotRef::Inv(20) });
        assert_eq!(me(&mut srv).cursor.map(|s| s.n), Some(21), "tout le charbon revient au curseur");
        assert!((20..25).all(|i| me(&mut srv).inv[i].is_none()));

        // Q sur une case : un objet part ; Ctrl+Q : toute la pile.
        me(&mut srv).inv[30] = Some(me(&mut srv).cursor.take().unwrap());
        srv.on_msg(1, ClientMsg::ThrowSlot { slot: SlotRef::Inv(30), all: false });
        assert_eq!(me(&mut srv).inv[30].map(|s| s.n), Some(20));
        srv.on_msg(1, ClientMsg::ThrowSlot { slot: SlotRef::Inv(30), all: true });
        assert!(me(&mut srv).inv[30].is_none());
        assert_eq!(srv.tombes(items::COAL), 21);

        // Clic molette : seulement en creatif, une pile pleine.
        me(&mut srv).inv[31] = Some(Stack::new(items::COAL, 3));
        srv.on_msg(1, ClientMsg::CloneSlot { slot: SlotRef::Inv(31) });
        assert!(me(&mut srv).cursor.is_none());
        me(&mut srv).mode = shared::rules::CREATIVE;
        srv.on_msg(1, ClientMsg::CloneSlot { slot: SlotRef::Inv(31) });
        assert_eq!(me(&mut srv).cursor.map(|s| s.n), Some(64));
    }

    #[test]
    fn pickups_top_up_the_held_stack_then_the_left_hand() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c);
        me(&mut srv).sel = 4;
        me(&mut srv).inv[1] = Some(Stack::new(items::FEATHER, 1));
        me(&mut srv).inv[4] = Some(Stack::new(items::FEATHER, 63));
        me(&mut srv).offhand = Some(Stack::new(items::FEATHER, 60));
        let left = me(&mut srv).add_item(Stack::new(items::FEATHER, 5));
        assert!(left.is_none());
        let cl = me(&mut srv);
        assert_eq!((cl.inv[4].unwrap().n, cl.offhand.unwrap().n, cl.inv[1].unwrap().n), (64, 64, 1));
    }

    #[test]
    fn the_left_hand_is_saved_and_dropped_at_death() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c);
        me(&mut srv).offhand = Some(Stack::new(items::SHIELD, 1));
        let cl = me(&mut srv);
        let inv: Vec<Slot> = cl.inv.iter().chain(cl.armor.iter()).chain(std::iter::once(&cl.offhand)).copied().collect();
        assert_eq!(inv.len(), 41);
        assert_eq!(inv[40].map(|s| s.id), Some(items::SHIELD));
        srv.kill(1);
        assert!(me(&mut srv).offhand.is_none());
        assert!(srv.drops.iter().any(|d| d.stack.id == items::SHIELD), "le bouclier tombe a la mort");
    }
}
