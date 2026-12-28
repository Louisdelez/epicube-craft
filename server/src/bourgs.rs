//! Les vrais lieux de la Terre, vus de la partie (lots G1 a G3 de `docs/plan-terre/09-pays-et-astral.md`) : dans quel pays
//! et a quelle heure on est, quels villages sont autour des joueurs, et qui les habite.
//!
//! - Un joueur est toujours « ici » : le pays des vraies frontieres, et son vrai fuseau horaire, heure d'ete comprise
//!   (`shared::planete::fuseaux`). Ce que vit un pays se fait pays par pays et fuseau par fuseau (`par_pays`).
//! - Les gens, les betes et les coffres d'un lieu naissent la premiere fois qu'un joueur en approche, une fois pour toutes :
//!   la partie retient les lieux deja peuples (`Vie::peuples`).
use super::*;
use shared::blocks;
use shared::planete::bourgs::{self as plan, Resume};
use shared::planete::fuseaux::{self, Fuseau};
use shared::planete::{globe, lieux, pays};
use shared::terre::Terre;
use shared::villages::{self, Village};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// A cette distance d'un joueur, un lieu se demande au service ; plus pres, il se peuple ; bien plus loin, il s'oublie.
const VUE: f64 = 420.0;
const PEUPLE: f64 = 190.0;
const OUBLI: f64 = 1500.0;

/// L'endroit ou travaille le serveur, sur la Terre : le pays, et l'heure d'avance sur Greenwich.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ici {
    pub pays: Option<Terre>,
    /// L'avance de l'heure legale sur Greenwich, en quarts d'heure.
    pub fuseau: i8,
}

/// Un lieu bati, connu de la partie : None s'il n'a pas trouve sa place.
type Connu = Option<Arc<Resume>>;

pub(crate) struct Bourgs {
    connus: BTreeMap<usize, Connu>,
    demandes: HashSet<usize>,
    envoi: Sender<(usize, Connu)>,
    recus: Mutex<Receiver<(usize, Connu)>>,
    /// Le pays de chaque chunk deja demande.
    pays: Mutex<HashMap<(i32, i32), (Option<Terre>, Fuseau)>>,
    /// Le lieu ou se trouve chaque joueur, pour n'en dire le nom qu'une fois.
    dits: HashMap<u32, usize>,
}

impl Default for Bourgs {
    fn default() -> Self {
        let (envoi, recus) = channel();
        Bourgs { connus: BTreeMap::new(), demandes: HashSet::new(), envoi, recus: Mutex::new(recus), pays: Mutex::default(), dits: HashMap::new() }
    }
}

/// La distance d'un point a l'emprise d'un lieu.
fn loin_de(b: &Resume, p: Vec3) -> f64 {
    let c = b.cadre;
    (c[0] as f64 - p.x).max(p.x - c[2] as f64).max(0.0).hypot((c[1] as f64 - p.z).max(p.z - c[3] as f64).max(0.0))
}

impl Server {
    /// Le pays et le fuseau d'un point ; hors de la Terre, rien de special.
    pub(crate) fn ici_de(&self, p: Vec3) -> Ici {
        if !shared::terre::globe(self.dim) || globe::au_coeur(p.z) {
            return Ici::default();
        }
        let k = ((p.x.floor() as i32) >> 4, (p.z.floor() as i32) >> 4);
        let mut vus = self.bourgs.pays.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = vus.get(&k) {
            return self.a_l_heure(*i);
        }
        let (lat, lon) = globe::latlon_de(k.0 as f64 * 16.0 + 8.0, k.1 as f64 * 16.0 + 8.0);
        let i = (pays::nation(lat, lon).map(|n| n.terre), fuseaux::fuseau(lat, lon));
        if vus.len() > 8192 {
            vus.clear();
        }
        vus.insert(k, i);
        self.a_l_heure(i)
    }

