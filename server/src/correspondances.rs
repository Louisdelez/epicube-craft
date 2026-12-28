//! Les lignes a l'heure (lots G8 et G9 du plan de la Suisse) : ce qu'un pays a de plus quand ses trains partent a
//! l'heure pile (`shared::voies::Lignes::horaire`).
//!
//! - Le bateau d'un lac va d'un debarcadere a l'autre a heure fixe. Il part en arriere, puis se tourne.
//! - La diligence postale suit le chemin des cols ; elle s'arrete a chaque relais, et la ou un cor de postillon
//!   l'appelle. On l'entend a son cor.
//! - Tous deux se gardent avec le monde, leur cale comprise ; rien ne les casse ; ils ne s'effacent jamais.
//! - Le tableau des heures dit les prochains departs.
use super::*;
use crate::horaires::Convoi;
use shared::apport::{BILLET, BILLET_MONTAGNE};
use shared::gen::Seed;
use shared::mobs as mk;
use shared::suisse::{bateaux, horlogerie as hl};
use shared::voies::{self, Horaire, Voie};

/// Blocs par tick.
pub(crate) const ALLURE_CREMAILLERE: f64 = 0.24;
const ALLURE_LAC: f64 = 0.3;
const ALLURE_COL: f64 = 0.26;
/// L'arret a un relais ; la ou on l'a appelee.
const AU_RELAIS: u32 = 240;
const APPELEE: u32 = 500;
/// A cette distance d'un joueur, ils avancent.
const VU: f64 = 320.0;
/// La diligence ne revient pas devant le meme joueur avant deux minutes.
const REPASSE: u64 = 2400;

/// Tourne doucement `yaw` vers `but`.
fn virer(yaw: &mut f64, but: f64, pas: f64) {
    let mut d = (but - *yaw).rem_euclid(std::f64::consts::TAU);
    if d > std::f64::consts::PI {
        d -= std::f64::consts::TAU;
    }
    *yaw += d.clamp(-pas, pas);
}

impl Server {
    /// L'heure du monde en ticks du jour, et combien il en passe a chaque tick du serveur.
    pub(crate) fn heure_des_lignes(&self) -> (f64, f64) {
        ((self.day as f64 + self.time) * 24000.0, 24000.0 / (self.game.get(shared::gamerules::DUREE_DU_JOUR).max(1) as f64 * 60.0 * TPS as f64))
    }

    pub(crate) fn horaire_du_train(&self, v: &Voie) -> Horaire {
        let (allure, wagons) = crate::horaires::rame(v.nom);
        Horaire::de((v.pts.len() as f64 - 9.0 - wagons as f64 * crate::horaires::ATTELAGE) / allure * self.heure_des_lignes().1, shared::util::hash(v.nom.0, 0x7E1, v.nom.1, v.nom.2 as u32))
    }

    fn horaire_du_bateau(&self, r: &bateaux::Route) -> Horaire {
        Horaire::de((r.pts.len() as f64 / ALLURE_LAC + 120.0) * self.heure_des_lignes().1, shared::util::hash(r.nom.0, 0x7E2, r.nom.1, 0))
    }

    pub(crate) fn tick_correspondances(&mut self, seed: Seed) {
        if self.tick % 40 == 11 {
            self.reprendre_les_lignes(seed);
        }
        if self.tick % 100 == 31 {
            self.appeler_les_bateaux(seed);
            for (_, p) in self.presents() {
                self.appeler_la_diligence(seed, p, None);
            }
        }
        let joueurs = self.presents();
        for i in 0..self.mobs.len() {
            let m = &self.mobs[i];
            if !matches!(m.kind, mk::VAPEUR | mk::POSTALE) || m.ride.convoi.is_none() || m.ride.seats.is_empty() && joueurs.iter().all(|(_, p)| p.distance(m.pos) > VU) {
                continue;
            }
            if m.kind == mk::VAPEUR { self.traverser(seed, i) } else { self.trotter(seed, i, &joueurs) }
        }
    }

