//! Les tempetes d'Amerique a l'ecran (lots T12 et T13) : l'entonnoir d'une tornade, le jet du grand geyser, l'aurore, les
//! grelons, la poussiere et la neige qui filent, et le vent sur le joueur. Tout se calcule de la graine, du jour et de
//! l'heure (`shared::ciel`) : le serveur n'envoie rien.
use super::*;
use shared::ciel;
use shared::usa::merveilles;

/// Ce que le client garde du temps qu'il fait autour de lui.
#[derive(Default)]
pub(crate) struct Tempete {
    /// Le temps, qui glisse d'un etat a l'autre.
    pub temps: ciel::Temps,
    cible: ciel::Temps,
    /// Les tornades en vue : leur place (locale), le sol sous elles, et leur fiche.
    tornades: Vec<(ciel::Tornade, f32)>,
    /// Sous un toit (0 a 1, en douceur).
    pub(crate) abri: f32,
    /// Le grand geyser proche (la surface de sa vasque, en coordonnees du monde).
    geyser: Option<[i32; 3]>,
    /// Sur la Terre : l'air d'ici, relu avec le temps ; et le vent, dans la grille du monde, en metres par seconde.
    pub(crate) air: Option<shared::planete::climat::Air>,
    vent: [f32; 2],
    prochain: f32,
    sirene: f32,
    /// Les tornades prises au lasso de Pecos Bill.
    pub(crate) domptees: Vec<u32>,
    /// Les avalanches en vue (A13), et ou la foret arrete chacune (lu une fois dans le monde charge).
    avalanches: Vec<shared::suisse::avalanches::Avalanche>,
    arrets: std::collections::HashMap<u32, f64>,
}

/// Une teinte, en octets.
fn teinte(c: [f32; 3], a: f32) -> [u8; 4] {
    [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (a * 255.0) as u8]
}

/// Une boule de nuage de rayon `r` centree en `c`, face a la camera. Le shader fait deriver les nuages de 0,9 bloc par
/// seconde : `derive` (l'horloge fois 0,9) l'annule pour une boule qui tient au monde, 0 la laisse glisser.
fn boule(out: &mut Vec<Vtx>, c: Vec3, r: f32, alpha: f32, derive: f32) {
    let (u, v) = atlas::tile_uv(t::PUFF);
    let (e, m) = (1.0 / 32.0, 0.6 / atlas::AT as f32);
    let coins = [([u + m, v + e - m], [0u8, 0u8]), ([u + e - m, v + e - m], [255, 0]), ([u + e - m, v + m], [255, 255]), ([u + m, v + m], [0, 255])];
    for q in [0, 1, 2, 0, 2, 3] {
        let (uv, [a, b]) = coins[q];
        out.push(Vtx { pos: [c.x + derive, c.y, c.z], uv, color: [255, 255, 255, (alpha * 255.0) as u8], light: [255, 0, 0, gfx::CLOUD], tint: [(r * 8.0) as u8, a, b, 0] });
    }
}

/// Une particule d'une seule couleur.
fn couleur(c: [u8; 4], vie: f32) -> Option<Tint> {
    Some(Tint { from: c, to: c, size: 1.0, start: vie, wait: 0.0 })
}

