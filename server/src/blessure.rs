//! Le chemin unique des blessures d'un joueur, comme dans Minecraft 26.3 (LivingEntity.hurtServer et
//! actuallyHurt) : coups, fleches, explosions, chute, lave, feu, noyade, faim, poison, vide... passent tous
//! par `Server::hurt`, avec un genre de degat qui dit quelles protections jouent.
//!
//! Dans l'ordre :
//! - un joueur en creatif ou spectateur ne se blesse pas, sauf dans le vide ;
//! - la resistance au feu annule tout ce qui est du feu ;
//! - juste apres une blessure (une demi-seconde), seul ce qui depasse la precedente passe, sans recul ;
//! - le bouclier pare les coups, les fleches et les explosions venus de face ;
//! - l'armure retient sa part (et s'use), sauf pour ce qui la traverse (feu sur soi, chute, noyade, faim,
//!   magie, malediction, vide) ;
//! - l'effet de resistance retire 20 % par niveau, la Protection 4 % par point (Chute amortie : 3 points
//!   par niveau, pour la chute), 80 % au plus ; la faim ignore les deux ;
//! - les coeurs dores de l'absorption partent avant la vie.
use super::*;
use shared::effects as fx;

/// Genre d'un degat (les `damage_type` de Minecraft qu'Epicube connait).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Dmg {
    /// Coup au corps a corps (creature ou joueur).
    Attack,
    Projectile,
    Explosion,
    Fall,
    Lava,
    /// Dans un feu.
    InFire,
    /// Le corps en feu.
    OnFire,
    Drown,
    Starve,
    /// Poison, potion de degats.
    Magic,
    /// Malediction (le flétrissement de Minecraft).
    Wither,
    Void,
    Thorns,
    /// Bloc qui tombe (l'enclume).
    FallingBlock,
    /// La foudre.
    Lightning,
    /// Un grelon des plaines d'Amerique.
    Grele,
    /// Les epines du cactus.
    Cactus,
    /// Les epines du buisson de kokemomo.
    Kokemomo,
    /// La pointe d'une concretion qui tombe.
    Stalactite,
    /// Une pointe de concretion dressee, sur laquelle on tombe : une chute.
    Stalagmite,
    /// La roche ardente sous les pieds (hot_floor) : un feu, que la resistance au feu retient.
    HotFloor,
    /// Le cri de Kuraoni (sonic_boom) : ni armure, ni bouclier, ni enchantement ne le retiennent.
    Sonic,
    /// Un mur heurte en volant a la robe de plumes (`fly_into_wall`) : l'armure ne le retient pas.
    FlyIntoWall,
    /// Le gel de la neige poudreuse (`freeze`) : l'armure ne le retient pas.
    Freeze,
    /// Hors de la bordure, au-dela de sa marge (`outside_border`) : l'armure ne le retient pas.
    Border,
    /// La chaleur des profondeurs de la Terre : un feu, que l'armure ne retient pas.
    Chaleur,
    /// La canicule, et l'air trop rare des sommets (`air`) : l'armure ne les retient pas.
    Canicule,
    /// Le courant electrique.
    Courant,
    /// La soif (voir `organisme`).
    Soif,
    Altitude,
    /// Degat sans genre (scripts des modes).
    #[default]
    Generic,
    /// Etouffe dans un bloc plein (in_wall).
    InWall,
    /// Ecrase par trop de corps (cramming) : l'armure ne le retient pas.
    Cramming,
}

impl Dmg {
    fn bypasses_armor(self) -> bool {
        matches!(self, Dmg::OnFire | Dmg::Drown | Dmg::Starve | Dmg::Fall | Dmg::Stalagmite | Dmg::Magic | Dmg::Wither | Dmg::Void | Dmg::Generic | Dmg::Sonic | Dmg::FlyIntoWall | Dmg::Freeze | Dmg::Border | Dmg::Chaleur | Dmg::Canicule | Dmg::Courant | Dmg::Soif | Dmg::Altitude | Dmg::InWall | Dmg::Cramming)
    }

    /// La fatigue que coute la blessure (`exhaustion` des damage_type) : 0,1, sauf ce qui vient de soi ou du monde
    /// sans coup porte.
    fn exhaustion(self) -> f64 {
        if matches!(self, Dmg::OnFire | Dmg::Drown | Dmg::Starve | Dmg::Fall | Dmg::Stalagmite | Dmg::Magic | Dmg::Wither | Dmg::Void | Dmg::Generic | Dmg::Sonic | Dmg::FlyIntoWall | Dmg::Freeze | Dmg::Border | Dmg::Chaleur | Dmg::Canicule | Dmg::Courant | Dmg::Soif | Dmg::Altitude | Dmg::InWall | Dmg::Cramming) {
            0.0
        } else {
            0.1
        }
    }