    /// Un bateau, une diligence que le monde avait gardes retrouvent leur ligne.
    fn reprendre_les_lignes(&mut self, seed: Seed) {
        for i in 0..self.mobs.len() {
            let m = &self.mobs[i];
            if m.ride.convoi.is_some() || !matches!(m.kind, mk::VAPEUR | mk::POSTALE) {
                continue;
            }
            let (x, z) = (m.pos.x, m.pos.z);
            let (voie, s) = if m.kind == mk::VAPEUR {
                let (xi, zi) = (x as i32, z as i32);
                let Some((r, k)) = bateaux::autour(seed, xi - 40, zi - 40, xi + 40, zi + 40).into_iter().map(|r| { let k = r.pres(x, z); (r, k) }).find(|(_, k)| k.1 < 40.0) else { continue };
                (r.nom, k.0 as f64)
            } else {
                let k = bateaux::chemin(x);
                if (bateaux::sur_le_chemin(seed, k, z)[0] - x).abs() > 40.0 {
                    continue;
                }
                ((k, 0, 4), z)
            };
            // Une seule a la fois sur sa ligne : un bateau de trop reste a l'ancre.
            if self.mobs.iter().any(|o| o.ride.convoi.as_ref().is_some_and(|c| c.voie == voie)) {
                continue;
            }
            self.mobs[i].ride.convoi = Some(Convoi { voie, s, sens: 1.0, ..Default::default() });
        }
    }

    /// Celui qui suit cette ligne, et s'il est libre : personne a bord, personne qui le voie.
    fn sur_la_ligne(&self, voie: voies::Nom) -> Option<(usize, bool)> {
        let i = self.mobs.iter().position(|m| m.ride.convoi.as_ref().is_some_and(|c| c.voie == voie))?;
        let m = &self.mobs[i];
        Some((i, m.ride.seats.is_empty() && !self.clients.values().any(|c| c.riding == Some(m.id)) && self.presents().iter().all(|(_, p)| p.distance(m.pos) > VU + 20.0)))
    }

    /// Le met en place : celui qui existe garde sa cale, sinon il nait.
    fn placer(&mut self, kind: mk::Espece, la: Option<usize>, at: Vec3, yaw: f64, c: Convoi) {
        let i = la.or_else(|| {
            let id = self.spawn_vehicle(kind, at, yaw)?;
            self.mobs.iter().position(|m| m.id == id)
        });
        if let Some(m) = i.map(|i| &mut self.mobs[i]) {
            (m.pos, m.yaw, m.vel) = (at, yaw, Vec3::ZERO);
            m.ride.convoi = Some(c);
        }
    }

    // ------------------------------------------------------------------------------------------ le bateau d'un lac

    /// On approche d'un lac : son bateau est la ou le veut son horaire.
    fn appeler_les_bateaux(&mut self, seed: Seed) {
        for (_, p) in self.presents() {
            let (x, z) = (p.x as i32, p.z as i32);
            for r in bateaux::autour(seed, x - 200, z - 200, x + 200, z + 200) {
                if r.pres(p.x, p.z).1 > 200.0 {
                    continue;
                }
                let la = self.sur_la_ligne(r.nom);
                if la.is_some_and(|l| !l.1) {
                    continue;
                }
                let (t, k) = self.heure_des_lignes();
                let (part, sens, attente) = self.horaire_du_bateau(&r).etat(t);
                let s = part * (r.pts.len() - 1) as f64;
                let (q, yaw) = r.place(s);
                // Au quai, il est encore tourne vers la terre.
                let cap = if (sens > 0.0) == (attente == 0.0) { yaw } else { yaw + std::f64::consts::PI };
                let c = Convoi { voie: r.nom, s, sens, attente: (attente / k) as u32, ..Default::default() };
                self.placer(mk::VAPEUR, la.map(|l| l.0), Vec3::new(q[0], seed.sea() as f64 + 0.35, q[1]), cap, c);
            }
        }
    }

