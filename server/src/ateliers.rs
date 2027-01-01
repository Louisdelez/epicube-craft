//! Les machines des ateliers (docs/plan-ateliers.md). Une machine fait un ouvrage si elle sait sa finesse,
//! sa taille et sa matiere, si ses chassis sont la, et avec le courant qu'elle recoit vraiment. Un ouvrage fait se pose a sa vraie
//! taille : de gros cubes deviennent des blocs du monde, des cubes fins un objet libre que porte la mecanique du noyau.
use super::*;
use sc::engin::corps::{matrice, par};
use sc::engin::Engin;
use sc::geometrie::{self, moins, V3};
use sc::ouvrage::Ouvrage;
use sc::{Analyse, Machine};
use serde::{Deserialize, Serialize};
use shared::apport as ap;
use shared::ateliers::{self as at, Composant, EtatMachine, Ordre};
use shared::lots;
use shared::science as sc;
use shared::signal::{add, DIRS6};
use shared::sortes::{self, Sorte};
use shared::usa::dits::dit;
use std::collections::{BTreeMap, BTreeSet};

type P3 = [i32; 3];

const OUVRAGES: &str = "ouvrages.bin";
const TRAVAUX: &str = "machines.bin";
/// Un ouvrage plus petit ne se pose pas seul : c'est une piece a monter (m).
const PETIT: f64 = 0.01;
/// Ce qu'on souleve d'une main (kg).
const LOURD: f64 = 60.0;
const ENTREPRENEUR: usize = 4096;

/// Ce qu'une machine fabrique.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Travail {
    qui: String,
    cle: u64,
    n: u8,
    pub(crate) fait: f64,
    faut: f64,
    /// Ce que l'on a paye : rendu si l'on arrete.
    paye: Vec<Stack>,
}

/// Un texte de joueur : pas de caractere de controle, pas trop long.
fn propre(t: &str, max: usize) -> String {
    t.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect()
}

/// Les ouvrages que ce monde connait : leur cle.
pub(crate) fn load(dir: &Option<PathBuf>) -> BTreeSet<u64> {
    let lus: Vec<Vec<u8>> = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(OUVRAGES))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
    lus.iter().filter_map(|b| Ouvrage::lire(b)).map(at::apprendre).collect()
}

impl Server {
    pub(crate) fn save_ouvrages(&self) {
        let Some(dir) = &self.save_dir else { return };
        if self.ouvrages.is_empty() {
            return;
        }
        let l: Vec<Vec<u8>> = self.ouvrages.iter().filter_map(|k| at::connu(*k)).map(|o| o.ecrire()).collect();
        if let Ok(b) = bincode::serialize(&l) {
            disque::ecrire_en_gardant_plus_tard(dir.join(OUVRAGES), b);
        }
    }
    /// Les ouvrages que chacun ne connait pas encore.
    pub(crate) fn tell_ouvrages(&mut self) {
        let ouvrages = &self.ouvrages;
        for c in self.clients.values_mut().filter(|c| c.ready && c.ouvrages_connus.len() != ouvrages.len()) {
            let (mut list, mut octets) = (Vec::new(), 0);
            for k in ouvrages {
                if octets > 1 << 19 {
                    break;
                }
                if c.ouvrages_connus.contains(k) {
                    continue;
                }
                c.ouvrages_connus.insert(*k);
                if let Some(o) = at::connu(*k) {
                    let o = o.ecrire();
                    octets += o.len();
                    list.push(o);
                }
            }
            if !list.is_empty() {
                c.send(ServerMsg::Ouvrages { list });
            }
        }
    }
    fn retenir_ouvrage(&mut self, o: Ouvrage) -> u64 {
        let k = at::apprendre(o);
        if self.ouvrages.insert(k) {
            self.save_ouvrages();
            self.tell_ouvrages();
        }
        k
    }

    // ---------------------------------------------------------------- les machines

