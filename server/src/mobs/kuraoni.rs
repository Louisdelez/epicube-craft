//! Kuraoni, l'oni aveugle des abimes (le gardien de Minecraft 26.3 : Warden, WardenAi, AngerManagement, SonicBoom,
//! Sniffing, Roar, Emerging, Digging) :
//! - 500 PV, 0,9 x 2,9, 0,3 de vitesse (1,2 fois plus vite sur sa proie, 0,7 quand il va voir un bruit) ; son coup
//!   vaut 30 et abat le bouclier ; rien ne le fait reculer ; ni le feu ni la lave ne le blessent ;
//! - appele par un sakebi-goke de la profondeur, il sort de terre en 134 ticks ; rien ne le blesse alors ;
//! - il est aveugle : il entend les vibrations a 16 blocs (pas plus d'une toutes les 40 ticks, ni les siennes) ; un
//!   bruit de joueur ajoute 35 a sa colere contre lui ; un projectile qui tombe, 10 a son tireur s'il est a 30 blocs
//!   (35 si un autre est tombe dans les 5 secondes) ; un coup, 100. La colere va de 0 a 150 et perd un point par
//!   seconde ; calme, il va voir d'ou vient le dernier bruit ;
//! - sans proie, il flaire tous les 5 a 10 secondes (84 ticks) : qui est a 6 blocs (20 de haut) l'agace de 35 ;
//! - a 80 de colere, il rugit (84 ticks), puis chasse le plus hai ; il frappe toutes les 18 ticks ; si sa proie est a
//!   15 blocs (20 de haut) et qu'il n'a pas frappe depuis 40 ticks, il charge son cri (60 ticks) qui part au 34e,
//!   a travers les murs : 10 points qu'aucune armure ni aucun bouclier ne retient, et un grand recul ; puis 40 ticks
//!   de repos ;
//! - toutes les 6 secondes, il plonge dans l'obscurite les joueurs a 20 blocs ;
//! - apres une minute sans bruit, sans colere ni proie, il rentre sous terre (100 ticks) et s'en va ;
//! - il ne s'en va pas de lui-meme au loin, mais en paisible, oui ; il laisse une haha-goke et 5 points d'experience.
use super::*;
use crate::sasayaki::{Vibe, Who};

/// Les durees : sortir de terre, y rentrer, rugir, flairer, charger le cri (et son coup), les repos.
pub(crate) const EMERGE: i32 = 134;
pub(crate) const DIG: i32 = 100;
const ROAR: i32 = 84;
const SNIFF: i32 = 84;
const SONIC: i32 = 60;
const SONIC_HIT: i32 = 34;
pub(crate) const SONIC_REST: i32 = 40;
const LISTEN_REST: i32 = 40;
/// Une minute de calme et il s'en retourne.
const DIG_AFTER: i32 = 1200;
/// La colere : en colere a 80, 150 au plus ; ce qu'ajoutent un bruit, un projectile, un coup.
pub(crate) const ANGRY: i32 = 80;
const ANGER_MAX: i32 = 150;
const NOISE: i32 = 35;
const SHOT: i32 = 10;
const HURT: i32 = 100;
/// Son cri : sa portee (en largeur, en hauteur), ses degats.
const SONIC_RANGE: (f64, f64) = (15.0, 20.0);
const SONIC_DAMAGE: f64 = 10.0;
/// Jusqu'ou il entend.
const HEAR: f64 = 16.0;
/// G22 : sa colere vise aussi les creatures (Warden.canTargetEntity) ; leur numero porte ce bit, pour ne pas les
/// confondre avec les joueurs.
pub(crate) const MOB: u32 = 1 << 31;

/// Les creatures qu'il peut prendre pour proie : toutes, sauf lui-meme, le yoroi-kake et le cristal.
pub(crate) fn prey_kind(kind: shared::mobs::Espece) -> bool {
    !matches!(kind, mk::KURAONI | mk::YOROI_KAKE | mk::REISEKI)
}

