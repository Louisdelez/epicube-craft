//! n° 120 de l'audit Horizon : le tour d'une creature, sans le serveur entier entre les mains.
//!
//! Pendant la boucle des creatures (`tick_mobs`), une creature ne voit les autres qu'a travers ce qui a ete releve
//! avant la boucle (leurs places, leurs corps, la scene des compagnons) : la liste est sortie du serveur. Son tour
//! ne lit plus que le serveur (le monde, les joueurs, les regles), comme chez Horizon (`mob_islands`) : ce qu'il
//! changerait (un bloc, un son, une creature qui nait, un coup sur un joueur) est mis en file, et la file de chaque
//! creature est appliquee apres la boucle, dans l'ordre de la liste. Ses tirages au hasard viennent d'un fil a elle,
//! seme de son numero et du tick (comme `mob_turn_random` chez Horizon) : memes chances, sans attendre les autres.
//!
//! Chaque creature est ainsi son propre ilot : les tours peuvent se partager entre plusieurs fils et donnent le meme
//! resultat qu'un seul fil, quel que soit le nombre de fils.
use crate::Server;
use shared::util::Rng;

/// Un changement du serveur que le tour met en file, applique apres la boucle.
pub(crate) type Plus = Box<dyn FnOnce(&mut Server) + Send>;

pub(crate) struct Tour<'s> {
    pub srv: &'s Server,
    /// Le hasard de ce tour (voir `Tour::rng_of`).
    pub rng: Rng,
    /// Ce que le tour changera dans le serveur, dans l'ordre.
    pub later: Vec<Plus>,
    /// Ce que les tours d'avant de la meme part ont deja change et que ce tour doit voir (voir `Part`).
    pub part: Part,
}

/// Ce que les creatures d'une part ont deja change ce tick, la ou deux voisines peuvent toucher la meme chose : un tas
/// a terre, un coffre, une ruche, l'epaule d'un joueur. Deux creatures assez proches pour cela sont toujours de la
/// meme part (voir `mobs::parts`), et la part passe d'un tour au suivant dans l'ordre de la liste : chacune voit ce
/// qu'ont fait celles d'avant, comme dans la boucle d'un seul fil.
#[derive(Default)]
pub(crate) struct Part {
    /// Ce qui a ete pris aux tas (le numero du tas, combien).
    pub pris: rustc_hash::FxHashMap<u32, u8>,
    /// Les coffres tels que les karakuri les ont laisses.
    pub coffres: rustc_hash::FxHashMap<[i32; 3], Vec<Option<Stack>>>,
    /// Les abeilles rentrees dans chaque ruche.
    pub ruches: rustc_hash::FxHashMap<[i32; 3], usize>,
    /// Les epaules ou un mejiro s'est pose (le joueur, le cote).
    pub epaules: rustc_hash::FxHashSet<(u32, usize)>,
    /// Les blocs deja poses ou otes ce tick : une creature d'apres n'y touche plus (elle ne prend pas deux fois le
    /// meme bloc, ne pose pas sur ce qu'une autre vient de poser).
    pub blocs: rustc_hash::FxHashSet<[i32; 3]>,
}

impl std::ops::Deref for Tour<'_> {
    type Target = Server;
    fn deref(&self) -> &Server {
        self.srv
    }
}

impl<'s> Tour<'s> {
    /// Le hasard du tour de la creature `id` au passage `tour` de la boucle : seme de l'un et de l'autre
    /// (splitmix64), pas tire d'un fil commun.
    pub fn rng_of(id: u32, tour: u64) -> Rng {
        let mut z = ((id as u64) << 32) ^ tour ^ 0x6d6f_625f_7475_726e;
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        Rng::new(z ^ (z >> 31))
    }

