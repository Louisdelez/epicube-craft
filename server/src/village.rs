//! Villageois et commerce, comme ceux de Minecraft 26.3 (Villager, VillagerData, AssignProfessionFromJobSite,
//! ResetProfession, WorkAtPoi, Villager.restock, MerchantMenu) :
//! - chaque maison de village abrite un villageois sans metier ; il prend le poste de travail libre le plus proche a
//!   48 blocs (la liste des lieux `World::pois`), y va et en prend le metier (voir `shared::trade`) ;
//! - le villageois de niveau 1 qui n'a jamais commerce perd son metier si son poste disparait ; l'autre cherche un
//!   poste de son metier ; le bon-a-rien ne travaille jamais ;
//! - de 2 000 a 9 000 ticks, il travaille a son poste : il s'y reassortit, deux fois par jour au plus (la seconde
//!   deux minutes apres la premiere) s'il a vendu ; un jour sans reassort rattrape la demande ;
//! - un echange lui donne l'experience de l'offre et au joueur 3 a 6 points (5 de plus s'il monte de niveau) ; a
//!   10, 70, 150, 250 points, il monte de niveau deux secondes plus tard et gagne deux offres ;
//! - le prix suit la demande, la reputation et le Heros du village (D11k) ;
//! - les ragots (GossipContainer) font la reputation de chaque joueur aupres de chaque villageois : un echange
//!   (+2 commerce), un coup (+25 petit grief), un meurtre vu a 16 blocs (+25 grand grief), une guerison (+20 grande
//!   faveur, +25 petite faveur) ; deux villageois qui se croisent se repetent dix ragots (moins ce qui se perd a la
//!   redite), au plus une fois par minute ; chaque jour, les ragots s'oublient un peu ;
//! - l'emploi du temps (Schedule.VILLAGER_DEFAULT) : libre a 10, au travail a 2 000, au rassemblement a 9 000
//!   (pres du bonsho le plus proche, a 48 blocs, 6 en hauteur), libre a 11 000, au futon a 12 000 jusqu'a l'aube ;
//!   le petit joue de 3 000 a 6 000 et de 10 000 a 12 000 (VILLAGER_BABY) ; chacun prend un futon libre a 48 blocs ;
//!   un coup, la peur, l'aube ou un joueur qui s'y couche le reveillent ;
//! - le bonsho qui sonne (a la main ou par un signal) envoie les villageois a 32 blocs se cacher a leur futon ;
//! - la monnaie est le koban.
use super::*;
use serde::{Deserialize, Serialize};
use shared::blocks::{AIR, GRASS, STONE};
use shared::mobs as mk;
use shared::trade::{self, Metier, Offer};

fn cell(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

/// Distance au-dela de laquelle l'echange s'interrompt : la portee d'interaction (3) et 4 de marge, des yeux du
/// joueur a la boite du marchand (AbstractVillager.stillValid, canInteractWithEntity).
const TRADE_REACH: f64 = 7.0;
/// La recherche d'un poste (AcquirePoi : 48 blocs).
const JOB_RANGE: f64 = 48.0;
/// A cette distance du poste, il y est (WorkAtPoi : 1,73 bloc).
const AT_WORK: f64 = 1.73;
/// L'attente avant de monter de niveau (Villager.updateMerchantTimer).
const LEVEL_DELAY: i32 = 40;

/// Les sortes de ragots (GossipType) et leurs regles : poids dans la reputation, plafond, oubli par jour, perte a
/// la redite.
pub(crate) mod gossip {
    pub(crate) const MAJOR_NEGATIVE: u8 = 0;
    pub(crate) const MINOR_NEGATIVE: u8 = 1;
    pub(crate) const MINOR_POSITIVE: u8 = 2;
    pub(crate) const MAJOR_POSITIVE: u8 = 3;
    pub(crate) const TRADING: u8 = 4;
    pub(crate) const RULES: [(i32, i32, i32, i32); 5] = [(-5, 100, 10, 10), (-1, 200, 20, 20), (1, 25, 1, 5), (5, 20, 0, 20), (1, 25, 2, 20)];
    /// Le nombre de ragots que se repetent deux villageois, et l'attente entre deux bavardages (ticks).
    pub(crate) const SHARED: usize = 10;
    pub(crate) const PAUSE: u64 = 1200;
}

/// Un ragot : ce qu'un villageois sait d'un joueur (la cle de son compte).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Gossip {
    pub(crate) who: String,
    pub(crate) kind: u8,
    pub(crate) value: i32,
}

/// Ce que fait un villageois a cette heure (Schedule.VILLAGER_DEFAULT et VILLAGER_BABY).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Activity {
    Idle,
    Work,
    Meet,
    Rest,
    Play,
}

/// L'activite de l'heure `t` (ticks du jour).
pub(crate) fn activity(t: f64, baby: bool) -> Activity {
    let t = t.rem_euclid(24000.0);
    if !(10.0..12000.0).contains(&t) {
        return Activity::Rest;
    }
    if baby {
        return if (3000.0..6000.0).contains(&t) || t >= 10000.0 { Activity::Play } else { Activity::Idle };
    }
    match t {
        t if (2000.0..9000.0).contains(&t) => Activity::Work,
        t if (9000.0..11000.0).contains(&t) => Activity::Meet,
        _ => Activity::Idle,
    }
}

/// Le bit de l'etat montre qui dit qu'il dort.
pub(crate) const ASLEEP: i16 = 0x80;
/// Le temps qu'il reste cache quand le bonsho a sonne (ticks).
const HIDE: u64 = 600;
/// A cette distance du bonsho, il est au rassemblement (SetWalkTargetFromBlockMemory : 6).
const AT_MEETING: f64 = 6.0;

/// Les postes et les futons tenus pendant le tick des creatures.
#[derive(Default, Clone)]
pub(crate) struct Held {
    pub(crate) jobs: Vec<(u32, [i32; 3])>,
    pub(crate) beds: Vec<(u32, [i32; 3])>,
    /// Ou sont les villageois, au debut du tick.
    pub(crate) at: Vec<(u32, Vec3)>,
    /// Les sieges pris, ou vers lesquels quelqu'un va (voir `commune`). Un joueur assis compte, sous le numero de son siege.
    pub(crate) sieges: Vec<(u32, [i32; 3])>,
}

/// Les cles de `Folk::more` : son type (G7) ; son metier, quand c'est celui d'un autre pays ; la creature de pays qu'il
/// est (un habitant des USA), que gardent le tsukimono et ses enfants.
const K_TYPE: u8 = 11;
const K_METIER: u8 = 12;
const K_CORPS: u8 = 13;

/// Dans la sauvegarde et dans l'etat envoye : « un metier d'un autre pays ».
const DE_PAYS: u8 = 15;

/// La vie d'un villageois d'avant les ragots (VX72).
#[derive(Deserialize)]
pub(crate) struct FolkV72 {
    prof: u8,
    level: u8,
    xp: u32,
    offers: Vec<Offer>,
    job: Option<[i32; 3]>,
    bed: Option<[i32; 3]>,
    restocks: u8,
    last_restock: u64,
    day: u64,
    seed: u64,
    level_up: i32,
}

impl From<FolkV72> for Folk {
    fn from(f: FolkV72) -> Folk {
        Folk { prof: f.prof as Metier, level: f.level, xp: f.xp, offers: f.offers, job: f.job, bed: f.bed, restocks: f.restocks, last_restock: f.last_restock, day: f.day, seed: f.seed, level_up: f.level_up, ..Default::default() }
    }
}

/// La vie d'un villageois : son metier, son niveau, ses offres, son poste. Le tsukimono la garde.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "FolkSave", into = "FolkSave")]
pub(crate) struct Folk {
    pub(crate) prof: Metier,
    pub(crate) level: u8,
    pub(crate) xp: u32,
    pub(crate) offers: Vec<Offer>,
    /// Son poste de travail, et son futon.
    pub(crate) job: Option<[i32; 3]>,
    pub(crate) bed: Option<[i32; 3]>,
    /// Les reassorts du jour, le tick du dernier, le jour ou on les a comptes.
    pub(crate) restocks: u8,
    pub(crate) last_restock: u64,
    pub(crate) day: u64,
    /// Sa graine (le tirage de ses offres).
    pub(crate) seed: u64,
    /// La montee de niveau attendue (ticks), 0 : aucune.
    pub(crate) level_up: i32,
    /// Depuis VX73 : ses ragots, le tick de son dernier bavardage ; ce qu'il porte (8 cases, Villager.inventory),
    /// le tick de son dernier sommeil, celui ou il a vu un golem ; d'autres valeurs a venir.
    pub(crate) gossip: Vec<Gossip>,
    pub(crate) last_gossip: u64,
    pub(crate) pack: Vec<Stack>,
    pub(crate) slept: u64,
    pub(crate) golem_seen: u64,
    pub(crate) more: Vec<(u8, i64)>,
    /// Il dort ; cache jusqu'a ce tick (le bonsho) ; le bonsho de son rassemblement.
    pub(crate) asleep: bool,
    pub(crate) hide: u64,
    pub(crate) meet: Option<[i32; 3]>,
    /// Son partenaire et l'heure de la naissance (voir `nouka`) ; le champ ou va le paysan.
    pub(crate) mate: Option<(u32, u64)>,
    pub(crate) field: Option<[i32; 3]>,
    /// Ce qu'en voient les joueurs (metier et niveau).
    pub(crate) shown: (i16, u32),
    /// Depuis quel tick il marche vers un poste qu'il n'a pas encore pris, et les postes qu'il a renonce a atteindre
    /// (leur place, le tick ou il y repensera).
    pub(crate) en_route: u64,
    pub(crate) renonce: Vec<([i32; 3], u64)>,
    /// Les ticks, passes le heros du village en vue, avant son prochain present (None : 600, le premier).
    pub(crate) gift: Option<i32>,
    /// Amerique (voir `commune`) : le siege ou il passe la soiree, jusqu'a quand il y est assis, son dernier salut.
    pub(crate) porche: Option<[i32; 3]>,
    pub(crate) assis: u64,
    pub(crate) salut: u64,
}
crate::coutures::suit!(Folk: job, bed, meet, field, renonce, porche);

/// La meme vie, telle qu'elle s'ecrit : le metier sur un octet ; celui d'un autre pays, tout entier, dans `more`.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct FolkSave {
    prof: u8,
    level: u8,
    xp: u32,
    offers: Vec<Offer>,
    job: Option<[i32; 3]>,
    bed: Option<[i32; 3]>,
    restocks: u8,
    last_restock: u64,
    day: u64,
    seed: u64,
    level_up: i32,
    gossip: Vec<Gossip>,
    last_gossip: u64,
    pack: Vec<Stack>,
    slept: u64,
    golem_seen: u64,
    more: Vec<(u8, i64)>,
}

