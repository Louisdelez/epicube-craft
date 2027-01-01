//! Les creatures de la mer : l'ika et la hotaru-ika (le calmar et le calmar luisant de Minecraft 26.3 : Squid,
//! GlowSquid, SquidRandomMovementGoal, SquidFleeGoal, WaterAnimal.handleAirSupply) :
//! - l'ika nage au hasard : il tire une direction une fois sur cinquante par tick (et des qu'il n'en a pas, ou
//!   qu'il rentre dans l'eau), a 0,2 bloc par tick au plus, un peu vers le haut ou vers le bas ; il avance par
//!   a-coups, au rythme de ses bras : la poussee a la fin de leur battement, puis l'elan s'eteint (0,9 par tick) ;
//!   loin de tout joueur depuis cinq secondes, il se laisse flotter ;
//! - frappe, il crache son encre et fuit son agresseur s'il est a moins de dix blocs : 3 blocs par seconde (moins
//!   au-dela de cinq blocs) ;
//! - hors de l'eau, il tombe et se tord sans avancer ; il tient 300 ticks, puis perd 2 points par seconde ;
//! - la hotaru-ika luit, sauf pendant cent ticks apres un coup ;
//! - mort, l'ika laisse 1 a 3 poches d'encre sumi, la hotaru-ika 1 a 3 encres qui luisent (un de plus par niveau
//!   de Butin) ; comme un animal, 1 a 3 points d'experience.
//!
//! Et les poissons (AbstractFish, AbstractSchoolingFish, Cod, Salmon, Pufferfish) :
//! - ils nagent vers un point d'eau tire a 10 blocs alentour et 7 de haut (une chance sur quarante par tick quand
//!   ils n'ont nulle part ou aller), a 1,4 bloc par seconde (0,007 bloc par tick de poussee, 0,9 d'elan) ; sans
//!   but, ils coulent doucement ;
//! - le saba et le sake vont en bancs (neuf saba, sept sake au plus) : toutes les dix secondes environ, un poisson
//!   seul cherche a 8 blocs un banc qui a de la place, ou en fonde un, et recrute ceux qui sont seuls ; il suit son
//!   chef tant qu'il est a 11 blocs ;
//! - ils fuient les joueurs a 8 blocs (1,6 fois leur pas, 1,4 a moins de 7) ; pas le fugu ;
//! - hors de l'eau, ils fretillent : un bond de 0,4 bloc par tick a chaque fois qu'ils touchent le sol ; comme le
//!   calmar, ils tiennent 300 ticks puis perdent 2 points par seconde ;
//! - le fugu se gonfle quand un joueur (en survie ou en aventure) ou une creature de la terre passe a 2 blocs : a
//!   demi d'un coup, tout a fait apres 40 ticks ; seul, il se degonfle a demi apres 60 ticks, tout a fait apres
//!   100 ; gonfle, il pique qui le touche : 1 point de plus que son gonflement, et le poison 3 s par cran ;
//! - morts, 1 saba cru, 1 sake cru ou 1 fugu (grilles s'ils brulaient), une fois sur vingt une poudre d'os ; 1 a
//!   3 points d'experience ; le seau d'eau les prend vivants, et le seau les relache avec son eau ; ils ne s'en
//!   vont plus.
use super::*;
use std::f64::consts::{PI, TAU};

/// L'air d'une creature de l'eau, en ticks (WaterAnimal.getMaxAirSupply).
pub const MAX_AIR: i32 = 300;
/// Les ticks sans luire d'une hotaru-ika frappee (GlowSquid.setDarkTicks).
pub const DARK_TICKS: i32 = 100;
/// La distance a laquelle l'ika fuit encore son agresseur (SquidFleeGoal : 10 blocs).
const FLEE_RANGE: f64 = 10.0;
/// L'etat visible d'une hotaru-ika qui ne luit pas.
pub const DARK: i16 = 1;
/// Les bruits des poissons (`sound::FISH`) : il fretille, se gonfle, se degonfle, est pris au seau.
pub const FLOP: u8 = 0;
pub const PUFF_UP: u8 = 1;
pub const PUFF_DOWN: u8 = 2;
pub const BUCKETED: u8 = 3;