impl App {
    /// Le nuage de la moufette, le souffle de la baleine : au moment ou la bete fait son geste.
    pub(crate) fn tsubu_faune(&mut self, e: shared::mobs::Espece, geste: i16, at: Vec3, yaw: f32) {
        use shared::usa::{betes, faune::geste as g};
        match (e, geste) {
            (betes::MOUFETTE, g::NUAGE) => {
                let dos = -Vec3::new(yaw.sin(), 0.0, yaw.cos());
                for _ in 0..28 {
                    let d = Vec3::new(self.spark_rand() as f32 - 0.5, self.spark_rand() as f32 * 0.8, self.spark_rand() as f32 - 0.5);
                    let vel = dos * (1.5 + self.spark_rand() as f32 * 2.5) + d * 2.2;
                    self.particles.push(Particle { pos: at + Vec3::Y * 0.5 + dos * 0.4, vel, life: 1.8, tile: tsubu::CLOUD, grav: 0.0, tint: couleur([196, 206, 96, 235], 1.8), var: 0, start: 0.0 });
                }
            }
            (betes::BALEINE, g::SOUFFLE) => {
                let tete = at + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 2.4 + Vec3::Y * 1.8;
                for k in 0..46 {
                    let (a, d) = (self.spark_rand() as f32 * std::f32::consts::TAU, self.spark_rand() as f32 * 0.9);
                    let vel = Vec3::new(a.cos() * d, 5.0 + self.spark_rand() as f32 * 4.0, a.sin() * d);
                    self.particles.push(Particle { pos: tete, vel, life: 1.3, tile: if k % 2 == 0 { tsubu::CLOUD } else { SPRAY }, grav: 5.0, tint: couleur([236, 244, 250, 255], 1.3), var: 0, start: 0.0 });
                }
            }
            _ => {}
        }
    }

    /// Relit le temps autour de soi, quatre fois par seconde, et le fait glisser.
    pub(crate) fn maj_tempete(&mut self, dt: f32) {
        if shared::terre::sol(self.dim).is_none() || self.dim == shared::terre::ASTRAL {
            self.tempete = Tempete::default();
            return;
        }
        if self.dim == shared::terre::GLOBE {
            self.maj_air(dt);
            return;
        }
        self.tempete.air = None;
        self.tempete.prochain -= dt;
        self.tempete.sirene -= dt;
        let (heure, jour) = (self.time as f64, self.day);
        if self.tempete.prochain <= 0.0 {
            self.tempete.prochain = 0.25;
            let g = self.graine();
            let ici = self.abs(self.pos);
            let (x, z) = (ici[0].floor() as i32, ici[2].floor() as i32);
            let p = shared::gen::pays_at(g, x, z);
            let neige = shared::gen::precip_at(g, x, ici[1].floor() as i32, z) == 2;
            self.tempete.cible = ciel::temps(self.dim, p, neige, self.rain_on, self.thunder_on && self.rain_on, heure, jour);
            self.tempete.geyser = ciel::geyser(self.dim, g, x, z, 160);
            self.tempete.avalanches = if ciel::avalanches(self.dim) { shared::suisse::avalanches::avalanches(g, ici[0], ici[2], 320.0, jour, heure, self.echelle) } else { Vec::new() };
            let vues: Vec<u32> = self.tempete.avalanches.iter().map(|a| a.couloir.grain).collect();
            self.tempete.arrets.retain(|k, _| vues.contains(k));
            for a in self.tempete.avalanches.clone() {
                if !self.tempete.arrets.contains_key(&a.couloir.grain) {
                    let arret = shared::suisse::avalanches::arret(&a.couloir, |q| self.foret_vue(q));
                    self.tempete.arrets.insert(a.couloir.grain, arret);
                }
            }
        }
        self.glisser(dt, heure, jour);
    }

    /// De meme sur la vraie Terre : l'air de ce lieu, a cet instant (fiche 12 du plan de la Terre).
    fn maj_air(&mut self, dt: f32) {
        use shared::planete::{climat, globe, source};
        self.tempete.prochain -= dt;
        self.tempete.sirene -= dt;
        if self.tempete.prochain <= 0.0 {
            self.tempete.prochain = 0.25;
            let (ici, ciel) = (self.abs(self.pos), self.ciel_terre());
            let mut a = climat::air_ici(ici[0], ici[1], ici[2], &ciel);
            // La pluie est celle que dit le serveur : une commande a pu la forcer.
            (a.temps.pluie, a.temps.orage) = (self.rain_on, self.thunder_on && self.rain_on);
            let sous_terre = ici[1] < -500.0 || globe::au_coeur(ici[2]);
            self.tempete.cible = if sous_terre { ciel::Temps::default() } else { climat::tempete(&a, globe::direction(ici[0], ici[2]), source::milieu_de(ici[0].floor() as i32, ici[2].floor() as i32), a.temps.pluie, a.temps.orage, &ciel) };
            self.tempete.vent = if sous_terre { [0.0; 2] } else { climat::dans_la_grille(ici[0], ici[2], a.vent) };
            self.tempete.air = (!sous_terre).then_some(a);
            (self.tempete.geyser, self.tempete.avalanches) = (None, Vec::new());
        }
        self.glisser(dt, self.time as f64, self.day);
    }

