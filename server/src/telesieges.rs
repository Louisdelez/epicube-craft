//! Les cables (lot M10 du plan de la Suisse ; leur trace est dans `shared::cables`).
//!
//! - Un cable tenu se tend d'un pylone au suivant, 96 blocs au plus ; il faut un rouleau pour seize blocs. Les sieges
//!   y tournent d'eux-memes, a deux places. Le meme geste, sur deux pylones deja relies, reprend le cable.
//! - Un seau d'eau verse au pylone du haut en fait un funiculaire : deux cabines a huit places, liees par le cable. Celle
//!   du haut se remplit et descend, l'autre monte. De l'eau qui coule pres du pylone du haut la remplit sans fin. Un
//!   seau vide sur un pylone rend les sieges.
//! - Un pylone casse, un cable coupe : ce qui y pendait descend doucement et depose ses passagers. Personne ne tombe.
//!
//! Les sieges ne se gardent pas : ils renaissent a la meme place, que l'heure du serveur decide.
use super::*;
use shared::apport::{CABLE, PYLONE};
use shared::blocks::{AIR, WATER};
use shared::cables::{self, Ligne, Portee};
use shared::items;
use shared::mobs as mk;

/// Blocs par tick : un siege, une cabine.
const ALLURE: f64 = 0.13;
const ALLURE_CABINE: f64 = 0.16;
/// D'un siege au suivant, au moins ; une longue ligne n'en a jamais plus de trente-deux.
const ESPACE: f64 = 12.0;
const SIEGES: f64 = 32.0;
/// On les voit de cette distance.
const VU: f64 = 170.0;
/// Le temps de remplir la cabine du haut, puis d'attendre en bas.
const REMPLIR: u32 = 160;
/// Un cable coupe descend de tant par tick.
const DESCENTE: f64 = 0.11;

#[derive(Clone, Debug)]
struct Siege {
    /// Le nom de sa ligne, et son rang ; une cabine : 0 ou 1.
    ligne: [i32; 3],
    rang: usize,
    /// Son cable est coupe.
    chute: bool,
}

/// Les deux cabines d'un funiculaire : la place de la premiere, son sens, l'eau qui la fait partir.
#[derive(Clone, Copy, Debug, Default)]
struct Cabines {
    u: f64,
    sens: f64,
    attente: u32,
    pleine: bool,
}

#[derive(Default)]
pub(crate) struct Telesieges {
    sieges: HashMap<u32, Siege>,
    cabines: HashMap<(shared::terre::Terre, [i32; 3]), Cabines>,
    /// Les lignes de chaque monde, refaites quand un cable change.
    lignes: HashMap<shared::terre::Terre, Vec<Ligne>>,
}

impl Server {
    fn portees(&self) -> Vec<Portee> {
        self.vie.cables.iter().filter(|c| c.0 == self.dim).map(|c| (c.1, c.2)).collect()
    }

    /// Est-ce un funiculaire ? Un seul pylone marque suffit : la ligne peut s'allonger.
    fn a_eau(&self, l: &Ligne) -> bool {
        l.pts.iter().any(|p| self.vie.funiculaires.contains(&(self.dim, *p)))
    }

    fn est_pylone(&self, p: [i32; 3]) -> bool {
        self.world.get(p).is_none_or(|b| b.0 == PYLONE)
    }

