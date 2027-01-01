//! Les tempetes d'Amerique cote serveur (lots T12 et T13) : la grele, le blizzard, l'orage geant, l'ouragan, les tornades
//! et le grand geyser. Ce qu'il fait, et ou, se lit dans `shared::ciel` : les joueurs le calculent aussi, et portent
//! eux-memes leur corps ; ici, on porte les betes et les objets, on blesse, et l'on casse ce qui est sauvage.
use super::*;
use shared::blocks::*;
use shared::ciel;
use shared::usa::merveilles;

/// Au-dela, une tornade n'agite plus rien : personne ne la voit travailler.
const PORTEE: f64 = 160.0;

impl Server {
    /// Le temps qu'il fait en un point du monde actif.
    pub(crate) fn temps_en(&self, x: i32, y: i32, z: i32) -> ciel::Temps {
        if shared::terre::sol(self.dim).is_none() {
            return ciel::Temps::default();
        }
        if shared::terre::globe(self.dim) {
            return if self.dim == shared::terre::GLOBE { self.tempete_terre(Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5)) } else { ciel::Temps::default() };
        }
        let p = shared::gen::pays_at(self.world.graine(), x, z);
        ciel::temps(self.dim, p, self.sky_kind(x, y, z) == meteo::Precip::Snow, self.weather.rain, self.weather.thunder && self.weather.rain, self.time, self.day)
    }

    /// Ce point est-il dehors, sans rien au-dessus de lui ?
    pub(crate) fn dehors(&self, x: f64, y: f64, z: f64) -> bool {
        self.top_solid_any(x.floor() as i32, z.floor() as i32).is_none_or(|t| t < y.floor() as i32 + 1)
    }

    /// Le blizzard gele-t-il ce joueur ? Dehors, loin d'un feu.
    pub(crate) fn transi(&self, p: Vec3) -> bool {
        // Sur la Terre, le froid se compte autrement (`air`).
        if shared::terre::globe(self.dim) {
            return false;
        }
        let q = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
        self.weather.rain && self.dehors(p.x, p.y + 1.0, p.z) && self.temps_en(q[0], q[1], q[2]).blizzard > 0.5 && !self.block_lit(q, 10)
    }

    /// Un tick des tempetes du monde actif.
    pub(crate) fn tick_tempetes(&mut self) {
        if shared::terre::sol(self.dim).is_none() {
            return;
        }
        let ici: Vec<(u32, Vec3)> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim).map(|(id, c)| (*id, Vec3::from(c.pos))).collect();
        if ici.is_empty() {
            return;
        }
        // Sur la Terre, chaque lieu a son temps : c'est lui qui dit s'il y grele ou s'il y souffle.
        let terre = shared::terre::globe(self.dim);
        if self.dim == shared::terre::ASTRAL {
            return;
        }
        if self.weather.rain || terre {
            if self.tick % 40 == 0 {
                self.grele(&ici);
            }
            if self.weather.thunder || terre {
                self.souffler(&ici);
            }
        }
        if terre {
            return;
        }
        self.grand_geyser(&ici);
        if self.tick % 20 == 0 {
            self.vents_et_orages(&ici);
        }
    }

    /// Le foehn fait fondre la neige, la bise gele l'eau au bord des quais, l'orage de montagne frappe les aretes.
    /// Chaque joueur, une fois par seconde, autour de lui.
    fn vents_et_orages(&mut self, ici: &[(u32, Vec3)]) {
        for (_, p) in ici {
            let (px, pz) = (p.x.floor() as i32, p.z.floor() as i32);
            let t = self.temps_en(px, p.y.floor() as i32, pz);
            if t.foehn < 0.5 && t.bise < 0.5 && t.orage < 0.5 {
                continue;
            }
            for _ in 0..12 {
                let (x, z) = (px + self.rng.range(-32, 33), pz + self.rng.range(-32, 33));
                let Some(top) = self.top_solid_any(x, z) else { continue };
                let haut = self.world.get([x, top, z]);
                if let Some((SNOW_LAYER, m)) = haut.filter(|_| t.foehn > 0.5) {
                    self.world.decouvrir([x, top, z], m);
                } else if t.bise > 0.5 && haut.is_some_and(shared::liquide::pleine) && !self.block_lit([x, top, z], 10) {
                    let quai = [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|d| self.world.get([x + d[0], top, z + d[1]]).is_some_and(|(b, _)| b != WATER && b != ICE));
                    if quai {
                        self.world.set([x, top, z], ICE, 0);
                    }
                }
            }
            // Une fois toutes les dix secondes en moyenne sous l'orage, sur le point le plus haut alentour.
            if t.orage > 0.6 && self.rng.range(0, 10) == 0 {
                let (x, z) = (px + self.rng.range(-40, 41), pz + self.rng.range(-40, 41));
                if let Some(top) = self.top_solid_any(x, z) {
                    let cible = self.lightning_target([x, top + 1, z]);
                    self.lightning(cible);
                }
            }
        }
    }

    /// La grele frappe qui est dehors sans rien sur la tete, et les betes sans abri.
    fn grele(&mut self, ici: &[(u32, Vec3)]) {
        let mut touches = Vec::new();
        for (id, p) in ici {
            let Some(c) = self.clients.get(id) else { continue };
            if c.dead || c.armor[items::HEAD as usize].is_some() || shared::rules::invulnerable(c.mode) || !self.dehors(p.x, p.y + 1.0, p.z) {
                continue;
            }
            if self.temps_en(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32).grele > 0.6 {
                touches.push(*id);
            }
        }
        for id in touches {
            self.hurt(id, 1.0, blessure::Dmg::Grele, Vec3::ZERO, false, shared::proto::blow::PLAIN);
        }
    }

    /// Combien de fois plus souvent la foudre tombe ici : l'orage geant et l'ouragan en sont pleins.
    pub(crate) fn foudroie(&self, x: i32, z: i32) -> i32 {
        let t = self.temps_en(x, self.world.graine().sea(), z);
        1 + (t.geant * 7.0 + t.ouragan * 3.0) as i32
    }

    /// Les tornades autour des joueurs, et le vent de l'ouragan sur les betes.
    fn souffler(&mut self, ici: &[(u32, Vec3)]) {
        let graine = self.world.graine();
        let mut tornades: Vec<ciel::Tornade> = Vec::new();
        for (_, p) in ici {
            for t in ciel::tornades(self.dim, graine, p.x, p.z, PORTEE, self.day, self.time, self.echelle()) {
                if !tornades.contains(&t) && !self.tornades_domptees.contains(&t.grain) {
                    tornades.push(t);
                }
            }
        }
        for t in tornades {
            self.tornade(t);
        }
        // L'ouragan pousse les betes et les objets : doucement, elles gardent pied.
        if self.tick % 10 == 0 {
            let mut rose = ciel::rose(self.day, self.time);
            if shared::terre::globe(self.dim) {
                let Some((_, p)) = ici.iter().find(|(_, p)| self.temps_en(p.x as i32, p.y as i32, p.z as i32).ouragan > 0.2) else { return };
                let v = shared::planete::climat::dans_la_grille(p.x, p.z, self.air_terre(*p).vent);
                let n = v[0].hypot(v[1]).max(1.0);
                rose = [v[0] / n, v[1] / n];
            }
            let pousses: Vec<(u32, f64)> = self
                .mobs
                .iter()
                .filter(|m| ici.iter().any(|(_, p)| (m.pos - *p).length() < 64.0) && self.dehors(m.pos.x, m.pos.y + 1.0, m.pos.z))
                .map(|m| (m.id, self.temps_en(m.pos.x as i32, m.pos.y as i32, m.pos.z as i32).ouragan as f64))
                .filter(|x| x.1 > 0.5)
                .collect();
            for (id, k) in pousses {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.vel.x += rose[0] as f64 * 1.6 * k;
                    m.vel.z += rose[1] as f64 * 1.6 * k;
                }
            }
        }
    }

    /// Une tornade : elle enleve ce qu'elle attrape, et casse ce qui est sauvage sur son passage.
    pub(crate) fn tornade(&mut self, t: ciel::Tornade) {
        let Some(pied) = self.top_solid_any(t.x.floor() as i32, t.z.floor() as i32) else { return };
        let pied = pied as f64;
        let dt = DT;
        // Sous un toit, on ne s'envole pas.
        let pris: Vec<(u32, [f64; 3])> = self.mobs.iter().filter(|m| m.hp > 0.0).filter_map(|m| t.vent(m.pos.x, m.pos.z, m.pos.y - pied).map(|v| (m, v))).filter(|(m, _)| self.dehors(m.pos.x, m.pos.y + 1.0, m.pos.z)).map(|(m, v)| (m.id, v)).collect();
        for (id, v) in pris {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                let k = (dt * 6.0).min(1.0);
                m.vel.x += (v[0] - m.vel.x) * k;
                m.vel.z += (v[2] - m.vel.z) * k;
                m.vel.y = m.vel.y.max(m.vel.y + (v[1] - m.vel.y) * k);
            }
        }
        for d in &mut self.drops {
            if let Some(v) = t.vent(d.pos.x, d.pos.z, d.pos.y - pied) {
                d.vel = Vec3::new(v[0], v[1], v[2]);
            }
        }
        if t.force < 0.5 {
            return;
        }
        let casse = self.game.on(shared::gamerules::TEMPETES);
        for _ in 0..5 {
            let (a, r) = (self.rng.d() * std::f64::consts::TAU, self.rng.d().sqrt() * (t.rayon(6.0) * 1.6).max(9.0));
            let (x, z) = ((t.x + a.cos() * r).floor() as i32, (t.z + a.sin() * r).floor() as i32);
            let Some(y) = self.top_solid_any(x, z) else { continue };
            for q in [[x, y, z], [x, y - 1, z]] {
                let Some((b, m)) = self.world.get(q) else { break };
                if sauvage(b, m) || casse && fragile(b) {
                    let rend = !sauvage(b, m) && self.rng.range(0, 3) == 0;
                    self.break_block(q, rend);
                    break;
                }
            }
        }
    }

    /// Le grand geyser : il gronde, jaillit a l'heure, et porte ce qui est dans sa gorge.
    fn grand_geyser(&mut self, ici: &[(u32, Vec3)]) {
        let (jet, gronde) = (merveilles::jet(self.time, self.echelle()), merveilles::gronde(self.time, self.echelle()));
        if jet.is_none() && gronde.is_none() {
            return;
        }
        let graine = self.world.graine();
        let mut vus: Vec<[i32; 3]> = Vec::new();
        for (_, p) in ici {
            vus.extend(ciel::geyser(self.dim, graine, p.x as i32, p.z as i32, 128));
        }
        vus.sort_unstable();
        vus.dedup();
        for g in vus {
            match jet {
                None => {
                    if self.tick % 50 == 0 {
                        self.sound(g, shared::proto::sound::KANKETSU, 0);
                    }
                }
                Some(h) => {
                    if self.tick % 30 == 0 {
                        self.sound([g[0], g[1] + (h * 0.4) as i32, g[2]], shared::proto::sound::KANKETSU, 1);
                    }
                    let dedans = |p: Vec3| (p.x - g[0] as f64 - 0.5).hypot(p.z - g[2] as f64 - 0.5) < merveilles::GORGE && p.y > g[1] as f64 - 6.0 && p.y < g[1] as f64 + h;
                    let monte = shared::kanketsu::LIFT as f64 * 1.8;
                    for m in self.mobs.iter_mut().filter(|m| dedans(m.pos)) {
                        m.vel.y = m.vel.y.max(monte);
                    }
                    for d in self.drops.iter_mut().filter(|d| dedans(d.pos)) {
                        d.vel.y = d.vel.y.max(monte);
                    }
                }
            }
        }
    }
}

