//! Les gestes des outils d'Amerique (lot O6) et des objets des deux rives (lot O10) :
//! - le lasso attrape la bete visee a quatorze blocs, sans tsuna ; un second geste la tire a soi, accroupi on la
//!   lache. Une bete a la fois ; qui perd son lasso perd sa bete ;
//! - la batee lave le gravier et le sable au bord de l'eau : l'or de riviere ;
//! - la hache de bucheron abat d'un coup tout un arbre d'Amerique, un cran d'usure par tronc (accroupi : un seul) ;
//! - le harpon part au bout de sa corde, et l'on hale la proie a la main ; fiche dans un bloc, il se reprend ;
//! - la batte, levee un tiers de seconde, renvoie les balles qui arrivent de face et rabat les fleches ;
//! - la boussole des deux rives nomme le portail le plus proche ; l'atlas ouvre la page d'ou l'on est ; le sac de
//!   couchage se deroule la ou l'on se tient, sans changer son lit.
use super::*;
use shared::apport::*;
use shared::proto::Tether;
use shared::terre::{self, Terre};
use shared::woods;

/// La portee du lasso, et la longueur de sa corde avant qu'elle ne tire, puis ne casse.
const LASSO_PORTEE: f64 = 14.0;
pub(crate) const LASSO_CORDE: (f64, f64) = (5.0, 20.0);
/// La force (N) et la vitesse (m/s) a laquelle un homme hale une corde, et le temps qu'il y met au plus (ticks).
const TIRE: f64 = 400.0;
const HALE: f64 = 1.2;
const HALAGE: i32 = 1200;
/// La corde du harpon.
pub(super) const HARPON_CORDE: f64 = 30.0;
/// Le plus gros arbre du monde, en troncs : la hache de Paul Bunyan ne s'arrete pas avant.
const GEANT: usize = 24_000;
/// Combien de ticks la batte reste levee.
const BATTE_LEVEE: u64 = 7;

/// Ce que le joueur a en cours.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Gestes {
    /// Le tick avant lequel aucun autre geste.
    pub attend: u64,
    /// La batte est levee jusqu'a ce tick.
    pub batte: u64,
    /// Le harpon parti (son projectile).
    pub harpon: Option<u32>,
    /// Le sac deroule : ses deux cases.
    pub sac: Option<[[i32; 3]; 2]>,
    /// La page de l'atlas deja dite au client.
    pub page: Option<u32>,
    /// Ses points aux fers a cheval (voir `jeux`).
    pub fers: u32,
}

/// Ce que le harpon a accroche.
#[derive(Clone, Copy, Debug)]
pub(super) enum Prise {
    Bloc,
    Bete(u32),
    Joueur(u32),
}

fn regard(c: &Client) -> Vec3 {
    Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos())
}

