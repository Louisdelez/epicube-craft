//! Les samourais squelettes de Minecraft 26.3 (AbstractSkeleton, Stray, Bogged, Parched) :
//! - leur fleche part a 1,6 bloc par tick, de base 2 + un jeu en triangle de 0,11 x difficulte (+/- 0,57425)
//!   (AbstractSkeleton.getArrow, setBaseDamageFromMob) ;
//! - apres chaque tir, le samourai squelette et le yuki-bushi attendent 20 ticks en difficile, 40 sinon ; le
//!   doro-bushi et le kare-bushi, 50 et 70 (Bogged, Parched : getHardAttackInterval, getAttackInterval) ;
//! - le yuki-bushi enduit ses fleches de lenteur (30 s), le doro-bushi de poison (5 s), le kare-bushi de
//!   faiblesse (30 s) : l'effet entier, pas le huitieme d'une ya enduite ;
//! - a leur mort, tues par un joueur, ils laissent 0 ou 1 de ces ya (plus 0 a Butin, une au plus) ;
//! - le doro-bushi se tond : deux champignons, shiitake ou beni-tengu-take, une seule fois (Bogged.shear) ;
//! - le kare-bushi ne brule pas au soleil, et la faiblesse ne le touche pas.
use super::*;
use shared::effects as fx;

/// Un effet de fleche de samourai : le bit de poids fort marque l'effet seul (pas un remede).
const OWN_EFFECT: u16 = 0x8000;

/// G23 : ce qu'il tient a cet emplacement ; la main vide d'un samourai squelette tient son arc.
pub(crate) fn held_or_bow(m: &Mob, slot: usize) -> Option<Stack> {
    match m.gear(slot) {
        None if slot == 0 && mk::bone_kind(m.kind) => Some(Stack::new(items::YUMI, 1)),
        g => g,
    }
}

/// G23 : il tire tant qu'il tient son arc (AbstractSkeleton.reassessWeaponGoal) ; une autre arme en main, il frappe.
pub(crate) fn has_bow(m: &Mob) -> bool {
    m.hand.is_none_or(|st| st.id == items::YUMI)
}

/// L'effet dont un samourai enduit ses fleches (genre, duree en ticks).
fn arrow_effect(kind: shared::mobs::Espece) -> Option<(fx::Kind, i32)> {
    match kind {
        mk::YUKI_BUSHI => Some((fx::SLOWNESS, 600)),
        mk::DORO_BUSHI => Some((fx::POISON, 100)),
        mk::KARE_BUSHI => Some((fx::WEAKNESS, 600)),
        _ => None,
    }
}

/// La ya qu'il laisse : un remede de meme effet.
fn arrow_potion(kind: shared::mobs::Espece) -> Option<shared::potion::Potion> {
    match kind {
        mk::YUKI_BUSHI => Some(shared::potion::SLOWNESS),
        mk::DORO_BUSHI => Some(shared::potion::POISON),
        mk::KARE_BUSHI => Some(shared::potion::WEAKNESS),
        _ => None,
    }
}

/// Ce qu'une fleche porte, pour `Proj.tip` : l'effet seul de ce samourai.
pub(crate) fn tip_of(kind: shared::mobs::Espece) -> Option<u16> {
    arrow_effect(kind).map(|(k, _)| OWN_EFFECT | k as u16)
}

/// Un `Proj.tip` qui n'est pas un remede mais l'effet entier d'une fleche de samourai.
pub(crate) fn own_effect(tip: u16) -> Option<fx::Effect> {
    if tip & OWN_EFFECT == 0 {
        return None;
    }
    let kind = (tip & !OWN_EFFECT) as fx::Kind;
    [mk::YUKI_BUSHI, mk::DORO_BUSHI, mk::KARE_BUSHI].into_iter().filter_map(arrow_effect).find(|(k, _)| *k == kind).map(|(k, t)| fx::Effect::new(k, 0, t))
}

/// L'attente apres un tir, en secondes.
pub(crate) fn interval(kind: shared::mobs::Espece, hard: bool) -> f64 {
    match (matches!(kind, mk::DORO_BUSHI | mk::KARE_BUSHI), hard) {
        (false, true) => 1.0,
        (false, false) => 2.0,
        (true, true) => 2.5,
        (true, false) => 3.5,
    }
}

