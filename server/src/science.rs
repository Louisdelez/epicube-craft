//! Le vrai courant dans le monde. Chaque circuit charge est un « chantier » : une machine du noyau scientifique
//! (`shared::science`), batie des blocs et des pieces qui se touchent. Rien ici ne decide de ce que fait une piece : on donne au
//! noyau les plans, l'air, l'eau et les murs, et on montre ce qu'il calcule.
use super::*;
use serde::{Deserialize, Serialize};
use shared::apport as ap;
use shared::proto::PieceVue;
use shared::science::{self as sc, geometrie, Analyse, Bloc, Evenement, Machine, Milieu, Plan, Role};
use shared::signal::{add, DIRS4, DIRS6};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Les plans des joueurs, a cote du monde ; l'etat des pieces, dans le dossier de chaque monde.
const PLANS: &str = "plans.bin";
const ETATS: &str = "science.bin";
/// Ce que tiennent leurs creux, et ou en sont leurs coulisseaux (a part : `science.bin` garde sa forme).
const CREUX: &str = "fluides.bin";
/// L'eau d'un seau, ou d'un bloc d'eau (kg).
const SEAU: f64 = 1000.0;
/// Un battement de circuit, en secondes.
const PAS: f64 = 0.1;
/// Au-dela, un circuit ne grandit plus.
const TAILLE_MAX: usize = 6000;
const PLANS_MAX: usize = 8192;

type P3 = [i32; 3];

/// Ce qu'une piece garde quand son chantier s'en va.
#[derive(Clone, Serialize, Deserialize)]
pub struct Etat {
    art: u64,
    temperature: Vec<f32>,
    reste: Vec<f32>,
    casse: Vec<bool>,
    angle: f32,
    vitesse: f32,
    #[serde(skip)]
    reprise: Option<sc::Reprise>,
}

/// Une ligne de `fluides.bin` : la piece ; chaque creux (sa case, l'air et l'eau en kg, l'energie en J) ; chaque coulisseau (son
/// morceau, sa place en m, sa vitesse en m/s).
type Creux = (P3, Vec<(u16, f64, f64, f64)>, Vec<(u16, f64, f64)>);

pub struct Chantier {
    pub m: Machine,
    /// Ce qu'etait chaque bloc a la derniere lecture.
    roles: BTreeMap<P3, Role>,
    arts: BTreeMap<P3, u64>,
    milieux: HashMap<P3, Milieu>,
    /// La pression de l'air de ce chantier (Pa) : la meme partout, puisque le noyau ne pese pas l'air des tuyaux.
    pression: f64,
    dernier: u64,
}

#[derive(Default)]
pub struct Science {
    pub chantiers: BTreeMap<u32, Chantier>,
    /// Le chantier de chaque case.
    pub de: HashMap<P3, u32>,
    suivant: u32,
    /// Les cases changees depuis le dernier battement.
    pub sales: Vec<P3>,
    /// Les mecanismes qui ont assez de courant pour jouer.
    pub sous_tension: HashSet<P3>,
    etats: HashMap<P3, Etat>,
    /// L'eau que les pieces ont deversee dans chaque bloc d'air (kg) : a un metre cube, elle devient un bloc d'eau.
    verse: HashMap<P3, f64>,
    lu: bool,
}

impl Science {
    /// Un bloc a change en `p` : un circuit, ou un mur pres d'une piece qui tourne.
    pub fn change(&mut self, p: P3, avant: blocks::B, apres: blocks::B) {
        if sc::electrique(avant) || sc::electrique(apres) || (!self.de.is_empty() && DIRS6.iter().any(|d| self.de.contains_key(&add(p, *d)))) {
            self.sales.push(p);
        }
    }
}

struct Autour<'a> {
    srv: &'a Server,
    milieux: &'a HashMap<P3, Milieu>,
    pression: f64,
}
impl sc::machine::Dehors for Autour<'_> {
    fn milieu(&self, p: P3) -> Milieu {
        self.milieux.get(&p).copied().unwrap_or_default()
    }
    fn bain(&self, p: P3) -> Milieu {
        let sec = self.milieux.get(&p).copied().unwrap_or_else(|| self.srv.air_ici(p));
        match self.srv.fond(p) {
            Some(h) => Milieu { temperature: sec.temperature.clamp(273.5, 303.0), vitesse: [0.0; 3], densite: 998.0, pression: self.pression + 998.0 * sc::unites::G * h, oxygene: false },
            // Une piece au bord de l'eau : l'air de ses ouvertures n'est pas mouille.
            None => Milieu { densite: if sec.densite > 100.0 { 1.225 } else { sec.densite }, pression: self.pression, ..sec },
        }
    }
    fn solide(&self, p: P3) -> bool {
        self.srv.world.get(p).is_some_and(|(b, m)| b != ap::PIECE && blocks::solid(b, m))
    }
}

/// Les plans gardes dans la sauvegarde, et les modeles.
pub(crate) fn load(dir: &Option<PathBuf>) -> BTreeMap<u64, Arc<Analyse>> {
    let lus: Vec<Vec<u8>> = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(PLANS))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
    let modeles = sc::modeles().iter().map(|m| m.1.clone());
    modeles.chain(lus.iter().filter_map(|b| Plan::lire(b))).filter_map(|p| Some((sc::cle(&p), Arc::new(Analyse::de(&p).ok()?)))).collect()
}

impl Server {
    /// Ecrit les plans des joueurs a cote du monde.
    pub(crate) fn save_plans(&self) {
        let Some(dir) = &self.save_dir else { return };
        let modeles: HashSet<u64> = sc::modeles().iter().map(|m| m.0).collect();
        let list: Vec<Vec<u8>> = self.plans.iter().filter(|(k, _)| !modeles.contains(k)).map(|(_, a)| a.plan.ecrire()).collect();
        if list.is_empty() {
            return;
        }
        if let Ok(body) = bincode::serialize(&list) {
            disque::ecrire_en_gardant_plus_tard(dir.join(PLANS), body);
        }
    }

    /// Chaque seconde, les plans nouveaux partent vers les clients qui ne les ont pas.
    pub(crate) fn tell_plans(&mut self) {
        let modeles: HashSet<u64> = sc::modeles().iter().map(|m| m.0).collect();
        let plans = &self.plans;
        for c in self.clients.values_mut().filter(|c| c.ready && c.plans_connus.len() + modeles.len() != plans.len()) {
            let neufs: Vec<Vec<u8>> = plans.iter().filter(|(k, _)| !modeles.contains(k) && c.plans_connus.insert(**k)).take(64).map(|(_, a)| a.plan.ecrire()).collect();
            if !neufs.is_empty() {
                c.send(ServerMsg::Plans { list: neufs });
            }
        }
    }