    /// Un eclair a `d` metres : le ciel blanchit d'autant moins qu'il est loin ; le tonnerre arrive a trois cent quarante metres par seconde,
    /// plus faible et plus sourd de loin (l'air mange les aigus), et sous un toit.
    pub(crate) fn eclair(&mut self, d: f32) {
        self.flash = self.flash.max(0.35 * (1200.0 / (1200.0 + d)).powf(1.4));
        let fort = (300.0 / (300.0 + d)).sqrt() * (1.0 - 0.4 * self.tempete.abri);
        self.tonnerres.push((d / 340.0, fort, 1.0 - 0.35 * (d / 10_000.0).min(1.0)));
    }

    /// L'orage autour de soi : quatre eclairs par minute a douze kilometres a la ronde, et les tonnerres qui arrivent.
    pub(crate) fn gronder(&mut self, dt: f32) {
        self.tonnerres.retain_mut(|t| {
            t.0 -= dt;
            if t.0 <= 0.0 {
                audio::play_tuned("tonnerre", None, t.1, t.2, audio::RANGE);
            }
            t.0 > 0.0
        });
        if !shared::terre::globe(self.dim) || self.thunder * self.rain < 0.6 {
            return;
        }
        let r = |k: i32| (hash(k, (self.clock * 997.0) as i32, 0x0E, 0x7E57) & 0xFFFF) as f32 / 65_535.0;
        let (tombe, d) = (r(0) < dt * 4.0 / 60.0, 300.0 + 11_700.0 * r(1).sqrt());
        if tombe {
            self.eclair(d);
        }
    }

    /// Le vent qu'il fait ici : sa direction dans la grille, et sa force en metres par seconde.
    pub(crate) fn vent_ici(&self) -> (Vec3, f32) {
        if self.tempete.air.is_some() {
            let v = Vec3::new(self.tempete.vent[0], 0.0, self.tempete.vent[1]);
            return (v.normalize_or_zero(), v.length());
        }
        let r = ciel::rose(self.day, self.time as f64);
        (Vec3::new(r[0], 0.0, r[1]), 0.0)
    }

    /// Glisse vers le temps vise, et suit les tornades.
    fn glisser(&mut self, dt: f32, heure: f64, jour: u64) {
        let k = 1.0 - (-dt * 0.45).exp();
        self.tempete.temps = self.tempete.temps.vers(self.tempete.cible, k);
        let toit = self.world.column_top(self.pos.x.floor() as i32, self.pos.z.floor() as i32) as f32 > self.pos.y + 1.5;
        self.tempete.abri += (toit as i32 as f32 - self.tempete.abri) * (1.0 - (-dt * 2.0).exp());
        // Les tornades avancent a chaque image.
        self.tempete.tornades.clear();
        if self.thunder > 0.2 && self.thunder_on {
            let g = self.graine();
            let ici = self.abs(self.pos);
            for t in ciel::tornades(self.dim, g, ici[0], ici[2], 420.0, jour, heure, self.echelle) {
                if self.tempete.domptees.contains(&t.grain) {
                    continue;
                }
                let l = self.loc([t.x, 0.0, t.z]);
                let haut = self.world.column_top(l.x.floor() as i32, l.z.floor() as i32);
                // Hors des chunks charges, le sol se lit dans la graine.
                let sol = if haut > 0 { haut + 1 } else { shared::gen::column_pays(g, t.x as i32, t.z as i32).0.max(g.sea()) + 1 };
                self.tempete.tornades.push((t, sol as f32));
            }
            // Dans un village, la sirene previent.
            if self.tempete.sirene <= 0.0 && self.tempete.tornades.iter().any(|(t, _)| (t.x - ici[0]).hypot(t.z - ici[2]) < 260.0) {
                self.tempete.sirene = 9.0;
                if let Some(v) = shared::terre::sol(self.dim).and_then(|s| (s.village)(g, ici[0] as i32, ici[2] as i32, 120)) {
                    let at = self.loc([v[0] as f64, v[1] as f64 + 12.0, v[2] as f64]);
                    // La corne des veilleurs, qui porte loin.
                    crate::sounds::server(shared::proto::sound::HORN, 3, at);
                }
            }
        }
    }