impl Server {
    /// Le clic droit d'un de ces objets. Vrai s'il a servi.
    pub(crate) fn geste(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead && shared::rules::touches(c.mode)) else { return false };
        let Some(held) = c.held().filter(|h| *h >= OBJETS) else { return false };
        let pret = self.tick >= c.gestes.attend;
        match held {
            LASSO => {
                if pret {
                    self.lasso(id);
                }
                true
            }
            LASSO_PECOS => {
                if pret && !self.dompter_la_tornade(id) {
                    self.lasso(id);
                }
                self.repos(id, 8);
                true
            }
            BATEE => target.is_some_and(|(p, _)| self.in_reach(id, p) && (!pret || self.batee(id, p))),
            BANJO => {
                if pret {
                    self.repos(id, 20);
                    self.banjo(id);
                }
                true
            }
            CARNET => {
                if pret {
                    self.repos(id, 10);
                    self.ouvrir_le_carnet(id);
                }
                true
            }
            shared::apport::CARNET_SUISSE => {
                if pret {
                    self.repos(id, 10);
                    self.relire_la_suisse(id);
                }
                true
            }
            shared::apport::PIERRE_CURLING => {
                if pret {
                    self.repos(id, 10);
                    self.glisser_la_pierre(id);
                }
                true
            }
            shared::apport::SONNAILLE => {
                if pret {
                    self.repos(id, 6);
                    self.sonner_l_hiver(id);
                    self.appeler_le_dahu(id);
                }
                true
            }
            BATTE | BATTE_LAQUEE => {
                self.batte(id);
                true
            }
            SAC_COUCHAGE | shared::apport::COUVERTURE_REFUGE => {
                if pret {
                    self.repos(id, 10);
                    self.sac(id);
                    if self.clients.get(&id).is_some_and(|c| c.sleeping.is_some()) {
                        self.sous_la_couverture(id);
                    }
                }
                true
            }
            BOUSSOLE_RIVES => {
                if pret {
                    self.repos(id, 10);
                    let dit = self.rive(id).map_or("Aucun portail entre pays dans ce pays".to_string(), |(p, vers)| {
                        let d = self.clients.get(&id).map_or(0.0, |c| (Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64) - Vec3::from(c.pos)).length());
                        format!("Portail vers {} : {d:.0} blocs", terre::nom(vers))
                    });
                    self.info(id, &dit);
                }
                true
            }
            _ => self.geste_des_liens(id, held, target, pret),
        }
    }

    pub(crate) fn repos(&mut self, id: u32, ticks: u64) {
        let t = self.tick + ticks;
        if let Some(c) = self.clients.get_mut(&id) {
            c.gestes.attend = t;
        }
    }

    /// Le lasso : attrape, tire ou lache. Vrai si une bete l'a senti.
    pub(crate) fn lasso(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (oeil, look, accroupi) = (c.eye(), regard(c), c.sneaking);
        let portee = if c.held() == Some(LASSO_PECOS) { LASSO_PORTEE * 2.0 } else { LASSO_PORTEE };
        self.repos(id, 8);
        if let Some(i) = self.mobs.iter().position(|m| m.leash.lasso && m.leash.to == Some(Tether::Player(id))) {
            if accroupi {
                self.untie(i, true);
                self.leash_sound(oeil, 1);
                return true;
            }
            let m = &mut self.mobs[i];
            let vers = oeil - Vec3::Y - m.pos;
            m.vel = vers.normalize_or_zero() * (vers.length() * 1.6).min(14.0) + Vec3::Y * 4.0;
            self.leash_sound(oeil, 0);
            return true;
        }
        // La bete la plus proche du regard, rien de plein entre les deux.
        let mut vu: Option<(usize, f64)> = None;
        for (i, m) in self.mobs.iter().enumerate() {
            let (hw, h) = m.dims();
            let milieu = m.pos + Vec3::Y * h * 0.5;
            let t = (milieu - oeil).dot(look);
            if !(0.0..portee).contains(&t) || (oeil + look * t).distance(milieu) > hw.max(h * 0.5) + 0.6 || vu.is_some_and(|v| v.1 <= t) {
                continue;
            }
            if mk::vehicle(m.kind) || !laisse::leashable(m) || m.leash.to.is_some() || !self.vue_libre(oeil, milieu) {
                continue;
            }
            vu = Some((i, t));
        }
        let Some((i, _)) = vu else {
            self.sound(cell(oeil), shared::proto::sound::LEASH, 1);
            return false;
        };
        self.tie(i, Tether::Player(id));
        self.mobs[i].leash.lasso = true;
        self.mobs[i].panic = 0.0;
        self.leash_sound(oeil, 0);
        self.wear_held(id);
        true
    }

    /// Rien de plein entre `a` et `b` ?
    fn vue_libre(&self, a: Vec3, b: Vec3) -> bool {
        let n = (a.distance(b) * 4.0).ceil().max(1.0) as i32;
        (1..n).all(|k| self.world.get(cell(a + (b - a) * (k as f64 / n as f64))).is_some_and(|(x, m)| !blocks::solid(x, m)))
    }

    /// Un tour de batee. Faux si ce bloc ne se lave pas.
    fn batee(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some((b, _)) = self.world.get(pos) else { return false };
        if !matches!(b, GRAVIER_OR | blocks::GRAVEL | blocks::SAND) || !self.may_build(id, pos) {
            return false;
        }
        let eau = (-2..=2).any(|x| (-1..=1).any(|y| (-2..=2).any(|z| self.world.water([pos[0] + x, pos[1] + y, pos[2] + z]))));
        self.repos(id, 14);
        if !eau {
            self.info(id, "Il faut de l'eau à deux pas pour laver");
            return true;
        }
        let Some(fond) = shared::usa::mines::laver(b, &mut self.rng) else { return false };
        self.wear_held(id);
        self.act(id, shared::proto::act::SWING);
        self.sound(pos, shared::proto::sound::SPLASH, 0);
        // L'or parti, il reste du gravier ; le gravier et le sable s'en vont avec l'eau une fois sur six.
        if b == GRAVIER_OR {
            self.world.set(pos, blocks::GRAVEL, 0);
        } else if self.rng.range(0, 6) == 0 {
            self.world.set(pos, AIR, 0);
        }
        for st in fond {
            self.drop_at_block([pos[0], pos[1] + 1, pos[2]], st);
        }
        true
    }

    /// La batte se leve.
    pub(crate) fn batte(&mut self, id: u32) {
        let t = self.tick;
        if let Some(c) = self.clients.get_mut(&id).filter(|c| !c.dead && matches!(c.held(), Some(BATTE | BATTE_LAQUEE)) && (c.gestes.batte == 0 || t >= c.gestes.batte + 5)) {
            c.gestes.batte = t + BATTE_LEVEE;
        }
    }

    /// Les battes levees frappent ce qui leur arrive de face : une balle repart ou l'on regarde, et devient a qui l'a frappee, plus vite a la
    /// batte laquee ; une fleche, une lance, un couteau ne rebondissent pas, ils sont rabattus a terre.
    pub(super) fn battes(&mut self) {
        let (tick, dim, vrai) = (self.tick, self.dim, self.vrais_gestes());
        let leves: Vec<(u32, Vec3, Vec3, f64)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && c.gestes.batte > tick)
            .filter_map(|(id, c)| match c.held() {
                Some(BATTE) => Some((*id, c.eye(), regard(c), 1.0)),
                Some(BATTE_LAQUEE) => Some((*id, c.eye(), regard(c), 1.6)),
                _ => None,
            })
            .collect();
        for (id, oeil, look, force) in leves {
            let mut rendus = Vec::new();
            for p in self.projs.iter_mut() {
                if p.owner == Some(id) || p.planted.is_some() || matches!(p.kind, 4 | sazae::BULLET | HARPON) {
                    continue;
                }
                // La ou il sera au plus pres pendant ce tick : une fleche fait trois blocs d'un coup.
                let d = p.pos - oeil;
                let pas = p.vel * DT;
                let t = if pas.length_squared() > 0.0 { (-d.dot(pas) / pas.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                let pres = d + pas * t;
                if pres.length() > 3.0 || d.dot(look) <= 0.0 || p.vel.dot(look) >= 0.0 {
                    continue;
                }
                p.pos = oeil + look * 1.0;
                if vrai && (matches!(p.kind, 0 | 2 | 3) || items::jet(p.kind) && !matches!(p.kind, BALLE | PALET)) {
                    (p.vel, p.dmg, p.crit, p.owner, p.by, p.age) = (look * 2.5 - Vec3::Y * 3.0, 0.0, false, Some(id), None, 0.0);
                    rendus.push(ServerMsg::ProjSpawn { id: p.id, pos: p.pos.to_array(), vel: p.vel.to_array(), kind: p.kind });
                    continue;
                }
                // Une balle de baseball part d'autant plus loin qu'on la prend au bon moment, pres de soi.
                p.vel = look * if p.kind == BALLE { (33.0 - pres.length() * 3.0) * force.min(1.15) } else { p.vel.length().max(20.0) * force };
                p.dmg *= if p.kind == 0 { 1.0 } else { force };
                p.owner = Some(id);
                p.by = None;
                p.age = 0.0;
                rendus.push(ServerMsg::ProjSpawn { id: p.id, pos: p.pos.to_array(), vel: p.vel.to_array(), kind: p.kind });
            }
            for m in rendus {
                self.broadcast(m, None);
                self.wear_held(id);
                self.act(id, shared::proto::act::SWING);
                self.sound(cell(oeil), shared::proto::sound::PARRY, 0);
            }
        }
    }

    /// Le harpon part, ou revient s'il etait deja parti.
    pub(crate) fn harpon(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.last_hit = Instant::now();
        if let Some(p) = c.gestes.harpon.take() {
            if self.projs.iter().any(|x| x.id == p) {
                self.projs.retain(|x| x.id != p);
                self.broadcast(ServerMsg::ProjRemove { id: p }, None);
                return;
            }
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.exhaustion += 0.05;
        let (look, ench) = (regard(c), c.inv[c.sel].map_or(shared::ench::Ench::NONE, |s| s.ench));
        let de = c.eye() + look * 0.3 - Vec3::Y * 0.1;
        let (elan, mal) = (shared::jet::bras(shared::jet::de(c.held().unwrap_or(HARPON) as shared::mobs::Espece).map_or(3.0, |j| j.kg)), if c.held() == Some(FER_BALEINE) { 9.0 } else { 7.0 });
        self.spawn_shot(de, look * elan, HARPON, mal, Some(id), None);
        self.enchant_last_proj(ench);
        let Some(p) = self.projs.last().map(|p| p.id) else { return };
        self.broadcast(ServerMsg::Corde { id: p, joueur: id }, None);
        if let Some(c) = self.clients.get_mut(&id) {
            c.gestes.harpon = Some(p);
        }
        self.wear_held(id);
    }

    /// La corde du harpon se tend : on hale la proie a la main, une brasse apres l'autre ; un fer fiche dans un bloc se reprend d'un coup sec.
    pub(super) fn harpon_tire(&mut self, id: u32, prise: Prise) {
        let Some(c) = self.clients.get_mut(&id).filter(|c| !c.dead) else { return };
        c.gestes.harpon = None;
        let ici = Vec3::from(c.pos);
        match prise {
            Prise::Bloc => {}
            Prise::Bete(m) => self.cordes.push((id, m, HALAGE)),
            Prise::Joueur(o) => {
                let Some(o) = self.clients.get_mut(&o) else { return };
                // Une brassee : quarante kilos de force pendant une demi-seconde, sur un homme.
                let vers = (ici - Vec3::from(o.pos)) * Vec3::new(1.0, 0.0, 1.0);
                let vel = vers.normalize_or_zero() * TIRE * 0.5 / shared::physics::HOMME + Vec3::Y * 0.5;
                o.garde.elan(vel.length());
                o.send(ServerMsg::Knock { vel: vel.to_array() });
            }
        }
    }

    /// Chaque tick, dans ce monde : les cordes tendues ramenent leurs proies (pas les geants que rien n'ebranle) ; le
    /// harpon trop loin revient ; qui n'a plus son lasso lache sa bete.
    pub(crate) fn tick_gestes(&mut self) {
        let dim = self.dim;
        self.battes();
        let mut cordes = std::mem::take(&mut self.cordes);
        let mut trop = Vec::new();
        cordes.retain_mut(|(id, m, t)| {
            let Some(c) = self.clients.get(id).filter(|c| !c.dead) else { return false };
            if c.dim != dim {
                return true;
            }
            let Some(m) = self.mobs.iter_mut().find(|x| x.id == *m && x.hp > 0.0) else { return false };
            let vers = Vec3::from(c.pos) - m.pos;
            *t -= 1;
            if *t <= 0 || vers.length() < 2.2 || !matches!(c.held(), Some(HARPON | FER_BALEINE)) {
                return false;
            }
            // Elle s'arc-boute de la moitie de son poids, ou ne fait que trainer dans l'eau : trop lourde, la corde file entre les mains.
            let eau = self.world.water(cell(m.pos + Vec3::Y * 0.2));
            let force = TIRE - crate::depouille::kilos(m) * shared::physics::G * if eau { 0.05 } else { 0.5 };
            if force <= 0.0 {
                trop.push(*id);
                return false;
            }
            // Au bout de la corde, on ne fuit pas.
            m.panic = 0.0;
            let (hw, h) = m.dims();
            let mut v = (vers * Vec3::new(1.0, if eau { 1.0 } else { 0.0 }, 1.0)).normalize_or_zero() * HALE * force / TIRE;
            (m.vel.x, m.vel.z) = (0.0, 0.0);
            shared::physics::d::move_body(&self.world, &mut m.pos, &mut v, hw, h, 0.6, DT);
            true
        });
        self.cordes.append(&mut cordes);
        for id in trop {
            self.info(id, &shared::usa::dits::dit("Elle est trop forte : la corde vous file entre les mains.", &[]));
        }
        for c in self.clients.values().filter(|c| c.dim == dim) {
            let Some(h) = c.gestes.harpon else { continue };
            let oeil = c.eye();
            let corde = if c.held() == Some(FER_BALEINE) { HARPON_CORDE * 1.6 } else { HARPON_CORDE };
            for p in self.projs.iter_mut().filter(|p| p.id == h && p.pos.distance(oeil) > corde) {
                p.age = f64::MAX;
            }
        }
        if self.tick % 10 == 4 {
            let perdus: Vec<usize> = (0..self.mobs.len())
                .filter(|i| self.mobs[*i].leash.lasso && matches!(self.mobs[*i].leash.to, Some(Tether::Player(p)) if self.clients.get(&p).is_some_and(|c| !c.inv.iter().chain(std::iter::once(&c.offhand)).flatten().any(|s| matches!(s.id, LASSO | LASSO_PECOS)))))
                .collect();
            for i in perdus {
                self.untie(i, true);
            }
        }
        self.semer_en_marchant();
        self.atlas();
    }

    /// Un arbre dont on a coupe le tronc `b` en `pos` : tout ce que ce tronc portait tombe d'un bloc, loin du bucheron, et s'y couche en
    /// tas ; ses feuilles s'en vont avec lui. Un arbre se reconnait a ses feuilles sauvages ; ce qui tient encore au sol par un autre
    /// tronc reste debout.
    fn renverser(&mut self, id: u32, pos: [i32; 3], b: shared::blocks::B) {
        let Some(c) = self.clients.get(&id) else { return };
        let loin = Vec3::new(pos[0] as f64 + 0.5 - c.pos[0], 0.0, pos[2] as f64 + 0.5 - c.pos[2]);
        let vers = if loin.x.abs() > loin.z.abs() { [loin.x.signum() as i32, 0] } else { [0, if loin.z < 0.0 { -1 } else { 1 }] };
        let mut vus: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::from([pos]);
        let mut file = std::collections::VecDeque::from([pos]);
        let (mut troncs, mut feuilles) = (Vec::new(), Vec::new());
        let essence = woods::log_of(b);
        // La hache de Paul Bunyan, celle du conte, couche un geant d'un seul coup : elle le tranche a cette hauteur.
        let conte = c.held() == Some(HACHE_BUNYAN);
        while let Some(p) = file.pop_front() {
            for d in 0..27 {
                let q = [p[0] + d % 3 - 1, p[1] + d / 9 - 1, p[2] + d / 3 % 3 - 1];
                if q == p || vus.contains(&q) || troncs.len() >= if conte { GEANT } else { 1500 } || conte && q[1] < pos[1] {
                    continue;
                }
                match self.world.get(q) {
                    Some((x, m)) if woods::is_leaves(x) && m & woods::LEAF_WILD != 0 => {
                        vus.insert(q);
                        feuilles.push(q);
                    }
                    Some((x, _)) if woods::is_log(x) && woods::log_of(x) == essence => {
                        // Un tronc pose sur de la terre ou de la roche : l'arbre tient encore.
                        let dessous = [q[0], q[1] - 1, q[2]];
                        if !conte && dessous != pos && self.world.get(dessous).is_some_and(|(y, ym)| !woods::is_log(y) && !woods::is_leaves(y) && blocks::solid(y, ym)) {
                            return;
                        }
                        vus.insert(q);
                        troncs.push((q, x));
                        file.push_back(q);
                    }
                    _ => {}
                }
            }
        }
        if feuilles.len() < 4 || troncs.iter().any(|(q, x)| !self.may_build(id, *q) || !self.mod_allows("break", id, *q, *x)) {
            return;
        }
        // Le feuillage d'un arbre va plus loin que ce qui touche ses branches : ce qu'aucun autre tronc ne porte tombe avec lui.
        let (mut bord, mut autour) = (feuilles.clone(), Vec::new());
        for _ in 0..woods::LEAF_REACH {
            let plus_loin = bord.iter().flat_map(|q| shared::signal::DIRS6.map(|d| [q[0] + d[0], q[1] + d[1], q[2] + d[2]]));
            bord = plus_loin.filter(|q| self.world.get(*q).is_some_and(|(x, m)| woods::is_leaves(x) && m & woods::LEAF_WILD != 0) && vus.insert(*q)).collect();
            autour.extend(bord.iter().copied());
        }
        let butin = self.game.on(shared::gamerules::BLOCK_DROPS);
        for (q, _) in &troncs {
            self.world.set(*q, AIR, 0);
        }
        autour.retain(|q| !self.leaf_holds(*q));
        feuilles.extend(autour);
        for q in &feuilles {
            let Some((x, m)) = self.world.get(*q) else { continue };
            self.world.set(*q, AIR, 0);
            if butin && self.rng.d() < 0.5 {
                let l = shared::items::drops(x, m, &mut self.rng);
                let haut = q[1] - pos[1];
                let la = [q[0] + vers[0] * haut, pos[1] + 1, q[2] + vers[1] * haut];
                l.into_iter().for_each(|st| self.drop_at_block(la, st));
            }
        }
        let n = troncs.len() as u32;
        if butin {
            for (q, x) in troncs {
                // Il bascule : ce qui etait a dix metres de haut se couche a dix metres de la.
                let haut = q[1] - pos[1];
                let mut la = [q[0] + vers[0] * haut, pos[1] + 1, q[2] + vers[1] * haut];
                while la[1] < q[1] + 1 && self.world.get(la).is_some_and(|(y, ym)| blocks::solid(y, ym)) {
                    la[1] += 1;
                }
                self.drop_at_block(la, Stack::new(x as shared::items::Id, 1));
            }
        }
        self.stat_item(id, b, shared::kiroku::MINED, n);
        self.sound([pos[0] + vers[0] * 3, pos[1] + 1, pos[2] + vers[1] * 3], shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
    }

    /// La hache de bucheron : le tronc `b` vient de tomber en `pos`, et avec lui tout ce qu'il portait. Un arbre se
    /// reconnait a ses feuilles sauvages : une charpente de troncs reste debout.
    pub(crate) fn abattre(&mut self, id: u32, pos: [i32; 3], b: shared::blocks::B) {
        if self.vrais_gestes() && woods::is_log(b) {
            return self.renverser(id, pos, b);
        }
        // La hache de Paul Bunyan abat aussi les arbres du Japon.
        let outil = self.clients.get(&id).filter(|c| !c.sneaking).and_then(|c| c.held()).filter(|h| matches!(*h, HACHE_BUCHERON | HACHE_BUNYAN));
        if outil.is_none() || woods::log_of(b).is_none_or(|e| e < woods::PREMIERE && outil != Some(HACHE_BUNYAN) || b != woods::log(e)) {
            return;
        }
        let mut vus: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::from([pos]);
        let mut file = std::collections::VecDeque::from([pos]);
        let (mut troncs, mut feuilles) = (Vec::new(), 0);
        // L'outil decide de la taille : pas plus de troncs qu'il ne lui reste de crans.
        let crans = if outil == Some(HACHE_BUNYAN) { GEANT } else { self.clients.get(&id).and_then(|c| c.inv[c.sel]).map_or(0, |s| s.dur as usize) * 4 };
        while let Some(p) = file.pop_front() {
            for d in 0..27 {
                let q = [p[0] + d % 3 - 1, p[1] + d / 9 - 1, p[2] + d / 3 % 3 - 1];
                if q[1] < pos[1] || vus.contains(&q) {
                    continue;
                }
                match self.world.get(q) {
                    Some((x, m)) if woods::is_leaves(x) && m & woods::LEAF_WILD != 0 => {
                        vus.insert(q);
                        feuilles += 1;
                    }
                    Some((x, _)) if x == b && troncs.len() < crans => {
                        vus.insert(q);
                        troncs.push(q);
                        file.push_back(q);
                    }
                    _ => {}
                }
            }
        }
        if feuilles < 4 {
            return;
        }
        let mut n = 0u32;
        for q in troncs {
            if self.clients.get(&id).is_none_or(|c| c.held() != outil) {
                break;
            }
            if !self.may_build(id, q) || !self.mod_allows("break", id, q, b) {
                continue;
            }
            self.world.set(q, AIR, 0);
            self.wear_held(id);
            n += 1;
        }
        self.stat_item(id, b, shared::kiroku::MINED, n);
        if self.game.on(shared::gamerules::BLOCK_DROPS) {
            while n > 0 {
                let k = n.min(64);
                self.drop_at_block(pos, Stack::new(b as shared::items::Id, k as u8));
                n -= k;
            }
        }
    }

    /// Le portail entre pays le plus proche du joueur, dans son monde, et le pays ou il mene.
    pub(crate) fn rive(&self, id: u32) -> Option<([i32; 3], Terre)> {
        let c = self.clients.get(&id)?;
        self.portails.proche(c.dim, c.pos)
    }

    /// Deroule le sac de couchage aux pieds du joueur, tourne selon son regard, et l'y couche.
    fn sac(&mut self, id: u32) {
        if !terre::lits(self.dim) {
            return self.info(id, "On ne trouve pas le sommeil ici");
        }
        let Some(c) = self.clients.get(&id).filter(|c| c.sleeping.is_none()) else { return };
        let pied = cell(Vec3::from(c.pos) + Vec3::Y * 0.1);
        let face = shared::signal::index4([c.yaw.sin(), 0.0, c.yaw.cos()]) & 3;
        let libre = |p: [i32; 3]| {
            let dessous = [p[0], p[1] - 1, p[2]];
            self.world.get(p).is_some_and(|x| matches!(x.0, AIR | blocks::SNOW_LAYER)) && self.world.get(dessous).is_some_and(|(b, m)| blocks::solid(b, m)) && self.may_build(id, p)
        };
        let place = (0..4).map(|k| (face + k) & 3).find_map(|d| {
            let tete = shared::signal::add(pied, shared::signal::DIRS4[d as usize]);
            (libre(pied) && libre(tete)).then_some((d, tete))
        });
        let Some((d, tete)) = place else { return self.info(id, "Pas la place de dérouler le sac") };
        self.world.set(pied, blocks::GOZA, blocks::bed_meta(d, false));
        self.world.set(tete, blocks::GOZA, blocks::bed_meta(d, true));
        if let Some(c) = self.clients.get_mut(&id) {
            c.gestes.sac = Some([pied, tete]);
        }
        self.lie_down(id, tete);
        if self.clients.get(&id).is_some_and(|c| c.sleeping.is_some()) {
            self.wear_held(id);
        } else {
            self.range_sac(id);
        }
    }

    /// Dormir sous la bache du chariot : comme dans un sac, sans rien user.
    pub(crate) fn sous_la_bache(&mut self, id: u32) {
        let tenu = self.clients.get_mut(&id).map(|c| (c.sel, c.inv[c.sel].take()));
        self.sac(id);
        if let (Some((k, s)), Some(c)) = (tenu, self.clients.get_mut(&id)) {
            c.inv[k] = s;
        }
    }

    /// Le sac se roule : ses deux cases redeviennent libres.
    pub(crate) fn range_sac(&mut self, id: u32) {
        let Some(cases) = self.clients.get_mut(&id).and_then(|c| c.gestes.sac.take()) else { return };
        for p in cases {
            if self.world.get(p).is_some_and(|x| x.0 == blocks::GOZA) {
                self.world.set(p, AIR, 0);
            }
        }
    }

    /// Cette case est-elle celle d'un sac deroule ? On ne la ramasse pas.
    pub(crate) fn sac_ici(&self, p: [i32; 3]) -> bool {
        self.clients.values().any(|c| c.gestes.sac.is_some_and(|s| s.contains(&p)))
    }

    /// Qui tient un atlas voit la page d'ou il est : la carte de ce pays qui le contient, la plus detaillee.
    fn atlas(&mut self) {
        if self.tick % 10 != 6 {
            return;
        }
        let dim = self.dim;
        for c in self.clients.values_mut().filter(|c| c.ready && c.dim == dim) {
            let page = [c.inv[c.sel], c.offhand].into_iter().flatten().find(|s| s.id == ATLAS).and_then(|s| {
                self.bags.get(&s.art)?.iter().filter(|s| s.id == items::EZU).map(|s| s.art as u32).filter_map(|k| Some((k, &self.maps.all.get(&k)?.data))).filter(|(_, m)| m.dim == dim && m.contient(c.pos[0], c.pos[2])).min_by_key(|(_, m)| m.scale).map(|x| x.0)
            });
            if page != c.gestes.page {
                c.gestes.page = page;
                c.send(ServerMsg::Page { carte: page });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Client, Server, Stack};
    use shared::blocks::{GRASS, STONE};
    use shared::items::Id;
    use shared::terre::{JAPON, USA};
    use std::sync::mpsc;

    type Boite = mpsc::Receiver<ServerMsg>;

    /// Une dalle d'herbe en altitude, dans le monde `dim`.
    fn pre(dim: Terre) -> Server {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(dim);
        for (dx, dz) in (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))) {
            srv.world.ensure((dx, dz));
        }
        for (x, z) in (-30..=30).flat_map(|a| (-30..=30).map(move |b| (a, b))) {
            srv.world.set([x, 300, z], GRASS, 0);
            for y in 301..=314 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.world.updates.clear();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.25;
        srv
    }

    /// Un joueur qui regarde vers +z, ou a l'oppose.
    fn joueur(srv: &mut Server, id: u32, pos: [f64; 3], demi_tour: bool, tient: Id) -> Boite {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        (c.ready, c.dim, c.sel, c.pitch) = (true, srv.dim, 0, 0.0);
        c.yaw = if demi_tour { std::f64::consts::PI } else { 0.0 };
        c.inv[0] = Some(Stack::new(tient, 1));
        srv.clients.insert(id, c);
        rx
    }

    fn bete(srv: &mut Server, e: shared::mobs::Espece, pos: Vec3) -> u32 {
        srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
        srv.mobs.last().unwrap().id
    }

    fn ou(srv: &Server, id: u32) -> Vec3 {
        srv.mobs.iter().find(|m| m.id == id).unwrap().pos
    }

    fn avance(srv: &mut Server, n: u32) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_leashes();
            srv.tick_mobs();
            srv.tick_gestes();
            srv.tick_projs();
        }
    }

    fn usure(srv: &Server, id: u32) -> Option<u16> {
        srv.clients[&id].inv[0].map(|s| s.dur)
    }

    fn lance(srv: &mut Server, id: u32) {
        srv.clients.get_mut(&id).unwrap().last_hit = Instant::now() - std::time::Duration::from_secs(2);
        srv.on_msg(id, ClientMsg::Shoot { charge: 1.0 });
    }

    /// Le lasso attrape la bete d'un coup, la tire, la lache sans rendre de tsuna ; un autre joueur ne la prend pas.
    #[test]
    fn le_lasso() {
        let mut srv = pre(USA);
        let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, LASSO);
        let _b = joueur(&mut srv, 2, [0.5, 301.0, 20.5], true, LASSO);
        let m = bete(&mut srv, mk::COW, Vec3::new(0.5, 301.0, 10.5));
        srv.clients.get_mut(&1).unwrap().pitch = -0.08;
        srv.clients.get_mut(&2).unwrap().pitch = -0.08;
        let plein = usure(&srv, 1);
        assert!(srv.geste(1, None));
        assert_eq!(srv.mobs[0].leash.to, Some(Tether::Player(1)));
        assert!(usure(&srv, 1) < plein, "un cran par prise");
        srv.geste(2, None);
        assert_eq!(srv.mobs[0].leash.to, Some(Tether::Player(1)), "elle est deja prise");
        // Tiree, elle vient.
        for _ in 0..4 {
            avance(&mut srv, 10);
            srv.geste(1, None);
        }
        avance(&mut srv, 10);
        assert!(ou(&srv, m).z < 7.0, "{:?}", ou(&srv, m));
        // Accroupi : lachee, et rien ne tombe.
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        srv.geste(1, None);
        assert_eq!(srv.mobs[0].leash.to, None);
        assert!(srv.drops.iter().all(|d| d.stack.id != items::TSUNA));
        // Reprise, puis le lasso s'en va : la bete aussi.
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        avance(&mut srv, 10);
        srv.clients.get_mut(&1).unwrap().pitch = -0.2;
        srv.lasso(1);
        assert!(srv.mobs[0].leash.lasso);
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        avance(&mut srv, 12);
        assert_eq!(srv.mobs[0].leash.to, None);
    }

    /// Le joueur 1 leve son harpon pour qu'il tombe sur ce point.
    fn vise(srv: &mut Server, but: Vec3) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.pitch = shared::jet::vise(HARPON, c.eye(), but, shared::jet::bras(shared::jet::de(HARPON).unwrap().kg)).y.asin();
    }

    /// Le harpon ramene la proie a la force des bras, pas un cheval ; il reste en main, et n'a jamais fait voler personne jusqu'a un mur.
    #[test]
    fn le_harpon() {
        let mut srv = pre(USA);
        let a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, HARPON);
        let m = bete(&mut srv, mk::COW, Vec3::new(0.5, 301.0, 9.5));
        vise(&mut srv, Vec3::new(0.5, 301.7, 9.5));
        lance(&mut srv, 1);
        assert!(a.try_iter().any(|m| matches!(m, ServerMsg::Corde { joueur: 1, .. })), "la corde se montre");
        avance(&mut srv, 200);
        let z = ou(&srv, m).z;
        assert!((2.0..8.5).contains(&z), "{z}");
        assert_eq!(srv.clients[&1].held(), Some(HARPON));
        assert!(srv.projs.is_empty() && srv.drops.iter().all(|d| d.stack.id != HARPON), "aucun double");
        // Trop lourde, la corde file.
        srv.mobs.clear();
        srv.cordes.clear();
        bete(&mut srv, mk::UMA, Vec3::new(0.5, 301.0, 9.5));
        a.try_iter().count();
        let vie = srv.mobs[0].hp;
        lance(&mut srv, 1);
        avance(&mut srv, 40);
        assert!(srv.cordes.is_empty() && srv.mobs[0].hp < vie, "touche, mais trop lourd");
        // Un mur : le fer s'y fiche, et se reprend.
        srv.mobs.clear();
        for (x, y) in (-3..=3).flat_map(|x| (301..=306).map(move |y| (x, y))) {
            srv.world.set([x, y, 12], STONE, 0);
        }
        a.try_iter().count();
        vise(&mut srv, Vec3::new(0.5, 302.5, 12.0));
        lance(&mut srv, 1);
        avance(&mut srv, 30);
        assert!(!a.try_iter().any(|m| matches!(m, ServerMsg::Knock { .. })), "il ne s'envole pas");
        // L'autre joueur est tire vers le premier.
        let b = joueur(&mut srv, 2, [0.5, 301.0, 10.5], true, STONE as Id);
        vise(&mut srv, Vec3::new(0.5, 302.0, 10.5));
        lance(&mut srv, 1);
        avance(&mut srv, 30);
        assert!(b.try_iter().any(|m| matches!(m, ServerMsg::Knock { vel } if vel[2] < -2.0)), "il vient");
    }

    /// Le tomahawk vole, blesse, se fiche et se ramasse ; le jeter ne le perd pas.
    #[test]
    fn le_tomahawk() {
        let mut srv = pre(USA);
        let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, TOMAHAWK);
        let m = bete(&mut srv, mk::COW, Vec3::new(0.5, 301.0, 8.5));
        let vie = srv.mobs[0].hp;
        lance(&mut srv, 1);
        assert_eq!(srv.clients[&1].inv[0], None);
        avance(&mut srv, 20);
        assert!(srv.mobs.iter().find(|x| x.id == m).is_none_or(|m| m.hp < vie), "touchee");
        let au_sol = srv.drops.iter().filter(|d| d.stack.id == TOMAHAWK).count() + srv.projs.iter().filter(|p| p.kind == TOMAHAWK && p.stack.is_some()).count();
        assert_eq!(au_sol, 1, "il se reprend");
    }

    /// La batte renvoie une balle, la laquee plus vite ; baissee, elle ne renvoie rien. Une fleche, elle la rabat.
    #[test]
    fn la_batte() {
        let essai = |tient: Id, leve: bool, quoi: shared::mobs::Espece| {
            let mut srv = pre(JAPON);
            let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, tient);
            let _b = joueur(&mut srv, 2, [0.5, 301.0, 15.5], true, items::YUMI);
            srv.spawn_shot(Vec3::new(0.5, 302.6, 6.5), Vec3::new(0.0, 0.0, -30.0), quoi, 4.0, Some(2), None);
            if leve {
                srv.geste(1, None);
            }
            for _ in 0..6 {
                avance(&mut srv, 1);
                if let Some(p) = srv.projs.iter().find(|p| p.owner == Some(1)) {
                    return p.vel.z;
                }
            }
            0.0
        };
        let (bois, laque) = (essai(BATTE, true, BALLE), essai(BATTE_LAQUEE, true, BALLE));
        assert!(bois > 15.0, "{bois}");
        assert!(laque > bois * 1.1, "{laque} contre {bois}");
        assert_eq!(essai(BATTE, false, BALLE), 0.0);
        assert_eq!(essai(items::STICK, true, BALLE), 0.0);
        assert!(essai(BATTE, true, 0).abs() < 4.0, "une fleche tombe");
    }

    /// La batee : rien sans eau ; avec, le gravier aurifere donne de l'or et redevient du gravier.
    #[test]
    fn la_batee() {
        let mut srv = pre(USA);
        let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, BATEE);
        let p = [0, 301, 2];
        srv.world.set(p, GRAVIER_OR, 0);
        assert!(srv.geste(1, Some((p, [0, 302, 2]))));
        assert_eq!(srv.world.get(p).unwrap().0, GRAVIER_OR, "a sec, rien");
        srv.world.set([1, 301, 2], blocks::WATER, 0);
        srv.tick += 20;
        assert!(srv.geste(1, Some((p, [0, 302, 2]))));
        assert_eq!(srv.world.get(p).unwrap().0, blocks::GRAVEL);
        assert!(!srv.drops.is_empty(), "l'or de riviere");
        // Le gravier ordinaire, lave jusqu'au bout, finit par partir ; la pierre ne se lave pas.
        srv.world.set([0, 301, 3], STONE, 0);
        srv.tick += 20;
        assert!(!srv.geste(1, Some(([0, 301, 3], [0, 302, 3]))));
    }

    /// La hache de bucheron abat l'arbre entier, un cran par tronc ; une charpente sans feuilles reste debout, et
    /// accroupi on ne coupe qu'un tronc.
    #[test]
    fn la_hache_de_bucheron() {
        let tronc = woods::log(woods::PREMIERE + 2);
        let dresse = |srv: &mut Server, feuilles: bool| {
            for y in 301..=308 {
                srv.world.set([0, y, 2], tronc, 0);
            }
            if feuilles {
                for (x, z) in [(1, 2), (-1, 2), (0, 1), (0, 3), (1, 1)] {
                    srv.world.set([x, 308, z], woods::leaves(woods::PREMIERE + 2), woods::LEAF_WILD);
                }
            }
        };
        for (feuilles, accroupi, reste) in [(true, false, 0), (false, false, 7), (true, true, 7)] {
            let mut srv = pre(USA);
            srv.game.0[shared::gamerules::VRAIS_GESTES] = 0;
            let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, HACHE_BUCHERON);
            dresse(&mut srv, feuilles);
            srv.clients.get_mut(&1).unwrap().sneaking = accroupi;
            let avant = usure(&srv, 1).unwrap();
            srv.break_block([0, 301, 2], true);
            srv.abattre(1, [0, 301, 2], tronc);
            assert_eq!((301..=308).filter(|y| srv.world.get([0, *y, 2]).unwrap().0 == tronc).count(), reste, "feuilles {feuilles}, accroupi {accroupi}");
            if reste == 0 {
                assert_eq!(avant - usure(&srv, 1).unwrap(), 7);
                assert_eq!(srv.tombes(tronc as Id), 8, "tous les troncs tombent");
            }
        }
    }

    /// Les vrais gestes : un tronc ne cede pas a mains nues ; a la hache, l'arbre entier se couche, loin du bucheron.
    #[test]
    fn un_arbre_coupe_tombe_entier() {
        let tronc = woods::log(woods::PREMIERE + 2);
        let mut srv = pre(USA);
        let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, items::STICK);
        srv.regler_les_sacs(None);
        for y in 301..=308 {
            srv.world.set([0, y, 2], tronc, 0);
        }
        for (x, z) in [(1, 2), (-1, 2), (0, 1), (0, 3), (1, 1), (-2, 2), (-3, 2), (2, 2), (3, 2), (4, 2)] {
            srv.world.set([x, 308, z], woods::leaves(woods::PREMIERE + 2), woods::LEAF_WILD);
        }
        // Un autre arbre touche le sien : il garde ses feuilles.
        srv.world.set([8, 308, 2], tronc, 0);
        for x in 5..8 {
            srv.world.set([x, 308, 2], woods::leaves(woods::PREMIERE + 2), woods::LEAF_WILD);
        }
        let taper = |srv: &mut Server| {
            srv.clients.get_mut(&1).unwrap().last_dig = Instant::now() - std::time::Duration::from_secs(60);
            srv.dig(1, [0, 301, 2]);
        };
        taper(&mut srv);
        assert_eq!(srv.world.get([0, 301, 2]).unwrap().0, tronc, "a mains nues");
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::AXE, 1), 1));
        taper(&mut srv);
        assert_eq!((301..=308).filter(|y| srv.world.get([0, *y, 2]).unwrap().0 != AIR).count(), 0);
        assert_eq!(srv.tombes(tronc as Id), 8);
        let feuille = |x: i32| srv.world.get([x, 308, 2]).unwrap().0 != AIR;
        assert_eq!([-3, -2, -1, 1, 2, 4, 7].map(feuille), [false, false, false, false, true, true, true], "le voisin porte encore ce qui est a six pas de lui");
        // La cime est tombee au loin, du cote ou il regardait.
        let tas: Vec<_> = srv.world.tas.l.keys().copied().collect();
        assert!(tas.iter().any(|p| p[2] > 7 && p[1] < 304), "{tas:?}");
    }

    /// Le couteau de chasse : plus de cuir et de viande que sans lui.
    #[test]
    fn le_couteau_de_chasse() {
        let butin = |tient: Id| {
            let mut srv = pre(USA);
            let _a = joueur(&mut srv, 1, [0.5, 301.0, -20.5], false, tient);
            for k in 0..40 {
                bete(&mut srv, mk::COW, Vec3::new((k % 8) as f64 * 2.0 - 8.0, 301.0, (k / 8) as f64 * 2.0));
            }
            for m in &mut srv.mobs {
                m.slayer = Some((1, 0));
                m.hp = 0.0;
            }
            avance(&mut srv, 30);
            srv.drops.iter().map(|d| d.stack.n as u32).sum::<u32>()
        };
        let (sans, avec) = (butin(items::STICK), butin(COUTEAU));
        assert!(avec as f64 > sans as f64 * 1.3, "{avec} contre {sans}");
    }

    /// Le sac de couchage : on y dort ou l'on est, son lit ne change pas, et rien ne reste au reveil ni ne se ramasse.
    #[test]
    fn le_sac_de_couchage() {
        let mut srv = pre(USA);
        let _a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, SAC_COUCHAGE);
        let lit = srv.clients[&1].home;
        let nattes = |srv: &Server| (-3..=3).flat_map(|x| (-3..=3).map(move |z| [x, 301, z])).filter(|p| srv.world.get(*p).unwrap().0 == blocks::GOZA).count();
        // De jour : refuse, et le sac se roule.
        assert!(srv.geste(1, None));
        assert_eq!((srv.clients[&1].sleeping.is_some(), nattes(&srv)), (false, 0));
        srv.time = 0.75;
        srv.tick += 20;
        let plein = usure(&srv, 1);
        srv.geste(1, None);
        assert!(srv.clients[&1].sleeping.is_some(), "il dort");
        assert_eq!(nattes(&srv), 2);
        assert!(usure(&srv, 1) < plein);
        assert!(srv.sac_ici([0, 301, 0]));
        srv.break_block([0, 301, 0], true);
        assert!(srv.drops.iter().all(|d| d.stack.id != blocks::GOZA as Id), "pas de natte gratuite");
        srv.wake(1);
        assert_eq!((nattes(&srv), srv.clients[&1].home == lit), (0, true));
    }

    /// L'atlas ne prend que des cartes, vingt-sept au plus, et s'ouvre a la page du pays ou l'on est.
    #[test]
    fn l_atlas() {
        use shared::kinchaku as kc;
        let mut srv = pre(USA);
        let a = joueur(&mut srv, 1, [0.5, 301.0, 0.5], false, ATLAS);
        let mut page = |dim: Terre, centre: [i32; 2]| {
            let k = srv.maps.all.keys().max().map_or(1, |k| k + 1);
            let m = shared::ezu::MapData::fresh(centre[0], centre[1], 0, dim);
            srv.maps.all.insert(k, crate::ezu::Map::new(m));
            Stack { art: k as u64, ..Stack::new(items::EZU, 1) }
        };
        let (japon, usa) = (page(JAPON, [0, 0]), page(USA, [0, 0]));
        let mut list = Vec::new();
        assert_eq!(kc::range(ATLAS, &mut list, &mut Stack::new(items::STICK, 4)), 0);
        for st in [japon, usa] {
            assert_eq!(kc::range(ATLAS, &mut list, &mut { st }), 1);
            assert_eq!(kc::range(ATLAS, &mut list, &mut { st }), 0, "une seule fois chaque page");
        }
        for k in 0..40 {
            kc::range(ATLAS, &mut list, &mut Stack { art: 1000 + k, ..Stack::new(items::EZU, 1) });
        }
        assert_eq!(list.len(), kc::CARTES);
        let cle = kc::key(&list);
        srv.bags.insert(cle, list);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack { art: cle, ..Stack::new(ATLAS, 1) });
        a.try_iter().count();
        avance(&mut srv, 12);
        assert!(a.try_iter().any(|m| matches!(m, ServerMsg::Page { carte: Some(k) } if k as u64 == usa.art)), "la page des USA");
    }
}