    /// L'atelier fabrique `n` pieces de ce plan, si le joueur en a la matiere (en creatif, toujours).
    pub(crate) fn atelier_msg(&mut self, id: u32, pos: P3, plan: &[u8], n: u8) {
        let dit = shared::usa::dits::dit;
        if self.world.get(pos).is_none_or(|x| x.0 != ap::ATELIER) {
            return;
        }
        let n = n.clamp(1, 64);
        let Some(p) = Plan::lire(plan) else { return self.info(id, &dit("Ce plan ne se lit pas.", &[])) };
        let a = match Analyse::de(&p) {
            Ok(a) => a,
            Err(e) => return self.info(id, &e),
        };
        let cle = sc::cle(&p);
        if !self.plans.contains_key(&cle) && self.plans.len() >= PLANS_MAX {
            return self.info(id, &dit("Ce monde a trop de plans.", &[]));
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.mode != shared::rules::CREATIVE {
            let cout = sc::cout(&p, n as u32);
            let va = |voulu: items::Id, id: items::Id| if voulu >= 60000 && voulu < 70000 { shared::craft::fits(voulu, id) } else { voulu == id };
            for (i, k) in &cout {
                let a: u32 = c.inv.iter().flatten().filter(|s| va(*i, s.id)).map(|s| s.n as u32).sum();
                if a < *k {
                    let nom = if *i == shared::craft::ANY_PLANKS { dit("Planches", &[]) } else { items::name(*i) };
                    return self.info(id, &dit("Il manque : {} × {}", &[&(k - a).to_string(), &nom]));
                }
            }
            for (i, mut k) in cout {
                for s in c.inv.iter_mut() {
                    let Some(st) = s.filter(|s| k > 0 && va(i, s.id)) else { continue };
                    let pris = k.min(st.n as u32);
                    k -= pris;
                    *s = (st.n as u32 > pris).then(|| Stack { n: st.n - pris as u8, ..st });
                }
            }
            c.inv_dirty = true;
        }
        if self.plans.insert(cle, Arc::new(a)).is_none() {
            self.save_plans();
            self.tell_plans();
        }
        self.give(id, sc::objet(cle, n));
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
    }

    /// L'orientation d'une piece qu'on pose : son +X part dans le sens du regard.
    pub(crate) fn tour_pose(look: [f64; 3]) -> u8 {
        let d = if look[1].abs() > 0.8 { [0, look[1].signum() as i32, 0] } else { shared::signal::DIRS4[shared::signal::index4(look) as usize] };
        (0..24).find(|k| geometrie::tourne_i(&geometrie::tour(*k), [1, 0, 0]) == d).unwrap_or(0)
    }

    /// Un clic sur une piece, la main vide : un rotor tourne d'un quart (accroupi : on le lance) ; une piece fixe tourne sur
    /// elle-meme autour de la face touchee.
    pub(crate) fn piece_use(&mut self, id: u32, pos: P3, normal: P3) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let accroupi = c.sneaking;
        let st = c.held();
        if st == Some(ap::MULTIMETRE) {
            return true;
        }
        if st.is_some_and(|s| s == items::HIDAMA || s == items::FLINT || s == blocks::TORCH as items::Id) {
            // Une flamme approchee : ce qui peut bruler prend, si c'est assez chaud.
            if let Some(k) = self.world.science.de.get(&pos).copied() {
                return self.world.science.chantiers.get_mut(&k).is_some_and(|c| {
                    c.m.calme = false;
                    c.m.allumer(pos)
                });
            }
            return false;
        }
        if st == Some(items::WATER_BUCKET) {
            return self.verser_au_seau(id, pos);
        }
        if st.is_some() {
            return false;
        }
        let look = [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()];
        if let Some(k) = self.world.science.de.get(&pos).copied() {
            // Ce qui coulisse se pousse dans le sens du regard ; accroupi, on le tire a soi.
            let ch = self.world.science.chantiers.get_mut(&k).unwrap();
            if ch.m.pousser(pos, look.map(|v| if accroupi { -v } else { v }), 150.0) {
                self.sound(pos, shared::proto::sound::LEVER, 0);
                return true;
            }
            let ch = self.world.science.chantiers.get_mut(&k).unwrap();
            // Un homme donne une centaine de newtons-metres-secondes d'un bon elan.
            let fait = if accroupi { ch.m.lancer(pos, 120.0) } else { ch.m.tourner(pos, std::f64::consts::FRAC_PI_2) };
            if fait {
                ch.m.calme = false;
                self.sound(pos, shared::proto::sound::LEVER, 1);
                self.dire_pieces(k, true);
                return true;
            }
        }
        let axe = normal.iter().position(|x| *x != 0).unwrap_or(1);
        let art = self.world.art(pos);
        self.world.set_art(pos, sc::parure(art, geometrie::quart(sc::tour_de(art), axe)));
        self.world.science.sales.push(pos);
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_BALANCE);
        true
    }

    /// Un seau d'eau verse dans une piece ouverte : ce qui n'y entre pas se perd a cote.
    fn verser_au_seau(&mut self, id: u32, pos: P3) -> bool {
        self.relier_circuits();
        let Some(k) = self.world.science.de.get(&pos).copied() else { return false };
        let mut ch = self.world.science.chantiers.remove(&k).unwrap();
        let t = ch.milieux.get(&pos).map_or(288.0, |m| m.temperature).clamp(274.0, 303.0);
        let reste = ch.m.verser(pos, SEAU, t, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
        self.world.science.chantiers.insert(k, ch);
        if reste > SEAU - 0.5 {
            // Rien n'y entre : le seau se vide a cote, comme sur n'importe quel bloc.
            return false;
        }
        self.sound(pos, shared::proto::sound::SPLASH, 0);
        self.dire_pieces(k, true);
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = Some(Stack::new(items::BUCKET, 1));
            c.inv_dirty = true;
        }
        true
    }

    /// Lit les circuits qui ont change : un contact qui bouge se corrige sur place, le reste se rebatit.
    fn relier_circuits(&mut self) {
        if !self.world.science.lu {
            self.world.science.lu = true;
            let lus: Vec<(P3, Etat)> = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(ETATS))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
            self.world.science.etats.extend(lus);
            let creux: Vec<Creux> = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(CREUX))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
            for (p, contenus, glisses) in creux {
                if let Some(e) = self.world.science.etats.get_mut(&p) {
                    e.reprise = Some(sc::Reprise { contenus: contenus.into_iter().map(|(case, air, eau, u)| sc::fluides::Contenu { case, air, eau, u }).collect(), glisses });
                }
            }
        }
        if self.world.fige() {
            self.world.science.sales.clear();
        }
        if self.world.science.sales.is_empty() {
            return;
        }
        let mut sales = std::mem::take(&mut self.world.science.sales);
        sales.sort();
        sales.dedup();
        let world = &self.world;
        let get = |q: P3| world.get(q).unwrap_or((AIR, 0));
        // Les chantiers que touche chaque case changee.
        let mut touches: BTreeSet<u32> = BTreeSet::new();
        let mut rebatir = false;
        let mut corriger: Vec<(u32, P3, Role)> = Vec::new();
        let mut secouer: BTreeSet<u32> = BTreeSet::new();
        for p in &sales {
            let (b, _) = get(*p);
            let ici = world.science.de.get(p).copied();
            let pres = |r: i32| {
                let mut v = BTreeSet::new();
                for dy in -r..=r {
                    for dz in -r..=r {
                        for dx in -r..=r {
                            v.extend(world.science.de.get(&[p[0] + dx, p[1] + dy, p[2] + dz]).copied());
                        }
                    }
                }
                v
            };
            match ici {
                Some(k) => {
                    let ch = &world.science.chantiers[&k];
                    let neuf = sc::role(&get, *p);
                    match (ch.roles.get(p), neuf) {
                        (Some(Role::Contact { .. }), Some(r @ Role::Contact { .. })) => corriger.push((k, *p, r)),
                        (Some(vieux), Some(r)) if *vieux == r => {}
                        (None, None) if ch.arts.get(p).is_some_and(|a| b == ap::PIECE && *a == world.art(*p)) => {}
                        (None, None) if b != ap::PIECE && sc::recepteur(b).is_some() => {}
                        _ => {
                            touches.insert(k);
                            rebatir = true;
                        }
                    }
                }
                None if sc::electrique(b) => {
                    touches.extend(pres(if b == ap::PIECE { 3 } else { 1 }));
                    rebatir = true;
                }
                None => secouer.extend(pres(2)),
            }
        }
        for k in secouer.difference(&touches) {
            let ch = self.world.science.chantiers.get_mut(k).unwrap();
            ch.m.secouer();
            ch.m.calme = false;
        }
        for (k, p, r) in corriger {
            if let Some(ch) = self.world.science.chantiers.get_mut(&k).filter(|_| !touches.contains(&k)) {
                if ch.roles.get(&p) != Some(&r) {
                    ch.roles.insert(p, r.clone());
                    if let Some(b) = ch.m.blocs.get_mut(&p) {
                        b.role = r;
                    }
                    ch.m.calme = false;
                }
            }
        }
        if !rebatir {
            return;
        }
        // Ce que les anciens chantiers savaient, et d'ou repartir.
        let mut graines: BTreeSet<P3> = sales.into_iter().collect();
        let (mut pieces, mut blocs, mut rotors) = (HashMap::new(), HashMap::new(), Vec::new());
        for k in touches {
            let Some(ch) = self.world.science.chantiers.remove(&k) else { continue };
            for p in ch.roles.keys().chain(ch.arts.keys()) {
                self.world.science.de.remove(p);
                graines.insert(*p);
            }
            let reprises = ch.m.reprises();
            for ((p, mut x), r) in ch.m.pieces.into_iter().zip(reprises) {
                if x.pleine {
                    x.reprise = r;
                }
                let elan = ch.m.rotors.iter().find(|r| r.pieces.contains(&p)).map_or((0.0, 0.0), |r| (r.angle as f32, r.vitesse as f32));
                pieces.insert(p, (ch.arts[&p], x, elan));
            }
            blocs.extend(ch.m.blocs);
            rotors.extend(ch.m.rotors);
        }
        let mut faits: HashSet<P3> = HashSet::new();
        let mut eteints: Vec<P3> = Vec::new();
        for g in graines {
            if faits.contains(&g) {
                continue;
            }
            let (l, vivant) = self.etendue(g);
            faits.extend(l.iter().copied());
            eteints.extend(l.iter().copied().filter(|_| !vivant));
            if vivant {
                self.monter(l, &mut pieces, &mut blocs, &rotors);
            } else {
                eteints.push(g);
            }
        }
        // Ce qui n'a plus de circuit n'a plus de courant ; les pieces parties laissent leur etat.
        for p in eteints {
            if self.world.science.sous_tension.remove(&p) {
                self.world.signal_spots.push(p);
            }
        }
        for (p, (art, x, elan)) in pieces {
            // Une piece cassee ou remplacee n'a plus d'etat ; une piece dechargee garde le sien.
            if self.world.get(p).is_none() || (self.world.get(p).is_some_and(|b| b.0 == ap::PIECE) && self.world.art(p) == art) {
                self.world.science.etats.insert(p, etat_de(art, &x, elan));
            } else {
                self.world.science.etats.remove(&p);
            }
        }
    }

    /// Tout ce qui se touche a partir de `g`, et s'il s'y trouve de quoi donner du courant ou tourner.
    fn etendue(&self, g: P3) -> (Vec<P3>, bool) {
        let get = |q: P3| self.world.get(q).unwrap_or((AIR, 0));
        let (mut l, mut vus, mut vivant) = (Vec::new(), HashSet::new(), false);
        let depart = get(g).0;
        if !sc::electrique(depart) {
            return (l, false);
        }
        let mut file = vec![g];
        vus.insert(g);
        while let Some(p) = file.pop() {
            let b = get(p).0;
            l.push(p);
            vivant |= sc::source(b);
            if l.len() >= TAILLE_MAX {
                break;
            }
            let relie = sc::actif(b) || sc::masse(b);
            let mut voisins: Vec<P3> = DIRS6.iter().map(|d| add(p, *d)).filter(|q| {
                let v = get(*q).0;
                sc::electrique(v) && (relie || sc::actif(v) || sc::masse(v))
            }).collect();
            if b == blocks::WIRE {
                voisins.extend(shared::signal::wire_neighbors(&get, p));
            }
            if !relie {
                voisins.extend(sc::lieux(&get, p));
            }
            if b == ap::PIECE {
                // Les aimants et les rotors se sentent d'un peu plus loin.
                for dy in -3..=3 {
                    for dz in -3..=3 {
                        for dx in -3..=3 {
                            let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                            if get(q).0 == ap::PIECE {
                                voisins.push(q);
                            }
                        }
                    }
                }
            }
            for q in voisins {
                if vus.insert(q) {
                    file.push(q);
                }
            }
        }
        l.sort();
        (l, vivant)
    }

    fn monter(&mut self, l: Vec<P3>, pieces: &mut HashMap<P3, (u64, sc::Posee, (f32, f32))>, blocs: &mut HashMap<P3, Bloc>, rotors: &[sc::machine::Rotor]) {
        let mut ch = Chantier { m: Machine::default(), roles: BTreeMap::new(), arts: BTreeMap::new(), milieux: HashMap::new(), pression: sc::eau::ATM, dernier: self.world.rt };
        let mut elans: Vec<(P3, f32, f32)> = Vec::new();
        for p in &l {
            let (b, _) = self.world.get(*p).unwrap_or((AIR, 0));
            if b == ap::PIECE {
                let art = self.world.art(*p);
                let Some(a) = self.plans.get(&sc::cle_de(art)) else { continue };
                ch.arts.insert(*p, art);
                let vieille = pieces.remove(p).filter(|x| x.0 == art).map(|x| x.1);
                let posee = vieille.unwrap_or_else(|| {
                    let mut x = sc::Posee::neuve(a.clone(), sc::tour_de(art), 288.0);
                    if let Some(e) = self.world.science.etats.get(p).filter(|e| e.art == art && e.casse.len() == x.casse.len()) {
                        x.temperature = e.temperature.iter().map(|t| *t as f64).collect();
                        x.reste = e.reste.iter().map(|t| *t as f64).collect();
                        x.casse.clone_from(&e.casse);
                        if let Some(r) = &e.reprise {
                            (x.pleine, x.reprise) = (true, r.clone());
                        }
                        elans.push((*p, e.angle, e.vitesse));
                    }
                    x
                });
                ch.m.pieces.insert(*p, posee);
            } else {
                let get = |q: P3| self.world.get(q).unwrap_or((AIR, 0));
                let Some(r) = sc::role(&get, *p) else { continue };
                let mut x = Bloc::neuf(r.clone());
                if let Some(v) = blocs.remove(p) {
                    (x.temperature, x.energie, x.colle) = (v.temperature, v.energie, v.colle);
                } else if b == blocks::VOLT_BLOCK {
                    x.energie = sc::BATTERIE_KJ.saturating_sub(self.world.art(*p)) as f64 * 1000.0;
                }
                ch.roles.insert(*p, r);
                ch.m.blocs.insert(*p, x);
            }
        }
        ch.m.rotors = rotors.to_vec();
        ch.milieux = self.milieux(ch.m.pieces.keys().copied());
        ch.pression = ch.m.pieces.keys().next().map_or(sc::eau::ATM, |p| self.air_ici(*p).pression);
        // Un premier pas nul relie tout ; les rotors d'une sauvegarde retrouvent leur elan.
        ch.m.avancer(1e-6, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
        for (p, angle, vitesse) in elans {
            if let Some(r) = ch.m.rotors.iter_mut().find(|r| r.pieces[0] == p && r.bloque.is_none()) {
                (r.angle, r.vitesse) = (angle as f64, vitesse as f64);
            }
        }
        ch.m.calme = false;
        let s = &mut self.world.science;
        s.suivant += 1;
        let k = s.suivant;
        for p in ch.roles.keys().chain(ch.arts.keys()) {
            s.de.insert(*p, k);
        }
        for p in l {
            s.de.entry(p).or_insert(k);
        }
        s.chantiers.insert(k, ch);
        self.soleil_et_batteries(k);
        self.dire_pieces(k, true);
    }

    /// L'air a l'air libre, au-dessus de ce bloc.
    fn air_ici(&self, p: P3) -> Milieu {
        if self.dim == shared::terre::GLOBE {
            let a = self.air_terre(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5));
            Milieu { temperature: a.temps.degres as f64 + 273.15, vitesse: [a.vent[0] as f64, 0.0, -a.vent[1] as f64], densite: 1.225 * (a.pression as f64 / 1013.25).clamp(0.0, 2.0), pression: a.pression as f64 * 100.0, oxygene: a.pression > 50.0 }
        } else {
            Milieu { temperature: 288.0, vitesse: [5.0, 0.0, 0.0], densite: 1.225, pression: sc::eau::ATM, oxygene: true }
        }
    }

    /// Ce qu'il y a d'eau au-dessus du milieu de ce bloc (m), s'il est dans l'eau. Une piece y est quand l'eau la couvre, ou
    /// l'entoure de trois cotes.
    fn fond(&self, p: P3) -> Option<f64> {
        let eau = |q: P3| self.world.liquid(q).filter(|x| x.0 == blocks::WATER).map(|x| x.1);
        let mut q = p;
        if eau(p).is_none() {
            let haut = add(p, [0, 1, 0]);
            let cotes: Vec<P3> = DIRS4.iter().map(|d| add(p, *d)).filter(|q| eau(*q).is_some_and(|m| m == 0)).collect();
            if !self.world.get(p).is_some_and(|b| b.0 == ap::PIECE) {
                return None;
            }
            q = if eau(haut).is_some() { haut } else if cotes.len() >= 3 { cotes[0] } else { return None };
        }
        // On remonte jusqu'a la surface, en contournant ce qui la cache.
        for _ in 0..12_000 {
            let haut = add(q, [0, 1, 0]);
            if eau(haut).is_some() {
                q = haut;
            } else if self.world.get(haut).is_some_and(|(b, m)| b == ap::PIECE || blocks::solid(b, m)) {
                match DIRS4.iter().map(|d| add(haut, *d)).find(|x| eau(*x).is_some() && eau(add(*x, [0, -1, 0])).is_some()) {
                    Some(x) => q = x,
                    None => break,
                }
            } else {
                break;
            }
        }
        let m = eau(q).unwrap_or(0);
        let surface = q[1] as f64 + if m & 8 != 0 { 1.0 } else { (8 - (m & 7)) as f64 / 9.0 };
        Some((surface - p[1] as f64 - 0.5).max(0.0))
    }

    /// L'air, le vent et l'eau autour de ces pieces.
    fn milieux(&self, l: impl Iterator<Item = P3>) -> HashMap<P3, Milieu> {
        let mut air: Option<(P3, Milieu)> = None;
        l.map(|p| {
            let c = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            // L'air est le meme a quelques metres pres.
            let base = match air {
                Some((q, m)) if (0..3).all(|k| (q[k] - p[k]).abs() < 24) => m,
                _ => {
                    let m = self.air_ici(p);
                    air = Some((p, m));
                    m
                }
            };
            let mut m = base;
            // L'eau qui touche la piece l'emporte, a la vitesse ou elle coule.
            let mouillees: Vec<(P3, u8)> = [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]].iter().map(|d| add(p, *d)).filter_map(|q| self.world.liquid(q).filter(|x| x.0 == blocks::WATER).map(|x| (q, x.1))).collect();
            if !mouillees.is_empty() {
                let mut v = [0.0; 3];
                for (q, h) in &mouillees {
                    let f = self.courant_ici(*q, *h);
                    (0..3).for_each(|k| v[k] += f[k] / mouillees.len() as f64);
                }
                m = Milieu { temperature: base.temperature.clamp(273.5, 303.0), vitesse: v, densite: 1000.0, pression: base.pression, oxygene: false };
            } else if !self.dehors(c.x, c.y, c.z) {
                m.vitesse = [0.0; 3];
            }
            (p, m)
        }).collect()
    }

    /// La vitesse de l'eau qui coule dans cette case : vers la case plus basse, ou droit en bas.
    fn courant_ici(&self, p: P3, m: u8) -> [f64; 3] {
        let hauteur = |q: P3| self.world.liquid(q).filter(|x| x.0 == blocks::WATER).map(|x| if x.1 & 8 != 0 { 0 } else { x.1 & 7 } as f64);
        if m & 8 != 0 {
            // Une chute : la vitesse d'un metre de chute libre.
            return [0.0, -4.4, 0.0];
        }
        let ici = (m & 7) as f64;
        let mut v = [0.0; 3];
        for d in DIRS4 {
            let q = add(p, d);
            let pente = match hauteur(q) {
                Some(h) => h - ici,
                None if self.world.get(q).is_some_and(|(b, m)| !blocks::solid(b, m)) => 1.0,
                None => 0.0,
            };
            (v[0], v[2]) = (v[0] + d[0] as f64 * pente, v[2] + d[2] as f64 * pente);
        }
        let n = (v[0] * v[0] + v[2] * v[2]).sqrt();
        if n < 1e-6 { [0.0; 3] } else { [v[0] / n * 2.0, 0.0, v[2] / n * 2.0] }
    }

    /// Une fois par seconde : le soleil sur les panneaux, la charge ecrite sur les batteries.
    fn soleil_et_batteries(&mut self, k: u32) {
        let Some(ch) = self.world.science.chantiers.get(&k) else { return };
        let mut arts = Vec::new();
        let mut soleils = Vec::new();
        for (p, b) in &ch.m.blocs {
            match self.world.get(*p).map(|x| x.0) {
                Some(blocks::VOLT_BLOCK) => {
                    let art = sc::BATTERIE_KJ.saturating_sub((b.energie / 1000.0).ceil() as u64);
                    // Un demi pour cent d'ecart, ou vide : ca se dit.
                    if art.abs_diff(self.world.art(*p)) >= 13 || (art == sc::BATTERIE_KJ) != (self.world.art(*p) == sc::BATTERIE_KJ) {
                        arts.push((*p, art));
                    }
                }
                Some(blocks::SUNDIAL) => {
                    let ciel = self.dehors(p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5);
                    let e = if !ciel {
                        0.0
                    } else if self.dim == shared::terre::GLOBE {
                        let d = shared::planete::globe::direction(p[0] as f64 + 0.5, p[2] as f64 + 0.5);
                        self.ciel_terre().hauteur(d).max(0.0) * (1.0 - 0.75 * self.temps_terre(*p).nuages as f64)
                    } else {
                        ((self.time * std::f64::consts::TAU).sin()).max(0.0) * if self.weather.rain { 0.3 } else { 1.0 }
                    };
                    soleils.push((*p, e));
                }
                _ => {}
            }
        }
        let ch = self.world.science.chantiers.get_mut(&k).unwrap();
        // Une batterie pleine ne prend plus rien : le reste se perd, comme l'eau qu'une vraie batterie surchargee decompose.
        for b in ch.m.blocs.values_mut().filter(|b| b.energie.is_finite()) {
            b.energie = b.energie.min(sc::BATTERIE_KJ as f64 * 1000.0);
        }
        for (p, e) in soleils {
            let b = ch.m.blocs.get_mut(&p).unwrap();
            if let Role::Source { tension, resistance, .. } = &mut b.role {
                // La puissance qu'un panneau peut donner suit le soleil : U2 / 4R.
                let r = sc::PANNEAU_VOLTS * sc::PANNEAU_VOLTS / (4.0 * sc::PANNEAU_WATTS * e.max(1e-7));
                let u = if e > 0.01 { sc::PANNEAU_VOLTS } else { 0.0 };
                if (r / *resistance - 1.0).abs() > 0.02 || u != *tension {
                    (*tension, *resistance) = (u, r);
                    ch.m.calme = false;
                }
            }
        }
        for (p, art) in arts {
            self.world.set_art(p, art);
        }
    }

    /// Un battement : tous les circuits charges avancent d'un dixieme de seconde. Un circuit ou rien ne bouge n'avance qu'une
    /// fois par seconde.
    pub(crate) fn tick_science(&mut self, rt: u64) {
        self.vitrine_science(rt);
        self.relier_circuits();
        let l: Vec<u32> = self.world.science.chantiers.keys().copied().collect();
        for k in l {
            let tour = (rt + k as u64) % 10 == 0;
            if self.world.science.chantiers[&k].m.calme && !tour {
                continue;
            }
            if tour {
                self.soleil_et_batteries(k);
                let pieces: Vec<P3> = self.world.science.chantiers[&k].m.pieces.keys().copied().collect();
                // Un circuit a moitie decharge se relit.
                let parti: Vec<P3> = self.world.science.chantiers[&k].roles.keys().chain(&pieces).filter(|p| self.world.get(**p).is_none()).copied().collect();
                if !parti.is_empty() {
                    self.world.science.sales.extend(parti);
                    continue;
                }
                let pression = pieces.first().map_or(sc::eau::ATM, |p| self.air_ici(*p).pression);
                let m = self.milieux(pieces.into_iter());
                let ch = self.world.science.chantiers.get_mut(&k).unwrap();
                (ch.milieux, ch.pression) = (m, pression);
            }
            let mut ch = self.world.science.chantiers.remove(&k).unwrap();
            let dt = ((rt - ch.dernier).clamp(1, 10)) as f64 * PAS;
            ch.dernier = rt;
            ch.m.avancer(dt, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
            let evenements = std::mem::take(&mut ch.m.evenements);
            let sorties = std::mem::take(&mut ch.m.fluides.sorties);
            let bouge = ch.m.fluides.coulisseaux.iter().any(|c| c.v.abs() > 5e-3);
            // Ce qui recoit assez de courant joue ; il lache un peu plus bas, pour ne pas trembler.
            let mut change = Vec::new();
            for (p, b) in &ch.m.blocs {
                let Role::Recepteur { lieux, .. } = &b.role else { continue };
                let Some((_, seuil)) = self.world.get(*p).and_then(|x| sc::recepteur(x.0)) else { continue };
                let avant = self.world.science.sous_tension.contains(p);
                let part = if matches!(self.world.get(*p).map(|x| x.0), Some(blocks::POWERED_RAIL | blocks::ACTIVATOR_RAIL)) { lieux.len() as f64 } else { 1.0 };
                let on = b.puissance / part > seuil * if avant { 0.6 } else { 1.0 };
                if on != avant {
                    change.push((lieux.clone(), on));
                }
            }
            // La lumiere de chaque piece : les quinze niveaux du jeu, un de moins chaque fois que les lumens baissent de moitie.
            let mut lueurs = Vec::new();
            for (p, x) in &ch.m.pieces {
                let lm = x.lumens();
                let n = if lm < 0.05 { 0 } else { (15.0 + (lm / 800.0).log2()).round().clamp(1.0, 15.0) as u8 };
                if self.world.get(*p).is_some_and(|(b, m)| b == ap::PIECE && m & 15 != n) {
                    lueurs.push((*p, n));
                }
            }
            let relais: Vec<(P3, bool)> = ch.m.blocs.iter().filter(|(_, b)| matches!(b.role, Role::Relais { .. })).map(|(p, b)| (*p, b.colle)).collect();
            self.world.science.chantiers.insert(k, ch);
            for (lieux, on) in change {
                for p in lieux {
                    if on {
                        self.world.science.sous_tension.insert(p);
                    } else {
                        self.world.science.sous_tension.remove(&p);
                    }
                    self.world.signal_spots.push(p);
                }
            }
            for (p, n) in lueurs {
                let m = self.world.get(p).map_or(0, |x| x.1);
                self.world.set(p, ap::PIECE, m & !15 | n);
            }
            for (p, colle) in relais {
                if let Some((b, m)) = self.world.get(p).filter(|(_, m)| (m & 16 != 0) != colle) {
                    self.world.set(p, b, m ^ 16);
                }
            }
            for e in evenements {
                self.evenement(e);
            }
            for (p, s) in sorties {
                self.deverser(p, s, dt, tour);
            }
            // Ce qui va et vient se montre dix fois par seconde.
            if tour || bouge {
                self.dire_pieces(k, false);
            }
        }
    }

    /// Ce que les pieces ont laisse couler dans un bloc d'air : des eclaboussures, un nuage, et au bout d'un metre cube, de
    /// l'eau pour de bon.
    fn deverser(&mut self, p: P3, s: sc::fluides::Sortie, dt: f64, tour: bool) {
        use shared::proto::sound as so;
        let au = [p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5];
        if s.vapeur / dt > 2e-3 {
            self.puffs("nuage", au, [0.2, 0.2, 0.2], 0.03, (s.vapeur / dt * 30.0).clamp(1.0, 10.0) as u16);
            if tour && s.vapeur / dt > 0.02 {
                self.sound(p, so::BLOC, so::BLOC_HITODAMA_ETEINTE);
            }
        }
        // Ce qui retourne a la riviere n'eclabousse rien.
        if s.eau <= 0.0 || self.world.liquid(p).is_some_and(|x| x.0 == blocks::WATER) {
            return;
        }
        if s.eau / dt > 0.05 {
            // Le filet part de la face de la piece qui coule, et tombe.
            let d = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]].into_iter().find(|d| self.world.get(add(p, *d)).is_some_and(|x| x.0 == ap::PIECE)).unwrap_or([0; 3]);
            let bec = std::array::from_fn(|i| au[i] + d[i] as f64 * 0.42);
            let n = (s.eau / dt * 0.5).clamp(2.0, 16.0) as u16;
            self.puffs("eau_qui_tombe", bec, [0.07; 3], 0.0, n);
            self.puffs("eclaboussure", bec, [0.1, 0.05, 0.1], 0.05, n);
        }
        let v = &mut self.world.science.verse;
        if v.len() > 4096 {
            v.clear();
        }
        let kg = v.entry(p).or_default();
        *kg += s.eau;
        if *kg < SEAU {
            return;
        }
        *kg -= SEAU;
        let libre = |q: &P3| self.world.get(*q).is_some_and(|(b, m)| b == AIR || b == blocks::WATER && m != 0);
        let ici = [p, add(p, [0, -1, 0])].into_iter().chain(DIRS4.iter().map(|d| add(p, *d))).find(libre);
        if let Some(q) = ici.filter(|_| !shared::terre::chaud(self.dim)) {
            self.world.set(q, blocks::WATER, 0);
        }
    }

    fn evenement(&mut self, e: Evenement) {
        use shared::proto::sound as s;
        let au = |p: P3| [p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5];
        match e {
            Evenement::Claque { ou, .. } => self.sound(ou, s::LEVER, 0),
            Evenement::Use { .. } => {}
            Evenement::PrendFeu { ou, .. } => self.puffs("flamme", au(ou), [0.3, 0.3, 0.3], 0.02, 12),
            Evenement::Fond { ou, .. } | Evenement::Brule { ou, .. } => {
                self.sound(ou, s::BLOC, s::BLOC_HITODAMA_ETEINTE);
                self.puffs("fumee", au(ou), [0.2, 0.2, 0.2], 0.02, 10);
                if let Some(k) = self.world.science.de.get(&ou).copied() {
                    self.dire_pieces(k, true);
                }
            }
            Evenement::FilFond { ou } => {
                self.sound(ou, s::BLOC, s::BLOC_HITODAMA_ETEINTE);
                self.puffs("fumee", au(ou), [0.3, 0.1, 0.3], 0.02, 10);
                if self.world.get(ou).is_some_and(|x| x.0 == blocks::WIRE) {
                    self.world.set(ou, AIR, 0);
                }
            }
            Evenement::Creve { ou, energie, .. } => {
                if self.world.get(ou).is_none_or(|x| x.0 != ap::PIECE) {
                    return;
                }
                self.world.set(ou, AIR, 0);
                self.puffs("nuage", au(ou), [0.6, 0.6, 0.6], 0.2, 40);
                // Un kilo de poudre (3 MJ) ouvre un trou d'un metre ; le rayon va comme la racine cubique.
                self.explode(Vec3::from(au(ou)), (1.2 * (energie / 3e6).cbrt()).clamp(0.4, 8.0));
            }
            Evenement::Eclate { ou } => {
                self.world.set(ou, AIR, 0);
                self.explode(Vec3::from(au(ou)), 1.5);
            }
        }
    }

    /// Montre aux joueurs des alentours ce que font les pieces : leur rotation, leur chaleur, ce qui y a cede.
    pub(crate) fn dire_pieces(&self, k: u32, tout: bool) {
        let Some(ch) = self.world.science.chantiers.get(&k) else { return };
        let mut list = Vec::new();
        let ordre: Vec<P3> = ch.m.pieces.keys().copied().collect();
        let mut glisses: HashMap<P3, Vec<(u16, u8, f32, f32)>> = HashMap::new();
        for c in &ch.m.fluides.coulisseaux {
            for (k, m) in &c.membres {
                glisses.entry(ordre[*k]).or_default().push((*m as u16, c.axe as u8, c.s as f32, c.v as f32));
            }
        }
        for (p, x) in &ch.m.pieces {
            let r = ch.m.rotor(*p).filter(|r| r.bloque.is_none());
            let chaud: Vec<u16> = x.temperature.iter().zip(&x.casse).map(|(t, c)| if *c { 0 } else { t.clamp(1.0, 60000.0) as u16 }).collect();
            let glisses: Vec<(u16, u8, f32, f32)> = glisses.get(p).cloned().unwrap_or_default();
            let eaux: Vec<(u16, f32)> = ch.m.fluides.eaux(*p).into_iter().map(|(c, h)| (c, h as f32)).collect();
            if tout || !glisses.is_empty() || !eaux.is_empty() || r.is_some_and(|r| r.vitesse != 0.0 || r.angle != 0.0) || chaud.iter().any(|t| *t == 0 || *t > 600) {
                list.push(PieceVue { pos: *p, rotor: r.map(|r| (r.axe as u8, [0, 1, 2].map(|k| (r.centre[k] - p[k] as f64) as f32), r.angle as f32, r.vitesse as f32)), chaud, glisses, eaux });
            }
        }
        for l in list.chunks(256) {
            let p = l[0].pos;
            self.broadcast_near(ServerMsg::Pieces { list: l.to_vec() }, [p[0] as f64, p[1] as f64, p[2] as f64]);
        }
    }

    /// Le multimetre : ce que mesure le bloc vise.
    pub(crate) fn mesurer(&self, id: u32, pos: P3) {
        let Some(c) = self.clients.get(&id).filter(|c| c.held() == Some(ap::MULTIMETRE)) else { return };
        if (0..3).any(|k| (c.pos[k] - pos[k] as f64).abs() > 12.0) {
            return;
        }
        let dit = shared::usa::dits::dit;
        let mut l: Vec<String> = Vec::new();
        let mut trace = [0.0f32; 2];
        let nb = |x: f64| nombre(x);
        if let Some(ch) = self.world.science.de.get(&pos).and_then(|k| self.world.science.chantiers.get(k)) {
            if let Some(x) = ch.m.pieces.get(&pos) {
                l.push(x.analyse.plan.nom.clone());
                let v = ch.m.tensions(pos);
                let (bas, haut) = v.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
                let i = x.courant.iter().fold(0.0f64, |a, b| a.max(*b));
                let u = if v.is_empty() { 0.0 } else { haut - bas };
                l.push(format!("{} V   {} A   {} W", nb(u), nb(i), nb(x.puissance.iter().sum())));
                l.push(dit("Au plus chaud : {} °C", &[&nb(x.plus_chaud() - 273.15)]));
                if x.lumens() > 0.1 {
                    l.push(format!("{} lm", nb(x.lumens())));
                }
                if let Some(r) = ch.m.rotor(pos) {
                    match r.bloque {
                        Some(_) => l.push(dit("Bloqué : quelque chose le touche", &[])),
                        None => {
                            l.push(dit("{} tours par minute", &[&nb(r.vitesse * 9.5493)]));
                            l.push(dit("Couple des aimants : {} N·m, du vent ou de l'eau : {} N·m", &[&nb(r.magnetique), &nb(r.souffle)]));
                        }
                    }
                }
                // Ses creux, le plus plein d'abord ; ce qui y passe ; ce qui y coulisse.
                let f = &ch.m.fluides;
                let mut creux: Vec<_> = f.volumes_de(pos).iter().filter(|v| v.vif && (v.cases > 8 || v.eau > 0.01)).collect();
                creux.sort_by(|a, b| b.eau.total_cmp(&a.eau).then(b.cases.cmp(&a.cases)));
                for v in creux.iter().take(3) {
                    l.push(dit("{} bar   {} °C   {} L d'eau", &[&nb(v.etat.p / 1e5), &nb(v.etat.t - 273.15), &nb(v.etat.liquide * v.etat.vl * 1e3)]));
                }
                let (eau, gaz) = f.debit(pos);
                if eau.max(gaz) > 1e-3 {
                    l.push(dit("Il y passe {} kg d'eau et {} kg de gaz par seconde", &[&nb(eau), &nb(gaz)]));
                }
                if let Some(c) = f.coulisseau(pos) {
                    l.push(dit("Coulisse de {} cm, à {} m/s ; poussée : {} N", &[&nb(c.s * 100.0), &nb(c.v), &nb(c.force)]));
                }
                for (k, m) in x.analyse.morceaux.iter().enumerate() {
                    if x.casse[k] {
                        l.push(dit("Hors d'usage : {}", &[&m.corps.m().nom]));
                    } else if x.reste[k] < 0.995 {
                        l.push(dit("{} : il en reste {} %", &[m.corps.m().nom, &nb(x.reste[k] * 100.0)]));
                    }
                }
                trace = [u as f32, i as f32];
                if let Some(v) = creux.first().filter(|_| u.abs() + i.abs() < 1e-6) {
                    trace = [((v.etat.p - ch.pression) / 1e5) as f32, eau.max(gaz) as f32];
                }
            } else if let Some(b) = ch.m.blocs.get(&pos).or_else(|| ch.m.blocs.values().find(|b| matches!(&b.role, Role::Recepteur { lieux, .. } if lieux.contains(&pos)))) {
                l.push(self.world.get(pos).map_or(String::new(), |x| items::name(x.0 as items::Id)));
                match b.role {
                    Role::Fil { .. } => l.push(format!("{} A   {} °C", nb(b.courant), nb(b.temperature - 273.15))),
                    Role::Masse => l.push(dit("Du métal : le courant passe", &[])),
                    Role::Contact { ferme } => l.push(dit(if ferme { "Contact fermé" } else { "Contact ouvert" }, &[])),
                    _ => l.push(format!("{} V   {} A   {} W", nb(b.tension), nb(b.courant), nb(b.puissance.abs()))),
                }
                if matches!(b.role, Role::Source { .. }) && b.energie.is_finite() {
                    l.push(dit("Charge : {} %", &[&nb(b.energie / (sc::BATTERIE_KJ as f64 * 10.0))]));
                }
                trace = [b.tension as f32, b.courant as f32];
            }
        }
        if l.is_empty() {
            l.push(dit("Aucun courant ici", &[]));
        }
        c.send(ServerMsg::Mesures { pos, lignes: l, trace });
    }

    /// Ecrit l'etat des pieces de la dimension active.
    pub(crate) fn save_science(&mut self) {
        let Some(dir) = self.world.dir.clone() else { return };
        if !self.world.science.lu {
            return;
        }
        let mut l: Vec<(P3, Etat)> = self.world.science.etats.iter().map(|(p, e)| (*p, e.clone())).collect();
        for ch in self.world.science.chantiers.values() {
            l.retain(|x| !ch.arts.contains_key(&x.0));
            l.extend(ch.m.pieces.iter().zip(ch.m.reprises()).map(|((p, x), r)| {
                let mut e = etat_de(ch.arts[p], x, ch.m.rotor(*p).map_or((0.0, 0.0), |r| (r.angle as f32, r.vitesse as f32)));
                e.reprise = x.pleine.then_some(r);
                (*p, e)
            }));
        }
        if l.is_empty() {
            return;
        }
        if let Ok(b) = bincode::serialize(&l) {
            disque::ecrire_en_gardant_plus_tard(dir.join(ETATS), b);
        }
        let creux: Vec<Creux> = l.into_iter().filter_map(|(p, e)| {
            let r = e.reprise?;
            Some((p, r.contenus.iter().map(|c| (c.case, c.air, c.eau, c.u)).collect(), r.glisses))
        }).collect();
        if let Ok(b) = bincode::serialize(&creux) {
            disque::ecrire_en_gardant_plus_tard(dir.join(CREUX), b);
        }
    }

    /// Une piece cassee par un joueur se rend-elle ? Pas si elle a fondu, brule, ou si sa pile est entamee.
    pub(crate) fn piece_rendue(&self, pos: P3) -> bool {
        let s = &self.world.science;
        match s.de.get(&pos).and_then(|k| s.chantiers.get(k)).and_then(|c| c.m.pieces.get(&pos)) {
            Some(x) => !x.casse.contains(&true) && x.reste.iter().all(|r| *r > 0.9),
            None => s.etats.get(&pos).is_none_or(|e| !e.casse.contains(&true) && e.reste.iter().all(|r| *r > 0.9)),
        }
    }
}