    /// Ni resistance ni enchantements.
    fn bypasses_effects(self) -> bool {
        self == Dmg::Starve
    }

    fn bypasses_invulnerability(self) -> bool {
        self == Dmg::Void
    }

    pub(crate) fn is_fire(self) -> bool {
        matches!(self, Dmg::Lava | Dmg::InFire | Dmg::OnFire | Dmg::HotFloor | Dmg::Chaleur)
    }

    /// Ce qui repousse (les autres genres sont dans `no_knockback`).
    fn knocks(self) -> bool {
        matches!(self, Dmg::Attack | Dmg::Projectile | Dmg::Explosion | Dmg::Thorns | Dmg::Sonic)
    }

    /// Ce qu'un bouclier peut parer.
    fn shieldable(self) -> bool {
        matches!(self, Dmg::Attack | Dmg::Projectile | Dmg::Explosion)
    }
}

impl Server {
    /// Blesse le joueur `id` de `amount` points (avant protections). `knock` : le recul, pour ce qui
    /// repousse ; `axe` : une hache abat le bouclier qui la pare ; `blow` : le genre du coup montre aux
    /// autres (voir `shared::proto::blow`).
    pub(crate) fn hurt(&mut self, id: u32, amount: f64, kind: Dmg, knock: Vec3, axe: bool, blow: u8) -> Struck {
        let roll = self.rng.d();
        let breach = std::mem::take(&mut self.breach);
        let blame = self.blame.take();
        let with = self.blame_with.take();
        let msg = self.blame_msg.take();
        // G24 : ce que retiendra le suivi des combats : qui (un joueur ?), et dans l'eau ou non.
        let now = self.tick;
        let by_player = blame.as_ref().is_some_and(|a| a.espece.is_none());
        let wet = self.clients.get(&id).and_then(|c| self.world.get([c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32])).is_some_and(|(b, _)| b == WATER);
        let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
        if c.dead || !(amount > 0.0) || (shared::rules::invulnerable(c.mode) && !kind.bypasses_invulnerability()) {
            return Struck::Missed;
        }
        if kind.is_fire() && c.effects.has(fx::FIRE_RESISTANCE) {
            return Struck::Missed;
        }
        // Les regles degats_de_noyade, degats_de_chute, degats_du_feu.
        let rule = match kind {
            Dmg::Drown => Some(shared::gamerules::DROWNING_DAMAGE),
            Dmg::Fall | Dmg::Stalagmite => Some(shared::gamerules::FALL_DAMAGE),
            Dmg::Freeze => Some(shared::gamerules::FREEZE_DAMAGE),
            k if k.is_fire() => Some(shared::gamerules::FIRE_DAMAGE),
            _ => None,
        };
        if rule.is_some_and(|r| !self.game.on(r)) {
            return Struck::Missed;
        }
        let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
        // Encore invulnerable : seule la part qui depasse la blessure precedente passe, sans recul. Le vide aussi
        // attend la demi-seconde (aucun genre de Minecraft ne passe outre : `bypasses_cooldown` est vide).
        let fresh = c.inv_t <= 0.0;
        let dealt = if fresh {
            amount
        } else if amount > c.last_dmg + 1e-9 {
            let more = amount - c.last_dmg;
            c.last_dmg = amount;
            more
        } else {
            return Struck::Missed;
        };
        if fresh {
            if kind.shieldable() && self.shield_blocks(id, amount, knock, axe) {
                self.stat(id, shared::kiroku::DAMAGE_BLOCKED, (amount * 10.0).round() as u64);
                if kind == Dmg::Projectile {
                    self.emaki_event(id, shared::emaki::ev::DEFLECT_ARROW);
                }
                return Struck::Blocked;
            }
            let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
            c.inv_t = 0.5;
            c.last_dmg = amount;
        }
        let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
        let mut d = dealt;
        if !kind.bypasses_armor() {
            let before = d;
            d = c.armor_reduce(d, roll);
            // Breche (le tetsubo) : l'armure ne retient que 85 % par niveau de ce qu'elle retiendrait.
            if breach > 0 {
                d = before - (before - d) * (1.0 - 0.15 * breach as f64).max(0.0);
            }
        }
        if !kind.bypasses_effects() {
            if !kind.bypasses_invulnerability() {
                d *= c.effects.resistance_keep();
            }
            if d > 0.0 && !kind.bypasses_invulnerability() && kind != Dmg::Sonic {
                use shared::ench as e;
                // Les protections de Minecraft : 1 point par niveau pour toute blessure, 2 contre le feu, les
                // explosions ou les projectiles pour la protection qui s'y consacre, 3 contre la chute.
                let mut points = c.worn(e::PROTECTION);
                points += match kind {
                    Dmg::Fall | Dmg::Stalagmite => 3 * c.worn(e::FEATHER_FALLING),
                    k if k.is_fire() => 2 * c.worn(e::FIRE_PROTECTION),
                    Dmg::Explosion => 2 * c.worn(e::BLAST_PROTECTION),
                    Dmg::Projectile => 2 * c.worn(e::PROJECTILE_PROTECTION),
                    _ => 0,
                };
                d *= 1.0 - 0.04 * points.min(20) as f64;
            }
        }
        // L'absorption part la premiere.
        let soak = d.min(c.absorb).max(0.0);
        c.absorb -= soak;
        c.hp -= d - soak;
        // Une blessure qui entame la vie fatigue (Player.actuallyHurt, causeFoodExhaustion).
        if d - soak > 0.0 {
            c.exhaustion += kind.exhaustion();
        }
        c.stats_dirty = true;
        c.kiroku.add(shared::kiroku::DAMAGE_TAKEN, ((d - soak) * 10.0).round() as u64);
        // Ce qui a blesse en dernier dira la mort ; un coup reveille qui dort.
        // G24 : le suivi des combats la retient, avec la hauteur de chute d'alors et la prise d'ou l'on tombait.
        let place = c.combat.climb.or(wet.then_some(crate::sommeil::fell::WATER));
        let fall = if kind == Dmg::Fall { amount + 3.0 } else if c.on_ground { 0.0 } else { (c.fall_peak - c.pos[1]).max(0.0) };
        let cause = crate::sommeil::Cause { kind, espece: blame.as_ref().and_then(|a| a.espece), who: blame.map(|a| a.nom), with, fall, msg, place, dmg: d };
        c.combat.record(cause.clone(), by_player, now);
        c.cause = Some(cause);
        let woke = c.sleeping.is_some();
        if woke {
            self.wake(id);
        }
        // Sous Mushi-tsuki, une blessure fait parfois sortir des ishi-mushi.
        self.mushi_infested_hurt(id);
        // Le coup fait vibrer (ENTITY_DAMAGE).
        if let Some(at) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) {
            self.vibrate(at, shared::sasayaki::DAMAGE, Some(crate::sasayaki::Who::Player(id)));
        }
        // L'omamori d'immortalite tenu en main garde en vie (LivingEntity.checkTotemDeathProtection) ; rien ne
        // sauve du vide.
        if !kind.bypasses_invulnerability() && self.clients.get(&id).is_some_and(|c| c.hp <= 0.0) {
            self.omamori_saves(id);
        }
        let Some(c) = self.clients.get_mut(&id) else { return Struck::Hurt };
        if !fresh {
            return Struck::Hurt;
        }
        if kind.knocks() && knock != Vec3::ZERO {
            // L'armure (sa robustesse au recul) et l'attribut de resistance au recul amortissent la poussee ; pas
            // celle d'une explosion, que retient la resistance au souffle (G22).
            let steady = if kind == Dmg::Explosion { 0.0 } else { (items::defense(&c.plain_armor()).2 + c.attrs.value(shared::zokusei::KNOCKBACK_RESISTANCE, 0.0)).min(1.0) };
            let push = knock * shared::physics::ELAN * (1.0 - steady).max(0.0);
            // Le recul s'ajoute a l'elan (LivingEntity.knockback) : la moitie de l'elan au sol reste, plus la poussee ;
            // en l'air, l'elan vertical ne change pas. Le souffle d'une explosion, lui, s'ajoute tout entier.
            let was = c.known;
            let vel = if kind == Dmg::Explosion {
                was + push
            } else {
                Vec3::new(was.x * 0.5 + push.x, if c.on_ground { push.y } else { was.y }, was.z * 0.5 + push.z)
            };
            c.garde.elan(vel.length());
            c.send(ServerMsg::Knock { vel: vel.to_array() });
        }
        let dim = c.dim;
        for o in self.clients.values().filter(|o| o.ready && o.dim == dim) {
            o.send(ServerMsg::PlayerHurt { id, kind: blow });
        }
        Struck::Hurt
    }

    /// Les epines du joueur `id` qu'on vient de frapper, comme dans Minecraft : chaque piece enchantee a
    /// 15 % de chance par niveau de renvoyer de 1 a 5 points, et s'use alors de 2 de plus. Renvoie les degats
    /// a rendre a l'agresseur.
    pub(crate) fn thorns_reply(&mut self, id: u32) -> f64 {
        let rolls: Vec<f64> = (0..8).map(|_| self.rng.d()).collect();
        let Some(c) = self.clients.get_mut(&id) else { return 0.0 };
        let mut total = 0.0;
        for (k, s) in c.armor.iter_mut().enumerate() {
            let Some(st) = s.as_mut() else { continue };
            let level = st.ench.level(shared::ench::THORNS) as f64;
            if level > 0.0 && rolls[2 * k] < 0.15 * level {
                total += 1.0 + 4.0 * rolls[2 * k + 1];
                st.dur = st.dur.saturating_sub(2);
                if st.dur == 0 {
                    *s = None;
                }
                c.inv_dirty = true;
            }
        }
        total
    }

    /// Donne un effet au joueur `id` (regle de cumul de Minecraft). Les effets instantanes agissent tout de
    /// suite ; l'absorption donne ses coeurs dores.
    pub(crate) fn give_effect(&mut self, id: u32, e: fx::Effect) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let amp = e.amp as f64;
        match e.kind {
            fx::INSTANT_HEALTH => {
                c.hp = (c.hp + 4.0 * 2f64.powf(amp)).min(c.max_hp());
                c.stats_dirty = true;
            }
            fx::INSTANT_DAMAGE => {
                self.hurt(id, 6.0 * 2f64.powf(amp), Dmg::Magic, Vec3::ZERO, false, shared::proto::blow::PLAIN);
            }
            kind => {
                if kind == fx::ABSORPTION {
                    // G22 : le plafond est l'absorption max (attribut, 0 sans ecart) plus ce que l'effet y ajoute.
                    let cap = 4.0 * (amp + 1.0) + c.attrs.value(shared::zokusei::MAX_ABSORPTION, 0.0);
                    c.absorb = c.absorb.max(4.0 * (amp + 1.0)).min(cap);
                    c.stats_dirty = true;
                }
                if c.effects.add(e) {
                    c.effects_dirty = true;
                }
            }
        }
    }

    /// L'omamori d'immortalite, dans la main principale d'abord, puis dans l'autre : il se consume ; son porteur
    /// garde un coeur, perd ses effets, et gagne regeneration II (45 s), absorption II (5 s) et resistance au feu
    /// (40 s).
    pub(crate) fn omamori_saves(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let sel = c.sel;
        if c.inv[sel].is_some_and(|st| st.id == items::OMAMORI) {
            c.inv[sel] = None;
        } else if c.offhand.is_some_and(|st| st.id == items::OMAMORI) {
            c.offhand = None;
        } else {
            return false;
        }
        c.inv_dirty = true;
        c.hp = 1.0;
        c.stats_dirty = true;
        let at = c.pos;
        self.clear_effects(id, None);
        self.give_effect(id, fx::Effect::new(fx::REGENERATION, 1, 900));
        self.give_effect(id, fx::Effect::new(fx::ABSORPTION, 1, 100));
        self.give_effect(id, fx::Effect::new(fx::FIRE_RESISTANCE, 0, 800));
        self.sound([at[0].floor() as i32, at[1].floor() as i32 + 1, at[2].floor() as i32], shared::proto::sound::OMAMORI, 0);
        self.emaki_event(id, shared::emaki::ev::TOTEM);
        true
    }

    /// Retire un effet (ou tous, `None`), comme le lait de Minecraft.
    pub(crate) fn clear_effects(&mut self, id: u32, kind: Option<fx::Kind>) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let had_absorb = c.effects.has(fx::ABSORPTION);
        let changed = match kind {
            Some(k) => c.effects.remove(k),
            None => c.effects.clear(),
        };
        if had_absorb && !c.effects.has(fx::ABSORPTION) {
            // L'effet parti, il ne reste que ce que l'absorption max (attribut) garde.
            c.absorb = c.absorb.min(c.attrs.value(shared::zokusei::MAX_ABSORPTION, 0.0));
            c.stats_dirty = true;
        }
        c.effects_dirty |= changed;
    }
}