/// La base d'une fleche de samourai : 2 + triangle(0,11 x difficulte, 0,57425).
pub(crate) fn arrow_base(rng: &mut Rng, difficulty: u8) -> f64 {
    2.0 + 0.11 * difficulty as f64 + 0.57425 * (rng.d() - rng.d())
}

/// Les ya enduites qu'il laisse, tue par un joueur : 0 ou 1, plus 0 a Butin, une au plus.
pub(crate) fn tipped_loot(kind: shared::mobs::Espece, looting: i32, rng: &mut Rng) -> Option<Stack> {
    let potion = arrow_potion(kind)?;
    let n = rng.range(0, 2) + rng.range(0, looting + 1);
    (n > 0).then(|| shared::potion::stack(items::TIPPED_ARROW, potion))
}

impl Mob {
    /// Le doro-bushi qu'on tond : ses champignons, une fois.
    pub(crate) fn shear_doro(&mut self) -> bool {
        if self.kind != mk::DORO_BUSHI || self.shorn > 0.0 || self.hp <= 0.0 {
            return false;
        }
        self.shorn = 1.0;
        true
    }
}

impl Server {
    /// Des ciseaux sur un doro-bushi : deux champignons, chacun shiitake ou beni-tengu-take.
    pub(crate) fn doro_shear(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.inv[c.sel].is_none_or(|st| st.id != items::SHEARS) {
            return false;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return false };
        if !m.shear_doro() {
            return false;
        }
        let at = m.pos + Vec3::Y * 1.7;
        let here = cell(m.pos);
        self.sound(here, shared::proto::sound::BETE, shared::proto::sound::BETE_DORO_TONDU);
        for _ in 0..2 {
            let b = if self.rng.range(0, 2) == 0 { SHIITAKE } else { BENITENGU };
            self.spawn_drop(at, Vec3::Y * 2.5, Stack::new(b as shared::items::Id, 1), 0.5);
        }
        self.wear_held(id);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bushi_shoot_their_own_arrows() {
        // Les chiffres de chacun.
        assert_eq!((mk::max_hp(mk::YUKI_BUSHI), mk::max_hp(mk::DORO_BUSHI), mk::max_hp(mk::KARE_BUSHI)), (20.0, 16.0, 16.0));
        assert!(mk::bone_kind(mk::KARE_BUSHI) && mk::hostile(mk::DORO_BUSHI) && !mk::bone_kind(mk::ZOMBIE));
        assert_eq!((interval(mk::SKELETON, true), interval(mk::YUKI_BUSHI, false), interval(mk::DORO_BUSHI, true), interval(mk::KARE_BUSHI, false)), (1.0, 2.0, 2.5, 3.5));
        // La fleche : 2 + 0,11 x difficulte, +/- 0,57425 ; a 1,6 bloc par tick, 3 a 5 en normal.
        let mut rng = Rng::new(5);
        let mut seen = [false; 8];
        for _ in 0..20_000 {
            let b = arrow_base(&mut rng, 2);
            assert!((2.22 - 0.57426..=2.22 + 0.57426).contains(&b));
            seen[(1.6 * b).ceil() as usize] = true;
        }
        assert_eq!(seen, [false, false, false, true, true, true, false, false]);
        // L'effet entier de chaque fleche.
        let fx_of = |k| own_effect(tip_of(k).unwrap()).map(|e| (e.kind, e.ticks));
        assert_eq!(fx_of(mk::YUKI_BUSHI), Some((fx::SLOWNESS, 600)));
        assert_eq!(fx_of(mk::DORO_BUSHI), Some((fx::POISON, 100)));
        assert_eq!(fx_of(mk::KARE_BUSHI), Some((fx::WEAKNESS, 600)));
        assert_eq!((tip_of(mk::SKELETON), own_effect(shared::potion::POISON)), (None, None));
        // Les ya laissees : une fois sur deux sans Butin, trois sur quatre a Butin I ; une au plus.
        for (looting, want) in [(0, 0.5), (1, 0.75)] {
            let n = 40_000;
            let got = (0..n).filter(|_| tipped_loot(mk::YUKI_BUSHI, looting, &mut rng).is_some_and(|st| st.n == 1 && st.id == items::TIPPED_ARROW && st.dur == shared::potion::SLOWNESS)).count();
            assert!((got as f64 / n as f64 - want).abs() < 0.01, "{looting} {got}");
        }
        assert!(tipped_loot(mk::SKELETON, 3, &mut rng).is_none());
    }
}

#[cfg(test)]
mod world_tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -16..=24 {
            for dx in -16..=24 {
                for dy in -2..=120 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// D10f : le yuki-bushi ralentit qui il touche ; le doro-bushi se tond ; le kare-bushi ne brule pas au soleil.
    #[test]
    fn the_bushi_slow_shear_and_endure_the_sun() {
        let mut srv = Server::new(11, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 18.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(items::SHEARS, 1));
        c.sel = 0;
        srv.clients.insert(1, c);
        // La nuit, le yuki-bushi tire : sa fleche ralentit trente secondes.
        srv.time = 0.75;
        let id = srv.next_drop;
        srv.spawn_mob(mk::YUKI_BUSHI, Vec3::new(8.5, y, 8.5), 0.0, 20.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().target = Some(1);
        let mut slowed = None;
        for _ in 0..600 {
            srv.tick_mobs();
            srv.tick_projs();
            if let Some(e) = srv.clients[&1].effects.get(fx::SLOWNESS) {
                slowed = Some(e.ticks);
                break;
            }
        }
        assert!(slowed.is_some_and(|t| t > 590), "{slowed:?}");
        srv.mobs.clear();
        // Le doro-bushi tondu : deux champignons, une fois.
        let id = srv.next_drop;
        srv.spawn_mob(mk::DORO_BUSHI, Vec3::new(8.5, y, 16.5), 0.0, 16.0);
        let before = srv.drops.len();
        assert!(srv.doro_shear(1, id));
        let shrooms: Vec<shared::items::Id> = srv.drops[before..].iter().map(|d| d.stack.id).collect();
        assert_eq!(shrooms.len(), 2);
        assert!(shrooms.iter().all(|b| *b == SHIITAKE as shared::items::Id || *b == BENITENGU as shared::items::Id));
        assert!(!srv.doro_shear(1, id), "une seule fois");
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).and_then(|m| m.fleece_state()), Some(16));
        srv.mobs.clear();
        // En plein jour, le samourai squelette brule, le kare-bushi non.
        srv.time = 0.25;
        let (a, b) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::SKELETON, Vec3::new(4.5, y, 4.5), 0.0, 20.0);
        srv.spawn_mob(mk::KARE_BUSHI, Vec3::new(12.5, y, 4.5), 0.0, 16.0);
        for _ in 0..400 {
            srv.tick_mobs();
            if srv.mobs.iter().any(|m| m.id == a && m.fire > 0) {
                break;
            }
        }
        let fire = |id: u32| srv.mobs.iter().find(|m| m.id == id).map_or(0, |m| m.fire);
        assert!(fire(a) > 0 && fire(b) == 0, "{} {}", fire(a), fire(b));
    }