/// Ce qui fait nager un calmar.
#[derive(Clone, Debug)]
pub(crate) struct Swim {
    /// La nage voulue, en blocs par tick (le vecteur de SquidRandomMovementGoal).
    want: Vec3,
    /// La phase de ses bras (tentacleMovement), en radians, et ce qu'elle gagne par tick.
    phase: f64,
    rate: f64,
    /// L'elan : 1 a la fin de la poussee, il s'eteint ensuite.
    speed: f64,
    /// L'air qu'il lui reste hors de l'eau (ticks), jusqu'a -20.
    air: i32,
    /// Les ticks sans luire d'une hotaru-ika.
    pub(crate) dark: i32,
    /// Ses PV au tick precedent : un coup se lit a leur baisse.
    seen_hp: f64,
    /// Dans l'eau au tick precedent.
    was_wet: bool,
    /// Ce que les joueurs voient : eteinte ou non.
    shown_dark: bool,
    /// Le poisson : le chef de son banc, ou il nage, son prochain essai de banc.
    pub(crate) leader: Option<u32>,
    goal: Option<Vec3>,
    school_cd: i32,
    /// Le fugu : son gonflement (0 a 2), et depuis quand il gonfle ou degonfle.
    pub(crate) puff: u8,
    inflate: i32,
    deflate: i32,
    /// L'etat de poisson montre aux joueurs (-1 : rien encore).
    shown: i16,
    /// La robe d'un nettaigyo (voir `shared::nettaigyo`).
    pub(crate) robe: u16,
}
crate::coutures::suit!(Swim: want, goal);

impl Default for Swim {
    fn default() -> Self {
        Swim {
            want: Vec3::ZERO,
            phase: 0.0,
            rate: 0.15,
            speed: 0.0,
            air: MAX_AIR,
            dark: 0,
            seen_hp: -1.0,
            was_wet: false,
            shown_dark: false,
            leader: None,
            goal: None,
            school_cd: 20,
            puff: 0,
            inflate: 0,
            deflate: 0,
            shown: -1,
            robe: 0,
        }
    }
}

impl Swim {
    /// La nage d'une creature qui nait, avec la robe d'un nettaigyo.
    pub(crate) fn with_robe(robe: u16) -> Self {
        Swim { robe, ..Default::default() }
    }
}

/// Une case d'eau.
fn water(world: &World, p: Vec3) -> bool {
    world.get(cell(p)).is_some_and(|(b, _)| b == WATER)
}

/// L'etat visible d'un poisson : la taille du sake (1 petit, 2 moyen, 3 grand), le gonflement du fugu.
fn fish_state(m: &Mob) -> Option<i16> {
    match m.kind {
        mk::SAKE => Some(m.pet.variant.min(2) as i16 + 1),
        mk::FUGU => Some(m.swim.puff as i16),
        mk::NETTAIGYO => Some(m.swim.robe as i16),
        _ => None,
    }
}

/// Le sake nait petit (6 sur 19), moyen (10 sur 19) ou grand (3 sur 19) ; il le reste.
pub(crate) fn salmon_size(rng: &mut Rng) -> u8 {
    match rng.range(0, 19) {
        0..=5 => 0,
        6..=15 => 1,
        _ => 2,
    }
}

/// L'etat visible d'une hotaru-ika, quand il change : eteinte (`DARK`) ou luisante (0) ; d'un poisson, sa taille
/// ou son gonflement.
pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if let Some(st) = fish_state(m) {
        return (st != m.swim.shown).then(|| {
            m.swim.shown = st;
            st
        });
    }
    if m.kind != mk::HOTARU_IKA {
        return None;
    }
    let dark = m.swim.dark > 0;
    (dark != m.swim.shown_dark).then(|| {
        m.swim.shown_dark = dark;
        if dark {
            DARK
        } else {
            0
        }
    })
}

/// L'etat visible d'une hotaru-ika ou d'un poisson pour un nouveau venu.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    fish_state(m).or_else(|| (m.kind == mk::HOTARU_IKA && m.swim.shown_dark).then_some(DARK))
}

/// Ce que les poissons savent les uns des autres, au debut du tick : (id, genre, position, chef).
pub(super) type Shoal = Vec<(u32, shared::mobs::Espece, Vec3, Option<u32>)>;

pub(super) fn shoal(mobs: &[Mob]) -> Shoal {
    mobs.iter().filter(|m| mk::is_fish(m.kind) && m.hp > 0.0).map(|m| (m.id, m.kind, m.pos, m.swim.leader)).collect()
}

/// Le butin d'un poisson : lui-meme, grille s'il brulait, et une fois sur vingt une poudre d'os.
pub(super) fn fish_loot(kind: shared::mobs::Espece, burning: bool, rng: &mut Rng) -> Vec<Stack> {
    let body = match (kind, burning) {
        (mk::SABA, false) => items::RAW_FISH,
        (mk::SABA, true) => items::COOKED_SABA,
        (mk::SAKE, false) => items::RAW_SAKE,
        (mk::SAKE, true) => items::COOKED_FISH,
        (mk::NETTAIGYO, _) => items::NETTAIGYO,
        _ => items::FUGU,
    };
    if kind == mk::OTAMA {
        return vec![];
    }
    let mut list = vec![Stack::new(body, 1)];
    if rng.range(0, 20) == 0 {
        list.push(Stack::new(items::FERTILIZER, 1));
    }
    list
}