    /// L'heure d'ete va et vient : l'avance du fuseau se lit a l'instant.
    fn a_l_heure(&self, (pays, f): (Option<Terre>, Fuseau)) -> Ici {
        Ici { pays, fuseau: (f.avance(self.ciel_terre().jd).0 / 15) as i8 }
    }

    /// Le moment et le jour de l'heure legale d'un point de la Terre (0 : six heures du matin).
    pub(crate) fn heure_legale(&self, p: [f64; 3]) -> (f64, u64) {
        let (jour, heure) = self.moment_en(Vec3::from(p));
        (heure, jour)
    }

    /// Le pays et le fuseau d'un point de la Terre, a lire : « France, UTC+2, heure d'été ».
    pub(crate) fn dire_le_fuseau(&self, p: [f64; 3]) -> String {
        let (lat, lon) = globe::latlon_de(p[0], p[2]);
        let (avance, ete) = fuseaux::fuseau(lat, lon).avance(self.ciel_terre().jd);
        let pays = pays::frontieres().and_then(|n| n.pays(lat, lon)).unwrap_or("en mer");
        format!("{pays}, {}{}", fuseaux::ecart(avance), if ete { ", heure d'été" } else { "" })
    }

    /// Se met a l'heure et au pays de ce point (rien ne change hors de la Terre).
    pub(crate) fn aller_a(&mut self, p: Vec3) {
        if shared::terre::globe(self.dim) {
            self.ici = self.ici_de(p);
        }
    }

    /// Le pays ou l'on est : celui du monde actif, ou, sur la Terre, celui du lieu.
    pub(crate) fn pays_ici(&self) -> Terre {
        if self.dim == shared::terre::GLOBE { self.ici.pays.unwrap_or(self.dim) } else { self.dim }
    }