impl Client {
    /// G20 : sa vie maximale, son attribut plus 4 par niveau de vie renforcee.
    pub(crate) fn max_hp(&self) -> f64 {
        self.attrs.value(shared::zokusei::MAX_HEALTH, 20.0) + self.effects.max_hp() - 20.0
    }

    /// Met le joueur en feu pour `ticks` (s'il ne brule pas deja plus longtemps) ; la Protection contre le
    /// feu raccourcit la brulure de 15 % par niveau porte.
    pub(crate) fn set_fire(&mut self, ticks: i32) {
        if shared::rules::invulnerable(self.mode) {
            return;
        }
        // G22 : la duree du feu de l'attribut (BURNING_TIME), que la Protection contre le feu reduit.
        let keep = (self.attrs.value(shared::zokusei::BURNING_TIME, 1.0) - 0.15 * self.worn(shared::ench::FIRE_PROTECTION) as f64).max(0.0);
        let t = (ticks as f64 * keep).floor() as i32;
        if self.fire < t {
            self.stats_dirty |= self.fire == 0;
            self.fire = t;
        }
    }

    /// Le niveau d'un enchantement sur la piece portee a l'emplacement `slot` (0 tete... 3 pieds).
    pub(crate) fn wearing(&self, slot: usize, e: u8) -> u8 {
        self.armor.get(slot).copied().flatten().map_or(0, |st| st.ench.level(e))
    }