    /// Le clic droit d'un cable tenu sur un pylone.
    pub(crate) fn tendre(&mut self, id: u32, p: [i32; 3]) -> bool {
        if self.world.get(p).is_none_or(|b| b.0 != PYLONE) {
            return false;
        }
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let (avant, creatif) = (c.cordee.pylone.take(), c.mode == shared::rules::CREATIVE);
        let Some(a) = avant.filter(|a| a.0 == self.dim && self.world.get(a.1).is_some_and(|b| b.0 == PYLONE)).map(|a| a.1) else {
            c.cordee.pylone = Some((self.dim, p));
            self.info(id, "Le câble est accroché. Va le tendre au pylône suivant, à 96 blocs au plus");
            self.sound(p, shared::proto::sound::LEVER, 1);
            return true;
        };
        if a == p {
            self.info(id, "Le câble est décroché");
            return true;
        }
        let portee = (a.min(p), a.max(p));
        // Deja relies : on reprend le cable.
        if self.vie.cables.remove(&(self.dim, portee.0, portee.1)) {
            self.rendre(portee, p);
            self.info(id, "Le câble est repris");
            return true;
        }
        let ici = self.portees();
        let refus = if cables::longueur(portee) > cables::PORTEE {
            Some(format!("C'est trop loin : {} blocs, et le câble en tient 96", cables::longueur(portee) as i32))
        } else if (p[0] - a[0]).abs().max((p[2] - a[2]).abs()) < 6 {
            Some("Ces deux pylônes sont trop près l'un de l'autre".into())
        } else if [a, p].iter().any(|q| ici.iter().filter(|(x, y)| x == q || y == q).count() >= 2) {
            Some("Ce pylône porte déjà deux câbles".into())
        } else if cables::lignes(&ici).iter().any(|l| l.pts.contains(&a) && l.pts.contains(&p)) {
            Some("Une ligne ne peut pas se refermer sur elle-même".into())
        } else {
            self.obstacle(portee).map(|q| format!("Quelque chose gêne le passage en {} {} {}", q[0], q[1], q[2]))
        };
        let besoin = cables::rouleaux(portee);
        let Some(c) = self.clients.get_mut(&id) else { return true };
        let a_lui: u32 = c.inv.iter().flatten().filter(|s| s.id == CABLE).map(|s| s.n as u32).sum();
        let refus = refus.or_else(|| (!creatif && a_lui < besoin).then(|| format!("Il faut {besoin} rouleaux de câble pour cette portée")));
        if let Some(r) = refus {
            c.cordee.pylone = Some((self.dim, a));
            self.info(id, &r);
            return true;
        }
        if !creatif {
            let mut reste = besoin;
            for s in c.inv.iter_mut() {
                if let Some(st) = s.filter(|st| st.id == CABLE && reste > 0) {
                    let pris = reste.min(st.n as u32);
                    reste -= pris;
                    *s = (st.n as u32 > pris).then(|| Stack { n: st.n - pris as u8, ..st });
                }
            }
            c.inv_dirty = true;
        }
        self.vie.cables.insert((self.dim, portee.0, portee.1));
        self.refaire();
        self.info(id, "Le câble est tendu");
        self.sound(p, shared::proto::sound::SMITH, 1);
        true
    }

    /// Le premier bloc plein que toucherait un siege.
    fn obstacle(&self, portee: Portee) -> Option<[i32; 3]> {
        let n = cables::longueur(portee) as i32;
        (3..n - 2).find_map(|i| {
            let p = cables::point(portee, i as f64 / n as f64);
            (0..=2).map(|d| [p[0].floor() as i32, (p[1] - d as f64 * 1.2).floor() as i32, p[2].floor() as i32]).find(|q| self.world.get(*q).is_some_and(|(b, m)| b != PYLONE && blocks::solid(b, m)))
        })
    }

    /// Les rouleaux d'un cable repris tombent au pied du pylone.
    fn rendre(&mut self, portee: Portee, ici: [i32; 3]) {
        let at = Vec3::new(ici[0] as f64 + 0.5, ici[1] as f64 + 0.6, ici[2] as f64 + 0.5);
        self.spawn_drop(at, Vec3::Y * 1.5, Stack::new(CABLE, cables::rouleaux(portee) as u8), 0.5);
        self.refaire();
    }

    /// Un cable a change : les lignes se refont ; ce qui pend a une ligne disparue descend.
    fn refaire(&mut self) {
        let neuves = cables::lignes(&self.portees());
        let vieilles = self.telesieges.lignes.insert(self.dim, neuves.clone()).unwrap_or_default();
        for s in self.telesieges.sieges.values_mut() {
            if vieilles.iter().any(|l| l.pts[0] == s.ligne) && !neuves.iter().any(|l| l.pts[0] == s.ligne && vieilles.contains(l)) {
                s.chute = true;
            }
        }
    }