    fn traverser(&mut self, seed: Seed, i: usize) {
        let (Some(mut c), pos) = (self.mobs[i].ride.convoi.clone(), self.mobs[i].pos) else { return };
        let Some(r) = bateaux::route(seed, c.voie) else { return };
        let n = (r.pts.len() - 1) as f64;
        let (but, parti) = if c.sens > 0.0 { (n, c.s) } else { (0.0, n - c.s) };
        let reste = (but - c.s) * c.sens;
        if c.attente > 0 {
            c.attente -= 1;
            if c.attente == 60 {
                self.siffler(pos);
            }
        } else if reste <= 0.01 {
            let (t, k) = self.heure_des_lignes();
            c.sens = -c.sens;
            c.attente = (self.horaire_du_bateau(&r).prochain((c.s > n / 2.0) as usize, t) / k).max(200.0) as u32;
            self.siffler(pos);
        } else {
            // Un barrage devant lui : il fait demi-tour.
            let devant = r.place(c.s + c.sens * 9.0).0;
            let barre = (-2..=2).any(|o| self.world.get([devant[0].floor() as i32 + o, seed.sea(), devant[1].floor() as i32]).is_some_and(|(b, m)| blocks::solid(b, m)));
            if barre && reste > 12.0 && parti > 2.0 {
                c.sens = -c.sens;
                self.siffler(pos);
            } else {
                c.s += c.sens * ALLURE_LAC.min(0.02 + reste * 0.02).min(0.03 + parti * 0.02).min(reste);
            }
        }
        let (p, yaw) = r.place(c.s);
        let m = &mut self.mobs[i];
        let p = Vec3::new(p[0], seed.sea() as f64 + 0.35, p[1]);
        // Il quitte le quai en arriere, et ne se tourne qu'au large.
        let parti = if c.sens > 0.0 { c.s } else { n - c.s };
        if parti > 16.0 {
            virer(&mut m.yaw, if c.sens > 0.0 { yaw } else { yaw + std::f64::consts::PI }, 0.03);
        }
        let pas = p - m.pos;
        m.vel = if pas.length() < 3.0 { pas / DT } else { Vec3::ZERO };
        m.pos = p;
        m.ride.convoi = Some(c);
    }

    // ----------------------------------------------------------------------------------------------- la diligence

    /// La diligence vient vers `p`, de deux cent trente blocs ; plus pres si on l'a appelee (`arret`). Vrai si elle vient.
    fn appeler_la_diligence(&mut self, seed: Seed, p: Vec3, arret: Option<f64>) -> bool {
        let k = bateaux::chemin(p.x);
        let voie = (k, 0, 4);
        if (bateaux::sur_le_chemin(seed, k, p.z)[0] - p.x).abs() > if arret.is_some() { 80.0 } else { 120.0 } || !bateaux::carrossable(seed, k, p.z) {
            return false;
        }
        let la = self.sur_la_ligne(voie);
        if let Some((i, false)) = la {
            // Elle est en vue : elle vient jusqu'a celui qui l'appelle.
            if let (Some(c), Some(_)) = (self.mobs[i].ride.convoi.as_mut(), arret) {
                if (c.s - p.z).abs() < VU {
                    c.arret = arret;
                    c.attente = c.attente.min(20);
                    if (p.z - c.s).abs() > 6.0 {
                        c.sens = (p.z - c.s).signum();
                    }
                    return true;
                }
            }
            return false;
        }
        if arret.is_none() && self.vie.diligences.get(&k).is_some_and(|t| self.tick < t + REPASSE) {
            return false;
        }
        let loin = if arret.is_some() { [-110.0, 110.0, -60.0, 60.0] } else { [-230.0, 230.0, -150.0, 150.0] };
        let Some(z) = loin.into_iter().map(|d| p.z + d).find(|z| (0..=46).all(|i| bateaux::carrossable(seed, k, z + (p.z - z) * i as f64 / 46.0))) else { return false };
        self.vie.diligences.insert(k, self.tick);
        let sens = (p.z - z).signum();
        let at = Vec3::from(bateaux::sur_le_chemin(seed, k, z));
        let c = Convoi { voie, s: z, sens, arret, ..Default::default() };
        self.placer(mk::POSTALE, la.map(|l| l.0), at, if sens > 0.0 { 0.0 } else { std::f64::consts::PI }, c);
        true
    }