/// Ce qu'une tornade a le droit de casser : les feuilles d'un arbre sauvage, les herbes, les fleurs, les cultures.
pub(crate) fn sauvage(b: B, m: u8) -> bool {
    blocks::foliage(b) && m & shared::woods::LEAF_WILD != 0
        || matches!(b, TALLGRASS | WARABI | WHEAT | CARROT | SOY | STEM | SUIKA_STEM | KABU)
        || shared::kusa::double(b)
        || shared::apport::culture_de(b)
        || shared::apport::plante_de(b)
}

/// Ce que la regle `tempetes_destructrices` lui donne en plus : ce qui n'est ni de la pierre ni du metal.
pub(crate) fn fragile(b: B) -> bool {
    shared::props::props(b).is_some_and(|p| (0.0..=2.0).contains(&p.hardness)) && !blocks::is_chest(b) && b != AIR && b != WATER && b != LAVA && blocks::solid(b, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::USA;

    /// T13 : une tornade au plus fort passe vingt secondes sur une maison de joueur. Pas un bloc ne manque ; l'herbe et
    /// le feuillage sauvage autour sont partis, et la vache qui paissait est montee au ciel.
    #[test]
    fn la_maison_d_un_joueur_est_intacte() {
        let (mut srv, [x, y, z]) = crate::champs::essai::champ(USA, shared::usa::contrees::HERBES_HAUTES);
        let planche = shared::woods::planks(shared::woods::CHENE_BLANC);
        let feuille = shared::woods::leaves(shared::woods::CHENE_BLANC);
        let mut maison = Vec::new();
        for (a, b, h) in (-3..=3).flat_map(|a| (-3..=3).flat_map(move |b| (0..=4).map(move |h| (a, b, h)))) {
            if h == 4 || a == -3 || a == 3 || b == -3 || b == 3 {
                let bloc = if h == 2 && a == 0 { blocks::GLASS } else if h == 4 && a == b { feuille } else { planche };
                maison.push(([x + a, y + h, z + b], bloc));
            }
        }
        for (p, b) in &maison {
            srv.world.set(*p, *b, 0);
        }
        let herbes: Vec<[i32; 3]> = (5..8).flat_map(|a| (-6..7).map(move |b| [x + a, y, z + b])).collect();
        for p in &herbes {
            srv.world.set([p[0], p[1] - 1, p[2]], GRASS, 0);
            srv.world.set(*p, TALLGRASS, 0);
        }
        let au_sol = Vec3::new(x as f64 + 4.5, y as f64, z as f64 + 4.5);
        srv.spawn_mob(shared::mobs::COW, au_sol, 0.0, 10.0);
        let t = ciel::Tornade { x: x as f64 + 0.5, z: z as f64 + 0.5, force: 1.0, grain: 5 };
        let mut leve: f64 = 0.0;
        for _ in 0..400 {
            srv.tornade(t);
            leve = leve.max(srv.mobs.iter().map(|m| m.vel.y).fold(0.0, f64::max));
        }
        for (p, b) in &maison {
            assert_eq!(srv.world.get(*p).map(|x| x.0), Some(*b), "la tornade a pris {p:?}");
        }
        let reste = herbes.iter().filter(|p| srv.world.get(**p).is_some_and(|x| x.0 == TALLGRASS)).count();
        assert!(reste < herbes.len() / 2, "{reste} herbes sur {}", herbes.len());
        assert!(leve > 2.0, "rien ne s'envole : {leve}");
        // Avec la regle, un serveur laisse la tornade prendre les murs.
        srv.game.set(shared::gamerules::TEMPETES, "vrai").unwrap();
        for _ in 0..400 {
            srv.tornade(t);
        }
        assert!(maison.iter().any(|(p, b)| srv.world.get(*p).map(|x| x.0) != Some(*b)));
    }

    /// T12 : dans le blizzard, on gele dehors, pas sous un toit ni pres d'un feu.
    #[test]
    fn on_s_abrite_du_blizzard() {
        let (mut srv, [x, y, z]) = crate::champs::essai::champ(USA, shared::usa::contrees::SOMMETS);
        srv.set_weather(2, 10_000);
        let p = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
        assert!(srv.transi(p), "dehors {} temps {:?} neige {:?} clair {}", srv.dehors(p.x, p.y + 1.0, p.z), srv.temps_en(x, y, z), srv.sky_kind(x, y, z), srv.block_lit([x, y, z], 10));
        srv.world.set([x, y + 3, z], STONE, 0);
        assert!(!srv.transi(p));
        srv.world.set([x, y + 3, z], AIR, 0);
        srv.set_weather(0, 10_000);
        assert!(!srv.transi(p));
    }
}