impl From<Folk> for FolkSave {
    fn from(f: Folk) -> FolkSave {
        let mut more = f.more;
        more.retain(|(k, _)| *k != K_METIER);
        let court = u8::try_from(f.prof).ok().filter(|p| *p != DE_PAYS);
        if court.is_none() {
            more.push((K_METIER, f.prof as i64));
        }
        FolkSave { prof: court.unwrap_or(DE_PAYS), level: f.level, xp: f.xp, offers: f.offers, job: f.job, bed: f.bed, restocks: f.restocks, last_restock: f.last_restock, day: f.day, seed: f.seed, level_up: f.level_up, gossip: f.gossip, last_gossip: f.last_gossip, pack: f.pack, slept: f.slept, golem_seen: f.golem_seen, more }
    }
}

impl From<FolkSave> for Folk {
    fn from(f: FolkSave) -> Folk {
        let mut more = f.more;
        let loin = more.iter().find(|(k, _)| *k == K_METIER).map(|(_, n)| *n as Metier);
        more.retain(|(k, _)| *k != K_METIER);
        Folk { prof: loin.unwrap_or(f.prof as Metier), level: f.level, xp: f.xp, offers: f.offers, job: f.job, bed: f.bed, restocks: f.restocks, last_restock: f.last_restock, day: f.day, seed: f.seed, level_up: f.level_up, gossip: f.gossip, last_gossip: f.last_gossip, pack: f.pack, slept: f.slept, golem_seen: f.golem_seen, more, ..Default::default() }
    }
}

impl Folk {
    /// Un villageois d'avant les metiers, dont l'age tenait le metier (paysan, pecheur, forgeron, kannushi,
    /// marchand) : il le garde, comme s'il avait deja commerce.
    pub(crate) fn legacy(age: f64) -> Folk {
        let prof = [trade::FARMER, trade::FISHERMAN, trade::TOOLSMITH, trade::CLERIC, trade::FLETCHER][(age.max(0.0) as usize) % 5];
        Folk { prof, level: 1, xp: 1, seed: age.to_bits() ^ 0x51ED, ..Default::default() }
    }

    /// Un villageois de ce metier, de niveau 1.
    pub(crate) fn of(prof: Metier, seed: u64) -> Folk {
        Folk { prof, level: 1, seed, ..Default::default() }
    }

    /// Ce qu'en voient les joueurs : le metier (4 bits), le niveau (3 bits), le sommeil, la tenue de son pays (bits 8
    /// a 10).
    pub(crate) fn state(&self) -> i16 {
        self.prof.min(DE_PAYS as Metier) as i16 | ((self.level.max(1) as i16) << 4) | if self.asleep { ASLEEP } else { 0 } | ((self.vtype() as i16 & 7) << 8)
    }


    /// Un metier qui commerce.
    pub(crate) fn works(&self) -> bool {
        trade::commerce(self.prof)
    }

    /// Son metier si c'est celui d'un autre pays, 0 sinon.
    pub(crate) fn metier_de_pays(&self) -> Metier {
        if self.prof >= shared::registre::PAYS { self.prof } else { 0 }
    }

    /// La creature qu'il est : le villageois du Japon, ou l'habitant d'un autre pays.
    pub(crate) fn corps(&self) -> mk::Espece {
        self.more.iter().find(|(k, _)| *k == K_CORPS).map_or(mk::VILLAGER, |(_, e)| *e as mk::Espece)
    }

    pub(crate) fn set_corps(&mut self, e: mk::Espece) {
        self.more.retain(|(k, _)| *k != K_CORPS);
        if e != mk::VILLAGER {
            self.more.push((K_CORPS, e as i64));
        }
    }

    /// Un ragot de plus sur ce joueur, sous le plafond de sa sorte (GossipContainer.add).
    pub(crate) fn add_gossip(&mut self, who: &str, kind: u8, n: i32) {
        let max = gossip::RULES[kind as usize].1;
        match self.gossip.iter_mut().find(|g| g.who == who && g.kind == kind) {
            Some(g) => g.value = (g.value + n).min(max),
            None => self.gossip.push(Gossip { who: who.to_string(), kind, value: n.min(max) }),
        }
        self.gossip.retain(|g| g.value > 0);
    }

    /// La reputation d'un joueur : la somme de ses ragots, chacun selon son poids.
    pub(crate) fn reputation_of(&self, who: &str) -> i32 {
        self.gossip.iter().filter(|g| g.who == who).map(|g| g.value * gossip::RULES[g.kind as usize].0).sum()
    }

    /// Un jour passe : chaque ragot s'oublie un peu (GossipContainer.decay).
    pub(crate) fn forget(&mut self) {
        for g in self.gossip.iter_mut() {
            g.value -= gossip::RULES[g.kind as usize].2;
        }
        self.gossip.retain(|g| g.value > 0);
    }

    /// Ce qu'il raconte : dix ragots tires au hasard, les plus forts plus souvent (selectGossipsForTransfer), chacun
    /// diminue de ce qui se perd a la redite ; ceux qui tombent sous 2 ne se repetent pas.
    pub(crate) fn tell(&self, rng: &mut shared::util::Rng) -> Vec<Gossip> {
        let weight = |g: &Gossip| (g.value * gossip::RULES[g.kind as usize].0).unsigned_abs() as f64;
        let total: f64 = self.gossip.iter().map(weight).sum();
        let mut told: Vec<Gossip> = Vec::new();
        if total <= 0.0 {
            return told;
        }
        for _ in 0..gossip::SHARED {
            let mut r = rng.d() * total;
            let Some(g) = self.gossip.iter().find(|g| {
                r -= weight(g);
                r < 0.0
            }) else {
                continue;
            };
            if told.iter().any(|t| t.who == g.who && t.kind == g.kind) {
                continue;
            }
            let value = g.value - gossip::RULES[g.kind as usize].3;
            if value >= 2 {
                told.push(Gossip { value, ..g.clone() });
            }
        }
        told
    }

    /// Ce qu'il entend : chaque ragot garde la plus forte des deux versions (mergeValueForTransfer).
    pub(crate) fn hear(&mut self, told: Vec<Gossip>) {
        for t in told {
            match self.gossip.iter_mut().find(|g| g.who == t.who && g.kind == t.kind) {
                Some(g) => g.value = g.value.max(t.value),
                None => self.gossip.push(t),
            }
        }
    }

    /// Ses offres, tirees a la premiere demande (Villager.getOffers) : deux par niveau atteint.
    fn ensure_offers(&mut self, vrai: bool) {
        self.offers.iter_mut().for_each(trade::par_charretee);
        if self.offers.is_empty() && self.works() {
            for level in 1..=self.level.max(1) {
                self.offers.extend(trade::new_offers_of(self.prof, level, self.seed, self.vtype()));
            }
            if vrai {
                Server::offres_vraies(&mut self.offers);
            }
        }
    }

    /// G7 : son type (`trade::villager_type`), garde sous la cle `K_TYPE` (plus un ; rien : pas encore vu).
    pub(crate) fn vtype(&self) -> u8 {
        self.more.iter().find(|x| x.0 == K_TYPE).map_or(trade::VT_PLAINS, |x| (x.1 - 1).max(0) as u8)
    }

    pub(crate) fn typed(&self) -> bool {
        self.more.iter().any(|x| x.0 == K_TYPE)
    }

    pub(crate) fn set_vtype(&mut self, t: u8) {
        self.more.retain(|x| x.0 != K_TYPE);
        self.more.push((K_TYPE, t as i64 + 1));
    }
}

/// L'etat a montrer a qui arrive : le metier et le niveau d'un villageois.
pub(crate) fn shown_state(m: &mobs::Mob) -> Option<i16> {
    (m.kind == mk::VILLAGER).then(|| m.folk.state()).filter(|s| *s > 0)
}