    /// Un cor de postillon sonne : la diligence repond.
    pub(crate) fn sonner_le_postillon(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let p = Vec3::from(c.pos);
        self.sound([p.x as i32, p.y as i32 + 1, p.z as i32], shared::proto::sound::HORN, 7);
        let vient = self.graine_des_lignes().filter(|s| voies::lignes(*s).is_some_and(|l| l.horaire)).is_some_and(|s| self.appeler_la_diligence(s, p, Some(p.z)));
        self.info(id, if vient { "Un cor répond au loin : la diligence arrive" } else { "Rien ne répond. La diligence passe par le chemin des cols" });
    }

    fn trotter(&mut self, seed: Seed, i: usize, joueurs: &[(u32, Vec3)]) {
        let (Some(mut c), pos) = (self.mobs[i].ride.convoi.clone(), self.mobs[i].pos) else { return };
        let k = c.voie.0;
        if c.attente > 0 {
            c.attente -= 1;
            if c.attente == 40 {
                self.sound([pos.x as i32, pos.y as i32 + 2, pos.z as i32], shared::proto::sound::HORN, 7);
            }
        } else {
            let devant = bateaux::sur_le_chemin(seed, k, c.s + c.sens * 5.5);
            let mur = self.world.get([devant[0].floor() as i32, devant[1].round() as i32 + 1, devant[2].floor() as i32]).is_some_and(|(b, m)| blocks::solid(b, m));
            if mur || !bateaux::carrossable(seed, k, c.s + c.sens * 9.0) {
                c.sens = -c.sens;
                c.attente = 60;
            } else {
                let avant = c.s;
                c.s += c.sens * ALLURE_COL;
                let passe = |z: f64| (avant - z) * (c.s - z) <= 0.0 && avant != z;
                if c.arret.is_none() && bateaux::relais(avant) != bateaux::relais(c.s) {
                    c.attente = AU_RELAIS;
                } else if c.arret.is_some_and(passe) {
                    (c.attente, c.arret) = (APPELEE, None);
                }
            }
            if self.tick % 440 == 5 && joueurs.iter().any(|(_, p)| p.distance(pos) < 150.0) {
                self.sound([pos.x as i32, pos.y as i32 + 2, pos.z as i32], shared::proto::sound::HORN, 7);
            }
        }
        let (q, p, d) = (bateaux::sur_le_chemin(seed, k, c.s - 2.0), bateaux::sur_le_chemin(seed, k, c.s), bateaux::sur_le_chemin(seed, k, c.s + 2.0));
        let but = (d[0] - q[0]).atan2(d[2] - q[2]) + if c.sens > 0.0 { 0.0 } else { std::f64::consts::PI };
        let pente = ((d[1] - q[1]) / 4.0).atan().to_degrees() * c.sens;
        let neuf = c.pencher(pente);
        let m = &mut self.mobs[i];
        let p = Vec3::from(p);
        let pas = p - m.pos;
        m.vel = if pas.length() < 3.0 { pas / DT } else { Vec3::ZERO };
        m.pos = p;
        virer(&mut m.yaw, but, 0.07);
        let (id, etat) = (m.id, c.etat());
        m.ride.convoi = Some(c);
        if neuf {
            self.broadcast(ServerMsg::MobState { id, state: etat, metier: 0 }, None);
        }
    }