    /// Le tour de la creature `id` dans la boucle de ce tick.
    pub fn new(srv: &'s Server, id: u32) -> Tour<'s> {
        Self::with(srv, Self::rng_of(id, srv.tours))
    }

    pub fn with(srv: &'s Server, rng: Rng) -> Tour<'s> {
        Tour { srv, rng, later: Vec::new(), part: Part::default() }
    }

    /// Met en file un changement du serveur.
    pub fn plus(&mut self, f: impl FnOnce(&mut Server) + Send + 'static) {
        self.later.push(Box::new(f));
    }

    /// Ce qui reste du tas `d` a ce tour : ce que les creatures d'avant de la meme part n'ont pas pris.
    pub fn reste(&self, d: &crate::Drop) -> u8 {
        d.stack.n.saturating_sub(self.part.pris.get(&d.id).copied().unwrap_or(0))
    }

    /// Prend `n` objets au tas `id` : le tas s'entame apres la boucle, et disparait s'il est vide.
    pub fn prendre(&mut self, id: u32, n: u8) {
        *self.part.pris.entry(id).or_insert(0) += n;
        self.plus(move |s| {
            if let Some(i) = s.drops.iter().position(|d| d.id == id) {
                let d = &mut s.drops[i];
                d.stack.n = d.stack.n.saturating_sub(n);
                if d.stack.n == 0 {
                    s.drops.remove(i);
                    s.broadcast(shared::proto::ServerMsg::DropRemove { id }, None);
                }
            }
        });
    }

    /// Prend un objet du tas `id` (`stack` : ce qu'il en reste) en le ramassant tout : le reste retombe a cote, un
    /// nouveau tas.
    pub fn ramasser(&mut self, id: u32, pos: Vec3, stack: Stack) {
        self.prendre(id, stack.n);
        if stack.n > 1 {
            self.spawn_drop(pos, Vec3::ZERO, Stack { n: stack.n - 1, ..stack }, 0.5);
        }
    }

    /// Pose un bloc apres la boucle (`World::set`).
    pub fn poser(&mut self, p: [i32; 3], b: shared::blocks::B, m: u8) {
        self.part.blocs.insert(p);
        self.plus(move |s| {
            s.world.set(p, b, m);
        });
    }

    /// Un message a un joueur, apres la boucle (pour garder l'ordre des messages d'un fil a l'autre).
    pub fn info(&mut self, id: u32, text: &str) {
        let text = text.to_string();
        self.plus(move |s| s.info(id, &text));
    }

    /// Ce bloc a-t-il deja ete pose ou ote ce tick, par une creature d'avant de la meme part ?
    pub fn touche(&self, p: [i32; 3]) -> bool {
        self.part.blocs.contains(&p)
    }

    /// Programme la mise a jour d'un bloc apres la boucle (`World::schedule`).
    pub fn programmer(&mut self, p: [i32; 3], b: shared::blocks::B, delay: u64, priority: i8) {
        self.plus(move |s| s.world.schedule(p, b, delay, priority));
    }

    /// Les circuits sont a revoir (un comparateur lit ce qui a change).
    pub fn circuits(&mut self) {
        self.plus(|s| s.world.signal_dirty = true);
    }
}

/// Le serveur, lu par les tours de plusieurs fils a la fois.
#[derive(Clone, Copy)]
pub(crate) struct Partage<'s>(&'s Server);

impl<'s> Partage<'s> {
    /// Le serveur, sans son hote des mods : seul champ qui ne se partage pas entre fils (des `Rc`), il doit etre
    /// sorti (`None`) pendant tout le partage.
    pub fn new(srv: &'s Server) -> Self {
        assert!(srv.mods.is_none(), "l'hote des mods reste sur le fil du serveur");
        Partage(srv)
    }

    pub fn get(self) -> &'s Server {
        self.0
    }
}

// SAFETY : seul l'hote des mods (`Server::mods`, des `Rc` et des `RefCell`) empeche le serveur d'etre `Sync` ; il est
// `None` tant qu'un `Partage` existe (verifie a sa creation, et la boucle des creatures le remet apres), et le serveur
// n'est que lu pendant ce temps.
unsafe impl Sync for Partage<'_> {}
unsafe impl Send for Partage<'_> {}

#[cfg(test)]
impl Server {
    /// Fait un tour hors de la boucle (les tests, une creature appelee seule) : ce qu'il change s'applique aussitot
    /// apres.
    /// Son hasard est tire de celui du serveur.
    pub(crate) fn en_tour<R>(&mut self, id: u32, f: impl FnOnce(&mut Tour) -> R) -> R {
        let seed = (self.rng.next() as u64) << 32 | self.rng.next() as u64 ^ id as u64;
        let (r, later) = {
            let mut t = Tour::with(self, Rng::new(seed));
            let r = f(&mut t);
            (r, t.later)
        };
        for p in later {
            p(self);
        }
        r
    }
}

/// Les changements du serveur qu'un tour met en file : memes noms, memes arguments que ceux du serveur, appliques
/// apres la boucle dans l'ordre de la liste. Les sons et messages aussi, pour garder leur ordre d'un fil a l'autre.
macro_rules! en_file {
    ($($name:ident($($arg:ident: $ty:ty),*);)*) => {
        impl Tour<'_> {
            $(
                #[allow(dead_code)]
                pub(crate) fn $name(&mut self, $($arg: $ty),*) {
                    self.plus(move |s| { s.$name($($arg),*); });
                }
            )*
        }
    };
}

use crate::sasayaki::Who;
use glam::DVec3 as Vec3;
use shared::blocks::B;
use shared::effects as fx;
use shared::proto::ServerMsg;
use shared::items::Stack;

