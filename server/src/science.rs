//! Le vrai courant dans le monde. Chaque circuit charge est un « chantier » : une machine du noyau scientifique
//! (`shared::science`), batie des blocs et des pieces qui se touchent. Rien ici ne decide de ce que fait une piece : on donne au
//! noyau les plans, l'air, l'eau et les murs, et on montre ce qu'il calcule.
use super::*;
use serde::{Deserialize, Serialize};
use shared::apport as ap;
use shared::lots;
use shared::proto::{PieceVue, TasVu};
use shared::science::chimie::{self, Charge};
use shared::science::fluides::{Contenu, Refus};
use shared::science::{self as sc, geometrie, substances, Analyse, Bloc, Evenement, Machine, Milieu, Plan, Role};
use shared::signal::{add, DIRS4, DIRS6};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Les plans des joueurs, a cote du monde ; l'etat des pieces, dans le dossier de chaque monde.
const PLANS: &str = "plans.bin";
const ETATS: &str = "science.bin";
/// Ce que tiennent leurs creux, et ou en sont leurs coulisseaux (a part : `science.bin` garde sa forme). Avant la chimie, il n'y
/// avait que de l'air et de l'eau.
const CREUX: &str = "creux.bin";
/// Les tensions de leurs prises : la memoire des bascules et des condensateurs.
const TENSIONS: &str = "tensions.bin";
/// Ce que savent leurs puces : registres et memoires.
const PUCES: &str = "puces.bin";
const CREUX_VIEUX: &str = "fluides.bin";
/// Les compositions des lots, a cote du monde.
const LOTS: &str = "lots.bin";
/// L'eau d'un seau, ou d'un bloc d'eau (kg).
const SEAU: f64 = 10.0;
/// Un battement de circuit, en secondes.
const PAS: f64 = 0.1;
/// Ce qu'une main jette dans un four, ou en sort, d'un seul geste (kg).
const PANIER: f64 = 5.0;
/// Le temps que les fours et les bains de ce monde, qui vont a l'heure du soleil, prennent au plus a chaque battement (ms).
const BUDGET: f64 = 20.0;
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
impl Etat {
    /// (Un engin garde ses creux a part.)
    pub(crate) fn oublier(&mut self) {
        self.reprise = None;
    }
    pub(crate) fn art(&self) -> u64 {
        self.art
    }
    pub(crate) fn elan(&self) -> (f64, f64) {
        (self.angle as f64, self.vitesse as f64)
    }
    /// Remet une piece neuve dans cet etat.
    pub(crate) fn rendre(&self, x: &mut sc::Posee) {
        if self.casse.len() == x.casse.len() {
            x.temperature = self.temperature.iter().map(|t| *t as f64).collect();
            x.reste = self.reste.iter().map(|t| *t as f64).collect();
            x.casse.clone_from(&self.casse);
        }
    }
}

/// Un tas a garder : ses substances (kg), son energie (J), la part qui brule, ses metaux allies ou non, ce qui a coule d'un bloc.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct TasGarde {
    kg: Vec<(u8, f64)>,
    u: f64,
    braise: f64,
    allie: bool,
    bloc: f64,
}
impl TasGarde {
    fn de(c: &Charge) -> TasGarde {
        TasGarde { kg: c.present().map(|(k, x)| (k as u8, x)).collect(), u: c.u, braise: c.braise, allie: c.allie, bloc: c.bloc }
    }
    fn rendre(self) -> Charge {
        let mut c = Charge { u: self.u, braise: self.braise, allie: self.allie, bloc: self.bloc, ..Charge::default() };
        for (k, x) in self.kg {
            if let Some(v) = c.kg.get_mut(k as usize) {
                *v = x;
            }
        }
        c.temperer();
        c
    }
}
/// Un creux garde : sa case, ses gaz, son eau (kg), leur energie (J), son tas.
pub(crate) type CreuxGarde = (u16, Vec<(u8, f64)>, f64, f64, Option<TasGarde>);
/// Une ligne de `creux.bin` : la piece ; ses creux ; chaque coulisseau (son morceau, sa place en m, sa vitesse en m/s) ; ce que le
/// courant a depose sur ses morceaux.
pub(crate) type Creux = (P3, Vec<CreuxGarde>, Vec<(u16, f64, f64)>, Vec<(u16, TasGarde)>);
/// Celles de `fluides.bin` : la case, l'air, l'eau, l'energie.
type CreuxVieux = (P3, Vec<(u16, f64, f64, f64)>, Vec<(u16, f64, f64)>);

pub(crate) fn garder_creux(p: P3, r: sc::Reprise) -> Creux {
    let contenus = r.contenus.iter().map(|c| (c.case, c.gaz.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(k, x)| (k as u8, *x)).collect(), c.eau, c.u, c.charge.as_ref().map(TasGarde::de))).collect();
    (p, contenus, r.glisses, r.depots.iter().map(|(m, c)| (*m, TasGarde::de(c))).collect())
}
pub(crate) fn rendre_creux((p, contenus, glisses, depots): Creux) -> (P3, sc::Reprise) {
    let contenus = contenus.into_iter().map(|(case, g, eau, u, tas)| {
        let mut gaz = [0.0; substances::NG];
        g.into_iter().for_each(|(k, x)| if let Some(v) = gaz.get_mut(k as usize) { *v = x });
        Contenu { case, gaz, eau, u, charge: tas.map(TasGarde::rendre) }
    }).collect();
    (p, sc::Reprise { contenus, glisses, depots: depots.into_iter().map(|(m, c)| (m, c.rendre())).collect(), tensions: Vec::new(), puces: Vec::new() })
}

/// Une ligne de `puces.bin` : la piece ; de chacune de ses puces, les registres, et chaque memoire, serree, avec son nombre de mots.
pub(crate) type PucesGardees = (P3, Vec<(Vec<u64>, Vec<(u32, Vec<u8>)>)>);
pub(crate) type Souvenir = sc::informatique::moteur::Souvenir;

pub(crate) fn garder_puces(p: P3, l: &[Souvenir]) -> PucesGardees {
    let serre = |m: &Vec<u64>| (m.len() as u32, sc::informatique::paquet::serrer(&m.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()));
    (p, l.iter().map(|s| (s.registres.clone(), s.memoires.iter().map(serre).collect())).collect())
}
pub(crate) fn rendre_puces((p, l): PucesGardees) -> (P3, Vec<Souvenir>) {
    let mots = |(n, o): (u32, Vec<u8>)| {
        // Une memoire abimee se perd, comme une vraie.
        let b = sc::informatique::paquet::deplier(&o, (n as usize).min(1 << 20) * 8).unwrap_or_default();
        b.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()
    };
    (p, l.into_iter().map(|(registres, m)| Souvenir { registres, memoires: m.into_iter().map(mots).collect() }).collect())
}

/// La peau d'un ecran : un nombre qui change avec lui. Vide, il est eteint.
fn peau(mots: &[u64]) -> u64 {
    mots.iter().fold(0xCBF2_9CE4_8422_2325, |h, x| (h ^ x).wrapping_mul(0x100_0000_01B3).rotate_left(29))
}

pub struct Chantier {
    pub m: Machine,
    /// Ce qu'etait chaque bloc a la derniere lecture.
    roles: BTreeMap<P3, Role>,
    pub(crate) arts: BTreeMap<P3, u64>,
    milieux: HashMap<P3, Milieu>,
    /// La pression de l'air de ce chantier (Pa) : la meme partout, puisque le noyau ne pese pas l'air des tuyaux.
    pression: f64,
    dernier: u64,
    /// Combien de fois plus vite que le monde va son horloge, et ce que lui coute une de ses secondes (ms).
    pub vite: f64,
    pub(crate) cout: f64,
}

pub struct Science {
    pub chantiers: BTreeMap<u32, Chantier>,
    /// Le chantier de chaque case.
    pub de: HashMap<P3, u32>,
    suivant: u32,
    /// Les cases changees depuis le dernier battement.
    pub sales: Vec<P3>,
    /// Les mecanismes qui ont assez de courant pour jouer.
    pub sous_tension: HashSet<P3>,
    pub(crate) etats: HashMap<P3, Etat>,
    /// Les engins de ce monde, et ses courroies : d'une poulie a l'autre, croisee ou non (voir `engins`). Le premier bout que
    /// chacun a deja touche.
    pub(crate) engins: Vec<super::engins::Vehicule>,
    pub(crate) courroies: Vec<(P3, P3, bool)>,
    pub(crate) courroies_dites: bool,
    pub(crate) bouts: HashMap<u32, P3>,
    /// L'eau que les pieces ont deversee dans chaque bloc d'air (kg) : a un metre cube, elle devient un bloc d'eau.
    verse: HashMap<P3, f64>,
    /// Ce qui a coule d'un four ou s'en est echappe, bloc par bloc, et quand il en est tombe pour la derniere fois : cela se
    /// ramasse une fois fige.
    coulees: HashMap<P3, (Charge, u64)>,
    /// Le temps de calcul des fours a chaque battement (ms).
    pub budget: f64,
    /// Ce que fabriquent les machines des ateliers (voir `ateliers`).
    pub(crate) travaux: BTreeMap<P3, super::ateliers::Travail>,
    /// Ce qui cuit dans les fours (voir `cuisson`).
    pub(crate) mets: BTreeMap<P3, Vec<super::cuisson::Met>>,
    /// Ou en sont les machines : leur feu, leur manivelle (voir `fours`).
    pub(crate) marches: BTreeMap<P3, super::fours::Marche>,
    pub(crate) radio: super::radio::Radio,
    /// Ce que chaque joueur voit de chaque ecran (sa `peau`), et qui a les mains sur quel clavier.
    ecrans: HashMap<(u32, P3), u64>,
    mains: HashMap<u32, P3>,
    pub(crate) lu: bool,
}

impl Default for Science {
    fn default() -> Science {
        Science { chantiers: BTreeMap::new(), de: HashMap::new(), suivant: 0, sales: Vec::new(), sous_tension: HashSet::new(), etats: HashMap::new(), engins: Vec::new(), courroies: Vec::new(), courroies_dites: true, bouts: HashMap::new(), verse: HashMap::new(), coulees: HashMap::new(), budget: BUDGET, mets: BTreeMap::new(), marches: BTreeMap::new(), travaux: BTreeMap::new(), radio: Default::default(), ecrans: HashMap::new(), mains: HashMap::new(), lu: false }
    }
}

impl Science {
    /// Ce que recoit le mecanisme pose en `p` (W).
    pub fn watts(&self, p: P3) -> f64 {
        let Some(ch) = self.de.get(&p).and_then(|k| self.chantiers.get(k)) else { return 0.0 };
        ch.m.blocs.get(&p).or_else(|| ch.m.blocs.values().find(|b| matches!(&b.role, Role::Recepteur { lieux, .. } if lieux.contains(&p)))).map_or(0.0, |b| b.puissance)
    }
    /// Un bloc a change en `p` : un circuit, ou un mur pres d'une piece qui tourne.
    pub fn change(&mut self, p: P3, avant: blocks::B, apres: blocks::B) {
        if sc::electrique(avant) || sc::electrique(apres) || (!self.de.is_empty() && DIRS6.iter().any(|d| self.de.contains_key(&add(p, *d)))) {
            self.sales.push(p);
        }
    }
}

/// Une machine, d'un circuit ou d'un engin, et la case qu'on y vise.
#[derive(Clone, Copy)]
pub(crate) struct Tenue<'a> {
    pub m: &'a Machine,
    pub pression: f64,
    pub vite: f64,
    pub p: P3,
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
    fn terre(&self, p: P3) -> Option<f64> {
        super::radio::sol(self.srv.world.get(p)?.0)
    }
}