    /// La fiche de ce pays.
    pub(crate) fn nation_ici(&self) -> Option<&'static shared::terre::Nation> {
        shared::terre::nation(self.pays_ici())
    }

    /// Les gens d'ici.
    pub(crate) fn habitant_ici(&self) -> shared::mobs::Espece {
        shared::terre::nation(self.pays_ici()).and_then(|n| n.sol).map_or(shared::mobs::VILLAGER, |s| s.habitant)
    }

    /// Le jour et l'heure d'ici (0 a 1, depuis l'aube).
    fn moment_de(&self, fuseau: i8) -> (u64, f64) {
        if fuseau == 0 {
            return (self.day, self.time);
        }
        let t = (self.day as f64 + self.time + fuseau as f64 / 96.0).max(0.0);
        (t.floor() as u64, t.fract())
    }
    pub(crate) fn jour_ici(&self) -> u64 {
        self.moment_de(self.ici.fuseau).0
    }
    pub(crate) fn heure_ici(&self) -> f64 {
        self.moment_de(self.ici.fuseau).1
    }

    /// Le jour et l'heure de ce point (voir `heure_ici`).
    pub(crate) fn moment_en(&self, p: Vec3) -> (u64, f64) {
        self.moment_de(self.ici_de(p).fuseau)
    }
    /// Le lieu habite le plus proche de ce point.
    pub(crate) fn lieu_proche(&self, p: Vec3) -> Option<&'static lieux::Lieu> {
        self.lieux_connus().filter(|b| b.habite && loin_de(b, p) < 64.0).min_by(|a, b| loin_de(a, p).total_cmp(&loin_de(b, p))).map(|b| b.vrai())
    }

    /// Fait `f` une fois pour chaque pays et chaque fuseau ou il y a quelqu'un ; ailleurs que sur la Terre, une fois.
    pub(crate) fn par_pays(&mut self, f: fn(&mut Server)) {
        if self.dim != shared::terre::GLOBE {
            return f(self);
        }
        let mut la: Vec<Ici> = Vec::new();
        for (_, p) in self.presents() {
            let i = self.ici_de(p);
            if !la.contains(&i) {
                la.push(i);
            }
        }
        self.ambiances.retain(|a| a.dim != self.dim || la.contains(&a.ici));
        for i in la {
            (self.ici, self.par_groupe) = (i, true);
            f(self);
        }
        (self.ici, self.par_groupe) = (Ici::default(), false);
    }

    // ------------------------------------------------------------------------------------------------ les villages

    /// Les villages que touche ce rectangle : ceux du pays, ou les vrais lieux.
    pub(crate) fn villes_ici(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
        if shared::terre::globe(self.dim) {
            return self.lieux_connus().filter(|b| b.cadre[0] <= x1 && b.cadre[2] >= x0 && b.cadre[1] <= z1 && b.cadre[3] >= z0).filter_map(|b| b.village()).map(Rc::new).collect();
        }
        villages::villes(self.world.graine(), x0, z0, x1, z1)
    }

    pub(crate) fn lieux_connus(&self) -> impl Iterator<Item = &Arc<Resume>> {
        self.bourgs.connus.values().flatten()
    }

    /// Les terrains libres au bord de ce village, du meilleur au moins bon.
    pub(crate) fn terrains_ici(&mut self, seed: shared::gen::Seed, v: &Village, dim: [i32; 2], g: u32, sauf: &[[i32; 4]], n: usize) -> Vec<([i32; 2], i32)> {
        if !shared::terre::globe(self.dim) {
            return villages::terrains_libres(seed, v, dim, g, sauf, n);
        }
        let sol = |x: i32, z: i32| {
            let y = self.world.column_find(x, z, |b, _| b == blocks::WATER || blocks::is_dirt(b) || b == blocks::GRASS || b == blocks::SAND || b == blocks::STONE)?;
            self.world.get([x, y, z]).filter(|b| b.0 != blocks::WATER).map(|_| y)
        };
        let autres: Vec<[i32; 4]> = self.lieux_connus().filter(|b| b.site != [v.site[0], v.site[1] + 1, v.site[2]]).map(|b| b.cadre).collect();
        villages::terrains_sur(v, dim, g, sauf, n, &sol, &|_| false, &|r| autres.iter().any(|c| c[0] <= r[2] && c[2] >= r[0] && c[1] <= r[3] && c[3] >= r[1]))
    }

    /// Charge ce qu'il faut pour lire et ecrire autour de `p` : sa colonne dans un pays, ses cubes sur la Terre.
    pub(crate) fn ouvrir_autour(&mut self, p: [i32; 3]) {
        if shared::terre::globe(self.dim) {
            for y in [p[1] - 4, p[1] + 4] {
                self.world.charger_cube([p[0] >> 4, y >> 4, p[2] >> 4]);
            }
        } else {
            self.world.ensure((p[0] >> 4, p[2] >> 4));
        }
    }

    // ------------------------------------------------------------------------------------------------ les peupler

    /// Une fois par seconde sur la Terre : les lieux autour des joueurs se demandent, se peuplent, et se nomment.
    pub(crate) fn tick_bourgs(&mut self) {
        if self.dim != shared::terre::GLOBE || self.tick % TPS as u64 != 15 {
            return;
        }
        let recus: Vec<(usize, Connu)> = self.bourgs.recus.lock().unwrap_or_else(|e| e.into_inner()).try_iter().collect();
        for (i, b) in recus {
            self.bourgs.demandes.remove(&i);
            self.bourgs.connus.insert(i, b);
        }
        let joueurs = self.presents();
        let Some(terre) = self.terre() else { return };
        for (id, p) in &joueurs {
            if globe::au_coeur(p.z) {
                continue;
            }
            let (lat, lon) = globe::latlon_de(p.x, p.z);
            for (_, i) in lieux::table().autour(lat, lon, plan::PORTEE as f64 + VUE) {
                if !self.bourgs.connus.contains_key(&i) && self.bourgs.demandes.insert(i) {
                    let (terre, envoi) = (terre.clone(), self.bourgs.envoi.clone());
                    if !shared::fils::confier(shared::fils::Urgence::Lointain, move || {
                        let _ = envoi.send((i, terre.bourg(i).map(Arc::new)));
                    }) {
                        self.bourgs.demandes.remove(&i);
                    }
                }
            }
            // En entrant quelque part, on en lit le nom.
            let la = self.lieux_connus().filter(|b| b.habite && loin_de(b, *p) < 12.0 && (p.y - b.site[1] as f64).abs() < 80.0).min_by(|a, b| loin_de(a, *p).total_cmp(&loin_de(b, *p))).map(|b| b.lieu as usize);
            match la {
                Some(i) if self.bourgs.dits.insert(*id, i) != Some(i) => self.info(*id, lieux::table().lieux[i].nom),
                _ => {}
            }
        }
        // Le lieu que tout le monde a quitte s'oublie.
        let loin = |b: &Resume| joueurs.iter().all(|j| loin_de(b, j.1) > OUBLI);
        self.bourgs.connus.retain(|i, b| match b {
            Some(b) => !loin(b),
            None => {
                let l = &lieux::table().lieux[*i];
                let (x, z) = globe::colonne_de(l.lat, l.lon);
                joueurs.iter().any(|j| (j.1.x - x).hypot(j.1.z - z) < 2.0 * OUBLI)
            }
        });
        let a_peupler: Vec<Arc<Resume>> = self.lieux_connus().filter(|b| joueurs.iter().any(|j| loin_de(b, j.1) < PEUPLE && (j.1.y - b.site[1] as f64).abs() < 200.0) && !self.vie.peuples.contains(&b.cle())).cloned().collect();
        for b in a_peupler {
            self.peupler(&b);
        }
    }

    /// Les gens, les betes et les coffres d'un lieu, des que ses cubes sont la.
    fn peupler(&mut self, b: &Resume) {
        // Les cubes autour des lits, des betes : tous la, ou l'on attend la seconde d'apres.
        let mut cubes: HashSet<[i32; 3]> = HashSet::new();
        let gens: Vec<[i32; 3]> = if b.habite { b.lits.clone() } else { vec![] };
        for p in gens.iter().copied().chain(b.betes.iter().map(|(p, _)| p.map(|v| v.floor() as i32))) {
            for (dx, dy, dz) in [(-3, -1, -3), (3, -1, -3), (-3, -1, 3), (3, -1, 3), (0, 2, 0)] {
                cubes.insert([(p[0] + dx) >> 4, (p[1] + dy) >> 4, (p[2] + dz) >> 4]);
            }
        }
        let manquent: Vec<[i32; 3]> = cubes.iter().copied().filter(|k| !self.world.cube_a_portee(*k)).collect();
        if !manquent.is_empty() {
            for k in manquent {
                self.world.demander_cube(k, shared::fils::Urgence::Proche);
            }
            return;
        }
        for k in cubes {
            self.world.charger_cube(k);
        }
        self.vie.peuples.insert(b.cle());
        let seed = plan::graine(b.pays);
        self.ici = Ici { pays: Some(b.pays), fuseau: 0 };
        for (p, table) in &b.coffres {
            let garni = || {
                let mut c = shared::gen::chest_loot(b.pays, seed, *p, *table);
                // Rien d'invente sur la Terre.
                c.iter_mut().for_each(|s| *s = s.and_then(shared::fictif::vraie));
                c
            };
            self.world.chests.entry(*p).or_insert_with(garni);
        }
        for p in &b.ruches {
            self.world.hives.entry(*p).or_insert_with(|| (0..2).map(|k| crate::mobs::abeilles::Occupant { nectar: false, ticks: 300 * k, min: 600, hp: shared::mobs::max_hp(shared::mobs::BEE) }).collect());
        }
        let lits: Vec<[i32; 3]> = gens.into_iter().filter(|p| self.world.get(*p).is_some_and(|x| blocks::is_bed(x.0))).collect();
        self.world.new_homes.extend(lits);
        self.world.new_guards.extend(b.betes.iter().copied().filter(|(_, e)| !shared::fictif::etre(*e)));
        self.settle_villagers();
        self.settle_guards();
        self.ici = Ici::default();
    }
}