/// L'etat de Kuraoni.
#[derive(Clone, Default)]
pub(crate) struct Kuraoni {
    /// Les ticks qui restent pour sortir de terre, pour y rentrer.
    pub(crate) emerge: i32,
    pub(crate) dig: i32,
    roar: i32,
    sniff: i32,
    sniff_rest: i32,
    /// Les ticks de cri deja charges (0 : il ne crie pas), et le repos qui suit.
    sonic: i32,
    pub(crate) sonic_rest: i32,
    listen_rest: i32,
    /// La vibration en route vers lui : quand elle arrive.
    pub(crate) heard: Option<(u64, Vibe)>,
    /// Sa colere, joueur par joueur.
    pub(crate) anger: Vec<(u32, i32)>,
    /// Un projectile est tombe il y a peu (100 ticks).
    shot_recent: i32,
    /// D'ou vient le dernier bruit (calme, il y va).
    disturbance: Option<Vec3>,
    calm: i32,
    /// Blesse ce tick (voir `taken`).
    pub(crate) struck: bool,
    /// Celui contre qui il a rugi : sa proie.
    prey: Option<u32>,
    shown: i16,
    /// Tenu en place (pour la photo).
    pub(crate) still: bool,
}
crate::coutures::suit!(Kuraoni: disturbance);

/// Il sort de terre ou y rentre : rien ne le blesse.
pub(crate) fn invulnerable(m: &Mob) -> bool {
    m.kind == mk::KURAONI && (m.kuraoni.emerge > 0 || m.kuraoni.dig > 0)
}

/// Occupe (il ne bouge ni ne frappe) : il sort, rentre, rugit, flaire ou charge son cri.
pub(crate) fn busy(m: &Mob) -> bool {
    let k = &m.kuraoni;
    m.kind == mk::KURAONI && (k.emerge > 0 || k.dig > 0 || k.roar > 0 || k.sniff > 0 || k.sonic > 0 || k.still)
}

/// Sa colere contre `id`.
#[cfg(test)]
pub(crate) fn anger_at(m: &Mob, id: u32) -> i32 {
    m.kuraoni.anger.iter().find(|a| a.0 == id).map_or(0, |a| a.1)
}

/// Sa posture visible (`shared::mobs::KURAONI_*` plus les ticks ecoules).
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    if m.kind != mk::KURAONI {
        return None;
    }
    let k = &m.kuraoni;
    Some(if k.emerge > 0 {
        mk::KURAONI_EMERGE + (EMERGE - k.emerge) as i16
    } else if k.dig > 0 {
        mk::KURAONI_DIG + (DIG - k.dig) as i16
    } else if k.roar > 0 {
        mk::KURAONI_ROAR + (ROAR - k.roar) as i16
    } else if k.sniff > 0 {
        mk::KURAONI_SNIFF + (SNIFF - k.sniff) as i16
    } else if k.sonic > 0 {
        mk::KURAONI_SONIC + k.sonic as i16
    } else {
        0
    })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::KURAONI {
        return None;
    }
    let s = shown_state(m).unwrap_or(0);
    // Une posture ne se redit que tous les cinq ticks (le client fait le reste).
    let worth = s / 1000 != m.kuraoni.shown / 1000 || (s - m.kuraoni.shown).abs() >= 5;
    (s != m.kuraoni.shown && worth).then(|| {
        m.kuraoni.shown = s;
        s
    })
}

/// Un joueur a la portee de son cri.
fn in_sonic_range(from: Vec3, to: Vec3) -> bool {
    Vec3::new(to.x - from.x, 0.0, to.z - from.z).length() <= SONIC_RANGE.0 && (to.y - from.y).abs() <= SONIC_RANGE.1
}

impl Kuraoni {
    /// Plus de colere contre `id` (AngerManagement.increaseAnger), 150 au plus.
    fn rage(&mut self, id: u32, n: i32) {
        match self.anger.iter_mut().find(|a| a.0 == id) {
            Some(a) => a.1 = (a.1 + n).min(ANGER_MAX),
            None => self.anger.push((id, n.min(ANGER_MAX))),
        }
        self.calm = 0;
    }

    /// Le plus hai, et sa colere.
    fn top(&self) -> Option<(u32, i32)> {
        self.anger.iter().copied().max_by_key(|a| a.1)
    }
}