    /// Les chassis qui tiennent a cette machine.
    fn chassis(&self, pos: P3) -> u16 {
        let (mut vus, mut file) = (HashSet::from([pos]), vec![pos]);
        while let Some(p) = file.pop() {
            for d in DIRS6 {
                let q = add(p, d);
                if vus.len() <= 64 && self.world.get(q).is_some_and(|b| b.0 == ap::CHASSIS) && vus.insert(q) {
                    file.push(q);
                }
            }
        }
        vus.len() as u16 - 1
    }
    /// Le rang de la machine qui est la ; il n'y en a pas : ce sont les mains de qui y travaille.
    fn metier_ici(&self, pos: P3) -> Option<usize> {
        Some(at::rang(self.world.get(pos)?.0).unwrap_or(at::MAINS))
    }
    /// Le feu le plus chaud a portee de pince d'une forge (degres Celsius) : un vrai four allume, ou de la lave.
    pub(crate) fn feu_pres(&self, pos: P3) -> f64 {
        const L: i32 = 3;
        let mut chaud = 15.0f64;
        for i in 0..(2 * L + 1).pow(3) {
            let p = [pos[0] + i % 7 - L, pos[1] + i / 7 % 7 - L, pos[2] + i / 49 - L];
            let t = match self.world.get(p) {
                Some((ap::PIECE, _)) => self.braises_du_four(p),
                Some((blocks::LAVA, _)) => 1100.0,
                _ => continue,
            };
            chaud = chaud.max(t);
        }
        chaud
    }
    fn etat_machine(&self, pos: P3) -> Option<EtatMachine> {
        let k = self.metier_ici(pos)?;
        let feu = if at::MACHINES[k].bloc == blocks::KAJIBA { self.feu_pres(pos) as f32 } else { 0.0 };
        let travail = self.world.science.travaux.get(&pos).map(|t| (at::connu(t.cle).map_or(String::new(), |o| o.nom.clone()), t.fait, t.faut, t.n));
        Some(EtatMachine { pos, quoi: k as u8, feu, chassis: self.chassis(pos), watts: self.world.science.watts(pos) as f32, vite: self.world.science.de.get(&pos).and_then(|k| self.world.science.chantiers.get(k)).map_or(1.0, |c| c.vite as f32), travail })
    }
    /// Un clic sur une machine : son bureau s'ouvre.
    pub(crate) fn ouvrir_machine(&mut self, id: u32, pos: P3) {
        let Some(e) = self.etat_machine(pos) else { return };
        self.postes.insert(id, pos);
        self.stat(id, shared::kiroku::CRAFTING_TABLE, 1);
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Machine(e));
            c.send(ServerMsg::Atelier { pos });
        }
        self.dire_autour(id, pos, true);
    }

    pub(crate) fn ouvrage_msg(&mut self, id: u32, pos: P3, ordre: Ordre) {
        if ordre == Ordre::Quitter {
            self.postes.remove(&id);
            return;
        }
        let Some(k) = self.metier_ici(pos) else { return };
        if !self.in_reach(id, pos) || self.clients.get(&id).is_none_or(|c| c.dead) {
            return;
        }
        if ordre == Ordre::Ouvrir {
            self.ouvrir_machine(id, pos);
            return;
        }
        match ordre {
            Ordre::Fabriquer { ouvrage, n } => {
                if let Err(e) = self.fabriquer(id, pos, k, &ouvrage, n.clamp(1, 64)) {
                    self.info(id, &e);
                }
            }
            Ordre::Arreter => {
                if let Some(t) = self.world.science.travaux.remove(&pos) {
                    self.regler_machine(pos, false);
                    t.paye.into_iter().for_each(|s| self.donner(id, s));
                }
            }
            Ordre::Finir { prend, sort } => {
                let fait = self.clients.get_mut(&id).and_then(|c| {
                    c.inv_dirty = true;
                    let l = shared::finitions::faire(&mut c.inv, &prend, sort)?;
                    Some((l, c.name.clone()))
                });
                for st in fait.into_iter().flat_map(|(l, qui)| l.into_iter().map(move |s| (s, qui.clone()))).map(|(s, qui)| horlogerie::signer(&mut self.names, &qui, s)).collect::<Vec<_>>() {
                    if st.id == shared::haniwa::HANIWA as items::Id && shared::haniwa::sides(st.art).iter().all(|k| k.is_some()) {
                        self.emaki_event(id, shared::emaki::ev::DECORATED_POT_SHERDS);
                    }
                    self.compter_fait(id, &st);
                    self.donner(id, st);
                    self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                }
            }
            Ordre::Quitter | Ordre::Ouvrir => {}
        }
        if let (Some(e), Some(c)) = (self.etat_machine(pos), self.clients.get(&id)) {
            c.send(ServerMsg::Machine(e));
        }
        self.dire_autour(id, pos, true);
    }
    fn donner(&mut self, id: u32, s: Stack) {
        match s.id {
            ap::LOT => self.donner_lot(id, s),
            ap::CHUTE => self.donner_chute(id, s),
            _ => self.give(id, s),
        }
    }
    /// Une chute rejoint celle de la meme matiere ; assez de chutes refont un objet entier.
    pub(crate) fn donner_chute(&mut self, id: u32, s: Stack) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        for k in 0..c.inv.len() {
            let Some((reste, entiers)) = c.inv[k].and_then(|a| sortes::reunir(&a, &s)) else { continue };
            c.inv[k] = reste;
            c.inv_dirty = true;
            if let Some(e) = entiers {
                self.give(id, e);
            }
            return;
        }
        self.give(id, s);
    }

    /// Dit ce qui manque : des kilos, des puces.
    fn manques(l: &[(Sorte, f64)], puces: &[Composant]) -> String {
        let l: Vec<String> = l.iter().map(|(m, kg)| format!("{} {}", lots::kilos(*kg), m.nom())).chain(puces.iter().map(|p| format!("{} × {}", p.n, p.nom()))).collect();
        dit("Il manque : {}", &[&l.join(", ")])
    }

    fn fabriquer(&mut self, id: u32, pos: P3, k: usize, ouvrage: &[u8], n: u8) -> Result<(), String> {
        let m = &at::MACHINES[k];
        let mut o = Ouvrage::lire(ouvrage).ok_or_else(|| dit("Ce plan ne se lit pas.", &[]))?;
        o.nom = propre(&o.nom, 40);
        o.ranger();
        m.sait(&o).map_err(|(r, _)| dit(r.dit(), &[]))?;
        if self.game.on(shared::gamerules::LIMITED_CRAFTING) && shared::modeles::reconnaitre(&o).is_none() {
            return Err(dit("Ici, on ne fabrique que ce dont la bibliothèque a le schéma.", &[]));
        }
        if self.world.science.travaux.contains_key(&pos) {
            return Err(dit("Cette machine travaille déjà.", &[]));
        }
        let chassis = self.chassis(pos);
        if chassis < m.chassis as u16 {
            return Err(dit("Il lui faut {} châssis de machine contre elle : elle en a {}.", &[&m.chassis.to_string(), &chassis.to_string()]));
        }
        if self.ouvrages.len() >= 4096 {
            return Err(dit("Ce monde a trop de plans.", &[]));
        }
        if m.bloc == blocks::KAJIBA && at::au_feu(&o) && self.clients.get(&id).is_some_and(|c| c.mode != shared::rules::CREATIVE) {
            let t = self.feu_pres(pos);
            if t < at::FORGEABLE {
                return Err(dit("Le fer se bat au jaune : il faut un four à {} °C au moins tout près. Le plus chaud est à {} °C.", &[&format!("{:.0}", at::FORGEABLE), &format!("{t:.0}")]));
            }
        }
        // Chaque module doit tenir debout : une puce qui se grave, des fils qui vont quelque part.
        for (_, p) in o.modules().into_iter().filter(|m| m.1.gravure.is_some()) {
            Analyse::de(&p)?;
        }
        let c = self.clients.get(&id).ok_or_else(String::new)?;
        let creatif = c.mode == shared::rules::CREATIVE;
        let mut paye = Vec::new();
        let mut chutes = Vec::new();
        if !creatif {
            // Ce qu'il porte, et tout ce qui est a sa portee : les tas, les coffres, les charrettes.
            let sources = self.a_portee(id, pos);
            let avant: Vec<Slot> = sources.iter().map(|s| Some(s.1)).collect();
            let mut tout = avant.clone();
            let puces = at::prendre_puces(&mut tout, &m.composants(&o), n as u32);
            let cout = sortes::payer(&mut tout, at::cout(&o, n as u32));
            match (cout, puces) {
                (Ok(x), Ok(())) => chutes = x,
                (a, b) => return Err(Self::manques(&a.err().unwrap_or_default(), &b.err().unwrap_or_default())),
            }
            // Ce qui est parti, case par case.
            for ((d_ou, _), (a, b)) in sources.iter().zip(avant.iter().zip(&tout)).filter(|x| x.1.0 != x.1.1) {
                self.laisser_la(id, *d_ou, *b);
                let Some(a) = a else { continue };
                if a.id == ap::LOT {
                    paye.extend(lots::objet(lots::cle_de(a.art), lots::masse(a.art) - b.map_or(0.0, |b| lots::masse(b.art))));
                } else if let Some((quoi, kg)) = sortes::chute(a) {
                    paye.extend(sortes::en_chute(quoi, kg - b.as_ref().and_then(sortes::chute).map_or(0.0, |b| b.1)));
                } else {
                    paye.push(Stack { n: a.n - b.map_or(0, |b| b.n), ..*a });
                }
            }
        }
        let qui = self.clients.get(&id).map_or(String::new(), |c| c.name.clone());
        chutes.into_iter().for_each(|s| self.donner(id, s));
        let faut = if creatif { 0.0 } else { m.energie_de(&o, n as u32) };
        if faut <= 0.0 || m.watts <= 0.0 {
            // A la main, ou d'un geste de createur.
            for st in self.ouvrage_fait(o, n, &qui) {
                self.compter_fait(id, &st);
                self.give(id, st);
            }
            self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
            return Ok(());
        }
        let cle = self.retenir_ouvrage(o);
        self.world.science.travaux.insert(pos, Travail { qui, cle, n, fait: 0.0, faut, paye });
        self.regler_machine(pos, true);
        Ok(())
    }
    /// Ce que l'on vient de faire se compte : le carnet, et les emaki qui l'attendent.
    fn compter_fait(&mut self, id: u32, st: &Stack) {
        if let Some(c) = self.clients.get_mut(&id) {
            c.kiroku.item(st.id, shared::kiroku::CRAFTED, st.n as u32);
        }
    }
    /// Le plan d'un four que le jeu connait : un kamado, un gril.
    pub(crate) fn plan_du_four(b: items::Id) -> Option<sc::Plan> {
        shared::ro::plan_du_four(b).cloned()
    }
    /// Ce que donne un ouvrage fini. S'il est exactement celui d'un objet du jeu, c'est cet objet ; si c'est une arme ou un outil a sa
    /// facon, il sert comme les autres, avec son dessin. Une seule piece d'un metre se pose et se tourne comme un bloc.
    pub(crate) fn ouvrage_fait(&mut self, o: Ouvrage, n: u8, qui: &str) -> Vec<Stack> {
        if let Some(m) = shared::modeles::reconnaitre(&o) {
            if let Some(p) = Self::plan_du_four(m.id) {
                if self.connaitre(&p) {
                    self.save_plans();
                    self.tell_plans();
                    return vec![sc::objet(sc::cle(&p), n)];
                }
            }
            let (mut reste, plein) = (m.n as u32 * n as u32, items::max_stack(m.id).max(1) as u32);
            let mut l = Vec::new();
            while reste > 0 {
                let k = reste.min(plein);
                l.push(horlogerie::signer(&mut self.names, qui, Stack::new(m.id, k as u8)));
                reste -= k;
            }
            return l;
        }
        if o.pas < sc::plan::PAS {
            if let Some(u) = shared::outils::usage(&o) {
                let st = Stack { art: self.retenir_ouvrage(o), ..Stack::new(u.id(), 1) };
                return vec![st; n as usize];
            }
        }
        vec![self.ouvrage_brut(o, n)]
    }
    fn ouvrage_brut(&mut self, o: Ouvrage, n: u8) -> Stack {
        if o.pas == sc::plan::PAS {
            if let [(_, p)] = &o.modules()[..] {
                if self.connaitre(p) {
                    self.save_plans();
                    self.tell_plans();
                    return sc::objet(sc::cle(p), n);
                }
            }
        }
        at::objet(self.retenir_ouvrage(o), n)
    }
    /// Elle prend du courant, ou n'en prend plus.
    fn regler_machine(&mut self, pos: P3, travaille: bool) {
        if let Some((b, m)) = self.world.get(pos) {
            self.world.set(pos, b, if travaille { m | at::TRAVAILLE } else { m & !at::TRAVAILLE });
            self.world.science.sales.push(pos);
        }
    }

    /// Chaque battement : ce qui est fini sort ; ceux qui regardent une machine le savent. (Son travail avance dans `tick_science`.)
    pub(crate) fn tick_machines(&mut self) {
        let mut finis = Vec::new();
        let mut perdus = Vec::new();
        for (p, t) in &self.world.science.travaux {
            match self.world.get(*p) {
                // Une machine que personne n'approche s'arrete, comme le reste de son pays.
                None => {}
                Some((b, _)) if at::machine(b).is_none() => perdus.push(*p),
                _ if t.fait >= t.faut => finis.push(*p),
                _ => {}
            }
        }
        for p in perdus {
            // La machine est cassee : la matiere tombe.
            if let Some(t) = self.world.science.travaux.remove(&p) {
                t.paye.into_iter().for_each(|s| self.spawn_drop(Vec3::from(p.map(|x| x as f64 + 0.5)), Vec3::ZERO, s, 0.5));
            }
        }
        for p in finis {
            let Some(t) = self.world.science.travaux.remove(&p) else { continue };
            self.regler_machine(p, false);
            let Some(o) = at::connu(t.cle) else { continue };
            let nom = o.nom.clone();
            let qui = self.clients.iter().find(|c| c.1.name == t.qui).map(|c| *c.0);
            for st in self.ouvrage_fait((*o).clone(), t.n, &t.qui) {
                if let Some(id) = qui {
                    self.compter_fait(id, &st);
                }
                self.spawn_drop(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 1.2, p[2] as f64 + 0.5), Vec3::Y * 2.0, st, 0.3);
            }
            self.sound(p, shared::proto::sound::LEVER, 1);
            if let Some(id) = qui {
                self.info(id, &dit("{} : c'est fini.", &[&nom]));
            }
        }
        if self.tick % 10 == 3 {
            // Une forge refroidit, un chassis se retire : ceux qui y sont le voient.
            self.postes.retain(|id, _| self.clients.get(id).is_some_and(|c| c.ready && !c.dead));
            for (id, p) in &self.postes {
                let c = &self.clients[id];
                if c.dim == self.dim {
                    if let Some(e) = self.etat_machine(*p) {
                        c.send(ServerMsg::Machine(e));
                    }
                    self.dire_autour(*id, *p, true);
                }
            }
        }
    }
    pub(crate) fn save_machines(&self) {
        let Some(dir) = &self.world.dir else { return };
        let f = dir.join(TRAVAUX);
        if self.world.science.travaux.is_empty() && !f.exists() {
            return;
        }
        if let Ok(b) = bincode::serialize(&self.world.science.travaux) {
            disque::ecrire_en_gardant_plus_tard(f, b);
        }
    }
    pub(crate) fn load_machines(&mut self) {
        let lu: Option<BTreeMap<P3, Travail>> = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(TRAVAUX))).and_then(|b| bincode::deserialize(&b).ok());
        // Un travail lance avant ce premier battement reste.
        for (p, t) in lu.unwrap_or_default() {
            self.world.science.travaux.entry(p).or_insert(t);
        }
    }

    // ---------------------------------------------------------------- la pose

    /// Un clic avec un ouvrage a la main : il se pose, a sa vraie taille, tourne vers qui le pose.
    pub(crate) fn ouvrage_use(&mut self, id: u32, target: Option<(P3, P3)>) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == ap::OUVRAGE) else { return false };
        let (Some((pos, place)), Some(o)) = (target, at::connu(st.art)) else { return true };
        if !self.in_reach(id, pos) || !shared::rules::builds(c.mode) {
            return true;
        }
        let look = [c.yaw.sin() * c.pitch.cos(), 0.0, c.yaw.cos() * c.pitch.cos()];
        let quart = shared::signal::index4(look);
        // Son devant (le sud de son terrain) regarde le joueur.
        let d = shared::signal::DIRS4[quart as usize];
        let tour = (0..4).find(|k| geometrie::tourne_i(&geometrie::tour(*k), [0, 0, -1]) == d).unwrap_or(0);
        let hit = c.hit;
        let creatif = c.mode == shared::rules::CREATIVE;
        let pose = if o.pas >= sc::plan::PAS { self.poser_en_blocs(&o, place, tour) } else { self.poser_objet(&o, sc::cle_de(st.art), std::array::from_fn(|k| pos[k] as f64 + hit[k]), place, tour) };
        match pose {
            Ok(()) => {
                if !creatif {
                    if let Some(c) = self.clients.get_mut(&id) {
                        let s = c.sel;
                        c.inv[s] = (st.n > 1).then(|| Stack { n: st.n - 1, ..st });
                        c.inv_dirty = true;
                    }
                }
                self.sound(place, shared::proto::sound::BLOC, shared::proto::sound::BLOC_BALANCE);
            }
            Err(e) => self.info(id, &e),
        }
        true
    }
    /// De gros cubes : ses modules deviennent des blocs du monde, le milieu de son devant sur la case visee.
    pub(crate) fn poser_en_blocs(&mut self, o: &Ouvrage, place: P3, tour: u8) -> Result<(), String> {
        let l = o.en_blocs().map_err(|e| dit(e, &[]))?;
        if l.len() > ENTREPRENEUR {
            return Err(dit("C'est trop grand pour se poser d'un coup.", &[]));
        }
        let t = geometrie::tour(tour);
        let l: Vec<(P3, sc::Plan)> = l.into_iter().map(|(p, x)| (geometrie::tourne_i(&t, p), x)).collect();
        let borne = |k: usize, f: fn(i32, i32) -> i32| l.iter().map(|x| x.0[k]).reduce(f).unwrap_or(0);
        let (a, b): (P3, P3) = (std::array::from_fn(|k| borne(k, i32::min)), std::array::from_fn(|k| borne(k, i32::max)));
        // Le bord de l'ouvrage le plus proche du joueur vient sur la case : il grandit loin de lui.
        let vers = geometrie::tourne_i(&t, [0, 0, -1]);
        let coin: P3 = std::array::from_fn(|k| place[k] - match (k, vers[k]) { (1, _) => a[1], (_, 1) => a[k], (_, -1) => b[k], _ => (a[k] + b[k]).div_euclid(2) });
        for (p, _) in &l {
            let q = add(coin, *p);
            if !self.world.get(q).is_some_and(|b| items::replaceable(b.0)) {
                return Err(dit("Il n'y a pas la place : il lui faut {} blocs sur {}, et {} de haut.", &[&(b[0] - a[0] + 1).to_string(), &(b[2] - a[2] + 1).to_string(), &(b[1] - a[1] + 1).to_string()]));
            }
        }
        // Tout doit s'analyser avant que rien ne se pose.
        for (_, p) in &l {
            if !self.connaitre(p) {
                Analyse::de(p)?;
                return Err(dit("Ce monde a trop de plans.", &[]));
            }
        }
        self.save_plans();
        self.dire_tous_les_plans();
        for (p, plan) in &l {
            let q = add(coin, *p);
            self.world.set(q, ap::PIECE, sc::meta(plan));
            self.world.set_art(q, sc::parure(sc::cle(plan), tour));
            self.world.science.sales.push(q);
        }
        Ok(())
    }
    /// Des cubes fins : un objet libre, a sa vraie taille, pose sur ce que l'on vise.
    pub(crate) fn poser_objet(&mut self, o: &Ouvrage, cle: u64, au: V3, place: P3, tour: u8) -> Result<(), String> {
        let (a, b) = o.bornes().ok_or_else(|| dit("Il n'y a rien à fabriquer.", &[]))?;
        let cote = o.pas as f64 * 1e-9;
        let t: V3 = std::array::from_fn(|k| (b[k] - a[k] + 1) as f64 * cote);
        if t.iter().fold(0.0f64, |m, x| m.max(*x)) < PETIT {
            return Err(dit("C'est trop petit pour se poser seul : monte-le dans un ouvrage, à l'atelier de montage.", &[]));
        }
        if !self.world.get(place).is_some_and(|b| items::replaceable(b.0)) {
            return Err(dit("Il n'y a pas la place de le reposer ici.", &[]));
        }
        let mut m = Machine::default();
        m.a_part = true;
        let mut arts = BTreeMap::new();
        for (p, plan) in o.modules() {
            if !self.connaitre(&plan) {
                Analyse::de(&plan)?;
                return Err(dit("Ce monde a trop de plans.", &[]));
            }
            let k = sc::cle(&plan);
            arts.insert(p, sc::parure(k, 0));
            m.pieces.insert(p, sc::Posee::neuve(self.plans[&k].clone(), 0, 288.0));
        }
        self.save_plans();
        self.dire_tous_les_plans();
        // Le milieu de son dessous, la ou l'on vise ; un cheveu au-dessus, pour qu'il se pose de lui-meme.
        let r = geometrie::tour(tour).map(|l| l.map(|x| x as f64));
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let q = [[1.0, 0.0, 0.0, 0.0], [s, 0.0, s, 0.0], [0.0, 0.0, 1.0, 0.0], [s, 0.0, -s, 0.0]].into_iter().min_by(|x, y| {
            let loin = |q: &[f64; 4]| { let m = matrice(*q); (0..9).map(|k| (m[k / 3][k % 3] - r[k / 3][k % 3]).abs()).sum::<f64>() };
            loin(x).total_cmp(&loin(y))
        }).unwrap();
        let dessous: V3 = [(a[0] + b[0] + 1) as f64 / 2.0 * cote, a[1] as f64 * cote, (a[2] + b[2] + 1) as f64 / 2.0 * cote];
        // Contre un mur, il recule de sa demi-largeur.
        let large = par(&r, t).map(f64::abs);
        let mut au = au;
        for k in 0..3 {
            let (x, y) = (place[k] as f64, place[k] as f64 + 1.0);
            au[k] = if k == 1 { au[1].max(x) } else if large[k] < 1.0 { au[k].clamp(x + large[k] / 2.0, y - large[k] / 2.0) } else { au[k] };
        }
        if au[1] - (place[1] as f64) > 0.95 {
            au[1] = place[1] as f64;
        }
        au[1] += 0.02 * t[1].min(0.5) + 0.002;
        let e = Engin::neuf(m, BTreeMap::new(), None, moins(au, par(&r, dessous)), q);
        self.nouvel_engin(e, arts, Some(cle));
        Ok(())
    }
    /// Un ouvrage fin que l'on frappe de la main se reprend.
    pub(crate) fn reprendre_ouvrage(&mut self, id: u32, k: usize) {
        let v = &self.world.science.engins[k];
        let masse = v.engin.vie.masses.iter().map(|m| m.masse).sum::<f64>();
        let creatif = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
        if masse > LOURD && !creatif && self.clients.get(&id).is_none_or(|c| c.held() != Some(ap::CLE_MECANICIEN)) {
            return self.info(id, &dit("Il pèse {} : il faut une clé pour le démonter.", &[&lots::kilos(masse)]));
        }
        let intact = v.ouvrage.and_then(at::connu).filter(|o| o.modules().len() == v.engin.machine.pieces.len() && v.engin.machine.pieces.values().all(|x| !x.casse.contains(&true) && x.reste.iter().all(|r| *r > 0.9)));
        let cle = v.ouvrage.unwrap_or(0);
        let mut miettes: BTreeMap<u8, f64> = BTreeMap::new();
        if intact.is_none() {
            // Casse, il ne rend que la matiere de ses morceaux entiers.
            for x in v.engin.machine.pieces.values() {
                for (j, m) in x.analyse.morceaux.iter().enumerate().filter(|m| !x.casse[m.0]) {
                    *miettes.entry(m.corps.matiere).or_default() += m.volume * m.corps.m().densite * x.reste[j];
                }
            }
        }
        self.retirer_engin(k);
        if intact.is_some() {
            if !creatif {
                self.give(id, at::objet(cle, 1));
            }
            return;
        }
        if !creatif {
            for (m, kg) in miettes {
                sc::morceaux(m, kg).into_iter().for_each(|s| self.donner(id, s));
            }
        }
        self.info(id, &dit("Il était cassé : tu n'en reprends que la matière.", &[]));
    }
}

#[cfg(test)]
#[path = "ateliers_essais.rs"]
pub(crate) mod essais;