    /// Le vent sur le joueur : la tornade l'enleve, le grand geyser le porte, l'ouragan le pousse. Rien sous un toit.
    pub(crate) fn vent_sur_moi(&mut self, dt: f32) {
        if self.mode == shared::rules::SPECTATOR || self.fly {
            return;
        }
        let ici = self.abs(self.pos);
        if let Some(h) = merveilles::jet(self.time as f64, self.echelle) {
            if let Some(g) = self.tempete.geyser {
                let d = (ici[0] - g[0] as f64 - 0.5).hypot(ici[2] - g[2] as f64 - 0.5);
                if d < merveilles::GORGE && ici[1] > g[1] as f64 - 6.0 && ici[1] < g[1] as f64 + h {
                    let monte = shared::kanketsu::LIFT * 1.8;
                    (self.vel.y, self.vel_end.y) = (self.vel.y.max(monte), self.vel_end.y.max(monte));
                }
            }
        }
        let haut = self.world.column_top(self.pos.x.floor() as i32, self.pos.z.floor() as i32);
        if haut as f32 > self.pos.y + 1.0 {
            return;
        }
        for (t, sol) in &self.tempete.tornades {
            if let Some(v) = t.vent(ici[0], ici[2], (self.pos.y - sol) as f64) {
                let k = (dt * 5.0).min(1.0);
                let v = Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
                self.vel += (v - self.vel) * k;
                self.vel_end = self.vel;
                return;
            }
        }
        let force = self.tempete.temps.ouragan * self.rain;
        if force > 0.2 {
            let r = self.vent_ici().0;
            // Accroupi, on tient mieux.
            let k = force * dt * if self.sneaking { 2.0 } else { 9.0 } * if self.on_ground { 0.6 } else { 1.0 };
            let pousse = r * k;
            self.vel += pousse;
            self.vel_end += pousse;
        }
    }