    /// Un seau sur un pylone : l'eau en fait un funiculaire, le seau vide rend les sieges. Vrai s'il a servi.
    pub(crate) fn seau_au_pylone(&mut self, id: u32, p: [i32; 3], plein: bool) -> bool {
        if self.world.get(p).is_none_or(|b| b.0 != PYLONE) {
            return false;
        }
        let Some(l) = cables::lignes(&self.portees()).into_iter().find(|l| l.pts.contains(&p)) else { return false };
        let cle = (self.dim, l.pts[0]);
        if !plein {
            if self.a_eau(&l) {
                for q in &l.pts {
                    self.vie.funiculaires.remove(&(self.dim, *q));
                }
                self.telesieges.cabines.remove(&cle);
                self.lacher(l.pts[0]);
                self.info(id, "La ligne a retrouvé ses sièges");
            }
            return true;
        }
        let (a, b) = (l.pts[0], l.pts[l.pts.len() - 1]);
        let haut = if a[1] > b[1] { a } else { b };
        if (a[1] - b[1]).abs() < 8 {
            self.info(id, "Il faut huit blocs de haut entre les deux bouts : c'est le poids de l'eau qui tire l'autre cabine");
            return true;
        }
        if p != haut {
            self.info(id, "L'eau se verse au pylône du haut");
            return true;
        }
        if !self.a_eau(&l) {
            self.vie.funiculaires.insert((self.dim, haut));
            self.lacher(l.pts[0]);
            self.info(id, "La ligne porte deux cabines. Celle du haut se remplit : elle va descendre, et tirer l'autre");
        }
        self.telesieges.cabines.entry(cle).or_default().pleine = true;
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = Some(Stack::new(items::BUCKET, 1));
            c.inv_dirty = true;
        }
        self.sound(p, shared::proto::sound::AWA, 3);
        true
    }

    /// Ce qui roule sur cette ligne la quitte en douceur.
    fn lacher(&mut self, ligne: [i32; 3]) {
        let ids: Vec<u32> = self.mobs.iter().map(|m| m.id).collect();
        for (id, s) in self.telesieges.sieges.iter_mut() {
            if s.ligne == ligne && ids.contains(id) {
                s.chute = true;
            }
        }
    }

    /// De l'eau pres du pylone du haut remplit la cabine sans fin.
    fn eau_en_haut(&self, p: [i32; 3]) -> bool {
        (-2..=2).any(|x| (-2..=2).any(|y| (-2..=2).any(|z| self.world.get([p[0] + x, p[1] + y, p[2] + z]).is_some_and(|b| b.0 == WATER))))
    }

    /// A chaque tick, dans chaque monde.
    pub(crate) fn tick_telesieges(&mut self) {
        if self.tick % 20 == 3 {
            self.verifier_les_cables();
        }
        let quelque = self.telesieges.lignes.get(&self.dim).is_some_and(|l| !l.is_empty());
        if !quelque && self.telesieges.sieges.is_empty() {
            return;
        }
        let lignes = self.telesieges.lignes.get(&self.dim).cloned().unwrap_or_default();
        if self.tick % 20 == 3 {
            self.garnir(&lignes);
        }
        for l in &lignes {
            if self.a_eau(l) {
                self.peser(l);
            }
        }
        self.pousser(&lignes);
    }

    fn verifier_les_cables(&mut self) {
        let portees = self.portees();
        let connues = self.telesieges.lignes.contains_key(&self.dim);
        if !portees.is_empty() && !connues {
            self.refaire();
        }
        for p in &portees {
            let (a, b) = (self.est_pylone(p.0), self.est_pylone(p.1));
            if !a || !b {
                self.vie.cables.remove(&(self.dim, p.0, p.1));
                let mort = if a { p.1 } else { p.0 };
                self.vie.funiculaires.remove(&(self.dim, mort));
                self.rendre(*p, mort);
                self.sound(mort, shared::proto::sound::SMITH, 0);
            }
        }
        // Chacun sait ou pendent les cables de son monde, ceux des grandes cabines compris.
        let mut portees = self.portees();
        portees.extend(self.grandes_portees());
        let marque = portees.iter().fold(0u32, |h, p| h ^ shared::util::hash(p.0[0] ^ p.1[2] << 8, p.0[1] ^ p.1[1] << 9, p.0[2] ^ p.1[0] << 7, 0xCAB)).max(!portees.is_empty() as u32);
        let dim = self.dim;
        for c in self.clients.values_mut().filter(|c| c.ready && c.dim == dim && c.cordee.cables != marque) {
            c.cordee.cables = marque;
            c.send(ServerMsg::Cables { portees: portees.clone() });
        }
    }

    /// Les sieges naissent quand on approche, et s'effacent quand on s'en va.
    fn garnir(&mut self, lignes: &[Ligne]) {
        let joueurs = self.presents();
        let vivants: HashSet<u32> = self.mobs.iter().filter(|m| m.hp > 0.0 && !m.dead).map(|m| m.id).collect();
        let dim_mobs: HashSet<u32> = self.mobs.iter().map(|m| m.id).collect();
        // Ceux des autres mondes ne se jugent pas ici.
        let ailleurs: HashSet<u32> = self.parked.values().flat_map(|r| r.mobs.iter().map(|m| m.id)).collect();
        self.telesieges.sieges.retain(|id, _| vivants.contains(id) || !dim_mobs.contains(id) && ailleurs.contains(id));
        for l in lignes {
            let vu = joueurs.iter().any(|(_, p)| l.pts.iter().any(|q| p.distance(Vec3::new(q[0] as f64, q[1] as f64, q[2] as f64)) < VU));
            let eau = self.a_eau(l);
            let n = if eau { 2 } else { ((l.boucle() / ESPACE).floor()).clamp(2.0, SIEGES) as usize };
            for rang in 0..n {
                let la = self.telesieges.sieges.iter().find(|(id, s)| s.ligne == l.pts[0] && s.rang == rang && !s.chute && dim_mobs.contains(id)).map(|(id, _)| *id);
                match la {
                    None if vu => {
                        let (p, yaw) = self.place_au_cable(l, rang, n, eau);
                        if let Some(id) = self.spawn_vehicle(if eau { mk::CABINE } else { mk::TELESIEGE }, p, yaw) {
                            self.telesieges.sieges.insert(id, Siege { ligne: l.pts[0], rang, chute: false });
                        }
                    }
                    Some(id) if !vu => {
                        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.ride.seats.is_empty()) {
                            m.dead = true;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn place_au_cable(&self, l: &Ligne, rang: usize, n: usize, eau: bool) -> (Vec3, f64) {
        let (p, yaw) = if eau {
            let u = self.telesieges.cabines.get(&(self.dim, l.pts[0])).map_or(0.0, |c| c.u);
            l.cabine(if rang == 0 { u } else { l.long() - u }, rang == 1)
        } else {
            l.siege(self.tick as f64 * ALLURE + rang as f64 * l.boucle() / n as f64)
        };
        (Vec3::from(p), yaw)
    }

    /// Le funiculaire : la cabine du haut se remplit, puis descend ; en bas elle se vide.
    fn peser(&mut self, l: &Ligne) {
        let cle = (self.dim, l.pts[0]);
        let long = l.long();
        let (a, b) = (l.pts[0], l.pts[l.pts.len() - 1]);
        let mut c = self.telesieges.cabines.get(&cle).copied().unwrap_or_default();
        if c.sens == 0.0 {
            // Au repos, l'une est en haut, l'autre en bas.
            if !c.pleine && self.tick % 40 == 9 && self.eau_en_haut(if a[1] > b[1] { a } else { b }) {
                c.pleine = true;
            }
            if c.pleine {
                c.attente += 1;
                if c.attente >= REMPLIR {
                    c = Cabines { u: c.u, sens: if c.u < long / 2.0 { 1.0 } else { -1.0 }, attente: 0, pleine: false };
                    self.siffler(Vec3::from(cables::crochet(a)));
                }
            }
        } else {
            let (reste, parti) = if c.sens > 0.0 { (long - c.u, c.u) } else { (c.u, long - c.u) };
            c.u += c.sens * ALLURE_CABINE.min(0.01 + reste * 0.03).min(0.01 + parti * 0.03);
            if reste < 0.02 {
                (c.u, c.sens) = (if c.sens > 0.0 { long } else { 0.0 }, 0.0);
                self.sound(if a[1] > b[1] { b } else { a }, shared::proto::sound::AWA, 1);
            }
        }
        self.telesieges.cabines.insert(cle, c);
    }

    /// Chacun a sa place ; ceux d'un cable coupe descendent jusqu'au sol, et y deposent leurs passagers.
    fn pousser(&mut self, lignes: &[Ligne]) {
        let mut finis = Vec::new();
        let infos: Vec<(usize, bool, usize)> = lignes.iter().map(|l| { let eau = self.a_eau(l); (0, eau, if eau { 2 } else { ((l.boucle() / ESPACE).floor()).clamp(2.0, SIEGES) as usize }) }).collect();
        for i in 0..self.mobs.len() {
            if !matches!(self.mobs[i].kind, mk::TELESIEGE | mk::CABINE) || self.mobs[i].dead {
                continue;
            }
            let (id, pos) = (self.mobs[i].id, self.mobs[i].pos);
            let s = self.telesieges.sieges.get(&id).cloned();
            let ligne = s.as_ref().filter(|s| !s.chute).and_then(|s| lignes.iter().position(|l| l.pts[0] == s.ligne).map(|k| (k, s.rang)));
            let (p, yaw) = match ligne {
                Some((k, rang)) if rang < infos[k].2 => self.place_au_cable(&lignes[k], rang, infos[k].2, infos[k].1),
                _ => {
                    let bas = pos - Vec3::Y * DESCENTE;
                    let pose = [-0.4, 0.4].iter().any(|d| self.world.get([(bas.x + d).floor() as i32, bas.y.floor() as i32, bas.z.floor() as i32]).is_none_or(|(b, m)| b == WATER || b != AIR && blocks::solid(b, m)));
                    if pose || self.mobs[i].ride.seats.is_empty() {
                        finis.push(id);
                        continue;
                    }
                    (bas, self.mobs[i].yaw)
                }
            };
            let m = &mut self.mobs[i];
            let pas = p - pos;
            m.vel = if pas.length() < 3.0 { pas / DT } else { Vec3::ZERO };
            (m.pos, m.yaw) = (p, yaw);
        }
        for id in finis {
            self.unseat_all(id);
            self.telesieges.sieges.remove(&id);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.dead = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAS: [i32; 3] = [0, 150, 0];
    const HAUT: [i32; 3] = [70, 185, 20];
    const CRETE: [i32; 3] = [140, 200, 20];

    fn monde() -> Server {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for x in -2..=10 {
            for z in -2..=3 {
                srv.world.ensure((x, z));
            }
        }
        for p in [BAS, HAUT, CRETE] {
            srv.world.set(p, PYLONE, 0);
        }
        for id in 1..=10 {
            let (tx, rx) = std::sync::mpsc::channel();
            std::mem::forget(rx);
            let mut c = Client::new(tx, [3.0, 148.0, 3.0]);
            (c.ready, c.dim) = (true, srv.dim);
            c.mode = shared::rules::SURVIVAL;
            srv.clients.insert(id, c);
        }
        srv
    }

    fn tendu(srv: &mut Server, a: [i32; 3], b: [i32; 3]) {
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(CABLE, 20));
        assert!(srv.tendre(1, a) && srv.tendre(1, b));
        assert!(srv.vie.cables.contains(&(srv.dim, a.min(b), a.max(b))), "le cable tient");
    }

    fn tick(srv: &mut Server) {
        srv.tick += 1;
        srv.tick_telesieges();
        srv.mobs.retain(|m| !m.dead);
        srv.tick_seats();
    }

    /// M10 : dix passagers, sans saccade, d'un bout a l'autre d'une ligne de deux portees.
    #[test]
    fn dix_passagers_sans_saccade() {
        let mut srv = monde();
        tendu(&mut srv, BAS, HAUT);
        assert_eq!(srv.clients[&1].inv[0].unwrap().n, 20 - cables::rouleaux((BAS, HAUT)) as u8);
        tendu(&mut srv, HAUT, CRETE);
        for _ in 0..40 {
            tick(&mut srv);
        }
        let sieges: Vec<u32> = srv.mobs.iter().filter(|m| m.kind == mk::TELESIEGE).map(|m| m.id).collect();
        assert!(sieges.len() >= 10, "{}", sieges.len());
        for id in 1..=10u32 {
            srv.set_ride(id, Some(sieges[id as usize - 1]));
        }
        let ou = |srv: &Server| sieges.iter().map(|s| srv.mobs.iter().find(|m| m.id == *s).unwrap().pos).collect::<Vec<_>>();
        let mut avant = ou(&srv);
        let (mut bas, mut haut) = (f64::MAX, f64::MIN);
        for _ in 0..4000 {
            tick(&mut srv);
            let ici = ou(&srv);
            for (a, b) in avant.iter().zip(&ici) {
                assert!(a.distance(*b) < 0.35, "un bond de {}", a.distance(*b));
            }
            (bas, haut) = (bas.min(ici[0].y), haut.max(ici[0].y));
            avant = ici;
        }
        assert!(haut - bas > 45.0 && srv.clients.values().all(|c| c.riding.is_some()));
        // Le meme geste reprend le cable.
        assert!(srv.tendre(1, BAS) && srv.tendre(1, HAUT));
        assert_eq!(srv.vie.cables.len(), 1);
    }

    /// M10 : un pylone casse ne tue personne ; chacun est depose au sol, vivant.
    #[test]
    fn un_cable_coupe_ne_tue_personne() {
        let mut srv = monde();
        tendu(&mut srv, BAS, HAUT);
        for _ in 0..40 {
            tick(&mut srv);
        }
        let sieges: Vec<u32> = srv.mobs.iter().filter(|m| m.kind == mk::TELESIEGE).map(|m| m.id).collect();
        for id in 1..=10u32 {
            srv.set_ride(id, Some(sieges[(id as usize - 1) % sieges.len()]));
        }
        srv.world.set(HAUT, AIR, 0);
        let mut derniers = HashMap::new();
        for _ in 0..4000 {
            for (id, c) in &srv.clients {
                if let Some(v) = c.riding {
                    derniers.insert(*id, srv.mobs.iter().find(|m| m.id == v).unwrap().pos);
                }
            }
            tick(&mut srv);
        }
        assert!(srv.vie.cables.is_empty() && srv.drops.iter().any(|d| d.stack.id == CABLE), "le cable tombe au pied du pylone");
        assert!(srv.clients.values().all(|c| c.riding.is_none() && !c.dead));
        for (id, p) in derniers {
            let sol = (1..4).any(|k| srv.world.get([p.x.floor() as i32, p.y.floor() as i32 - k, p.z.floor() as i32]).is_none_or(|b| b.0 != AIR));
            assert!(sol, "le passager {id} est lache a {p:?}");
        }
        assert!(srv.mobs.iter().all(|m| m.kind != mk::TELESIEGE));
    }

    /// M10 : l'eau versee en haut fait descendre une cabine et monter l'autre ; le seau vide rend les sieges.
    #[test]
    fn le_funiculaire_marche_a_l_eau() {
        let mut srv = monde();
        tendu(&mut srv, BAS, HAUT);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        assert!(srv.seau_au_pylone(1, HAUT, true));
        assert_eq!(srv.clients[&1].inv[0].unwrap().id, items::BUCKET);
        for _ in 0..60 {
            tick(&mut srv);
        }
        let hauts = |srv: &Server| { let mut v: Vec<(u32, f64)> = srv.mobs.iter().filter(|m| m.kind == mk::CABINE).map(|m| (m.id, m.pos.y)).collect(); v.sort_by(|a, b| a.1.total_cmp(&b.1)); v };
        let depart = hauts(&srv);
        assert_eq!(depart.len(), 2);
        srv.set_ride(2, Some(depart[0].0));
        for _ in 0..1500 {
            tick(&mut srv);
        }
        let fin = hauts(&srv);
        assert_eq!((fin[0].0, fin[1].0), (depart[1].0, depart[0].0), "celle du bas est montee");
        assert_eq!(srv.clients[&2].riding, Some(depart[0].0));
        // Sans eau, elles attendent ; une source pres du pylone du haut les relance.
        for _ in 0..300 {
            tick(&mut srv);
        }
        assert_eq!(hauts(&srv)[0].0, depart[1].0);
        srv.world.set([HAUT[0], HAUT[1] + 1, HAUT[2] + 1], WATER, 0);
        for _ in 0..900 {
            tick(&mut srv);
        }
        assert_eq!(hauts(&srv)[0].0, depart[0].0);
        srv.seau_au_pylone(1, BAS, false);
        for _ in 0..800 {
            tick(&mut srv);
        }
        assert!(srv.mobs.iter().any(|m| m.kind == mk::TELESIEGE) && !srv.mobs.iter().any(|m| m.kind == mk::CABINE));
    }
}
