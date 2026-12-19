//! Le koke-shika, le cerf moussu couvert de champignons (MushroomCow de Minecraft 26.3 : mobInteract, shear,
//! thunderHit, getOffspringType) :
//! - un cerf (10 PV, le riz l'attire et le fait s'accoupler, le seau s'emplit de lait), couvert de beni-tengu-take
//!   (rouge, le commun) ou de shiitake (brun) ;
//! - le bol sur un adulte donne un kinoko-jiru ; les ciseaux sur un adulte en font un cerf ordinaire et font tomber
//!   cinq champignons de sa couleur ;
//! - la foudre le fait changer de couleur ;
//! - le petit prend la couleur de l'un de ses parents, au hasard ; de deux parents pareils, une fois sur 1 024,
//!   l'autre couleur ;
//! - mort, comme le cerf : 1 a 3 viandes, 0 a 2 cuirs ; 1 a 3 points d'experience.
use super::*;
use shared::mobs::koke as kv;

/// Les bruits du koke-shika (`sound::KOKE`).
pub const S_SHEAR: u8 = 0;
pub const S_STEW: u8 = 1;
pub const S_CONVERT: u8 = 2;
/// G7 : il mange une fleur (3), il fume deja (4).
pub const S_EAT: u8 = 3;
pub const S_SMOKE: u8 = 4;

#[derive(Clone, Debug, Default)]
pub(crate) struct Koke {
    pub(crate) shown: i16,
    /// L'effet de la fleur qu'a mangee le koke-shika brun (la parure de l'ayashii-jiru a venir ; 0 : aucune).
    pub(crate) stew: u64,
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::KOKE_SHIKA).then(|| m.pet.variant.min(kv::BROWN) as i16)
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.koke.shown).then(|| {
        m.koke.shown = s;
        s
    })
}

/// Le champignon de sa couleur.
pub(crate) fn mushroom(variant: u8) -> B {
    if variant == kv::BROWN {
        SHIITAKE
    } else {
        BENITENGU
    }
}

/// La couleur du petit de deux koke-shika.
pub(crate) fn child(a: u8, b: u8, rng: &mut Rng) -> u8 {
    if a == b && rng.range(0, 1024) == 0 {
        1 - a.min(1)
    } else if rng.range(0, 2) == 0 {
        a.min(1)
    } else {
        b.min(1)
    }
}

/// La foudre frappe un koke-shika : il change de couleur.
pub(crate) fn struck(m: &mut Mob) -> bool {
    if m.kind != mk::KOKE_SHIKA {
        return false;
    }
    m.pet.variant = 1 - m.pet.variant.min(1);
    true
}