impl Server {
    /// Aide au developpement : EPICUBE_VITRINE=<secondes> batit, tant de secondes apres le lancement, une vitrine devant le premier
    /// joueur : une lampe sur sa batterie, un rechaud rouge, une ampoule de 120 volts, un moteur, une helice, un atelier. Avec
    /// EPICUBE_VITRINE_EAU, celle de l'eau et de la vapeur.
    fn vitrine_science(&mut self, rt: u64) {
        static QUAND: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let Some(q) = QUAND.get_or_init(|| std::env::var("EPICUBE_VITRINE").ok()?.parse().ok()) else { return };
        if rt != q * 10 {
            return;
        }
        let Some(c) = self.clients.values().find(|c| c.ready) else { return };
        let o = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32 + 4];
        if std::env::var_os("EPICUBE_VITRINE_EAU").is_some() {
            self.batir_vitrine_eau(o);
        } else {
            self.batir_vitrine(o);
        }
    }

    /// Pose des pieces ensemble, a partir de `o`.
    fn poser_montage(&mut self, o: P3, l: sc::exemples::Montage) {
        for (q, plan, tour) in l {
            let p = add(o, q);
            self.world.set(p, ap::PIECE, sc::meta(&plan));
            self.world.set_art(p, sc::parure(sc::cle(&plan), tour));
        }
    }

    /// Une machine a vapeur sous pression, que son volant attend ; une pompe dans un bassin, tournee par un moulin ; une cuve, un
    /// tuyau et un robinet.
    pub(crate) fn batir_vitrine_eau(&mut self, o: P3) {
        use sc::exemples as ex;
        let a = |x: i32, y: i32, z: i32| [o[0] + x, o[1] + y, o[2] + z];
        for z in -3..=14 {
            for x in -9..=9 {
                self.world.ensure((a(x, 0, z)[0] >> 4, a(x, 0, z)[2] >> 4));
                for y in 0..9 {
                    self.world.set(a(x, y, z), AIR, 0);
                }
                for y in -3..0 {
                    self.world.set(a(x, y, z), blocks::STONE, 0);
                }
            }
        }
        // La machine, sur deux poteaux ; le foyer sous la chaudiere.
        let m = a(-5, 1, 2);
        self.poser_montage(m, ex::machine_a_vapeur());
        self.poser_montage(m, vec![([1, 0, 1], ex::foyer(), 0)]);
        for z in [-1, 3] {
            self.world.set(add(m, [0, -1, z]), blocks::STONE, 0);
        }
        self.world.set(add(m, [1, -1, 1]), blocks::STONE, 0);
        // La pompe : sa prise d'eau plonge dans un bassin.
        let p = a(1, 1, 3);
        for x in 0..4 {
            for z in 1..4 {
                self.world.set(add(p, [x - 1, -2, z]), blocks::WATER, 0);
            }
        }
        for x in 0..4 {
            for z in 1..4 {
                self.world.set(add(p, [x - 1, -1, z]), blocks::WATER, 0);
            }
        }
        for x in -1..6 {
            for z in 0..5 {
                if self.world.get(add(p, [x - 1, -1, z])).is_some_and(|b| b.0 == AIR) {
                    self.world.set(add(p, [x - 1, -1, z]), blocks::STONE, 0);
                }
            }
        }
        self.poser_montage(p, ex::pompe(2));
        self.world.set(add(p, [0, -1, -2]), blocks::STONE, 0);
        // La cuve a sortie, un tuyau, un robinet, un tuyau.
        let c = a(4, 2, 11);
        let droit = || ex::tuyau("Tuyau droit", &[0, 1]);
        self.poser_montage(c, vec![([0, 0, 0], ex::cuve("Cuve à sortie", true), 0), ([1, 0, 0], droit(), 0), ([2, 0, 0], ex::robinet(), ex::vers(&[(4, 0), (2, 2)]))]);
        for y in 0..2 {
            self.world.set(add(c, [0, y - 2, 0]), blocks::STONE, 0);
        }
        self.world.set(a(0, 0, 0), ap::ATELIER, 1);
        self.relier_circuits();
        // La chaudiere a deja chauffe un quart d'heure : trois bars, avec l'air qui s'y trouvait.
        let chaude = add(m, [1, 1, 1]);
        if let Some(ch) = self.world.science.de.get(&chaude).copied().and_then(|k| self.world.science.chantiers.get_mut(&k)) {
            let t = 390.0;
            for v in ch.m.fluides.volumes.iter_mut().filter(|v| v.ou == chaude) {
                v.u = v.eau * sc::eau::eau(t).ul;
            }
            ch.m.pieces.get_mut(&chaude).unwrap().temperature.fill(t);
            ch.m.allumer(add(m, [1, 0, 1]));
            ch.m.calme = false;
        }
    }

    pub(crate) fn batir_vitrine(&mut self, o: P3) {
        use blocks::*;
        let a = |x: i32, y: i32, z: i32| [o[0] + x, o[1] + y, o[2] + z];
        for z in -3..=14 {
            for x in -9..=9 {
                self.world.ensure((a(x, 0, z)[0] >> 4, a(x, 0, z)[2] >> 4));
                self.world.set(a(x, -1, z), STONE, 0);
                for y in 0..8 {
                    self.world.set(a(x, y, z), AIR, 0);
                }
            }
        }
        let piece = |srv: &mut Server, p: P3, nom: &str, tour: u8| {
            let Some((k, plan)) = sc::modeles().iter().find(|m| m.1.nom == nom) else { return };
            srv.world.set(p, ap::PIECE, sc::meta(plan));
            srv.world.set_art(p, sc::parure(*k, tour));
        };
        // L'orientation qui envoie ces faces de la piece vers ces faces du monde.
        let vers = |l: &[(usize, usize)]| (0..24).find(|t| l.iter().all(|(a, b)| geometrie::tourne_i(&geometrie::tour(*t), geometrie::FACES[*a]) == geometrie::FACES[*b])).unwrap_or(0);
        // Deux boucles de fil : `n` batteries, un levier ferme, ce qui prend le courant.
        let boucle = |srv: &mut Server, x: i32, z: i32, n: i32| {
            for k in 0..n {
                srv.world.set(a(x + 1 + k, 0, z), VOLT_BLOCK, 0);
            }
            for k in [0, n + 1, n + 3] {
                srv.world.set(a(x + k, 0, z), WIRE, 0);
            }
            srv.world.set(a(x + n + 2, 0, z), LEVER, 1);
            srv.world.set(a(x, 0, z + 1), WIRE, 0);
            srv.world.set(a(x + n + 3, 0, z + 1), WIRE, 0);
            for k in 0..n + 4 {
                srv.world.set(a(x + k, 0, z + 2), WIRE, 0);
            }
            a(x + n + 1, 0, z + 2)
        };
        let p = boucle(self, -8, 0, 1);
        self.world.set(p, LAMP, 0);
        let p = boucle(self, 1, 0, 2);
        piece(self, p, "Réchaud", 0);
        // L'ampoule de 120 volts et ses dix batteries.
        for k in 0..10 {
            self.world.set(a(k - 5, 0, 12), VOLT_BLOCK, 0);
        }
        for (x, z) in [(-6, 12), (-6, 11), (-6, 10), (5, 12), (5, 11), (5, 10)].into_iter().chain((-5..5).filter(|x| *x != 0).map(|x| (x, 10))) {
            self.world.set(a(x, 0, z), WIRE, 0);
        }
        piece(self, a(0, 0, 10), "Ampoule 120 V", 0);
        // Le moteur, sur deux batteries : l'axe le long de Z, entre deux poteaux.
        let b = |x: i32, y: i32, z: i32| a(x - 5, y, z + 6);
        piece(self, b(0, 2, 0), "Induit", 0);
        piece(self, b(0, 2, 1), "Collecteur", 0);
        for x in [-1, 1] {
            piece(self, b(x, 2, 0), "Aimant néodyme", 0);
        }
        piece(self, b(0, 3, 1), "Balai", 0);
        piece(self, b(0, 1, 1), "Balai", vers(&[(3, 2)]));
        for y in 0..3 {
            self.world.set(b(0, y, -1), PLANKS, 0);
            self.world.set(b(0, y, 2), PLANKS, 0);
        }
        for x in 1..3 {
            self.world.set(b(x, 0, 1), VOLT_BLOCK, 0);
            piece(self, b(x, 4, 1), "Câble droit", 0);
        }
        piece(self, b(0, 0, 1), "Câble coudé", vers(&[(0, 0), (4, 2)]));
        piece(self, b(3, 0, 1), "Câble coudé", vers(&[(0, 1), (4, 2)]));
        piece(self, b(3, 4, 1), "Câble coudé", vers(&[(0, 3), (4, 1)]));
        piece(self, b(0, 4, 1), "Câble coudé", vers(&[(0, 0), (4, 3)]));
        for y in 1..4 {
            piece(self, b(3, y, 1), "Câble droit", vers(&[(0, 2)]));
        }
        // L'helice sur son poteau, l'atelier.
        for y in 0..3 {
            self.world.set(a(6, y, 7), STONE, 0);
        }
        piece(self, a(6, 2, 6), "Hélice", vers(&[(5, 4)]));
        self.world.set(a(0, 0, 0), ap::ATELIER, 1);
        self.relier_circuits();
        // On lance le moteur d'un coup de main : une bobine bien en face de ses aimants ne part pas seule.
        if let Some(k) = self.world.science.de.get(&b(0, 2, 0)).copied() {
            self.world.science.chantiers.get_mut(&k).unwrap().m.tourner(b(0, 2, 0), 0.9);
        }
    }
}

