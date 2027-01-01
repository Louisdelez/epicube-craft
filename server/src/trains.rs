//! Les vrais trains de la Terre (`docs/plan-terre/10-trains.md`) : sur les lignes de `shared::planete::rails`, un train
//! passe dans chaque sens toutes les quatre minutes environ et s'arrete a toutes les gares.
//!
//! Ou est un train se calcule d'apres l'heure : rien n'est garde, et ceux que personne ne voit n'existent pas. Un train
//! qu'on a arrete (un mur sur la voie, un rail casse, un autre train devant lui) prend du retard, et le rattrape en gare.
use super::*;
use crate::horaires::Convoi;
use glam::DVec3;
use shared::mobs as mk;
use shared::planete::globe;
use shared::planete::rails::{reseau, Ligne, Reseau};
use shared::planete::rails_pose::ECART;
use std::rc::Rc;

/// Le nom d'un train : sa ligne, son numero, et ceci, qu'aucune autre ligne n'a.
const VRAI: u8 = 5;
/// A cette distance d'un joueur, un train existe ; un peu plus loin, il s'efface.
const VU: f64 = 300.0;
const PERDU: f64 = 350.0;
/// D'une voiture a la suivante.
const ATTELAGE: f64 = 8.75;
/// Ce qu'un train gagne de vitesse par tick, en blocs par tick.
const ELAN: f64 = 0.012;
/// L'arret en gare, et au bout de la ligne.
const EN_GARE: f64 = 400.0;
const AU_BOUT: f64 = 900.0;
/// D'un train au suivant, a peu pres.
const CADENCE: f64 = 4800.0;
/// Un joueur ne fait pas rouler plus de trains que cela.
const TRAINS: usize = 14;

/// La vitesse (blocs par tick) et le nombre de vehicules, selon l'allure de la ligne.
fn rame(allure: u8) -> (f64, usize) {
    match allure { 0 => (0.6, 2), 2 => (2.0, 6), _ => (1.2, 4) }
}

/// L'horaire d'une ligne, dans un sens puis dans l'autre.
#[derive(Clone, Debug)]
struct Horaire {
    vite: f64,
    /// Pour chaque sens, les places des arrets depuis le depart de ce sens, et quand on arrive a chacun, quand on en part.
    sens: [Vec<(f64, f64, f64)>; 2],
    /// Un aller et retour, et combien de trains le font a la fois.
    tour: f64,
    trains: i64,
    decalage: f64,
}

/// Le temps d'un trajet de `d` metres, arret a arret.
fn duree(d: f64, vite: f64) -> f64 {
    if d >= vite * vite / ELAN { d / vite + vite / ELAN } else { 2.0 * (d / ELAN).sqrt() }
}

/// Ou l'on en est de ce trajet apres `t` ticks.
fn avance(d: f64, vite: f64, t: f64) -> f64 {
    let total = duree(d, vite);
    if t <= 0.0 {
        return 0.0;
    }
    if t >= total {
        return d;
    }
    let pointe = vite.min((d * ELAN).sqrt());
    let elan = pointe / ELAN;
    if t < elan {
        ELAN * t * t / 2.0
    } else if t > total - elan {
        d - ELAN * (total - t).powi(2) / 2.0
    } else {
        pointe * (t - elan / 2.0)
    }
}

/// L'inverse : quand on passe a `x` metres du depart.
fn passage(d: f64, vite: f64, x: f64) -> f64 {
    let (mut a, mut b) = (0.0, duree(d, vite));
    for _ in 0..30 {
        let m = (a + b) / 2.0;
        if avance(d, vite, m) < x { a = m } else { b = m }
    }
    (a + b) / 2.0
}

impl Horaire {
    fn de(l: &Ligne, g: u32) -> Horaire {
        let (vite, _) = rame(l.allure);
        let places: Vec<f64> = l.arrets.iter().map(|a| a.0).collect();
        let suivre = |p: Vec<f64>| {
            let mut v = vec![(0.0, 0.0, AU_BOUT)];
            for w in p.windows(2) {
                let (d, avant) = ((w[1] - w[0]).abs(), v[v.len() - 1]);
                let la = avant.2 + duree(d, vite);
                v.push((avant.0 + d, la, la + EN_GARE));
            }
            v
        };
        let aller = suivre(places.clone());
        let retour = suivre(places.into_iter().rev().collect());
        let tour = aller[aller.len() - 1].1 + retour[retour.len() - 1].1;
        let trains = (tour / CADENCE).round().max(1.0) as i64;
        Horaire { vite, sens: [aller, retour], tour, trains, decalage: (g % 4800) as f64 }
    }

    fn cadence(&self) -> f64 {
        self.tour / self.trains as f64
    }

    /// La ligne, au temps `t` d'un train : (le sens, la distance depuis le depart de ce sens, le dernier arret, ce qu'il
    /// reste a y attendre).
    fn etat(&self, t: f64) -> (usize, f64, usize, f64) {
        let mut t = t.rem_euclid(self.tour);
        let demi = self.sens[0][self.sens[0].len() - 1].1;
        let k = (t >= demi) as usize;
        if k == 1 {
            t -= demi;
        }
        let v = &self.sens[k];
        let i = v.partition_point(|a| a.1 <= t).clamp(1, v.len() - 1) - 1;
        let (de, _, part) = v[i];
        if t < part { (k, de, i, part - t) } else { (k, de + avance(v[i + 1].0 - de, self.vite, t - part), i, 0.0) }
    }