/// Les plans gardes dans la sauvegarde, et les modeles.
pub(crate) fn load(dir: &Option<PathBuf>) -> BTreeMap<u64, Arc<Analyse>> {
    if let Some(d) = dir {
        Server::load_facons(d);
    }
    let lus: Vec<Vec<u8>> = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(PLANS))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
    let connus: Vec<(u64, lots::Compo)> = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(LOTS))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
    lots::recevoir(connus);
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

    pub(crate) fn save_lots(&self) {
        let Some(dir) = &self.save_dir else { return };
        let list: Vec<(u64, lots::Compo)> = lots::toutes().into_iter().map(|(k, c)| (k, (*c).clone())).collect();
        if let Ok(body) = bincode::serialize(&list) {
            disque::ecrire_en_gardant_plus_tard(dir.join(LOTS), body);
        }
    }
    /// De quoi sont faits les lots que chaque joueur ne connait pas encore.
    pub(crate) fn tell_lots(&mut self) {
        let n = lots::combien();
        for c in self.clients.values_mut().filter(|c| c.ready && c.lots_connus.len() != n) {
            let list: Vec<(u64, lots::Compo)> = lots::toutes().into_iter().filter(|(k, _)| c.lots_connus.insert(*k)).take(256).map(|(k, c)| (k, (*c).clone())).collect();
            if !list.is_empty() {
                c.send(ServerMsg::Lots { list });
            }
        }
    }

    /// Chaque seconde, les plans nouveaux partent vers les clients qui ne les ont pas.
    pub(crate) fn tell_plans(&mut self) {
        let modeles: HashSet<u64> = sc::modeles().iter().map(|m| m.0).collect();
        let plans = &self.plans;
        for c in self.clients.values_mut().filter(|c| c.ready && c.plans_connus.len() + modeles.len() != plans.len()) {
            // Une puce porte son texte, jusqu'a soixante-dix kilo-octets : le message reste loin de sa taille permise.
            let (mut neufs, mut cles, mut octets) = (Vec::new(), Vec::new(), 0);
            for (k, a) in plans.iter().filter(|(k, _)| !modeles.contains(k) && !c.plans_connus.contains(k)).take(64) {
                cles.push(*k);
                let o = a.plan.ecrire();
                octets += o.len();
                neufs.push(o);
                if octets > 1 << 20 {
                    break;
                }
            }
            c.plans_connus.extend(cles);
            if !neufs.is_empty() {
                c.send(ServerMsg::Plans { list: neufs });
            }
        }
    }

    /// Une piece faite a l'etabli, comme le fait `ouvrage_msg`.
    #[cfg(test)]
    pub(crate) fn atelier_msg(&mut self, id: u32, pos: P3, plan: &[u8], n: u8) {
        let o = Plan::lire(plan).map_or_else(Vec::new, |p| sc::ouvrage::Ouvrage::de_plan(&p).ecrire());
        // Il s'approche, et revient.
        let ici = std::mem::replace(&mut self.clients.get_mut(&id).unwrap().pos, [pos[0] as f64 + 0.5, pos[1] as f64 + 1.0, pos[2] as f64 + 0.5]);
        self.ouvrage_msg(id, pos, shared::ateliers::Ordre::Fabriquer { ouvrage: o, n });
        self.clients.get_mut(&id).unwrap().pos = ici;
    }

    /// La machine qui tient cette case : d'un circuit, ou d'un engin.
    /// Qui demonte a la main une piece sous tension prend le courant. La peau seche oppose 3 250 ohms a 25 volts, 1 850 a 100,
    /// 1 000 au-dela de mille ; mouillee, bien moins aux basses tensions (CEI 60479-1). Sous cinq milliemes d'ampere, il ne sent qu'un picotement ; a trente, le coeur s'arrete s'il ne lache pas.
    /// Vrai si la secousse lui a fait lacher prise.
    pub(crate) fn electrocuter(&mut self, id: u32, pos: P3) -> bool {
        if !self.vrais_gestes() || shared::terre::fige(self.dim) {
            return false;
        }
        let Some(u) = self.tenue(pos).map(|t| {
            let v = t.m.tensions(t.p);
            let (bas, haut) = v.iter().fold((0.0f64, 0.0f64), |a, x| (a.0.min(*x), a.1.max(*x)));
            haut - bas
        }) else { return false };
        let Some(c) = self.clients.get(&id) else { return false };
        let cases = [0.2, 1.4].map(|y| [c.pos[0].floor() as i32, (c.pos[1] + y).floor() as i32, c.pos[2].floor() as i32]);
        let mouille = cases.iter().any(|p| self.world.water(*p)) || self.rain_near(cases[1]);
        if u < 1.0 {
            return false;
        }
        let i = u / (1000.0 + if mouille { 900.0 } else { 2250.0 } * (25.0 / u).powf(0.7));
        if i < 0.005 {
            return false;
        }
        let dit = shared::usa::dits::dit;
        self.info(id, &dit("Le courant te secoue : {} V. Coupe d'abord l'alimentation.", &[&nombre(u)]));
        // Dix milliemes font mal, trente tuent une fois sur deux, cent tuent.
        let mal = if i < 0.01 { 1.0 } else { (i / 0.03 * 10.0).min(40.0) };
        self.hurt_player_as(id, mal, Vec3::ZERO, crate::blessure::Dmg::Courant);
        true
    }
    pub(crate) fn tenue(&self, pos: P3) -> Option<Tenue<'_>> {
        if let Some((id, p)) = sc::engin_de(pos) {
            let v = self.engin(id)?;
            let air = self.air_ici(v.ou().map(|x| x.floor() as i32));
            return Some(Tenue { m: &v.engin.machine, pression: air.pression, vite: 1.0, p });
        }
        let ch = self.world.science.chantiers.get(self.world.science.de.get(&pos)?)?;
        Some(Tenue { m: &ch.m, pression: ch.pression, vite: ch.vite, p: pos })
    }
    /// Le bloc de cette case, d'un engin aussi.
    fn bloc_en(&self, pos: P3) -> Option<(blocks::B, u8)> {
        match sc::engin_de(pos) {
            Some((id, p)) => self.engin(id)?.blocs.get(&p).copied(),
            None => self.world.get(pos),
        }
    }
    /// Combien il y a de lui a cette case, sur l'axe ou c'est le plus loin (m).
    pub(crate) fn loin_de_la_case(&self, c: &Client, pos: P3) -> f64 {
        let p = match sc::engin_de(pos) {
            Some((id, p)) => self.engin(id).map_or([f64::INFINITY; 3], |v| c.chez_lui(Vec3::from(v.engin.monde(p.map(|x| x as f64)))).to_array()),
            None => pos.map(|x| x as f64),
        };
        (0..3).map(|k| (c.pos[k] - p[k]).abs()).fold(0.0, f64::max)
    }
    /// Ou est cette case dans le monde.
    pub(crate) fn lieu_de(&self, pos: P3) -> P3 {
        match sc::engin_de(pos).and_then(|(id, p)| Some(self.engin(id)?.engin.monde(p.map(|x| x as f64 + 0.5)))) {
            Some(p) => p.map(|x| x.floor() as i32),
            None => pos,
        }
    }
    /// Fait quelque chose de la machine qui tient cette case.
    pub(crate) fn avec_machine<T>(&mut self, pos: P3, f: impl FnOnce(&mut Machine, P3, Milieu, &dyn sc::machine::Dehors) -> T) -> Option<T> {
        if let Some((id, p)) = sc::engin_de(pos) {
            let air = self.air_ici(self.lieu_de(pos));
            let v = self.world.science.engins.iter_mut().find(|v| v.id == id)?;
            v.engin.machine.calme = false;
            return Some(f(&mut v.engin.machine, p, air, &super::engins::Bord(air)));
        }
        self.relier_circuits();
        let k = self.world.science.de.get(&pos).copied()?;
        let mut ch = self.world.science.chantiers.remove(&k)?;
        let air = ch.milieux.get(&pos).copied().unwrap_or_default();
        let r = f(&mut ch.m, pos, air, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
        ch.m.calme = false;
        self.world.science.chantiers.insert(k, ch);
        Some(r)
    }
    /// Redit ce qu'elle fait a ceux qui la voient.
    fn redire(&self, pos: P3) {
        if let Some(k) = self.world.science.de.get(&pos) {
            self.dire_pieces(*k, true);
        }
    }

    /// L'orientation d'une piece qu'on pose : son +X part dans le sens du regard.
    pub(crate) fn tour_pose(look: [f64; 3]) -> u8 {
        let d = if look[1].abs() > 0.8 { [0, look[1].signum() as i32, 0] } else { shared::signal::DIRS4[shared::signal::index4(look) as usize] };
        (0..24).find(|k| geometrie::tourne_i(&geometrie::tour(*k), [1, 0, 0]) == d).unwrap_or(0)
    }

    /// Un clic sur une piece, la main vide : un rotor tourne d'un quart (accroupi : on le lance) ; une piece fixe tourne sur
    /// elle-meme autour de la face touchee.
    /// Un clic sur une piece : un four, une cuve s'ouvrent, et l'on y travaille ; accroupi, ou une flamme ou un seau a la main, c'est
    /// un geste.
    pub(crate) fn piece_use(&mut self, id: u32, pos: P3, normal: P3) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (accroupi, geste) = (c.sneaking, c.held().is_some_and(|s| instrument(s) || shared::postes::donne_du_feu(s) || [ap::CLE_MECANICIEN, ap::COURROIE, items::WATER_BUCKET].contains(&s)));
        if !geste && self.est_un_four(pos) {
            return if accroupi { self.piece_main(id, pos, normal, false) } else { self.ouvrir_poste(id, pos) };
        }
        self.piece_main(id, pos, normal, accroupi)
    }
    /// Le geste lui-meme ; `accroupi` : en plus grand.
    pub(crate) fn piece_main(&mut self, id: u32, pos: P3, normal: P3, accroupi: bool) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let look = [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()];
        let st = c.held();
        if st.is_some_and(instrument) {
            return true;
        }
        if st == Some(ap::CLE_MECANICIEN) {
            self.detacher(id, pos);
            return true;
        }
        if st == Some(ap::COURROIE) {
            self.courroie_use(id, pos);
            return true;
        }
        if st.is_some_and(shared::postes::donne_du_feu) {
            // Une flamme approchee : ce qui peut bruler prend, si c'est assez chaud.
            let pris = self.avec_machine(pos, |m, p, _, _| m.allumer(p)).unwrap_or(false);
            if !pris && self.chaleur_du_four(pos).is_some() {
                self.info(id, &shared::usa::dits::dit("Rien n'y brûle : mets du charbon ou du bois dans son foyer.", &[]));
                return true;
            }
            if pris {
                if st == Some(items::LIGHTER) {
                    self.wear_held(id);
                }
                self.puffs("flamme", self.lieu_de(pos).map(|x| x as f64 + 0.5), [0.4, 0.4, 0.4], 0.01, 8);
            }
            return pris;
        }
        if st == Some(items::WATER_BUCKET) {
            return self.verser_au_seau(id, pos);
        }
        if let Some(s) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) {
            // Un bloc se pose, si l'on est accroupi.
            // Ce qui se cuit s'enfourne ; ce qui brule ou se fond se jette au tas.
            return !(accroupi && blocks::is_block_item(s.id) && shared::cuisson::de(s.id).is_none()) && (self.enfourner(id, pos, s, if accroupi { s.n } else { 1 }) || self.charger_piece(id, pos, s, if accroupi { f64::INFINITY } else { PANIER }, accroupi));
        }
        if self.defourner(id, pos, accroupi) || self.ramasser_piece(id, pos, if accroupi { f64::INFINITY } else { PANIER }) {
            return true;
        }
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
        // Une carte ne tourne que si on le veut : un clic de trop couperait tout l'ordinateur.
        if !accroupi && self.plans.get(&sc::cle_de(self.world.art(pos))).is_some_and(|a| !a.puces.is_empty()) {
            self.info(id, &shared::usa::dits::dit("Une carte ne tourne qu'accroupi.", &[]));
            return true;
        }
        let axe = normal.iter().position(|x| *x != 0).unwrap_or(1);
        let art = self.world.art(pos);
        self.world.set_art(pos, sc::parure(art, geometrie::quart(sc::tour_de(art), axe)));
        self.world.science.sales.push(pos);
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_BALANCE);
        true
    }

    /// Un tatara d'avant, qui fondait par magie : il rend ce qu'il tenait, et devient la base d'un vrai four a fer.
    pub(crate) fn refaire_tatara(&mut self, id: u32, pos: P3) {
        let Some((cle, _)) = sc::modeles().iter().find(|m| m.1.nom == "Bas de four à tuyère") else { return };
        if let Some(f) = self.world.furnaces.remove(&pos) {
            [f.input, f.fuel, f.output].into_iter().flatten().for_each(|s| self.drop_at_block(pos, s));
        }
        self.world.furnace_xp.remove(&pos);
        self.world.set(pos, ap::PIECE, 0);
        self.world.set_art(pos, sc::parure(*cle, 0));
        self.world.science.sales.push(pos);
        self.info(id, &shared::usa::dits::dit("Ce vieux tatara redevient un vrai four : c'en est la base, il lui faut une cuve et un gueulard.", &[]));
    }

    /// Jette dans une piece `max` kilos au plus de ce que tient la main ; `insiste` : meme ce que l'on ne brule pas d'habitude.
    pub(crate) fn charger_piece(&mut self, id: u32, pos: P3, st: Stack, max: f64, insiste: bool) -> bool {
        let lot = st.id == ap::LOT;
        let Some((kg, compo)) = lots::se_jette(&st, insiste) else { return false };
        let veut = kg.min(max);
        let Some((reste, plein)) = self.avec_machine(pos, |m, p, air, dehors| {
            let reste = m.charger(p, lots::tas(&compo, veut, air.temperature), dehors).masse();
            (reste, !m.fluides.tas(p).is_empty())
        }) else { return false };
        if veut - reste < lots::GRAIN {
            if plein {
                self.info(id, &shared::usa::dits::dit("Rien n'y entre : c'est plein, ou fermé.", &[]));
            }
            return plein;
        }
        self.sound(self.lieu_de(pos), shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.redire(pos);
        let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) else { return true };
        // La main garde le reste, au grain pres.
        let cle = if lot { lots::cle_de(st.art) } else { lots::apprendre((*compo).clone()) };
        let garde = lots::objet(cle, kg - (veut - reste));
        c.inv_dirty = true;
        if st.n > 1 {
            c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
            if let Some(g) = garde {
                self.donner_lot(id, g);
            }
        } else {
            c.inv[c.sel] = garde;
        }
        true
    }
    /// Un four ou rien n'est encore entre : son air se met a compter.
    pub(crate) fn eveiller_le_four(&mut self, pos: P3) {
        self.avec_machine(pos, |m, p, _, dehors| m.eveiller(p, dehors));
    }
    /// Une matiere que verse une tremie dans un four : tout, si son foyer a de la place ; ce qui deborde tombe a cote.
    pub(crate) fn nourrir_le_feu(&mut self, pos: P3, st: Stack) -> bool {
        let lot = st.id == ap::LOT;
        let Some((kg, compo)) = lots::se_jette(&st, false) else { return false };
        let Some(reste) = self.avec_machine(pos, |m, p, air, dehors| {
            let deja: f64 = m.fluides.volumes_de(p).iter().filter_map(|v| v.charge.as_deref()).map(|c| c.masse()).sum();
            (deja < 0.5 * kg).then(|| m.verser_dedans(p, lots::tas(&compo, kg, air.temperature), dehors).masse())
        }).flatten() else { return false };
        if kg - reste < lots::GRAIN {
            return false;
        }
        self.redire(pos);
        let cle = if lot { lots::cle_de(st.art) } else { lots::apprendre((*compo).clone()) };
        if let Some(g) = lots::objet(cle, reste) {
            self.drop_at_block([pos[0], pos[1] + 1, pos[2]], g);
        }
        true
    }
    /// Sort d'une piece, a la main ou a la pince, ce qui s'y trouve de solide : `max` kilos au plus.
    pub(crate) fn ramasser_piece(&mut self, id: u32, pos: P3, max: f64) -> bool {
        let dit = shared::usa::dits::dit;
        let Some((lot, mot)) = self.avec_machine(pos, |m, p, _, dehors| match m.ramasser(p, max) {
            Ok(mut c) => {
                let lot = lots::du_tas(&mut c);
                // Moins qu'un grain : cela reste dans la piece.
                if !c.vide() {
                    m.charger(p, c, dehors);
                }
                (lot, None)
            }
            Err(Refus::Fondu) => (None, Some(dit("C'est fondu : laisse-le refroidir, ou fais-le couler.", &[]))),
            Err(Refus::Feu) => (None, Some(dit("Ça brûle encore.", &[]))),
            Err(Refus::Rien) => (None, None),
        }) else { return false };
        if let Some(m) = &mot {
            self.info(id, m);
        }
        let Some(st) = lot else { return mot.is_some() };
        self.donner_lot(id, st);
        self.sound(self.lieu_de(pos), shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.redire(pos);
        true
    }
    /// Un lot rejoint celui de meme matiere que le joueur porte deja.
    pub(crate) fn donner_lot(&mut self, id: u32, st: Stack) {
        let kg = lots::masse(st.art);
        let Some(c) = self.clients.get_mut(&id) else { return };
        let meme = c.inv.iter_mut().flatten().find(|s| s.id == ap::LOT && lots::cle_de(s.art) == lots::cle_de(st.art) && lots::masse(s.art) + kg <= lots::PLEIN);
        match meme.and_then(|s| Some((lots::objet(lots::cle_de(st.art), lots::masse(s.art) + kg)?, s))) {
            Some((neuf, s)) => {
                s.art = neuf.art;
                c.inv_dirty = true;
            }
            None => self.give(id, st),
        }
    }
    /// Un four casse laisse tomber ce qu'il tenait.
    fn vider_a_terre(&mut self, p: P3, x: &sc::Posee) {
        let mut tout = Charge::default();
        x.reprise.contenus.iter().filter_map(|c| c.charge.as_ref()).chain(x.reprise.depots.iter().map(|d| &d.1)).for_each(|c| tout.verse(c));
        self.poser_a_terre(p, tout);
    }
    /// Un tas tombe par terre, en lot.
    fn poser_a_terre(&mut self, p: P3, mut c: Charge) {
        if let Some(st) = lots::du_tas(&mut c) {
            self.drop_at_block(p, st);
        }
    }

    /// Un seau d'eau verse dans une piece ouverte : ce qui n'y entre pas se perd a cote.
    pub(crate) fn verser_au_seau(&mut self, id: u32, pos: P3) -> bool {
        let Some(reste) = self.avec_machine(pos, |m, p, air, dehors| m.verser(p, SEAU, air.temperature.clamp(274.0, 303.0), dehors)) else { return false };
        if reste > SEAU - 0.5 {
            // Rien n'y entre : le seau se vide a cote, comme sur n'importe quel bloc.
            return false;
        }
        self.sound(self.lieu_de(pos), shared::proto::sound::SPLASH, 0);
        self.redire(pos);
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = Some(Stack::new(items::BUCKET, 1));
            c.inv_dirty = true;
        }
        true
    }

    /// Lit les circuits qui ont change : un contact qui bouge se corrige sur place, le reste se rebatit.
    pub(crate) fn relier_circuits(&mut self) {
        if !self.world.science.lu {
            self.world.science.lu = true;
            let lus: Vec<(P3, Etat)> = self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(ETATS))).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
            self.world.science.etats.extend(lus);
            let lire = |nom: &str| self.world.dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(nom)));
            let creux: Vec<(P3, sc::Reprise)> = match lire(CREUX) {
                Some(b) => bincode::deserialize::<Vec<Creux>>(&b).unwrap_or_default().into_iter().map(rendre_creux).collect(),
                None => lire(CREUX_VIEUX).and_then(|b| bincode::deserialize::<Vec<CreuxVieux>>(&b).ok()).unwrap_or_default().into_iter().map(|(p, l, glisses)| {
                    (p, sc::Reprise { contenus: l.into_iter().map(|(case, air, eau, u)| Contenu { case, gaz: substances::air(air), eau, u, charge: None }).collect(), glisses, depots: Vec::new(), tensions: Vec::new(), puces: Vec::new() })
                }).collect(),
            };
            for (p, r) in creux {
                if let Some(e) = self.world.science.etats.get_mut(&p) {
                    e.reprise = Some(r);
                }
            }
            let tensions: Vec<(P3, Vec<f32>)> = lire(TENSIONS).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
            for (p, v) in tensions {
                if let Some(r) = self.world.science.etats.get_mut(&p).and_then(|e| e.reprise.as_mut()) {
                    r.tensions = v;
                }
            }
            let puces: Vec<PucesGardees> = lire(PUCES).and_then(|b| bincode::deserialize(&b).ok()).unwrap_or_default();
            for (p, v) in puces.into_iter().map(rendre_puces) {
                if let Some(r) = self.world.science.etats.get_mut(&p).and_then(|e| e.reprise.as_mut()) {
                    r.puces = v;
                }
            }
            self.load_engins();
            self.load_machines();
            self.load_cuissons();
            self.load_marches();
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
        if self.world.science.courroies.iter().any(|c| sales.binary_search(&c.0).is_ok() || sales.binary_search(&c.1).is_ok()) {
            self.world.science.courroies_dites = false;
        }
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
        // (Une case redite telle quelle reste a son chantier : la reprendre en ferait deux au meme endroit.)
        let mut graines: BTreeSet<P3> = sales.into_iter().filter(|p| self.world.science.de.get(p).is_none_or(|k| touches.contains(k))).collect();
        let (mut pieces, mut blocs, mut rotors) = (HashMap::new(), HashMap::new(), Vec::new());
        let demonter = |srv: &mut Self, k: u32, graines: &mut BTreeSet<P3>, pieces: &mut HashMap<P3, (u64, sc::Posee, (f32, f32))>, blocs: &mut HashMap<P3, Bloc>, rotors: &mut Vec<sc::machine::Rotor>| {
            let Some(mut ch) = srv.world.science.chantiers.remove(&k) else { return };
            srv.world.science.de.retain(|_, v| *v != k);
            graines.extend(ch.roles.keys().chain(ch.arts.keys()));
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
        };
        for k in touches {
            demonter(self, k, &mut graines, &mut pieces, &mut blocs, &mut rotors);
        }
        let mut faits: HashSet<P3> = HashSet::new();
        let mut eteints: Vec<P3> = Vec::new();
        while let Some(g) = graines.pop_first() {
            if faits.contains(&g) {
                continue;
            }
            let (mut l, vivant) = self.etendue(g);
            // Ce qu'il rejoint n'a qu'un chantier : l'autre se fond dans celui-ci. Trop grand pour tenir en un, il s'arrete a sa porte.
            let autres: BTreeSet<u32> = l.iter().filter_map(|q| self.world.science.de.get(q)).copied().collect();
            if l.len() >= TAILLE_MAX {
                l.retain(|q| !self.world.science.de.contains_key(q));
            } else {
                for k in autres {
                    demonter(self, k, &mut graines, &mut pieces, &mut blocs, &mut rotors);
                }
            }
            faits.extend(l.iter().copied());
            eteints.extend(l.iter().copied().filter(|_| !vivant));
            if vivant && !l.is_empty() {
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
                self.vider_a_terre(p, &x);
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
                voisins.extend(self.world.science.courroies.iter().filter_map(|c| if c.0 == p { Some(c.1) } else if c.1 == p { Some(c.0) } else { None }).filter(|q| get(*q).0 == ap::PIECE));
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
        let mut m = Machine::default();
        m.a_part = true;
        let mut ch = Chantier { m, roles: BTreeMap::new(), arts: BTreeMap::new(), milieux: HashMap::new(), pression: sc::eau::ATM, dernier: self.world.rt, vite: 1.0, cout: 0.0 };
        let mut elans: Vec<(P3, f32, f32)> = Vec::new();
        for p in &l {
            let (b, _) = self.world.get(*p).unwrap_or((AIR, 0));
            if b == ap::PIECE {
                let art = self.world.art(*p);
                let Some(a) = self.plans.get(&sc::cle_de(art)).cloned() else { continue };
                ch.arts.insert(*p, art);
                let vieille = match pieces.remove(p) {
                    Some(x) if x.0 == art => Some(x.1),
                    // Tournee ou remplacee : ce qu'elle tenait tombe.
                    Some(x) => {
                        self.vider_a_terre(*p, &x.1);
                        None
                    }
                    None => None,
                };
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
        ch.m.courroies = self.world.science.courroies.iter().filter(|c| ch.arts.contains_key(&c.0) && ch.arts.contains_key(&c.1)).copied().collect();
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
    pub(crate) fn air_ici(&self, p: P3) -> Milieu {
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
            let cotes: Vec<P3> = DIRS4.iter().map(|d| add(p, *d)).filter(|q| eau(*q).is_some_and(|m| shared::liquide::hauteur(blocks::WATER, m) > 0.5)).collect();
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
        let surface = q[1] as f64 + shared::liquide::haut_en(&self.world, q[0], q[1], q[2]).map_or(shared::liquide::RASE, |h| h.1);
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
                for (q, _) in &mouillees {
                    let f = self.courant_ici(*q);
                    (0..3).for_each(|k| v[k] += f[k] / mouillees.len() as f64);
                }
                m = Milieu { temperature: base.temperature.clamp(273.5, 303.0), vitesse: v, densite: 1000.0, pression: base.pression, oxygene: false };
            } else if !self.dehors(c.x, c.y, c.z) {
                m.vitesse = [0.0; 3];
            }
            (p, m)
        }).collect()
    }

    /// La vitesse de l'eau qui coule dans cette case (voir `shared::liquide`).
    pub(crate) fn courant_ici(&self, p: P3) -> [f64; 3] {
        let v = shared::liquide::courant(&self.world, p[0], p[1], p[2]);
        [v.x, v.y, v.z]
    }

    /// La part du plein soleil qui tombe la : rien sous un toit, moins sous les nuages.
    pub(crate) fn soleil_sur(&self, p: [f64; 3]) -> f64 {
        if !self.dehors(p[0], p[1], p[2]) {
            0.0
        } else if self.dim == shared::terre::GLOBE {
            let d = shared::planete::globe::direction(p[0], p[2]);
            self.ciel_terre().hauteur(d).max(0.0) * (1.0 - 0.75 * self.temps_terre(p.map(|x| x.floor() as i32)).nuages as f64)
        } else {
            ((self.time * std::f64::consts::TAU).sin()).max(0.0) * if self.weather.rain { 0.3 } else { 1.0 }
        }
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
                    soleils.push((*p, self.soleil_sur([p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5])));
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
            if sc::ensoleiller(ch.m.blocs.get_mut(&p).unwrap(), e) {
                ch.m.calme = false;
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
        self.figer_les_coulees(rt, false);
        let l: Vec<u32> = self.world.science.chantiers.keys().copied().collect();
        // Un four, une meule, un bac prennent des heures : leur circuit va a l'heure du soleil de ce monde, tant que le calcul suit.
        let soleil = self.echelle();
        // Une machine d'atelier qui travaille aussi : ce qu'elle prend au courant, elle le prend plus vite, et les piles se vident d'autant.
        let presses: std::collections::HashSet<u32> = self.world.science.travaux.keys().filter_map(|p| self.world.science.de.get(p).copied()).collect();
        let mut lents = self.world.science.chantiers.iter().filter(|(k, c)| !c.m.calme && c.m.procede() || presses.contains(k)).count();
        // Chacun a sa part du temps de calcul ; ce qu'il n'en prend pas va aux suivants.
        let mut budget = self.world.science.budget;
        // Un circuit qui bat tres vite vit au ralenti plutot que de retenir le monde : ceux qui coutent se partagent trente millisecondes.
        let ms_vifs = (30.0 / self.world.science.chantiers.values().filter(|c| !c.m.calme && c.cout > 20.0).count().max(1) as f64).clamp(4.0, 20.0);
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
            let vrai = ((rt - ch.dernier).clamp(1, 10)) as f64 * PAS;
            ch.dernier = rt;
            let lent = ch.m.procede() || presses.contains(&k);
            let part = budget / lents.max(1) as f64;
            let dt = if lent { (vrai * soleil).min(ch.m.foulee()).min(part / ch.cout.max(1e-3)).max(vrai) } else { vrai };
            ch.vite = dt / vrai;
            let debut = std::time::Instant::now();
            ch.m.avancer(dt, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
            let ms = debut.elapsed().as_secs_f64() * 1e3;
            if presses.contains(&k) {
                for (p, t) in &mut self.world.science.travaux {
                    t.fait += ch.m.blocs.get(p).map_or(0.0, |b| b.puissance) * dt;
                }
            }
            ch.cout += 0.2 * (ms / dt - ch.cout);
            if ms > ms_vifs {
                ch.m.effort = ((ch.m.effort_max() as f64 * (ms_vifs / ms).max(0.3)) as usize).max(200);
            } else if ms < 0.5 * ms_vifs && ch.m.effort != 0 {
                ch.m.effort = ch.m.effort_max() * 3 / 2;
            }
            if lent {
                (lents, budget) = (lents.saturating_sub(1), (budget - ms).max(0.0));
            }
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
                let lm = x.lumens() + ch.m.fluides.lueur(*p);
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
                self.deverser(p, s, dt, rt, tour);
            }
            // Ce qui va et vient se montre dix fois par seconde.
            if tour || bouge {
                self.dire_pieces(k, false);
            }
            self.dire_ecrans(k);
        }
        self.lever_les_mains();
        self.dire_courroies();
    }

    /// Ce que les pieces ont laisse couler dehors, ou y ont pris : des eclaboussures, un nuage, et de l'eau pour de bon, qui
    /// coule et se garde (voir `eaux`).
    fn deverser(&mut self, p: P3, s: sc::fluides::Sortie, dt: f64, rt: u64, tour: bool) {
        use shared::proto::sound as so;
        let au = [p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5];
        // Ce qui sort part de la face de la piece ouverte.
        let d = [[0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]].into_iter().find(|d| self.world.get(add(p, *d)).is_some_and(|x| x.0 == ap::PIECE)).unwrap_or([0; 3]);
        let bec: [f64; 3] = std::array::from_fn(|i| au[i] + d[i] as f64 * 0.42);
        if s.fumee / dt > 5e-4 && s.chaud > 330.0 && rt % 3 == 0 {
            self.puffs("fumee", bec, [0.12, 0.05, 0.12], 0.01, (s.fumee / dt * 40.0).clamp(1.0, 4.0) as u16);
        }
        // Ce qui y brule encore a l'air : dix kilowatts, une flamme.
        if s.flamme / dt > 2e3 && s.chaud > 700.0 && rt % 2 == 0 {
            self.puffs("flamme", bec, [0.14, 0.1, 0.14], 0.02, (s.flamme / dt / 1e4).clamp(1.0, 5.0) as u16);
        }
        if let Some(c) = &s.coulee {
            let (tas, quand) = self.world.science.coulees.entry(p).or_default();
            tas.verse(c);
            *quand = rt;
        }
        if s.vapeur / dt > 2e-3 {
            self.puffs("nuage", au, [0.2, 0.2, 0.2], 0.03, (s.vapeur / dt * 30.0).clamp(1.0, 10.0) as u16);
            if tour && s.vapeur / dt > 0.02 {
                self.sound(p, so::BLOC, so::BLOC_HITODAMA_ETEINTE);
            }
        }
        // Ce qui retourne a la riviere n'eclabousse rien.
        let baigne = self.world.liquid(p).is_some_and(|x| x.0 == blocks::WATER);
        if s.eau == 0.0 {
            return;
        }
        if s.eau / dt > 0.05 && !baigne {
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
        // Un centimetre d'eau sur la case : dix litres.
        if kg.abs() < SEAU {
            return;
        }
        let m3 = *kg / 1000.0;
        let autour = [p, add(p, [0, 1, 0]), add(p, [0, -1, 0])].into_iter().chain(DIRS4.iter().map(|d| add(p, *d)));
        if m3 < 0.0 {
            // Une prise d'eau : la mare baisse, la riviere non.
            let mut reste = -m3;
            for q in autour {
                if reste > 1e-9 && self.world.get(q).is_some_and(|x| x.0 == blocks::WATER) {
                    reste -= self.world.puiser(q, blocks::WATER, reste);
                }
            }
            self.world.science.verse.insert(p, 0.0);
            return;
        }
        self.world.science.verse.insert(p, 0.0);
        let q = autour.into_iter().find(|q| self.world.get(*q).is_some_and(|(b, _)| b == blocks::WATER || !shared::liquide::liquide(b) && blocks::holds_fluid(b)));
        if let Some(q) = q.filter(|_| !shared::terre::chaud(self.dim)) {
            self.world.verser(q, blocks::WATER, m3);
        }
    }

    /// Ce qui a coule dehors se ramasse des qu'il n'en tombe plus depuis deux secondes ; `tout` : tout de suite, avant de sauver.
    fn figer_les_coulees(&mut self, rt: u64, tout: bool) {
        let l: Vec<P3> = self.world.science.coulees.iter().filter(|(_, (c, q))| tout || rt.abs_diff(*q) >= 20 || c.masse() > 500.0).map(|(p, _)| *p).collect();
        for p in l {
            let (c, _) = self.world.science.coulees.remove(&p).unwrap();
            self.poser_a_terre(p, c);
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
            Evenement::Perce { ou, .. } => {
                // L'etincelle qui perce un isolant : un claquement, un filet de fumee.
                self.sound(ou, s::BLOC, s::BLOC_HITODAMA_ETEINTE);
                self.puffs("fumee", au(ou), [0.1, 0.1, 0.1], 0.01, 4);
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
        let mut list = vues(&ch.m, ch.vite, tout, |p| p, |_| true);
        list.iter_mut().for_each(|v| v.mets = self.mets_vus(v.pos));
        for l in list.chunks(256) {
            let p = l[0].pos;
            self.broadcast_near(ServerMsg::Pieces { list: l.to_vec() }, [p[0] as f64, p[1] as f64, p[2] as f64]);
        }
    }

    /// Montre a chacun les ecrans qu'il n'a pas vus tels qu'ils sont.
    fn dire_ecrans(&mut self, k: u32) {
        let Some(ch) = self.world.science.chantiers.get(&k) else { return };
        for v in ch.m.puces().filter(|v| v.dessin.puce.ecran().is_some()) {
            let (peau, mut serre) = (peau(v.ecran), None);
            for (id, c) in self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim) {
                let loin = (0..3).any(|k| (c.pos[k] - v.ou[k] as f64).abs() > 64.0);
                let vu = self.world.science.ecrans.get(&(*id, v.ou)).copied();
                if loin {
                    self.world.science.ecrans.remove(&(*id, v.ou));
                } else if vu != Some(peau) && (vu.is_some() || !v.ecran.is_empty()) {
                    let mots = serre.get_or_insert_with(|| v.dessin.puce.serrer_ecran(v.ecran));
                    c.send(ServerMsg::Ecran { pos: v.ou, mots: mots.clone() });
                    self.world.science.ecrans.insert((*id, v.ou), peau);
                }
            }
        }
    }

    /// Les doigts d'un joueur sur le clavier d'une piece.
    pub(crate) fn toucher_clavier(&mut self, id: u32, pos: P3, bits: u64, fini: bool) {
        let Some(c) = self.clients.get(&id) else { return };
        let bits = if self.loin_de_la_case(c, pos) > 8.0 || fini { 0 } else { bits };
        self.avec_machine(pos, |m, p, _, _| m.toucher(p, bits));
        let s = &mut self.world.science;
        if fini { s.mains.remove(&id) } else { s.mains.insert(id, pos) };
    }
    /// Qui s'en va retire ses mains du clavier.
    fn lever_les_mains(&mut self) {
        let partis: Vec<(u32, P3)> = self.world.science.mains.iter().filter(|(id, p)| self.clients.get(id).is_none_or(|c| c.dim != self.dim || self.loin_de_la_case(c, **p) > 8.0)).map(|(id, p)| (*id, *p)).collect();
        for (id, p) in partis {
            self.toucher_clavier(id, p, 0, true);
            // (Un joueur parti n'est plus dans la liste.)
            self.world.science.mains.remove(&id);
            self.avec_machine(p, |m, p, _, _| m.toucher(p, 0));
        }
    }

    /// L'instrument tenu : ce que mesure le bloc vise.
    pub(crate) fn mesurer(&self, id: u32, pos: P3) {
        let Some(c) = self.clients.get(&id).filter(|c| c.held().is_some_and(instrument)) else { return };
        if self.loin_de_la_case(c, pos) > 12.0 {
            return;
        }
        if c.held() == Some(ap::ANALYSEUR) {
            let (lignes, trace) = self.analyser(pos);
            return c.send(ServerMsg::Mesures { pos, lignes, trace });
        }
        if c.held() == Some(ap::OSCILLOSCOPE) {
            let (lignes, periode, points) = self.osciller(pos);
            return c.send(ServerMsg::Courbe { pos, lignes, periode, points });
        }
        let dit = shared::usa::dits::dit;
        let mut l: Vec<String> = Vec::new();
        let mut trace = [0.0f32; 2];
        let nb = |x: f64| nombre(x);
        if let Some(ch) = self.tenue(pos) {
            let ici = ch.p;
            if let Some(x) = ch.m.pieces.get(&ici) {
                l.push(x.analyse.plan.nom.clone());
                let v = ch.m.tensions(ici);
                let (bas, haut) = v.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
                let i = x.courant.iter().fold(0.0f64, |a, b| a.max(*b));
                let u = if v.is_empty() { 0.0 } else { haut - bas };
                l.push(format!("{} V   {} A   {} W", nb(u), nb(i), nb(x.puissance.iter().sum())));
                l.push(dit("Au plus chaud : {} °C", &[&nb(x.plus_chaud() - 273.15)]));
                if x.lumens() > 0.1 {
                    l.push(format!("{} lm", nb(x.lumens())));
                }
                if let Some(c) = ch.m.courbe(ici, None).filter(|c| c.periode > 0.0) {
                    l.push(dit("Alternatif : {} efficaces, {}", &[&sc::grandeur(c.moyenne().1, "V"), &sc::grandeur(1.0 / c.periode, "Hz")]));
                }
                for v in ch.m.puces().filter(|v| v.ou == ici) {
                    let g = sc::grandeur;
                    l.push(dit("{} : {} sous {}", &[&v.dessin.puce.nom, &g(v.watts, "W"), &g(v.volts, "V")]));
                    if v.volts > 0.1 && v.volts < v.dessin.procede.depart() {
                        l.push(dit("Trop peu de tension : elle démarre à {}", &[&g(v.dessin.procede.depart(), "V")]));
                    }
                    if let (Some(h), Some((sur, long, _))) = (v.hertz.filter(|h| *h > 0.0), v.sur) {
                        l.push(dit("Horloge : {}", &[&g(h, "Hz")]));
                        l.push(dit(if sur { "Le signal le plus lent met {} : il arrive à temps" } else { "Le signal le plus lent met {} : trop tard, elle se trompe" }, &[&g(long, "s")]));
                    }
                    if v.suit < 0.9 {
                        l.push(dit("Le calcul suit à {} %", &[&nb(100.0 * v.suit)]));
                    }
                }
                l.extend(sc::mesures(&x.analyse).into_iter().take(2));
                if let Some(r) = ch.m.rotor(ici) {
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
                let mut creux: Vec<_> = f.volumes_de(ici).iter().filter(|v| v.vif && (v.cases > 8 || v.eau > 0.01)).collect();
                creux.sort_by(|a, b| b.eau.total_cmp(&a.eau).then(b.cases.cmp(&a.cases)));
                for v in creux.iter().take(3) {
                    l.push(dit("{} bar   {} °C   {} L d'eau", &[&nb(v.pression() / 1e5), &nb(v.etat.t - 273.15), &nb(v.etat.liquide * v.etat.vl * 1e3)]));
                }
                let (eau, gaz) = f.debit(ici);
                if eau.max(gaz) > 1e-3 {
                    l.push(dit("Il y passe {} kg d'eau et {} kg de gaz par seconde", &[&nb(eau), &nb(gaz)]));
                }
                if let Some(c) = f.coulisseau(ici) {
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
                    trace = [((v.pression() - ch.pression) / 1e5) as f32, eau.max(gaz) as f32];
                }
            } else if let Some(b) = ch.m.blocs.get(&ici).or_else(|| ch.m.blocs.values().find(|b| matches!(&b.role, Role::Recepteur { lieux, .. } if lieux.contains(&ici)))) {
                l.push(self.bloc_en(pos).map_or(String::new(), |x| items::name(x.0 as items::Id)));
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

    /// L'oscilloscope : la tension de la piece visee, instant par instant, ce qui s'y repete, et les ondes de sa machine.
    pub(crate) fn osciller(&self, pos: P3) -> (Vec<String>, f32, Vec<[f32; 2]>) {
        let dit = shared::usa::dits::dit;
        let g = sc::grandeur;
        let Some(ch) = self.tenue(pos) else { return (vec![dit("Aucun courant ici", &[])], 0.0, Vec::new()) };
        let mut l = vec![ch.m.pieces.get(&ch.p).map_or_else(|| self.bloc_en(pos).map_or(String::new(), |x| items::name(x.0 as items::Id)), |x| x.analyse.plan.nom.clone())];
        let (siennes, recues) = self.ondes_ici(pos);
        let c = ch.m.courbe(ch.p, None).filter(|c| !c.points.is_empty()).unwrap_or_default();
        let mut points: Vec<[f32; 2]> = c.points.iter().map(|p| [(p.0 - c.points[0].0) as f32, p.1 as f32]).collect();
        if c.periode > 0.0 {
            let ((bas, haut), (moyenne, efficace)) = (c.bornes(), c.moyenne());
            l.push(dit("{} de crête à crête, {}", &[&g(haut - bas, "V"), &g(1.0 / c.periode, "Hz")]));
            l.push(dit("Moyenne : {}, efficace : {}", &[&g(moyenne, "V"), &g(efficace, "V")]));
            // Cent vingt instants suffisent a l'ecran.
            let n = 120;
            points = (0..=n).map(|k| {
                let t = c.points[0].0 + c.periode * k as f64 / n as f64;
                let j = c.points.partition_point(|p| p.0 < t).clamp(1, c.points.len() - 1);
                let (a, b) = (c.points[j - 1], c.points[j]);
                let v = a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0).max(1e-30)).clamp(0.0, 1.0);
                [(t - c.points[0].0) as f32, v as f32]
            }).collect();
        } else if let Some(p) = c.points.last() {
            // Sous le microvolt, ce n'est que le grain du calcul.
            let u = if p.1.abs() < 1e-6 { 0.0 } else { p.1 };
            l.push(dit("Continu : {}", &[&g(u, "V")]));
            points = vec![[0.0, u as f32]];
        }
        if c.du_moins {
            l.push(dit("Compté depuis le moins de la pile", &[]));
        }
        l.extend(siennes.iter().take(2).map(|o| dit("Lance une onde : {}, {}", &[&g(o.f, "Hz"), &g(o.puissance, "W")])));
        l.extend(recues.iter().take(3).map(|(o, e)| dit("Dans l'air : {}, {}", &[&g(o.f, "Hz"), &g(*e, "V/m")])));
        (l, c.periode as f32, points)
    }

    /// L'analyseur : ce que tiennent les creux de la piece visee, gaz par gaz et substance par substance ; ce qui s'y fait ; et la
    /// courbe de sa temperature et de son oxygene.
    fn analyser(&self, pos: P3) -> (Vec<String>, [f32; 2]) {
        let dit = shared::usa::dits::dit;
        let nb = |x: f64| nombre(x);
        let nom = |k: usize| dit(substances::SUBSTANCES[k].nom, &[]);
        let mut l: Vec<String> = Vec::new();
        let mut trace = [0.0f32; 2];
        let ch = self.tenue(pos);
        if let Some((ch, x)) = ch.and_then(|ch| Some((ch, ch.m.pieces.get(&ch.p)?))) {
            l.push(x.analyse.plan.nom.clone());
            if ch.vite > 1.05 {
                l.push(dit("Son horloge va {} fois plus vite que toi", &[&nb(ch.vite)]));
            }
            let f = &ch.m.fluides;
            let mut creux: Vec<_> = f.volumes_de(ch.p).iter().filter(|v| v.vif && (v.cases > 8 || v.charge.is_some())).collect();
            creux.sort_by_key(|v| (v.charge.is_none(), std::cmp::Reverse(v.cases)));
            for v in creux.iter().take(2) {
                // Les gaz, en volume : comme les donne un vrai analyseur de fumee.
                let mut g: Vec<(usize, f64)> = v.gaz.iter().enumerate().map(|(k, m)| (k, m / substances::molaire(k))).chain([(substances::H2O, v.etat.vapeur / substances::molaire(substances::H2O))]).filter(|x| x.1 > 0.0).collect();
                let n: f64 = g.iter().map(|x| x.1).sum();
                g.sort_by(|a, b| b.1.total_cmp(&a.1));
                l.push(dit("Gaz : {} °C, {} bar", &[&nb(v.etat.t - 273.15), &nb(v.pression() / 1e5)]));
                // Une cuve ouverte n'a que l'air du dehors.
                if n > 0.0 { l.push(format!("  {}", g.iter().filter(|x| x.1 > 0.002 * n).take(5).map(|(k, x)| format!("{} {} %", chimie::formule(*k), nb(100.0 * x / n))).collect::<Vec<_>>().join("   "))) }
                if trace == [0.0; 2] {
                    trace = [(v.etat.t - 273.15) as f32, (100.0 * v.gaz[substances::O2] / substances::molaire(substances::O2) / n.max(1e-12)) as f32];
                }
                if v.eau > 0.01 && v.etat.liquide > 0.01 {
                    l.push(dit("{} L d'eau", &[&nb(v.etat.liquide * v.etat.vl * 1e3)]));
                }
                let Some(c) = v.charge.as_deref() else { continue };
                l.push(dit(if c.braise > 0.5 { "Tas en feu : {} kg à {} °C" } else { "Tas : {} kg à {} °C" }, &[&nb(c.masse()), &nb(c.t - 273.15)]));
                let mut s: Vec<(usize, f64)> = c.present().filter(|x| x.1 > 5e-4 * c.masse()).collect();
                s.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (k, m) in s.iter().take(7) {
                    let part = nb(100.0 * m / c.masse());
                    l.push(if v.dissous(*k) > 0.5 * m { dit("  {} : {} %, dissous", &[&nom(*k), &part]) } else if c.fondu(*k) > 0.5 { dit("  {} : {} %, fondu", &[&nom(*k), &part]) } else { dit("  {} : {} %", &[&nom(*k), &part]) });
                }
                for (r, v) in c.vives.iter().filter(|x| x.1.abs() * 3600.0 > 0.01).take(3) {
                    l.push(format!("  {}   {} mol/h", chimie::reactions()[*r].ecrite_vers(*v), nb(v.abs() * 3600.0)));
                }
            }
            for (m, d) in &x.depots {
                if d.masse() > lots::GRAIN {
                    l.push(dit("Déposé sur {} : {} g de {}", &[x.analyse.morceaux[*m].corps.m().nom, &nb(d.masse() * 1e3), &d.present().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(String::new(), |x| nom(x.0))]));
                }
            }
            for t in ch.m.electrodes(ch.p) {
                let i: f64 = t.courants.iter().sum();
                if i.abs() > 1e-4 {
                    l.push(dit("Électrode de {} : {} V, {} A", &[x.analyse.morceaux[t.morceau].corps.m().nom, &nb(t.u), &nb(i)]));
                }
            }
        } else if let Some((kg, c)) = self.bloc_en(pos).and_then(|b| lots::brut(b.0 as items::Id)) {
            l.push(self.bloc_en(pos).map_or(String::new(), |b| items::name(b.0 as items::Id)));
            l.push(format!("{} kg", nb(kg)));
            let mut s = (*c).clone();
            s.sort_by(|a, b| b.1.total_cmp(&a.1));
            l.extend(s.iter().take(7).map(|(k, x)| dit("  {} : {} %", &[&nom(*k as usize), &nb(100.0 * x)])));
        }
        if l.is_empty() {
            l.push(dit("Rien à analyser ici", &[]));
        }
        (l, trace)
    }

    /// Ecrit l'etat des pieces de la dimension active.
    pub(crate) fn save_science(&mut self) {
        self.figer_les_coulees(0, true);
        let Some(dir) = self.world.dir.clone() else { return };
        if !self.world.science.lu {
            return;
        }
        self.save_engins();
        self.save_machines();
        self.save_cuissons();
        self.save_marches();
        let mut l: Vec<(P3, Etat)> = self.world.science.etats.iter().map(|(p, e)| (*p, e.clone())).collect();
        for ch in self.world.science.chantiers.values_mut() {
            l.retain(|x| !ch.arts.contains_key(&x.0));
            let reprises = ch.m.reprises();
            l.extend(ch.m.pieces.iter().zip(reprises).map(|((p, x), r)| {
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
        let tensions: Vec<(P3, &Vec<f32>)> = l.iter().filter_map(|(p, e)| Some((*p, &e.reprise.as_ref()?.tensions))).filter(|x| x.1.iter().any(|v| *v != 0.0)).collect();
        if let Ok(b) = bincode::serialize(&tensions) {
            disque::ecrire_en_gardant_plus_tard(dir.join(TENSIONS), b);
        }
        let puces: Vec<PucesGardees> = l.iter().filter_map(|(p, e)| Some((*p, &e.reprise.as_ref()?.puces))).filter(|x| !x.1.is_empty()).map(|(p, s)| garder_puces(p, s)).collect();
        if !puces.is_empty() || dir.join(PUCES).exists() {
            if let Ok(b) = bincode::serialize(&puces) {
                disque::ecrire_en_gardant_plus_tard(dir.join(PUCES), b);
            }
        }
        let creux: Vec<Creux> = l.into_iter().filter_map(|(p, e)| Some(garder_creux(p, e.reprise?))).collect();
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
    /// EPICUBE_VITRINE_EAU, celle de l'eau et de la vapeur ; avec EPICUBE_VITRINE_CHIMIE, celle des fours et des bacs ; avec
    /// EPICUBE_VITRINE_ELEC, celle de l'electronique et de la radio ; avec EPICUBE_VITRINE_ENGINS, celle des vehicules ; avec
    /// EPICUBE_VITRINE_CHAMPS=<jours>, celle des champs vivants, avancee de tant de jours.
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
        } else if std::env::var_os("EPICUBE_VITRINE_CHIMIE").is_some() {
            self.batir_vitrine_chimie(o);
        } else if std::env::var_os("EPICUBE_VITRINE_ELEC").is_some() {
            self.batir_vitrine_elec(o);
        } else if std::env::var_os("EPICUBE_VITRINE_INFO").is_some() {
            self.batir_vitrine_info(o);
        } else if let Ok(jours) = std::env::var("EPICUBE_VITRINE_CHAMPS") {
            self.batir_vitrine_champs(o, jours.parse().unwrap_or(120));
        } else if let Ok(part) = std::env::var("EPICUBE_VITRINE_ENGINS") {
            self.batir_vitrine_engins(o, part.parse().ok().filter(|p| (3.0..=100.0).contains(p)).unwrap_or(40.0) / 100.0);
        } else {
            self.batir_vitrine(o);
        }
    }

    /// Pose des pieces ensemble, a partir de `o`.
    pub(crate) fn poser_montage(&mut self, o: P3, l: sc::exemples::Montage) {
        for (q, plan, tour) in l {
            let p = add(o, q);
            self.connaitre(&plan);
            self.world.set(p, ap::PIECE, sc::meta(&plan));
            self.world.set_art(p, sc::parure(sc::cle(&plan), tour));
        }
    }

    /// Un plan que le monde ne connait pas encore y entre.
    pub(crate) fn connaitre(&mut self, plan: &Plan) -> bool {
        let k = sc::cle(plan);
        if !self.plans.contains_key(&k) && self.plans.len() < PLANS_MAX {
            if let Ok(a) = Analyse::de(plan) {
                sc::retenir(plan);
                self.plans.insert(k, Arc::new(a));
            }
        }
        self.plans.contains_key(&k)
    }
    /// Un ouvrage qui se pose : ses plans partent tout de suite, tous.
    pub(crate) fn dire_tous_les_plans(&mut self) {
        for _ in 0..64 {
            let avant: usize = self.clients.values().map(|c| c.plans_connus.len()).sum();
            self.tell_plans();
            if self.clients.values().map(|c| c.plans_connus.len()).sum::<usize>() == avant {
                break;
            }
        }
    }

    /// Pose tout un appareil a partir de `o`, ses piles, ses mats et ses cables.
    pub(crate) fn poser_cablage(&mut self, o: P3, c: &sc::exemples::Cablage) {
        for p in &c.metal {
            // Un mat se dresse en paratonnerres ; ce qui s'enterre ou porte une lampe est un bloc de fer.
            let mat = p[1] > 3;
            self.world.set(add(o, *p), if mat { blocks::LIGHTNING_ROD } else { blocks::IRON_BLOCK }, 0);
        }
        for (p, plus, _) in &c.piles {
            self.world.set(add(o, *p), blocks::VOLT_BLOCK, *plus as u8);
        }
        self.poser_montage(o, c.montage());
        self.world.science.courroies.extend(c.courroies.iter().map(|x| (add(o, x.0), add(o, x.1), x.2)));
        self.world.science.courroies_dites = false;
        for (l, b) in [(&c.lampes, blocks::SIGTORCH), (&c.boutons, blocks::BUTTON), (&c.leviers, blocks::LEVER)] {
            for p in l {
                self.world.set(add(o, *p), b, 0);
            }
        }
    }

    /// Un emetteur et son mat, deux postes qui l'ecoutent (un cristal seul, un cristal et deux transistors), un micro et son
    /// haut-parleur, une sirene et son levier, un clignotant, une memoire d'un bit et ses deux boutons. Les cercles d'herbe sont la
    /// terre ou plongent les mats.
    pub(crate) fn batir_vitrine_elec(&mut self, o: P3) {
        use sc::exemples as ex;
        for z in -3..=34 {
            for x in -16..=16 {
                let p = add(o, [x, 0, z]);
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let herbe = z > 16;
                self.world.set(add(p, [0, -2, 0]), blocks::DIRT, 0);
                self.world.set(add(p, [0, -1, 0]), if herbe { blocks::GRASS } else { blocks::STONE }, 0);
                for y in 0..8 {
                    self.world.set(add(p, [0, y, 0]), AIR, 0);
                }
            }
        }
        for (p, c) in [
            ([-13, 2, 2], ex::clignotant()), ([3, 2, 2], ex::sirene()), ([-13, 2, 10], ex::bascule()), ([14, 2, 10], ex::sono()),
            ([-8, 2, 31], ex::emetteur_court(20, true)), ([12, 2, 20], ex::poste_amplifie(20)), ([-8, 2, 20], ex::poste_court(20)),
        ] {
            self.poser_cablage(add(o, p), &c);
        }
        self.world.set(add(o, [0, 0, 0]), ap::ATELIER, 1);
        self.relier_circuits();
    }

    /// Un ordinateur en huit cartes sur son etabli, son haut-parleur et sa lampe ; une puce de six lignes qui fait clignoter une ampoule.
    pub(crate) fn batir_vitrine_info(&mut self, o: P3) {
        use sc::exemples as ex;
        for z in -4..=14 {
            for x in -8..=8 {
                let p = add(o, [x, 0, z]);
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(add(p, [0, -2, 0]), blocks::DIRT, 0);
                self.world.set(add(p, [0, -1, 0]), blocks::STONE, 0);
                for y in 0..8 {
                    self.world.set(add(p, [0, y, 0]), AIR, 0);
                }
            }
        }
        for z in 0..8 {
            self.world.set(add(o, [2, 0, z]), blocks::PLANKS, 0);
        }
        self.poser_cablage(add(o, [2, 1, 0]), &ex::bureau());
        self.poser_cablage(add(o, [-6, 1, 0]), &ex::clignotant_grave());
        self.world.set(add(o, [0, 0, 12]), ap::ATELIER, 1);
        self.relier_circuits();
    }

    /// Une charrette, une voiture electrique, une autre a pedales ; un voilier dans son bassin ; un planeur sur ses treteaux, une
    /// fusee sur ses ailerons, une montgolfiere dont le feu est pris.
    pub(crate) fn batir_vitrine_engins(&mut self, o: P3, gonflee: f64) {
        use sc::exemples as ex;
        for z in -6..=46 {
            for x in -24..=24 {
                let p = add(o, [x, 0, z]);
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                for y in -5..0 {
                    self.world.set(add(p, [0, y, 0]), blocks::STONE, 0);
                }
                for y in 0..20 {
                    self.world.set(add(p, [0, y, 0]), AIR, 0);
                }
            }
        }
        for z in 9..=25 {
            for x in -21..=-5 {
                for y in -4..0 {
                    self.world.set(add(o, [x, y, z]), blocks::WATER, 0);
                }
            }
        }
        self.poser_montage(add(o, [-14, 0, 3]), ex::charrette(4, ex::roue_de_bois()));
        self.poser_cablage(add(o, [-3, 0, 3]), &ex::voiture_electrique(12.0));
        self.poser_cablage(add(o, [8, 0, 3]), &ex::voiture_a_pedales());
        self.poser_montage(add(o, [-16, -1, 17]), ex::voilier(true));
        for x in [-4, 0, 3] {
            self.world.set(add(o, [7 + x, 0, 17]), blocks::PLANKS, 0);
        }
        self.poser_montage(add(o, [7, 0, 17]), ex::planeur());
        self.poser_montage(add(o, [18, 0, 10]), ex::fusee(4, 1.6, 1.9));
        let (ballon, feu) = (add(o, [3, 0, 30]), add(o, [9, 1, 36]));
        self.poser_montage(ballon, ex::montgolfiere(13));
        self.garnir_piece(feu, &[("carbone", 40.0)], 1000.0, true);
        self.world.set(o, ap::ATELIER, 1);
        for p in [[-14, 1, 3], [-3, 1, 3], [8, 1, 3], [-14, -1, 17]] {
            self.detacher(0, add(o, p));
        }
        if let Some(id) = self.detacher(0, feu) {
            if let Some(v) = self.world.science.engins.iter_mut().find(|v| v.id == id) {
                // Le feu brule deja depuis quelques minutes : elle finit de se gonfler, puis elle s'en va.
                v.engin.vie.coque.poches.iter_mut().for_each(|p| (p.temperature, p.plein) = (385.0, gonflee * p.volume));
            }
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

    /// Jette ces substances (kg) dans une piece posee, a cette temperature (K) ; et y met le feu.
    fn garnir_piece(&mut self, p: P3, l: &[(&str, f64)], t: f64, feu: bool) {
        self.relier_circuits();
        let Some(k) = self.world.science.de.get(&p).copied() else { return };
        let mut ch = self.world.science.chantiers.remove(&k).unwrap();
        let c = Charge::de(&l.iter().map(|x| (substances::de(x.0), x.1)).collect::<Vec<_>>(), t);
        ch.m.charger(p, c, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
        if feu {
            ch.m.avancer(0.1, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
            ch.m.allumer(p);
        }
        ch.m.calme = false;
        self.world.science.chantiers.insert(k, ch);
    }

    /// Un bas fourneau et sa malachite, un reverbere et sa galene, un four a chaux, une meule de bois ; un bac ou l'eau se
    /// decompose, un bac ou le cuivre s'affine, un creuset de bronze fondu au-dessus de son moule.
    pub(crate) fn batir_vitrine_chimie(&mut self, o: P3) {
        use sc::exemples as ex;
        let a = |x: i32, y: i32, z: i32| [o[0] + x, o[1] + y, o[2] + z];
        for z in -3..=14 {
            for x in -9..=9 {
                self.world.ensure((a(x, 0, z)[0] >> 4, a(x, 0, z)[2] >> 4));
                self.world.set(a(x, -1, z), blocks::STONE, 0);
                for y in 0..10 {
                    self.world.set(a(x, y, z), AIR, 0);
                }
            }
        }
        let (fourneau, reverbere, chaux, meule) = (a(-8, 0, 8), a(-4, 0, 8), a(1, 0, 8), a(6, 0, 8));
        self.poser_montage(fourneau, ex::bas_fourneau(4));
        self.poser_montage(reverbere, ex::reverbere());
        self.poser_montage(chaux, ex::four_a_chaux());
        // Le bois s'entasse avant que le dome ne ferme.
        self.poser_montage(meule, vec![([0, 0, 0], ex::meule(), 0)]);
        self.garnir_piece(meule, &[("bois", 120.0)], 290.0, false);
        self.poser_montage(meule, vec![([0, 1, 0], ex::dome(), 0)]);
        let (eau, cuivre, moule) = (a(-6, 0, 2), a(7, 0, 2), a(2, 0, 2));
        for (p, plan) in [(eau, ex::bac_a_eau()), (cuivre, ex::bac_d_affinage())] {
            self.poser_montage(p, vec![([0, 0, 0], plan, 0)]);
            for (x, z) in [(1, 0), (1, 1), (-1, 1), (-1, 0)] {
                self.world.set(add(p, [x, 0, z]), blocks::WIRE, 0);
            }
            // Un panneau, et non une batterie : son courant se borne tout seul, ou les fils fondraient.
            self.world.set(add(p, [0, 0, 1]), blocks::SUNDIAL, 0);
        }
        self.poser_montage(moule, ex::coulee());
        self.world.set(a(0, 0, -1), ap::ATELIER, 1);
        self.garnir_piece(fourneau, &[("carbone", 8.0)], 1400.0, true);
        self.garnir_piece(fourneau, &[("malachite", 6.0), ("silice", 0.6)], 290.0, false);
        self.garnir_piece(reverbere, &[("carbone", 8.0)], 1400.0, true);
        self.garnir_piece(add(reverbere, [1, 0, 0]), &[("galene", 30.0), ("argentite", 0.06)], 290.0, false);
        self.garnir_piece(chaux, &[("carbone", 14.0)], 1200.0, true);
        self.garnir_piece(chaux, &[("calcaire", 40.0)], 290.0, false);
        self.garnir_piece(meule, &[], 290.0, true);
        for (p, l) in [(eau, vec![("soude", 60.0)]), (cuivre, vec![("sulfate_cuivre", 80.0), ("acide_sulfurique", 60.0), ("cuivre", 150.0), ("argent", 1.5)])] {
            let k = self.world.science.de[&p];
            let mut ch = self.world.science.chantiers.remove(&k).unwrap();
            ch.m.verser(p, 850.0, 290.0, &Autour { srv: self, milieux: &ch.milieux, pression: ch.pression });
            self.world.science.chantiers.insert(k, ch);
            self.garnir_piece(p, &l, 290.0, false);
        }
        self.garnir_piece(add(moule, [0, 1, 0]), &[("cuivre", 270.0), ("etain", 30.0)], 1450.0, false);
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

/// Un instrument de mesure ?
pub(crate) fn instrument(id: items::Id) -> bool {
    matches!(id, ap::MULTIMETRE | ap::ANALYSEUR | ap::OSCILLOSCOPE)
}

pub(crate) fn etat_de(art: u64, x: &sc::Posee, (angle, vitesse): (f32, f32)) -> Etat {
    Etat { art, temperature: x.temperature.iter().map(|t| *t as f32).collect(), reste: x.reste.iter().map(|t| *t as f32).collect(), casse: x.casse.clone(), angle, vitesse, reprise: x.pleine.then(|| x.reprise.clone()) }
}

/// Ce que font ces pieces : toutes, ou celles ou il se passe quelque chose ; `nom` : la case ou le client les range.
pub(crate) fn vues(m: &Machine, vite: f64, tout: bool, nom: impl Fn(P3) -> P3, garde: impl Fn(&P3) -> bool) -> Vec<PieceVue> {
    let mut list = Vec::new();
    let ordre: Vec<P3> = m.pieces.keys().copied().collect();
    let mut glisses: HashMap<P3, Vec<(u16, u8, f32, f32)>> = HashMap::new();
    for c in &m.fluides.coulisseaux {
        for (k, n) in &c.membres {
            glisses.entry(ordre[*k]).or_default().push((*n as u16, c.axe as u8, c.s as f32, c.v as f32));
        }
    }
    for (p, x) in m.pieces.iter().filter(|x| garde(x.0)) {
        let r = m.rotor(*p).filter(|r| r.bloque.is_none());
        let chaud: Vec<u16> = x.temperature.iter().zip(&x.casse).map(|(t, c)| if *c { 0 } else { t.clamp(1.0, 60000.0) as u16 }).collect();
        let glisses: Vec<(u16, u8, f32, f32)> = glisses.get(p).cloned().unwrap_or_default();
        let eaux: Vec<(u16, f32)> = m.fluides.eaux(*p).into_iter().map(|(c, h)| (c, h as f32)).collect();
        let tas: Vec<TasVu> = m.fluides.tas(*p).into_iter().map(|t| TasVu { case: t.case, morceaux: t.morceaux as f32, bain: t.bain as f32, t: t.t.clamp(1.0, 6e4) as u16, solide: t.solide.map_or(0, |k| k as u8 + 1), fondu: t.fondu.map_or(0, |k| k as u8 + 1), feu: t.feu }).collect();
        if tout || !glisses.is_empty() || !eaux.is_empty() || !tas.is_empty() || r.is_some_and(|r| r.vitesse != 0.0 || r.angle != 0.0) || chaud.iter().any(|t| *t == 0 || *t > 600) {
            list.push(PieceVue { pos: nom(*p), rotor: r.map(|r| (r.axe as u8, [0, 1, 2].map(|k| (r.centre[k] - p[k] as f64) as f32), r.angle as f32, (r.vitesse * vite) as f32)), chaud, glisses, eaux, tas, mets: Vec::new() });
        }
    }
    list
}

/// Un nombre lisible, a trois chiffres.
fn nombre(x: f64) -> String {
    let a = x.abs() * 1.0005;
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
        // Ce que la pompe monte retombe sur le sol de la vitrine : on le compte la ou il sort.
        let (mut monte, mut avant) = (0.0, HashMap::new());
        for _ in 0..500 {
            lance(&mut srv, pompe, 3.14);
            battements(&mut srv, 1);
            for (p, kg) in &srv.world.science.verse {
                let vu = avant.insert(*p, *kg).unwrap_or(0.0);
                monte += if *kg < vu && vu > 0.0 { SEAU - vu + kg } else { kg - vu }.max(0.0);
            }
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
        assert!(!srv.est_un_four(robinet), "un robinet se tourne, il ne s'ouvre pas");
        main(&mut srv, false);
        // Quarante seaux : quatre cents litres.
        for _ in 0..40 {
            srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
            assert!(srv.piece_use(1, cuve, [0, 1, 0]));
            assert_eq!(srv.clients[&1].inv[0].unwrap().id, items::BUCKET);
        }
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

    /// Un four d'un bloc, garni de charbon de bois et allume, trois heures durant : son air le plus chaud, ses braises, la forge posee a
    /// cote, et ou en est arrivee la cuisson de ce que l'on y a mis.
    fn chauffer(plan: Plan, cru: items::Id, fini: items::Id) -> (f64, f64, f64, f64) {
        let (mut srv, c) = labo();
        srv.world.science.budget = f64::INFINITY;
        srv.temps.pas = 0.05 * 144.0;
        srv.poser_montage(c, vec![([0, 0, 0], plan, 0)]);
        srv.relier_circuits();
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let main = |srv: &mut Server, st: Option<Stack>| {
            let j = srv.clients.get_mut(&1).unwrap();
            (j.inv[0], j.sneaking) = (st, false);
            srv.piece_main(1, c, [0, 0, 1], false)
        };
        let charbon = |srv: &Server| srv.tenue(c).map_or(0.0, |t| t.m.fluides.volumes_de(c).iter().filter_map(|v| v.charge.as_deref()).map(|q| q.kg[substances::de("carbone")]).sum::<f64>());
        // Ses registres : l'air et la cheminee ouverts, la porte le temps de charger.
        let regler = |srv: &mut Server, porte: f32| {
            let e = srv.etat_four(c).unwrap();
            for r in &e.reglages {
                let k = if e.role(r) == shared::postes::Role::Porte { porte } else { 1.0 };
                srv.geste_au_four(1, c, shared::postes::Geste::Regler { quoi: r.quoi, v: e.pour_ouvrir(r, k) });
            }
        };
        srv.eveiller_le_four(c);
        regler(&mut srv, 1.0);
        battements(&mut srv, 20);
        assert!(main(&mut srv, Some(Stack::new(items::CHARCOAL, 1))));
        battements(&mut srv, 3);
        assert!(main(&mut srv, Some(Stack::new(items::LIGHTER, 1))), "il prend");
        let (mut air, mut coeur, mut forge, mut cuit, mut pose) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, false);
        for n in 0..1600 {
            srv.tick += 1;
            if n % 10 == 0 && charbon(&srv) < 8.0 {
                main(&mut srv, lots::objet(substances::de("carbone") as u64 + 1, 2.0));
            }
            battements(&mut srv, 1);
            srv.tick_cuissons();
            let t = srv.chaleur_du_four(c).unwrap().1;
            (air, coeur, forge) = (air.max(t), coeur.max(srv.braises_du_four(c)), forge.max(srv.feu_pres(add(c, [2, 0, 0]))));
            if n == 40 {
                regler(&mut srv, 0.0);
            }
            if n % 400 == 399 {
                let e = srv.etat_four(c).unwrap();
                println!("{n} : {:?} ; creux {:?} ; {:.0} W, tire {:.1} Pa, place {:?}", e.reglages.iter().map(|r| (e.role(r), e.ouverte(r))).collect::<Vec<_>>(), e.creux.iter().map(|x| (x.t as i32, x.recu as i32, x.gaz.map(|g| (g * 100.0) as i32), x.tas.as_ref().map(|t| (t.t as i32, t.braise)))).collect::<Vec<_>>(), e.watts, e.tirage, e.place);
            }
            if !pose && t > 100.0 {
                pose = main(&mut srv, Some(Stack::new(cru, 1)));
            }
            cuit = srv.world.science.mets.get(&c).into_iter().flatten().filter(|m| shared::cuisson::du(&m.st).is_some()).map(|m| m.fait).fold(cuit, f64::max);
            if cuit < 1.0 && srv.mets_vus(c).iter().any(|m| m.0 == fini) {
                println!("cuit a {t:.0} °C");
                cuit = 1.0;
                srv.clients.get_mut(&1).unwrap().inv[0] = None;
                assert!(main(&mut srv, None));
                assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == fini), "la main le sort");
            }
        }
        assert!(srv.feu_pres(add(c, [5, 0, 0])) < 50.0, "trop loin");
        println!("air {air:.0} °C, braises {coeur:.0} °C, forge {forge:.0} °C, cuit a {:.0} %", 100.0 * cuit);
        (air, coeur, forge, cuit)
    }
    /// A l'heure de la montre : le feu pris, l'air entre par le bas et sort par la cheminee ; la porte que l'on ferme se ferme, et reste fermee.
    #[test]
    fn un_four_tire_et_sa_porte_ferme() {
        use shared::postes::{Geste, Role};
        let (mut srv, c) = labo();
        srv.world.science.budget = f64::INFINITY;
        srv.poser_montage(c, vec![([0, 0, 0], Server::plan_du_four(blocks::FURNACE as items::Id).unwrap(), 0)]);
        srv.relier_circuits();
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.eveiller_le_four(c);
        let regler = |srv: &mut Server, porte: f32| {
            let e = srv.etat_four(c).unwrap();
            for r in &e.reglages {
                let k = if e.role(r) == Role::Porte { porte } else { 1.0 };
                srv.geste_au_four(1, c, Geste::Regler { quoi: r.quoi, v: e.pour_ouvrir(r, k) });
            }
        };
        let porte = |srv: &Server| { let e = srv.etat_four(c).unwrap(); let p = e.porte().copied().unwrap(); e.ouverte(&p) };
        regler(&mut srv, 1.0);
        battements(&mut srv, 60);
        assert!(porte(&srv) > 0.95, "elle s'ouvre : {}", porte(&srv));
        for (case, st) in [(0, Stack::new(items::CHARCOAL, 1)), (1, Stack::new(items::LIGHTER, 1))] {
            srv.clients.get_mut(&1).unwrap().inv[case] = Some(st);
        }
        srv.geste_au_four(1, c, Geste::Mettre { case: 0, part: shared::postes::Part::Tout, ou: shared::postes::FOYER });
        srv.geste_au_four(1, c, Geste::Agir { quoi: shared::postes::ALLUMER, force: 1.0, x: 0.0, y: 0.0 });
        srv.temps.pas = 0.05 * 60.0;
        battements(&mut srv, 200);
        srv.temps.pas = 0.05;
        regler(&mut srv, 0.0);
        battements(&mut srv, 200);
        assert!(porte(&srv) < 0.05, "elle reste fermee : {}", porte(&srv));
        let e = srv.etat_four(c).unwrap();
        assert!(e.tirage > 0.5, "{} Pa", e.tirage);
    }
    /// Le four, le gril du catalogue, tout juste poses, s'ouvrent d'un clic droit.
    #[test]
    fn un_four_s_ouvre_d_un_clic() {
        for (b, dim) in [(blocks::FURNACE, None), (blocks::SMOKER, None), (blocks::FURNACE, Some(shared::terre::GLOBE))] {
            let (mut srv, c) = labo();
            srv.dim = dim.unwrap_or(srv.dim);
            srv.world.set(c, b, 0);
            assert!(srv.refaire_four(c, b, 0));
            let (tx, _rx) = mpsc::channel();
            let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
            cl.ready = true;
            srv.clients.insert(1, cl);
            battements(&mut srv, 20);
            srv.piece_use(1, c, [0, 0, 1]);
            assert!(srv.devant.contains_key(&1), "{} ne s'ouvre pas", items::name(b as items::Id));
        }
    }
    /// Un four froid dont on tire la porte reste a l'air du dehors.
    #[test]
    fn un_four_froid_reste_froid() {
        let (mut srv, c) = labo();
        srv.world.set(c, blocks::FURNACE, 0);
        assert!(srv.refaire_four(c, blocks::FURNACE, 0));
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        battements(&mut srv, 20);
        srv.piece_use(1, c, [0, 0, 1]);
        let ecart = |srv: &Server| {
            let e = srv.etat_four(c).unwrap();
            e.creux.iter().map(|x| (x.recu - e.dehors).abs()).fold(0.0, f32::max)
        };
        assert!(ecart(&srv) < 1.0);
        let porte = srv.etat_four(c).unwrap().reglages[0].quoi;
        for k in 1..=10 {
            srv.geste_au_four(1, c, shared::postes::Geste::Regler { quoi: porte, v: k as f32 / 10.0 });
            battements(&mut srv, 2);
        }
        battements(&mut srv, 100);
        assert!(ecart(&srv) < 2.0, "{}", ecart(&srv));
    }
    /// De toutes les pieces des vitrines, celles qui s'ouvrent comme un four ont une sole ; ni les tuyaux, ni les robinets.
    #[test]
    fn un_tuyau_n_est_pas_un_four() {
        let (mut oui, mut non) = (Vec::new(), Vec::new());
        for p in sc::exemples::tous() {
            let (mut srv, c) = labo();
            let nom = p.nom.clone();
            srv.poser_montage(c, vec![([0, 0, 0], p, 0)]);
            srv.relier_circuits();
            let sole = srv.avec_machine(c, |m, p, _, _| m.fluides.sole(p)).unwrap_or(0);
            if srv.est_un_four(c) { oui.push(nom) } else if sole > 0 { non.push(format!("{nom} {sole}")) }
        }
        println!("s'ouvrent : {oui:?}\nne s'ouvrent pas : {non:?}");
        assert!(["Bas de four à tuyère", "Brasero", "Cuve", "Moule à lingot"].iter().all(|n| oui.iter().any(|x| x == n)), "{oui:?}");
        assert!(oui.iter().all(|n| !["uyau", "obinet", "oude", "piston", "lapet", "parleur", "Aile"].iter().any(|x| n.contains(x))), "{oui:?}");
    }
    /// Un gril d'avant devient un vrai four des qu'une tremie le touche : elle le garnit et le nourrit, celle du dessous en tire le cuit.
    #[test]
    fn une_tremie_sert_un_vrai_four() {
        let (mut srv, c) = labo();
        srv.world.set(c, blocks::FURNACE, 0);
        srv.world.furnaces.insert(c, crate::world::Furnace { input: Some(Stack::new(items::RAW_FISH, 2)), ..Default::default() });
        let viande = Stack::new(items::RAW_MEAT, 1);
        srv.tick_furnaces();
        assert_eq!(srv.world.bloc_de(c), ap::PIECE);
        assert!(srv.world.furnaces.is_empty() && srv.drops.iter().any(|d| d.stack.id == items::RAW_FISH && d.stack.n == 2), "il rend ce qu'il tenait");
        srv.relier_circuits();
        assert!(srv.insert_into(c, viande, [0, -1, 0]), "la viande");
        assert!(srv.insert_into(c, Stack::new(items::CHARCOAL, 1), [1, 0, 0]), "le charbon");
        assert!(!srv.insert_into(c, Stack::new(items::CHARCOAL, 1), [1, 0, 0]), "le foyer est garni : la tremie attend");
        assert_eq!((srv.mets_vus(c), srv.hopper_source(c)), (vec![(items::RAW_MEAT, 1)], Some(None)));
        let cuit = Stack::new(items::COOKED_MEAT, 1);
        srv.world.science.mets.get_mut(&c).unwrap()[0].st = cuit;
        assert_eq!(srv.hopper_source(c), Some(Some(cuit)));
        srv.hopper_take(c, cuit);
        assert_eq!((srv.mets_vus(c), srv.hopper_source(c)), (vec![], Some(None)));
    }
    /// Les fours du catalogue, tels qu'on les batit : ils tirent. En pierre, la terre cuit et les braises suffisent au fer ; le meme en brique,
    /// qui garde sa chaleur, monte bien plus haut ; au-dessus du gril ouvert, un repas dore sans noircir.
    #[test]
    fn les_fours_des_schemas_cuisent_et_forgent() {
        let de = |b: blocks::B| Server::plan_du_four(b as items::Id).unwrap();
        let mut brique = de(blocks::FURNACE);
        let (argile, cuite) = (sc::matieres::rang("argile").unwrap(), sc::matieres::rang("brique").unwrap());
        brique.corps.iter_mut().filter(|c| c.matiere == argile).for_each(|c| c.matiere = cuite);
        let [pierre, brique, gril] = std::thread::scope(|s| [(de(blocks::FURNACE), items::NENDO_BALL, items::KAWARA_HEN), (brique, items::NENDO_BALL, items::KAWARA_HEN), (de(blocks::SMOKER), items::RAW_MEAT, items::COOKED_MEAT)].map(|(p, a, b)| s.spawn(move || chauffer(p, a, b))).map(|h| h.join().unwrap()));
        assert!(pierre.3 > 0.05 && gril.3 == 1.0, "{pierre:?} {brique:?} {gril:?}");
        assert!(pierre.0 > 650.0 && pierre.2 >= shared::ateliers::FORGEABLE, "{pierre:?}");
        assert!(brique.0 > pierre.0 + 40.0 && brique.2 > 950.0, "{brique:?} {pierre:?}");
    }

    /// Un joueur, un sac de charbon, du minerai, un briquet : le four va a l'heure du soleil, le cuivre s'y fait, la main le sort,
    /// l'atelier le prend au kilo. Rien ne se perd en chemin, ni a la sauvegarde.
    #[test]
    fn un_four_dans_le_monde() {
        let (mut srv, c) = labo();
        srv.world.science.budget = f64::INFINITY;
        let bas = [c[0], c[1], c[2]];
        srv.poser_montage(bas, sc::exemples::bas_fourneau(4));
        let haut = add(bas, [0, 4, 0]);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.0]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let main = |srv: &mut Server, st: Option<Stack>, p: P3, accroupi: bool| {
            let c = srv.clients.get_mut(&1).unwrap();
            (c.inv[0], c.sneaking) = (st, accroupi);
            srv.piece_main(1, p, [0, 0, -1], accroupi)
        };
        let kilos = |srv: &Server, mot: &str| srv.clients[&1].inv.iter().flatten().filter(|s| s.id == ap::LOT).filter_map(|s| Some(lots::masse(s.art) * lots::compo(s.art)?.iter().filter(|x| x.0 as usize == substances::de(mot)).map(|x| x.1).sum::<f64>())).sum::<f64>();
        // Un charbon de bois en tient quarante-quatre kilos : le four en prend cinq, la main garde le reste.
        assert!(main(&mut srv, Some(Stack::new(items::CHARCOAL, 2)), haut, false));
        assert_eq!(srv.clients[&1].inv[0].map(|s| (s.id, s.n)), Some((items::CHARCOAL, 1)));
        // (Deux charbons font deja quatre-vingt-huit kilos : ce que le corps ne tient pas du reste est par terre.)
        let reste = srv.clients[&1].inv.iter().flatten().copied().chain(srv.drops.iter().map(|d| d.stack)).filter(|s| s.id == ap::LOT).map(|s| lots::masse(s.art)).sum::<f64>()
            + srv.world.tas.l.values().filter(|t| t.de.id == ap::LOT).map(|t| t.kg).sum::<f64>();
        assert!((reste - (lots::brut(items::CHARCOAL).unwrap().0 - 5.0)).abs() < 0.011, "{reste}");
        battements(&mut srv, 3);
        assert!(main(&mut srv, Some(Stack::new(items::FLINT, 1)), bas, false), "il prend");
        let etat = |srv: &Server| {
            let ch = &srv.world.science.chantiers[&srv.world.science.de[&bas]];
            let t = ch.m.fluides.volumes_de(bas).iter().filter_map(|v| v.charge.as_deref()).map(|c| (c.t, c.kg[substances::de("cuivre")], c.kg[substances::de("carbone")])).next().unwrap_or_default();
            (ch.vite, t)
        };
        // Quatre heures de four, cent quarante-quatre fois plus vite.
        let malachite = Stack::new(shared::planete::mineraux::objet(shared::planete::mineraux::rang("malachite").unwrap()), 1);
        assert!(lots::brut(malachite.id).is_some());
        let (mut mis, mut vite) = (0.0, 0.0f64);
        for n in 0..1100 {
            let (_, (_, _, charbon)) = etat(&srv);
            if n % 8 == 0 && charbon < 12.0 {
                let lot = lots::objet(substances::de("carbone") as u64 + 1, 2.0);
                main(&mut srv, lot, haut, false);
                if n > 250 && n < 800 {
                    let lot = lots::objet(substances::de("malachite") as u64 + 1, 1.5);
                    main(&mut srv, lot, haut, false);
                    mis += 1.5;
                }
            }
            battements(&mut srv, 1);
            vite = vite.max(etat(&srv).0);
            if n == 150 {
                let e = etat(&srv);
                assert!(e.1 .0 > 1100.0 && meta(&srv, bas) & 15 > 3, "{e:?}");
            }
        }
        let (_, (t, cu, _)) = etat(&srv);
        println!("x{vite:.0} ; {t:.0} K ; {cu:.1} kg de cuivre de {mis:.1} kg de malachite");
        assert!((130.0..145.0).contains(&vite), "un jour y dure dix minutes");
        assert!(cu > 0.75 * mis * 0.5748, "{cu}");
        // L'analyseur le dit, et chaque phrase a ses trois langues.
        let (l, _) = srv.analyser(bas);
        println!("{}", l.join("\n"));
        assert!(l.iter().any(|x| x.contains("Cuivre") && x.contains("fondu")) && l.iter().any(|x| x.contains("CO₂")) && l.iter().any(|x| x.contains("→")));
        for x in l.iter().filter(|x| x.contains(" : ")) {
            assert!(shared::usa::dits::traduire(x, 1, &|_| None).is_some(), "{x}");
        }
        // Trop chaud pour la main ; sauve et relu, tout y est.
        main(&mut srv, None, bas, true);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Info { text } if text.contains("fondu"))));
        let k = srv.world.science.de[&bas];
        let ch = srv.world.science.chantiers.get_mut(&k).unwrap();
        let avant = ch.m.fluides.inventaire();
        let reprises = ch.m.reprises();
        for (p, r) in ch.m.pieces.keys().zip(reprises) {
            let b = bincode::serialize(&garder_creux(*p, r.clone())).unwrap();
            let (q, relu) = rendre_creux(bincode::deserialize(&b).unwrap());
            assert_eq!((*p, r.contenus.len(), r.glisses), (q, relu.contenus.len(), relu.glisses));
            for (x, y) in r.contenus.iter().zip(&relu.contenus) {
                assert!((x.u - y.u).abs() < 1e-6 && x.gaz == y.gaz && x.charge.as_ref().map(|c| c.kg.clone()) == y.charge.as_ref().map(|c| c.kg.clone()));
                assert!(x.charge.iter().zip(&y.charge).all(|(a, b)| (a.t - b.t).abs() < 1.0));
            }
        }
        // Un fil pose contre lui refait tout son circuit.
        srv.world.set(add(bas, [1, 0, 0]), WIRE, 0);
        srv.relier_circuits();
        assert_ne!(srv.world.science.de[&bas], k);
        let apres = srv.world.science.chantiers[&srv.world.science.de[&bas]].m.fluides.inventaire();
        assert!((avant.0.iter().sum::<f64>() - apres.0.iter().sum::<f64>()).abs() < 0.05, "{avant:?} {apres:?}");
        // On le laisse mourir : le cuivre se fige, la main le sort, l'atelier le prend.
        for n in 0..3000 {
            battements(&mut srv, 1);
            if n % 50 == 0 && etat(&srv).1 .0 < 1000.0 {
                break;
            }
        }
        srv.clients.get_mut(&1).unwrap().inv.iter_mut().for_each(|s| *s = None);
        for _ in 0..12 {
            main(&mut srv, None, bas, true);
            let st = srv.clients.get_mut(&1).unwrap().inv[0].take();
            if let Some(st) = st {
                srv.donner_lot(1, st);
                let c = srv.clients.get_mut(&1).unwrap();
                // Le premier emplacement est la main.
                if let (Some(s), Some(v)) = (c.inv[0], c.inv.iter().skip(1).position(|s| s.is_none())) {
                    (c.inv[0], c.inv[v + 1]) = (None, Some(s));
                }
            }
        }
        let pris = kilos(&srv, "cuivre");
        println!("{pris:.2} kg de cuivre en main : {:?}", srv.clients[&1].inv.iter().flatten().filter_map(|s| Some(lots::nommer(&*lots::compo(s.art)?))).collect::<Vec<_>>());
        assert!((pris - cu).abs() < 0.1 * cu + 0.2, "{pris} {cu}");
        srv.world.set(at(c, 5, 5), ap::ATELIER, 0);
        let mut plan = Plan::nouveau("barreau");
        plan.remplir(sc::plan::Corps::massif(sc::matieres::rang("cuivre").unwrap()), |q| q[0] < 8 && q[1] == 7 && q[2] == 7);
        srv.atelier_msg(1, at(c, 5, 5), &plan.ecrire(), 1);
        let coute = sc::volumes(&plan)[0].1 * 8960.0;
        assert!((pris - kilos(&srv, "cuivre") - coute).abs() < 0.03, "un barreau de {coute:.1} kg : {}", kilos(&srv, "cuivre"));
        // Un four casse rend ce qu'il tenait encore.
        srv.garnir_piece(bas, &[("plomb", 7.0)], 290.0, false);
        srv.world.set(bas, AIR, 0);
        srv.relier_circuits();
        assert!(srv.drops.iter().any(|d| d.stack.id == ap::LOT && lots::masse(d.stack.art) > 6.9), "{:?}", srv.drops.iter().map(|d| d.stack).collect::<Vec<_>>());
    }

    /// La vitrine de la chimie : l'eau se decompose, le bronze coule dans son moule, la chaux, le plomb et le charbon se font.
    #[test]
    fn la_vitrine_de_la_chimie_vit() {
        let (mut srv, c) = labo();
        srv.world.science.budget = f64::INFINITY;
        srv.time = 0.25;
        srv.batir_vitrine_chimie(c);
        let a = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z];
        battements(&mut srv, 5);
        for p in [a(-6, 0, 2), a(7, 0, 2)] {
            let (l, _) = srv.analyser(p);
            println!("{}\n", l.join("\n"));
            assert!(l.iter().filter(|x| x.starts_with("Électrode")).count() > 1);
        }
        battements(&mut srv, 195);
        let kg = |srv: &Server, p: P3, mot: &str| srv.world.science.chantiers[&srv.world.science.de[&p]].m.fluides.volumes_de(p).iter().filter_map(|v| v.charge.as_deref()).map(|c| c.kg[substances::de(mot)]).sum::<f64>();
        for p in [a(-8, 0, 8), a(-3, 0, 8), a(1, 0, 8), a(6, 0, 8), a(-6, 0, 2), a(7, 0, 2), a(2, 0, 2)] {
            let (l, _) = srv.analyser(p);
            println!("{}\n", l.join("\n"));
            assert!(l.len() > 4);
        }
        assert!(srv.drops.is_empty(), "rien ne deborde");
        assert!(kg(&srv, a(2, 0, 2), "cuivre") > 200.0, "le bronze a coule");
        assert!(kg(&srv, a(1, 0, 8), "chaux") > 3.0, "la chaux");
        assert!(kg(&srv, a(-3, 0, 8), "plomb") + kg(&srv, a(-3, 0, 8), "litharge") > 2.0, "la galene grille");
        assert!(kg(&srv, a(6, 0, 8), "carbone") > 20.0, "le charbon de bois");
        let depot: f64 = srv.world.science.chantiers[&srv.world.science.de[&a(7, 0, 2)]].m.pieces[&a(7, 0, 2)].depots.values().map(|c| c.masse()).sum();
        assert!(depot > 0.02, "le cuivre affine : {depot}");
        assert!(srv.world.science.chantiers.len() >= 7, "chacun son horloge");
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
        // Qui la devisse allumee, mains nues, prend cent vingt volts ; une batterie de douze volts ne se sent pas.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, Vec3::new(at(c, 0, 2)[0] as f64 + 0.5, at(c, 0, 2)[1] as f64, at(c, 0, 2)[2] as f64 + 0.5).into());
        (cl.ready, cl.dim, cl.mode) = (true, srv.dim, shared::rules::SURVIVAL);
        srv.clients.insert(77, cl);
        assert!(!srv.electrocuter(77, at(c, 0, -3)) && srv.clients[&77].hp == 20.0);
        assert!(srv.electrocuter(77, at(c, 0, 0)));
        assert!(srv.clients[&77].hp < 5.0, "{}", srv.clients[&77].hp);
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
        // De quoi payer, au kilo : les chutes reviennent.
        for (k, (m, kg)) in sc::cout(&plan, 2).into_iter().enumerate() {
            let (id, un) = shared::commands::all_items().into_iter().find_map(|id| Some((id, sc::vaut(m, &Stack::new(id, 1))?))).unwrap();
            srv.clients.get_mut(&1).unwrap().inv[k] = Some(Stack::new(id, (kg / un).ceil().min(64.0) as u8));
        }
        srv.atelier_msg(1, c, &plan.ecrire(), 2);
        // (Le sac deborde de matieres : elles se posent devant soi.)
        let neufs = |srv: &Server| srv.clients[&1].inv.iter().flatten().copied().chain(srv.par_terre()).filter(|s| s.id == ap::PIECE as items::Id).collect::<Vec<_>>();
        let st = neufs(&srv);
        assert_eq!((st.len(), st[0].id, st[0].n), (1, ap::PIECE as items::Id, 2), "{:?}", srv.clients[&1].inv);
        assert_eq!(srv.plans[&st[0].art].plan.nom, "Le mien");
        // Un plan illisible, ou vide, ne donne rien.
        srv.atelier_msg(1, c, &[1, 2, 3], 1);
        srv.atelier_msg(1, c, &Plan::default().ecrire(), 1);
        assert_eq!(neufs(&srv).len(), 1);
    }

    /// Tout le chemin, sans un gramme de metal au depart : la main, l'etabli, le kamado, l'atelier, le vrai four, le marteau, et
    /// une pioche de fer.
    #[test]
    fn du_minerai_a_la_premiere_pioche() {
        use shared::craft;
        use shared::modeles::demande;
        // Des mains nues au four : le moellon taille, l'etabli de planches, l'atelier, la brique d'argile cuite.
        assert!(demande(STONE as items::Id, COBBLE as items::Id) && demande(blocks::CRAFT as items::Id, PLANKS as items::Id));
        assert!(shared::modeles::de(ap::ATELIER as items::Id).is_some());
        assert_eq!(craft::smelt(items::NENDO_BALL), Some(items::KAWARA_HEN));
        assert!(demande(blocks::BRICK as items::Id, items::KAWARA_HEN));
        // Le four se paie en briques, et rien d'autre.
        let mut inv = vec![Some(Stack::new(blocks::BRICK as items::Id, 64)); 2];
        let montage = sc::exemples::bas_fourneau(5);
        for (_, plan, _) in &montage {
            sc::payer(&mut inv, plan, 1).unwrap_or_else(|m| panic!("{} : {m:?}", plan.nom));
        }
        println!("il reste {} briques sur 128", inv.iter().flatten().map(|s| s.n as u32).sum::<u32>());
        let (mut srv, c) = labo();
        srv.world.science.budget = f64::INFINITY;
        srv.poser_montage(c, montage);
        let haut = add(c, [0, 5, 0]);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.0]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let main = |srv: &mut Server, st: Option<Stack>, p: P3, accroupi: bool| {
            let c = srv.clients.get_mut(&1).unwrap();
            (c.inv[0], c.sneaking) = (st, accroupi);
            srv.piece_main(1, p, [0, 0, -1], accroupi)
        };
        let part = |id: items::Id, kg: f64| lots::objet(lots::apprendre((*lots::brut(id).unwrap().1).clone()), kg);
        main(&mut srv, part(items::CHARCOAL, 5.0), haut, false);
        battements(&mut srv, 3);
        assert!(main(&mut srv, Some(Stack::new(blocks::TORCH as items::Id, 1)), c, false), "une torche l'allume");
        // Trois heures de four, cinq kilos par geste : deux poignees de charbon, une de minerai, quand le lit a baisse.
        let charbon = |srv: &Server| (0..=5).flat_map(|y| srv.world.science.chantiers[&srv.world.science.de[&c]].m.fluides.volumes_de(add(c, [0, y, 0])).iter().filter_map(|v| v.charge.as_deref()).map(|c| c.kg[substances::de("carbone")]).collect::<Vec<_>>()).sum::<f64>();
        let mut lits = 0;
        for n in 0..750 {
            if n % 4 == 0 && n < 600 && charbon(&srv) < 16.0 {
                main(&mut srv, part(items::CHARCOAL, 5.0), haut, false);
                main(&mut srv, part(items::CHARCOAL, 5.0), haut, false);
                if n > 60 {
                    main(&mut srv, part(items::RAW_IRON, 5.0), haut, false);
                    lits += 1;
                }
                srv.clients.get_mut(&1).unwrap().inv.iter_mut().for_each(|s| *s = None);
            }
            battements(&mut srv, 1);
        }
        let etat = |srv: &Server| srv.world.science.chantiers[&srv.world.science.de[&c]].m.fluides.volumes_de(c).iter().filter_map(|v| v.charge.as_deref()).map(|c| (c.t, c.kg[substances::de("fer")])).fold((0.0f64, 0.0), |a, b| (a.0.max(b.0), a.1 + b.1));
        println!("{lits} lits de minerai : {:?}", etat(&srv));
        for n in 0..4000 {
            battements(&mut srv, 1);
            if n % 50 == 0 && etat(&srv).0 < 320.0 {
                break;
            }
        }
        // On vide le bas du four a la main, et l'on forge ce qui en sort.
        srv.clients.get_mut(&1).unwrap().inv.iter_mut().for_each(|s| *s = None);
        let mut lingots = 0;
        for _ in 0..12 {
            main(&mut srv, None, c, true);
            if let Some(st) = srv.clients.get_mut(&1).unwrap().inv[0].take() {
                let f = lots::forger(&st);
                println!("{} : {} -> {:?}", lots::nommer(&lots::compo(st.art).unwrap()), lots::kilos(lots::masse(st.art)), f.map(|f| (items::name(f.0.id), f.0.n)));
                lingots += f.filter(|f| f.0.id == items::IRON_INGOT).map_or(0, |f| f.0.n as u32);
            }
        }
        assert!(lingots >= 5, "{lingots} lingots de fer, {:?}", etat(&srv));
        // Et la pioche se paie de ce fer-la.
        let pioche = shared::modeles::de(items::tool_id(items::PICK, 2)).expect("le schema de la pioche");
        let mut sac = [Some(Stack::new(items::IRON_INGOT, lingots.min(64) as u8)), Some(Stack::new(items::STICK, 16))];
        assert!(shared::sortes::payer(&mut sac, pioche.cout.clone()).is_ok(), "{lingots} lingots ne font pas une pioche : {:?}", pioche.cout);
    }

    /// Le bureau entier dans un vrai monde : l'ecran arrive chez le joueur, ses doigts ecrivent, la lampe s'allume quand le programme
    /// le dit, l'instrument le raconte ; le monde se ferme et se rouvre, et l'ordinateur reprend sa phrase.
    #[test]
    fn un_joueur_tape_sur_son_ordinateur() {
        use sc::informatique::exemples as ie;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-ordinateur-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Le moteur des puces va a l'heure du monde : ici, on l'attend.
        fn vivre(srv: &mut Server, n: usize) {
            for _ in 0..n {
                srv.tick_signal();
                srv.world.science.chantiers.values_mut().for_each(|c| c.m.attendre_les_puces());
            }
        }
        let c = [8, 200, 8];
        let entrer = |srv: &mut Server| {
            let (tx, rx) = std::sync::mpsc::channel();
            let mut j = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 3.5]);
            (j.ready, j.dim, j.name, j.account, j.mode) = (true, srv.dim, "Ada".into(), [1; 16], shared::rules::CREATIVE);
            j.sent.extend((-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z))));
            srv.clients.insert(1, j);
            rx
        };
        let puce = sc::exemples::ordinateur().into_iter().map(|p| Analyse::de(&p).unwrap()).find(|a| a.puces.iter().any(|x| x.dessin.puce.ecran().is_some())).unwrap();
        let ecran = |rx: &std::sync::mpsc::Receiver<ServerMsg>, garde: &mut Vec<String>| {
            let mut n = 0;
            for m in rx.try_iter() {
                if let ServerMsg::Ecran { mots, .. } = m {
                    assert!(mots.len() < 8000, "{}", mots.len());
                    *garde = ie::lire(&puce.puces[0].dessin.puce.deplier_ecran(&mots));
                    n += 1;
                }
            }
            n
        };
        // Une machine chargee laisse moins de pas a l'ordinateur : on attend ce qu'il doit montrer, et non un nombre de pas.
        let montre = |vu: &[String], ligne: &str| vu.iter().any(|l| l == ligne);
        let attendre = |srv: &mut Server, rx: &std::sync::mpsc::Receiver<ServerMsg>, vu: &mut Vec<String>, ligne: &str| {
            let depart = Instant::now();
            while !montre(vu, ligne) {
                assert!(depart.elapsed().as_secs() < 180, "il n'affiche pas {ligne} : {vu:?}");
                vivre(srv, 1);
                ecran(rx, vu);
            }
            println!("{}", vu.join("\n").trim_end());
        };
        let mut srv = Server::new(7, Some(dir.clone()));
        srv.world.ensure((0, 0));
        let rx = entrer(&mut srv);
        srv.batir_vitrine_info(add(c, [0, 0, -4]));
        let o = add(c, [2, 1, -4]);
        let (clavier, lampe) = (add(o, [0, 0, 6]), add(o, [1, 1, 7]));
        let mut vu = Vec::new();
        attendre(&mut srv, &rx, &mut vu, "PRET");
        vivre(&mut srv, 10);
        assert!(ecran(&rx, &mut vu) < 12);
        // Les memes blocs reposes au meme endroit, et une pile neuve plus loin : aucune case n'a deux machines, et l'ecran attend sans
        // un mot de plus.
        srv.batir_vitrine_info(add(c, [0, 0, -4]));
        srv.world.set(add(c, [-3, 3, 5]), blocks::VOLT_BLOCK, 0);
        srv.relier_circuits();
        let mut vues = HashSet::new();
        assert!(srv.world.science.chantiers.values().flat_map(|c| c.arts.keys().chain(c.roles.keys())).all(|p| vues.insert(*p)));
        vivre(&mut srv, 6);
        ecran(&rx, &mut vu);
        let (depart, mut tranquille) = (Instant::now(), 0);
        while tranquille < 6 {
            assert!(depart.elapsed().as_secs() < 180, "l'ecran n'attend pas : {vu:?}");
            vivre(&mut srv, 1);
            tranquille = if ecran(&rx, &mut vu) == 0 && montre(&vu, "PRET") { tranquille + 1 } else { 0 };
        }
        let noms = Analyse::de(&sc::exemples::ordinateur()[6]).unwrap().puces[0].dessin.puce.touches[0].noms.clone();
        let tape = |srv: &mut Server, t: &str| {
            for x in t.chars() {
                let n = match x { '\n' => "Ent".to_string(), ' ' => "Esp".into(), x => x.to_string() };
                srv.toucher_clavier(1, clavier, 1 << noms.iter().position(|q| *q == n).unwrap(), false);
                srv.toucher_clavier(1, clavier, 0, false);
                vivre(srv, 1);
            }
            vivre(srv, 4);
        };
        tape(&mut srv, "SORTIE 1\nAFFICHE 6*7\n");
        attendre(&mut srv, &rx, &mut vu, "42");
        let depart = Instant::now();
        while meta(&srv, lampe) & 15 == 0 {
            assert!(depart.elapsed().as_secs() < 180, "la lampe est eteinte");
            vivre(&mut srv, 1);
        }
        // Un instrument sur le processeur.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::MULTIMETRE, 1));
        srv.mesurer(1, add(o, [0, 0, 1]));
        let lignes = rx.try_iter().find_map(|m| if let ServerMsg::Mesures { lignes, .. } = m { Some(lignes) } else { None }).unwrap();
        println!("{lignes:#?}");
        // Une phrase laissee en plan ; il s'en va ; le monde se ferme.
        tape(&mut srv, "AFFICHE 1+");
        srv.toucher_clavier(1, clavier, 1, false);
        srv.clients.remove(&1);
        vivre(&mut srv, 2);
        assert!(srv.world.science.mains.is_empty());
        srv.save_realm();
        crate::disque::attendre();
        println!("{} octets de puces", std::fs::metadata(dir.join(PUCES)).map_or(0, |m| m.len()));
        drop(srv);
        let mut srv = Server::new(7, Some(dir.clone()));
        srv.world.ensure((0, 0));
        let rx = entrer(&mut srv);
        for p in [clavier, lampe, o] {
            srv.world.science.sales.push(p);
        }
        vivre(&mut srv, 12);
        vu.clear();
        attendre(&mut srv, &rx, &mut vu, "42");
        tape(&mut srv, "1\n");
        // Le doigt qu'il avait sur le 1 en partant a compte.
        attendre(&mut srv, &rx, &mut vu, "12");
        drop(srv);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