    // --------------------------------------------------------------------------------- les billets, le tableau

    /// Le billet que demande ce vehicule, et ce qu'on dit a qui n'en a pas.
    pub(crate) fn billet(&self, v: u32) -> Option<(shared::items::Id, &'static str)> {
        let m = self.mobs.iter().find(|m| m.id == v)?;
        let montagne = m.ride.convoi.as_ref().is_some_and(|c| c.voie.2 == 2);
        match m.kind {
            mk::VAPEUR if m.ride.convoi.is_some() => Some((BILLET, "Il faut un ticket de bateau : le postier, au guichet, en vend")),
            mk::VAPEUR => Some((BILLET, "Il faut un ticket de bateau : le marchand et le cheminot en vendent")),
            mk::POSTALE => Some((BILLET, "Il faut un ticket : le postier, au guichet, en vend")),
            mk::CREMAILLERE | mk::VOITURE if montagne => Some((BILLET_MONTAGNE, "Il faut un billet de montagne : le postier, au guichet, en vend")),
            _ => None,
        }
    }

    /// Le tableau des heures : les prochains departs des quais d'alentour.
    pub(crate) fn lire_le_tableau(&mut self, id: u32, pos: [i32; 3]) {
        let dit = self.prochains_departs(pos);
        self.info(id, &if dit.is_empty() { "Aucun départ d'ici".to_string() } else { dit.join(" · ") });
        self.sound(pos, shared::proto::sound::LEVER, 1);
    }

    pub(crate) fn prochains_departs(&self, pos: [i32; 3]) -> Vec<String> {
        if self.dim == shared::terre::GLOBE {
            return self.prochains_trains(pos);
        }
        let Some(seed) = self.graine_des_lignes().filter(|s| voies::lignes(*s).is_some_and(|l| l.horaire)) else { return vec![] };
        const PRES: i32 = 90;
        let pres = |p: [i32; 3]| (p[0] - pos[0]).abs().max((p[2] - pos[2]).abs()) <= PRES;
        let t = self.heure_des_lignes().0;
        let quand = |h: Horaire, bout: usize| {
            let (h, mn) = hl::heure(((t + h.prochain(bout, t)) / 24000.0).fract());
            hl::dire(h, mn)
        };
        let boite = [pos[0] - PRES, pos[2] - PRES, pos[0] + PRES, pos[2] + PRES];
        let mut out = Vec::new();
        for v in voies::autour(seed, boite[0], boite[1], boite[2], boite[3]) {
            let n = v.pts.len();
            for (bout, i) in [(0, voies::QUAI / 2), (1, n - 1 - voies::QUAI / 2)] {
                if !pres(v.pts[i]) {
                    continue;
                }
                let vers = match (v.nom.2, bout) {
                    (2, 0) => "Train pour le sommet",
                    (2, _) => "Train pour la vallée",
                    _ => "Train du village voisin",
                };
                out.push(if self.ligne_ouverte(&v) { format!("{vers} : {}", quand(self.horaire_du_train(&v), bout)) } else { format!("{vers} : la voie est coupée") });
            }
        }
        for r in bateaux::autour(seed, boite[0], boite[1], boite[2], boite[3]) {
            for bout in 0..2 {
                if pres(r.quais[bout]) {
                    out.push(format!("Bateau pour l'autre rive : {}", quand(self.horaire_du_bateau(&r), bout)));
                }
            }
        }
        let k = bateaux::chemin(pos[0] as f64);
        if (bateaux::sur_le_chemin(seed, k, pos[2] as f64)[0] - pos[0] as f64).abs() < 40.0 && bateaux::carrossable(seed, k, pos[2] as f64) {
            out.push("Diligence : elle s'arrête ici à chaque passage ; un cor de postillon l'appelle".into());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pays() -> (Server, Seed) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(shared::terre::SUISSE);
        let seed = srv.graine_des_lignes().expect("la Suisse");
        (srv, seed)
    }

    fn joueur(srv: &mut Server, at: Vec3) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::mem::forget(rx);
        let mut c = Client::new(tx, at.to_array());
        (c.ready, c.dim) = (true, srv.dim);
        srv.clients.insert(1, c);
    }