impl Server {
    /// Le seau d'eau sur un poisson vivant : il le prend dans le seau (Bucketable.bucketMobPickup) ; en creatif, le
    /// seau d'eau reste en main et le seau de poisson s'ajoute au sac.
    pub(crate) fn fish_bucket_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.inv[c.sel].map(|s| s.id) != Some(items::WATER_BUCKET) || c.dead {
            return false;
        }
        let eye = c.eye();
        let creative = c.mode == shared::rules::CREATIVE;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.hp > 0.0 && !m.dead) else { return false };
        // Les poissons d'un pays n'ont pas de seau : ils se pechent.
        let Some(bucket) = items::bucket_of(m.kind).filter(|_| !shared::usa::faune::propre(m.skin)) else { return false };
        if eye.distance(m.pos) > 6.0 {
            return false;
        }
        let art = match m.kind {
            mk::SAKE => m.pet.variant.min(2) as u64 + 1,
            // L'otamajakushi garde son age (en secondes avant de grandir).
            mk::OTAMA => (-m.age).max(0.0).ceil() as u64 + 1,
            mk::NETTAIGYO => m.swim.robe as u64 + 1,
            mk::OSANSHOUO => super::osanshouo::bucket_art(m),
            _ => 0,
        };
        let pos = m.pos;
        let caught = m.kind;
        let filled = Stack { art, ..Stack::new(bucket, 1) };
        self.mobs.retain(|m| m.id != mob_id);
        self.broadcast(ServerMsg::MobRemove { id: mob_id }, None);
        if let Some(c) = self.clients.get_mut(&id) {
            if creative {
                if !c.inv.iter().flatten().any(|s| *s == filled) {
                    let _ = items::add_to(&mut c.inv, filled);
                }
            } else {
                c.inv[c.sel] = Some(filled);
            }
            c.inv_dirty = true;
        }
        self.sound(cell(pos), shared::proto::sound::FISH, BUCKETED);
        // L'emaki : un poisson au seau (tactical_fishing), un otama, un osanshouo.
        use shared::emaki::ev;
        self.emaki_event(id, match caught {
            mk::OTAMA => ev::TADPOLE_BUCKET,
            mk::OSANSHOUO => ev::BUCKET_AXOLOTL,
            _ => ev::BUCKET_FISH,
        });
        true
    }

    /// Le poisson qu'un seau relache en `cell` : il ne s'en ira plus.
    pub(crate) fn release_fish(&mut self, bucket: Stack, at: [i32; 3]) {
        let Some(kind) = items::fish_bucket(bucket.id) else { return };
        let id = self.next_drop;
        let age = if kind == mk::OTAMA { -(if bucket.art == 0 { mk::BABY_TIME } else { (bucket.art - 1) as f64 }).max(1.0) } else { 0.0 };
        self.spawn_mob(kind, Vec3::new(at[0] as f64 + 0.5, at[1] as f64 + 0.1, at[2] as f64 + 0.5), age, mk::max_hp(kind));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.kept = true;
            // L'osanshouo garde sa robe, son age et sa vie ; un seau pris en creatif, une robe commune au hasard.
            if kind == mk::OSANSHOUO {
                match super::osanshouo::from_bucket(bucket.art) {
                    Some((robe, age, hp)) => {
                        m.pet.variant = robe;
                        m.age = age;
                        m.hp = hp;
                    }
                    None => m.pet.variant = self.rng.range(0, mk::osanshouo::COMMON as i32) as u8,
                }
            }
            if kind == mk::SAKE {
                m.pet.variant = if bucket.art == 0 { 1 } else { (bucket.art - 1).min(2) as u8 };
            }
            // Un seau sans robe (pris en creatif) donne une robe commune au hasard.
            if kind == mk::NETTAIGYO {
                m.swim.robe = if bucket.art == 0 { shared::nettaigyo::common(self.rng.range(0, 22) as usize) } else { (bucket.art - 1) as u16 & 0x0FFF };
            }
        }
    }

    /// Vitrine (EPICUBE_DEMO=mer) : un bassin creuse devant le joueur, deux ika et deux hotaru-ika dedans.
    pub(crate) fn demo_mer(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pool = x.abs() <= 5 && (3..=10).contains(&z);
                for dy in -7..30 {
                    let b = if dy >= 0 {
                        AIR
                    } else if pool && dy >= -5 {
                        WATER
                    } else {
                        STONE
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (kind, x, z) in [(mk::IKA, -2.0, 6.0), (mk::IKA, 2.5, 8.5), (mk::HOTARU_IKA, 0.5, 5.0), (mk::HOTARU_IKA, -3.0, 8.5)] {
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64 - 3.5, o[2] as f64 + z), 0.0, 10.0);
        }
        // Et des poissons : un banc de saba, deux sake, un fugu.
        for (kind, x, z) in [(mk::SABA, 3.0, 5.0), (mk::SABA, 3.5, 5.5), (mk::SABA, 2.5, 5.8), (mk::SAKE, -3.5, 4.5), (mk::SAKE, -1.0, 9.0), (mk::FUGU, 1.5, 4.0)] {
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64 - 2.0, o[2] as f64 + z), 0.0, 3.0);
        }
        // Un banc de nettaigyo, une meme robe.
        let robe = shared::nettaigyo::common(5);
        for (x, z) in [(-1.0, 6.0), (-0.5, 6.5), (0.0, 6.2), (-1.4, 6.8)] {
            self.spawn_mob(mk::NETTAIGYO, Vec3::new(o[0] as f64 + x, o[1] as f64 - 2.5, o[2] as f64 + z), 0.0, 3.0);
            if let Some(m) = self.mobs.last_mut() {
                m.swim.robe = robe;
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un bassin d'eau de 9 x 9, profond de cinq, sous la mer : fond et bords de pierre.
    pub(crate) fn pool(srv: &mut Server) -> Vec3 {
        let sea = shared::chunk::SEA;
        srv.world.ensure((0, 0));
        for y in sea - 7..=sea + 40 {
            for z in 0..16 {
                for x in 0..16 {
                    let inside = (4..=12).contains(&x) && (4..=12).contains(&z) && y > sea - 7 && y <= sea;
                    let b = if inside { WATER } else if y > sea { AIR } else { STONE };
                    srv.world.set([x, y, z], b, 0);
                }
            }
        }
        Vec3::new(8.5, (sea - 4) as f64, 8.5)
    }

    fn ika(srv: &Server) -> &Mob {
        srv.mobs.iter().find(|m| mk::aquatic(m.kind)).unwrap()
    }

    /// D9a : l'ika nage dans son bassin sans en sortir ; frappe, il crache son encre et fuit ; a l'air, il tient
    /// 300 ticks puis perd 2 points par seconde, et laisse son encre ; la hotaru-ika s'eteint cent ticks.
    #[test]
    fn the_squid_swims_flees_and_chokes_on_air() {
        let mut srv = Server::new(7, None);
        let at = pool(&mut srv);
        srv.spawn_mob(mk::IKA, at, 0.0, 10.0);
        let mut moved = 0.0;
        let mut last = at;
        for _ in 0..400 {
            srv.tick_mobs();
            let p = ika(&srv).pos;
            moved += p.distance(last);
            last = p;
            assert!(water(&srv.world, p + Vec3::Y * 0.4), "il reste dans l'eau : {p:?}");
        }
        assert!(moved > 4.0, "il nage : {moved}");
        assert_eq!(ika(&srv).hp, 10.0);
        // Un joueur dans l'eau le frappe : l'encre, puis la fuite.
        let (tx, rx) = mpsc::channel();
        let p = ika(&srv).pos;
        let mut cl = Client::new(tx, [p.x - 1.5, p.y, p.z]);
        cl.ready = true;
        cl.last_hit -= std::time::Duration::from_secs(2);
        srv.clients.insert(1, cl);
        let id = ika(&srv).id;
        srv.attack(1, id);
        assert!(ika(&srv).hp < 10.0);
        srv.tick_mobs();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::INK, pitch: 0, .. })));
        let me = Vec3::from(srv.clients[&1].pos);
        let d0 = ika(&srv).pos.distance(me);
        for _ in 0..30 {
            srv.tick_mobs();
        }
        assert!(ika(&srv).pos.distance(me) > d0 + 0.5, "il fuit");
        // Pose au sec : 300 ticks d'air, puis 2 points par seconde.
        srv.clients.clear();
        let hp = ika(&srv).hp;
        let dry = Vec3::new(8.5, (shared::chunk::SEA + 1) as f64, 1.5);
        srv.mobs.iter_mut().for_each(|m| m.pos = dry);
        for _ in 0..315 {
            srv.tick_mobs();
        }
        assert_eq!(ika(&srv).hp, hp, "il tient sur son air");
        for _ in 0..10 {
            srv.tick_mobs();
        }
        assert_eq!(ika(&srv).hp, hp - 2.0);
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| !mk::aquatic(m.kind)), "il meurt a l'air");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::INK_SAC));
        // La hotaru-ika s'eteint quand on la frappe, puis se rallume.
        srv.spawn_mob(mk::HOTARU_IKA, at, 0.0, 10.0);
        srv.tick_mobs();
        srv.mobs.iter_mut().for_each(|m| m.hp -= 1.0);
        srv.tick_mobs();
        assert_eq!(shown_state(ika(&srv)), Some(DARK));
        for _ in 0..DARK_TICKS {
            srv.tick_mobs();
        }
        assert_eq!(shown_state(ika(&srv)), None);
    }

    fn fish<'a>(srv: &'a Server, kind: shared::mobs::Espece) -> Vec<&'a Mob> {
        srv.mobs.iter().filter(|m| m.kind == kind).collect()
    }

    fn player(srv: &mut Server, at: Vec3) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        srv.clients.insert(1, cl);
        rx
    }

    /// D9b : les saba nagent dans l'eau, en banc, et fuient le joueur ; au sec, ils fretillent puis meurent et
    /// laissent un saba cru ; tues en brulant, un saba grille.
    #[test]
    fn fish_school_flee_and_flop() {
        let mut srv = Server::new(7, None);
        let at = pool(&mut srv);
        for k in 0..5 {
            srv.spawn_mob(mk::SABA, at + Vec3::new(k as f64 * 0.6 - 1.2, 0.0, 0.0), 0.0, 3.0);
        }
        for _ in 0..500 {
            srv.tick_mobs();
            assert!(fish(&srv, mk::SABA).iter().all(|m| water(&srv.world, m.pos + Vec3::Y * 0.15)), "ils restent dans l'eau");
        }
        let chiefs: HashSet<u32> = fish(&srv, mk::SABA).iter().filter_map(|m| m.swim.leader).collect();
        let led = fish(&srv, mk::SABA).iter().filter(|m| m.swim.leader.is_some()).count();
        assert!(led >= 3 && chiefs.len() == 1, "un banc : {led} suiveurs, {} chefs", chiefs.len());
        // Un joueur plonge au milieu : ils s'ecartent.
        let center = fish(&srv, mk::SABA).iter().map(|m| m.pos).sum::<Vec3>() / 5.0;
        let _rx = player(&mut srv, center);
        for _ in 0..60 {
            srv.tick_mobs();
        }
        let gap = fish(&srv, mk::SABA).iter().map(|m| m.pos.distance(center)).sum::<f64>() / 5.0;
        assert!(gap > 2.5, "ils fuient : {gap}");
        // Au sec : ils fretillent, tiennent 15 s, puis meurent ; l'un d'eux brulait.
        srv.clients.clear();
        // Un creux de pierre au sec, d'ou ils ne sautent pas jusqu'a l'eau.
        let sea = shared::chunk::SEA;
        for (x, z) in [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (0, 2), (1, 2), (2, 2)] {
            for y in 1..=3 {
                srv.world.set([x, sea + y, z], STONE, 0);
            }
        }
        let dry = Vec3::new(1.5, (sea + 1) as f64, 1.5);
        srv.mobs.iter_mut().for_each(|m| m.pos = dry);
        srv.mobs[0].fire = 2000;
        let mut hops = 0;
        for _ in 0..315 {
            srv.tick_mobs();
            hops += srv.mobs.iter().filter(|m| m.vel.y > 1.0).count();
        }
        assert!(hops > 10, "ils fretillent");
        assert!(fish(&srv, mk::SABA).len() >= 4, "ils tiennent sur leur air");
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert!(fish(&srv, mk::SABA).is_empty());
        let caught = |id| srv.drops.iter().filter(|d| d.stack.id == id).map(|d| d.stack.n as u32).sum::<u32>();
        assert!(caught(items::RAW_FISH) >= 1 && caught(items::RAW_FISH) + caught(items::COOKED_SABA) == 5);
    }

    /// D9b : le fugu se gonfle a l'approche (a demi, puis tout a fait apres 40 ticks), pique qui le touche et
    /// l'empoisonne, puis se degonfle seul (60, puis 100 ticks).
    #[test]
    fn the_fugu_puffs_and_stings() {
        let mut srv = Server::new(7, None);
        let at = pool(&mut srv);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.spawn_mob(mk::FUGU, at, 0.0, 3.0);
        srv.tick_mobs();
        assert_eq!(fish(&srv, mk::FUGU)[0].swim.puff, 0);
        let p = fish(&srv, mk::FUGU)[0].pos;
        let _rx = player(&mut srv, p + Vec3::new(1.5, 0.0, 0.0));
        srv.tick_mobs();
        assert_eq!(fish(&srv, mk::FUGU)[0].swim.puff, 1);
        for _ in 0..41 {
            srv.tick_mobs();
        }
        assert_eq!(fish(&srv, mk::FUGU)[0].swim.puff, 2);
        assert_eq!(shown_state(fish(&srv, mk::FUGU)[0]), Some(2));
        // Au contact : il pique, et le poison suit.
        let p = fish(&srv, mk::FUGU)[0].pos;
        srv.clients.get_mut(&1).unwrap().pos = p.to_array();
        let hp = srv.clients[&1].hp;
        srv.tick_mobs();
        assert!(srv.clients[&1].hp < hp);
        assert!(srv.clients[&1].effects.has(shared::effects::POISON));
        // Seul : a demi apres 60 ticks, degonfle apres 100 de plus.
        srv.clients.clear();
        for _ in 0..62 {
            srv.tick_mobs();
        }
        assert_eq!(fish(&srv, mk::FUGU)[0].swim.puff, 1);
        for _ in 0..41 {
            srv.tick_mobs();
        }
        assert_eq!(fish(&srv, mk::FUGU)[0].swim.puff, 0);
    }

    /// D9b : le seau d'eau prend un sake vivant, avec sa taille ; le seau le relache avec son eau, et il reste.
    #[test]
    fn a_bucket_takes_and_releases_a_fish() {
        let mut srv = Server::new(7, None);
        let at = pool(&mut srv);
        srv.spawn_mob(mk::SAKE, at, 0.0, 3.0);
        srv.mobs[0].pet.variant = 2;
        let _rx = player(&mut srv, at + Vec3::new(2.0, 0.0, 0.0));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        let id = srv.mobs[0].id;
        srv.interact(1, id);
        assert!(srv.mobs.is_empty());
        let st = srv.clients[&1].inv[0].unwrap();
        assert_eq!((st.id, st.art), (items::SAKE_BUCKET, 3));
        // Relache sur le bord, au sec : de l'eau, le sake grand, et le seau vide.
        let sea = shared::chunk::SEA;
        srv.clients.get_mut(&1).unwrap().pos = [8.5, (sea + 1) as f64, 1.5];
        srv.use_item(1, Some(([8, sea, 2], [8, sea + 1, 2])));
        srv.run_updates(40);
        let h = srv.world.profondeur([8, sea + 1, 2]);
        assert!((h - 0.01).abs() < 0.008, "ses dix litres d'eau : {h}");
        assert_eq!(srv.clients[&1].inv[0].map(|s| (s.id, s.art)), Some((items::BUCKET, 0)));
        let m = &srv.mobs[0];
        assert!(m.kind == mk::SAKE && m.pet.variant == 2 && m.pet.kept);
        // Un poisson relache ne s'en va pas, meme loin de tout joueur.
        srv.clients.get_mut(&1).unwrap().pos = [500.0, sea as f64, 500.0];
        srv.tick_mobs();
        assert_eq!(srv.mobs.len(), 1);
    }

    /// D9c : un banc de nettaigyo nait d'une meme robe ; le seau la garde et la rend.
    #[test]
    fn tropical_fish_keep_their_robe() {
        let mut srv = Server::new(7, None);
        let at = pool(&mut srv);
        srv.spawn_mob(mk::NETTAIGYO, at, 0.0, 3.0);
        let robe = shared::nettaigyo::pack(1, 3, shared::dyes::PURPLE, shared::dyes::YELLOW);
        srv.mobs[0].swim.robe = robe;
        srv.tick_mobs();
        assert_eq!(shown_state(&srv.mobs[0]), Some(robe as i16));
        let _rx = player(&mut srv, at + Vec3::new(2.0, 0.0, 0.0));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        let id = srv.mobs[0].id;
        srv.interact(1, id);
        let st = srv.clients[&1].inv[0].unwrap();
        assert_eq!((st.id, st.art), (items::NETTAIGYO_BUCKET, robe as u64 + 1));
        srv.release_fish(st, [8, shared::chunk::SEA - 2, 8]);
        assert_eq!(srv.mobs[0].swim.robe, robe);
        // Sauve puis relu.
        let saved = srv.mob_saves();
        srv.mobs.clear();
        srv.restore_mob(saved[0].clone());
        assert_eq!((srv.mobs[0].swim.robe, srv.mobs[0].pet.kept), (robe, true));
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de calmar : ses bras, sa nage ou sa fuite dans l'eau, sa chute et son etouffement dehors.
    pub(super) fn squid_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let k = if m.age < 0.0 { 0.5 } else { 1.0 };
        let wet = water(&self.srv.world, m.pos + Vec3::Y * (h * k * 0.5));
        let s = &mut m.swim;
        if s.seen_hp < 0.0 {
            s.seen_hp = m.hp;
        }
        // Frappe : l'encre, la lueur eteinte, la fuite (le coup a deja note d'ou il venait).
        if m.hp < s.seen_hp {
            s.dark = DARK_TICKS;
            if m.slayer.is_some() {
                let glow = (m.kind == mk::HOTARU_IKA) as u8;
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos + Vec3::Y * 0.4), kind: shared::proto::sound::INK, pitch: glow }));
                m.panic = 5.0;
            }
        }
        s.dark = (s.dark - 1).max(0);
        // Les bras battent : un nouveau rythme une fois sur dix, a chaque tour.
        s.phase += s.rate;
        if s.phase > TAU {
            s.phase -= TAU;
            if self.rng.range(0, 10) == 0 {
                s.rate = 1.0 / (self.rng.d() + 1.0) * 0.2;
            }
        }
        m.panic = (m.panic - DT).max(0.0);
        if wet {
            s.air = MAX_AIR;
            if s.phase < PI {
                if s.phase / PI > 0.75 {
                    s.speed = 1.0;
                }
            } else {
                s.speed *= 0.9;
            }
            // L'agresseur, la ou il est (ou d'ou il a frappe), s'il est encore a moins de dix blocs.
            let from = m.slayer.and_then(|(who, _)| players.iter().find(|p| p.0 == who).map(|p| p.1)).unwrap_or(m.flee_from);
            let gap = m.pos - from;
            if m.panic > 0.0 && gap.length() < FLEE_RANGE {
                let d = gap.length();
                let mut away = gap.normalize_or_zero();
                let pace = 3.0 - ((d - 5.0) / 5.0).max(0.0);
                if pace > 0.0 {
                    away *= pace;
                }
                s.want = away / 20.0;
            } else if m.quiet > 100 {
                s.want = Vec3::ZERO;
            } else if self.rng.range(0, 50) == 0 || !s.was_wet || s.want == Vec3::ZERO {
                let a = self.rng.d() * TAU;
                s.want = Vec3::new(a.cos() * 0.2, -0.1 + self.rng.d() * 0.2, a.sin() * 0.2);
            }
            m.vel = s.want * s.speed * 20.0;
            if s.want.x.abs() + s.want.z.abs() > 1e-6 {
                let goal = s.want.x.atan2(s.want.z);
                let turn = (goal - m.yaw + PI).rem_euclid(TAU) - PI;
                m.yaw += turn * 0.1;
            }
        } else {
            // Dehors : il tombe, sans avancer.
            m.vel = Vec3::new(0.0, m.vel.y - shared::physics::G * DT, 0.0);
            s.air -= 1;
            if s.air <= -20 {
                s.air = 0;
                m.hp -= 2.0;
                s.dark = DARK_TICKS;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        s.was_wet = wet;
        s.seen_hp = m.hp;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw * k, h * k, 0.0, DT);
        m.on_ground = r.on_ground;
    }

    /// Un tick de poisson : sa nage, son banc, sa fuite ; dehors, il fretille et etouffe ; le fugu se gonfle et pique.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fish_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], shoal: &Shoal, bodies: &[(shared::mobs::Espece, Vec3)], scene: &compagnons::Scene, acts: &mut Vec<Act>) {
        let state = fish_state(m).unwrap_or(0);
        let k = mk::fish_scale(m.kind, state);
        let (hw, h) = m.dims();
        let (hw, h) = (hw * k, h * k);
        let center = m.pos + Vec3::Y * (h * 0.5);
        let wet = water(&self.srv.world, center);
        let mut v = m.vel / 20.0;
        if m.kind == mk::FUGU {
            self.puff_step(m, players, bodies, scene, hw, h, acts);
        }
        if wet {
            m.swim.air = MAX_AIR;
            // Le chef : encore la, et a 11 blocs au plus.
            if let Some(l) = m.swim.leader {
                if !shoal.iter().any(|f| f.0 == l && f.2.distance(m.pos) <= 11.0) {
                    m.swim.leader = None;
                }
            }
            if let Some(max) = mk::school(m.kind) {
                self.join_school(m, shoal, max, acts);
            }
            // Ou aller, et a quel pas.
            let threat = !matches!(m.kind, mk::FUGU | mk::OTAMA);
            let threat = threat.then(|| players.iter().map(|p| (p.1, p.1.distance(m.pos))).filter(|p| p.1 < 8.0).min_by(|a, b| a.1.total_cmp(&b.1))).flatten();
            let leader = m.swim.leader.and_then(|l| shoal.iter().find(|f| f.0 == l)).map(|f| f.2);
            let mut aim: Option<(Vec3, f64)> = None;
            // L'otamajakushi suit le mochi tenu a 10 blocs.
            let tempt = (m.kind == mk::OTAMA).then(|| players.iter().filter(|p| !p.3 && p.2 == Some(items::MOCHI) && p.1.distance(m.pos) < 10.0).map(|p| p.1).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)))).flatten();
            if let Some(p) = tempt {
                m.swim.goal = None;
                if p.distance(m.pos) > 1.5 {
                    aim = Some(((p - m.pos).normalize_or_zero(), 1.0));
                }
            } else if let Some((p, d)) = threat {
                m.swim.goal = None;
                aim = Some(((m.pos - p).normalize_or_zero(), if d < 7.0 { 1.4 } else { 1.6 }));
            } else if let Some(l) = leader {
                m.swim.goal = None;
                if l.distance(m.pos) > 1.5 {
                    aim = Some(((l - m.pos).normalize_or_zero(), 1.0));
                }
            } else {
                if m.swim.goal.is_some_and(|g| g.distance(m.pos) < 1.0) {
                    m.swim.goal = None;
                }
                if m.swim.goal.is_none() && self.rng.range(0, 40) == 0 {
                    m.swim.goal = self.swim_goal(m.pos);
                }
                aim = m.swim.goal.map(|g| ((g - m.pos).normalize_or_zero(), 1.0));
            }
            match aim {
                Some((dir, pace)) => v += dir * 0.007 * pace,
                None => v.y -= 0.005,
            }
            v *= 0.9;
            if v.x.abs() + v.z.abs() > 1e-4 {
                let goal = v.x.atan2(v.z);
                let turn = (goal - m.yaw + PI).rem_euclid(TAU) - PI;
                m.yaw += turn * 0.3;
            }
        } else {
            // Dehors : il tombe ; au sol, il fretille.
            if m.on_ground {
                v += Vec3::new((self.rng.d() * 2.0 - 1.0) * 0.05, 0.12, (self.rng.d() * 2.0 - 1.0) * 0.05);
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::FISH, pitch: FLOP }));
            }
            v.y -= shared::physics::G_TICK;
            v *= 0.99;
            m.swim.air -= 1;
            if m.swim.air <= -20 {
                m.swim.air = 0;
                m.hp -= 2.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        m.vel = v * 20.0;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
    }

    /// Un point d'eau ou nager (RandomSwimmingGoal : 10 blocs alentour, 7 de haut), s'il en trouve un en dix essais.
    fn swim_goal(&mut self, from: Vec3) -> Option<Vec3> {
        for _ in 0..10 {
            let p = from + Vec3::new(self.rng.range(-10, 11) as f64, self.rng.range(-7, 8) as f64, self.rng.range(-10, 11) as f64);
            let c = cell(p);
            if water(&self.srv.world, p) {
                return Some(Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 0.3, c[2] as f64 + 0.5));
            }
        }
        None
    }

    /// Le banc (FollowFlockLeaderGoal) : un poisson seul, sans suiveurs, cherche de temps en temps a 8 blocs un chef
    /// qui a de la place, ou le devient, et recrute les poissons seuls alentour.
    fn join_school(&mut self, m: &mut Mob, shoal: &Shoal, max: usize, acts: &mut Vec<Act>) {
        let followers = |id: u32| shoal.iter().filter(|f| f.3 == Some(id)).count();
        if m.swim.leader.is_some() || followers(m.id) > 0 {
            return;
        }
        m.swim.school_cd -= 1;
        if m.swim.school_cd > 0 {
            return;
        }
        m.swim.school_cd = 200 + self.rng.range(0, 20);
        let near: Vec<&(u32, shared::mobs::Espece, Vec3, Option<u32>)> = shoal.iter().filter(|f| f.0 != m.id && f.1 == m.kind && (f.2 - m.pos).abs().max_element() <= 8.0).collect();
        let chief = near.iter().find(|f| f.3.is_none() && (1..max - 1).contains(&followers(f.0))).map(|f| f.0).unwrap_or(m.id);
        let mut size = followers(chief) + 1;
        for f in near.iter().filter(|f| f.3.is_none() && f.0 != chief && followers(f.0) == 0) {
            if size >= max {
                break;
            }
            acts.push(Act::School(f.0, chief));
            size += 1;
        }
        if chief != m.id {
            m.swim.leader = Some(chief);
        }
    }

    /// Le fugu (Pufferfish.tick, PufferfishPuffGoal, Pufferfish.aiStep) : il se gonfle a l'approche, se degonfle
    /// seul, et pique ce qui le touche.
    #[allow(clippy::too_many_arguments)]
    fn puff_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], bodies: &[(shared::mobs::Espece, Vec3)], scene: &compagnons::Scene, hw: f64, h: f64, acts: &mut Vec<Act>) {
        let reach = |p: Vec3, r: f64| {
            let d = p - m.pos;
            d.x.abs() <= hw + r + 0.3 && d.z.abs() <= hw + r + 0.3 && d.y >= -1.8 - r && d.y <= h + r
        };
        let near = players.iter().any(|p| !p.3 && reach(p.1, 2.0)) || bodies.iter().any(|b| (!mk::aquatic(b.0) || b.0 == mk::OSANSHOUO) && reach(b.1, 2.0));
        let s = &mut m.swim;
        if near {
            if s.inflate == 0 {
                s.deflate = 0;
                s.inflate = 1;
            }
        } else {
            s.inflate = 0;
        }
        let before = s.puff;
        if s.inflate > 0 {
            if s.puff == 0 {
                s.puff = 1;
            } else if s.inflate > 40 && s.puff == 1 {
                s.puff = 2;
            }
            s.inflate += 1;
        } else if s.puff != 0 {
            if s.deflate > 60 && s.puff == 2 {
                s.puff = 1;
            } else if s.deflate > 100 && s.puff == 1 {
                s.puff = 0;
            }
            s.deflate += 1;
        }
        if s.puff != before {
            let pitch = if s.puff > before { PUFF_UP } else { PUFF_DOWN };
            acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::FISH, pitch }));
        }
        // Gonfle, il pique les joueurs qui le touchent (sa boite grandie de 0,3), et les creatures aussi, sauf celles
        // de l'eau qui ne le craignent pas (EntityTypeTags.NOT_SCARY_FOR_PUFFERFISH).
        if s.puff > 0 {
            let puff = s.puff;
            for p in players.iter().filter(|p| !p.3 && reach(p.1, 0.0)) {
                acts.push(Act::Puff(p.0, 1.0 + puff as f64, 60 * puff as i32));
            }
            for b in scene.bodies.iter().filter(|b| b.id != m.id && (!mk::aquatic(b.kind) || b.kind == mk::OSANSHOUO) && reach(b.pos, 0.0)) {
                acts.push(Act::PuffMob(b.id, 1.0 + puff as f64, 60 * puff as i32, m.id));
            }
        }
    }
}