en_file! {
    break_block(pos: [i32; 3], harvest: bool);
    compost_to(pos: [i32; 3], level: u8);
    compost_vide(p: [i32; 3], n: u8);
    drop_at_block(p: [i32; 3], stack: Stack);
    give_effect(id: u32, e: fx::Effect);
    mob_take_effect(id: u32, e: fx::Effect);
    ring_bell(p: [i32; 3]);
    spawn_drop(pos: Vec3, vel: Vec3, stack: Stack, delay: f64);
    spawn_mob(kind: shared::mobs::Espece, pos: Vec3, age: f64, hp: f64);
    spawn_xp(at: Vec3, xp: u32);
    step_on_eggs(p: [i32; 3], fall: bool, player: bool);
    step_on_sasayaki(under: [i32; 3], who: Who);
    toggle_door(pos: [i32; 3], b: B, m: u8);
    vibrate(at: Vec3, freq: u8, who: Option<Who>);
    sound(pos: [i32; 3], kind: u8, pitch: u8);
    broadcast(msg: ServerMsg, except: Option<u32>);
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::items;
    use shared::mobs as mk;

    /// Un pays de 9 x 9 chunks et plus de trois cents creatures de toutes sortes, avec ce qu'il faut a terre pour
    /// qu'elles se disputent les memes objets.
    fn pays() -> Server {
        let mut srv = Server::new(7, None);
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.ensure((dx, dz));
            }
        }
        let kinds = [mk::COW, mk::PIG, mk::SHEEP, mk::CHICKEN, mk::ZOMBIE, mk::SKELETON, mk::SHADE, mk::VILLAGER, mk::BEE, mk::OKAMI, mk::KARAKURI, mk::USAGI, mk::PANDA, mk::KITSUNE, mk::KESARAN];
        let mut rng = Rng::new(3);
        let mut n = 0;
        while n < 330 {
            let (x, z) = (-56 + rng.range(0, 112), -56 + rng.range(0, 112));
            let Some(top) = srv.top_solid(x, z) else { continue };
            let at = Vec3::new(x as f64 + 0.5, top as f64 + 1.0, z as f64 + 0.5);
            let kind = kinds[n % kinds.len()];
            srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
            if n % 3 == 0 {
                let item = [items::GOLD_INGOT, items::KOKEMOMO_MI, shared::blocks::BAMBOO as shared::items::Id, items::IRON_INGOT][n % 4];
                srv.spawn_drop(at + Vec3::X * 0.6, Vec3::ZERO, Stack::new(item, 3), 0.0);
            }
            n += 1;
        }
        srv.world.updates.clear();
        srv
    }

    /// Ce que la boucle a laisse : chaque creature, chaque objet a terre, chaque bloc change.
    fn empreinte(srv: &Server) -> String {
        let mut out = String::new();
        for m in &srv.mobs {
            out += &format!("{} {} {:?} {:?} {} {} {} {:?} {:?}\n", m.id, m.kind, m.pos.to_array(), m.vel.to_array(), m.hp, m.yaw, m.dead, m.hand.map(|s| (s.id, s.n)), m.target);
        }
        for d in &srv.drops {
            out += &format!("tas {} {:?} {} {}\n", d.id, d.pos.to_array(), d.stack.id, d.stack.n);
        }
        let mut changed: Vec<_> = srv.world.updates.iter().map(|p| (*p, srv.world.get(*p))).collect();
        changed.sort_by_key(|x| x.0);
        out += &format!("blocs {changed:?}\nsuivant {}\n", srv.next_drop);
        out
    }

    #[test]
    fn le_tick_partage_donne_le_resultat_d_un_seul_fil() {
        let run = |shared: bool| {
            crate::partage::regler(if shared { crate::partage::OUI } else { crate::partage::NON });
            let mut srv = pays();
            assert!(srv.mobs.len() >= 300);
            for _ in 0..100 {
                srv.tick_mobs();
            }
            empreinte(&srv)
        };
        let one = run(false);
        let many = run(true);
        crate::partage::regler(crate::partage::NON);
        assert_eq!(one.lines().count(), many.lines().count());
        for (a, b) in one.lines().zip(many.lines()) {
            assert_eq!(a, b, "un fil, puis plusieurs");
        }
    }

    #[test]
    fn le_hasard_d_un_tour_ne_depend_que_de_la_creature_et_du_tick() {
        let (mut a, mut b) = (Tour::rng_of(12, 400), Tour::rng_of(12, 400));
        assert_eq!(a.d(), b.d());
        let mut c = Tour::rng_of(13, 400);
        let mut d = Tour::rng_of(12, 401);
        let x = Tour::rng_of(12, 400).d();
        assert!(c.d() != x && d.d() != x);
    }
}