    /// Ce que le vent emporte autour de soi : la poussiere, la neige, les grelons, la pluie couchee ; et la gerbe du
    /// grand geyser. Vingt fois par seconde, avec les autres tsubu.
    pub(crate) fn tsubu_tempete(&mut self) {
        let t = self.tempete.temps;
        let (vent, souffle) = self.vent_ici();
        let pose = |g: &mut App, n: f32, c: [u8; 4], vite: f32, tombe: f32, vie: f32, tile: shared::blocks::Tile| {
            let n = n as i32 + (g.spark_rand() < n.fract() as f64) as i32;
            for _ in 0..n {
                let d = Vec3::new(g.spark_rand() as f32 * 26.0 - 13.0, g.spark_rand() as f32 * 9.0 - 2.5, g.spark_rand() as f32 * 26.0 - 13.0);
                let at = g.pos + d - vent * vite * vie * 0.4;
                if g.world.column_top(at.x.floor() as i32, at.z.floor() as i32) as f32 + 1.0 > at.y {
                    continue;
                }
                let k = 0.8 + g.spark_rand() as f32 * 0.4;
                g.particles.push(Particle { pos: at, vel: vent * vite * k - Vec3::Y * tombe, life: vie, tile, grav: 0.0, tint: couleur(c, vie), var: 0, start: 0.0 });
            }
        };
        if let Some(g) = ciel::ciel(self.dim).map(|c| c.teintes.grain).filter(|_| t.poussiere > 0.05) {
            pose(self, 9.0 * t.poussiere, [g[0], g[1], g[2], 255], 11.0, 0.3, 0.9, tsubu::ASH);
        }
        if t.blizzard > 0.05 {
            pose(self, 16.0 * t.blizzard * self.rain, [255, 255, 255, 255], 13.0, 2.2, 0.8, tsubu::WHITE_ASH);
        }
        if t.grele > 0.05 {
            pose(self, 7.0 * t.grele * self.rain, [226, 240, 252, 255], 1.5, 19.0, 0.55, tsubu::CLOUD);
        }
        if t.ouragan > 0.05 {
            pose(self, 14.0 * t.ouragan * self.rain, [150, 176, 206, 255], 17.0, 8.0, 0.45, tsubu::SPLASH);
        }
        // Le vent de la Terre se voit : la pluie et la neige qu'il couche, et ce qu'il souleve du sol quand il forcit.
        if souffle > 4.0 && self.rain > 0.1 {
            let n = (souffle - 4.0).min(16.0) * 0.5 * self.rain * (1.0 - t.blizzard.max(t.ouragan));
            if self.tempete.air.is_some_and(|a| a.temps.neige) {
                pose(self, n, [255, 255, 255, 255], souffle * 0.8, 2.0, 1.0, tsubu::WHITE_ASH);
            } else {
                pose(self, n, [150, 176, 206, 255], souffle, 9.0, 0.45, tsubu::SPLASH);
            }
        } else if souffle > 9.0 && !self.underwater {
            pose(self, (souffle - 9.0).min(14.0) * 0.12, [186, 178, 156, 200], souffle * 0.8, 0.4, 1.0, tsubu::ASH);
        }
        if let (Some(g), Some(h)) = (self.tempete.geyser, merveilles::jet(self.time as f64, self.echelle)) {
            let pied = self.loc([g[0] as f64 + 0.5, g[1] as f64 - 0.5, g[2] as f64 + 0.5]);
            let monte = shared::kanketsu::LIFT * 2.2;
            for k in 0..26 {
                let (a, d) = (self.spark_rand() as f32 * std::f32::consts::TAU, self.spark_rand() as f32 * 1.9);
                let haut = h as f32 * (0.7 + self.spark_rand() as f32 * 0.3);
                let v = Vec3::new(a.cos() * d * 0.5, monte, a.sin() * d * 0.5);
                self.particles.push(Particle { pos: pied + Vec3::new(a.cos() * d, 0.0, a.sin() * d), vel: v, life: haut / monte, tile: if k % 3 == 0 { tsubu::CLOUD } else { SPRAY }, grav: 0.0, tint: None, var: 0, start: 0.0 });
            }
            // La vapeur qui s'en va, en haut.
            for _ in 0..4 {
                let at = pied + Vec3::new(self.spark_rand() as f32 * 5.0 - 2.5, h as f32 * (0.6 + self.spark_rand() as f32 * 0.5), self.spark_rand() as f32 * 5.0 - 2.5);
                self.particles.push(Particle { pos: at, vel: vent * 1.6 + Vec3::Y * 0.8, life: 3.5, tile: tsubu::CLOUD, grav: 0.0, tint: couleur([240, 244, 248, 255], 3.5), var: 0, start: 0.0 });
            }
        }
        // Les debris au pied des tornades.
        for (t, sol) in self.tempete.tornades.clone() {
            let l = self.loc([t.x, 0.0, t.z]);
            let pied = Vec3::new(l.x, sol, l.z);
            if pied.distance(self.pos) > 96.0 {
                continue;
            }
            for _ in 0..(10.0 * t.force) as i32 {
                let (a, h) = (self.spark_rand() as f32 * std::f32::consts::TAU, self.spark_rand() as f32 * 14.0);
                let d = t.rayon(h as f64) as f32 * (0.9 + self.spark_rand() as f32 * 0.9) + 1.0;
                let at = pied + Vec3::new(a.cos() * d, h * 0.6, a.sin() * d);
                let v = Vec3::new(-a.sin() * 12.0, 5.0, a.cos() * 12.0);
                let tile = if self.spark_rand() < 0.4 { tsubu::LEAF } else { tsubu::ASH };
                self.particles.push(Particle { pos: at, vel: v, life: 0.8, tile, grav: 4.0, tint: couleur([124, 100, 70, 255], 0.8), var: 0, start: 0.0 });
            }
        }
    }

