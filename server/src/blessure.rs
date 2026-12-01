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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dmg {
    /// Coup au corps a corps (creature ou joueur).
    Attack,
    Projectile,
    Explosion,
    Fall,
    Lava,
    /// Dans un feu (quand le feu existera).
    #[allow(dead_code)]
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
    /// Degat sans genre (scripts des modes).
    Generic,
}

impl Dmg {
    fn bypasses_armor(self) -> bool {
        matches!(self, Dmg::OnFire | Dmg::Drown | Dmg::Starve | Dmg::Fall | Dmg::Magic | Dmg::Wither | Dmg::Void | Dmg::Generic)
    }

    /// Ni resistance ni enchantements.
    fn bypasses_effects(self) -> bool {
        self == Dmg::Starve
    }

    fn bypasses_invulnerability(self) -> bool {
        self == Dmg::Void
    }

    pub(crate) fn is_fire(self) -> bool {
        matches!(self, Dmg::Lava | Dmg::InFire | Dmg::OnFire)
    }

    /// Ce qui repousse (les autres genres sont dans `no_knockback`).
    fn knocks(self) -> bool {
        matches!(self, Dmg::Attack | Dmg::Projectile | Dmg::Explosion | Dmg::Thorns)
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
        let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
        if c.dead || !(amount > 0.0) || (shared::rules::invulnerable(c.mode) && !kind.bypasses_invulnerability()) {
            return Struck::Missed;
        }
        if kind.is_fire() && c.effects.has(fx::FIRE_RESISTANCE) {
            return Struck::Missed;
        }
        // Encore invulnerable : seule la part qui depasse la blessure precedente passe, sans recul.
        let fresh = c.inv_t <= 0.0 || kind.bypasses_invulnerability();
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
                return Struck::Blocked;
            }
            let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
            c.inv_t = 0.5;
            c.last_dmg = amount;
        }
        let Some(c) = self.clients.get_mut(&id) else { return Struck::Missed };
        let mut d = dealt;
        if !kind.bypasses_armor() {
            d = c.armor_reduce(d, roll);
        }
        if !kind.bypasses_effects() {
            if !kind.bypasses_invulnerability() {
                d *= c.effects.resistance_keep();
            }
            if d > 0.0 && !kind.bypasses_invulnerability() {
                use shared::ench as e;
                let mut points = c.worn(e::PROTECTION);
                if kind == Dmg::Fall {
                    points += 3 * c.worn(e::FEATHER_FALLING);
                }
                d *= 1.0 - 0.04 * points.min(20) as f64;
            }
        }
        // L'absorption part la premiere.
        let soak = d.min(c.absorb).max(0.0);
        c.absorb -= soak;
        c.hp -= d - soak;
        c.stats_dirty = true;
        if !fresh {
            return Struck::Hurt;
        }
        if kind.knocks() && knock != Vec3::ZERO {
            // L'armure (sa robustesse au recul) amortit la poussee.
            let steady = items::defense(&c.armor).2;
            let vel = knock * (1.0 - steady).max(0.0);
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
                c.hp = (c.hp + 4.0 * 2f64.powf(amp)).min(20.0);
                c.stats_dirty = true;
            }
            fx::INSTANT_DAMAGE => {
                self.hurt(id, 6.0 * 2f64.powf(amp), Dmg::Magic, Vec3::ZERO, false, shared::proto::blow::PLAIN);
            }
            kind => {
                if kind == fx::ABSORPTION {
                    c.absorb = c.absorb.max(4.0 * (amp + 1.0));
                    c.stats_dirty = true;
                }
                if c.effects.add(e) {
                    c.effects_dirty = true;
                }
            }
        }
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
            c.absorb = 0.0;
            c.stats_dirty = true;
        }
        c.effects_dirty |= changed;
    }
}

impl Client {
    /// La part d'un degat que l'armure laisse passer ; chaque piece s'use (la Solidite la menage).
    pub(crate) fn armor_reduce(&mut self, dmg: f64, roll: f64) -> f64 {
        use shared::ench as e;
        let (points, toughness, _) = items::defense(&self.armor);
        let wear = items::armor_wear(dmg);
        for (k, s) in self.armor.iter_mut().enumerate() {
            if let Some(st) = s.as_mut().filter(|st| items::armor(st.id).is_some()) {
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