    /// G23 : un sabre a terre, le samourai squelette qui peut ramasser laisse son arc pour lui ; il frappe alors au
    /// corps a corps, sans plus tirer.
    #[test]
    fn the_skeleton_takes_a_sword_and_cuts() {
        let mut srv = Server::new(11, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.75;
        let y = ground(&mut srv);
        let id = srv.next_drop;
        srv.spawn_mob(mk::SKELETON, Vec3::new(8.5, y, 8.5), 0.0, 20.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.loot.can_pick = true;
        assert!(has_bow(m) && held_or_bow(m, 0).is_some_and(|st| st.id == items::YUMI));
        // Une pioche ne vaut pas son arc ; un sabre, si.
        srv.spawn_drop(Vec3::new(8.5, y + 0.2, 8.5), Vec3::ZERO, Stack::new(items::tool_id(items::PICK, 2), 1), 0.0);
        for _ in 0..5 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().hand.is_none());
        srv.spawn_drop(Vec3::new(8.5, y + 0.2, 8.5), Vec3::ZERO, Stack::new(items::tool_id(items::SWORD, 2), 1), 0.0);
        for _ in 0..5 {
            srv.tick_mobs();
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(!has_bow(m), "il tient le sabre : {:?}", m.hand);
        // Au contact du joueur, il frappe ; aucune fleche ne part.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 12.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().target = Some(1);
        let shots = srv.projs.len();
        for _ in 0..120 {
            srv.tick_mobs();
        }
        assert!(srv.clients[&1].hp < 20.0, "il frappe");
        assert_eq!(srv.projs.len(), shots, "sans tirer");
    }
}