    /// Quand un train passe a `d` metres du depart de ce sens, sur la montre de `etat`.
    fn quand(&self, k: usize, d: f64) -> f64 {
        let v = &self.sens[k];
        let avant = if k == 1 { self.sens[0][self.sens[0].len() - 1].1 } else { 0.0 };
        if d <= 0.0 {
            return avant;
        }
        let i = v.partition_point(|a| a.0 < d).clamp(1, v.len() - 1) - 1;
        avant + v[i].2 + passage(v[i + 1].0 - v[i].0, self.vite, d - v[i].0)
    }
}

/// Ce que le serveur retient des trains.
#[derive(Default)]
pub(crate) struct Trains {
    horaires: HashMap<u32, Rc<Horaire>>,
    /// Ce qu'on a deja dit a chaque passager : son train et la gare annoncee.
    dits: HashMap<u32, (crate::vie::Nom, u32)>,
    /// Quel train attend quel autre.
    attend: HashMap<crate::vie::Nom, crate::vie::Nom>,
}

/// Des trains qui s'attendent en rond ne repartiraient jamais : le premier par le nom passe. Est-ce celui-ci ?
fn passe_d_abord(attend: &HashMap<crate::vie::Nom, crate::vie::Nom>, nom: crate::vie::Nom) -> bool {
    let mut q = nom;
    for _ in 0..attend.len() {
        match attend.get(&q) {
            Some(n) if *n == nom => return true,
            Some(n) if *n > nom => q = *n,
            _ => return false,
        }
    }
    false
}

/// Un point d'une ligne, meme un peu au-dela de ses bouts : sa direction sur la Terre et la hauteur des rails.
fn axe(r: &Reseau, l: &Ligne, s: f64) -> (DVec3, f64) {
    let bout = |(v, de, a): (u32, f32, f32), plus: f64, fin: bool| {
        let sens = if a >= de { 1.0 } else { -1.0 };
        let q = if fin { a as f64 + sens * plus } else { de as f64 - sens * plus };
        let (d, y, _) = r.place(v, q);
        (d, y)
    };
    if s < 0.0 {
        bout(l.bouts[0], -s, false)
    } else if s > l.long() {
        bout(l.bouts[l.bouts.len() - 1], s - l.long(), true)
    } else {
        r.sur_la_ligne(l, s)
    }
}

/// Le train roule a gauche au Japon et en Suisse, a droite aux Etats-Unis.
fn cote(pays: [u8; 2]) -> f64 {
    if &pays == b"US" { ECART } else { -ECART }
}

/// Ou est un vehicule centre en `s` metres sur la ligne, a `lat` metres a droite de l'axe : sa place dans le monde plat,
/// son lacet et sa pente (le nez vers la fin de la ligne).
fn poser(r: &Reseau, l: &Ligne, s: f64, lat: f64) -> (Vec3, f64, f64) {
    // Les rails sont au plan entier le plus proche : la caisse glisse d'un plan a l'autre, sans s'enfoncer ni voler.
    let essieu = |s: f64| {
        let y = (-2..=2).map(|k| axe(r, l, s + k as f64 * 1.5).1.round()).sum::<f64>() / 5.0;
        (axe(r, l, s).0, y)
    };
    let (q, d) = (essieu(s - 3.0), essieu(s + 3.0));
    let au = |(d, y): (DVec3, f64)| {
        let (x, z) = globe::colonne(d);
        DVec3::new(x, y, z)
    };
    let milieu = au(((q.0 + d.0).normalize(), (q.1 + d.1) / 2.0));
    let f = globe::piece(milieu);
    let plat = |p: DVec3| globe::vers_piece(p, f).map_or(p, |p| p.pos);
    let (a, b) = (plat(au(q)), plat(au(d)));
    let c = b - a;
    let long = c.x.hypot(c.z).max(1e-6);
    let droite = DVec3::new(-c.z, 0.0, c.x) / long;
    (milieu + droite * lat + DVec3::Y * 0.0625, c.x.atan2(c.z), (c.y / long).atan().to_degrees())
}

impl Server {
    fn horaire_de(&mut self, l: u32) -> Rc<Horaire> {
        let r = reseau();
        self.trains.horaires.entry(l).or_insert_with(|| Rc::new(Horaire::de(&r.lignes[l as usize], shared::util::hash(l as i32, 0x7A1, 0, 0)))).clone()
    }

    /// Le temps d'un train : l'horloge, decalee de son rang, moins son retard.
    fn heure_du_train(&self, h: &Horaire, k: i64, retard: f64) -> f64 {
        self.tick as f64 + h.decalage + k as f64 * h.cadence() - retard
    }

    /// Chaque tick, sur la Terre seulement : dans l'Astral, personne ne conduit.
    pub(crate) fn tick_trains(&mut self) {
        if self.dim != shared::terre::GLOBE || reseau().lignes.is_empty() {
            return;
        }
        if self.tick % 20 == 9 {
            self.appeler_les_vrais_trains();
        }
        self.rouler_les_vrais_trains();
    }

