//! Ce qui suit sa ligne tout seul (lots H11 et H12) : le train et le bateau a aubes.
//!
//! - Une voie ou il manque des rails se repare a la main (voir `shared::usa::voies`) : chaque trou comble se garde, et
//!   quand il n'en reste plus, les deux villes sont reliees. Des lors un train y va et vient, trente secondes a chaque
//!   gare ; si un rail saute devant lui, il attend.
//! - Les nuits de pleine lune, un train pale passe sur les vieilles voies, meme celles qui n'ont plus tous leurs rails.
//!   On peut y monter : il depose ses voyageurs a la gare du bout, et s'efface.
//! - Le bateau a aubes descend et remonte le fleuve. Il fait escale aux debarcaderes. Il se garde avec le monde, ses
//!   54 cases comprises ; rien ne le casse, et il ne disparait jamais avec quelqu'un a bord.
use super::*;
use crate::vie::Nom;
use shared::blocks::*;
use shared::gen::Seed;
use shared::mobs as mk;
use shared::usa::eaux;
use shared::voies;

/// Ce que suit une locomotive ou une voiture.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Convoi {
    pub voie: Nom,
    /// Sa place sur la voie, en rails depuis le depart.
    pub s: f64,
    /// Vers la fin (1) ou vers le depart (-1).
    pub sens: f64,
    /// Ticks d'arret qui restent.
    pub attente: u32,
    pub fantome: bool,
    /// La locomotive est le rang 0.
    pub rang: u8,
    /// La pente, en degres, le nez en l'air ; la ou une diligence s'arretera pour celui qui l'appelle.
    pub pente: i16,
    pub arret: Option<f64>,
    /// Sur une vraie ligne (`trains`) : de combien de ticks il est en retard.
    pub retard: f64,
}

impl Convoi {
    /// Ce que son etat dit aux joueurs.
    pub(crate) fn etat(&self) -> i16 {
        mk::etat_du_convoi(self.fantome, self.pente as f64)
    }

    /// Prend cette pente. Vrai si cela se voit.
    pub(crate) fn pencher(&mut self, pente: f64) -> bool {
        // De deux en deux degres : rien ne tremble.
        let neuve = (pente / 2.0).round() as i16 * 2;
        std::mem::replace(&mut self.pente, neuve) != neuve
    }
}

/// L'allure d'une ligne, et le nombre de ses voitures : la cremaillere en pousse une seule, au pas.
pub(crate) fn rame(voie: Nom) -> (f64, u8) {
    if voie.2 == 2 { (crate::correspondances::ALLURE_CREMAILLERE, 1) } else { (ALLURE, VOITURES) }
}

/// Blocs par tick.
const ALLURE: f64 = 0.36;
const ALLURE_FANTOME: f64 = 0.5;
const ALLURE_VAPEUR: f64 = 0.17;
/// D'une voiture a la suivante.
pub(crate) const ATTELAGE: f64 = 6.1;
const VOITURES: u8 = 2;
/// L'arret en gare, a l'escale.
const EN_GARE: u32 = 600;
const A_QUAI: i32 = 500;
/// A cette distance d'un joueur, un convoi existe.
const VU: f64 = 320.0;
/// La pleine lune : la premiere nuit de chaque cycle de huit.
pub(crate) const LUNE: u64 = 8;

impl Server {
    /// La graine de ce pays, si des trains et des bateaux y suivent leur ligne.
    pub(crate) fn graine_des_lignes(&self) -> Option<Seed> {
        shared::terre::nation(self.dim).filter(|n| n.lignes.is_some()).map(|_| self.world.graine())
    }

    /// Le train y roule-t-il ? Une voie entierement reparee ; une ligne a l'heure qui n'a jamais eu de trou.
    pub(crate) fn ligne_ouverte(&self, v: &voies::Voie) -> bool {
        self.vie.lignes.contains(&v.nom) || v.manques.is_empty() && v.nom.2 == 2
    }

    /// Est-ce une nuit de pleine lune ?
    pub(crate) fn pleine_lune(&self) -> bool {
        self.jour_ici() % LUNE == 0 && (0.54..0.95).contains(&self.heure_ici())
    }