impl Server {
    /// Le bol ou les ciseaux sur un koke-shika adulte (MushroomCow.mobInteract).
    pub(crate) fn koke_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::KOKE_SHIKA && m.age >= 0.0 && m.hp > 0.0) else { return false };
        let (pos, variant) = (m.pos, m.pet.variant);
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        if c.dead || c.eye().distance(pos) > 6.0 {
            return false;
        }
        // Le koke-shika brun mange une petite fleur : son prochain bol sera une ayashii-jiru ; s'il en a deja une, il
        // fume, et la fleur reste.
        let flower = shared::ayashi::art_of(st.id as B).filter(|_| shared::blocks::is_block_item(st.id));
        if let (true, Some(art)) = (variant == kv::BROWN, flower) {
            let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return false };
            if m.koke.stew != 0 {
                self.sound(cell(pos), shared::proto::sound::KOKE, S_SMOKE);
                return true;
            }
            m.koke.stew = art;
            if let Some(c) = self.clients.get_mut(&id) {
                if c.mode != shared::rules::CREATIVE {
                    c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                    c.inv_dirty = true;
                }
            }
            self.sound(cell(pos), shared::proto::sound::KOKE, S_EAT);
            return true;
        }
        match st.id {
            // Le bol s'emplit d'un kinoko-jiru (ou de l'ayashii-jiru de la fleur mangee) ; en creatif, le bol reste et
            // la soupe vient en plus.
            items::BOWL => {
                let stew_art = self.mobs.iter_mut().find(|m| m.id == mob_id).map_or(0, |m| std::mem::take(&mut m.koke.stew));
                let Some(c) = self.clients.get_mut(&id) else { return false };
                let stew = if stew_art != 0 { Stack { art: stew_art, ..Stack::new(items::AYASHI_JIRU, 1) } } else { Stack::new(items::KINOKO_JIRU, 1) };
                if c.mode == shared::rules::CREATIVE {
                    if !c.inv.iter().flatten().any(|s| items::same(s, &stew)) {
                        let _ = items::add_to(&mut c.inv, stew);
                    }
                } else if st.n == 1 {
                    c.inv[c.sel] = Some(stew);
                } else {
                    c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
                    if let Some(rest) = items::add_to(&mut c.inv, stew) {
                        self.give(id, rest);
                    }
                }
                if let Some(c) = self.clients.get_mut(&id) {
                    c.inv_dirty = true;
                }
                self.sound(cell(pos), shared::proto::sound::KOKE, S_STEW);
                true
            }
            // Les ciseaux : un cerf ordinaire, et cinq champignons de sa couleur.
            items::SHEARS => {
                let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return false };
                m.kind = mk::COW;
                m.pet.variant = 0;
                m.koke = Koke::default();
                let msg = Self::mob_msg(m);
                self.broadcast(ServerMsg::MobRemove { id: mob_id }, None);
                self.broadcast(msg, None);
                self.spawn_drop(pos + Vec3::Y * 1.2, Vec3::Y * 2.5, Stack::new(mushroom(variant) as shared::items::Id, 5), 0.5);
                self.wear_held(id);
                self.sound(cell(pos), shared::proto::sound::KOKE, S_SHEAR);
                true
            }
            _ => false,
        }
    }

    /// EPICUBE_DEMO=koke : un pre moussu devant le joueur, deux koke-shika rouges, un brun, un petit.
    pub(crate) fn demo_koke(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, variant, baby) in [(-4.0, 7.0, kv::RED, false), (0.0, 8.0, kv::BROWN, false), (4.0, 7.0, kv::RED, false), (1.5, 5.0, kv::RED, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::KOKE_SHIKA, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 10.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = variant;
                m.yaw = std::f64::consts::PI * 0.75;
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn meadow() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -8..=8 {
            for dx in -8..=8 {
                srv.world.set([8 + dx, 299, 8 + dz], GRASS, 0);
                for dy in 0..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    /// D9k : le bol donne un kinoko-jiru, le seau du lait, les ciseaux un cerf et cinq champignons.
    #[test]
    fn bowl_bucket_and_shears() {
        let (mut srv, at) = meadow();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KOKE_SHIKA, at, 0.0, 10.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pet.variant = kv::BROWN;
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 1.5, at.y, at.z]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(items::BOWL, 1));
        cl.inv[1] = Some(Stack::new(items::BUCKET, 1));
        cl.inv[2] = Some(Stack { dur: items::max_dur(items::SHEARS), ..Stack::new(items::SHEARS, 1) });
        srv.clients.insert(1, cl);
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::KINOKO_JIRU));
        srv.clients.get_mut(&1).unwrap().sel = 1;
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.id), Some(items::MILK_BUCKET));
        srv.clients.get_mut(&1).unwrap().sel = 2;
        srv.interact(1, id);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!(m.kind, mk::COW, "un cerf ordinaire");
        assert!(srv.drops.iter().any(|d| d.stack == Stack::new(SHIITAKE as shared::items::Id, 5)), "cinq shiitake");
        assert_eq!(srv.clients[&1].inv[2].map(|s| s.dur), Some(items::max_dur(items::SHEARS) - 1), "les ciseaux s'usent");
    }

    /// G7 : le koke-shika brun mange une fleur ; le bol suivant est une ayashii-jiru qui en porte l'effet ; une
    /// seconde fleur avant le bol est refusee.
    #[test]
    fn brown_koke_makes_suspicious_stew() {
        let (mut srv, at) = meadow();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KOKE_SHIKA, at, 0.0, 10.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pet.variant = kv::BROWN;
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 1.5, at.y, at.z]);
        cl.ready = true;
        let flower = shared::flowers::SUZURAN as items::Id;
        cl.inv[0] = Some(Stack::new(flower, 2));
        cl.inv[1] = Some(Stack::new(items::BOWL, 1));
        srv.clients.insert(1, cl);
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1), "il mange la fleur");
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1), "il fume, la fleur reste");
        srv.clients.get_mut(&1).unwrap().sel = 1;
        srv.interact(1, id);
        let stew = srv.clients[&1].inv[1].unwrap();
        assert_eq!(stew.id, items::AYASHI_JIRU);
        let e = shared::ayashi::effect(stew.art).unwrap();
        assert_eq!(e.kind, shared::effects::POISON);
        srv.clients.get_mut(&1).unwrap().inv[1] = Some(Stack::new(items::BOWL, 1));
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.id), Some(items::KINOKO_JIRU), "puis de nouveau un kinoko-jiru");
    }

    /// D9k : la foudre change sa couleur ; le petit prend celle d'un parent.
    #[test]
    fn lightning_and_offspring() {
        let (mut srv, at) = meadow();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KOKE_SHIKA, at, 0.0, 10.0);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().pet.variant, kv::RED);
        srv.lightning(cell(at));
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().pet.variant, kv::BROWN);
        let mut rng = Rng::new(5);
        let mixed: Vec<u8> = (0..400).map(|_| child(kv::RED, kv::BROWN, &mut rng)).collect();
        assert!(mixed.iter().any(|v| *v == kv::RED) && mixed.iter().any(|v| *v == kv::BROWN));
        let same = (0..20_000).filter(|_| child(kv::RED, kv::RED, &mut rng) == kv::BROWN).count();
        assert!((5..60).contains(&same), "une fois sur 1 024 : {same}");
    }
}