impl Server {
    /// Kuraoni ecoute (Warden.VibrationUser) : chacun, s'il n'est pas sous terre ni au repos, retient la plus proche
    /// des vibrations du tick qu'il entend, sauf les siennes ; elle lui arrive un tick par bloc plus tard.
    pub(crate) fn kuraoni_listen(&mut self, vibes: &[Vibe]) {
        if vibes.is_empty() {
            return;
        }
        let tick = self.tick;
        let world = &self.world;
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::KURAONI) {
            let k = &m.kuraoni;
            if k.emerge > 0 || k.dig > 0 || k.listen_rest > 0 || k.heard.is_some() {
                continue;
            }
            let ear = m.pos + Vec3::Y * 1.45;
            let best = vibes
                .iter()
                .filter(|v| v.who != Some(Who::Mob(m.id)) && v.at.distance(ear) <= HEAR)
                .filter(|v| !shared::sasayaki::occluded(|q| world.get(q).map_or(AIR, |x| x.0), v.at.to_array(), ear.to_array()))
                .min_by(|a, b| a.at.distance(ear).total_cmp(&b.at.distance(ear)));
            if let Some(v) = best {
                m.kuraoni.heard = Some((tick + shared::sasayaki::travel(v.at.distance(ear)), *v));
            }
        }
    }

    /// Son cri touche `id` : 10 points (selon la difficulte) qu'aucune armure ne retient, un grand recul.
    pub(super) fn kuraoni_sonic(&mut self, id: u32, from: Vec3, to: Vec3, by: u32) {
        let dir = (to - from).normalize_or_zero();
        self.sound(cell(from), shared::proto::sound::KURAONI, 5);
        let knock = Vec3::new(dir.x * 2.5, dir.y * 0.5, dir.z * 2.5) * 20.0;
        // G22 : une creature prend les 10 points, sans armure, et le recul selon sa resistance.
        if id & MOB != 0 {
            if let Some(v) = self.mobs.iter_mut().find(|v| v.id == id & !MOB && v.hp > 0.0) {
                let d = taken(v, SONIC_DAMAGE);
                v.hp -= d;
                v.vel += knock * v.knock_k();
                self.broadcast(ServerMsg::MobHurt { id: id & !MOB }, None);
            }
            return;
        }
        self.blame = Some(crate::sommeil::Auteur::espece(mk::KURAONI));
        let dmg = shared::rules::scale_damage(SONIC_DAMAGE, self.rules.difficulty);
        if dmg > 0.0 {
            self.hurt(id, dmg, crate::blessure::Dmg::Sonic, knock, false, shared::proto::blow::PLAIN);
        }
        let _ = by;
    }

    /// Kuraoni rode-t-il a `r` blocs de `at` ?
    pub(crate) fn kuraoni_near(&self, at: Vec3, r: f64) -> bool {
        self.mobs.iter().any(|m| m.kind == mk::KURAONI && !m.dead && m.pos.distance(at) <= r)
    }

    /// Fait sortir Kuraoni de terre pres du sakebi-goke en `p` (SpawnUtil.trySpawnMob : 20 essais, 5 blocs autour,
    /// 6 de haut ou de bas, debout sur un bloc plein, la place libre pour son corps) ; faux s'il n'a pas de place.
    pub(crate) fn kuraoni_summon(&mut self, p: [i32; 3]) -> bool {
        for _ in 0..20 {
            let x = p[0] + self.rng.range(-5, 6);
            let z = p[2] + self.rng.range(-5, 6);
            for dy in (-6..=6).rev() {
                let y = p[1] + dy;
                if !self.world.get([x, y - 1, z]).is_some_and(|(b, m)| blocks::solid(b, m)) {
                    continue;
                }
                let pos = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
                if !self.fits(mk::KURAONI, pos) {
                    continue;
                }
                let id = self.next_drop;
                self.spawn_mob(mk::KURAONI, pos, 0.0, mk::max_hp(mk::KURAONI));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.kuraoni.emerge = EMERGE;
                    m.kuraoni.sniff_rest = 100;
                }
                self.sound([x, y, z], shared::proto::sound::KURAONI, 0);
                return true;
            }
        }
        false
    }

    /// La demo de Kuraoni : il se dresse sur la sasayaki-goke, un autre sort de terre, un troisieme charge son cri.
    pub(crate) fn demo_kuraoni(&mut self) {
        self.demo_sasayaki();
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for (x, z, pose) in [(-3.0, 9.5, 0), (2.5, 8.5, 1), (0.0, 12.5, 2)] {
            let id = self.next_drop;
            self.spawn_mob(mk::KURAONI, Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + z), 0.0, mk::max_hp(mk::KURAONI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI;
                m.kuraoni.still = true;
                match pose {
                    1 => m.kuraoni.emerge = EMERGE / 2,
                    2 => m.kuraoni.sonic = 20,
                    _ => {}
                }
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de Kuraoni, avant sa marche : sous terre, ses oreilles, son flair, sa colere, son rugissement, son cri,
    /// l'obscurite. Il choisit sa proie lui-meme (`m.target`).
    pub(super) fn kuraoni_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], scene: &super::compagnons::Scene, acts: &mut Vec<Act>) {
        let tick = self.srv.tick;
        let at = cell(m.pos);
        m.unseen = 0;
        m.hunt = None;
        let me = m.id;
        if self.srv.rules.difficulty == shared::rules::PEACEFUL {
            m.dead = true;
            return;
        }
        let k = &mut m.kuraoni;
        // Tenu en place pour la photo : il garde sa posture.
        if k.still {
            m.target = None;
            return;
        }
        // Sortir de terre, y rentrer.
        if k.emerge > 0 {
            k.emerge -= 1;
            m.target = None;
            return;
        }
        if k.dig > 0 {
            k.dig -= 1;
            m.target = None;
            if k.dig == 0 {
                m.dead = true;
            }
            return;
        }
        k.listen_rest = (k.listen_rest - 1).max(0);
        k.sonic_rest = (k.sonic_rest - 1).max(0);
        k.shot_recent = (k.shot_recent - 1).max(0);
        k.calm += 1;
        // Qui peut-il viser : un joueur la, en survie, ou une creature vivante (le bit `MOB`).
        let valid = |id: u32| {
            if id & MOB != 0 {
                scene.bodies.iter().find(|b| b.id == id & !MOB && b.id != me && prey_kind(b.kind)).map(|b| b.pos)
            } else {
                players.iter().find(|p| p.0 == id && !p.3).map(|p| p.1)
            }
        };
        // Blesse : 100 de colere contre qui l'a frappe.
        if std::mem::take(&mut k.struck) {
            if let Some((p, _)) = m.slayer.filter(|(p, _)| valid(*p).is_some()) {
                k.rage(p, HURT);
            }
        }
        // Un bruit lui arrive (Warden.onReceiveVibration).
        if let Some((due, v)) = k.heard.filter(|(due, _)| *due <= tick) {
            let _ = due;
            k.heard = None;
            k.listen_rest = LISTEN_REST;
            let mut spot = v.at;
            match v.who {
                Some(Who::Shot(owner)) => {
                    if let Some(p) = valid(owner).filter(|p| p.distance(m.pos) <= 30.0) {
                        if k.shot_recent > 0 {
                            spot = p;
                            k.rage(owner, NOISE);
                        } else {
                            k.rage(owner, SHOT);
                        }
                    }
                    k.shot_recent = 100;
                }
                Some(Who::Player(id)) if valid(id).is_some() => k.rage(id, NOISE),
                Some(Who::Mob(id)) if valid(id | MOB).is_some() => k.rage(id | MOB, NOISE),
                _ => {}
            }
            if k.top().is_none_or(|t| t.1 < ANGRY) {
                k.disturbance = Some(spot);
            }
            k.calm = 0;
            acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KURAONI, pitch: 6 }));
        }
        // La colere s'apaise d'un point par seconde ; qui n'est plus la est oublie.
        if tick % 20 == 0 {
            k.anger.retain_mut(|a| {
                a.1 -= 1;
                a.1 > 0 && valid(a.0).is_some()
            });
        }
        // L'obscurite autour de lui, toutes les 6 secondes.
        if tick % 120 == 0 {
            acts.push(Act::Darkness(m.pos, 20.0));
        }
        // Son coeur bat, plus vite en colere.
        let fury = k.top().map_or(0, |t| t.1);
        let beat = (40 - fury * 30 / ANGER_MAX).max(10) as u64;
        if tick % beat == 0 {
            acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KURAONI, pitch: 7 }));
        }
        // Il flaire (Sniffing) : 84 ticks, puis qui est tout pres l'agace.
        if k.sniff > 0 {
            k.sniff -= 1;
            if k.sniff == 0 {
                let pos = m.pos;
                let near = players
                    .iter()
                    .filter(|p| !p.3)
                    .map(|p| (p.0, p.1))
                    .chain(scene.bodies.iter().filter(|b| b.id != me && prey_kind(b.kind)).map(|b| (b.id | MOB, b.pos)))
                    .filter(|p| Vec3::new(p.1.x - pos.x, 0.0, p.1.z - pos.z).length() <= 6.0 && (p.1.y - pos.y).abs() <= 20.0)
                    .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)))
                    .map(|p| p.0);
                if let Some(id) = near {
                    k.rage(id, NOISE);
                }
            }
            m.target = None;
            return;
        }
        // Le rugissement : 84 ticks, puis la chasse.
        if k.roar > 0 {
            k.roar -= 1;
            m.target = None;
            return;
        }
        // Sa proie : le plus hai, des 80.
        let top = k.top().filter(|t| t.1 >= ANGRY && valid(t.0).is_some());
        match top {
            Some((id, _)) if k.prey != Some(id) => {
                // Une proie nouvelle : il rugit d'abord (Roar).
                k.prey = Some(id);
                k.roar = ROAR;
                k.sonic = 0;
                m.target = None;
                acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KURAONI, pitch: 2 }));
                return;
            }
            Some(_) => {}
            None => k.prey = None,
        }
        // Un joueur se vise (`m.target`), une creature se chasse (`m.hunt`).
        m.target = k.prey.filter(|p| p & MOB == 0);
        m.hunt = k.prey.filter(|p| p & MOB != 0).map(|p| p & !MOB);
        if k.prey.is_some() {
            k.calm = 0;
            k.disturbance = None;
        }
        // Son cri (SonicBoom) : il le charge 60 ticks ; au 34e il part, a travers tout.
        if k.sonic > 0 {
            k.sonic += 1;
            if k.sonic == SONIC_HIT + 1 {
                if let Some((who, p)) = k.prey.and_then(|t| valid(t).map(|p| (t, p))).filter(|(_, p)| in_sonic_range(m.pos, *p)) {
                    acts.push(Act::KuraoniSonic(who, m.pos + Vec3::Y * 1.6, p + Vec3::Y * 0.9, m.id));
                }
            }
            if k.sonic > SONIC {
                k.sonic = 0;
                k.sonic_rest = SONIC_REST;
            }
            return;
        }
        if let Some(p) = k.prey.and_then(valid) {
            if k.sonic_rest == 0 && in_sonic_range(m.pos, p) {
                k.sonic = 1;
                m.yaw = (p.x - m.pos.x).atan2(p.z - m.pos.z);
                acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KURAONI, pitch: 4 }));
                return;
            }
        }
        // Sans proie : il flaire de temps en temps ; une minute de calme, et il rentre sous terre.
        if k.prey.is_none() {
            k.sniff_rest -= 1;
            if k.sniff_rest <= 0 {
                k.sniff_rest = 100 + self.rng.range(0, 101);
                k.sniff = SNIFF;
                acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KURAONI, pitch: 3 }));
                return;
            }
            if k.calm >= DIG_AFTER && k.anger.is_empty() && !k.still {
                k.dig = DIG;
                acts.push(Act::Send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KURAONI, pitch: 1 }));
            }
        }
    }

    /// Sa marche hors de la chasse : immobile s'il est occupe ; calme, il va voir d'ou vient le dernier bruit (0,7).
    pub(super) fn kuraoni_walk(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if busy(m) {
            return Some((Vec3::ZERO, None));
        }
        if m.target.is_some() {
            return None;
        }
        let spot = m.kuraoni.disturbance?;
        if Vec3::new(spot.x - m.pos.x, 0.0, spot.z - m.pos.z).length() < 1.5 {
            m.kuraoni.disturbance = None;
            return None;
        }
        let want = steer(&self.srv.world, m, spot, speed * mk::pace(0.7), self.srv.rules.difficulty, &mut self.rng, paths);
        Some((want, Some(want)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn join(srv: &mut Server, id: u32, at: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(id, c);
    }

    fn run(srv: &mut Server, n: u64) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_vibrations();
        }
    }

    fn kuraoni(srv: &Server) -> &Mob {
        srv.mobs.iter().find(|m| m.kind == mk::KURAONI).expect("Kuraoni")
    }

    /// D13j : sa fiche ; il sort de terre sans craindre les coups ; il entend un joueur, se fache, rugit, chasse et
    /// frappe de 30 en abattant le bouclier.
    #[test]
    fn kuraoni_hears_and_hunts() {
        assert_eq!((mk::max_hp(mk::KURAONI), mk::melee(mk::KURAONI), mk::follow_range(mk::KURAONI), mk::size(mk::KURAONI)), (500.0, 30.0, 24.0, (0.45, 2.9)));
        assert!(mk::fire_immune(mk::KURAONI) && mk::hostile(mk::KURAONI) && !crate::undead(mk::KURAONI));
        assert_eq!(higuma::knock_taken(mk::KURAONI), 0.0);
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let yi = y as i32;
        // Appele pres d'un sakebi-goke : il sort de terre en 134 ticks, invulnerable.
        assert!(srv.kuraoni_summon([0, yi, 0]));
        let m = kuraoni(&srv);
        assert!(invulnerable(m) && m.kuraoni.emerge == EMERGE);
        let id = m.id;
        let mm = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        assert_eq!(taken(mm, 50.0), 0.0);
        run(&mut srv, EMERGE as u64 + 1);
        assert!(!invulnerable(kuraoni(&srv)));
        // Un joueur a 10 blocs qui casse et pose : chaque bruit ajoute 35, a 80 il rugit, puis chasse.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pos = Vec3::new(0.5, y, 0.5);
        m.kuraoni.sniff_rest = 10_000;
        join(&mut srv, 1, [0.5, y, 10.5]);
        let mut noises = 0;
        while anger_at(kuraoni(&srv), 1) < ANGRY {
            srv.vibrate(Vec3::new(0.5, y + 0.5, 10.5), shared::sasayaki::PLACE, Some(Who::Player(1)));
            run(&mut srv, 60);
            noises += 1;
            assert!(noises < 5, "trois bruits suffisent");
            srv.clients.get_mut(&1).unwrap().pos = [0.5, y, 10.5];
        }
        assert_eq!(noises, 3);
        run(&mut srv, 1);
        assert!(kuraoni(&srv).kuraoni.roar > 0, "il rugit");
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().kuraoni.sonic_rest = 10_000;
        srv.clients.get_mut(&1).unwrap().hp = 40.0;
        // Le rugissement fini, il court frapper.
        let mut hit = false;
        for _ in 0..ROAR + 200 {
            run(&mut srv, 1);
            srv.clients.get_mut(&1).unwrap().pos = [0.5, y, 10.5];
            if srv.clients[&1].hp < 40.0 {
                hit = true;
                break;
            }
        }
        assert_eq!(kuraoni(&srv).target, Some(1));
        assert!(hit, "il frappe");
        assert!((40.0 - srv.clients[&1].hp - 30.0).abs() < 0.01, "{}", srv.clients[&1].hp);
        assert_eq!(kuraoni(&srv).kuraoni.sonic_rest, SONIC_REST, "le coup repousse son cri");
    }

    /// G22 : le bruit d'une creature le fache aussi (Warden.canTargetEntity) : il rugit, la chasse et la frappe de 30 ;
    /// son cri l'atteint aussi.
    #[test]
    fn kuraoni_hunts_any_creature() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        assert!(srv.kuraoni_summon([0, y as i32, 0]));
        let id = kuraoni(&srv).id;
        run(&mut srv, EMERGE as u64 + 1);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pos = Vec3::new(0.5, y, 0.5);
        m.kuraoni.sniff_rest = 10_000;
        m.kuraoni.sonic_rest = 10_000;
        let cow = srv.next_drop;
        srv.spawn_mob(mk::COW, Vec3::new(0.5, y, 8.5), 0.0, 10.0);
        let mut noises = 0;
        while anger_at(kuraoni(&srv), cow | MOB) < ANGRY {
            let at = srv.mobs.iter().find(|m| m.id == cow).unwrap().pos;
            srv.vibrate(at + Vec3::Y * 0.5, shared::sasayaki::PLACE, Some(Who::Mob(cow)));
            run(&mut srv, 60);
            noises += 1;
            assert!(noises < 6, "trois bruits suffisent");
        }
        let mut hit = false;
        for _ in 0..ROAR + 400 {
            run(&mut srv, 1);
            if srv.mobs.iter().find(|m| m.id == cow).is_none_or(|m| m.hp < 10.0) {
                hit = true;
                break;
            }
        }
        assert!(hit, "il frappe la vache");
        // Son cri atteint une creature, a travers tout.
        let pig = srv.next_drop;
        srv.spawn_mob(mk::PIG, Vec3::new(5.5, y, 0.5), 0.0, 10.0);
        srv.kuraoni_sonic(pig | MOB, Vec3::new(0.5, y + 1.6, 0.5), Vec3::new(5.5, y + 0.9, 0.5), id);
        assert_eq!(srv.mobs.iter().find(|m| m.id == pig).unwrap().hp, 0.0);
    }

    /// D13j : son cri traverse les murs (10, sans armure) ; l'obscurite ; calme une minute, il rentre sous terre ; il
    /// laisse une haha-goke.
    #[test]
    fn kuraoni_screams_and_leaves() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let yi = y as i32;
        join(&mut srv, 1, [0.5, y, 12.5]);
        srv.clients.get_mut(&1).unwrap().armor[items::BODY as usize] = Some(Stack::new(items::armor_id(items::BODY, 4), 1));
        let id = srv.next_drop;
        srv.spawn_mob(mk::KURAONI, Vec3::new(0.5, y, 0.5), 0.0, 500.0);
        // Un mur entre eux.
        for x in -3..=3 {
            for dy in 0..4 {
                srv.world.set([x, yi + dy, 6], blocks::STONE, 0);
            }
        }
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.kuraoni.anger.push((1, 120));
        m.kuraoni.prey = Some(1);
        m.kuraoni.sniff_rest = 10_000;
        let mut hurt = None;
        for t in 0..100 {
            run(&mut srv, 1);
            srv.clients.get_mut(&1).unwrap().pos = [0.5, y, 12.5];
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pos = Vec3::new(0.5, y, 0.5);
            if srv.clients[&1].hp < 20.0 {
                hurt = Some((t, 20.0 - srv.clients[&1].hp));
                break;
            }
        }
        let (t, dmg) = hurt.expect("son cri traverse le mur");
        assert!((dmg - 10.0).abs() < 0.01 && t >= SONIC_HIT as u64 - 1, "{t} {dmg}");
        // Apaise : l'obscurite, toutes les 6 secondes, a 20 blocs.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        (m.kuraoni.prey, m.kuraoni.sonic) = (None, 0);
        m.kuraoni.anger.clear();
        run(&mut srv, 120);
        assert!(srv.clients[&1].effects.has(shared::effects::DARKNESS));
        // Le joueur passe en creatif : il l'oublie ; une minute de calme, et il rentre sous terre, sans rien laisser.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        let drops = srv.drops.len();
        run(&mut srv, DIG_AFTER as u64 + DIG as u64 + 300);
        assert!(srv.mobs.iter().all(|m| m.kind != mk::KURAONI), "il est reparti");
        assert_eq!(srv.drops.len(), drops);
        // Tue, il laisse une haha-goke.
        let id = srv.next_drop;
        srv.spawn_mob(mk::KURAONI, Vec3::new(0.5, y, 0.5), 0.0, 500.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hp = 0.0;
        run(&mut srv, 1);
        assert!(srv.drops.iter().any(|d| d.stack.id == shared::sasayaki::HAHA as shared::items::Id));
    }

    /// D13j : le sakebi-goke de la profondeur, au quatrieme avertissement, l'appelle ; pas un second a 48 blocs.
    #[test]
    fn the_sakebi_goke_calls_kuraoni() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let yi = y as i32;
        srv.world.set([0, yi, 0], shared::sasayaki::SAKEBI, shared::sasayaki::SUMMON);
        join(&mut srv, 1, [3.5, y, 3.5]);
        srv.clients.get_mut(&1).unwrap().warning.level = 3;
        srv.shriek([0, yi, 0], 1);
        for _ in 0..shared::sasayaki::SHRIEK_TICKS + 1 {
            srv.tick += 1;
            srv.tick_vibrations();
        }
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::KURAONI).count(), 1, "il sort de terre");
        assert!(srv.kuraoni_near(Vec3::new(0.5, y, 0.5), 48.0));
        assert_eq!(srv.clients[&1].warning.level, 4);
    }
}