    /// La part d'un degat que l'armure laisse passer ; chaque piece s'use (la Solidite la menage).
    pub(crate) fn armor_reduce(&mut self, dmg: f64, roll: f64) -> f64 {
        use shared::ench as e;
        let (points, toughness, _) = items::defense(&self.plain_armor());
        // G20 : l'armure et la robustesse de ses attributs s'ajoutent a celles de ce qu'il porte.
        let (points, toughness) = (points + self.attrs.value(shared::zokusei::ARMOR, 0.0), toughness + self.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0));
        let wear = items::armor_wear(dmg);
        for (k, s) in self.armor.iter_mut().enumerate() {
            if let Some(st) = s.as_mut().filter(|st| items::armor(st.id).is_some() || shared::apport::habit(st.id).is_some()) {
                // Solidite : la piece ne s'use qu'une fois sur (niveau + 1), a peu pres.
                let spared = ((roll * 7.0 + k as f64 * 0.37).fract()) >= 0.6 + 0.4 / (st.ench.level(e::UNBREAKING) as f64 + 1.0);
                if !spared {
                    st.dur = st.dur.saturating_sub(wear);
                }
                if st.dur == 0 {
                    *s = None;
                }
                self.inv_dirty = true;
            }
        }
        items::mitigate(dmg, points, toughness)
    }
}