    /// Les trains qui passent pres de quelqu'un naissent, la ou l'heure les veut.
    fn appeler_les_vrais_trains(&mut self) {
        let r = reseau();
        for (_, p) in self.presents() {
            if globe::au_coeur(p.z) || p.y < -500.0 {
                continue;
            }
            // Un train en retard roule loin de la ou l'heure le veut : il existe deja, meme hors de vue d'ici.
            let vrais = || self.mobs.iter().filter_map(|m| Some((m, m.ride.convoi.as_ref()?.voie))).filter(|(_, v)| v.2 == VRAI);
            let mut la: HashSet<crate::vie::Nom> = vrais().map(|x| x.1).collect();
            let mut pres = vrais().filter(|(m, _)| m.pos.distance(p) < PERDU + 50.0).map(|x| x.1).collect::<HashSet<_>>().len();
            let mut naitre: Vec<(f64, u32, i64)> = Vec::new();
            for (loin, voie, s) in r.pres(globe::direction(p.x, p.z), VU) {
                let autour = (VU * VU - loin * loin).sqrt();
                for l in r.lignes_de(voie) {
                    let (ligne, h) = (&r.lignes[l as usize], self.horaire_de(l));
                    let (debut, fin) = (ligne.arrets[0].0, ligne.arrets[ligne.arrets.len() - 1].0);
                    for q in ligne.places(voie, s, VU) {
                        for sens in 0..2 {
                            let d = if sens == 0 { q - debut } else { fin - q };
                            let (t0, t1) = (h.quand(sens, d - autour), h.quand(sens, (d + autour).min(fin - debut)));
                            // Au bout de la ligne, il attend de repartir.
                            let t1 = if d + autour >= fin - debut { t1 + AU_BOUT } else { t1 };
                            let zero = self.heure_du_train(&h, 0, 0.0);
                            let (a, b) = (((t0 - zero) / h.cadence()).ceil() as i64, ((t1 - zero) / h.cadence()).floor() as i64);
                            for k in a..=b.min(a + h.trains - 1) {
                                naitre.push((loin, l, k.rem_euclid(h.trains)));
                            }
                        }
                    }
                }
            }
            naitre.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, l, k) in naitre {
                let nom = (l as i32, k as i32, VRAI);
                if pres >= TRAINS {
                    break;
                }
                if !la.contains(&nom) && self.former_le_train(l, k, p) {
                    la.insert(nom);
                    pres += 1;
                }
            }
        }
    }

    /// Les places de tous les vehicules d'un train, d'apres sa montre : (la place, le lacet, la pente).
    fn places_du_train(h: &Horaire, l: &Ligne, t: f64) -> Vec<(Vec3, f64, f64)> {
        let r = reseau();
        let (k, d, i, _) = h.etat(t);
        let (_, n) = rame(l.allure);
        let bord = cote(r.voies[l.bouts[0].0 as usize].pays);
        // Au sortir du bout de la ligne, il passe d'une voie a l'autre.
        let passe = if i == 0 { (d / 90.0).clamp(0.0, 1.0) } else { 1.0 };
        let passe = passe * passe * (3.0 - 2.0 * passe) * 2.0 - 1.0;
        let sens = if k == 0 { 1.0 } else { -1.0 };
        let s = if k == 0 { l.arrets[0].0 + d } else { l.arrets[l.arrets.len() - 1].0 - d };
        (0..n).map(|v| poser(r, l, s + (v as f64 - (n - 1) as f64 / 2.0) * ATTELAGE, bord * sens * passe)).collect()
    }

    /// Met un train sur sa voie, s'il y a la place. Vrai s'il est la.
    fn former_le_train(&mut self, l: u32, k: i64, p: Vec3) -> bool {
        let r = reseau();
        let (ligne, h) = (&r.lignes[l as usize], self.horaire_de(l));
        let t = self.heure_du_train(&h, k, 0.0);
        let places = Self::places_du_train(&h, ligne, t);
        let milieu = places[places.len() / 2].0;
        if !(milieu.distance(p) < VU) || self.mobs.iter().any(|m| m.ride.convoi.is_some() && places.iter().any(|q| q.0.distance(m.pos) < 9.0)) {
            return false;
        }
        let pays = r.voies[ligne.bouts[0].0 as usize].pays;
        let sorte = if ligne.allure == 2 { mk::SHINKANSEN } else { match &pays { b"JP" => mk::RAME_JAPON, b"US" => mk::RAME_USA, _ => mk::RAME_SUISSE } };
        let n = places.len();
        for (v, (at, yaw, pente)) in places.into_iter().enumerate() {
            let bout = v == 0 || v + 1 == n;
            let (yaw, pente) = if v == 0 { (yaw + std::f64::consts::PI, -pente) } else { (yaw, pente) };
            let Some(id) = self.spawn_vehicle(mk::RAMES[sorte][!bout as usize], at, yaw) else { return false };
            let mut c = Convoi { voie: (l as i32, k as i32, VRAI), rang: v as u8, sens: 1.0, ..Default::default() };
            c.pencher(pente);
            let state = c.etat();
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.ride.convoi = Some(c);
            }
            self.broadcast(ServerMsg::MobState { id, state, metier: 0 }, None);
        }
        true
    }

    fn rouler_les_vrais_trains(&mut self) {
        let r = reseau();
        let mut trains: std::collections::BTreeMap<crate::vie::Nom, Vec<(u8, usize)>> = Default::default();
        for (i, m) in self.mobs.iter().enumerate().filter(|(_, m)| !m.dead) {
            if let Some(c) = m.ride.convoi.as_ref().filter(|c| c.voie.2 == VRAI) {
                trains.entry(c.voie).or_default().push((c.rang, i));
            }
        }
        self.trains.attend.retain(|n, _| trains.contains_key(n));
        if trains.is_empty() {
            return;
        }
        let joueurs = self.presents();
        // Ou est chacun, pour ne pas se rattraper.
        let tous: Vec<(crate::vie::Nom, Vec3)> = trains.iter().flat_map(|(n, v)| v.iter().map(|x| (*n, self.mobs[x.1].pos))).collect();
        for (nom, mut rames) in trains {
            rames.sort_unstable();
            let Some(l) = r.lignes.get(nom.0 as usize) else { continue };
            let h = self.horaire_de(nom.0 as u32);
            let ids: Vec<u32> = rames.iter().map(|x| self.mobs[x.1].id).collect();
            let passagers: Vec<u32> = self.clients.iter().filter(|(_, c)| c.riding.is_some_and(|v| ids.contains(&v))).map(|(id, _)| *id).collect();
            let milieu = self.mobs[rames[rames.len() / 2].1].pos;
            if passagers.is_empty() && joueurs.iter().all(|(_, p)| p.distance(milieu) > PERDU) {
                for (_, i) in &rames {
                    self.mobs[*i].dead = true;
                }
                continue;
            }
            let mut retard = self.mobs[rames[0].1].ride.convoi.as_ref().map_or(0.0, |c| c.retard);
            let t = self.heure_du_train(&h, nom.1 as i64, retard);
            let (sens, _, i, attente) = h.etat(t);
            let devant = if attente > 0.0 { None } else { self.suit(r, l, &h, t, nom, &tous) };
            match devant {
                Some(q) => self.trains.attend.insert(nom, q),
                None => self.trains.attend.remove(&nom),
            };
            if attente > 0.0 {
                // En gare, il rattrape son retard.
                if retard > 0.0 && attente > 100.0 {
                    retard = (retard - 1.0).max(0.0);
                }
                if attente > 60.0 && attente <= 61.0 {
                    self.siffler(milieu);
                }
            } else if devant.is_some() && !passe_d_abord(&self.trains.attend, nom) || self.barre(r, l, &h, t) {
                retard += 1.0;
                if self.tick % 200 == 0 {
                    self.siffler(milieu);
                    for p in &passagers {
                        self.info(*p, "Le train attend que la voie soit libre.");
                    }
                }
            }
            let places = Self::places_du_train(&h, l, self.heure_du_train(&h, nom.1 as i64, retard));
            let mut penches = Vec::new();
            for (v, i) in &rames {
                let Some(&(at, yaw, pente)) = places.get(*v as usize) else { continue };
                let (yaw, pente) = if *v == 0 { (yaw + std::f64::consts::PI, -pente) } else { (yaw, pente) };
                let m = &mut self.mobs[*i];
                let pas = at - m.pos;
                m.vel = if pas.length() < 6.0 { pas / DT } else { Vec3::ZERO };
                (m.pos, m.yaw) = (at, yaw);
                let Some(c) = m.ride.convoi.as_mut() else { continue };
                c.retard = retard;
                if c.pencher(pente) {
                    penches.push(ServerMsg::MobState { id: m.id, state: c.etat(), metier: 0 });
                }
            }
            for m in penches {
                self.broadcast(m, None);
            }
            // La gare suivante, dite une fois a chaque passager.
            if !passagers.is_empty() {
                let n = l.arrets.len();
                let arret = |k: usize| l.arrets[if sens == 0 { k } else { n - 1 - k }].1;
                let (suivante, bout) = (arret((i + 1).min(n - 1)), i + 2 >= n);
                let nom_de = |g: u32| &r.gares[g as usize].nom;
                for p in passagers {
                    if self.trains.dits.insert(p, (nom, suivante)) != Some((nom, suivante)) {
                        self.info(p, &if bout { format!("Prochain arrêt : {}, terminus", nom_de(suivante)) } else { format!("Prochain arrêt : {}. Direction {}", nom_de(suivante), nom_de(arret(n - 1))) });
                    }
                }
            }
        }
    }

    /// Le train que celui-ci doit laisser passer, de quatre a trente metres devant ; de deux qui se genent, un seul attend.
    fn suit(&self, r: &Reseau, l: &Ligne, h: &Horaire, t: f64, nom: crate::vie::Nom, tous: &[(crate::vie::Nom, Vec3)]) -> Option<crate::vie::Nom> {
        let (sens, s, nez, bord) = Self::nez(r, l, h, t);
        [6.0, 14.0, 22.0, 30.0].into_iter().find_map(|x| {
            let p = poser(r, l, s + sens * (nez + x), bord).0;
            tous.iter().find(|(q, o)| *q != nom && (x < 10.0 || *q < nom) && o.distance(p) < 3.2).map(|x| x.0)
        })
    }

    /// Son sens, son milieu sur la ligne, de la au nez, et de quel cote de l'axe il roule.
    fn nez(r: &Reseau, l: &Ligne, h: &Horaire, t: f64) -> (f64, f64, f64, f64) {
        let (k, d, _, _) = h.etat(t);
        let sens = if k == 0 { 1.0 } else { -1.0 };
        let s = if k == 0 { l.arrets[0].0 + d } else { l.arrets[l.arrets.len() - 1].0 - d };
        (sens, s, rame(l.allure).1 as f64 / 2.0 * ATTELAGE, cote(r.voies[l.bouts[0].0 as usize].pays) * sens)
    }

    /// La voie est-elle coupee devant ce train : un mur, un rail casse ?
    fn barre(&self, r: &Reseau, l: &Ligne, h: &Horaire, t: f64) -> bool {
        let (_, d, i, _) = h.etat(t);
        let (sens, s, nez, bord) = Self::nez(r, l, h, t);
        let la = |x: f64| poser(r, l, s + sens * (nez + x), bord).0;
        // Au sortir d'un bout de ligne, ou d'une voie a une autre, il n'est pas tout a fait sur des rails : rien a lire.
        let devant = s + sens * nez;
        if i == 0 && d < 100.0 || l.cumul[1..l.cumul.len() - 1].iter().any(|c| (c - devant).abs() < shared::planete::rails::GLISSE + 10.0) {
            return false;
        }
        // Un mur, meme d'un seul bloc : la rame avance de plus d'un bloc par tick.
        let place = |x: f64| {
            let p = la(x);
            [p.x.floor() as i32, p.y.round() as i32, p.z.floor() as i32]
        };
        let dur = |c: [i32; 3], h: i32| self.world.get([c[0], c[1] + h, c[2]]).is_some_and(|(b, m)| blocks::solid(b, m));
        if [2.6, 3.4, 4.2, 5.0, 5.8].into_iter().map(place).any(|c| dur(c, 1) && dur(c, 2)) {
            return true;
        }
        let c = place(5.0);
        let lire = |dx: i32, dy: i32, dz: i32| self.world.get([c[0] + dx, c[1] + dy, c[2] + dz]);
        // Loin des yeux, les cubes ne sont pas la : la voie est bonne. A une bifurcation, le rail est un peu a cote.
        let autour = || (-3..=3).flat_map(|x| (-3..=3).flat_map(move |z| (-1..=1).map(move |y| (x, y, z))));
        autour().all(|(x, y, z)| lire(x, y, z).is_some()) && !autour().any(|(x, y, z)| lire(x, y, z).is_some_and(|b| shared::signal::is_rail(b.0)))
    }

    /// Qui descend d'un vrai train a l'arret se retrouve sur le quai, a cote de sa voiture.
    pub(crate) fn sur_le_quai(&mut self, id: u32, v: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == v && mk::rame(m.kind).is_some()) else { return };
        if m.vel.length() > 1.0 {
            return;
        }
        let (at, yaw) = (m.pos, m.yaw);
        let cote = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        // Le cote ou le quai est a hauteur de pieds : du solide a la hauteur du rail, du vide au-dessus.
        let la = [1.0, -1.0].into_iter().flat_map(|c| [3.0, 3.6, 4.2].map(|d| at + cote * (c * d))).find(|p| {
            let c = [p.x.floor() as i32, at.y.round() as i32, p.z.floor() as i32];
            let dur = |y: i32| self.world.get([c[0], c[1] + y, c[2]]).is_some_and(|(b, m)| blocks::solid(b, m));
            dur(0) && !dur(1) && !dur(2)
        });
        if let Some(p) = la {
            self.move_ent(crate::ordres::Ent::Player(id), [p.x, at.y.round() + 1.05, p.z], self.dim, None);
        }
    }

    /// Les prochains trains des gares d'alentour, pour le tableau des heures.
    pub(crate) fn prochains_trains(&self, pos: [i32; 3]) -> Vec<String> {
        let r = reseau();
        let mut out: Vec<(f64, String)> = Vec::new();
        for (_, voie, s) in r.pres(globe::direction(pos[0] as f64 + 0.5, pos[2] as f64 + 0.5), 60.0) {
            for g in r.gares_de(voie).filter(|g| (r.gares[*g as usize].s as f64 - s).abs() < r.gares[*g as usize].demi() + 20.0) {
                for l in r.lignes_de(voie) {
                    let ligne = &r.lignes[l as usize];
                    let n = ligne.arrets.len();
                    let Some(i) = ligne.arrets.iter().position(|a| a.1 == g) else { continue };
                    let h = Horaire::de(ligne, shared::util::hash(l as i32, 0x7A1, 0, 0));
                    for k in 0..2 {
                        let i = if k == 0 { i } else { n - 1 - i };
                        if i + 1 == n {
                            continue;
                        }
                        let avant = if k == 1 { h.sens[0][n - 1].1 } else { 0.0 };
                        let reste = (avant + h.sens[k][i].2 - self.heure_du_train(&h, 0, 0.0)).rem_euclid(h.cadence());
                        let vers = ligne.arrets[if k == 0 { n - 1 } else { 0 }].1;
                        out.push((reste, r.gares[vers as usize].nom.clone()));
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.dedup_by(|a, b| a.1 == b.1);
        out.into_iter().take(5).map(|(t, vers)| {
            let mn = (t / (TPS as f64 * 60.0)).round() as i32;
            format!("{vers} : {}", if mn == 0 { "départ imminent".into() } else { format!("dans {mn} min") })
        }).collect()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn joueur(srv: &mut Server, at: Vec3) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, at.to_array());
        (c.ready, c.dim) = (true, srv.dim);
        srv.clients.insert(1, c);
        rx
    }

    fn va(srv: &mut Server, at: Vec3) {
        let c = srv.clients.get_mut(&1).unwrap();
        (c.pos, c.prev) = (at.to_array(), at.to_array());
    }

    fn quai(g: u32) -> Vec3 {
        let (d, y) = reseau().quai(g);
        let (x, z) = globe::colonne(d);
        Vec3::new(x, y + 1.0, z)
    }

    fn gare(nom: &str) -> u32 {
        // Celle ou passe un train.
        let r = reseau();
        r.lignes.iter().flat_map(|l| &l.arrets).map(|a| a.1).find(|g| r.gares[*g as usize].nom == nom).unwrap()
    }

    #[test]
    fn l_horaire_tourne_rond() {
        for (i, l) in reseau().lignes.iter().enumerate().step_by(13) {
            let h = Horaire::de(l, i as u32);
            assert!(h.tour.is_finite() && h.trains >= 1);
            // Jamais de saut, jamais plus vite que permis ; a chaque arret, il attend.
            let mut avant = None;
            for k in 0..400 {
                let t = h.tour * k as f64 / 400.0;
                let (sens, d, _, _) = h.etat(t);
                let (s2, d2, _, _) = h.etat(t + 1.0);
                if sens == s2 {
                    assert!(d2 >= d - 1e-6 && d2 - d <= h.vite + 1e-6, "ligne {i} : {d} puis {d2}");
                }
                if let Some((s, x)) = avant {
                    assert!(s != sens || d >= x, "il recule");
                }
                avant = Some((sens, d));
            }
            // `quand` est l'inverse d'`etat`.
            for sens in 0..2 {
                let bout = h.sens[sens].last().unwrap().0;
                for part in [0.13, 0.5, 0.88] {
                    let (s, d, _, _) = h.etat(h.quand(sens, bout * part) + 0.01);
                    assert!(s == sens && (d - bout * part).abs() < 2.0, "ligne {i}, sens {sens} : {d} pour {}", bout * part);
                }
            }
        }
    }

    /// On attend a la gare, le train vient, on monte, il mene a la gare suivante ; le tableau l'avait annonce.
    #[test]
    fn un_train_mene_a_la_gare_suivante() {
        if !crate::planete::prete() {
            return;
        }
        for nom in ["Gornergrat", "Kitakamakura", "Filisur", "Tokyo", "Zürich HB", "Olten", "Bern", "Osaka", "Denver", "Chicago"] {
            let r = reseau();
            let Some(g) = r.lignes.iter().flat_map(|l| &l.arrets).map(|a| a.1).find(|g| r.gares[*g as usize].nom.eq_ignore_ascii_case(nom)) else { panic!("{nom} : pas de gare") };
            let mut srv = Server::new(7, None);
            srv.spawning = false;
            srv.enter(shared::terre::GLOBE);
            let rx = joueur(&mut srv, quai(g));
            let tableau = srv.prochains_trains([quai(g).x as i32, quai(g).y as i32, quai(g).z as i32]);
            assert!(!tableau.is_empty(), "{nom} : le tableau est vide");
            // Il s'arrete a quai : une voiture immobile a moins de trente metres.
            let mut t = 0;
            let v = loop {
                srv.tick += 1;
                srv.tick_trains();
                t += 1;
                assert!(t < 20 * 60 * 12, "{nom} : aucun train");
                srv.mobs.retain(|m| !m.dead);
                if let Some(m) = srv.mobs.iter().find(|m| m.ride.convoi.is_some() && m.vel.length() < 0.01 && m.pos.distance(quai(g)) < 30.0 && t > 5) {
                    break m.id;
                }
            };
            srv.set_ride(1, Some(v));
            let de = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).map(|m| (m.pos, m.vel.length()));
            let depart = de(&srv).unwrap().0;
            let mut parti = false;
            let (mut t, mut total) = (0, 0);
            loop {
                srv.tick += 1;
                let avant = de(&srv).unwrap().0;
                let retard = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).and_then(|m| m.ride.convoi.as_ref()).map_or(0.0, |c| c.retard);
                let r0 = retard(&srv);
                srv.tick_trains();
                srv.mobs.retain(|m| !m.dead);
                // Il peut aussi attendre qu'un autre train libere la voie.
                let attend = retard(&srv) > r0;
                let (la, vite) = de(&srv).expect("le train de mon passager ne disparait pas");
                assert!(la.distance(avant) < 2.5, "{nom} : un saut de {}", la.distance(avant));
                va(&mut srv, la);
                srv.tick_seats();
                parti |= la.distance(depart) > 100.0;
                // La gare suivante est parfois a cent kilometres ; mais il ne reste jamais cinq minutes sans avancer.
                t = if la.distance(avant) > 0.01 { 0 } else { t + 1 };
                total += 1;
                assert!(t < 20 * 60 * 5 && total < 20 * 60 * 180, "{nom} : il n'arrive nulle part, {la:?}, immobile depuis {t}, parti depuis {total}");
                if parti && vite < 0.01 && !attend {
                    let autre = reseau().pres(globe::direction(la.x, la.z), 60.0).iter().any(|(_, voie, s)| reseau().gares_de(*voie).any(|x| x != g && (reseau().gares[x as usize].s as f64 - s).abs() < 40.0));
                    assert!(autre, "{nom} : arrete en pleine voie");
                    break;
                }
            }
            assert_eq!(srv.clients[&1].riding, Some(v));
            assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Info { text } if text.starts_with("Prochain arrêt"))), "{nom} : rien n'est annonce");
        }
    }

    /// Sur les vrais rails, il ne se croit pas bloque ; un mur l'arrete, et il repart quand on l'ote.
    #[test]
    fn un_mur_arrete_le_train_les_rails_non() {
        if !crate::planete::prete() {
            return;
        }
        for (nom, metres) in [("Kamakura", 500.0), ("Filisur", 700.0), ("Gornergrat", 500.0), ("Denver", 300.0)] {
            let mut srv = Server::new(7, None);
            srv.spawning = false;
            srv.enter(shared::terre::GLOBE);
            let r = reseau();
            let g = gare(nom);
            let _rx = joueur(&mut srv, quai(g));
            let q = &r.gares[g as usize];
            let l = (0..r.lignes.len()).find(|l| r.lignes[*l].arrets.iter().any(|a| a.1 == g)).unwrap() as u32;
            let (ligne, h) = (&r.lignes[l as usize], srv.horaire_de(l));
            let i = ligne.arrets.iter().position(|a| a.1 == g).unwrap();
            // Le train quitte cette gare, dans le sens ou il reste de la ligne.
            let (sens, i) = if i + 1 < ligne.arrets.len() { (0, i) } else { (1, 0) };
            let part = if sens == 1 { h.sens[0].last().unwrap().1 } else { 0.0 } + h.sens[sens][i].2;
            let zero = srv.heure_du_train(&h, 0, 0.0);
            srv.tick += (part - 40.0 - zero).rem_euclid(h.tour) as u64;
            assert!(srv.former_le_train(l, 0, quai(g)), "{nom}");
            let de = |srv: &Server| srv.mobs.iter().find(|m| m.ride.convoi.is_some()).map(|m| m.pos).unwrap();
            let retard = |srv: &Server| srv.mobs.iter().find_map(|m| m.ride.convoi.as_ref()).unwrap().retard;
            let (depart, mut mur, mut attendu): (Vec3, Option<([i32; 3], i32)>, i32) = (de(&srv), None, 0);
            for t in 0..6000 {
                srv.tick += 1;
                for p in srv.mobs.iter().filter(|m| m.ride.convoi.is_some()).map(|m| m.pos).collect::<Vec<_>>() {
                    for d in 0..27 {
                        srv.world.charger_cube(crate::cubes::cle_de([p.x as i32 + (d % 3 - 1) * 14, p.y as i32 + (d / 9 - 1) * 14, p.z as i32 + (d / 3 % 3 - 1) * 14]));
                    }
                }
                let avant = retard(&srv);
                srv.rouler_les_vrais_trains();
                let la = de(&srv);
                va(&mut srv, la);
                if let Some((p, jusqu)) = mur {
                    if t == jusqu {
                        assert!(attendu > 40, "{nom} : le mur ne l'arrete pas ({attendu})");
                        for h in 0..5 {
                            srv.world.set([p[0], p[1] + h, p[2]], AIR, 0);
                        }
                    }
                    attendu += (retard(&srv) > avant) as i32;
                    assert!(t < jusqu + 5 || retard(&srv) <= avant, "{nom} : il ne repart pas");
                } else {
                    assert!(retard(&srv) == 0.0, "{nom}, {} : arrete a {:.0} m, en {:?}", q.voie, de(&srv).distance(depart), de(&srv));
                }
                if de(&srv).distance(depart) > metres && mur.is_none() {
                    // Le mur, juste la ou il regarde.
                    let t = srv.heure_du_train(&h, 0, 0.0);
                    let (k, d, _, _) = h.etat(t);
                    let sens = if k == 0 { 1.0 } else { -1.0 };
                    let s = if k == 0 { ligne.arrets[0].0 + d } else { ligne.arrets.last().unwrap().0 - d };
                    let p = poser(r, ligne, s + sens * (rame(ligne.allure).1 as f64 / 2.0 * ATTELAGE + 14.0), cote(q.pays) * sens).0;
                    let p = [p.x.floor() as i32, p.y.round() as i32, p.z.floor() as i32];
                    for h in 0..5 {
                        srv.world.charger_cube(crate::cubes::cle_de([p[0], p[1] + h, p[2]]));
                        srv.world.set([p[0], p[1] + h, p[2]], blocks::STONE, 0);
                    }
                    mur = Some((p, 0));
                }
                if let Some((p, 0)) = mur {
                    mur = Some((p, t + 120));
                }
                if mur.is_some_and(|m| m.1 > 0 && t > m.1 + 60) {
                    break;
                }
            }
            assert!(mur.is_some(), "{nom} : il n'a pas roule");
        }
    }

    /// A l'arret, qui descend se retrouve debout sur le quai, hors de la voiture.
    #[test]
    fn on_descend_sur_le_quai() {
        if !crate::planete::prete() {
            return;
        }
        for nom in ["Kitakamakura", "Filisur", "Denver"] {
            let mut srv = Server::new(7, None);
            srv.spawning = false;
            srv.enter(shared::terre::GLOBE);
            let g = gare(nom);
            let _rx = joueur(&mut srv, quai(g));
            let v = (0..20 * 60 * 12)
                .find_map(|t| {
                    srv.tick += 1;
                    srv.tick_trains();
                    srv.mobs.retain(|m| !m.dead);
                    srv.mobs.iter().find(|m| m.ride.convoi.is_some() && t > 5 && m.vel.length() < 0.01 && m.pos.distance(quai(g)) < 15.0).map(|m| (m.id, m.pos))
                })
                .unwrap_or_else(|| panic!("{nom} : aucun train"));
            srv.set_ride(1, Some(v.0));
            va(&mut srv, v.1);
            for dx in -1..=1 {
                for dz in -1..=1 {
                    for dy in -1..=1 {
                        srv.world.charger_cube([(v.1.x.floor() as i32 >> 4) + dx, (v.1.y.floor() as i32 >> 4) + dy, (v.1.z.floor() as i32 >> 4) + dz]);
                    }
                }
            }
            srv.ride_toggle(1, v.0);
            assert_eq!(srv.clients[&1].riding, None);
            let p = Vec3::from(srv.clients[&1].pos);
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            let dur = |y: i32| srv.world.get([c[0], c[1] + y, c[2]]).is_some_and(|(b, m)| blocks::solid(b, m));
            let a_plat = (p.x - v.1.x).hypot(p.z - v.1.z);
            assert!(a_plat > 2.0 && dur(-1) && !dur(0) && !dur(1), "{nom} : a {a_plat} m, {:?}", srv.world.get([c[0], c[1] - 1, c[2]]));
        }
    }

    #[test]
    fn des_trains_qui_s_attendent_en_rond_repartent() {
        let n = |k: i32| (k, 0, VRAI);
        let attend = |v: &[(i32, i32)]| v.iter().map(|(a, b)| (n(*a), n(*b))).collect::<HashMap<_, _>>();
        // Un seul du rond passe ; qui attend derriere le rond attend encore.
        let rond = attend(&[(1, 2), (2, 3), (3, 1), (0, 1)]);
        assert_eq!((0..4).map(|k| passe_d_abord(&rond, n(k))).collect::<Vec<_>>(), [false, true, false, false]);
        let file = attend(&[(1, 2), (2, 3)]);
        assert!((1..4).all(|k| !passe_d_abord(&file, n(k))));
    }

    /// En retard, un train est loin de la ou l'heure le veut : qui attend la-bas ne le voit pas naitre une seconde fois.
    #[test]
    fn un_train_en_retard_n_a_pas_de_double() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(shared::terre::GLOBE);
        let _rx = joueur(&mut srv, quai(gare("Kamakura")));
        let noms = |srv: &Server| srv.mobs.iter().filter_map(|m| m.ride.convoi.as_ref()).map(|c| (c.voie, c.rang)).collect::<Vec<_>>();
        for _ in 0..6000 {
            srv.tick += 1;
            if srv.tick % 20 == 9 {
                srv.appeler_les_vrais_trains();
            }
            if !srv.mobs.is_empty() {
                break;
            }
        }
        let avant = noms(&srv);
        assert!(!avant.is_empty());
        for m in &mut srv.mobs {
            m.pos.x += 2000.0;
        }
        srv.appeler_les_vrais_trains();
        let apres = noms(&srv);
        assert_eq!(apres.iter().collect::<HashSet<_>>().len(), apres.len(), "{apres:?}");
    }

    /// Le terrain n'est pas encore arrive chez le passager : il suit tout de meme son train.
    #[test]
    fn le_passager_suit_toujours_son_train() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(shared::terre::GLOBE);
        let ici = quai(gare("Kamakura"));
        let rx = joueur(&mut srv, ici);
        let v = srv.spawn_vehicle(mk::RAMES[0][0], ici, 0.0).unwrap();
        let recu = |rx: &std::sync::mpsc::Receiver<ServerMsg>| rx.try_iter().filter(|m| matches!(m, ServerMsg::MobPos { id, .. } if *id == v)).count();
        recu(&rx);
        let la = (ici + Vec3::X * 900.0).to_array();
        srv.broadcast_near(ServerMsg::MobPos { id: v, pos: la, yaw: 0.0 }, la);
        assert_eq!(recu(&rx), 0, "de loin, on ne sait rien de ce train");
        srv.set_ride(1, Some(v));
        srv.broadcast_near(ServerMsg::MobPos { id: v, pos: la, yaw: 0.0 }, la);
        assert_eq!(recu(&rx), 1);
    }

    /// Personne aux alentours : le train s'efface ; dans l'Astral, il n'y en a pas.
    #[test]
    fn un_train_que_personne_ne_voit_s_efface() {
        if !crate::planete::prete() {
            return;
        }
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(shared::terre::GLOBE);
        let ici = quai(gare("Gornergrat"));
        let _rx = joueur(&mut srv, ici);
        for _ in 0..20 * 60 * 6 {
            srv.tick += 1;
            srv.tick_trains();
            srv.mobs.retain(|m| !m.dead);
            if srv.mobs.iter().any(|m| m.ride.convoi.is_some()) {
                break;
            }
        }
        assert!(srv.mobs.iter().any(|m| m.ride.convoi.is_some()));
        va(&mut srv, ici + Vec3::X * 5000.0);
        srv.tick += 1;
        srv.tick_trains();
        assert!(srv.mobs.iter().all(|m| m.dead || m.ride.convoi.is_none()));
        srv.mobs.clear();
        srv.enter(shared::terre::ASTRAL);
        srv.clients.get_mut(&1).unwrap().dim = shared::terre::ASTRAL;
        va(&mut srv, ici);
        for _ in 0..3000 {
            srv.tick += 1;
            srv.tick_trains();
        }
        assert!(srv.mobs.iter().all(|m| m.ride.convoi.is_none()));
    }
}