    /// Les joueurs presents dans ce pays : leur numero, leur place.
    pub(crate) fn presents(&self) -> Vec<(u32, Vec3)> {
        self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim).map(|(id, c)| (*id, Vec3::from(c.pos))).filter(|(_, p)| !self.par_groupe || self.ici_de(*p) == self.ici).collect()
    }

    /// A chaque tick, apres les creatures.
    pub(crate) fn tick_horaires(&mut self) {
        let Some(seed) = self.graine_des_lignes() else { return };
        if self.tick % 40 == 7 {
            self.appeler_les_trains(seed);
        }
        if voies::lignes(seed).is_some_and(|l| l.horaire) {
            self.tick_correspondances(seed);
        } else {
            if self.tick % 100 == 31 {
                self.appeler_le_vapeur(seed);
            }
            self.naviguer(seed);
        }
        self.rouler(seed);
    }

    // ------------------------------------------------------------------------------------------------ le train

    /// Un rail vient d'etre pose en `p` : comble-t-il le trou d'une voie ?
    pub(crate) fn rail_pose(&mut self, id: u32, p: [i32; 3]) {
        let Some(seed) = self.graine_des_lignes() else { return };
        for v in voies::autour(seed, p[0], p[2], p[0], p[2]) {
            let Some(t) = v.rail(p).and_then(|i| v.trou(i)) else { continue };
            let [a, b] = v.manques[t];
            if self.vie.trous.contains(&(v.nom, t)) || !(a..=b).all(|i| self.world.get(v.pts[i]).is_some_and(|x| shared::signal::is_rail(x.0))) {
                continue;
            }
            self.vie.trous.insert((v.nom, t));
            // Les rails se raccordent, pentes comprises, comme au premier jour.
            for i in a.saturating_sub(1)..=(b + 1).min(v.pts.len() - 2) {
                if self.world.get(v.pts[i]).is_some_and(|x| x.0 == RAIL) {
                    self.world.set(v.pts[i], RAIL, v.meta(i));
                }
            }
            let reste = v.manques.len() - (0..v.manques.len()).filter(|t| self.vie.trous.contains(&(v.nom, *t))).count();
            if reste > 0 {
                let (ici, long) = (v.rail(p).unwrap_or(0), v.pts.len());
                let loin = (0..v.manques.len()).filter(|t| !self.vie.trous.contains(&(v.nom, *t))).map(|t| v.manques[t][0].abs_diff(ici)).min().unwrap_or(long);
                self.info(id, &format!("La voie tient de nouveau ici. Encore {reste} trou{} ; le plus proche est à {loin} rails.", if reste > 1 { "s" } else { "" }));
                continue;
            }
            self.vie.lignes.insert(v.nom);
            let mots = v.villes.map(|s| shared::villages::villes(seed, s[0], s[2], s[0], s[2]).first().map_or("une ville", |v| v.sorte.nom));
            for (p, pos) in self.presents() {
                if pos.distance(Vec3::new(v.pts[a][0] as f64, v.pts[a][1] as f64, v.pts[a][2] as f64)) < VU {
                    self.info(p, &format!("La voie est réparée : le train relie de nouveau {} et {}.", mots[0], mots[1]));
                }
            }
            self.sound(p, shared::proto::sound::BONSHO, 0);
        }
    }

    /// Les convois naissent quand on est assez pres pour les voir.
    fn appeler_les_trains(&mut self, seed: Seed) {
        let horaire = voies::lignes(seed).is_some_and(|l| l.horaire);
        let lune = self.pleine_lune() && !horaire;
        let jour = self.day;
        for (_, p) in self.presents() {
            let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
            for v in voies::autour(seed, x - 120, z - 120, x + 120, z + 120) {
                let la = self.mobs.iter().any(|m| m.ride.convoi.as_ref().is_some_and(|c| c.voie == v.nom));
                if la {
                    continue;
                }
                let pres = v.pts.iter().enumerate().map(|(i, q)| (i, (q[0] as f64 - p.x).hypot(q[2] as f64 - p.z))).min_by(|a, b| a.1.total_cmp(&b.1));
                let Some((i, d)) = pres.filter(|x| x.1 < 120.0) else { continue };
                let cle = format!("{},{},{}", v.nom.0, v.nom.1, v.nom.2);
                if lune && d < 90.0 && self.vie.fantomes.get(&cle) != Some(&jour) {
                    // Il vient du bout le plus lointain, a cent trente rails d'ici.
                    let n = v.pts.len();
                    let sens = if i > n / 2 { 1.0 } else { -1.0 };
                    let s = (i as f64 - sens * 130.0).clamp(1.0, n as f64 - 2.0);
                    self.vie.fantomes.insert(cle, jour);
                    self.former(&v, s, sens, true, 0);
                } else if horaire && self.ligne_ouverte(&v) {
                    // Il est la ou le veut l'horaire ; trop loin d'ici, il attend pour naitre.
                    let (t, k) = self.heure_des_lignes();
                    let (part, sens, attente) = self.horaire_du_train(&v).etat(t);
                    let traine = ATTELAGE * rame(v.nom).1 as f64;
                    let part = if sens > 0.0 { part } else { 1.0 - part };
                    let d = part * (v.pts.len() as f64 - 9.0 - traine);
                    let s = if sens > 0.0 { 4.0 + traine + d } else { v.pts.len() as f64 - 5.0 - traine - d };
                    if Vec3::from(v.place(s).0).distance(p) < VU - 20.0 {
                        self.former(&v, s, sens, false, (attente / k) as u32);
                    }
                } else if self.vie.lignes.contains(&v.nom) && !lune {
                    // Il attend a la gare la plus proche.
                    let n = v.pts.len() as f64;
                    let (s, sens) = if (i as f64) < n / 2.0 { (4.0 + ATTELAGE * VOITURES as f64, 1.0) } else { (n - 5.0 - ATTELAGE * VOITURES as f64, -1.0) };
                    self.former(&v, s, sens, false, EN_GARE);
                }
            }
        }
    }

    /// Met un convoi sur les rails.
    pub(crate) fn former(&mut self, v: &voies::Voie, s: f64, sens: f64, fantome: bool, attente: u32) {
        let cremaillere = v.nom.2 == 2;
        for rang in 0..=rame(v.nom).1 {
            let ici = s - sens * ATTELAGE * rang as f64;
            let (p, yaw) = v.place(ici);
            let Some(id) = self.spawn_vehicle(if rang > 0 { mk::VOITURE } else if cremaillere { mk::CREMAILLERE } else { mk::LOCOMOTIVE }, Vec3::from(p), if sens > 0.0 { yaw } else { yaw + std::f64::consts::PI }) else { return };
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.ride.convoi = Some(Convoi { voie: v.nom, s: ici, sens, attente, fantome, rang, ..Default::default() });
            }
            self.broadcast(ServerMsg::MobState { id, state: mk::etat_du_convoi(fantome, 0.0), metier: 0 }, None);
        }
    }

    fn rouler(&mut self, seed: Seed) {
        let tetes: Vec<(u32, Convoi)> = self.mobs.iter().filter(|m| matches!(m.kind, mk::LOCOMOTIVE | mk::CREMAILLERE)).filter_map(|m| m.ride.convoi.clone().map(|c| (m.id, c))).collect();
        if tetes.is_empty() {
            return;
        }
        let joueurs = self.presents();
        let horaire = voies::lignes(seed).is_some_and(|l| l.horaire);
        for (_, mut c) in tetes {
            let Some(v) = voies::voie(seed, c.voie) else { continue };
            let rames: Vec<u32> = self.mobs.iter().filter(|m| m.ride.convoi.as_ref().is_some_and(|k| k.voie == c.voie)).map(|m| m.id).collect();
            let passagers: Vec<u32> = self.clients.iter().filter(|(_, k)| k.riding.is_some_and(|r| rames.contains(&r))).map(|(id, _)| *id).collect();
            let at = Vec3::from(v.place(c.s).0);
            let n = v.pts.len() as f64;
            let (vite, wagons) = rame(c.voie);
            // Seul au monde, ou au matin : il s'efface (jamais avec quelqu'un a bord).
            let seul = passagers.is_empty() && joueurs.iter().all(|(_, p)| p.distance(at) > VU);
            let bout = if c.sens > 0.0 { n - 5.0 } else { 4.0 };
            let arrive = (bout - c.s) * c.sens <= 0.0;
            if seul || c.fantome && (arrive || !self.pleine_lune() && passagers.is_empty()) {
                for r in rames {
                    self.descendre_a_la_gare(&v, r, c.sens);
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == r) {
                        m.dead = true;
                    }
                }
                continue;
            }
            if c.attente > 0 {
                c.attente -= 1;
                if c.attente == 60 && !c.fantome {
                    self.siffler(at);
                }
            } else if arrive {
                // Le convoi repart dans l'autre sens : la locomotive passe en tete.
                self.siffler(at);
                c.sens = -c.sens;
                c.s += c.sens * ATTELAGE * wagons as f64;
                c.attente = if horaire {
                    let (t, k) = self.heure_des_lignes();
                    (self.horaire_du_train(&v).prochain((c.sens < 0.0) as usize, t) / k).max(100.0) as u32
                } else {
                    EN_GARE
                };
            } else {
                // Un rail qui manque devant l'arrete, sauf s'il est d'un autre monde.
                let devant = (c.s + c.sens * 4.5).clamp(1.0, n - 2.0) as usize;
                let libre = c.fantome || self.world.get(v.pts[devant]).is_none_or(|b| shared::signal::is_rail(b.0));
                if libre {
                    let reste = ((bout - c.s) * c.sens).max(0.0);
                    let allure = if c.fantome { ALLURE_FANTOME } else { vite };
                    c.s += c.sens * allure.min(0.04 + reste * 0.02);
                } else if self.tick % 200 == 0 {
                    self.siffler(at);
                    for p in &passagers {
                        self.info(*p, "Le train s'arrête : il manque un rail devant.");
                    }
                }
            }
            let mut penches = Vec::new();
            for r in rames {
                let Some(m) = self.mobs.iter_mut().find(|m| m.id == r) else { continue };
                let Some(k) = m.ride.convoi.as_mut() else { continue };
                (k.sens, k.attente) = (c.sens, c.attente);
                k.s = c.s - c.sens * ATTELAGE * k.rang as f64;
                let (p, yaw) = v.place(k.s);
                let avant = m.pos;
                m.pos = Vec3::from(p);
                m.vel = (m.pos - avant) / DT;
                m.yaw = if c.sens > 0.0 { yaw } else { yaw + std::f64::consts::PI };
                if k.pencher(v.pente(k.s) * c.sens) {
                    let (id, state) = (m.id, k.etat());
                    penches.push(ServerMsg::MobState { id, state, metier: 0 });
                }
            }
            for m in penches {
                self.broadcast(m, None);
            }
        }
    }

    /// Ceux qui sont dans cette voiture descendent sur le quai du bout.
    fn descendre_a_la_gare(&mut self, v: &voies::Voie, r: u32, sens: f64) {
        let qui: Vec<u32> = self.clients.iter().filter(|(_, c)| c.riding == Some(r)).map(|(id, _)| *id).collect();
        self.unseat_all(r);
        let i = if sens > 0.0 { v.pts.len() - 8 } else { 7 };
        let (p, long_x) = (v.pts[i], v.pts[i][0] != v.pts[i + 1][0]);
        // Du cote des x ou z negatifs : en face de la gare, le sol est libre.
        let quai = if long_x { [p[0] as f64 + 0.5, p[1] as f64 + 0.1, p[2] as f64 - 1.5] } else { [p[0] as f64 - 1.5, p[1] as f64 + 0.1, p[2] as f64 + 0.5] };
        for id in qui {
            self.move_ent(crate::ordres::Ent::Player(id), quai, self.dim, None);
        }
    }

    pub(crate) fn siffler(&self, at: Vec3) {
        self.sound([at.x.floor() as i32, at.y.floor() as i32 + 2, at.z.floor() as i32], shared::proto::sound::HORN, 4);
    }

    // ----------------------------------------------------------------------------------------- le bateau a aubes

    /// Un joueur approche du fleuve : le bateau n'est jamais bien loin. S'il navigue a vide au bout du pays, il revient
    /// en amont, avec sa cale telle quelle.
    fn appeler_le_vapeur(&mut self, seed: Seed) {
        for (_, p) in self.presents() {
            let Some(k) = eaux::fleuve(seed, p.x as i32, p.z as i32) else { continue };
            let x = eaux::x_du_fleuve(seed, k, p.z);
            if (x - p.x).abs() > 200.0 {
                continue;
            }
            let Some(z) = [-230.0, 230.0, -150.0, 150.0].into_iter().map(|d| p.z + d).find(|z| {
                // Tout le chemin jusqu'ici doit passer.
                (0..=23).all(|i| eaux::navigable(seed, k, z + (p.z - z) * i as f64 / 23.0))
            }) else { continue };
            let sens = (p.z - z).signum();
            let la = self.mobs.iter().find(|m| m.kind == mk::VAPEUR && eaux::fleuve(seed, m.pos.x as i32, m.pos.z as i32) == Some(k)).map(|m| m.id);
            let at = Vec3::new(eaux::x_du_fleuve(seed, k, z), seed.sea() as f64 + 0.35, z);
            match la {
                None => {
                    if let Some(id) = self.spawn_vehicle(mk::VAPEUR, at, 0.0) {
                        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                            m.ride.push = Vec3::new(sens, 0.0, 0.0);
                        }
                    }
                }
                Some(id) => {
                    let occupe = self.clients.values().any(|c| c.riding == Some(id) || c.dim == self.dim && self.mobs.iter().any(|m| m.id == id && m.pos.distance(Vec3::from(c.pos)) < VU + 80.0));
                    if !occupe {
                        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                            m.pos = at;
                            m.ride.push = Vec3::new(sens, 0.0, 0.0);
                            m.ride.fuel = 0;
                        }
                    }
                }
            }
        }
    }

    fn naviguer(&mut self, seed: Seed) {
        let joueurs = self.presents();
        for i in 0..self.mobs.len() {
            if self.mobs[i].kind != mk::VAPEUR || self.mobs[i].hp <= 0.0 {
                continue;
            }
            let (pos, mut sens, mut attente) = (self.mobs[i].pos, self.mobs[i].ride.push.x, self.mobs[i].ride.fuel);
            let a_bord = !self.mobs[i].ride.seats.is_empty();
            // Personne ne le voit : il attend, il ne s'use pas a naviguer pour rien.
            if !a_bord && joueurs.iter().all(|(_, p)| p.distance(pos) > VU) {
                continue;
            }
            let Some(k) = eaux::fleuve(seed, pos.x as i32, pos.z as i32) else { continue };
            if sens == 0.0 {
                sens = 1.0;
            }
            let mut z = pos.z;
            if attente > 0 {
                attente -= 1;
                if attente == 60 {
                    self.siffler(pos);
                }
            } else {
                // Le bout du fleuve, ou un barrage : il fait demi-tour.
                let barre = |z: f64| {
                    let x = eaux::x_du_fleuve(seed, k, z);
                    (-2..=2).any(|o| self.world.get([x.floor() as i32 + o, seed.sea(), z.floor() as i32]).is_some_and(|(b, m)| blocks::solid(b, m)))
                };
                if !eaux::navigable(seed, k, z + sens * 14.0) || barre(z + sens * 9.0) {
                    sens = -sens;
                }
                let avant = eaux::escale(z);
                z += sens * ALLURE_VAPEUR;
                let ici = eaux::escale(z);
                if ici != avant && eaux::ponton(seed, k, ici.max(avant) as i32).is_some() {
                    attente = A_QUAI;
                    self.siffler(pos);
                }
            }
            let (x, x2) = (eaux::x_du_fleuve(seed, k, z), eaux::x_du_fleuve(seed, k, z + sens * 6.0));
            let but = (x2 - x).atan2(sens * 6.0);
            let m = &mut self.mobs[i];
            let mut d = (but - m.yaw).rem_euclid(std::f64::consts::TAU);
            if d > std::f64::consts::PI {
                d -= std::f64::consts::TAU;
            }
            // Il tourne lentement, meme pour un demi-tour.
            m.yaw += d.clamp(-0.02, 0.02);
            // Un coude brusque se prend en glissant.
            let x = if (x - m.pos.x).abs() < 24.0 { m.pos.x + (x - m.pos.x).clamp(-0.2, 0.2) } else { x };
            let p = Vec3::new(x, seed.sea() as f64 + 0.35, z);
            // Il glisse d'une courbe a l'autre.
            let pas = p - m.pos;
            m.vel = if pas.length() < 3.0 { pas / DT } else { Vec3::ZERO };
            m.pos = p;
            m.ride.push = Vec3::new(sens, 0.0, 0.0);
            m.ride.fuel = attente;
        }
    }

    /// Monter dans le bateau, la diligence ou la cremaillere demande un billet ; les autres trains, rien. Vrai si le
    /// joueur peut monter.
    pub(crate) fn embarquer(&mut self, id: u32, v: u32) -> bool {
        let Some((billet, sans)) = self.billet(v) else { return true };
        let Some(c) = self.clients.get_mut(&id) else { return false };
        if c.mode == shared::rules::CREATIVE {
            return true;
        }
        let Some(s) = c.inv.iter_mut().find(|s| s.is_some_and(|s| s.id == billet)) else {
            self.info(id, sans);
            return false;
        };
        *s = s.and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
        c.inv_dirty = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::apport::BILLET;

    fn pays() -> (Server, Seed) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(shared::terre::USA);
        let seed = srv.graine_des_lignes().expect("les USA");
        (srv, seed)
    }

    fn joueur(srv: &mut Server, at: [f64; 3]) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::mem::forget(rx);
        let mut c = Client::new(tx, at);
        (c.ready, c.dim) = (true, srv.dim);
        srv.clients.insert(1, c);
    }

    fn va(srv: &mut Server, at: Vec3) {
        let c = srv.clients.get_mut(&1).unwrap();
        (c.pos, c.prev) = (at.to_array(), at.to_array());
    }

    /// H11 : on repose les rails qui manquent, la ligne s'ouvre, le train vient et mene son passager a l'autre ville.
    #[test]
    fn une_voie_reparee_mene_d_une_ville_a_l_autre() {
        let (mut srv, seed) = pays();
        let v = (1..8).find_map(|k| voies::autour(seed, -k * 1500, -1500 * k, k * 1500, 1500 * k).into_iter().filter(|v| !v.manques.is_empty()).min_by_key(|v| v.pts.len())).expect("une voie");
        let bout = |i: usize| Vec3::new(v.pts[i][0] as f64 + 0.5, v.pts[i][1] as f64, v.pts[i][2] as f64 + 0.5);
        joueur(&mut srv, (bout(4) + Vec3::new(1.5, 0.0, 1.5)).to_array());
        srv.day = 3;
        for (t, [a, b]) in v.manques.iter().enumerate() {
            assert!(!srv.vie.lignes.contains(&v.nom), "pas avant le dernier trou");
            for i in *a..=*b {
                let p = v.pts[i];
                srv.world.ensure((p[0] >> 4, p[2] >> 4));
                assert!(!shared::signal::is_rail(srv.world.get(p).unwrap().0), "le trou {t} est vide");
                srv.world.set(p, RAIL, v.meta(i));
                srv.rail_pose(1, p);
            }
        }
        assert!(srv.vie.lignes.contains(&v.nom));
        srv.appeler_les_trains(seed);
        let rames: Vec<u32> = srv.mobs.iter().filter(|m| m.ride.convoi.is_some()).map(|m| m.id).collect();
        assert_eq!(rames.len(), 1 + VOITURES as usize);
        srv.set_ride(1, Some(rames[1]));
        let mut tours = 0;
        // Le client mene son joueur avec son siege : ici, c'est la voiture qu'on suit.
        let ici = |srv: &Server| srv.mobs.iter().find(|m| m.id == rames[1]).unwrap().pos;
        while ici(&srv).distance(bout(v.pts.len() - 8)) > 14.0 {
            srv.tick += 1;
            srv.rouler(seed);
            srv.tick_seats();
            tours += 1;
            assert!(tours < 20 * 60 * 10, "le train n'arrive pas : {:?}", ici(&srv));
        }
        assert_eq!(srv.clients[&1].riding, Some(rames[1]));
        // Le monde s'en souvient.
        let garde: crate::vie::Vie = serde_json::from_slice(&serde_json::to_vec(&srv.vie).unwrap()).unwrap();
        assert_eq!(garde, srv.vie);
        // Tout le monde part : le train s'efface.
        srv.set_ride(1, None);
        va(&mut srv, bout(0) + Vec3::new(5000.0, 0.0, 0.0));
        srv.rouler(seed);
        assert!(srv.mobs.iter().all(|m| m.ride.convoi.is_none() || m.dead));
    }

    /// Le train fantome : une nuit de pleine lune, meme sur une voie coupee, une fois par nuit.
    #[test]
    fn le_train_fantome_passe_a_la_pleine_lune() {
        let (mut srv, seed) = pays();
        let v = (1..8).find_map(|k| voies::autour(seed, -k * 1500, -1500 * k, k * 1500, 1500 * k).into_iter().next()).expect("une voie");
        let milieu = v.pts[v.pts.len() / 2];
        joueur(&mut srv, [milieu[0] as f64 + 4.0, milieu[1] as f64, milieu[2] as f64 + 4.0]);
        for (jour, heure, passe) in [(8, 0.25, false), (9, 0.75, false), (8, 0.75, true)] {
            (srv.day, srv.time) = (jour, heure);
            srv.appeler_les_trains(seed);
            assert_eq!(srv.mobs.iter().any(|m| m.kind == mk::LOCOMOTIVE), passe, "jour {jour}, heure {heure}");
        }
        assert!(srv.mobs.iter().filter_map(|m| m.ride.convoi.as_ref()).all(|c| c.fantome));
        for _ in 0..20 * 60 * 5 {
            srv.tick += 1;
            srv.rouler(seed);
        }
        assert!(srv.mobs.iter().all(|m| m.ride.convoi.is_none() || m.dead), "il s'en va");
        srv.mobs.clear();
        srv.appeler_les_trains(seed);
        assert!(srv.mobs.is_empty(), "une seule fois par nuit");
    }

    /// H12 : le bateau vient, s'arrete au ponton, prend un ticket et descend le fleuve.
    #[test]
    fn le_vapeur_prend_un_ticket_et_fait_escale() {
        let (mut srv, seed) = pays();
        let (k, n, quai) = (-2..3).flat_map(|k| (2..20).map(move |n| (k, n))).find_map(|(k, n)| eaux::ponton(seed, k, n).map(|q| (k, n, q))).expect("un ponton");
        let at = Vec3::new(quai.0 as f64, seed.sea() as f64 + 1.0, quai.2 as f64);
        joueur(&mut srv, at.to_array());
        srv.world.ensure((quai.0 >> 4, quai.2 >> 4));
        assert_eq!(srv.world.get([quai.0, seed.sea(), quai.2]).unwrap().0, shared::woods::planks(shared::woods::CYPRES));
        srv.appeler_le_vapeur(seed);
        let v = srv.mobs.iter().find(|m| m.kind == mk::VAPEUR).expect("le bateau").id;
        let mut tours = 0;
        let bord = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).map(|m| (m.pos, m.ride.fuel)).unwrap();
        while bord(&srv).1 == 0 {
            srv.naviguer(seed);
            tours += 1;
            assert!(tours < 20 * 60 * 5, "le bateau ne vient pas : {:?} vers {quai:?}", bord(&srv).0);
        }
        assert!((bord(&srv).0.z - quai.2 as f64).abs() < 2.0 && (bord(&srv).0.x - at.x).abs() < 12.0, "{:?} {k} {n}", bord(&srv).0);
        assert!(!srv.embarquer(1, v), "sans ticket, non");
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(BILLET, 2));
        assert!(srv.embarquer(1, v));
        assert_eq!(srv.clients[&1].inv[0].unwrap().n, 1);
        srv.set_ride(1, Some(v));
        let depart = bord(&srv).0.z;
        for _ in 0..20 * 90 {
            srv.naviguer(seed);
        }
        assert!((bord(&srv).0.z - depart).abs() > 100.0);
    }
}
