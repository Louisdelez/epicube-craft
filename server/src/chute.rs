//! Les blocs qui tombent, comme ceux de Minecraft 26.3 (FallingBlock, FallingBlockEntity) : sable, gravier,
//! enclume, poudre de shikkui (la poudre de beton, qui durcit en shikkui des que l'eau la touche). Sans appui, le bloc attend 2 ticks, puis devient un bloc en chute libre : la pesanteur lui donne
//! 0,04 bloc par tick a chaque tick, l'air le freine de 2 %. Pose au sol, il reprend sa place de bloc si la
//! case le permet ; sinon (une lanterne, un rail...) il tombe en objet. L'enclume blesse ce qu'elle ecrase :
//! 2 points par bloc de chute au-dela du premier, 40 au plus ; elle s'abime parfois en tombant.
use super::*;
use shared::blocks::B;
use shared::physics::d::move_body;

pub struct Falling {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub b: B,
    pub m: u8,
    /// Ticks de chute.
    pub time: u32,
    /// Hauteur d'ou il est parti.
    pub top: f64,
    /// Les degats par bloc de chute de ce qu'il ecrase (la pointe d'une concretion ; zero : aucun).
    pub hurt: f64,
    /// Un explosif amorce : le reste de sa meche, en secondes. Il ne se repose jamais, il eclate.
    pub fuse: Option<f64>,
}

/// Les blocs qui tombent.
pub fn falls(b: B) -> bool {
    matches!(b, blocks::SAND | blocks::AKASUNA | blocks::GRAVEL | blocks::ANVIL | blocks::RYU_TAMA) || shared::dyes::powder_color(b).is_some() || shared::hakkutsu::is(b) || shared::apport::tombe(b)
}

/// Une case ou un bloc peut tomber (`FallingBlock.isFree`) : l'air, un fluide, ce qui se remplace.
pub fn free(b: B) -> bool {
    matches!(b, blocks::AIR | blocks::WATER | blocks::LAVA) || items::replaceable(b)
}

