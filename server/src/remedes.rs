//! Les remedes, comme les potions de Minecraft 26.3 (BrewingStandBlockEntity, ThrownPotion, AreaEffectCloud,
//! Arrow) :
//! - le tokkuri se remplit a l'eau ; un remede se boit en 1,6 s et rend son tokkuri ;
//! - l'alambic yakuen infuse ses trois fioles en 20 s, une fois chauffe : un cristal de braise vaut vingt
//!   infusions ; l'infusion ne part que si l'ingredient change au moins une fiole, et s'arrete s'il
//!   disparait ;
//! - une fiole eclatante se lance (0,5 bloc par tick, 20 degres plus haut que le regard) et agit a 4 blocs
//!   autour du point d'impact, d'autant moins qu'on est loin ; l'eau eteint ce qui brule ;
//! - une fiole de brume laisse un nuage de 3 blocs qui fond en 30 s, agit apres une demi-seconde sur ce qui
//!   s'y tient (une fois par seconde chacun, avec un quart de la duree) et retrecit d'un demi-bloc a chaque
//!   fois ;
//! - une ya enduite porte un huitieme de la duree de son remede.
//!
//! Les creatures recoivent le soin et les degats instantanes (inverses pour les morts-vivants), et gardent les
//! autres effets (voir `mobs::kusuri`).
use super::*;
use shared::effects as fx;
use shared::potion::{self as pot, Potion};

/// Une brume (AreaEffectCloud).
pub struct Cloud {
    pub id: u32,
    pub pos: Vec3,
    pub radius: f64,
    pub potion: Potion,
    pub age: u32,
    /// Prochain tick ou chacun peut etre touche de nouveau.
    pub next: HashMap<u32, u32>,
    /// Le souffle du Ryujin (le dragon_breath de l'EnderDragon) : il ne retrecit pas a l'usage, ne touche pas son
    /// maitre, et se recueille au tokkuri.
    pub breath: bool,
    /// Ce que son rayon gagne (ou perd) a chaque tick.
    pub grow: f64,
    /// Sa duree en ticks, apres l'attente du debut.
    pub life: u32,
    /// G22 : les effets d'une lanterne hantee qui a eclate (Creeper.spawnLingeringCloud), a la place du remede.
    pub extra: Vec<fx::Effect>,
}

/// La couleur d'une brume d'effets : leurs couleurs melees, ponderees par leur niveau (PotionContents.getColor).
fn mix(list: &[fx::Effect]) -> u32 {
    let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
    for e in list {
        let c = fx::DEFS[e.kind as usize].color;
        let w = e.amp as u32 + 1;
        r += ((c >> 16) & 255) * w;
        g += ((c >> 8) & 255) * w;
        b += (c & 255) * w;
        n += w;
    }
    if n == 0 { 0x385DC6 } else { (r / n) << 16 | (g / n) << 8 | b / n }
}

const CLOUD_TICKS: u32 = 600;
const CLOUD_WAIT: u32 = 10;

/// Un alambic : (les infusions de braise magique d'avant, les crans avant la fin de celle en cours ; voir `fours`).
pub type Brewer = (u8, u32);

