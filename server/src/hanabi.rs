//! Les hanabi (les regles dans `shared::hanabi`) : le serveur lance les fusees (d'un bloc vise, du lanceur, ou
//! attachees a la robe de plumes), les fait voler et eclater, blesse ce qui est trop pres, et garde le registre des
//! etoiles des fusees dans `hanabi.bin` a cote du monde. Le hidama allume comme le briquet, en se consumant.
use super::*;
use shared::hanabi;

/// Le fichier du registre, a cote du monde.
const FILE: &str = "hanabi.bin";
/// Le genre de projectile que voit le client.
pub(crate) const KIND: shared::mobs::Espece = 18;

/// Une fusee en vol.
pub(crate) struct Rocket {
    id: u32,
    pub(crate) pos: Vec3,
    /// En blocs par tick.
    pub(crate) vel: Vec3,
    age: u32,
    life: u32,
    art: u64,
    owner: Option<u32>,
    /// Le joueur dont elle pousse la robe.
    attached: Option<u32>,
    /// Tiree en biais (lanceur) : elle va droit, sans monter.
    angled: bool,
}

/// La case d'un point.
fn cell_of(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

/// Le registre garde dans la sauvegarde rejoint celui du jeu.
pub(crate) fn load(dir: &Option<PathBuf>) {
    let Some(data) = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(FILE))) else { return };
    for (k, v) in bincode::deserialize::<Vec<(u64, Vec<u64>)>>(&data).unwrap_or_default() {
        hanabi::insert(k, v);
    }
}

impl Server {
    /// Ecrit le registre a cote du monde.
    pub(crate) fn save_hanabi(&self) {
        let Some(dir) = &self.save_dir else { return };
        let list = hanabi::all();
        if list.is_empty() {
            return;
        }
        if let Ok(body) = bincode::serialize(&list) {
            disque::ecrire_en_gardant_plus_tard(dir.join(FILE), body);
        }
    }

    /// Chaque seconde, les motifs nouveaux partent vers les clients qui ne les ont pas.
    pub(crate) fn tell_hanabi(&mut self) {
        let list = hanabi::all();
        for c in self.clients.values_mut().filter(|c| c.ready && c.hanabi_known != list.len()) {
            c.hanabi_known = list.len();
            c.send(ServerMsg::HanabiDesigns { list: list.clone() });
        }
    }