    /// Un tick de lignes : l'heure avance avec lui.
    fn tick(srv: &mut Server) {
        srv.tick += 1;
        srv.time += srv.heure_des_lignes().1 / 24000.0;
        if srv.time >= 1.0 {
            srv.time -= 1.0;
            srv.day += 1;
        }
        srv.tick_horaires();
        srv.tick_seats();
    }

    fn de(srv: &Server, v: u32) -> &crate::mobs::Mob {
        srv.mobs.iter().find(|m| m.id == v).expect("il est la")
    }

    /// Le voyageur suit son siege, comme le fait son jeu.
    fn suivre(srv: &mut Server, v: u32) {
        let p = de(srv, v).pos.to_array();
        let c = srv.clients.get_mut(&1).unwrap();
        (c.pos, c.prev) = (p, p);
    }

    /// G8 : la cremaillere part a l'heure du tableau et mene son voyageur au sommet.
    #[test]
    fn la_cremaillere_part_a_l_heure() {
        let (mut srv, seed) = pays();
        let v = (1..6).find_map(|k| voies::autour(seed, -k * 1200, -1200 * k, k * 1200, 1200 * k).into_iter().filter(|v| v.nom.2 == 2).min_by_key(|v| v.pts.len())).expect("une cremaillere");
        let au = |i: usize| Vec3::new(v.pts[i][0] as f64 + 0.5, v.pts[i][1] as f64, v.pts[i][2] as f64 + 0.5);
        joueur(&mut srv, au(6) + Vec3::new(2.5, 0.0, 2.5));
        assert!(srv.prochains_departs(v.pts[8]).iter().any(|d| d.starts_with("Train pour le sommet")), "{:?}", srv.prochains_departs(v.pts[8]));
        let h = srv.horaire_du_train(&v);
        let k = srv.heure_des_lignes().1;
        let depart = h.prochain(0, srv.heure_des_lignes().0) / k;
        let (mut tours, mut parti) = (0.0, None);
        let mut rame = None;
        while parti.is_none() {
            tick(&mut srv);
            tours += 1.0;
            assert!(tours < depart + 60.0, "il n'est pas parti a l'heure : {depart} {rame:?}");
            rame = srv.mobs.iter().find(|m| m.ride.convoi.as_ref().is_some_and(|c| c.rang == 1 && c.voie == v.nom)).map(|m| m.id);
            if let Some(r) = rame.filter(|_| srv.clients[&1].riding.is_none()) {
                let c = de(&srv, r).ride.convoi.clone().unwrap();
                if c.sens > 0.0 && c.attente > 0 {
                    assert!(!srv.embarquer(1, r), "sans billet, non");
                    srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(BILLET_MONTAGNE, 1));
                    assert!(srv.embarquer(1, r) && srv.clients[&1].inv[0].is_none());
                    srv.set_ride(1, Some(r));
                }
            }
            if let Some(r) = srv.clients[&1].riding {
                let c = de(&srv, r).ride.convoi.clone().unwrap();
                parti = (c.attente == 0).then_some(tours);
            }
        }
        assert!((parti.unwrap() - depart).abs() < 45.0, "parti a {parti:?} au lieu de {depart}");
        let r = rame.unwrap();
        let mut penche = false;
        while de(&srv, r).pos.distance(au(v.pts.len() - 8)) > 14.0 {
            tick(&mut srv);
            suivre(&mut srv, r);
            penche |= mk::pente_du_convoi(mk::VOITURE, de(&srv, r).ride.convoi.as_ref().unwrap().etat()) > 15.0;
            tours += 1.0;
            assert!(tours < depart + h.trajet / k + 400.0, "il n'arrive pas : {:?}", de(&srv, r).pos);
        }
        assert!(penche && srv.clients[&1].riding == Some(r));
    }

    /// G10 : a deux ; le premier est monte, le second arrive quand le train est parti. Le tableau lui dit le suivant, et
    /// le suivant le prend.
    #[test]
    fn un_train_manque_se_rattrape() {
        let (mut srv, seed) = pays();
        let v = (1..6).find_map(|k| voies::autour(seed, -k * 1200, -1200 * k, k * 1200, 1200 * k).into_iter().filter(|v| v.nom.2 == 2).min_by_key(|v| v.pts.len())).expect("une cremaillere");
        let quai = Vec3::new(v.pts[6][0] as f64 + 3.0, v.pts[6][1] as f64, v.pts[6][2] as f64 + 3.0);
        joueur(&mut srv, quai);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, quai.to_array());
        (c.ready, c.dim) = (true, srv.dim);
        srv.clients.insert(2, c);
        for id in [1, 2] {
            srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(BILLET_MONTAGNE, 1));
        }
        // La rame a quai, prete a monter.
        let a_quai = |srv: &Server| srv.mobs.iter().find(|m| m.pos.distance(quai) < 14.0 && m.ride.convoi.as_ref().is_some_and(|c| c.rang == 1 && c.voie == v.nom && c.sens > 0.0 && c.attente > 0)).map(|m| m.id);
        let mut n = 0;
        let mut attendre = |srv: &mut Server, la: bool| loop {
            tick(srv);
            if let Some(r) = srv.clients[&1].riding {
                suivre(srv, r);
            }
            n += 1;
            assert!(n < 60_000, "il ne vient pas");
            if a_quai(srv).is_some() == la {
                break;
            }
        };
        attendre(&mut srv, true);
        let r = a_quai(&srv).unwrap();
        assert!(srv.embarquer(1, r));
        srv.set_ride(1, Some(r));
        attendre(&mut srv, false);
        assert!(srv.clients[&1].riding == Some(r) && srv.clients[&2].riding.is_none(), "l'un est parti, l'autre pas");
        assert!(srv.prochains_departs(v.pts[8]).iter().any(|d| d.starts_with("Train pour le sommet : ")), "le tableau dit le suivant");
        assert!(srv.clients[&2].inv[0].is_some(), "son billet lui reste");
        attendre(&mut srv, true);
        let r = a_quai(&srv).unwrap();
        assert!(srv.embarquer(2, r) && srv.clients[&2].inv[0].is_none());
    }

    /// G9 : le bateau traverse le lac a son heure, et ne perd ni son voyageur ni sa cale, meme apres une nuit dans le
    /// fichier du monde.
    #[test]
    fn le_bateau_du_lac_ne_perd_rien() {
        let (mut srv, seed) = pays();
        let r = bateaux::autour(seed, -3000, -1000, 3000, 4000).into_iter().min_by_key(|r| r.pts.len()).expect("un lac");
        let q = r.quais[0];
        joueur(&mut srv, Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5));
        srv.appeler_les_bateaux(seed);
        let v = srv.mobs.iter().find(|m| m.kind == mk::VAPEUR).expect("le bateau").id;
        srv.world.cargo.insert(v, vec![Some(Stack::new(shared::items::BREAD, 7)); 54]);
        // Le monde se ferme et se rouvre : il a oublie sa ligne, il la retrouve.
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().ride.convoi = None;
        srv.reprendre_les_lignes(seed);
        assert_eq!(de(&srv, v).ride.convoi.as_ref().map(|c| c.voie), Some(r.nom));
        let quai = Vec3::new(q[0] as f64, seed.sea() as f64, q[2] as f64);
        let a_quai = |srv: &Server| de(srv, v).ride.convoi.as_ref().is_some_and(|c| c.attente > 0 && c.sens > 0.0);
        let mut tours = 0;
        while !a_quai(&srv) {
            tick(&mut srv);
            tours += 1;
            assert!(tours < 24_000, "il ne vient pas");
        }
        assert!(de(&srv, v).pos.distance(quai) < mk::portee(mk::VAPEUR), "du quai, on l'atteint : {:?} {quai:?}", de(&srv, v).pos);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(BILLET, 1));
        assert!(srv.embarquer(1, v));
        srv.set_ride(1, Some(v));
        let (b, mut avant) = (r.quais[1], de(&srv, v).pos);
        while de(&srv, v).pos.distance(Vec3::new(b[0] as f64, seed.sea() as f64, b[2] as f64)) > 10.0 {
            tick(&mut srv);
            suivre(&mut srv, v);
            assert!(de(&srv, v).pos.distance(avant) < 0.6, "un bond en {avant:?}");
            avant = de(&srv, v).pos;
            tours += 1;
            assert!(tours < 48_000, "il n'arrive pas");
        }
        assert_eq!(srv.clients[&1].riding, Some(v));
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::VAPEUR && m.ride.convoi.as_ref().is_some_and(|c| c.voie == r.nom)).count(), 1);
        // Tout le monde descend et s'en va : il reste la, sa cale pleine.
        srv.set_ride(1, None);
        srv.clients.get_mut(&1).unwrap().pos = [90_000.0, 200.0, 0.0];
        for _ in 0..400 {
            tick(&mut srv);
        }
        assert!(srv.world.cargo[&v].iter().all(|s| s.is_some_and(|s| s.n == 7)) && de(&srv, v).hp > 0.0);
    }

    /// G9 : le cor appelle la diligence, elle s'arrete devant celui qui a sonne, l'emmene au relais, et garde ses malles.
    #[test]
    fn la_diligence_repond_au_cor() {
        let (mut srv, seed) = pays();
        let p = Vec3::from(bateaux::sur_le_chemin(seed, 0, bateaux::RELAIS * 2.0 + 90.0));
        joueur(&mut srv, p + Vec3::X * 3.0);
        srv.sonner_le_postillon(1);
        let v = srv.mobs.iter().find(|m| m.kind == mk::POSTALE).expect("elle vient").id;
        srv.world.cargo.insert(v, vec![Some(Stack::new(shared::items::BREAD, 3)); 27]);
        let mut tours = 0;
        while de(&srv, v).ride.convoi.as_ref().unwrap().attente == 0 {
            tick(&mut srv);
            tours += 1;
            assert!(tours < 1200, "elle ne s'arrete pas");
        }
        assert!(de(&srv, v).pos.distance(p) < 6.0, "{:?} {p:?}", de(&srv, v).pos);
        assert!(!srv.embarquer(1, v));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(BILLET, 2));
        assert!(srv.embarquer(1, v));
        srv.set_ride(1, Some(v));
        for _ in 0..APPELEE + 10 {
            tick(&mut srv);
            suivre(&mut srv, v);
        }
        // Au relais suivant, elle s'arrete d'elle-meme.
        while de(&srv, v).ride.convoi.as_ref().unwrap().attente == 0 {
            tick(&mut srv);
            suivre(&mut srv, v);
            tours += 1;
            assert!(tours < 6000, "pas de relais");
        }
        let c = de(&srv, v).ride.convoi.clone().unwrap();
        assert!((c.s / bateaux::RELAIS - (c.s / bateaux::RELAIS).round()).abs() < 0.01, "{c:?}");
        assert_eq!(srv.clients[&1].riding, Some(v));
        assert!(srv.world.cargo[&v].iter().all(|s| s.is_some()));
        assert!(srv.prochains_departs([p.x as i32, p.y as i32, p.z as i32]).iter().any(|d| d.starts_with("Diligence")));
    }
}