    /// L'entonnoir des tornades, et le colonne blanche du grand geyser vue de loin.
    pub(crate) fn push_tempete(&self, out: &mut Vec<Vtx>, jour: f32) {
        let plein = [0, 0, 255, 0];
        for (t, sol) in &self.tempete.tornades {
            let l = self.loc([t.x, 0.0, t.z]);
            let loin = Vec3::new(l.x, self.pos.y, l.z).distance(self.pos);
            let voile = (1.0 - loin / 420.0).clamp(0.0, 1.0);
            let clair = 0.25 + 0.75 * jour;
            let n = 40;
            for k in 0..n {
                let u = k as f32 / n as f32;
                let h = u * ciel::ENTONNOIR as f32;
                let r = t.rayon(h as f64) as f32;
                // L'entonnoir se tord, et chaque anneau tourne plus vite en bas.
                let (px, pz) = ((self.clock * 0.7 + u * 5.0).sin() * u * 5.0, (self.clock * 0.55 + u * 4.2).cos() * u * 5.0);
                let cotes = 6 + (r * 0.5) as i32;
                let tour = self.clock * (7.0 - 5.0 * u) + k as f32 * 0.7;
                for c in 0..cotes {
                    let a = tour + c as f32 * std::f32::consts::TAU / cotes as f32;
                    let ombre = 0.75 + 0.25 * ((c * 7 + k * 3) % 5) as f32 / 4.0;
                    let gris = [0.19 * ombre * clair, 0.18 * ombre * clair, 0.16 * ombre * clair];
                    let alpha = (0.34 + 0.30 * (1.0 - u)) * t.force as f32 * (0.35 + 0.65 * voile);
                    let at = Vec3::new(l.x + px + a.cos() * r, sol + h, l.z + pz + a.sin() * r);
                    let large = std::f32::consts::PI * r / cotes as f32;
                    push_box(out, at, yaw_basis(-a), Vec3::ZERO, Vec3::new(0.18 + r * 0.05, 1.45, large * 0.85), teinte(gris, alpha), Tex::Flat, plein);
                }
            }
        }
        if let (Some(g), Some(h)) = (self.tempete.geyser, merveilles::jet(self.time as f64, self.echelle)) {
            let pied = self.loc([g[0] as f64 + 0.5, g[1] as f64 - 0.4, g[2] as f64 + 0.5]);
            let h = h as f32;
            for k in 0..14 {
                let u = k as f32 / 14.0;
                let r = 1.5 * (1.0 - 0.35 * u) + (self.clock * 9.0 + k as f32 * 1.7).sin() * 0.22;
                let c = 0.45 + 0.55 * jour;
                push_box(out, pied + Vec3::Y * (h * (u + 0.5 / 14.0)), yaw_basis(self.clock * 1.5 + k as f32), Vec3::ZERO, Vec3::new(r, h / 28.0, r), teinte([0.86 * c, 0.93 * c, 0.98 * c], 0.5 - 0.2 * u), Tex::Flat, plein);
            }
        }
    }