    /// Une fusee part : `vel` en blocs par tick.
    pub(crate) fn launch_rocket(&mut self, pos: Vec3, vel: Vec3, art: u64, owner: Option<u32>, attached: Option<u32>, angled: bool) {
        let id = self.next_drop;
        self.next_drop += 1;
        let life = hanabi::life(hanabi::flight(art), self.rng.range(0, 6) as u32, self.rng.range(0, 7) as u32);
        match attached {
            Some(who) => self.broadcast(ServerMsg::HanabiBoost { who, ticks: life as u16 }, None),
            None => self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: (vel * TPS as f64).to_array(), kind: if angled { KIND + 1 } else { KIND } }, None),
        }
        self.sound(cell_of(pos), shared::proto::sound::HANABI, 0);
        self.rockets.push(Rocket { id, pos, vel, age: 0, life, art, owner, attached, angled });
    }

    /// Les fusees volent et eclatent.
    pub(crate) fn tick_rockets(&mut self) {
        let mut burst = Vec::new();
        for r in self.rockets.iter_mut() {
            r.age += 1;
            if let Some(who) = r.attached {
                match self.clients.get(&who).filter(|c| !c.dead) {
                    Some(c) => r.pos = Vec3::from(c.pos) + Vec3::Y * 0.5,
                    None => r.attached = None,
                }
            } else {
                if !r.angled {
                    r.vel = Vec3::from(hanabi::climb(r.vel.to_array()));
                }
                // Le trajet du tick, par petits pas (une fusee du dokyu fait 1,6 bloc par tick) : le premier bloc
                // ou la premiere creature rencontres l'arretent.
                let steps = (r.vel.length() / 0.25).ceil().max(1.0) as u32;
                let mut next = r.pos;
                let mut stop = None;
                for k in 1..=steps {
                    let p = r.pos + r.vel * (k as f64 / steps as f64);
                    match self.world.get(cell_of(p)) {
                        Some((b, m)) if blocks::solid(b, m) => {
                            stop = Some(true);
                            break;
                        }
                        // Hors des chunks charges, elle attend (sans voler) la fin de sa vie.
                        None => {
                            stop = Some(false);
                            break;
                        }
                        _ => {}
                    }
                    next = p;
                    // Tiree en biais, elle eclate sur la creature ou le joueur qu'elle touche.
                    if r.angled {
                        let hit_mob = self.mobs.iter().any(|m| m.hp > 0.0 && {
                            let (hw, h) = shared::mobs::size(m.kind);
                            (p.x - m.pos.x).abs() < hw + 0.125 && (p.z - m.pos.z).abs() < hw + 0.125 && p.y > m.pos.y - 0.125 && p.y < m.pos.y + h + 0.125
                        });
                        let hit_player = self.clients.iter().any(|(id, c)| Some(*id) != r.owner && !c.dead && c.ready && c.dim == self.dim && (p.x - c.pos[0]).abs() < 0.425 && (p.z - c.pos[2]).abs() < 0.425 && p.y > c.pos[1] - 0.125 && p.y < c.pos[1] + 1.925);
                        if hit_mob || hit_player {
                            stop = Some(true);
                            break;
                        }
                    }
                }
                match stop {
                    Some(true) => {
                        r.pos = next;
                        burst.push(r.id);
                        continue;
                    }
                    Some(false) if next == r.pos => {
                        if r.age >= r.life {
                            burst.push(r.id);
                        }
                        continue;
                    }
                    _ => {}
                }
                r.pos = next;
            }
            if r.age >= r.life {
                burst.push(r.id);
            }
        }
        for id in burst {
            if let Some(i) = self.rockets.iter().position(|r| r.id == id) {
                let r = self.rockets.remove(i);
                self.burst_rocket(r);
            }
        }
    }

    /// L'eclat : la gerbe, le bruit, et le mal qu'elle fait si elle porte des etoiles.
    fn burst_rocket(&mut self, r: Rocket) {
        if r.attached.is_none() {
            self.broadcast(ServerMsg::ProjRemove { id: r.id }, None);
        }
        let stars = hanabi::stars(r.art);
        if stars.is_empty() {
            return;
        }
        self.broadcast(ServerMsg::Hanabi { pos: r.pos.to_array(), stars: stars.iter().map(|s| s.code()).collect() }, None);
        let large = stars.iter().any(|s| s.shape == hanabi::LARGE);
        self.sound(cell_of(r.pos), shared::proto::sound::HANABI, if large { 2 } else { 1 });
        if stars.iter().any(|s| s.twinkle) {
            self.sound(cell_of(r.pos), shared::proto::sound::HANABI, 3);
        }
        let n = stars.len();
        if let Some(who) = r.attached {
            self.blame_msg = Some("fireworks");
            self.hurt_player_as(who, hanabi::blast(n, None), Vec3::ZERO, crate::blessure::Dmg::Explosion);
        }
        // Ce qui est a moins de 5 blocs et que l'eclat voit (a ses pieds ou a mi-hauteur).
        let sees = |world: &World, at: Vec3, feet: Vec3, h: f64| (0..2).any(|k| shared::path::sees(world, at, feet + Vec3::Y * (0.5 * k as f64 * h)));
        let players: Vec<(u32, f64)> = self
            .clients
            .iter()
            .filter(|(id, c)| Some(**id) != r.attached && c.ready && !c.dead && c.dim == self.dim)
            .filter_map(|(id, c)| {
                let p = Vec3::from(c.pos);
                let d = p.distance(r.pos);
                (d <= 5.0 && sees(&self.world, r.pos, p, 1.8)).then_some((*id, d))
            })
            .collect();
        for (id, d) in players {
            let dmg = hanabi::blast(n, Some(d));
            if dmg > 0.0 {
                self.blame_msg = Some("fireworks");
                self.hurt_player_as(id, dmg, Vec3::ZERO, crate::blessure::Dmg::Explosion);
            }
        }
        let mut hurt = Vec::new();
        for i in 0..self.mobs.len() {
            let (pos, kind) = (self.mobs[i].pos, self.mobs[i].kind);
            let d = pos.distance(r.pos);
            if d > 5.0 || self.mobs[i].hp <= 0.0 || shared::mobs::vehicle(kind) || !sees(&self.world, r.pos, pos, shared::mobs::size(kind).1) {
                continue;
            }
            let dmg = hanabi::blast(n, Some(d));
            if dmg > 0.0 {
                let m = &mut self.mobs[i];
                let t = crate::mobs::taken(m, dmg);
                m.hp -= t;
                hurt.push(m.id);
            }
        }
        for id in hurt {
            self.broadcast(ServerMsg::MobHurt { id }, None);
        }
    }

    /// Des hanabi pour la photo : de nuit, des fusees suspendues qui eclatent l'une apres l'autre, de toutes formes.
    pub(crate) fn demo_hanabi(&mut self) {
        let o = Vec3::new(self.spawn[0], self.spawn[1], self.spawn[2]);
        let designs: [(u8, u16, u16, bool, bool); 6] = [
            (hanabi::LARGE, 1 << 14 | 1 << 4, 1 << 0, true, false),
            (hanabi::STAR, 1 << 4 | 1 << 1, 0, false, true),
            (hanabi::BURST, 1 << 3 | 1 << 9, 1 << 11, true, false),
            (hanabi::MASK, 1 << 6 | 1 << 2, 0, false, false),
            (hanabi::SMALL, 1 << 5 | 1 << 13, 1 << 4, false, true),
            (hanabi::LARGE, 1 << 10 | 1 << 6, 1 << 14, false, false),
        ];
        for k in 0..24u32 {
            let (shape, colors, fades, trail, twinkle) = designs[k as usize % designs.len()];
            let star = hanabi::Star { shape, colors, fades, trail, twinkle, palette: 0, figure: 0 }.code();
            let art = hanabi::register(1, &[star]);
            let x = ((k * 7) % 5) as f64 * 7.0 - 14.0;
            let at = o + Vec3::new(x, 18.0 + (k % 3) as f64 * 5.0, 12.0 + (k % 2) as f64 * 5.0);
            self.world.ensure(((at.x.floor() as i32) >> 4, (at.z.floor() as i32) >> 4));
            let id = self.next_drop;
            self.next_drop += 1;
            self.rockets.push(Rocket { id, pos: at, vel: Vec3::ZERO, age: 0, life: 160 + k * 9, art, owner: None, attached: None, angled: true });
        }
        self.time = 18000.0 / 24000.0;
    }

    /// Le clic droit d'une fusee ou d'un hidama : vrai s'il a servi.
    pub(crate) fn hanabi_use(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        let creative = c.mode == shared::rules::CREATIVE;
        let (gliding, look, pos) = (c.gliding, Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()), Vec3::from(c.pos));
        // Le hanabi vert tire au sort l'une de ses neuf figures.
        let st = if st.id == shared::apport::HANABI_VERT {
            Stack { art: hanabi::register(2, &[hanabi::verte(self.rng.range(0, 9) as u8).code()]), ..st }
        } else {
            st
        };
        let fusee = matches!(st.id, items::HANABI | shared::apport::HANABI_VERT);
        let used = match (st.id, target) {
            // Sur un bloc : elle part de la face visee, droit vers le ciel.
            (_, Some((at, place))) if fusee && self.in_reach(id, at) => {
                let face = Vec3::new((at[0] + place[0]) as f64 * 0.5 + 0.5, (at[1] + place[1]) as f64 * 0.5 + 0.5, (at[2] + place[2]) as f64 * 0.5 + 0.5);
                let start = face + Vec3::new(place[0] as f64 - at[0] as f64, place[1] as f64 - at[1] as f64, place[2] as f64 - at[2] as f64) * 0.15;
                let jitter = Vec3::new((self.rng.d() - 0.5) * 0.002, 0.05, (self.rng.d() - 0.5) * 0.002);
                self.launch_rocket(start, jitter, st.art, Some(id), None, false);
                true
            }
            // En vol : elle s'attache a la robe et la pousse.
            (_, None) if fusee && gliding => {
                self.launch_rocket(pos, look, st.art, Some(id), Some(id), false);
                true
            }
            // Le hidama : une bougie, un explosif, un torii d'obsidienne, sinon un feu (FireChargeItem.useOn).
            (items::HIDAMA, Some((at, place))) if self.in_reach(id, at) && self.world.bloc_de(at) != shared::apport::PIECE => {
                let Some((b, m)) = self.world.get(at) else { return false };
                let lit = if self.light_candle(at) {
                    true
                } else if b == blocks::EXPLOSIVE && m == 0 {
                    self.prime(at, 4.0);
                    true
                } else {
                    (b == blocks::OBSIDIAN && self.light_torii(place)) || self.ignite(place)
                };
                if lit {
                    self.sound(place, shared::proto::sound::HANABI, 4);
                }
                lit
            }
            _ => false,
        };
        if used && !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                let art = if st.id == shared::apport::HANABI_VERT { 0 } else { st.art };
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, art, ..st });
                c.inv_dirty = true;
            }
        }
        used
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn star(colors: u16, shape: u8) -> u64 {
        hanabi::Star { shape, colors, ..Default::default() }.code()
    }

    /// D13n : lancee d'un bloc, elle monte, eclate a la fin de sa vie, blesse a 5 blocs ; sans etoile, rien ; en vol
    /// elle s'attache et blesse qui elle pousse ; le hidama allume et se consume ; le registre part vers le client.
    #[test]
    fn rockets_fly_burst_and_push() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, y as f64, -2.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let art = hanabi::register(1, &[star(1 << 14, hanabi::LARGE), star(1 << 4, hanabi::SMALL)]);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack { art, ..Stack::new(items::HANABI, 3) });
        srv.on_msg(1, ClientMsg::Use { target: Some(([0, y - 1, 0], [0, y, 0])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        assert_eq!(srv.rockets.len(), 1);
        let life = srv.rockets[0].life;
        assert!((20..=31).contains(&life));
        let start = srv.rockets[0].pos;
        let mut top = start;
        for _ in 0..life {
            top = srv.rockets.first().map_or(top, |r| r.pos);
            srv.tick += 1;
            srv.tick_rockets();
        }
        assert!(srv.rockets.is_empty(), "elle a eclate");
        assert!(top.y - start.y > 10.0, "elle est montee : {}", top.y - start.y);
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Hanabi { stars, .. } if stars.len() == 2)));
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::HANABI, pitch: 2, .. })));
        assert_eq!(srv.clients[&1].hp, 20.0, "eclatee haut, elle ne blesse personne");
        // Eclatee tout pres (contre un plafond) : 9 x racine((5 - d) / 5).
        srv.world.set([0, y + 3, 0], blocks::STONE, 0);
        srv.clients.get_mut(&1).unwrap().pos = [0.5, y as f64, 0.5];
        srv.on_msg(1, ClientMsg::Use { target: Some(([0, y - 1, 0], [0, y, 0])), hit: [128; 3] });
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_rockets();
        }
        assert!(srv.rockets.is_empty());
        let hp = srv.clients[&1].hp;
        assert!(hp < 20.0 && hp > 11.0, "{hp}");
        // En vol a la robe : elle s'attache, pousse, et blesse son porteur de 9 en eclatant.
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.hp = 20.0;
            c.inv_t = 0.0;
            c.gliding = true;
            c.pos = [0.5, y as f64 + 30.0, 0.5];
            c.armor[items::BODY as usize] = Some(Stack::new(items::HAGOROMO, 1));
        }
        srv.tick += 100;
        srv.on_msg(1, ClientMsg::Use { target: None, hit: [128; 3] });
        assert!(srv.rockets[0].attached == Some(1));
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_rockets();
        }
        assert!(srv.rockets.is_empty());
        assert!(srv.clients[&1].hp <= 20.0 - 9.0 * 0.5, "{}", srv.clients[&1].hp);
        // Une fusee sans etoile ne fait aucun mal, ni gerbe.
        let hp = srv.clients[&1].hp;
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack { art: 2, ..Stack::new(items::HANABI, 1) });
        srv.tick += 100;
        srv.on_msg(1, ClientMsg::Use { target: None, hit: [128; 3] });
        assert_eq!(srv.clients[&1].inv[0], None);
        for _ in 0..60 {
            srv.tick += 1;
            srv.tick_rockets();
        }
        assert_eq!(srv.clients[&1].hp, hp);
        // Le hidama allume un feu et se consume.
        srv.clients.get_mut(&1).unwrap().gliding = false;
        srv.clients.get_mut(&1).unwrap().pos = [0.5, y as f64, -2.5];
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::HIDAMA, 2));
        srv.on_msg(1, ClientMsg::Use { target: Some(([2, y - 1, 0], [2, y, 0])), hit: [128; 3] });
        assert_eq!(srv.world.get([2, y, 0]).map(|x| x.0), Some(blocks::FIRE));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        // Le registre part vers le client.
        let (tx2, rx2) = std::sync::mpsc::channel();
        let mut c2 = Client::new(tx2, [4.5, y as f64, 0.5]);
        c2.ready = true;
        srv.clients.insert(2, c2);
        srv.tell_hanabi();
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::HanabiDesigns { list } if list.iter().any(|(k, _)| *k == art & !3))));
        // La vitrine : ses fusees eclatent toutes, l'une apres l'autre.
        srv.demo_hanabi();
        let n = srv.rockets.len();
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_rockets();
        }
        assert_eq!((n, srv.rockets.len()), (24, 0));
        assert_eq!(rx2.try_iter().filter(|m| matches!(m, ServerMsg::Hanabi { .. })).count(), 24);
    }
}