impl Server {
    /// Le tokkuri plonge dans l'eau : une fiole d'eau.
    pub(crate) fn fill_tokkuri(&mut self, id: u32, b: blocks::B) -> bool {
        if self.bottle_breath(id) {
            return true;
        }
        if b != WATER {
            return false;
        }
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|st| st.id == items::TOKKURI) else { return false };
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
        }
        c.inv_dirty = true;
        self.give(id, pot::stack(items::POTION, pot::WATER));
        true
    }

    /// Le souffle du Ryujin pose (EnderDragon, DragonFireball) : une brume de mal fort (Harming II) de `radius`
    /// blocs, qui gagne `grow` par tick et dure `life` ticks.
    pub(crate) fn breath_cloud(&mut self, at: Vec3, radius: f64, grow: f64, life: u32) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::CloudSpawn { id, pos: at.to_array(), radius, color: crate::mobs::ryujin::BREATH_COLOR }, None);
        self.world.clouds.push(Cloud { id, pos: at, radius, potion: pot::STRONG_HARMING, age: 0, next: HashMap::new(), breath: true, grow, life, extra: Vec::new() });
    }

    /// G22 : la lanterne hantee qui eclate avec des effets laisse une brume de 2,5 blocs qui fond en 15 secondes,
    /// rapetisse d'un demi-bloc a chaque fois qu'elle agit, et donne le quart de leur duree (Creeper.spawnLingeringCloud).
    pub(crate) fn effect_cloud(&mut self, at: Vec3, list: Vec<fx::Effect>) {
        if list.is_empty() {
            return;
        }
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::CloudSpawn { id, pos: at.to_array(), radius: 2.5, color: mix(&list) }, None);
        self.world.clouds.push(Cloud { id, pos: at, radius: 2.5, potion: pot::WATER, age: 0, next: HashMap::new(), breath: false, grow: -2.5 / 300.0, life: 300, extra: list });
    }

    /// Le tokkuri vide tenu dans le souffle du Ryujin (a 2 blocs pres) : une fiole de souffle, et la brume perd un
    /// demi-bloc (BottleItem.use).
    pub(crate) fn bottle_breath(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.inv[c.sel].is_none_or(|st| st.id != items::TOKKURI) || c.dim != self.dim {
            return false;
        }
        let p = Vec3::from(c.pos);
        let Some(k) = self.world.clouds.iter().position(|k| {
            k.breath && k.radius >= 0.5 && (p.x - k.pos.x).abs() <= k.radius + 2.3 && (p.z - k.pos.z).abs() <= k.radius + 2.3 && p.y <= k.pos.y + 2.5 && p.y + 3.8 >= k.pos.y - 2.0
        }) else {
            return false;
        };
        let cloud = &mut self.world.clouds[k];
        cloud.radius -= 0.5;
        let (cid, radius) = (cloud.id, cloud.radius);
        self.broadcast(ServerMsg::CloudSize { id: cid, radius }, None);
        let c = self.clients.get_mut(&id).unwrap();
        let st = c.inv[c.sel].unwrap();
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
        }
        c.inv_dirty = true;
        self.give(id, Stack::new(items::RYUJIN_BREATH, 1));
        true
    }

    /// Boit le remede tenu : ses effets, et le tokkuri vide qui reste.
    pub(crate) fn drink(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|st| st.id == items::POTION) else { return false };
        let now = Instant::now();
        if now < c.next_eat {
            return true;
        }
        c.next_eat = now + Duration::from_millis(1450);
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = Some(Stack::new(items::TOKKURI, 1));
        }
        c.inv_dirty = true;
        let potion = pot::of(&st).unwrap_or(pot::WATER);
        // Boire rafraichit (la chaleur de la Terre, voir `air`).
        c.peau.chaud = 0.0;
        if let Some(o) = c.organisme.as_deref_mut() {
            o.boire(0.35);
        }
        for e in pot::effects(potion) {
            self.give_effect(id, e);
        }
        self.emaki_eat(id, items::POTION);
        true
    }

    /// Lance la fiole tenue (eclatante ou a brume).
    pub(crate) fn throw_potion(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|st| matches!(st.id, items::SPLASH_POTION | items::LINGERING_POTION)) else { return false };
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = None;
        }
        c.inv_dirty = true;
        // Comme ThrownPotion : 0,5 bloc par tick, vingt degres au-dessus du regard.
        let pitch = c.pitch + 20f64.to_radians();
        let dir = Vec3::new(c.yaw.sin() * pitch.cos(), pitch.sin(), c.yaw.cos() * pitch.cos());
        let from = c.eye() + dir * 0.3 - Vec3::Y * 0.1;
        self.spawn_shot(from, dir * 10.0, 5, 0.0, Some(id), Some(st));
        true
    }

    /// La fiole a eclate en `at` : ses effets sur ce qui est a 4 blocs, ou une brume. `direct` : ce qu'elle a
    /// touche de plein fouet (un joueur ou une creature), qui recoit tout.
    pub(crate) fn shatter(&mut self, at: Vec3, st: Stack, direct: Option<(bool, u32)>) {
        let potion = pot::of(&st).unwrap_or(pot::WATER);
        self.sound([at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32], shared::proto::sound::PARRY, 2);
        if st.id == items::LINGERING_POTION {
            let id = self.next_drop;
            self.next_drop += 1;
            self.broadcast(ServerMsg::CloudSpawn { id, pos: at.to_array(), radius: 3.0, color: pot::color(potion) }, None);
            self.world.clouds.push(Cloud { id, pos: at, radius: 3.0, potion, age: 0, next: HashMap::new(), breath: false, grow: -3.0 / CLOUD_TICKS as f64, life: CLOUD_TICKS, extra: Vec::new() });
            return;
        }
        let dim = self.dim;
        let near = |p: Vec3| (p.x - at.x).abs() <= 4.0 + 0.3 && (p.y - at.y).abs() <= 2.0 + 1.8 && (p.z - at.z).abs() <= 4.0 + 0.3;
        let players: Vec<(u32, f64)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && near(Vec3::from(c.pos)))
            .map(|(id, c)| (*id, (Vec3::from(c.pos) + Vec3::Y * 0.9).distance(at)))
            .filter(|(id, d)| *d < 4.0 || direct == Some((true, *id)))
            .collect();
        let mobs: Vec<(u32, f64)> = self
            .mobs
            .iter()
            .filter(|m| m.hp > 0.0 && !shared::mobs::vehicle(m.kind) && near(m.pos))
            .map(|m| (m.id, (m.pos + Vec3::Y * 0.5).distance(at)))
            .filter(|(id, d)| *d < 4.0 || direct == Some((false, *id)))
            .collect();
        // L'eau eteint ce qui brule, et les feux autour.
        if potion == pot::WATER {
            for (id, _) in &players {
                if let Some(c) = self.clients.get_mut(id) {
                    c.fire = 0;
                    c.stats_dirty = true;
                }
            }
            for m in self.mobs.iter_mut().filter(|m| mobs.iter().any(|(i, _)| *i == m.id)) {
                m.fire = 0;
            }
            // G9 : elle blesse d'un point ceux que l'eau blesse (ThrownSplashPotion.onHitAsWater, isSensitiveToWater) :
            // le yurei (qui s'eclipse), le wanyudo, le yogan-gani, le yuki-daruma.
            for (id, _) in &mobs {
                let Some(i) = self.mobs.iter().position(|m| m.id == *id && matches!(m.kind, shared::mobs::SHADE | shared::mobs::BRAISIER | shared::mobs::YOGAN_GANI | shared::mobs::YUKI_DARUMA)) else { continue };
                let mut m = self.mobs.remove(i);
                let d = crate::mobs::taken(&mut m, 1.0);
                m.hp -= d;
                m.hurt_cd = 0.5;
                if m.kind == shared::mobs::SHADE && m.hp > 0.0 {
                    self.shade_blink(&mut m);
                }
                self.mobs.insert(i, m);
                self.broadcast(ServerMsg::MobHurt { id: *id }, None);
            }
            let c = [at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32];
            for d in [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]] {
                let q = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
                if self.world.get(q).is_some_and(|(b, _)| b == blocks::FIRE) {
                    self.world.set(q, AIR, 0);
                }
                // Et les bougies et les foyers irori qu'elle touche (ThrownSplashPotion.dowseFire).
                self.snuff_candle(q);
                self.douse_irori(q);
            }
            return;
        }
        for (id, d) in players {
            let k = if direct == Some((true, id)) { 1.0 } else { 1.0 - d / 4.0 };
            for (e, scale) in pot::splashed(potion, k) {
                self.apply_effect(id, e, scale);
            }
        }
        for (id, d) in mobs {
            let k = if direct == Some((false, id)) { 1.0 } else { 1.0 - d / 4.0 };
            for (e, scale) in pot::splashed(potion, k) {
                self.mob_effect(id, e, scale);
            }
        }
    }

    /// Un effet de remede sur un joueur ; un effet instantane agit a `scale` (eclatement).
    pub(crate) fn apply_effect(&mut self, id: u32, e: fx::Effect, scale: f64) {
        match e.kind {
            fx::INSTANT_HEALTH => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.hp = (c.hp + (4.0 * 2f64.powf(e.amp as f64) * scale).floor()).min(c.max_hp());
                    c.stats_dirty = true;
                }
            }
            fx::INSTANT_DAMAGE => {
                let dmg = (6.0 * 2f64.powf(e.amp as f64) * scale).floor();
                self.hurt(id, dmg, blessure::Dmg::Magic, Vec3::ZERO, false, shared::proto::blow::PLAIN);
            }
            _ => self.give_effect(id, e),
        }
    }

    /// Un effet de remede sur une creature : soin et degats (inverses pour les morts-vivants) ; les autres durent.
    pub(crate) fn mob_effect(&mut self, id: u32, e: fx::Effect, scale: f64) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
        let undead = crate::undead(m.kind);
        let heal = (4.0 * 2f64.powf(e.amp as f64) * scale).floor();
        let harm = (6.0 * 2f64.powf(e.amp as f64) * scale).floor();
        // Le yamauba ne prend que 15 % des degats de la magie (Witch.getDamageAfterMagicAbsorb).
        let harm = if m.kind == shared::mobs::YAMAUBA { harm * 0.15 } else { harm };
        match (e.kind, undead) {
            (fx::INSTANT_HEALTH, false) | (fx::INSTANT_DAMAGE, true) => m.hp = (m.hp + if e.kind == fx::INSTANT_HEALTH { heal } else { harm }).min(m.max_hp()),
            (fx::INSTANT_DAMAGE, false) | (fx::INSTANT_HEALTH, true) => {
                m.hp -= if e.kind == fx::INSTANT_DAMAGE { harm } else { heal };
                m.hurt_cd = 0.35;
                m.mushi_hurt();
                let mid = m.id;
                self.broadcast(ServerMsg::MobHurt { id: mid }, None);
            }
            // La faiblesse : le tsukimono affaibli peut etre exorcise (voir `tsukimono`).
            (fx::WEAKNESS, _) => {
                m.tsuki.weak = m.tsuki.weak.max((e.ticks as f64 * scale) as i32);
                self.mob_take_effect(id, e);
            }
            // Les autres durent (voir `mobs::kusuri`).
            _ => self.mob_take_effect(id, e),
        }
    }

    /// Les brumes de ce monde : elles fondent, et agissent sur ce qui s'y tient.
    pub(crate) fn tick_clouds(&mut self) {
        if self.world.clouds.is_empty() {
            return;
        }
        let dim = self.dim;
        let players: Vec<(u32, Vec3)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim).map(|(id, c)| (*id, Vec3::from(c.pos))).collect();
        let mobs: Vec<(u32, Vec3, bool)> = self
            .mobs
            .iter()
            .filter(|m| m.hp > 0.0 && !shared::mobs::vehicle(m.kind) && m.kind != shared::mobs::REISEKI)
            .map(|m| (m.id, m.pos, m.kind == shared::mobs::WYRM))
            .collect();
        let mut clouds = std::mem::take(&mut self.world.clouds);
        let mut hits: Vec<(bool, u32, Vec<fx::Effect>)> = Vec::new();
        let mut msgs = Vec::new();
        for c in clouds.iter_mut() {
            c.age += 1;
            // Elle fond peu a peu (3 blocs en 30 secondes) ; le souffle du Ryujin, lui, s'etale.
            c.radius += c.grow;
            if c.age < CLOUD_WAIT || c.age % 5 != 0 {
                continue;
            }
            let inside = |p: Vec3| Vec3::new(p.x - c.pos.x, 0.0, p.z - c.pos.z).length() <= c.radius && p.y <= c.pos.y + 0.5 && p.y + 1.8 >= c.pos.y - 0.5;
            let targets: Vec<(bool, u32)> = players.iter().filter(|(_, p)| inside(*p)).map(|(id, _)| (true, *id)).chain(mobs.iter().filter(|(_, p, wyrm)| inside(*p) && !(c.breath && *wyrm)).map(|(id, _, _)| (false, *id))).collect();
            let mut used = false;
            for (player, id) in targets {
                let key = if player { id } else { id | 0x8000_0000 };
                if c.next.get(&key).is_some_and(|t| c.age < *t) {
                    continue;
                }
                c.next.insert(key, c.age + 20);
                // Le quart de la duree (potionDurationScale 0,25), sauf l'instantane.
                let list = if c.extra.is_empty() {
                    pot::divided(c.potion, 4)
                } else {
                    c.extra.iter().map(|e| if fx::DEFS[e.kind as usize].instant { e.clone() } else { fx::Effect { ticks: (e.ticks / 4).max(1), ..e.clone() } }).collect()
                };
                hits.push((player, id, list));
                used = true;
            }
            // Chaque fois qu'elle agit, elle retrecit d'un demi-bloc.
            if used && !c.breath {
                c.radius -= 0.5;
                msgs.push(ServerMsg::CloudSize { id: c.id, radius: c.radius });
            }
        }
        let gone: Vec<u32> = clouds.iter().filter(|c| c.age >= CLOUD_WAIT + c.life || c.radius < 0.5).map(|c| c.id).collect();
        clouds.retain(|c| !gone.contains(&c.id));
        clouds.append(&mut self.world.clouds);
        self.world.clouds = clouds;
        for id in gone {
            msgs.push(ServerMsg::CloudRemove { id });
        }
        for m in msgs {
            self.broadcast(m, None);
        }
        for (player, id, list) in hits {
            for e in list {
                if player {
                    self.apply_effect(id, e, 0.5);
                } else {
                    self.mob_effect(id, e, 0.5);
                }
            }
        }
    }

    /// Les brumes de ce monde, pour un joueur qui arrive.
    pub(crate) fn cloud_msgs(&self) -> Vec<ServerMsg> {
        self.world
            .clouds
            .iter()
            .map(|c| ServerMsg::CloudSpawn { id: c.id, pos: c.pos.to_array(), radius: c.radius, color: if c.breath { crate::mobs::ryujin::BREATH_COLOR } else if !c.extra.is_empty() { mix(&c.extra) } else { pot::color(c.potion) } })
            .collect()
    }

    /// Une ya enduite touche : un huitieme de la duree de son remede.
    pub(crate) fn tipped_hit(&mut self, st: &Stack, player: Option<u32>, mob: Option<u32>) {
        let Some(potion) = pot::of(st) else { return };
        for e in pot::divided(potion, 8) {
            if let Some(id) = player {
                self.apply_effect(id, e.clone(), 1.0);
            }
            if let Some(id) = mob {
                self.mob_effect(id, e, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{STONE, SOUL_SAND};
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for key in [(0, -1), (0, 0), (0, 1), (-1, 0), (1, 0)] {
            srv.world.ensure(key);
        }
        for dz in -8..=8 {
            for dx in -8..=8 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, id: u32, at: Vec3) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(id, cl);
        rx
    }

    fn me(srv: &mut Server) -> &mut Client {
        srv.clients.get_mut(&1).unwrap()
    }

    #[test]
    fn fill_brew_and_drink() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, 1, Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5));
        // Le tokkuri se remplit a l'eau.
        let water = [c[0] + 2, c[1] - 1, c[2]];
        srv.world.set(water, WATER, 0);
        me(&mut srv).inv[0] = Some(Stack::new(items::TOKKURI, 3));
        srv.on_msg(1, ClientMsg::Use { target: Some((water, [water[0], water[1] + 1, water[2]])), hit: [128; 3] });
        assert_eq!(me(&mut srv).inv[0].map(|s| s.n), Some(2));
        let filled = me(&mut srv).inv.iter().flatten().find(|s| s.id == items::POTION).copied().expect("une fiole d'eau");
        assert_eq!(pot::of(&filled), Some(pot::WATER));

        // L'alambic : trois fioles d'eau, du reishi, du charbon que l'on allume.
        use shared::postes::{self as po, Geste, Part};
        let still = [c[0] - 2, c[1], c[2]];
        srv.world.set(still, blocks::YAKUEN, 0);
        srv.on_msg(1, ClientMsg::Use { target: Some((still, [still[0], still[1] + 1, still[2]])), hit: [128; 3] });
        assert!(srv.devant.get(&1).is_some_and(|o| o.pos == still));
        let geste = |srv: &mut Server, g: Geste| srv.on_msg(1, ClientMsg::Poste { pos: still, geste: g });
        for k in 0..3 {
            me(&mut srv).inv[4 + k] = Some(pot::stack(items::POTION, pot::WATER));
            geste(&mut srv, Geste::Mettre { case: 4 + k as u8, part: Part::Un, ou: po::DEDANS });
        }
        me(&mut srv).inv[7] = Some(Stack::new(pot::ing::REISHI, 2));
        geste(&mut srv, Geste::Mettre { case: 7, part: Part::Tout, ou: po::DEDANS });
        me(&mut srv).inv[8] = Some(Stack::new(items::COAL, 8));
        geste(&mut srv, Geste::Mettre { case: 8, part: Part::Panier, ou: po::FOYER });
        assert!((4..8).all(|k| me(&mut srv).inv[k].is_none()), "tout est entre");
        let etat = |srv: &Server| srv.etat_de_la_machine(still).unwrap();
        assert!(etat(&srv).feu.is_some_and(|f| f.kg > 0.5), "{:?} {:?}", etat(&srv).feu, me(&mut srv).inv[8]);
        // Froid, rien ne se fait ; le feu pris, il infuse en une heure du monde.
        let attendre = |srv: &mut Server, s: f64| for _ in 0..s as usize {
            srv.ecouler(1.0);
            srv.tick_brewers();
        };
        attendre(&mut srv, 200.0);
        assert_eq!(etat(&srv).fait, 0.0);
        me(&mut srv).inv[9] = Some(Stack::new(items::LIGHTER, 1));
        geste(&mut srv, Geste::Agir { quoi: po::ALLUMER, force: 1.0, x: 0.5, y: 0.5 });
        attendre(&mut srv, 1.3 * shared::temps::INFUSION);
        let m = etat(&srv);
        assert!(m.fioles.iter().all(|s| s.and_then(|s| pot::of(&s)) == Some(pot::AWKWARD)), "trois infusions de reishi : {m:?}");
        assert_eq!(m.dedans.map(|s| s.n), Some(1), "un reishi consomme");
        assert!(m.feu.as_ref().is_some_and(|f| f.allume && f.t > 80.0 && f.kg < 1.0), "{:?}", m.feu);
        // Le kuromitsu en fait des remedes de rapidite.
        me(&mut srv).inv[7] = Some(Stack::new(items::KUROMITSU, 1));
        geste(&mut srv, Geste::Mettre { case: 7, part: Part::Tout, ou: po::DEDANS });
        attendre(&mut srv, 1.1 * shared::temps::INFUSION);
        let swift = etat(&srv).fioles[1].unwrap();
        assert_eq!(pot::of(&swift), Some(pot::SWIFTNESS));
        // Un feu pousse trop fort brule l'infusion.
        me(&mut srv).inv[7] = Some(Stack::new(pot::ing::EXTEND, 1));
        geste(&mut srv, Geste::Mettre { case: 7, part: Part::Tout, ou: po::DEDANS });
        geste(&mut srv, Geste::Regler { quoi: po::TIRAGE, v: 1.0 });
        attendre(&mut srv, 1.1 * shared::temps::INFUSION);
        assert!(etat(&srv).fioles.iter().all(|s| s.and_then(|s| pot::of(&s)) == Some(pot::MUNDANE)), "{:?}", etat(&srv));
        // On le boit : 3 minutes de rapidite, et le tokkuri revient.
        srv.fermer_poste(1);
        me(&mut srv).inv[0] = Some(swift);
        me(&mut srv).next_eat = Instant::now() - Duration::from_secs(5);
        srv.on_msg(1, ClientMsg::Use { target: None, hit: [128; 3] });
        assert_eq!(me(&mut srv).effects.get(fx::SPEED).map(|e| e.ticks), Some(3600));
        assert_eq!(me(&mut srv).inv[0].map(|s| s.id), Some(items::TOKKURI));
    }

    #[test]
    fn splash_mist_and_tipped_arrows() {
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _a = player(&mut srv, 1, at);
        let _b = player(&mut srv, 2, at + Vec3::new(2.0, 0.0, 0.0));
        let _far = player(&mut srv, 3, at + Vec3::new(6.0, 0.0, 0.0));
        for id in [1, 2, 3] {
            srv.clients.get_mut(&id).unwrap().hp = 10.0;
        }
        // Une fiole eclatante de soin aux pieds du joueur 1 : le joueur 2, a deux blocs, recoit moins.
        srv.shatter(at + Vec3::Y * 0.9, pot::stack(items::SPLASH_POTION, pot::HEALING), Some((true, 1)));
        let hp = |srv: &Server, id: u32| srv.clients[&id].hp;
        assert_eq!(hp(&srv, 1), 14.0);
        assert!(hp(&srv, 2) > 10.0 && hp(&srv, 2) < 14.0, "{}", hp(&srv, 2));
        assert_eq!(hp(&srv, 3), 10.0, "trop loin");
        // Le soin blesse les morts-vivants ; les degats les soignent.
        srv.spawn_mob(shared::mobs::ZOMBIE, at + Vec3::new(0.0, 0.0, 2.0), 0.0, 10.0);
        let oni = srv.mobs.last().unwrap().id;
        srv.shatter(at + Vec3::new(0.0, 0.5, 2.0), pot::stack(items::SPLASH_POTION, pot::HEALING), Some((false, oni)));
        assert_eq!(srv.mobs.iter().find(|m| m.id == oni).unwrap().hp, 6.0);

        // Une brume de poison : un quart de la duree, une fois par seconde, et elle retrecit.
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _a = player(&mut srv, 1, at);
        srv.shatter(at, pot::stack(items::LINGERING_POTION, pot::POISON), None);
        assert_eq!(srv.world.clouds.len(), 1);
        for _ in 0..12 {
            srv.tick_clouds();
        }
        assert_eq!(srv.clients[&1].effects.get(fx::POISON).map(|e| e.ticks), Some(900 / 4));
        assert!(srv.world.clouds[0].radius < 2.6);
        for _ in 0..700 {
            srv.tick_clouds();
        }
        assert!(srv.world.clouds.is_empty(), "la brume a fondu");

        // Huit fleches et une fiole de brume font huit ya enduites ; tiree, elle porte un huitieme.
        let mut sac = [Some(Stack::new(items::ARROW, 8)), Some(pot::stack(items::LINGERING_POTION, pot::SLOWNESS))];
        let f = shared::finitions::possibles(&sac).into_iter().find(|f| f.rend.iter().any(|s| s.id == items::TIPPED_ARROW)).expect("des ya enduites");
        let made = shared::finitions::faire(&mut sac, &f.prend, items::TIPPED_ARROW).unwrap()[0];
        assert_eq!((made.id, made.n, pot::of(&made)), (items::TIPPED_ARROW, 8, Some(pot::SLOWNESS)));
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _a = player(&mut srv, 1, at);
        let _b = player(&mut srv, 2, at + Vec3::new(0.0, 0.0, 5.0));
        srv.pvp = true;
        me(&mut srv).inv[0] = Some(Stack::new(items::YUMI, 1));
        me(&mut srv).inv[1] = Some(Stack { n: 4, ..made });
        me(&mut srv).last_hit = Instant::now() - Duration::from_secs(2);
        srv.shoot(1, 1.0);
        assert_eq!(me(&mut srv).inv[1].map(|s| s.n), Some(3));
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert_eq!(srv.clients[&2].effects.get(fx::SLOWNESS).map(|e| e.ticks), Some(1800 / 8));
    }

    #[test]
    fn reishi_grows_on_soul_sand() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::REISHI / 5.0);
        let soil = [c[0], c[1] - 1, c[2]];
        srv.world.set(soil, SOUL_SAND, 0);
        let _rx = player(&mut srv, 1, Vec3::new(c[0] as f64 + 2.5, c[1] as f64, c[2] as f64 + 0.5));
        me(&mut srv).inv[0] = Some(Stack::new(pot::ing::REISHI, 4));
        srv.on_msg(1, ClientMsg::Use { target: Some((soil, c)), hit: [128; 3] });
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(blocks::REISHI));
        // Pas sur la pierre.
        let stone = [c[0] + 1, c[1] - 1, c[2]];
        srv.on_msg(1, ClientMsg::Use { target: Some((stone, [stone[0], stone[1] + 1, stone[2]])), hit: [128; 3] });
        assert_eq!(srv.world.get([stone[0], stone[1] + 1, stone[2]]).map(|x| x.0), Some(AIR));
        for _ in 0..400 {
            srv.random_tick(c);
        }
        assert_eq!(srv.world.get(c), Some((blocks::REISHI, 3)), "mur");
        let mut rng = shared::util::Rng::new(1);
        let n: u32 = items::drops(blocks::REISHI, 3, &mut rng).iter().map(|s| s.n as u32).sum();
        assert!((2..=4).contains(&n));
    }
}