    /// La foret autour d'un point d'un couloir, lue dans les chunks charges (la meme regle que le serveur).
    fn foret_vue(&self, q: [i32; 3]) -> f64 {
        use shared::suisse::avalanches as av;
        let mut bois = 0;
        for (dx, dz) in [(0, 0), (av::LARGEUR / 2, 0), (-av::LARGEUR / 2, 0), (0, av::LARGEUR / 2), (0, -av::LARGEUR / 2)] {
            let l = self.loc([(q[0] + dx) as f64, q[1] as f64, (q[2] + dz) as f64]);
            let (x, z) = (l.x.floor() as i32, l.z.floor() as i32);
            let sol = self.world.column_top(x, z).min(l.y as i32 + 24);
            for y in (l.y as i32 - 2).max(sol - 12)..=sol {
                let (b, _) = self.world.block(x, y, z);
                if b == shared::apport::RATELIER {
                    return av::RATELIER;
                }
                if shared::woods::is_log(b) || shared::blocks::foliage(b) {
                    bois += 1;
                    break;
                }
            }
        }
        if bois >= 3 { av::PAS as f64 } else { 0.0 }
    }

    /// Le nuage blanc d'une avalanche : il roule au front de la coulee, puis retombe.
    pub(crate) fn push_avalanches(&self, out: &mut Vec<Vtx>) {
        use shared::suisse::avalanches as av;
        for a in &self.tempete.avalanches {
            let arret = self.tempete.arrets.get(&a.couloir.grain).copied().unwrap_or(a.couloir.longueur());
            let front = a.front_arrete(arret);
            // Apres l'arret, le nuage s'eclaircit pendant la retombee.
            let fin = (arret / av::VITESSE).min(a.couloir.longueur() / av::VITESSE);
            let force = if a.age <= fin { 1.0 } else { (1.0 - (a.age - fin) / av::RETOMBEE).max(0.0) as f32 };
            if force <= 0.02 {
                continue;
            }
            for k in 0..28 {
                let d = front - k as f64 * 1.2;
                if d < 0.0 {
                    break;
                }
                let p = a.couloir.point(d);
                let l = self.loc([p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5]);
                let sol = self.world.column_top(l.x.floor() as i32, l.z.floor() as i32) as f32 + 1.0;
                let base = if sol > 1.0 { sol } else { l.y };
                for c in 0..5 {
                    let g = (k * 7 + c * 13) as f32;
                    let (ox, oz) = ((self.clock * 1.3 + g).sin() * av::LARGEUR as f32, (self.clock * 1.1 + g * 0.7).cos() * av::LARGEUR as f32);
                    let haut = 1.2 + (k as f32 * 0.25).min(4.0) + (self.clock * 2.0 + g).sin().abs() * 1.5;
                    let alpha = 0.8 * force * (1.0 - k as f32 / 34.0);
                    boule(out, Vec3::new(l.x + ox, base + haut * 0.6, l.z + oz), 1.4 + c as f32 * 0.35 + haut * 0.25, alpha, self.clock * 0.9);
                }
            }
        }
    }

