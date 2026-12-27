//! Passages entre les mondes : torii de Yomi, porte celeste de Takamagahara, peche et robe de plumes.
//!
//! Le torii suit la regle des portails : un cadre d'obsidienne dresse (interieur de 2 x 3 au moins),
//! allume au briquet, se remplit d'un voile ; y rester quatre secondes emporte dans l'autre monde.
//! Un pas dans Yomi en vaut huit a la surface, et l'on ressort par le torii le plus proche, ou par
//! un torii neuf si aucun n'attend la.
use shared::terre::Terre;
use super::*;
use shared::blocks::*;
use shared::signal::add;

/// Bit de metadonnee du voile (le bit 0 donne son axe : 0 = X, 1 = Z).
const VEIL: u8 = 2;

fn mul(d: [i32; 3], k: i32) -> [i32; 3] {
    [d[0] * k, d[1] * k, d[2] * k]
}

impl Server {
    /// La demo de la forteresse de Yomi : une vraie forteresse (`shared::toride`), son carrefour de depart sous les
    /// pieds, jetee au-dessus d'un lac de lave.
    pub(crate) fn demo_toride(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let mut f = shared::toride::plan(self.world.graine(), [o[0].div_euclid(16), o[2].div_euclid(16)]);
        let s = f.pieces[0].bb;
        // Le carrefour seize blocs sous le joueur, qui la domine depuis une petite plate-forme.
        f.shift([o[0] - (s.x0 + 9), o[1] - 21 - s.y0, o[2] - (s.z0 + 9) + 12]);
        let r = 56;
        for cz in (o[2] - r).div_euclid(16)..=(o[2] + r).div_euclid(16) {
            for cx in (o[0] - r).div_euclid(16)..=(o[0] + r).div_euclid(16) {
                self.world.ensure((cx, cz));
                self.world.encoded.remove(&(cx, cz));
                let Some(sc) = self.world.chunks.get_mut(&(cx, cz)) else { continue };
                for lz in 0..16 {
                    for lx in 0..16 {
                        for y in (o[1] - 40).max(1)..o[1] + 30 {
                            let i = shared::chunk::idx(lx, y as usize, lz);
                            sc.c.b[i] = if y < o[1] - 30 { ABYSS_ROCK } else if y < o[1] - 27 { LAVA } else { AIR };
                            sc.c.m[i] = 0;
                        }
                    }
                }
                shared::toride::paint(&mut sc.c, &f, cx, cz);
            }
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], shared::ishi::block(shared::ishi::KURO), 0);
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }

    /// D12i : un bastion de Yomi (les etables) devant le joueur, en contrebas, au-dessus d'une mer de lave.
    pub(crate) fn demo_onigashima(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let b = shared::onigashima::at(shared::onigashima::Variant::Stables, o[0] - 20, o[1] - 24, o[2] + 6, shared::toride::SOUTH, 7);
        // G96 : en generation 4, le bastion de Minecraft (`shiro`), depuis le creux des etables.
        let seed = shared::gen::Seed::new(self.world.seed, self.world.gen);
        let b4 = (self.world.gen >= 4).then(|| {
            let start = shared::kumitate::Part { id: 74, origin: [o[0] - 20, o[1] - 24, o[2] + 6], rot: 0, depth: 0 };
            shared::onigashima::Bastion4::of(shared::shiro::grow(&mut shared::util::Rng::new(7), start))
        });
        let (lo, hi) = match &b4 {
            Some(b) => ([b.lo[0], b.lo[2]], [b.hi[0], b.hi[2]]),
            None => ([o[0] - 32, o[2] - 16], [o[0] + 32, o[2] + 64]),
        };
        for cz in lo[1].div_euclid(16)..=hi[1].div_euclid(16) {
            for cx in lo[0].div_euclid(16)..=hi[0].div_euclid(16) {
                self.world.ensure((cx, cz));
                self.world.encoded.remove(&(cx, cz));
                let Some(sc) = self.world.chunks.get_mut(&(cx, cz)) else { continue };
                for lz in 0..16 {
                    for lx in 0..16 {
                        for y in (o[1] - 40).max(1)..o[1] + 30 {
                            let i = shared::chunk::idx(lx, y as usize, lz);
                            sc.c.b[i] = if y < o[1] - 30 { ABYSS_ROCK } else if y < o[1] - 25 { LAVA } else { AIR };
                            sc.c.m[i] = 0;
                        }
                    }
                }
                match &b4 {
                    Some(b4) => shared::onigashima::paint4(&mut sc.c, b4, seed, cx, cz),
                    None => shared::onigashima::paint(&mut sc.c, &b, seed, cx, cz),
                }
            }
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], shared::ishi::block(shared::ishi::SUMI_POLI), 0);
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }

    fn is_block(&self, p: [i32; 3], b: B) -> bool {
        self.world.get(p).is_some_and(|x| x.0 == b)
    }

    /// Interieur du cadre d'obsidienne qui contient la case `p`, dans l'axe donne, s'il est complet.
    fn torii_interior(&self, p: [i32; 3], axis: u8) -> Option<Vec<[i32; 3]>> {
        let d = if axis == 0 { [1, 0, 0] } else { [0, 0, 1] };
        let up = [0, 1, 0];
        // Coin bas de l'interieur.
        let mut o = p;
        for _ in 0..22 {
            if !self.is_block(add(o, [0, -1, 0]), AIR) {
                break;
            }
            o = add(o, [0, -1, 0]);
        }
        for _ in 0..22 {
            if !self.is_block(add(o, mul(d, -1)), AIR) {
                break;
            }
            o = add(o, mul(d, -1));
        }
        let w = (0..22).take_while(|i| self.is_block(add(o, mul(d, *i)), AIR)).count() as i32;
        let h = (0..22).take_while(|j| self.is_block(add(o, mul(up, *j)), AIR)).count() as i32;
        if !(2..=21).contains(&w) || !(3..=21).contains(&h) {
            return None;
        }
        let mut cells = Vec::new();
        for i in 0..w {
            let col = add(o, mul(d, i));
            if !self.is_block(add(col, [0, -1, 0]), OBSIDIAN) || !self.is_block(add(col, mul(up, h)), OBSIDIAN) {
                return None;
            }
            for j in 0..h {
                let q = add(col, mul(up, j));
                if !self.is_block(q, AIR) {
                    return None;
                }
                cells.push(q);
            }
        }
        for j in 0..h {
            let row = add(o, mul(up, j));
            if !self.is_block(add(row, mul(d, -1)), OBSIDIAN) || !self.is_block(add(row, mul(d, w)), OBSIDIAN) {
                return None;
            }
        }
        Some(cells)
    }

    /// Allume le torii dont `inside` est une case interieure. Renvoie vrai si le voile s'est leve.
    pub(crate) fn light_torii(&mut self, inside: [i32; 3]) -> bool {
        // Le torii relie le Japon et Yomi : ailleurs (Takamagahara, les autres pays), rien ne s'allume.
        if shared::terre::jumeau(self.dim).is_none() || !self.is_block(inside, AIR) {
            return false;
        }
        for axis in 0..2u8 {
            if let Some(cells) = self.torii_interior(inside, axis) {
                for c in cells {
                    self.world.set(c, ABYSS_PORTAL, VEIL | axis);
                }
                return true;
            }
        }
        false
    }

    /// Un voile ne tient que borde d'obsidienne ou d'autres voiles : cadre brise, il se dissipe.
    pub(crate) fn veil_holds(&self, p: [i32; 3], m: u8) -> bool {
        let d = if m & 1 == 0 { [1, 0, 0] } else { [0, 0, 1] };
        [[0, 1, 0], [0, -1, 0], d, mul(d, -1)].iter().all(|e| match self.world.get(add(p, *e)) {
            Some((OBSIDIAN, _)) | None => true,
            Some((ABYSS_PORTAL, qm)) => qm & VEIL != 0,
            _ => false,
        })
    }

    /// Emporte les joueurs restes assez longtemps dans un voile. A appeler une fois par tick, hors de toute dimension.
    pub(crate) fn tick_veils(&mut self) {
        let mut go: Vec<(u32, Terre)> = Vec::new();
        // Les mondes ou quelqu'un se tient : un voile n'emporte que des joueurs.
        let mut mondes: Vec<Terre> = self.clients.values().filter(|c| c.ready && !c.dead).map(|c| c.dim).collect();
        mondes.sort_unstable();
        mondes.dedup();
        // Aucun voile n'a de pouvoir sur la Terre.
        mondes.retain(|d| !shared::terre::globe(*d));
        for dim in mondes {
            self.enter(dim);
            // Ceux qui entrent dans un voile : il bruisse (block.portal.trigger).
            let mut entres: Vec<[i32; 3]> = Vec::new();
            let mut attend: Vec<[f64; 3]> = Vec::new();
            for (id, c) in self.clients.iter_mut().filter(|(_, c)| c.ready && !c.dead && c.dim == dim) {
                let feet = [c.pos[0].floor() as i32, (c.pos[1] + 0.2).floor() as i32, c.pos[2].floor() as i32];
                let inside = [feet, add(feet, [0, 1, 0])].iter().any(|q| self.world.get(*q).is_some_and(|(b, m)| shared::portail::voile(b, m)));
                if !inside {
                    // Hors du voile, le compteur retombe ; apres un voyage, il faut d'abord en sortir.
                    c.veil_t = 0.0;
                } else if c.veil_t >= 0.0 {
                    if c.veil_t == 0.0 {
                        entres.push(feet);
                    }
                    c.veil_t += DT;
                    attend.push(c.pos);
                    // Les regles delai_torii (80 ticks) et delai_torii_creatif (0).
                    let rule = if c.mode == shared::rules::CREATIVE { shared::gamerules::PORTAL_CREATIVE_DELAY } else { shared::gamerules::PORTAL_DEFAULT_DELAY };
                    let delay = (self.game.get(rule) as f64 / 20.0).max(DT);
                    if c.veil_t >= delay {
                        go.push((*id, dim));
                    }
                }
            }
            // Pendant que l'on attend dans un portail, l'autre cote se prepare.
            if shared::portail::relie(dim) {
                for p in attend {
                    self.preparer_passage(p);
                }
            }
            for p in entres {
                self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_TORII_ENTREE);
            }
        }
        for (id, from) in go {
            self.enter(from);
            // Parti avec un compagnon de voyage ce meme tick : il est deja de l'autre cote.
            let Some(c) = self.clients.get(&id).filter(|c| c.dim == from) else { continue };
            if self.portail_sous(c.pos) {
                self.franchir(id);
                continue;
            }
            // Le torii relie le Japon et son Yomi.
            let Some(to) = shared::terre::jumeau(from) else { continue };
            self.travel(id, to);
            if let Some(c) = self.clients.get_mut(&id) {
                // Negatif : arrive dans un voile, on n'est pas remporte tant qu'on n'en est pas sorti.
                c.veil_t = -1.0;
            }
            if let Some(c) = self.clients.get(&id) {
                let p = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32];
                self.enter(to);
                self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_TORII_VOYAGE);
            }
        }
    }

    /// Trouve le torii le plus proche de (x, z) dans la dimension active, ou en dresse un neuf.
    /// Renvoie la position ou poser le voyageur, dans le voile.
    pub(crate) fn arrive_torii(&mut self, x: i32, z: i32) -> [f64; 3] {
        // On cherche a 128 blocs a la surface, a 16 a Yomi (PortalForcer.findClosestPortalPosition). Les chunks tout
        // pres sont charges, ou crees ; plus loin, seulement ceux qui existent deja (charges ou sauves) : un torii
        // ne se trouve pas dans un chunk que personne n'a vu.
        let radius = if self.dim == shared::terre::JAPON { 128 } else { 16 };
        let near = 16;
        for cz in (z - radius) >> 4..=(z + radius) >> 4 {
            for cx in (x - radius) >> 4..=(x + radius) >> 4 {
                let close = (cx << 4) + 15 >= x - near && cx << 4 <= x + near && (cz << 4) + 15 >= z - near && cz << 4 <= z + near;
                if close || self.world.chunks.contains_key(&(cx, cz)) || self.world.on_disk((cx, cz)) {
                    self.world.ensure((cx, cz));
                }
            }
        }
        // Le voile le plus proche (les lieux recenses), pris par sa case la plus basse.
        let mut best: Option<(i32, i32, [i32; 3], u8)> = None;
        for cz in (z - radius) >> 4..=(z + radius) >> 4 {
            for cx in (x - radius) >> 4..=(x + radius) >> 4 {
                let Some(list) = self.world.pois.get(&(cx, cz)) else { continue };
                for p in list {
                    if (p[0] - x).abs() > radius || (p[2] - z).abs() > radius || !(2..H as i32 - 2).contains(&p[1]) {
                        continue;
                    }
                    if let Some((ABYSS_PORTAL, m)) = self.world.get(*p) {
                        let d2 = (p[0] - x).pow(2) + (p[2] - z).pow(2);
                        if best.is_none_or(|b| (d2, p[1]) < (b.0, b.1)) {
                            best = Some((d2, p[1], *p, m));
                        }
                    }
                }
            }
        }
        let best = best.map(|(d2, _, p, m)| (d2, p, m));
        if let Some((_, p, m)) = best {
            // Ancien portail d'un seul bloc : on arrive a cote.
            let off = if m & VEIL != 0 { 0.5 } else { -0.5 };
            return [p[0] as f64 + off, p[1] as f64 + 0.05, p[2] as f64 + 0.5];
        }
        // Aucun : on dresse un torii de 4 x 5, sur une dalle si le sol manque.
        let y = self.arrival_y(x, z);
        for i in -1..=2 {
            for j in -1..=3 {
                let frame = i == -1 || i == 2 || j == -1 || j == 3;
                self.world.set([x + i, y + j, z], if frame { OBSIDIAN } else { ABYSS_PORTAL }, if frame { 0 } else { VEIL });
            }
            for side in [-1, 1] {
                let floor = [x + i, y - 1, z + side];
                if !self.world.get(floor).is_some_and(|(b, m)| blocks::solid(b, m)) {
                    self.world.set(floor, OBSIDIAN, 0);
                }
                for j in 0..3 {
                    let q = [x + i, y + j, z + side];
                    if !self.is_block(q, AIR) {
                        self.world.set(q, AIR, 0);
                    }
                }
            }
        }
        [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5]
    }

    /// Deplace un joueur a la surface du monde courant, en (x, z).
    pub(crate) fn warp(&mut self, id: u32, x: i32, z: i32) {
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.world.ensure(((x >> 4) + dx, (z >> 4) + dz));
            }
        }
        let y = self.arrival_y(x, z);
        self.place_player(id, [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5]);
    }

    fn place_player(&mut self, id: u32, pos: [f64; 3]) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.pos = pos;
            c.prev = pos;
            c.fall_peak = pos[1];
            c.moved = true;
            c.send(ServerMsg::Teleport { pos });
        }
    }

    /// Porte celeste : de l'ile du Ryujin a celle de la pagode, et retour. Dans la generation 2, les portes du cercle
    /// menent a 1024 blocs dans leur direction, sur la plus haute terre trouvee (un ilot s'il n'y en a pas), ou une
    /// porte du retour attend dix blocs plus haut ; les portes lointaines ramenent sur l'ile du Ryujin.
    pub(crate) fn use_gateway(&mut self, id: u32) {
        self.emaki_event(id, shared::emaki::ev::GATEWAY);
        if let Some(c) = self.clients.get(&id) {
            let p = Vec3::from(c.pos);
            self.sound([p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32], shared::proto::sound::BLOC, shared::proto::sound::BLOC_PORTE_CELESTE_VOYAGE);
        }
        let seed = self.world.graine();
        if seed.deep() {
            self.use_far_gateway(id, seed);
            return;
        }
        let Some(c) = self.clients.get(&id) else { return };
        let far = Vec3::new(c.pos[0], 0.0, c.pos[2]).length() > 150.0;
        let (x, z) = if far { (0, -6) } else { (gen::PAGODA[0], gen::PAGODA[1] - 11) };
        self.warp(id, x, z);
        self.info(id, if far { "Retour sur l'ile du Ryujin" } else { "L'ile de la pagode celeste" });
    }

    fn use_far_gateway(&mut self, id: u32, seed: gen::Seed) {
        let Some(c) = self.clients.get(&id) else { return };
        let here = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32];
        if Vec3::new(c.pos[0], 0.0, c.pos[2]).length() > 600.0 {
            self.warp(id, 0, -6);
            self.info(id, "Retour sur l'ile du Ryujin");
            return;
        }
        let ([x, z], top) = shared::takama::exit_target(seed, here);
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.world.ensure(((x >> 4) + dx, (z >> 4) + dz));
            }
        }
        // Pas de terre : un ilot neuf (EndIslandFeature), a 75 de haut.
        let y = match top {
            Some(y) => y,
            None => {
                let mut f = self.rng.range(0, 3) as f32 + 4.0;
                let mut i = 0;
                while f > 0.5 {
                    let n = f.ceil() as i32;
                    for ddz in -n..=n {
                        for ddx in -n..=n {
                            if (ddx * ddx + ddz * ddz) as f32 <= (f + 1.0).powi(2) {
                                self.world.set([x + ddx, 75 - i, z + ddz], ZENITH_STONE, 0);
                            }
                        }
                    }
                    f -= self.rng.range(0, 2) as f32 + 0.5;
                    i += 1;
                }
                75
            }
        };
        // La porte du retour, dix blocs au-dessus du sol, dans son cadre de roche-mere.
        let g = [x, y + 10, z];
        if !self.world.get(g).is_some_and(|(b, _)| b == GATEWAY) {
            self.sound(g, shared::proto::sound::BLOC, shared::proto::sound::BLOC_PORTE_CELESTE);
            for dy in -2..=2i32 {
                for dz in -1..=1i32 {
                    for dx in -1..=1i32 {
                        let (fx, fy, fz, far) = (dx == 0, dy == 0, dz == 0, dy.abs() == 2);
                        let b = if fx && fy && fz {
                            GATEWAY
                        } else if (far && fx && fz) || ((fx || fz) && !far && !fy) {
                            BEDROCK
                        } else {
                            AIR
                        };
                        self.world.set([g[0] + dx, g[1] + dy, g[2] + dz], b, 0);
                    }
                }
            }
        }
        self.place_player(id, [x as f64 + 1.5, y as f64 + 1.05, z as f64 + 0.5]);
        self.info(id, "Les terres celestes lointaines");
    }

    /// Peche celeste : transporte a quelques pas, sur un sol ferme (seize essais, sinon rien).
    pub(crate) fn blink(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let o = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32];
        for _ in 0..16 {
            let (x, z) = (o[0] + self.rng.range(-8, 9), o[2] + self.rng.range(-8, 9));
            let spot = (o[1] - 8..=o[1] + 8).rev().find(|&y| {
                self.world.get([x, y - 1, z]).is_some_and(|(b, m)| blocks::solid(b, m)) && self.is_block([x, y, z], AIR) && self.is_block([x, y + 1, z], AIR)
            });
            if let Some(y) = spot {
                if (x, y, z) != (o[0], o[1], o[2]) {
                    self.place_player(id, [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5]);
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::mobs as mk;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=12 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    /// Dresse un cadre d'obsidienne dont l'interieur fait `w` x `h`, coin bas en `o`, dans l'axe X.
    fn frame(srv: &mut Server, o: [i32; 3], w: i32, h: i32) {
        for i in -1..=w {
            for j in -1..=h {
                if i == -1 || i == w || j == -1 || j == h {
                    srv.world.set([o[0] + i, o[1] + j, o[2]], OBSIDIAN, 0);
                }
            }
        }
    }

    /// G4 : un feu qui nait dans le cadre leve le voile (BaseFireBlock.onPlace) ; a la surface, on arrive au torii le
    /// plus proche dans 128 blocs, s'il est dans un chunk deja la.
    #[test]
    fn fire_lights_the_torii_and_arrivals_look_far() {
        let (mut srv, c) = lab();
        let o = [c[0], c[1] + 1, c[2]];
        frame(&mut srv, o, 2, 3);
        srv.place_fire([o[0] + 1, o[1] + 2, o[2]], 0);
        assert_eq!(srv.world.get(o), Some((ABYSS_PORTAL, 2)));
        // Un second torii, a cent blocs.
        srv.world.ensure((6, 0));
        let far = [o[0] + 100, o[1], o[2]];
        for i in -1..=2 {
            for j in -1..=3 {
                srv.world.set([far[0] + i, far[1] + j, far[2]], AIR, 0);
            }
        }
        frame(&mut srv, far, 2, 3);
        assert!(srv.light_torii(far));
        let at = srv.arrive_torii(o[0] + 70, o[2]);
        assert!((at[0] - far[0] as f64).abs() < 3.0 && (at[1] - far[1] as f64).abs() < 1.0, "{at:?}");
    }

    #[test]
    fn torii_lights_only_when_complete() {
        let (mut srv, c) = lab();
        let o = [c[0], c[1] + 1, c[2]];
        frame(&mut srv, o, 2, 3);
        // Un bloc manque au cadre : rien ne s'allume.
        srv.world.set([o[0] + 2, o[1] + 1, o[2]], AIR, 0);
        assert!(!srv.light_torii(o));
        srv.world.set([o[0] + 2, o[1] + 1, o[2]], OBSIDIAN, 0);
        assert!(srv.light_torii([o[0] + 1, o[1] + 2, o[2]]), "n'importe quelle case interieure convient");
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(srv.world.get([o[0] + i, o[1] + j, o[2]]), Some((ABYSS_PORTAL, 2)));
            }
        }
        // Trop petit : interieur de 1 x 3.
        let small = [c[0] - 5, c[1] + 1, c[2] + 4];
        frame(&mut srv, small, 1, 3);
        assert!(!srv.light_torii(small));
        // Dans l'autre axe aussi.
        let turned = [c[0] + 4, c[1] + 1, c[2] - 4];
        for i in -1..=2 {
            for j in -1..=3 {
                if i == -1 || i == 2 || j == -1 || j == 3 {
                    srv.world.set([turned[0], turned[1] + j, turned[2] + i], OBSIDIAN, 0);
                }
            }
        }
        assert!(srv.light_torii(turned));
        assert_eq!(srv.world.get(turned), Some((ABYSS_PORTAL, 3)));

        // Cadre brise : le voile se dissipe de proche en proche.
        srv.world.set([o[0] - 1, o[1], o[2]], AIR, 0);
        srv.run_updates(40);
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(srv.world.get([o[0] + i, o[1] + j, o[2]]).map(|x| x.0), Some(AIR));
            }
        }
        assert_eq!(srv.world.get(turned).map(|x| x.0), Some(ABYSS_PORTAL), "l'autre torii tient toujours");
    }

    #[test]
    fn veil_carries_across_at_one_to_eight() {
        let (mut srv, _) = lab();
        // Un torii a la surface, loin de l'origine, pour voir le rapport des distances.
        srv.world.ensure((5, 2));
        let o = [88, 112, 40];
        for dy in -2..6 {
            for dz in -2..=2 {
                for dx in -2..=3 {
                    srv.world.set([o[0] + dx, o[1] + dy, o[2] + dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        frame(&mut srv, o, 2, 3);
        assert!(srv.light_torii(o));
        let rx = player(&mut srv, [o[0] as f64 + 0.5, o[1] as f64, o[2] as f64 + 0.5]);
        // Trois secondes ne suffisent pas ; quatre, si.
        for _ in 0..(3.0 / DT) as usize {
            srv.tick_veils();
        }
        assert_eq!(srv.clients[&1].dim, 0);
        for _ in 0..(1.2 / DT) as usize {
            srv.tick_veils();
        }
        assert_eq!(srv.clients[&1].dim, 1);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Dimension { dim: 1, .. })));
        let p = srv.clients[&1].pos;
        assert!((p[0] - 11.5).abs() < 0.01 && (p[2] - 5.5).abs() < 0.01, "88 / 8 = 11, 40 / 8 = 5 : arrive en {p:?}");
        // Un torii neuf attend a l'arrivee, voile leve, sur un sol ferme.
        srv.enter(1);
        let feet = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
        assert_eq!(srv.world.get(feet), Some((ABYSS_PORTAL, 2)));
        assert_eq!(srv.world.get([feet[0], feet[1] - 1, feet[2]]).map(|x| x.0), Some(OBSIDIAN));
        assert!(blocks::solid(srv.world.get([feet[0], feet[1] - 1, feet[2] + 1]).unwrap().0, 0));

        // Rester dans le voile d'arrivee ne remporte pas ; en sortir puis y revenir, si.
        for _ in 0..(6.0 / DT) as usize {
            srv.tick_veils();
        }
        assert_eq!(srv.clients[&1].dim, 1);
        srv.clients.get_mut(&1).unwrap().pos[2] += 2.0;
        srv.tick_veils();
        srv.clients.get_mut(&1).unwrap().pos[2] -= 2.0;
        for _ in 0..(4.2 / DT) as usize {
            srv.tick_veils();
        }
        assert_eq!(srv.clients[&1].dim, 0);
        // Retour par le torii d'origine, pas par un neuf.
        let back = srv.clients[&1].pos;
        assert!((back[0] - 88.5).abs() < 1.1 && (back[2] - 40.5).abs() < 0.01, "retour en {back:?}");
    }

    #[test]
    fn yomi_rules_and_ryujin_crystals() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.travel(1, 1);
        let p = srv.clients[&1].pos;
        let feet = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
        // L'eau s'evapore : le seau se vide sans rien poser.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        let ground = [feet[0], feet[1] - 1, feet[2] + 1];
        let above = [ground[0], ground[1] + 1, ground[2]];
        assert!(srv.use_tool(1, ground, above));
        assert_eq!(srv.world.get(above).map(|x| x.0), Some(AIR));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::BUCKET));
        // Un futon y explose au lieu d'offrir le repos.
        srv.world.set(above, BED, 0);
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.sleep(1, above);
        assert_eq!(srv.world.get(above).map(|x| x.0), Some(AIR));
        assert!(srv.clients[&1].hp < 20.0, "l'explosion blesse");
        assert!(srv.clients[&1].home.is_none());

        // Takamagahara : dix cristaux reiseki gardent les aiguilles (le combat est dans mobs::ryujin).
        srv.clients.get_mut(&1).unwrap().hp = 20.0;
        srv.travel(1, 2);
        // Generation 2 : l'arrivee sur la plate-forme d'obsidienne, en (100, 49, 0).
        assert_eq!(srv.clients[&1].pos, [100.5, 49.05, 0.5]);
        assert_eq!(srv.world.get([102, 48, -2]).map(|x| x.0), Some(OBSIDIAN));
        assert_eq!(srv.world.get([100, 51, 0]).map(|x| x.0), Some(AIR));
        for p in &gen::zenith_crystals(srv.world.graine()) {
            srv.world.ensure((p[0] >> 4, p[2] >> 4));
        }
        srv.spawn_cycle();
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::REISEKI).count(), 10);
        // E9b : la cite celeste au navire ; la robe dans sa tokonoma, le tresor celeste dans ses coffres.
        let seed = srv.world.graine();
        let city = (-300..300).flat_map(|cz| (-300..300).map(move |cx| (cx, cz))).find_map(|(cx, cz)| shared::tenku::city(seed, cx, cz).filter(|c| c.ship)).expect("une cite a navire");
        let frame = city.frames[0].0;
        srv.world.ensure((frame[0] >> 4, frame[2] >> 4));
        // G105 : la tokonoma de la generation devient une entite, la robe avec elle.
        srv.settle_hangings();
        assert_eq!(srv.framed_item(frame).map(|s| s.id), Some(items::HAGOROMO));
        let chest = *city.blocks.iter().find(|(_, b)| b.0 == CHEST).unwrap().0;
        srv.world.ensure((chest[0] >> 4, chest[2] >> 4));
        assert!(srv.world.chests[&chest].iter().flatten().count() >= 1);
        // Le souffle du Ryujin se recueille au tokkuri, et sa brume y perd un demi-bloc.
        let at = Vec3::from(srv.clients[&1].pos);
        srv.breath_cloud(at, 3.0, 0.0, 600);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[cl.sel] = Some(Stack::new(items::TOKKURI, 2));
        }
        srv.use_item(1, None);
        assert_eq!(srv.world.clouds[0].radius, 2.5);
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == items::RYUJIN_BREATH));
        srv.world.clouds.clear();

        // Le dragon vaincu, une porte celeste s'ouvre ; elle mene sur une terre lointaine, a plus de 900 blocs dans sa
        // direction, pres d'une porte du retour, et en ramene.
        srv.mobs.iter_mut().find(|m| m.kind == mk::WYRM).unwrap().hp = 0.0;
        for _ in 0..(crate::mobs::ryujin::DEATH_TICKS + 2) {
            srv.tick += 1;
            srv.tick_mobs();
        }
        srv.world.clouds.clear();
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            (cl.dead, cl.hp) = (false, 20.0);
        }
        let gate = shared::ryujin::gateways(srv.world.graine())[0];
        assert_eq!(srv.world.get(gate).map(|x| x.0), Some(GATEWAY));
        srv.clients.get_mut(&1).unwrap().pos = [gate[0] as f64 + 0.5, gate[1] as f64, gate[2] as f64 + 0.5];
        srv.use_item(1, Some((gate, gate)));
        let p = srv.clients[&1].pos;
        assert!(Vec3::from(p).length() > 900.0, "loin : {p:?}");
        assert!(blocks::solid(srv.world.get([p[0].floor() as i32, p[1].floor() as i32 - 1, p[2].floor() as i32]).unwrap().0, 0));
        let back = [p[0].floor() as i32 - 1, p[1].floor() as i32 - 1 + 10, p[2].floor() as i32];
        assert_eq!(srv.world.get(back).map(|x| x.0), Some(GATEWAY), "la porte du retour");
        srv.use_gateway(1);
        assert!(Vec3::from(srv.clients[&1].pos).length() < 120.0);
    }

    #[test]
    fn peach_and_feather_robe() {
        let (mut srv, c) = lab();
        let start = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5];
        let rx = player(&mut srv, start);
        // Peche celeste : on se retrouve ailleurs, a huit blocs au plus, les pieds sur du solide.
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::PEACH, 2));
            cl.hunger = 10.0;
        }
        srv.eat(1);
        let p = srv.clients[&1].pos;
        assert_ne!(p, start);
        assert!((p[0] - start[0]).abs() <= 8.0 && (p[2] - start[2]).abs() <= 8.0);
        assert!(blocks::solid(srv.world.get([p[0].floor() as i32, p[1].floor() as i32 - 1, p[2].floor() as i32]).unwrap().0, 0));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Teleport { .. })));

        // Robe de plumes : sans elle, pas de vol ; avec elle, la chute ne blesse plus (son usure : `hagoromo`).
        srv.on_msg(1, ClientMsg::Glide(true));
        assert!(!srv.clients[&1].gliding);
        srv.clients.get_mut(&1).unwrap().armor[items::BODY as usize] = Some(Stack::new(items::HAGOROMO, 1));
        srv.on_msg(1, ClientMsg::Glide(true));
        assert!(srv.clients[&1].gliding);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.on_ground = false;
            cl.fall_peak = cl.pos[1] + 40.0;
        }
        let pos = srv.clients[&1].pos;
        srv.on_pos(1, pos, 0.0, 0.0, true);
        assert_eq!(srv.clients[&1].hp, 20.0, "atterrissage en douceur");
        assert!(!srv.clients[&1].gliding, "au sol, la robe se replie");
    }
}