#[cfg(test)]
mod effets_tests {
    use super::*;
    use shared::effects as fx;
    use std::sync::mpsc;

    fn join(srv: &mut Server, id: u32, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(id, c);
        rx
    }

    #[test]
    fn health_boost_veil_and_glow() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let _a = join(&mut srv, 1, [8.5, 300.0, 8.5]);
        let b = join(&mut srv, 2, [10.5, 300.0, 8.5]);
        // Vie renforcee II : 28 points au plus ; les soins depassent 20.
        srv.give_effect(1, fx::Effect::new(fx::HEALTH_BOOST, 1, 200));
        srv.give_effect(1, fx::Effect::new(fx::INSTANT_HEALTH, 2, 1));
        assert_eq!(srv.clients[&1].effects.max_hp(), 28.0);
        assert!(srv.clients[&1].hp > 20.0, "{}", srv.clients[&1].hp);
        // L'effet retire, la vie redescend a 20.
        srv.clear_effects(1, Some(fx::HEALTH_BOOST));
        srv.flush();
        assert_eq!(srv.clients[&1].hp, 20.0);
        // Invisible, puis lumineux : l'autre joueur le sait.
        srv.give_effect(1, fx::Effect::new(fx::INVISIBILITY, 0, 200));
        srv.give_effect(1, fx::Effect::new(fx::GLOWING, 0, 200));
        srv.flush();
        let acts: Vec<u8> = b.try_iter().filter_map(|m| if let ServerMsg::PlayerAct { id: 1, act } = m { Some(act) } else { None }).collect();
        assert!(acts.contains(&shared::proto::act::VEIL) && acts.contains(&shared::proto::act::GLOW), "{acts:?}");
        srv.clear_effects(1, Some(fx::INVISIBILITY));
        srv.flush();
        let acts: Vec<u8> = b.try_iter().filter_map(|m| if let ServerMsg::PlayerAct { id: 1, act } = m { Some(act) } else { None }).collect();
        assert_eq!(acts, vec![shared::proto::act::UNVEIL]);
    }
}