impl Server {
    /// Fait naitre les habitants des maisons que la generation vient de poser : sans metier, ils prendront le poste
    /// de leur maison ; une maison sur douze abrite un bon-a-rien.
    pub(crate) fn settle_villagers(&mut self) {
        for bed in std::mem::take(&mut self.world.new_homes) {
            // Le futon est dans un coin : le villageois apparait au milieu de la piece.
            let coin = Vec3::new(bed[0] as f64 - 1.5, bed[1] as f64, bed[2] as f64 - 1.5);
            let pos = if self.dim == shared::terre::JAPON { coin } else { self.pres_du_lit(bed).unwrap_or(coin) };
            let h = shared::util::hash(bed[0], bed[1], bed[2], self.world.seed);
            let id = self.next_drop;
            // Les gens du pays : la fiche de son sol dit lesquels.
            let corps = self.habitant_ici();
            self.spawn_mob(corps, pos, 0.0, mk::max_hp(mk::VILLAGER));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                // Le pool « villagers » de Minecraft : un simplet, un enfant et dix sans metier sur douze.
                let prof = if h % 12 == 11 { trade::NITWIT } else { trade::NONE };
                m.folk = Folk { prof, seed: h as u64, ..Default::default() };
                m.folk.set_corps(corps);
                if h % 12 == 10 {
                    m.age = -mk::BABY_TIME;
                }
                m.folk.bed = Some(bed);
            }
        }
    }

    /// Ou se tenir debout a cote d'un lit : la case libre la plus proche de son chevet, au meme niveau.
    fn pres_du_lit(&self, bed: [i32; 3]) -> Option<Vec3> {
        let libre = |p: [i32; 3]| self.world.get(p).is_some_and(|(b, _)| b == AIR);
        let mut cases: Vec<[i32; 2]> = (-3..=3).flat_map(|z| (-3..=3).map(move |x| [x, z])).collect();
        cases.sort_by_key(|c| c[0] * c[0] + c[1] * c[1]);
        cases.into_iter().map(|c| [bed[0] + c[0], bed[1], bed[2] + c[1]]).find(|p| libre(*p) && libre([p[0], p[1] + 1, p[2]]) && self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(b, m)| blocks::solid(b, m))).map(|p| Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5))
    }

    /// Les postes que tiennent les villageois et les tsukimono, les futons des villageois, au debut du tick des
    /// creatures.
    pub(crate) fn held(&self) -> Held {
        let folk = || self.mobs.iter().filter(|m| matches!(m.kind, mk::VILLAGER | mk::TSUKIMONO));
        Held {
            jobs: folk().filter_map(|m| m.folk.job.map(|j| (m.id, j))).collect(),
            beds: folk().filter(|m| m.kind == mk::VILLAGER).filter_map(|m| m.folk.bed.map(|j| (m.id, j))).collect(),
            at: folk().filter(|m| m.kind == mk::VILLAGER).map(|m| (m.id, m.pos)).collect(),
            sieges: self.mobs.iter().filter_map(|m| match m.kind {
                mk::VILLAGER => m.folk.porche.map(|p| (m.id, p)),
                mk::ZABUTON => Some((m.id, [m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32])),
                _ => None,
            }).collect(),
        }
    }

    /// Les lieux recenses a `range` blocs de `at` qui remplissent `want`, du plus proche au plus loin.
    fn pois_near(&self, at: Vec3, range: f64, want: impl Fn([i32; 3], blocks::B, u8) -> bool) -> Vec<([i32; 3], f64)> {
        let r = (range / 16.0).ceil() as i32 + 1;
        let (cx, cz) = ((at.x.floor() as i32) >> 4, (at.z.floor() as i32) >> 4);
        let mut out = Vec::new();
        for kz in cz - r..=cz + r {
            for kx in cx - r..=cx + r {
                let Some(list) = self.world.pois.get(&(kx, kz)) else { continue };
                for p in list {
                    let Some((b, m)) = self.world.get(*p) else { continue };
                    let d = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5).distance(at);
                    if d <= range && want(*p, b, m) {
                        out.push((*p, d));
                    }
                }
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }

    /// Le futon libre le plus proche a 48 blocs : son chevet, qu'aucun villageois ne tient et ou nul joueur ne dort.
    pub(crate) fn free_bed(&self, at: Vec3, beds: &[(u32, [i32; 3])]) -> Option<[i32; 3]> {
        self.pois_near(at, JOB_RANGE, |p, b, m| blocks::is_bed(b) && (m & blocks::BED_HEAD != 0 || m & blocks::BED_PAIR == 0) && !beds.iter().any(|h| h.1 == p) && !self.clients.values().any(|c| c.sleeping.is_some_and(|(h, _)| h == p))).first().map(|x| x.0)
    }

    /// Le bonsho le plus proche, a 48 blocs et 6 en hauteur : le rassemblement.
    fn meeting_point(&self, at: Vec3) -> Option<[i32; 3]> {
        self.pois_near(at, JOB_RANGE, |p, b, _| shared::bonsho::est(b) && (p[1] as f64 - at.y).abs() <= 6.0).first().map(|x| x.0)
    }

    /// Le reveil : il se releve sur le pied de son futon.
    pub(crate) fn wake_villager(&self, m: &mut mobs::Mob) {
        m.folk.asleep = false;
        if let Some((_, foot)) = m.folk.bed.and_then(|b| self.bed_halves(b)) {
            m.pos = Vec3::new(foot[0] as f64 + 0.5, foot[1] as f64 + 0.6, foot[2] as f64 + 0.5);
        }
    }

    /// Le bonsho sonne : les villageois a 32 blocs se reveillent et courent se cacher a leur futon.
    pub(crate) fn ring_bell(&mut self, p: [i32; 3]) {
        self.ring_bell_from(p, None);
    }

    /// Le bonsho sonne, frappe sur sa face `n` (hors de la case ; rien : par le signal) : le son dit aussi le sens
    /// du coup (1 a 4, ceux de `DIRS4` ; 0, le sien), pour son balancement.
    pub(crate) fn ring_bell_from(&mut self, p: [i32; 3], n: Option<[i32; 3]>) {
        let dir = n.and_then(|n| shared::signal::DIRS4.iter().position(|d| *d == n)).map_or(0, |k| k as u8 + 1);
        self.sound(p, shared::proto::sound::BONSHO, dir);
        // Des assaillants a portee : il resonne (voir `mobs::raid`).
        self.bell_rung(p);
        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        let until = self.tick + HIDE;
        let mut woken = Vec::new();
        for v in self.mobs.iter_mut().filter(|v| v.kind == mk::VILLAGER && v.pos.distance(at) <= shared::bonsho::HEARING) {
            v.folk.hide = until;
            if v.folk.asleep {
                woken.push(v.id);
            }
        }
        for id in woken {
            if let Some(i) = self.mobs.iter().position(|m| m.id == id) {
                let mut m = self.mobs.swap_remove(i);
                self.wake_villager(&mut m);
                self.mobs.push(m);
            }
        }
    }

    /// Un joueur se couche dans ce futon : le villageois qui y dort se releve.
    pub(crate) fn evict_sleeper(&mut self, head: [i32; 3]) {
        let ids: Vec<u32> = self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.folk.asleep && m.folk.bed == Some(head)).map(|m| m.id).collect();
        for id in ids {
            if let Some(i) = self.mobs.iter().position(|m| m.id == id) {
                let mut m = self.mobs.swap_remove(i);
                self.wake_villager(&mut m);
                m.folk.bed = None;
                self.mobs.push(m);
            }
        }
    }

    /// Le bavardage : deux adultes qui se croisent (a 2,5 blocs) se repetent leurs ragots, une fois par minute au
    /// plus chacun (Villager.gossip).
    pub(crate) fn folk_chat(&mut self) {
        let now = self.tick;
        if now % 20 != 0 {
            return;
        }
        let ready = |m: &mobs::Mob| m.kind == mk::VILLAGER && m.age >= 0.0 && m.hp > 0.0 && !m.dead && !m.folk.asleep && now >= m.folk.last_gossip + gossip::PAUSE;
        let idx: Vec<usize> = (0..self.mobs.len()).filter(|&i| ready(&self.mobs[i])).collect();
        for (k, &i) in idx.iter().enumerate() {
            for &j in &idx[k + 1..] {
                // Au rassemblement, ceux qui entourent le meme bonsho se parlent (SocializeAtBell).
                let (a, b) = (&self.mobs[i], &self.mobs[j]);
                let near_bell = |m: &mobs::Mob, bell: [i32; 3]| m.pos.distance(Vec3::new(bell[0] as f64 + 0.5, bell[1] as f64, bell[2] as f64 + 0.5)) <= AT_MEETING + 1.0;
                let met = a.folk.meet.is_some_and(|bell| a.folk.meet == b.folk.meet && near_bell(a, bell) && near_bell(b, bell));
                if !ready(a) || !ready(b) || (a.pos.distance(b.pos) >= 2.5 && !met) {
                    continue;
                }
                let (mine, theirs) = (self.mobs[i].folk.tell(&mut self.rng), self.mobs[j].folk.tell(&mut self.rng));
                self.mobs[j].folk.hear(mine);
                self.mobs[i].folk.hear(theirs);
                self.mobs[i].folk.last_gossip = now;
                self.mobs[j].folk.last_gossip = now;
                // Et ils se passent la nourriture, le ble et les graines (voir `nouka`).
                self.folk_share(i, j);
                // Puis ils appellent un Nio s'il en manque un (Villager.gossip, spawnGolemIfNeeded a 5).
                let at = self.mobs[i].pos;
                self.summon_nio(at, 5);
            }
        }
    }

    /// Le poste libre le plus proche a 48 blocs (de ce metier si `prof`), qu'aucun autre villageois ne tient.
    fn free_job_site(&self, at: Vec3, f: &Folk, jobs: &[(u32, [i32; 3])]) -> Option<[i32; 3]> {
        let prof = (f.prof != trade::NONE).then_some(f.prof);
        let taken: Vec<[i32; 3]> = jobs.iter().map(|j| j.1).collect();
        let r = (JOB_RANGE / 16.0).ceil() as i32 + 1;
        let (cx, cz) = ((at.x.floor() as i32) >> 4, (at.z.floor() as i32) >> 4);
        let mut best: Option<([i32; 3], f64)> = None;
        for kz in cz - r..=cz + r {
            for kx in cx - r..=cx + r {
                let Some(list) = self.world.pois.get(&(kx, kz)) else { continue };
                for p in list {
                    let Some((b, _)) = self.world.get(*p) else { continue };
                    let Some(site_prof) = trade::profession_of_site(b) else { continue };
                    // Dans une ville d'Amerique, un tonneau n'est qu'un tonneau.
                    let decor = b == blocks::TARU && f.corps() != mk::VILLAGER;
                    if decor || prof.is_some_and(|q| q != site_prof) || taken.contains(p) || f.renonce.iter().any(|r| r.0 == *p) {
                        continue;
                    }
                    let d = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5).distance(at);
                    if d <= JOB_RANGE && best.is_none_or(|b| d < b.1) {
                        best = Some((*p, d));
                    }
                }
            }
        }
        best.map(|b| b.0)
    }

    /// Ouvre la fenetre d'echange avec un villageois, s'il commerce (le petit, le sans-metier et le bon-a-rien
    /// secouent la tete).
    pub(crate) fn open_trade(&mut self, id: u32, mob: u32) {
        if self.mobs.iter().any(|m| m.id == mob && m.kind == mk::GYOSHONIN) {
            return self.trader_open(id, mob);
        }
        let vrai = self.sur_la_terre();
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && m.kind == mk::VILLAGER) else { return };
        m.folk.ensure_offers(vrai);
        if m.age < 0.0 || !m.folk.works() || m.folk.offers.is_empty() {
            let at = cell(m.pos);
            self.sound(at, shared::proto::sound::FOLK, 0);
            return;
        }
        self.open_window(id, Win::Trade(mob));
        self.send_trades(id, mob);
    }

    /// Envoie au joueur les offres du villageois, a ses prix.
    pub(crate) fn send_trades(&mut self, id: u32, mob: u32) {
        let cours = self.cours_chez(mob);
        let (Some(c), Some(m)) = (self.clients.get(&id), self.mobs.iter().find(|m| m.id == mob)) else { return };
        let (rep, hero) = (self.reputation(m, id), self.hero_level(id));
        // Le gyoshonin n'a ni reputation, ni Heros, ni niveau (voir `gyoshonin`).
        let (rep, hero) = if m.kind == mk::GYOSHONIN { (0, 0) } else { (rep, hero) };
        self.dire_autour(id, cell(m.pos), false);
        let offers = m.folk.offers.iter().map(|o| trade::Shown { cost: Stack { n: o.price_au_cours(rep, hero, cours), ..o.cost }, cost2: o.cost2, out: o.out, base: o.cost.n, sold_out: o.sold_out() }).collect();
        if m.kind == mk::GYOSHONIN {
            c.send(ServerMsg::Trades { title: "Gyōshōnin".to_string(), level: 0, xp: [0, 0, 0], offers });
            return;
        }
        let lvl = m.folk.level.max(1);
        let lo = trade::LEVEL_XP[(lvl - 1) as usize];
        let hi = trade::LEVEL_XP.get(lvl as usize).copied().unwrap_or(lo);
        let title = format!("{} - {}", trade::profession_name(m.folk.prof), trade::niveau(m.folk.prof, lvl));
        c.send(ServerMsg::Trades { title, level: lvl, xp: [m.folk.xp, lo, hi], offers });
    }

    /// La reputation d'un joueur aupres d'un villageois : ce que disent ses ragots.
    pub(crate) fn reputation(&self, m: &mobs::Mob, id: u32) -> i32 {
        self.clients.get(&id).map_or(0, |c| m.folk.reputation_of(&mobs::compagnons::owner_key(&c.account)))
    }

    /// Un villageois frappe par un joueur s'en souvient (VILLAGER_HURT) et se fache (des nuages rouges).
    pub(crate) fn villager_hurt(&mut self, mob: u32, by: u32) {
        let Some(key) = self.clients.get(&by).map(|c| mobs::compagnons::owner_key(&c.account)) else { return };
        let Some(v) = self.mobs.iter_mut().find(|v| v.id == mob && v.kind == mk::VILLAGER) else { return };
        v.folk.add_gossip(&key, gossip::MINOR_NEGATIVE, 25);
        let at = cell(v.pos);
        self.sound(at, shared::proto::sound::FOLK, 5);
    }

    /// Un villageois tue par un joueur : ceux qui l'ont vu, a 16 blocs, s'en souviennent (VILLAGER_KILLED).
    pub(crate) fn villager_murdered(&mut self, at: Vec3, by: u32) {
        let Some(key) = self.clients.get(&by).map(|c| mobs::compagnons::owner_key(&c.account)) else { return };
        for v in self.mobs.iter_mut().filter(|v| v.kind == mk::VILLAGER && !v.dead && v.hp > 0.0 && v.pos.distance(at) <= 16.0) {
            v.folk.add_gossip(&key, gossip::MAJOR_NEGATIVE, 25);
        }
    }

    /// Le niveau du Heros du village de ce joueur (D11k).
    pub(crate) fn hero_level(&self, id: u32) -> u8 {
        self.clients.get(&id).and_then(|c| c.effects.get(shared::effects::HERO_OF_THE_VILLAGE)).map_or(0, |e| e.amp + 1)
    }

    /// Le villageois avec qui ce joueur commerce est-il toujours la, a portee ?
    pub(crate) fn trade_partner(&self, c: &Client) -> Option<u32> {
        let Win::Trade(mob) = c.window else { return None };
        let m = self.mobs.iter().find(|m| m.id == mob && matches!(m.kind, mk::VILLAGER | mk::GYOSHONIN) && m.hp > 0.0)?;
        let (hw, h) = m.dims();
        let e = c.eye();
        let p = c.chez_lui(m.pos);
        let near = Vec3::new(e.x.clamp(p.x - hw, p.x + hw), e.y.clamp(p.y, p.y + h), e.z.clamp(p.z - hw, p.z + hw));
        (c.dim == self.dim && e.distance(near) <= TRADE_REACH).then_some(mob)
    }

    /// Ce que vaut le grain dans le village de cet habitant (voir `vivres`).
    fn cours_chez(&mut self, mob: u32) -> f64 {
        let Some(p) = self.mobs.iter().find(|m| m.id == mob && m.kind != mk::GYOSHONIN && m.folk.offers.iter().any(|o| shared::aliments::cereale(o.cost.id) || shared::aliments::cereale(o.out.id))).map(|m| m.pos) else { return 1.0 };
        self.cours_du_grain([p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32])
    }
    /// Conclut l'offre numero `index` si le joueur a de quoi payer et qu'elle n'est pas epuisee.
    pub(crate) fn trade(&mut self, id: u32, index: u8) {
        let Some(c) = self.clients.get(&id) else { return };
        let Some(mob) = self.trade_partner(c) else { return };
        let cours = self.cours_chez(mob);
        let Some(m) = self.mobs.iter().find(|m| m.id == mob) else { return };
        let Some(offer) = m.folk.offers.get(index as usize).copied() else { return };
        if offer.sold_out() {
            return;
        }
        let peddler = m.kind == mk::GYOSHONIN;
        let price = if peddler { offer.price(0, 0) } else { offer.price_au_cours(self.reputation(m, id), self.hero_level(id), cours) };
        let at = m.pos;
        // Ce qui est trop lourd pour un sac se paie de la charrette, ou du tas verse devant l'etal.
        let mut voulu = vec![(offer.cost.id, price as u32)];
        match offer.cost2 {
            Some(b) if b.id == offer.cost.id => voulu[0].1 += b.n as u32,
            Some(b) => voulu.push((b.id, b.n as u32)),
            None => {}
        }
        if !self.payer_autour(id, cell(at), &voulu) {
            return;
        }
        self.give(id, offer.out);
        self.stat(id, shared::kiroku::TRADED, 1);
        self.emaki_event(id, shared::emaki::ev::TRADE);
        if self.clients.get(&id).is_some_and(|c| c.pos[1] >= shared::chunk::H as f64 - 2.0) {
            self.emaki_event(id, shared::emaki::ev::TRADE_AT_HEIGHT);
        }
        // L'offre sert, le villageois gagne son experience ; peut-etre monte-t-il de niveau.
        let mut leveled = false;
        let key = self.clients.get(&id).map(|c| mobs::compagnons::owner_key(&c.account)).unwrap_or_default();
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            if let Some(o) = m.folk.offers.get_mut(index as usize) {
                o.uses += 1;
            }
        }
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && !peddler) {
            // Un echange : un bon souvenir de commerce (TRADE).
            m.folk.add_gossip(&key, gossip::TRADING, 2);
            m.folk.xp += offer.xp as u32;
            let lvl = m.folk.level.max(1);
            if lvl < trade::MAX_LEVEL && m.folk.level_up == 0 && m.folk.xp >= trade::LEVEL_XP[lvl as usize] {
                m.folk.level_up = LEVEL_DELAY;
                leveled = true;
            }
        }
        // Comme Minecraft : un echange rapporte 3 a 6 points, 5 de plus s'il fait monter de niveau.
        let xp = self.rng.range(3, 7) as u32 + if leveled { 5 } else { 0 };
        self.spawn_xp(at + Vec3::Y * 0.5, xp);
        if peddler {
            self.sound(cell(at), shared::proto::sound::GYOSHONIN, 2);
        } else {
            self.sound(cell(at), shared::proto::sound::FOLK, 4);
        }
        self.send_trades(id, mob);
    }

    /// Vitrine : un villageois de chaque metier derriere son poste, au niveau 1 a 5.
    pub(crate) fn demo_folk(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -12i32..=12 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 0.15;
        for (k, prof) in (trade::ARMORER..=trade::WEAPONSMITH).filter(|p| *p != trade::CARTOGRAPHER).enumerate() {
            let x = -11 + 2 * k as i32;
            let site = [o[0] + x, o[1], o[2] + 8];
            self.world.set(site, trade::job_site(prof).unwrap_or(STONE), 0);
            let id = self.next_drop;
            self.spawn_mob(mk::VILLAGER, Vec3::new(site[0] as f64 + 0.5, o[1] as f64, o[2] as f64 + 9.6), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.folk = Folk::of(prof, k as u64 * 977);
                m.folk.level = 1 + (k % 5) as u8;
                m.folk.xp = trade::LEVEL_XP[(m.folk.level - 1) as usize];
                m.folk.job = Some(site);
                m.yaw = std::f64::consts::PI;
            }
        }
        self.world.updates.clear();
    }

    /// Vitrine : le soir, un bonsho au milieu, cinq futons ou dorment cinq villageois de metiers differents.
    pub(crate) fn demo_night(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -12i32..=12 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.time = 12100.0 / 24000.0;
        self.world.set([o[0], o[1], o[2] + 4], blocks::BONSHO, 2);
        for k in 0..5 {
            let x = o[0] - 6 + 3 * k;
            let (head, foot) = ([x + 1, o[1], o[2] + 8], [x, o[1], o[2] + 8]);
            let b = if k == 0 { blocks::BED } else { shared::dyes::futon([14, 11, 5, 4][k as usize - 1]) };
            // Le chevet a l'est (vers +x) : on les voit de profil.
            self.world.set(foot, b, blocks::BED_PAIR);
            self.world.set(head, b, blocks::BED_PAIR | blocks::BED_HEAD);
            let id = self.next_drop;
            let spot = crate::sommeil::sleep_spot(head, foot, false);
            self.spawn_mob(mk::VILLAGER, Vec3::from(spot), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.folk = Folk::of([trade::FARMER, trade::LIBRARIAN, trade::CLERIC, trade::FISHERMAN, trade::ARMORER][k as usize], k as u64);
                m.folk.bed = Some(head);
                m.folk.asleep = true;
            }
        }
        self.world.updates.clear();
    }
}