fn etat_de(art: u64, x: &sc::Posee, (angle, vitesse): (f32, f32)) -> Etat {
    Etat { art, temperature: x.temperature.iter().map(|t| *t as f32).collect(), reste: x.reste.iter().map(|t| *t as f32).collect(), casse: x.casse.clone(), angle, vitesse, reprise: x.pleine.then(|| x.reprise.clone()) }
}

/// Un nombre lisible, a trois chiffres.
fn nombre(x: f64) -> String {
    let a = x.abs();
    if a < 5e-4 {
        return "0".into();
    }
    if a >= 100.0 { format!("{x:.0}") } else if a >= 10.0 { format!("{x:.1}") } else if a >= 1.0 { format!("{x:.2}") } else { format!("{x:.3}") }.replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use blocks::*;
    use sc::geometrie;

    /// Une dalle de pierre en altitude ; le serveur et le centre, un bloc au-dessus du sol.
    fn labo() -> (Server, P3) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -7..=7 {
            for dx in -7..=7 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }
    fn at(c: P3, x: i32, z: i32) -> P3 {
        [c[0] + x, c[1], c[2] + z]
    }
    fn battements(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick_signal();
        }
    }
    fn meta(srv: &Server, p: P3) -> u8 {
        srv.world.get(p).map_or(0, |x| x.1)
    }
    fn cle(srv: &Server, nom: &str) -> u64 {
        *srv.plans.iter().find(|(_, a)| a.plan.nom == nom).unwrap_or_else(|| panic!("{nom}")).0
    }
    fn piece(srv: &mut Server, p: P3, nom: &str, tour: u8) {
        let k = cle(srv, nom);
        let m = sc::meta(&srv.plans[&k].plan);
        srv.world.set(p, ap::PIECE, m);
        srv.world.set_art(p, sc::parure(k, tour));
    }

    /// Une batterie, un levier et `charge` en (3, 0), et le fil de retour deux cases plus loin.
    fn boucle(srv: &mut Server, c: P3, charge: Option<(B, u8)>) {
        srv.world.set(at(c, -1, 0), VOLT_BLOCK, 0);
        for (x, z) in [(0, 0), (2, 0), (4, 0), (4, 1), (4, 2), (3, 2), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2), (-2, 1), (-2, 0)] {
            srv.world.set(at(c, x, z), WIRE, 0);
        }
        srv.world.set(at(c, 1, 0), LEVER, 0);
        if let Some((b, m)) = charge {
            srv.world.set(at(c, 3, 0), b, m);
        }
    }

    /// La vitrine marche : la lampe, le rechaud, l'ampoule et le moteur, chacun par sa physique.
    #[test]
    fn la_vitrine_vit() {
        let (mut srv, c) = labo();
        srv.batir_vitrine(c);
        battements(&mut srv, 100);
        let a = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z];
        let m = |p: P3| &srv.world.science.chantiers[&srv.world.science.de[&p]].m;
        assert_eq!(meta(&srv, a(-6, 0, 2)), 1, "la lampe");
        let r = a(4, 0, 2);
        println!("rechaud {:.0} K ; ampoule {:.0} lm ; moteur {:.1} tr/min ; helice {:?}", m(r).pieces[&r].plus_chaud(), m(a(0, 0, 10)).pieces[&a(0, 0, 10)].lumens(), m(a(-5, 2, 6)).rotor(a(-5, 2, 6)).unwrap().vitesse * 9.549, m(a(6, 2, 6)).rotor(a(6, 2, 6)).map(|r| (r.bloque, r.vitesse)));
        assert!(m(r).pieces[&r].plus_chaud() > 800.0);
        assert!(m(a(0, 0, 10)).pieces[&a(0, 0, 10)].lumens() > 300.0);
        assert!(m(a(-5, 2, 6)).rotor(a(-5, 2, 6)).unwrap().vitesse.abs() > 0.5);
        assert!(m(a(6, 2, 6)).rotor(a(6, 2, 6)).unwrap().bloque.is_none());
        assert!(srv.world.science.chantiers.values().all(|c| c.m.pieces.values().all(|p| !p.casse.contains(&true))));
    }

    /// L'eau et la vapeur dans le monde : la machine lancee tourne seule, la pompe prend l'eau du bassin et la rejette en haut,
    /// le seau remplit la cuve, et tout se retrouve apres une sauvegarde.
    #[test]
    fn la_vitrine_de_l_eau_vit() {
        let (mut srv, c) = labo();
        for z in 8..=14 {
            for x in -9..=9 {
                srv.world.ensure(((c[0] + x) >> 4, (c[2] + z) >> 4));
            }
        }
        srv.batir_vitrine_eau(c);
        assert!(srv.world.science.de.contains_key(&add(c, [6, 2, 11])));
        battements(&mut srv, 2);
        let a = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z];
        let (came, pompe, cuve) = (a(-5, 1, 2), a(1, 1, 3), a(4, 2, 11));
        let k = |srv: &Server, p: P3| srv.world.science.de[&p];
        let lance = |srv: &mut Server, p: P3, v: f64| {
            let k = srv.world.science.de[&p];
            let m = &mut srv.world.science.chantiers.get_mut(&k).unwrap().m;
            m.calme = false;
            let autres: Vec<_> = m.rotors.iter().map(|r| (r.pieces.clone(), r.bloque)).collect();
            let r = m.rotors.iter_mut().find(|r| r.pieces.contains(&p)).unwrap_or_else(|| panic!("pas de rotor en {p:?} : {autres:?} ; casse : {:?}", m.pieces.iter().filter(|x| x.1.casse.contains(&true)).map(|x| *x.0).collect::<Vec<_>>()));
            assert_eq!(r.bloque, None);
            r.vitesse = v;
        };
        let bars = srv.world.science.chantiers[&k(&srv, came)].m.fluides.volumes_de(add(came, [1, 1, 1])).iter().map(|v| v.etat.p / 1e5).fold(0.0, f64::max);
        assert!((2.5..3.5).contains(&bars), "{bars} bar");
        lance(&mut srv, came, 2.5);
        let mut monte = 0.0;
        for _ in 0..500 {
            lance(&mut srv, pompe, 3.14);
            battements(&mut srv, 1);
            monte = srv.world.science.verse.values().sum::<f64>();
        }
        let v = srv.world.science.chantiers[&k(&srv, came)].m.rotor(came).unwrap().vitesse;
        println!("machine {:.0} tr/min ; {monte:.0} kg montes en cinquante secondes", v * 9.549);
        assert!(v > 1.0, "elle tourne seule : {v}");
        assert!(monte > 150.0, "{monte} kg");
        // Le seau : la cuve prend ce qu'elle tient au-dessus de son fond, et le robinet ferme retient l'eau.
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [cuve[0] as f64 + 0.5, cuve[1] as f64 + 1.0, cuve[2] as f64 - 1.5]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        srv.clients.insert(1, cl);
        // Le robinet, pousse a la main vers le sud, ferme le tuyau ; accroupi, on le rouvre.
        let robinet = add(cuve, [2, 0, 0]);
        let main = |srv: &mut Server, accroupi: bool| {
            let c = srv.clients.get_mut(&1).unwrap();
            (c.sneaking, c.inv[0]) = (accroupi, None);
            assert!(srv.piece_use(1, robinet, [0, 0, -1]));
            battements(srv, 30);
        };
        main(&mut srv, false);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        assert!(srv.piece_use(1, cuve, [0, 1, 0]));
        assert_eq!(srv.clients[&1].inv[0].unwrap().id, items::BUCKET);
        let eau = |srv: &Server| srv.world.science.chantiers[&k(srv, cuve)].m.fluides.volumes_de(cuve).iter().map(|v| v.eau).sum::<f64>();
        battements(&mut srv, 20);
        let plein = eau(&srv);
        assert!(plein > 300.0, "{plein} kg");
        // Tout se rebatit : l'eau, la pression et les coulisseaux se retrouvent.
        let avant = srv.world.science.chantiers[&k(&srv, came)].m.fluides.total();
        piece(&mut srv, add(came, [-3, 1, 0]), "Support", 0);
        piece(&mut srv, add(cuve, [0, 0, 2]), "Support", 0);
        srv.relier_circuits();
        assert!((eau(&srv) - plein).abs() < 0.01 * plein);
        let apres = srv.world.science.chantiers[&k(&srv, came)].m.fluides.total();
        assert!((apres.0 - avant.0).abs() < 0.01 * avant.0 && (apres.2 - avant.2).abs() < 0.01 * avant.2, "{avant:?} {apres:?}");
        main(&mut srv, true);
        assert!(eau(&srv) < plein - 20.0, "{} kg sur {plein}", eau(&srv));
    }

    #[test]
    fn une_boucle_fermee_et_rien_d_autre() {
        let (mut srv, c) = labo();
        boucle(&mut srv, c, Some((LAMP, 0)));
        let (levier, lampe) = (at(c, 1, 0), at(c, 3, 0));
        battements(&mut srv, 3);
        assert_eq!(meta(&srv, lampe), 0, "circuit ouvert");
        srv.world.set(levier, LEVER, 1);
        battements(&mut srv, 2);
        assert_eq!(meta(&srv, lampe), 1, "le courant fait le tour");
        // Douze volts sur 2,4 ohms, moins ce que perdent la batterie et les fils.
        let k = srv.world.science.de[&lampe];
        let b = &srv.world.science.chantiers[&k].m.blocs[&lampe];
        assert!((b.courant - 4.9).abs() < 0.15 && (b.puissance - 57.0).abs() < 3.0, "{b:?}");
        // Le fil de retour coupe : plus rien, meme si le plus arrive encore jusqu'a la lampe.
        srv.world.set(at(c, 1, 2), AIR, 0);
        battements(&mut srv, 2);
        assert_eq!(meta(&srv, lampe), 0);
        srv.world.set(at(c, 1, 2), WIRE, 0);
        battements(&mut srv, 2);
        assert_eq!(meta(&srv, lampe), 1);
        // Un levier qui touche une lampe n'est pas une source.
        srv.world.set(at(c, -1, 0), AIR, 0);
        battements(&mut srv, 2);
        assert_eq!((meta(&srv, lampe), srv.world.science.sous_tension.len()), (0, 0));
    }

    #[test]
    fn chaque_mecanisme_joue_avec_du_courant() {
        for (b, m, on) in [(IRON_TRAPDOOR, 0, DOOR_OPEN), (PISTON, 2, 8), (NOTE, 7, 32), (HOPPER, 3, 8), (SIGTORCH, 0, 1), (COPPER_BULB, 0, 2), (POWERED_RAIL, 0, 8)] {
            let (mut srv, c) = labo();
            boucle(&mut srv, c, Some((b, m)));
            battements(&mut srv, 4);
            assert_eq!(meta(&srv, at(c, 3, 0)) & on, 0, "{} au repos", items::name(b as items::Id));
            srv.world.set(at(c, 1, 0), LEVER, 1);
            battements(&mut srv, 4);
            assert_eq!(meta(&srv, at(c, 3, 0)) & on, on, "{} joue", items::name(b as items::Id));
            srv.world.set(at(c, 1, 0), LEVER, 0);
            battements(&mut srv, 4);
            assert!(b == COPPER_BULB || meta(&srv, at(c, 3, 0)) & on == 0, "{} s'arrete", items::name(b as items::Id));
        }
    }

    #[test]
    fn un_relais_se_commande_par_ses_cotes() {
        let (mut srv, c) = labo();
        // Le contact du relais (devant et derriere, sur X) remplace la lampe ; sa bobine est entre ses deux cotes.
        for (b, colle, lache) in [(REPEATER, 1, 0), (COMPARATOR, 0, 1)] {
            boucle(&mut srv, c, Some((LAMP, 0)));
            srv.world.set(at(c, 1, 0), b, 0);
            battements(&mut srv, 3);
            assert_eq!(meta(&srv, at(c, 3, 0)), lache, "{}", items::name(b as items::Id));
            // Une seconde batterie, sur la bobine : le plus au sud, le moins au nord, en contournant.
            srv.world.set(at(c, 1, 1), AIR, 0);
            srv.world.set([c[0] + 1, c[1], c[2] - 1], WIRE, 0);
            srv.world.set(at(c, 1, -2), VOLT_BLOCK, shared::signal::index6([0.0, 0.0, 1.0]));
            srv.world.set(at(c, 1, -3), WIRE, 0);
            for x in 2..=6 {
                srv.world.set(at(c, x, -3), WIRE, 0);
            }
            // Un cable isole rejoint l'autre cote de la bobine par dessous... ici, par un fil au loin.
            for z in -2..=4 {
                srv.world.set(at(c, 6, z), WIRE, 0);
            }
            for x in 1..=5 {
                srv.world.set(at(c, x, 4), WIRE, 0);
            }
            // Le retour de la lampe passe au dela : on ouvre la boucle du bas pour l'atteindre.
            srv.world.set(at(c, 1, 3), WIRE, 0);
            srv.world.set(at(c, 1, 1), WIRE, 0);
            battements(&mut srv, 4);
            let k = srv.world.science.de[&at(c, 1, 0)];
            assert!(srv.world.science.chantiers[&k].m.blocs[&at(c, 1, 0)].colle, "la bobine colle");
            assert_eq!(meta(&srv, at(c, 1, 0)) & 16, 16);
            assert_eq!(meta(&srv, at(c, 3, 0)), colle, "{} sous tension", items::name(b as items::Id));
            for z in -3..=4 {
                for x in -7..=7 {
                    srv.world.set(at(c, x, z), AIR, 0);
                }
            }
            battements(&mut srv, 2);
        }
    }

    #[test]
    fn une_batterie_se_vide_et_le_garde() {
        let (mut srv, c) = labo();
        boucle(&mut srv, c, Some((LAMP, 0)));
        srv.world.set(at(c, 1, 0), LEVER, 1);
        srv.world.set_art(at(c, -1, 0), sc::BATTERIE_KJ - 3);
        battements(&mut srv, 30);
        assert_eq!(meta(&srv, at(c, 3, 0)), 1, "trois kilojoules : une cinquantaine de secondes");
        battements(&mut srv, 620);
        assert_eq!(meta(&srv, at(c, 3, 0)), 0, "vide");
        assert_eq!(srv.world.art(at(c, -1, 0)), sc::BATTERIE_KJ);
    }

    #[test]
    fn un_court_circuit_fond_le_fil_nu() {
        let (mut srv, c) = labo();
        // Quatre batteries en serie, et rien d'autre que dix metres de fil : pres de sept cents amperes.
        for x in -2..2 {
            srv.world.set(at(c, x, 0), VOLT_BLOCK, 0);
        }
        let fils = |srv: &Server| (-4..=4).flat_map(|x| (0..=1).map(move |z| (x, z))).filter(|(x, z)| srv.world.get(at(c, *x, *z)).is_some_and(|b| b.0 == WIRE)).count();
        for x in -3..=2 {
            srv.world.set(at(c, x, 1), WIRE, 0);
        }
        srv.world.set(at(c, -3, 0), WIRE, 0);
        srv.world.set(at(c, 2, 0), LEVER, 0);
        battements(&mut srv, 5);
        assert_eq!(fils(&srv), 7);
        srv.world.set(at(c, 2, 0), LEVER, 1);
        battements(&mut srv, 5);
        let k = srv.world.science.de[&at(c, 0, 1)];
        let i = srv.world.science.chantiers[&k].m.blocs[&at(c, 0, 1)].courant;
        assert!((500.0..1100.0).contains(&i), "{i} A");
        battements(&mut srv, 900);
        assert!(fils(&srv) < 7, "le fil a cede");
    }

    #[test]
    fn une_ampoule_dessinee_eclaire_la_nuit() {
        let (mut srv, c) = labo();
        // Dix batteries en serie : cent vingt volts.
        for x in 0..10 {
            srv.world.set(at(c, x - 7, -3), VOLT_BLOCK, 0);
        }
        let k = cle(&srv, "Ampoule 120 V");
        assert_eq!(sc::meta(&srv.plans[&k].plan) & 15, 0);
        for z in -3..=0 {
            srv.world.set(at(c, 3, z), WIRE, 0);
        }
        for x in 1..3 {
            srv.world.set(at(c, x, 0), WIRE, 0);
        }
        piece(&mut srv, at(c, 0, 0), "Ampoule 120 V", 0);
        // Ses prises sont sur X ou sur Y : on relie les deux cotes que son plan montre.
        for x in -7..0 {
            srv.world.set(at(c, x, 0), WIRE, 0);
        }
        for z in -2..0 {
            srv.world.set(at(c, -7, z), WIRE, 0);
        }
        // Le moins de la premiere batterie touche le fil par sa face -X, hors du sol : une case de fer la rejoint.
        srv.world.set(at(c, -7, -3), IRON_BLOCK, 0);
        battements(&mut srv, 40);
        let n = srv.world.science.de[&at(c, 0, 0)];
        let x = &srv.world.science.chantiers[&n].m.pieces[&at(c, 0, 0)];
        assert!(x.lumens() > 300.0, "{} lm, {} K, prises {:?}", x.lumens(), x.plus_chaud(), srv.world.science.chantiers[&n].m.tensions(at(c, 0, 0)));
        assert!(meta(&srv, at(c, 0, 0)) & 15 >= 13);
        assert!(blocks::emit(ap::PIECE, meta(&srv, at(c, 0, 0))) >= 13);
        // On coupe : elle s'eteint.
        srv.world.set(at(c, 2, 0), AIR, 0);
        battements(&mut srv, 40);
        assert_eq!(meta(&srv, at(c, 0, 0)) & 15, 0);
    }

    #[test]
    fn une_helice_tourne_au_vent_et_garde_son_elan() {
        let (mut srv, c) = labo();
        let p = [c[0], c[1] + 3, c[2]];
        // Le vent souffle vers l'est : un mur derriere elle porte son palier (sa face nord, tournee vers l'ouest).
        let tour = (0..24).find(|k| geometrie::tourne_i(&geometrie::tour(*k), [0, 0, -1]) == [-1, 0, 0]).unwrap();
        srv.world.set([p[0] - 1, p[1], p[2]], STONE, 0);
        piece(&mut srv, p, "Hélice", tour);
        battements(&mut srv, 300);
        let Some(k) = srv.world.science.de.get(&p).copied() else { panic!("pas de chantier") };
        let r = srv.world.science.chantiers[&k].m.rotor(p).expect("elle tourne sur son palier").clone();
        assert!(r.bloque.is_none() && r.vitesse.abs() > 0.5, "{r:?}");
        // Decharge et recharge : l'etat se garde.
        srv.world.science.sales.push(p);
        let art = srv.world.art(p);
        srv.world.set(p, AIR, 0);
        battements(&mut srv, 1);
        assert!(!srv.world.science.de.contains_key(&p));
        srv.world.set(p, ap::PIECE, 0);
        srv.world.set_art(p, art);
        battements(&mut srv, 1);
        assert!(srv.world.science.de.contains_key(&p));
    }

    #[test]
    fn l_atelier_fabrique_contre_de_la_matiere() {
        let (mut srv, c) = labo();
        srv.world.set(c, ap::ATELIER, 0);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 - 1.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let mut plan = sc::modeles()[0].1.clone();
        plan.nom = "Le mien".into();
        srv.atelier_msg(1, c, &plan.ecrire(), 2);
        let dit = rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).last().unwrap();
        assert!(dit.starts_with("Il manque"), "{dit}");
        for (k, (id, n)) in sc::cout(&plan, 2).into_iter().enumerate() {
            let id = if id == shared::craft::ANY_PLANKS { PLANKS as items::Id } else { id };
            srv.clients.get_mut(&1).unwrap().inv[k] = Some(Stack::new(id, n as u8));
        }
        srv.atelier_msg(1, c, &plan.ecrire(), 2);
        let st = srv.clients[&1].inv.iter().flatten().copied().collect::<Vec<_>>();
        assert_eq!((st.len(), st[0].id, st[0].n), (1, ap::PIECE as items::Id, 2));
        assert_eq!(srv.plans[&st[0].art].plan.nom, "Le mien");
        // Un plan illisible, ou vide, ne donne rien.
        srv.atelier_msg(1, c, &[1, 2, 3], 1);
        srv.atelier_msg(1, c, &Plan::default().ecrire(), 1);
        assert_eq!(srv.clients[&1].inv.iter().flatten().count(), 1);
    }
}