impl Server {
    /// La poudre de shikkui en `p` touche-t-elle l'eau (ConcretePowderBlock.touchesLiquid) ? Au-dessus ou sur un
    /// cote ; l'eau qui passe dessous ne compte pas.
    pub(crate) fn powder_wet(&self, p: [i32; 3]) -> bool {
        [[0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d| self.world.water([p[0] + d[0], p[1] + d[1], p[2] + d[2]]))
    }

    /// Le bloc `b` en `p` part en chute libre.
    pub(crate) fn start_fall(&mut self, p: [i32; 3], b: B, m: u8) {
        self.start_fall_hurting(p, b, m, 0.0);
    }

    /// Le bloc `b` en `p` part en chute libre, et blessera de `hurt` par bloc de chute ce qu'il ecrase.
    pub(crate) fn start_fall_hurting(&mut self, p: [i32; 3], b: B, m: u8, hurt: f64) {
        self.world.set(p, blocks::AIR, 0);
        let id = self.next_drop;
        self.next_drop += 1;
        let pos = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        self.broadcast(ServerMsg::FallingSpawn { id, pos: pos.to_array(), b, m }, None);
        self.world.falling.push(Falling { id, pos, vel: Vec3::ZERO, b, m, time: 0, top: pos.y, hurt, fuse: None });
    }

    /// Une charge d'explosif amorcee en `pos`, lancee a `vel`, qui eclate dans `fuse` secondes.
    pub(crate) fn start_primed(&mut self, pos: Vec3, vel: Vec3, fuse: f64) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::FallingSpawn { id, pos: pos.to_array(), b: blocks::EXPLOSIVE, m: 1 }, None);
        self.world.falling.push(Falling { id, pos, vel, b: blocks::EXPLOSIVE, m: 1, time: 0, top: pos.y, hurt: 0.0, fuse: Some(fuse) });
    }

    pub(crate) fn tick_falling(&mut self) {
        if self.world.falling.is_empty() {
            return;
        }
        let mut list = std::mem::take(&mut self.world.falling);
        let mut gone = Vec::new();
        let mut booms: Vec<(u32, Vec3)> = Vec::new();
        let mut moved: Vec<(u32, Vec3)> = Vec::new();
        for f in list.iter_mut() {
            f.time += 1;
            // La charge amorcee : la pesanteur, l'air, un rebond amorti au sol (PrimedTnt.tick) ; sa meche brule.
            if let Some(fuse) = f.fuse.as_mut() {
                *fuse -= DT;
                f.vel.y -= shared::physics::G * DT;
                // Le courant l'emporte, comme tout ce qui flotte (0,014 bloc par tick a chaque tick).
                f.vel += shared::physics::fluid_flow(&self.world, f.pos.x.floor() as i32, (f.pos.y + 0.1).floor() as i32, f.pos.z.floor() as i32) * 5.6 * DT;
                let before = f.pos;
                let r = move_body(&self.world, &mut f.pos, &mut f.vel, 0.49, 0.98, 0.0, DT);
                f.vel *= 0.98f64.powf(DT * 20.0);
                if r.on_ground {
                    f.vel.x *= 0.7;
                    f.vel.z *= 0.7;
                    f.vel.y *= -0.5;
                }
                if *fuse <= 0.0 {
                    booms.push((f.id, f.pos));
                } else if f.time % 2 == 0 && f.pos.distance_squared(before) > 1e-6 {
                    moved.push((f.id, f.pos));
                }
                continue;
            }
            f.vel.y -= shared::physics::G * DT;
            f.vel *= 0.98f64.powf(DT * 20.0);
            let from = f.pos.y;
            let r = move_body(&self.world, &mut f.pos, &mut f.vel, 0.49, 0.98, 0.0, DT);
            // La poudre de shikkui s'arrete dans la premiere eau qu'elle rencontre et y durcit, sans couler jusqu'au
            // fond (FallingBlockEntity : `concreteInWater`). Lancee a plus d'un bloc par tick, elle ne saute pas une
            // source d'eau qu'elle aurait traversee d'un coup.
            if shared::dyes::powder_color(f.b).is_some() {
                let (x, z) = (f.pos.x.floor() as i32, f.pos.z.floor() as i32);
                let (top, bottom) = ((from + 0.01).floor() as i32, (f.pos.y + 0.01).floor() as i32);
                let wet = (bottom..=top).rev().find(|&y| self.world.get([x, y, z]).is_some_and(|(b, m)| b == blocks::WATER && (y == bottom || blocks::fluid_source(b, m))));
                if let Some(y) = wet {
                    f.pos.y = y as f64;
                    gone.push((f.id, f.pos, f.b, f.m, true, f.top - f.pos.y, f.hurt));
                    continue;
                }
            }
            if !r.on_ground {
                if f.time > 600 || f.pos.y < shared::terre::sous_tout(self.dim, 64.0) {
                    gone.push((f.id, f.pos, f.b, f.m, false, 0.0, 0.0));
                }
                continue;
            }
            let cell = [f.pos.x.floor() as i32, (f.pos.y + 0.01).floor() as i32, f.pos.z.floor() as i32];
            let here = self.world.get(cell).map_or(blocks::STONE, |x| x.0);
            let below = self.world.get([cell[0], cell[1] - 1, cell[2]]).map_or(blocks::STONE, |x| x.0);
            // La concretion qui tombe ne se repose pas : elle se brise et se ramasse.
            let lands = free(here) && !free(below) && !shared::shonyu::is_spike(f.b);
            gone.push((f.id, f.pos, f.b, f.m, lands, f.top - f.pos.y, f.hurt));
        }
        let ids: HashSet<u32> = gone.iter().map(|g| g.0).chain(booms.iter().map(|b| b.0)).collect();
        list.retain(|f| !ids.contains(&f.id));
        list.append(&mut self.world.falling);
        self.world.falling = list;
        for (id, pos) in moved {
            self.broadcast(ServerMsg::FallingSpawn { id, pos: pos.to_array(), b: blocks::EXPLOSIVE, m: 1 }, None);
        }
        for (id, pos) in booms {
            self.broadcast(ServerMsg::FallingRemove { id }, None);
            self.blast = 1;
            self.explode(pos + Vec3::Y * 0.06125, 4.0);
        }
        for (id, pos, b, mut m, lands, fall, hurt) in gone {
            self.broadcast(ServerMsg::FallingRemove { id }, None);
            let cell = [pos.x.floor() as i32, (pos.y + 0.01).floor() as i32, pos.z.floor() as i32];
            // L'enclume s'abime en tombant : 5 % de chance, plus 5 % par bloc de chute au-dela du premier ;
            // endommagee, elle casse.
            let mut broken = false;
            if b == blocks::ANVIL && lands && self.rng.d() < 0.05 + (fall - 1.0).ceil().max(0.0) * 0.05 {
                broken = m >= 2;
                m += 1;
            }
            // L'enclume qui retombe sonne (block.anvil.land) ; brisee, elle se casse (destroy) ; la pointe de shonyu ou
            // d'io-toge se brise.
            if b == blocks::ANVIL && lands && !broken {
                self.sound(cell, shared::proto::sound::ANVIL, 2);
            } else if shared::shonyu::is_spike(b) {
                let tombe = if b == blocks::STALACTITE { shared::proto::sound::BLOC_SHONYU_TOMBE } else { shared::proto::sound::BLOC_IO_TOGE_TOMBE };
                self.sound(cell, shared::proto::sound::BLOC, tombe);
            }
            if broken {
                self.sound(cell, shared::proto::sound::ANVIL, 1);
            } else if shared::hakkutsu::is(b) {
                // Le sable et le gravier a fouiller se brisent en touchant le sol, avec leur objet
                // (BrushableBlock : la chute ne les repose pas).
                self.sound(cell, shared::proto::sound::HAKE, crate::hakkutsu::S_DONE + (b == shared::hakkutsu::HORI_JARI) as u8);
            } else if lands {
                // La poudre de shikkui qui se pose dans l'eau, ou contre elle, durcit (ConcretePowderBlock.onLand).
                let hard = shared::dyes::powder_color(b).filter(|_| self.world.get(cell).is_some_and(|x| x.0 == blocks::WATER) || self.powder_wet(cell));
                // Tombe dans une source, ce qui peut garder l'eau s'en gorge (FallingBlockEntity).
                let source = self.world.get(cell).is_some_and(shared::liquide::pleine);
                match hard {
                    Some(c) => self.world.set(cell, shared::dyes::concrete(c), 0),
                    None => self.world.set(cell, b, m),
                };
                if source {
                    self.world.set_wet(cell, true);
                }
            } else {
                self.spawn_drop(pos + Vec3::Y * 0.4, Vec3::ZERO, Stack::new(b as shared::items::Id, 1), 0.5);
            }
            // L'enclume ecrase : 2 points par bloc de chute au-dela du premier, 40 au plus ; la pointe d'une
            // concretion, sa longueur (six au moins) par bloc.
            let blocks_fallen = (fall - 1.0).ceil();
            let per = if b == blocks::ANVIL { 2.0 } else { hurt };
            if per > 0.0 && blocks_fallen > 0.0 {
                let dmg = (blocks_fallen * per).floor().min(40.0);
                let kind = if shared::shonyu::is_spike(b) { blessure::Dmg::Stalactite } else { blessure::Dmg::FallingBlock };
                let hit = |p: Vec3, hw: f64, h: f64| (p.x - pos.x).abs() < 0.49 + hw && (p.z - pos.z).abs() < 0.49 + hw && p.y < pos.y + 0.98 && p.y + h > pos.y;
                let players: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && hit(Vec3::from(c.pos), c.hw(), c.h())).map(|(id, _)| *id).collect();
                for p in players {
                    self.blame_msg = (b == blocks::ANVIL).then_some("anvil");
                    self.hurt(p, dmg, kind, Vec3::ZERO, false, shared::proto::blow::PLAIN);
                }
                for mob in self.mobs.iter_mut() {
                    let (hw, h) = shared::mobs::size(mob.kind);
                    if hit(mob.pos, hw, h) {
                        let d = crate::mobs::taken(mob, dmg);
                        mob.hp -= d;
                    }
                }
            }
        }
    }
}