impl crate::tour::Tour<'_> {
    /// Le metier d'un villageois : prendre un poste, le perdre, y travailler, monter de niveau. Rend ou il veut
    /// aller (vers son poste aux heures de travail).
    pub(crate) fn folk_step(&mut self, m: &mut mobs::Mob, speed: f64, paths: &mut u32, held: &mut Held) -> Option<(Vec3, Option<Vec3>)> {
        let (jour, heure) = self.srv.moment_en(m.pos);
        let t = (heure * 24000.0).rem_euclid(24000.0);
        let adult = m.age >= 0.0;
        // Un nouveau jour : les reassorts du jour repartent, la demande rattrape ceux qui n'ont pas eu lieu
        // (Villager.catchUpDemand).
        if m.folk.day != jour {
            if m.folk.day != 0 && m.folk.works() {
                let missed = 2u8.saturating_sub(m.folk.restocks);
                for _ in 0..missed {
                    for o in m.folk.offers.iter_mut() {
                        o.restock();
                    }
                }
            }
            if m.folk.day != 0 {
                m.folk.forget();
            }
            m.folk.day = jour;
            m.folk.restocks = 0;
        }

        // G7 : son type vient du pays ou on le voit la premiere fois (celui de sa naissance, VillagerType.byBiome).
        if !m.folk.typed() {
            let p = shared::gen::pays_at(self.srv.world.graine(), m.pos.x.floor() as i32, m.pos.z.floor() as i32);
            m.folk.set_vtype(trade::villager_type(p));
        }
        // La montee de niveau, deux secondes apres l'echange qui l'a value.
        if m.folk.level_up > 0 {
            m.folk.level_up -= 1;
            if m.folk.level_up == 0 && m.folk.level < trade::MAX_LEVEL {
                m.folk.level += 1;
                let mut more = trade::new_offers_of(m.folk.prof, m.folk.level, m.folk.seed, m.folk.vtype());
                if self.srv.sur_la_terre() {
                    Server::offres_vraies(&mut more);
                }
                m.folk.ensure_offers(self.srv.sur_la_terre());
                m.folk.offers.extend(more);
                m.hp = (m.hp + 4.0).min(m.max_hp());
                self.sound(cell(m.pos), shared::proto::sound::FOLK, 1);
            }
        }
        // Le poste tient-il toujours ? (une fois par seconde)
        if (self.srv.tick + m.id as u64) % 20 == 0 {
            if let Some(j) = m.folk.job {
                let here = self.srv.world.get(j).map(|(b, _)| b);
                let gone = here.is_some_and(|b| trade::profession_of_site(b) != Some(m.folk.prof) && !(m.folk.prof == trade::NONE && trade::profession_of_site(b).is_some()));
                if gone {
                    m.folk.job = None;
                }
            }
            // ResetProfession : sans poste, le novice qui n'a jamais commerce redevient sans metier.
            if m.folk.job.is_none() && m.folk.works() && m.folk.level <= 1 && m.folk.xp == 0 {
                m.folk.prof = trade::NONE;
                m.folk.offers.clear();
            }
            // Chercher un poste : n'importe lequel sans metier, le sien sinon.
            if adult && m.folk.job.is_none() && m.folk.prof != trade::NITWIT {
                let now = self.srv.tick;
                m.folk.renonce.retain(|r| r.1 > now);
                m.folk.job = self.free_job_site(m.pos, &m.folk, &held.jobs);
                m.folk.en_route = now;
            }
            // Son futon tient-il ? Sinon, en prendre un libre a 48 blocs.
            if let Some(b) = m.folk.bed {
                if self.bed_halves(b).map(|h| h.0) != Some(b) {
                    m.folk.bed = None;
                }
            }
            if m.folk.bed.is_none() {
                m.folk.bed = self.free_bed(m.pos, &held.beds);
            }
            // Les postes et les futons tenus, pour les suivants de ce tick (les creatures sont hors de `self.srv.mobs`).
            held.jobs.retain(|j| j.0 != m.id);
            if let Some(j) = m.folk.job {
                held.jobs.push((m.id, j));
            }
            held.beds.retain(|j| j.0 != m.id);
            if let Some(b) = m.folk.bed {
                held.beds.push((m.id, b));
            }
            // Le bonsho du rassemblement le plus proche.
            m.folk.meet = self.meeting_point(m.pos);
        }
        let act = activity(t, !adult);
        // Il dort jusqu'a l'aube, a moins qu'un coup, la peur ou le bonsho ne le reveillent.
        if m.folk.asleep {
            let keep = act == Activity::Rest && m.hurt_cd <= 0.0 && m.panic <= 0.0 && m.folk.hide <= self.srv.tick && m.folk.bed.and_then(|b| self.bed_halves(b)).is_some();
            if keep {
                m.vel = Vec3::ZERO;
            } else {
                self.wake_villager(m);
            }
        }
        self.saluer(m);
        let gestes = if m.folk.salut > 0 && self.srv.tick < m.folk.salut + 40 { crate::commune::SALUE } else { 0 } | if m.folk.assis >= self.srv.tick { crate::commune::ASSIS } else { 0 };
        let (state, metier) = (m.folk.state() | gestes, m.folk.metier_de_pays());
        if (state, metier) != m.folk.shown {
            m.folk.shown = (state, metier);
            self.broadcast(ServerMsg::MobState { id: m.id, state, metier }, None);
        }
        if m.folk.asleep {
            return Some((Vec3::ZERO, None));
        }
        if m.panic > 0.0 {
            return None;
        }
        // Le bonsho a sonne : il court a son futon et y reste.
        if m.folk.hide > self.srv.tick {
            return self.go_to_bed(m, speed, paths, false);
        }
        // G9 : avant chaque vague d'un raid sur son village, il court au bonsho de son rassemblement et le sonne
        // (l'activite PRE_RAID : RingBell, une chance sur vingt par tick a moins de 3 blocs).
        if adult {
            let raid_near = self.srv.raids.list.iter().any(|r| r.between_waves() && r.center.distance(m.pos) <= 96.0);
            if let Some(bell) = m.folk.meet.filter(|_| raid_near) {
                let at = Vec3::new(bell[0] as f64 + 0.5, bell[1] as f64, bell[2] as f64 + 0.5);
                if Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).length() <= 3.0 {
                    if self.rng.d() > 0.95 {
                        self.ring_bell(bell);
                        // Il l'a entendu lui aussi : il va se cacher.
                        m.folk.hide = self.srv.tick + HIDE;
                    }
                    return Some((Vec3::ZERO, None));
                }
                return Some((mobs::steer(&self.srv.world, m, at, speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths), None));
            }
        }
        // Le heros du village en vue : il lui fait un present (voir `mobs::raid`).
        if let Some(go) = self.gift_to_hero(m, speed, paths) {
            return Some(go);
        }
        // Il rejoint le villageois avec qui il aura un petit (voir `nouka`).
        if let Some(partner) = m.folk.mate.and_then(|(p, _)| held.at.iter().find(|x| x.0 == p)).map(|x| x.1) {
            return Some(self.folk_mate_step(m, partner, speed, paths));
        }
        // En Amerique : la fete, le chantier, le cirque, la veillee, le porche du soir (voir `commune`).
        if let Some(go) = self.sortie(m, t, speed, paths, held) {
            return Some(go);
        }
        match act {
            Activity::Rest => return self.go_to_bed(m, speed, paths, true),
            Activity::Meet => {
                let bell = m.folk.meet?;
                let at = Vec3::new(bell[0] as f64 + 0.5, bell[1] as f64, bell[2] as f64 + 0.5);
                if Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).length() <= AT_MEETING {
                    return None;
                }
                return Some((mobs::steer(&self.srv.world, m, at, speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths), None));
            }
            _ => {}
        }
        let job = m.folk.job?;
        if !adult {
            return None;
        }
        let site = Vec3::new(job[0] as f64 + 0.5, job[1] as f64, job[2] as f64 + 0.5);
        // Sans metier, il va prendre celui du poste qu'il a retenu ; puis il y travaille de 2 000 a 9 000.
        let claiming = m.folk.prof == trade::NONE;
        // Une minute sans y arriver : il laisse ce poste a un autre et en cherche un ailleurs (GoToPotentialJobSite).
        if claiming && self.srv.tick.saturating_sub(m.folk.en_route) > 1200 {
            m.folk.renonce.push((job, self.srv.tick + 6000));
            m.folk.job = None;
            return None;
        }
        if !claiming && act != Activity::Work {
            return None;
        }
        // Le paysan va d'abord aux champs (voir `nouka`).
        if m.folk.prof == trade::FARMER && !claiming {
            if let Some(go) = self.farmer_step(m, job, speed, paths) {
                return Some(go);
            }
        }
        let d = Vec3::new(site.x - m.pos.x, 0.0, site.z - m.pos.z).length();
        if d <= AT_WORK + 0.5 && (site.y - m.pos.y).abs() < 2.0 {
            if claiming {
                if let Some(p) = self.srv.world.get(job).and_then(|(b, _)| trade::profession_of_site(b)) {
                    m.folk.prof = p;
                    m.folk.level = m.folk.level.max(1);
                    m.folk.offers.clear();
                    m.folk.ensure_offers(self.srv.sur_la_terre());
                    self.sound(cell(m.pos), shared::proto::sound::FOLK, 2);
                }
            } else if m.folk.prof == trade::FARMER && (self.srv.tick + m.id as u64) % 300 == 0 && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
                // WorkAtComposter : le pain, le compost, l'engrais.
                self.farmer_compost(m, job);
            }
            // Il a travaille : de quoi vouloir un Nio (voir `nio`).
            if !claiming && self.srv.tick % 20 == 0 {
                m.folk.set_worked(self.srv.tick);
            }
            if !claiming && m.folk.offers.iter().any(|o| o.uses > 0) && (m.folk.restocks == 0 || (m.folk.restocks < 2 && self.srv.tick > m.folk.last_restock + self.srv.en_ticks(4.0 * shared::temps::HEURE))) {
                // WorkAtPoi : le reassort.
                for o in m.folk.offers.iter_mut() {
                    o.restock();
                }
                m.folk.restocks += 1;
                m.folk.last_restock = self.srv.tick;
                self.sound(job, shared::proto::sound::FOLK, 3);
            }
            return Some((Vec3::ZERO, Some(Vec3::new(site.x - m.pos.x, 0.0, site.z - m.pos.z))));
        }
        let goal = site;
        Some((mobs::steer(&self.srv.world, m, goal, speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths), None))
    }

    /// Va a son futon ; arrive, s'y couche (`sleep`) ou s'y tient cache. Sans futon : rien de particulier.
    fn go_to_bed(&mut self, m: &mut mobs::Mob, speed: f64, paths: &mut u32, sleep: bool) -> Option<(Vec3, Option<Vec3>)> {
        let (head, foot) = self.bed_halves(m.folk.bed?)?;
        if self.srv.clients.values().any(|c| c.sleeping.is_some_and(|(h, _)| h == head)) {
            return None;
        }
        let at = Vec3::new(foot[0] as f64 + 0.5, foot[1] as f64, foot[2] as f64 + 0.5);
        let d = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).length();
        if d < 1.5 && (m.pos.y - at.y).abs() < 1.5 {
            if sleep {
                let goza = self.srv.world.get(head).is_some_and(|(b, _)| b == blocks::GOZA);
                m.pos = Vec3::from(crate::sommeil::sleep_spot(head, foot, goza));
                m.vel = Vec3::ZERO;
                m.folk.asleep = true;
                m.folk.slept = self.srv.tick;
            }
            return Some((Vec3::ZERO, None));
        }
        Some((mobs::steer(&self.srv.world, m, at, speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths), None))
    }

    /// GiveGiftToHero : le heros du village en vue a 16 blocs ; passe le delai (600 ticks, puis 600 a 6 600, comptes
    /// tant qu'il le voit), il va a 5 blocs de lui et lui lance un present de son metier.
    fn gift_to_hero(&mut self, m: &mut mobs::Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let eye = m.pos + Vec3::Y * 1.62;
        let hero = self
            .clients
            .values()
            .filter(|c| c.ready && !c.dead && c.dim == self.srv.dim && c.mode != shared::rules::SPECTATOR && c.effects.has(shared::effects::HERO_OF_THE_VILLAGE))
            .map(|c| Vec3::from(c.pos))
            .filter(|p| p.distance(m.pos) <= 16.0 && shared::path::sees(&self.srv.world, eye, *p + Vec3::Y * 1.62))
            .min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)))?;
        let wait = m.folk.gift.get_or_insert(600);
        if *wait > 0 {
            *wait -= 1;
            return None;
        }
        let to = Vec3::new(hero.x - m.pos.x, 0.0, hero.z - m.pos.z);
        if hero.distance(m.pos) > 5.0 {
            return Some((mobs::steer(&self.srv.world, m, hero, speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths), Some(to)));
        }
        let gift = mobs::raid::hero_gift(m.folk.prof, m.age < 0.0, &mut self.rng);
        m.folk.gift = Some(600 + self.rng.range(0, 6001));
        let from = m.pos + Vec3::Y * 1.32;
        let vel = (hero + Vec3::Y - from).normalize_or_zero() * 6.0;
        self.spawn_drop(from, vel, gift, 0.5);
        Some((Vec3::ZERO, Some(to)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;
    use shared::structures::{self as st, Kind};

    const SEED: shared::gen::Seed = shared::gen::Seed::current(20251);

    fn find(kind: Kind) -> st::Site {
        st::find(SEED, kind, 0, 0, 12000).unwrap()
    }

    /// La case du monde d'une case de l'ouvrage (sa premiere piece, tournee).
    fn at(s: &st::Site, d: [i32; 3]) -> [i32; 3] {
        st::layout_of(SEED, s).unwrap().pieces[0].world(d)
    }

    /// Serveur dont les chunks a `r` blocs du site sont charges.
    fn around(s: &st::Site, r: i32) -> Server {
        let mut srv = Server::new(SEED.n, None);
        for cz in (s.z - r).div_euclid(16)..=(s.z + r).div_euclid(16) {
            for cx in (s.x - r).div_euclid(16)..=(s.x + r).div_euclid(16) {
                srv.world.ensure((cx, cz));
            }
        }
        srv.world.updates.clear();
        srv
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    /// Chaque futon a son habitant, sans metier (ou bon-a-rien, ou enfant : le pool « villagers »), et chaque atelier
    /// son poste de travail (G76 : logis, ateliers et enclos sont des parcelles differentes, comme dans Minecraft).
    #[test]
    fn villagers_are_born_once_with_a_job_site() {
        let s = find(Kind::Village);
        let mut srv = around(&s, st::VILLAGE_REACH + 8);
        let style = st::layout_of(SEED, &s).unwrap().style;
        let lodges: Vec<(st::Lodge, shared::haichi::Placed)> = st::homes(SEED, &s).into_iter().map(|p| (st::lodge(style, p.seed), p)).collect();
        let futons: usize = lodges.iter().map(|(l, _)| l.futons()).sum();
        let shops = lodges.iter().filter(|(l, _)| matches!(l, st::Lodge::Work(_))).count();
        assert!(futons > 0 && shops > 0, "{lodges:?}");
        assert_eq!(srv.world.new_homes.len(), futons);
        srv.settle_villagers();
        let folk: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER).collect();
        assert_eq!(folk.len(), futons, "un habitant par futon");
        assert!(folk.iter().all(|m| matches!(m.folk.prof, trade::NONE | trade::NITWIT) && m.folk.bed.is_some()));
        // Les postes des ateliers (et les composteurs des champs) sont recenses.
        let sites: usize = srv.world.pois.values().flatten().filter(|p| srv.world.get(**p).is_some_and(|(b, _)| crate::world::is_job_site(b))).count();
        assert!(sites >= shops, "{sites} postes pour {shops} ateliers");
        // Les coffres des maisons sont garnis du butin des maisons, pas de celui des mines.
        let home = lodges.iter().find(|(l, _)| *l == st::Lodge::Small).expect("une petite maison").1;
        let chest = home.world([-2, 1, 2]);
        assert_eq!(srv.world.chests[&chest], shared::gen::chest_loot(0, SEED, chest, st::LOOT_HOUSE));
        // Recharger le chunk ne fait pas renaitre les habitants : il est marque comme modifie.
        let bed = home.world([2, 1, 2]);
        let key = (bed[0].div_euclid(16), bed[2].div_euclid(16));
        assert!(srv.world.chunks[&key].modified);
    }

    /// Un pre plat, un poste pose : le sans-metier va le prendre ; on commerce, l'offre s'epuise, il se reassortit a
    /// son poste, monte de niveau ; poste casse, le novice qui n'a jamais commerce perd son metier.
    #[test]
    fn a_villager_takes_a_job_trades_and_levels_up() {
        let mut srv = Server::new(SEED.n, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for z in -4..=24 {
            for x in -4..=24 {
                for dy in -2..=8 {
                    srv.world.set([x, y + dy, z], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        let site = [10, y, 14];
        srv.world.set(site, KAJIBA, 0);
        srv.world.updates.clear();
        srv.time = 0.15;
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(10.5, y as f64, 6.5), 0.0, 20.0);
        let mut took = None;
        for t in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
            if m.folk.prof == trade::TOOLSMITH {
                took = Some(t);
                break;
            }
        }
        assert!(took.is_some(), "il a pris le poste du kajiba");
        let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
        assert_eq!((m.folk.job, m.folk.level, m.folk.offers.len()), (Some(site), 1, 2));

        // Le commerce : on achete la premiere offre jusqu'a l'epuiser.
        let at = m.pos;
        let rx = player(&mut srv, [at.x + 1.0, at.y, at.z]);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].window, Win::Trade(v));
        // G8 : l'echange tient a 7 blocs des yeux a la boite du marchand (8 des pieds au centre, avant).
        let back = srv.clients[&1].pos;
        srv.clients.get_mut(&1).unwrap().pos = [at.x + 7.8, at.y, at.z];
        assert_eq!(srv.trade_partner(&srv.clients[&1]), None);
        srv.clients.get_mut(&1).unwrap().pos = [at.x + 6.5, at.y, at.z];
        assert_eq!(srv.trade_partner(&srv.clients[&1]), Some(v));
        srv.clients.get_mut(&1).unwrap().pos = back;
        let shown = rx.try_iter().find_map(|m| match m {
            ServerMsg::Trades { offers, level, .. } => Some((offers, level)),
            _ => None,
        });
        let (shown, level) = shown.expect("les offres sont envoyees");
        assert_eq!((shown.len(), level), (2, 1));
        let offer = srv.mobs.iter().find(|m| m.id == v).unwrap().folk.offers[0];
        let pay = |srv: &mut Server| {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv = [None; 36];
            c.inv[0] = Some(Stack::new(offer.cost.id, items::max_stack(offer.cost.id)));
            c.inv[1] = offer.cost2;
        };
        // Pas assez : rien ne se passe.
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv[0] = Some(Stack::new(offer.cost.id, offer.cost.n - 1));
        }
        srv.trade(1, 0);
        assert_eq!(srv.mobs.iter().find(|m| m.id == v).unwrap().folk.offers[0].uses, 0);
        for k in 0..offer.max_uses {
            pay(&mut srv);
            srv.trade(1, 0);
            assert_eq!(srv.mobs.iter().find(|m| m.id == v).unwrap().folk.offers[0].uses, k + 1);
        }
        pay(&mut srv);
        srv.trade(1, 0);
        let f = &srv.mobs.iter().find(|m| m.id == v).unwrap().folk;
        assert!(f.offers[0].sold_out(), "epuisee");
        assert_eq!(f.xp, offer.xp as u32 * offer.max_uses as u32);

        // Il se reassortit a son poste : la demande monte, le prix aussi.
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let f = &srv.mobs.iter().find(|m| m.id == v).unwrap().folk;
        assert_eq!((f.offers[0].uses, f.restocks), (0, 1), "reassorti");
        assert_eq!(f.offers[0].demand, offer.max_uses as i32);
        assert!(f.offers[0].price(0, 0) >= offer.cost.n);
        // Assez d'experience : deux secondes plus tard, il monte de niveau et gagne deux offres.
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == v) {
            m.folk.xp = 9;
        }
        let f = srv.mobs.iter().find(|m| m.id == v).unwrap().folk.clone();
        let o = f.offers[1];
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv = [None; 36];
            c.inv[0] = Some(Stack::new(o.cost.id, items::max_stack(o.cost.id)));
            c.inv[1] = o.cost2;
        }
        srv.trade(1, 1);
        for _ in 0..41 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let f = &srv.mobs.iter().find(|m| m.id == v).unwrap().folk;
        // Deshi : le fer qu'il achete et le bonsho qu'il vend.
        assert_eq!((f.level, f.offers.len()), (2, 4), "deshi");
        assert!(f.offers.iter().any(|o| o.out.id == BONSHO as shared::items::Id && o.cost.n == 36));

        // Un autre, novice et sans echange : son poste casse, il perd son metier.
        srv.world.set([4, y, 20], TOISHI, 0);
        let w = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(4.5, y as f64, 18.5), 0.0, 20.0);
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.id == w).unwrap().folk.prof, trade::WEAPONSMITH);
        srv.world.set([4, y, 20], AIR, 0);
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.id == w).unwrap().folk.prof, trade::NONE, "sans poste, plus de metier");
        // Le toolsmith, lui, a commerce : il garde le sien.
        assert_eq!(srv.mobs.iter().find(|m| m.id == v).unwrap().folk.prof, trade::TOOLSMITH);
    }

    /// Un monde enregistre garde le metier, le niveau et les offres ; le villageois d'un monde VX71 garde son metier.
    #[test]
    fn villagers_keep_their_trade_across_saves() {
        let mut srv = Server::new(SEED.n, None);
        srv.world.ensure((0, 0));
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(4.5, 200.0, 4.5), 0.0, 20.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == v) {
            m.folk = Folk::of(trade::LIBRARIAN, 5);
            m.folk.level = 3;
            m.folk.xp = 80;
            m.folk.ensure_offers(false);
        }
        let saves = srv.mob_saves();
        let back = saves.iter().find(|s| s.kind == mk::VILLAGER).and_then(|s| s.folk.clone()).unwrap();
        assert_eq!((back.prof, back.level, back.xp, back.offers.len()), (trade::LIBRARIAN, 3, 80, 6));
        assert_eq!(Folk::legacy(1.0).prof, trade::FISHERMAN);
    }

    /// Un metier d'un autre pays, et le corps de son villageois, passent par la sauvegarde ; ceux du Japon s'ecrivent
    /// comme avant.
    #[test]
    fn un_metier_de_pays_se_garde() {
        for (p, octet) in [(trade::LIBRARIAN, 9u8), (trade::NITWIT, 14), (shared::registre::PAYS + 12, 15), (3_000_000, 15)] {
            let mut f = Folk::of(p, 5);
            f.set_corps(shared::usa::betes::HABITANT);
            f.set_vtype(3);
            let data = bincode::serialize(&f).unwrap();
            assert_eq!(data[0], octet);
            let back: Folk = bincode::deserialize(&data).unwrap();
            assert_eq!((back.prof, back.corps(), back.vtype()), (p, shared::usa::betes::HABITANT, 3));
            assert_eq!(back.metier_de_pays(), if p >= shared::registre::PAYS { p } else { 0 });
        }
        assert_eq!(Folk::of(trade::LIBRARIAN, 1).corps(), mk::VILLAGER);
    }

    /// Un habitant appele par une commande est bien de son pays, et prend le poste que l'on pose pres de lui.
    #[test]
    fn un_habitant_invoque_prend_un_metier() {
        let mut srv = Server::new(SEED.n, None);
        srv.spawning = false;
        srv.world.ensure((0, 0));
        for z in 0..16 {
            for x in 0..16 {
                srv.world.set([x, 199, z], STONE, 0);
            }
        }
        srv.world.set([4, 200, 3], shared::apport::POSTE_MARCHAND, 0);
        let _rx = player(&mut srv, [8.5, 200.0, 8.5]);
        let v = srv.next_drop;
        srv.spawn_mob(shared::usa::betes::HABITANT, Vec3::new(4.5, 200.0, 5.5), 1.0, 20.0);
        srv.time = 0.1;
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let f = &srv.mobs.iter().find(|m| m.id == v).unwrap().folk;
        assert_eq!(f.corps(), shared::usa::betes::HABITANT);
        assert_eq!(Some(f.prof), trade::profession_of_site(shared::apport::POSTE_MARCHAND));
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].window, Win::Trade(v));
    }

    /// H2 et H5 : une ville de la prairie s'eveille : un habitant par lit, les treize postes pris en une journee, les
    /// offres en dollars, le change au comptoir ; le soir, on dort dans les lits a courtepointe.
    #[test]
    fn une_ville_de_la_prairie_vit() {
        use shared::terre::USA;
        use shared::usa::{betes as bt, metiers, villages};
        let mut srv = Server::new(SEED.n, None);
        srv.spawning = false;
        srv.enter(USA);
        assert_eq!((srv.dim, srv.world.dim), (USA, USA));
        let seed = srv.world.graine();
        let site = villages::chercher_sorte(seed, -5000, 0, 6000, |s| std::ptr::eq(s, &villages::SORTES[0])).expect("une ville");
        let ville = villages::autour(seed, site[0], site[2], site[0], site[2]).into_iter().find(|v| v.site == site).unwrap();
        let (cx, cz) = (site[0] >> 4, site[2] >> 4);
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.ensure((cx + dx, cz + dz));
            }
        }
        let betes = srv.world.new_guards.len();
        assert!(betes >= 8, "{betes} betes");
        assert!(srv.world.new_bells.len() == 1);
        srv.settle_nio();
        srv.settle_villagers();
        srv.world.updates.clear();
        // Ceux d'un petit lieu voisin (un phare, une cabane) sont chez eux : on ne les compte pas.
        let bords = ville.batis.iter().map(|b| [b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]).collect::<Vec<_>>();
        srv.mobs.retain(|m| m.folk.bed.is_some_and(|l| bords.iter().any(|r| (r[0]..=r[2]).contains(&l[0]) && (r[1]..=r[3]).contains(&l[2]))));
        let (lits, _) = ville.compte();
        assert_eq!(srv.mobs.len(), lits, "un habitant par lit, et pas de Nio");
        assert!(srv.mobs.iter().all(|m| m.kind == mk::VILLAGER && m.skin == bt::HABITANT && m.folk.corps() == bt::HABITANT));
        for m in &srv.mobs {
            let p = cell(m.pos);
            assert!(!srv.world.get(p).is_some_and(|(b, k)| blocks::solid(b, k)), "{p:?} : ne dans un mur");
        }
        // Pas de simplet ni d'enfant pour cet essai : chacun cherche un poste.
        for m in srv.mobs.iter_mut() {
            (m.age, m.folk.prof) = (0.0, trade::NONE);
        }
        let _rx = player(&mut srv, [site[0] as f64, 250.0, site[2] as f64]);
        srv.clients.get_mut(&1).unwrap().dim = USA;
        srv.time = 0.1;
        let pris = |srv: &Server| metiers::tous().take(metiers::PRAIRIE).filter(|p| srv.mobs.iter().any(|m| m.folk.prof == *p)).count();
        for _ in 0..6000 {
            srv.tick += 1;
            srv.tick_mobs();
            if pris(&srv) == 13 {
                break;
            }
        }
        let manquent: Vec<_> = metiers::tous().take(metiers::PRAIRIE).filter(|p| !srv.mobs.iter().any(|m| m.folk.prof == *p)).map(trade::profession_name).collect();
        assert!(manquent.len() <= 1, "postes vides : {manquent:?}");
        // Le marchand change l'argent, un pour un ; le joueur y gagne un dollar, pas plus.
        let marchand = trade::profession_of_site(shared::apport::POSTE_MARCHAND).unwrap();
        let v = srv.mobs.iter().find(|m| m.folk.prof == marchand).expect("un marchand").id;
        let at = srv.mobs.iter().find(|m| m.id == v).unwrap().pos;
        srv.clients.get_mut(&1).unwrap().pos = [at.x + 0.6, at.y, at.z];
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].window, Win::Trade(v));
        let k = srv.mobs.iter().find(|m| m.id == v).unwrap().folk.offers.iter().position(|o| o.cost.id == items::KOBAN).expect("le change");
        srv.clients.get_mut(&1).unwrap().inv = [None; 36];
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::KOBAN, 3));
        srv.trade(1, k as u8);
        let n = |srv: &Server, id| srv.clients[&1].inv.iter().flatten().filter(|s| s.id == id).map(|s| s.n as u32).sum::<u32>();
        assert_eq!((n(&srv, items::KOBAN), n(&srv, shared::apport::DOLLAR)), (2, 1));
        srv.clients.get_mut(&1).unwrap().window = Win::None;
        srv.clients.get_mut(&1).unwrap().pos = [site[0] as f64, 250.0, site[2] as f64];
        // La nuit.
        srv.time = 0.55;
        for _ in 0..4000 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let dorment = srv.mobs.iter().filter(|m| m.folk.asleep).count();
        assert!(dorment * 3 >= lits * 2, "{dorment} dorment sur {lits}");
    }

    /// L'emploi du temps de Minecraft, pour l'adulte et pour le petit.
    #[test]
    fn the_day_of_a_villager() {
        use Activity::*;
        let at = |t: f64, baby: bool| activity(t, baby);
        assert_eq!([at(5.0, false), at(100.0, false), at(2000.0, false), at(9000.0, false), at(11000.0, false), at(12000.0, false), at(23999.0, false)], [Rest, Idle, Work, Meet, Idle, Rest, Rest]);
        assert_eq!([at(100.0, true), at(3000.0, true), at(6000.0, true), at(10000.0, true), at(12500.0, true)], [Idle, Play, Idle, Play, Rest]);
    }

    /// L'apres-midi au bonsho, la nuit au futon ; le bonsho qui sonne les reveille et les cache ; un joueur qui se
    /// couche dans son futon releve le villageois.
    #[test]
    fn villagers_meet_at_the_bell_and_sleep_in_their_futon() {
        let mut srv = Server::new(SEED.n, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for z in -4..=28 {
            for x in -4..=28 {
                for dy in -2..=6 {
                    srv.world.set([x, y + dy, z], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        let bell = [20, y, 20];
        srv.world.set(bell, BONSHO, 2);
        // Un futon de deux cases, le chevet au nord.
        let (head, foot) = ([4, y, 4], [4, y, 5]);
        let m0 = 3u8;
        srv.world.set(foot, BED, m0 | BED_PAIR);
        srv.world.set(head, BED, m0 | BED_PAIR | BED_HEAD);
        assert!(srv.bed_halves(head).is_some(), "le futon tient");
        srv.world.updates.clear();
        srv.tick = 4000;
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(8.5, y as f64, 8.5), 0.0, 20.0);
        let run = |srv: &mut Server, n: u32| {
            for _ in 0..n {
                srv.tick += 1;
                srv.tick_mobs();
            }
        };
        // L'apres-midi : il va au bonsho.
        srv.time = 9500.0 / 24000.0;
        run(&mut srv, 600);
        let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
        assert_eq!(m.folk.meet, Some(bell));
        assert_eq!(m.folk.bed, Some(head), "il a pris le futon");
        let d = Vec3::new(m.pos.x - 20.5, 0.0, m.pos.z - 20.5).length();
        assert!(d <= AT_MEETING + 1.5, "au rassemblement : {d}");
        // La nuit : il va se coucher.
        srv.time = 13000.0 / 24000.0;
        run(&mut srv, 800);
        let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
        assert!(m.folk.asleep, "il dort");
        assert!(m.folk.state() & ASLEEP != 0);
        assert!(m.pos.distance(Vec3::new(4.5, y as f64, 5.0)) < 1.2, "dans son futon : {:?}", m.pos);
        // Le bonsho sonne : il se leve et reste cache pres de son futon.
        srv.ring_bell(bell);
        let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
        assert!(!m.folk.asleep && m.folk.hide > srv.tick);
        run(&mut srv, 700);
        assert!(srv.mobs.iter().find(|m| m.id == v).unwrap().folk.asleep, "rendormi apres l'alerte");
        // Un joueur se couche dans son futon : le villageois se releve et le lache.
        let _rx = player(&mut srv, [4.5, y as f64, 6.5]);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        srv.lie_down(1, head);
        assert!(srv.clients[&1].sleeping.is_some(), "le joueur dort");
        let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
        assert!(!m.folk.asleep && m.folk.bed.is_none());
        // L'aube : plus personne ne dort.
        srv.clients.clear();
        srv.time = 0.1;
        run(&mut srv, 40);
        assert!(!srv.mobs.iter().find(|m| m.id == v).unwrap().folk.asleep);
    }

    /// Les ragots : leurs poids, leurs plafonds, l'oubli d'un jour, la redite.
    #[test]
    fn gossip_makes_the_reputation() {
        let mut f = Folk::of(trade::ARMORER, 1);
        f.add_gossip("a", gossip::TRADING, 2);
        f.add_gossip("a", gossip::MINOR_NEGATIVE, 25);
        assert_eq!(f.reputation_of("a"), 2 - 25);
        // La guerison : 20 x 5 + 25 = 125 ; le plafond tient.
        f.add_gossip("b", gossip::MAJOR_POSITIVE, 20);
        f.add_gossip("b", gossip::MINOR_POSITIVE, 25);
        f.add_gossip("b", gossip::MAJOR_POSITIVE, 20);
        assert_eq!(f.reputation_of("b"), 125);
        // Un jour : le commerce perd 2, le petit grief 20, la petite faveur 1, la grande faveur rien.
        f.forget();
        assert_eq!(f.reputation_of("a"), -5);
        assert_eq!(f.reputation_of("b"), 124);
        // La redite : la grande faveur ne se repete pas (20 - 20), la petite perd 5.
        let mut rng = shared::util::Rng::new(3);
        let told = f.tell(&mut rng);
        assert!(told.iter().all(|g| g.kind != gossip::MAJOR_POSITIVE));
        let mut g = Folk::default();
        g.hear(told);
        assert!(g.reputation_of("b") <= 19 && g.reputation_of("b") >= 0);
        // Le prix d'un villageois gueri : 125 x 0,05 = 6 kobans de moins.
        let o = trade::Offer { cost: Stack::new(items::KOBAN, 20), cost2: None, out: Stack::new(items::KOBAN, 1), uses: 0, max_uses: 12, xp: 1, mult: 0.05, demand: 0 };
        assert_eq!(o.price(125, 0), 14);
    }

    /// Un joueur frappe un villageois devant un autre, puis le tue : le temoin s'en souvient, le prix monte ; deux
    /// villageois qui se croisent se repetent le ragot.
    #[test]
    fn villagers_remember_and_spread_the_word() {
        let mut srv = Server::new(SEED.n, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for z in -4..=20 {
            for x in -4..=20 {
                for dy in -2..=6 {
                    srv.world.set([x, y + dy, z], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.time = 0.5;
        srv.tick = 5000;
        let (a, b, c) = (srv.next_drop, srv.next_drop + 1, srv.next_drop + 2);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(5.5, y as f64, 5.5), 0.0, 20.0);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(9.5, y as f64, 5.5), 0.0, 20.0);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(9.5, y as f64, 14.5), 0.0, 20.0);
        let _rx = player(&mut srv, [5.5, y as f64, 7.0]);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        let key = mobs::compagnons::owner_key(&srv.clients[&1].account);
        srv.clients.get_mut(&1).unwrap().last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        srv.attack_with(1, a, false);
        let f = |srv: &Server, id: u32| srv.mobs.iter().find(|m| m.id == id).unwrap().folk.clone();
        assert_eq!(f(&srv, a).reputation_of(&key), -25, "frappe : petit grief");
        // Le meurtre : B et C, a moins de 16 blocs, s'en souviennent (25 x -5).
        {
            let m = srv.mobs.iter_mut().find(|m| m.id == a).unwrap();
            (m.hp, m.hurt_cd) = (0.5, 0.0);
        }
        srv.clients.get_mut(&1).unwrap().last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        srv.attack_with(1, a, false);
        for _ in 0..30 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(!srv.mobs.iter().any(|m| m.id == a && !m.dead), "mort");
        assert_eq!(f(&srv, b).reputation_of(&key), -125);
        assert_eq!(f(&srv, c).reputation_of(&key), -125);
        // Un prix de B monte de -floor(-125 x 0,05) = 7 (a demande nulle).
        let o = trade::Offer { cost: Stack::new(items::KOBAN, 10), cost2: None, out: Stack::new(items::KOBAN, 1), uses: 0, max_uses: 12, xp: 1, mult: 0.05, demand: 0 };
        assert_eq!(o.price(f(&srv, b).reputation_of(&key), 0), 17);
        // Un ragot d'un autre joueur, que seul B connait : en croisant D, il le lui repete.
        srv.mobs.iter_mut().find(|m| m.id == b).unwrap().folk.add_gossip("autre", gossip::MINOR_NEGATIVE, 100);
        let d = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(10.5, y as f64, 5.5), 0.0, 20.0);
        for _ in 0..60 {
            srv.tick += 1;
            srv.tick_mobs();
            for m in srv.mobs.iter_mut().filter(|m| m.id == b || m.id == d) {
                m.pos.x = if m.id == b { 9.5 } else { 10.5 };
                m.pos.z = 5.5;
            }
        }
        let told = f(&srv, d);
        assert!(told.reputation_of(&key) < 0 || told.reputation_of("autre") < 0, "le ragot passe");
        assert!(told.reputation_of(&key) >= -125 + 50, "affaibli par la redite");
    }

    /// E6c : la cabane du marais nait avec sa yamauba et son neko tout noir, qui ne s'en vont pas.
    #[test]
    fn the_hut_is_born_with_its_yamauba_and_black_neko() {
        let s = find(Kind::Hut);
        let mut srv = around(&s, 24);
        srv.settle_guards();
        let near = |m: &&mobs::Mob| (m.pos.x - s.x as f64).abs() < 8.0 && (m.pos.z - s.z as f64).abs() < 8.0;
        let witch: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| m.kind == mk::YAMAUBA).filter(near).collect();
        let cat: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| m.kind == mk::NEKO).filter(near).collect();
        assert_eq!((witch.len(), cat.len()), (1, 1));
        assert!(witch[0].pet.kept && cat[0].pet.kept);
        assert_eq!(cat[0].pet.variant, mk::NEKO_VARIANTS - 1, "tout noir");
    }

    /// G80 : l'enigme du temple moussu, celle du temple de la jungle de Minecraft : un levier seul ne fait rien ;
    /// le plus loin de l'escalier, puis le plus proche, rabaisser le plus proche, puis le plus loin : les poussoirs
    /// gluants tirent un bloc du sol de la grande salle, et l'on descend au second coffre, garni.
    #[test]
    fn temple_secret_opens_like_minecraft() {
        let s = find(Kind::Temple);
        let mut srv = around(&s, 40);
        let chest = at(&s, st::JUNGLE_SECRET);
        assert_eq!(srv.world.get(chest).map(|x| x.0), Some(CHEST));
        assert!(srv.world.chests[&chest].iter().flatten().count() >= 1, "le coffre cache est garni");
        let [near, _, far] = st::JUNGLE_LEVERS.map(|d| at(&s, d));
        let pull = |srv: &mut Server, p: [i32; 3], on: bool| {
            let (b, m) = srv.world.get(p).unwrap();
            assert_eq!(b, LEVER);
            srv.world.set(p, LEVER, if on { m | 1 } else { m & !1 });
            // Un poussoir en pousse un autre, de sept cents kilos : il lui faut quatre secondes.
            for _ in 0..60 {
                srv.tick_signal();
            }
        };
        for _ in 0..20 {
            srv.tick_signal();
        }
        let floor = at(&s, st::JUNGLE_FLOOR);
        let shut = |srv: &Server| srv.world.get(floor).is_some_and(|x| x.0 == COBBLE || x.0 == MOSS);
        assert!(shut(&srv), "au repos, le sol est entier");
        for l in st::JUNGLE_LEVERS.map(|d| at(&s, d)) {
            pull(&mut srv, l, true);
            pull(&mut srv, l, false);
            assert!(shut(&srv), "un levier seul ne fait rien");
        }
        pull(&mut srv, far, true);
        pull(&mut srv, near, true);
        pull(&mut srv, near, false);
        pull(&mut srv, far, false);
        assert_eq!(srv.world.get(floor).map(|x| x.0), Some(AIR), "un bloc du sol est tire");
        assert_eq!(srv.world.get([floor[0], floor[1] - 1, floor[2]]).map(|x| x.0), Some(AIR), "on descend a la cache");
    }

    #[test]
    fn dojo_traps_are_loaded_and_shoot() {
        // G90 : le lanceur du dojo tient sa pile, la jarre garnie sa trouvaille ; la plaque devant le lanceur le fait
        // tirer. G95 : dans le dōjō de Minecraft de la generation 4, aux places que lui donnent ses gabarits ; ceux des
        // salles ont leurs boutons (la plaque est posee ici devant le premier qui tient des fleches).
        let s = find(Kind::Dojo);
        let mut srv = around(&s, 96);
        let mut traps: Vec<([i32; 3], [i32; 3])> = srv
            .world
            .chests
            .keys()
            .filter_map(|q| {
                let (b, m) = srv.world.get(*q)?;
                let f = shared::signal::DIRS6[(m & 7).min(5) as usize];
                (b == DISPENSER && m >> 4 & 3 != 0 && items::count(&srv.world.chests[q], items::ARROW) > 0).then_some((*q, [q[0] + f[0], q[1] + f[1], q[2] + f[2]]))
            })
            .collect();
        traps.sort();
        let (d, plate) = *traps.first().expect("un lanceur a fleches");
        let arrows = items::count(&srv.world.chests[&d], items::ARROW);
        assert!((4..=8).contains(&arrows), "{arrows} fleches");
        let pots = srv.world.chests.iter().filter(|(q, v)| srv.world.get(**q).is_some_and(|(b, m)| b == shared::haniwa::HANIWA && m & shared::shiren::POT_LOOT != 0) && v[0].is_some()).count();
        assert!(pots > 0, "une jarre garnie");
        let buttons = srv.world.chests.keys().filter(|q| srv.world.get(**q).is_some_and(|x| x.0 == DISPENSER)).count();
        assert!(buttons >= 4, "{buttons} lanceurs");
        if srv.world.get(plate).map(|x| x.0) != Some(shared::blocks::STONE_PLATE) {
            srv.world.set(plate, shared::blocks::STONE_PLATE, 0);
        }
        for _ in 0..6 {
            srv.tick_signal();
        }
        assert!(srv.projs.is_empty(), "au repos, rien ne part");
        let _rx = player(&mut srv, [plate[0] as f64 + 0.5, plate[1] as f64, plate[2] as f64 + 0.5]);
        for _ in 0..8 {
            srv.tick_signal();
        }
        assert_eq!(srv.projs.len(), 1, "la plaque fait tirer le lanceur");
        assert_eq!(items::count(&srv.world.chests[&d], items::ARROW), arrows - 1);
    }

    #[test]
    fn temple_trap_shoots_and_tomb_trap_explodes() {
        // G80 : temple : chaque corde fait tirer son lanceur, charge d'une ou deux piles de 2 a 7 fleches.
        let s = find(Kind::Temple);
        let mut srv = around(&s, 40);
        let droppers = st::JUNGLE_DISPENSERS.map(|d| at(&s, d));
        let loaded = droppers.map(|d| items::count(&srv.world.chests[&d], items::ARROW));
        for n in loaded {
            assert!((2..=14).contains(&n), "lanceur charge : {n}");
        }
        for _ in 0..6 {
            srv.tick_signal();
        }
        assert!(srv.projs.is_empty(), "au repos, rien ne part");
        let wire = at(&s, st::JUNGLE_WIRES[0]);
        assert_eq!(srv.world.get(wire).map(|x| x.0), Some(TRIPWIRE));
        let _rx = player(&mut srv, [wire[0] as f64 + 0.5, wire[1] as f64, wire[2] as f64 + 0.5]);
        for _ in 0..8 {
            srv.tick_signal();
        }
        assert_eq!(srv.projs.len(), 1, "la premiere corde fait tirer le lanceur du bout du couloir");
        assert_eq!(items::count(&srv.world.chests[&droppers[0]], items::ARROW), loaded[0] - 1);
        assert_eq!(items::count(&srv.world.chests[&droppers[1]], items::ARROW), loaded[1]);
        // La fleche file le long du couloir et touche l'intrus.
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert!(srv.clients[&1].hp < 20.0, "le piege blesse : {}", srv.clients[&1].hp);
        // La seconde corde, devant le coffre.
        let wire = at(&s, st::JUNGLE_WIRES[1]);
        assert_eq!(srv.world.get(wire).map(|x| x.0), Some(TRIPWIRE));
        srv.clients.get_mut(&1).unwrap().pos = [wire[0] as f64 + 0.5, wire[1] as f64, wire[2] as f64 + 0.5];
        for _ in 0..8 {
            srv.tick_signal();
        }
        assert_eq!(items::count(&srv.world.chests[&droppers[1]], items::ARROW), loaded[1] - 1, "le second lanceur tire");

        // Tombe : marcher sur la dalle amorce la charge, qui emporte les coffres.
        let s = find(Kind::Kofun);
        let mut srv = around(&s, 40);
        let chest = at(&s, [2, 1, 2]);
        assert_eq!(srv.world.get(chest).map(|x| x.0), Some(CHEST));
        assert!(srv.world.chests[&chest].iter().flatten().count() >= 1);
        let plate = at(&s, [0, 1, 0]);
        let _rx = player(&mut srv, [plate[0] as f64 + 0.5, plate[1] as f64, plate[2] as f64 + 0.5]);
        for _ in 0..4 {
            srv.tick_signal();
        }
        let charge = at(&s, [0, -1, 0]);
        assert_eq!(srv.world.get(charge).map(|x| x.0), Some(AIR), "amorcee");
        assert!(srv.world.falling.iter().any(|f| f.fuse.is_some()), "amorcee");
        for _ in 0..(5.0 / DT) as usize {
            srv.tick_falling();
        }
        assert_eq!(srv.world.get(charge).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.get(chest).map(|x| x.0), Some(AIR), "le souffle detruit le tresor");
    }
}