    /// La mer de brouillard vue d'en haut (lot A12 de la Suisse) : les boules des nuages du jeu, serrees a `MER` blocs
    /// au-dessus des lacs, sur un fond uni qui bouche les trous et va plus loin ; les collines en depassent. Dessous,
    /// c'est le brouillard qui ferme la vue.
    pub(crate) fn push_mer(&self, out: &mut Vec<Vtx>, eye: Vec3) {
        let force = self.tempete.temps.mer;
        if force < 0.02 || ciel::ciel(self.dim).is_none() {
            return;
        }
        let nappe = self.loc([0.0, self.graine().sea() as f64 + ciel::MER as f64, 0.0]).y;
        if eye.y < nappe + 0.5 {
            return;
        }
        // Le fond, d'une seule face, eclaire par le ciel comme les nuages et pris dans la brume des lointains.
        let (u, v) = atlas::tile_uv(t::WHITE);
        let pas = 64.0;
        let (cx, cz) = ((eye.x / pas).floor() * pas, (eye.z / pas).floor() * pas);
        for i in -10..=10 {
            for k in -10..=10 {
                let (x, z) = (cx + i as f32 * pas, cz + k as f32 * pas);
                let d = (x + pas / 2.0 - eye.x).hypot(z + pas / 2.0 - eye.z);
                let bord = (1.0 - (d / 660.0).powi(4)).max(0.0);
                if bord < 0.02 {
                    continue;
                }
                let coins = [[x, z], [x, z + pas], [x + pas, z + pas], [x + pas, z]];
                for q in [0, 1, 2, 0, 2, 3] {
                    let [x, z] = coins[q];
                    out.push(Vtx { pos: [x, nappe - 4.0, z], uv: [u + 0.5 / 32.0, v + 0.5 / 32.0], color: [240, 243, 248, (250.0 * force * bord) as u8], light: [255, 0, 0, 0], tint: gfx::NO_TINT });
                }
            }
        }
        // Les boules derivent avec les nuages : leur place se compte dans le repere qui glisse avec eux.
        const CASE: f32 = 9.0;
        const PORTEE: i32 = 24;
        let derive = self.clock * 0.9;
        let (ci, cj) = (((eye.x + derive) / CASE).floor() as i32, (eye.z / CASE).floor() as i32);
        for j in cj - PORTEE..=cj + PORTEE {
            for i in ci - PORTEE..=ci + PORTEE {
                if (i - ci).pow(2) + (j - cj).pow(2) > PORTEE * PORTEE {
                    continue;
                }
                let h = hash(i, 1, j, 0x3E2);
                let rnd = |k: u32| ((h >> (k * 6)) & 63) as f32 / 63.0;
                let r = 8.0 + rnd(3) * 5.0;
                let c = Vec3::new((i as f32 + rnd(0)) * CASE, nappe - r * 0.8 + rnd(1) * 2.0, (j as f32 + rnd(2)) * CASE);
                boule(out, c, r, 0.94 * force, 0.0);
            }
        }
    }

    /// L'aurore : trois draperies vertes et roses, au nord, qui ondulent sans bruit.
    pub(crate) fn push_aurore(&self, out: &mut Vec<Vtx>, eye: Vec3) {
        let force = self.tempete.temps.aurore * (1.0 - self.rain);
        let Some(teintes) = ciel::ciel(self.dim).map(|c| c.teintes).filter(|_| force >= 0.02) else { return };
        let onde = |x: f32, k: f32| (x * 0.021 + self.clock * 0.05 + k * 2.0).sin() * 26.0 + (x * 0.057 - self.clock * 0.08 + k).sin() * 9.0;
        for k in 0..3 {
            let kf = k as f32;
            let pas = 7.0;
            for i in -34..34 {
                let x = i as f32 * pas;
                // Une draperie s'allume et s'eteint par vagues le long de son bord.
                let eclat = (0.55 + 0.45 * (x * 0.045 + self.clock * (0.35 + 0.1 * kf) + kf * 1.9).sin()).powi(2) * (1.0 - (x / 240.0).powi(2)).max(0.0);
                if eclat < 0.04 {
                    continue;
                }
                let (z0, z1) = (onde(x, kf), onde(x + pas, kf));
                let a = (z1 - z0).atan2(pas);
                let bas = Vec3::new(eye.x + x + pas / 2.0, eye.y + 104.0 + kf * 14.0, eye.z - 120.0 - kf * 46.0 + (z0 + z1) / 2.0);
                for (h, haut, c, f) in [(0.0, 7.0, teintes.aurore[0], 0.62), (14.0, 8.0, teintes.aurore[1], 0.40), (30.0, 9.0, teintes.aurore[2], 0.22), (48.0, 10.0, teintes.aurore[3], 0.10)] {
                    push_box(out, bas + Vec3::Y * h, yaw_basis(-a), Vec3::ZERO, Vec3::new(pas * 0.52, haut, 0.2), teinte(c, f * eclat * force), Tex::Flat, [0, 0, 255, 0]);
                }
            }
        }
    }
}
