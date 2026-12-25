//! Les creatures rares de la Suisse (lot B12 de son plan) : chacune se conduit comme son conte.
//! - La vouivre survole les eaux du Jura la nuit ; pour se baigner, elle pose son escarboucle sur la rive. Qui la prend
//!   l'a pour toujours, et la vouivre sur le dos.
//! - Le basilic fige qui croise son regard ; un miroir, tenu ou pose devant lui, le change en pierre.
//! - Le dahu ne sait marcher que d'un cote de la montagne. Appele de derriere, il se retourne, et roule.
//! - Le diable du pont n'est l'ennemi de personne : au bord d'un gouffre, il batit un pont dans la nuit, et prend le
//!   premier qui passe. Une bete fait l'affaire.
//! - Le nain de montagne repare un outil contre du lait ; qui se moque ne le revoit pas.
//! - Le servan vient la nuit a la ferme : du lait laisse pour lui, et il range ; rien, et il derange.
//! - L'automate horloger garde les coffres ; son ressort s'epuise, et qui le remonte s'en fait obeir un jour.
//! - La Creature du glacier fuit et regarde de loin ; elle vient a qui va mourir, le soigne et lui montre le village.
//! - La procession du glacier passe : on s'ecarte, on ouvre sa porte, et la chance entre.
use super::*;
use shared::apport as ap;
use shared::effects::{self as fx, Effect};
use shared::gen::Pays;
use shared::proto::sound as son;
use shared::suisse::betes::*;
use shared::suisse::contrees::{self, *};
use contrees::ALPAGE;
use shared::usa::dits::dit;
use shared::usa::faune::geste;

type Joueur = (u32, Vec3, Option<shared::items::Id>, bool);
type Pas = Option<(Vec3, Option<Vec3>)>;

/// Le pont du diable : quarante-huit blocs au plus, un rang toutes les demi-secondes.
const PONT: i32 = 48;
const RANG: u64 = 10;
/// Un automate remonte obeit un jour.
const OBEIT: u64 = 24_000;
/// Son ressort, une fois qu'il s'est mis en marche.
const RESSORT_TICKS: i32 = 500;
/// La vouivre se baigne vingt secondes ; volee, elle poursuit une minute.
const BAIN: i32 = 400;
const FURIE: i32 = 1200;
/// On prend une escarboucle posee en passant dessus.
const PRENDRE: f64 = 1.4;

/// Ce que fait la vouivre (`Faune::phase`).
const VOLE: u8 = 0;
const DESCEND: u8 = 1;
const BAIGNE: u8 = 2;
const REPREND: u8 = 3;
const FURIEUSE: u8 = 4;

/// Un pont que le diable batit : les rangs qui restent, ses deux bouts, pour qui.
#[derive(Clone, Debug)]
pub(crate) struct Ouvrage {
    pub(crate) mob: u32,
    pub(crate) client: u32,
    pub(crate) rangs: Vec<Vec<[i32; 3]>>,
    pub(crate) poses: Vec<[i32; 3]>,
    pub(crate) fini: bool,
}

/// Ce que le pays retient de ses rares pendant la partie.
#[derive(Default)]
pub(crate) struct Rares {
    /// L'escarboucle posee par chaque vouivre : le tas au sol.
    pub(crate) gemmes: HashMap<u32, u32>,
    pub(crate) ponts: Vec<Ouvrage>,
    /// L'automate remonte : par qui, jusqu'a quand.
    pub(crate) maitres: HashMap<u32, (u32, u64)>,
    /// Le dernier jour ou la Creature a secouru chacun ; la derniere nuit ou la procession lui a porte chance.
    secours: HashMap<u32, u64>,
    chance: HashMap<u32, u64>,
    /// Ceux que la procession a deja glaces : une phrase par nuit suffit.
    pub(crate) glaces: HashMap<u32, u64>,
}

fn plat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn milieu(q: [i32; 3]) -> Vec3 {
    Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5)
}

fn cap(yaw: f64) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
}

/// Du lait, d'un pis ou d'un seau.
fn lait(id: items::Id) -> bool {
    matches!(id, ap::LAIT_PLAINE | ap::LAIT_MONTAGNE | ap::LAIT_ALPAGE | items::MILK_BUCKET)
}

/// Ceux que l'on ne croise pas tous les soirs : l'espece, ses contrees, la chance a chaque essai (un toutes les trente
/// secondes), la nuit seulement, sa hauteur.
const RARES: [(shared::mobs::Espece, &[Pays], f64, bool, f64); 7] = [
    (VOUIVRE, &[TOURBIERE, PATURAGE_BOISE, COMBE, CRETES_SAPINS], 0.05, true, 12.0),
    (BASILIC, &[RIVE_ROSEAUX, HETRAIE, PLAINE_NOIRE], 0.03, true, 0.0),
    (DAHU, &[ALPAGE, EBOULIS, CRETES_CALCAIRES, PATURAGE_BOISE, FALAISES_BLANCHES], 0.05, false, 0.0),
    (DIABLE_DU_PONT, &[VALLEE_GRANIT, VALLEE_GLACIAIRE, EBOULIS], 0.05, true, 0.0),
    (NAIN, &[PESSIERE, ALPAGE, EBOULIS, SAPINS_EPICEAS, AROLES], 0.03, true, 0.0),
    (CREATURE_DU_GLACIER, &[GRAND_GLACIER, CIMES], 0.05, false, 0.0),
    (PROCESSION, &[GRAND_GLACIER], 0.06, true, 0.0),
];

/// Combien marchent ensemble.
const FILE: i32 = 7;

impl Server {
    /// Chaque tick du pays.
    pub(crate) fn tick_rares(&mut self) {
        self.tick_gemmes();
        self.tick_ponts();
        self.tick_boss_des_alpes();
        self.tick_donjons_suisses();
        if self.tick % 10 == 3 {
            self.tick_automates_remontes();
        }
        if self.tick % 20 == 11 {
            self.tick_procession();
        }
        if self.tick % 600 != 77 || !self.spawning {
            return;
        }
        if self.rules.difficulty == shared::rules::PEACEFUL || !self.game.on(shared::gamerules::SPAWN_MONSTERS) {
            return;
        }
        let (seed, jour) = (self.world.graine(), self.is_day());
        for (_, p) in self.presents() {
            let pays = shared::gen::pays_at(seed, p.x as i32, p.z as i32);
            for (e, ou, chance, nuit, haut) in RARES {
                if nuit && jour || !ou.contains(&pays) || self.mobs.iter().any(|m| m.skin == e && m.pos.distance(p) < 300.0) || !self.rng.chance(chance) {
                    continue;
                }
                if e == PROCESSION {
                    self.procession_pres_de(p);
                } else {
                    self.faire_paraitre(e, p, 26.0..46.0, haut);
                }
            }
            if !jour {
                self.servan_a_la_ferme(p);
            }
        }
    }

    /// Un mot dit tout haut : le dahu appele de derriere, le nain dont on se moque, le Rollibock que l'on nomme.
    pub(crate) fn ecouter_les_alpes(&mut self, id: u32, text: &str) {
        self.appeler_le_dahu(id);
        let bas = text.to_lowercase();
        let Some((p, tient)) = self.clients.get(&id).filter(|c| c.dim == self.dim).map(|c| (Vec3::from(c.pos), c.held())) else { return };
        if ["petit", "nabot", "minuscule", "nain", "tiny", "small", "dwarf", "小"].iter().any(|m| bas.contains(m)) {
            for m in self.mobs.iter().filter(|m| m.skin == NAIN && m.hp > 0.0 && m.pos.distance(p) < 12.0).map(|m| m.id).collect::<Vec<_>>() {
                self.nain_s_en_va(m);
                self.info(id, &dit("Il vous a entendu. On ne revoit pas un nain dont on s'est moqué.", &[]));
            }
        }
        if bas.contains("rollibock") && tient == Some(ap::COR_DES_ALPES) {
            self.reveiller_le_rollibock(id);
        }
    }

    /// Un bruit derriere un dahu : il se retourne, et ses pattes courtes sont du mauvais cote.
    pub(crate) fn appeler_le_dahu(&mut self, id: u32) {
        let Some((dim, p)) = self.clients.get(&id).map(|c| (c.dim, Vec3::from(c.pos))) else { return };
        if dim != self.dim {
            return;
        }
        let mut tombes = Vec::new();
        for m in self.mobs.iter_mut().filter(|m| m.skin == DAHU && m.hp > 0.0 && m.am.faune.temps <= 0 && m.am.faune.garde <= 0) {
            let d = plat(p - m.pos);
            if d.length() < 12.0 && d.normalize_or_zero().dot(cap(m.yaw)) < -0.3 {
                m.am.faune.temps = 50;
                m.yaw += std::f64::consts::PI;
                tombes.push(m.pos);
            }
        }
        for q in tombes {
            self.sound(cell(q), son::BETE, son::BETE_CRI);
            self.info(id, &dit("Le dahu se retourne… et roule !", &[]));
        }
    }

    fn fumee(&self, p: Vec3, n: u16) {
        self.broadcast(ServerMsg::Particles { kind: 1, pos: p.to_array(), delta: [0.3, 0.5, 0.3], speed: 0.03, count: n }, None);
    }

    fn mort_en_fumee(&mut self, mob: u32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) else { return };
        m.dead = true;
        let p = m.pos + Vec3::Y * 0.6;
        self.fumee(p, 24);
    }

    fn nain_s_en_va(&mut self, mob: u32) {
        self.mort_en_fumee(mob);
    }

    // ------------------------------------------------------------------ la vouivre

    /// Elle pose son escarboucle la.
    fn poser_l_escarboucle(&mut self, mob: u32, at: Vec3) {
        if self.rares.gemmes.contains_key(&mob) {
            return;
        }
        self.spawn_drop(at + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(ap::ESCARBOUCLE, 1), 1.0e9);
        self.rares.gemmes.insert(mob, self.next_drop - 1);
    }

    fn oter_l_escarboucle(&mut self, mob: u32) {
        if let Some(d) = self.rares.gemmes.remove(&mob) {
            self.drops.retain(|x| x.id != d);
            self.broadcast(ServerMsg::DropRemove { id: d }, None);
        }
    }

    fn tick_gemmes(&mut self) {
        if self.rares.gemmes.is_empty() {
            return;
        }
        let ici: HashSet<u32> = self.mobs.iter().filter(|m| m.skin == VOUIVRE && m.hp > 0.0 && !m.dead).map(|m| m.id).collect();
        for (mob, d) in self.rares.gemmes.clone() {
            let Some(at) = self.drops.iter().find(|x| x.id == d).map(|x| x.pos) else {
                self.rares.gemmes.remove(&mob);
                continue;
            };
            // Morte, ou partie, elle n'a plus rien a garder ici.
            if !ici.contains(&mob) {
                self.oter_l_escarboucle(mob);
                continue;
            }
            if self.tick % 8 == 0 {
                self.broadcast(ServerMsg::Particles { kind: 34, pos: (at + Vec3::Y * 0.3).to_array(), delta: [0.1, 0.1, 0.1], speed: 0.02, count: 2 }, None);
            }
            let voleur = self.presents().into_iter().find(|(id, p)| p.distance(at) < PRENDRE && self.clients.get(id).is_some_and(|c| !c.dead && shared::rules::touches(c.mode))).map(|x| x.0);
            let Some(id) = voleur else { continue };
            self.oter_l_escarboucle(mob);
            if !self.donner_legende(id, ap::ESCARBOUCLE) {
                // Il n'y a qu'une escarboucle par vie : la seconde se brise.
                self.info(id, &dit("La pierre se brise dans votre main : on ne vole la vouivre qu'une fois.", &[]));
                self.give(id, Stack::new(items::DIAMOND, 2));
            }
            self.give_xp(id, 60);
            self.tell(id, &dit("Un cri, au-dessus de l'eau. La vouivre a vu sa pierre s'éteindre. Courez !", &[]), shared::proto::chat::INFO);
            self.sound(cell(at), son::BETE, son::BETE_CRI);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                (m.am.faune.phase, m.am.faune.temps, m.am.faune.proie, m.target) = (FURIEUSE, FURIE, None, Some(id));
            }
        }
    }

    // ------------------------------------------------------------------ le diable et son pont

    /// Ou poser un pont, du bord ou se tient ce joueur, la ou il regarde : les rangs du tablier, trois blocs de large.
    pub(crate) fn plan_du_pont(&self, p: Vec3, yaw: f64) -> Option<Vec<Vec<[i32; 3]>>> {
        let d = cap(yaw);
        let (dx, dz) = if d.x.abs() > d.z.abs() { (d.x.signum() as i32, 0) } else { (0, d.z.signum() as i32) };
        let o = cell(p);
        let y = o[1] - 1;
        // Le sol, a cette hauteur ou un bloc a cote ; sinon c'est le vide.
        let plein = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, m)| blocks::solid(b, m));
        let sol = |k: i32| (-1..=1).any(|h| plein([o[0] + dx * k, y + h, o[2] + dz * k]));
        let vide = |k: i32| (-4..=1).all(|h| !plein([o[0] + dx * k, y + h, o[2] + dz * k]));
        let bord = (1..=4).find(|k| vide(*k))?;
        let fin = (bord + 2..=bord + PONT).find(|k| sol(*k))?;
        Some((bord..fin).map(|k| (-1..=1).map(|c| [o[0] + dx * k + dz * c, y, o[2] + dz * k + dx * c]).collect()).collect())
    }

    /// Le marche avec le diable.
    fn diable_batit(&mut self, id: u32, mob: u32) {
        if let Some(p) = self.rares.ponts.iter().find(|p| p.mob == mob) {
            let quoi = if p.fini { dit("« C'est fait. Passe donc ! Le premier qui traverse est à moi. »", &[]) } else { dit("« Laisse-moi travailler. L'aube vient vite. »", &[]) };
            return self.info(id, &quoi);
        }
        let Some((p, yaw)) = self.clients.get(&id).map(|c| (Vec3::from(c.pos), c.yaw)) else { return };
        let plan = self.plan_du_pont(p, yaw).filter(|r| r.iter().flatten().all(|q| self.may_build(id, *q)));
        let Some(rangs) = plan else {
            return self.info(id, &dit("« Mets-toi au bord d'un gouffre, regarde l'autre rive, et reparle-m'en. Quarante-huit pas, pas un de plus. »", &[]));
        };
        self.rares.ponts.push(Ouvrage { mob, client: id, rangs, poses: Vec::new(), fini: false });
        self.tell(id, &dit("« Un pont avant l'aube. Je ne demande qu'une chose : le premier qui le passera. » Il se frotte les mains.", &[]), shared::proto::chat::INFO);
    }

    fn tick_ponts(&mut self) {
        if self.rares.ponts.is_empty() {
            return;
        }
        let tous = std::mem::take(&mut self.rares.ponts);
        for mut o in tous {
            // Le diable parti (ou tue), le chantier s'arrete la.
            let Some(la) = self.mobs.iter().find(|m| m.id == o.mob && m.hp > 0.0 && !m.dead).map(|m| m.pos) else { continue };
            if !o.rangs.is_empty() {
                if self.tick % RANG == 0 {
                    let r = o.rangs.remove(0);
                    let c = r[1];
                    for q in r {
                        if self.world.get(q).is_some_and(|(b, m)| !blocks::solid(b, m)) {
                            self.world.set(q, shared::ishi::block(shared::ishi::GRANITE_GRIS), 0);
                            o.poses.push(q);
                        }
                    }
                    self.sound(c, son::BETE, son::BETE_MARTEAU);
                    self.broadcast(ServerMsg::Particles { kind: 2, pos: (milieu(c) + Vec3::Y).to_array(), delta: [1.0, 0.2, 1.0], speed: 0.02, count: 8 }, None);
                    if o.rangs.is_empty() {
                        o.fini = true;
                        self.tell(o.client, &dit("Le pont est fini. De l'autre côté, quelqu'un attend, et cela sent le soufre. Envoyez-y une bête la première…", &[]), shared::proto::chat::INFO);
                        // Il attend au bout.
                        let bout = milieu(c) + Vec3::Y;
                        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == o.mob) {
                            (m.pos, m.vel) = (bout, Vec3::ZERO);
                            m.am.faune.chez = Some(bout);
                        }
                        self.fumee(bout, 20);
                    }
                }
                self.rares.ponts.push(o);
                continue;
            }
            // Fini : le premier pied au milieu du pont.
            let sur = |p: Vec3| o.poses.iter().skip(o.poses.len() / 3).any(|q| (p.x - q[0] as f64 - 0.5).abs() < 0.7 && (p.z - q[2] as f64 - 0.5).abs() < 0.7 && (0.4..3.0).contains(&(p.y - q[1] as f64)));
            let bete = self.mobs.iter().any(|m| m.id != o.mob && m.hp > 0.0 && !mk::hostile(m.kind) && !mk::vehicle(m.kind) && !mk::spectral(m.kind) && m.kind != mk::VILLAGER && sur(m.pos));
            let passant = self.presents().into_iter().find(|(id, p)| sur(*p) && self.clients.get(id).is_some_and(|c| !c.dead && shared::rules::touches(c.mode))).map(|x| x.0);
            if bete {
                self.fumee(la, 40);
                self.sound(cell(la), son::EXPLOSION, 0);
                self.tell(o.client, &dit("Une bête, la première ! Le diable hurle, tape du pied, et disparaît. Le pont est à vous, pour toujours.", &[]), shared::proto::chat::INFO);
                self.give_xp(o.client, 100);
                self.spawn_drop(la + Vec3::Y, Vec3::Y * 3.0, Stack::new(items::GOLD_INGOT, 6), 0.5);
                self.mort_en_fumee(o.mob);
            } else if let Some(id) = passant {
                self.tell(id, &dit("« Le premier ! » Une main froide passe dans votre dos. Il vous a pris un peu de vous.", &[]), shared::proto::chat::INFO);
                self.pay_levels(id, 3);
                self.give_effect(id, Effect::new(fx::WEAKNESS, 0, 2400));
                self.sound(cell(la), son::BETE, son::BETE_CRI);
                self.mort_en_fumee(o.mob);
            } else {
                self.rares.ponts.push(o);
            }
        }
    }

    // ------------------------------------------------------------------ le servan

    /// La nuit, dans une ferme (trois betes et un coffre), un servan peut venir.
    fn servan_a_la_ferme(&mut self, p: Vec3) {
        if self.mobs.iter().any(|m| m.skin == SERVAN && m.pos.distance(p) < 200.0) || !self.rng.chance(0.2) {
            return;
        }
        let Some(c) = self.world.chests.keys().find(|c| milieu(**c).distance(p) < 40.0 && self.world.get(**c).is_some_and(|b| b.0 == CHEST)).copied() else { return };
        let betes = self.mobs.iter().filter(|m| shared::suisse::betes::de_la_ferme(m.skin) && m.pos.distance(milieu(c)) < 14.0).count();
        if betes >= 3 {
            self.faire_paraitre(SERVAN, milieu(c), 3.0..8.0, 0.0);
        }
    }

    /// Le servan a fini : content, il a range et soigne les betes ; sinon, il a tout mis sens dessus dessous. Rien ne se
    /// perd jamais.
    pub(crate) fn servan_passe(&mut self, mob: u32, content: bool) {
        let Some(p) = self.mobs.iter().find(|m| m.id == mob && !m.dead).map(|m| m.pos) else { return };
        let coffres: Vec<[i32; 3]> = self.world.chests.keys().filter(|c| milieu(**c).distance(p) < 12.0 && self.world.get(**c).is_some_and(|b| b.0 == CHEST)).copied().collect();
        if content || self.game.on(shared::gamerules::MOB_GRIEFING) {
            for c in coffres {
                let Some(v) = self.world.chests.get_mut(&c) else { continue };
                if content {
                    ranger(v);
                } else {
                    for i in (1..v.len()).rev() {
                        v.swap(i, self.rng.range(0, i as i32 + 1) as usize);
                    }
                }
                self.cont_dirty.insert(c);
            }
        }
        if content {
            self.nourrir_autour(p, 14.0);
            for m in self.mobs.iter_mut().filter(|m| shared::suisse::betes::de_la_ferme(m.skin) && m.pos.distance(p) < 14.0) {
                m.hp = m.max_hp();
            }
        }
        let quoi = if content { dit("Au matin, l'étable est rangée et les bêtes sont soignées. Le bol de lait est vide.", &[]) } else { dit("Quelqu'un a tout dérangé dans l'étable. On n'avait rien laissé pour le servan.", &[]) };
        for (id, _) in self.presents().into_iter().filter(|x| x.1.distance(p) < 48.0) {
            self.info(id, &quoi);
        }
        self.mort_en_fumee(mob);
    }

    // ------------------------------------------------------------------ l'automate remonte

    /// Il suit son maitre, et frappe le monstre le plus proche.
    fn tick_automates_remontes(&mut self) {
        let tick = self.tick;
        self.rares.maitres.retain(|_, m| m.1 > tick);
        for (mob, (id, _)) in self.rares.maitres.clone() {
            let Some((p, pret, coup)) = self.mobs.iter().find(|m| m.id == mob && m.hp > 0.0).map(|m| (m.pos, m.am.faune.repos <= 0, m.melee())) else { continue };
            let maitre = self.clients.get(&id).filter(|c| !c.dead && c.dim == self.dim).map(|c| Vec3::from(c.pos));
            let ennemi = self.mobs.iter().filter(|m| m.id != mob && m.hp > 0.0 && mk::hostile(m.kind) && !shared::usa::faune::boss(m.skin) && m.pos.distance(p) < 12.0).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p))).map(|m| (m.id, m.pos));
            if let Some((e, la)) = ennemi.filter(|e| pret && e.1.distance(p) < 2.6) {
                self.nio_smash(e, coup, plat(la - p).normalize_or_zero() * 8.0 + Vec3::Y * 4.0, mob);
                self.sound(cell(p), son::BETE, son::BETE_MARTEAU);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos) = (geste::ABAT, 10, 24);
                }
            }
            let but = ennemi.map(|e| e.1).or(maitre);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                m.am.faune.but = but.map(|b| (b, ennemi.is_some() as i32));
            }
        }
    }

    // ------------------------------------------------------------------ la Creature, la procession

    /// Elle rejoint qui va mourir : de quoi tenir, et le chemin du village.
    pub(crate) fn secourir(&mut self, id: u32) {
        let jour = self.day;
        if self.rares.secours.insert(id, jour) == Some(jour) {
            return;
        }
        self.give_effect(id, Effect::new(fx::REGENERATION, 1, 300));
        self.give_effect(id, Effect::new(fx::RESISTANCE, 0, 600));
        if let Some(c) = self.clients.get_mut(&id) {
            c.frozen = 0;
            c.hunger = c.hunger.max(10.0);
            c.stats_dirty = true;
        }
        self.give(id, Stack::new(ap::FOURRURE, 1));
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        self.tell(id, &dit("Une ombre immense vous couvre de sa fourrure, sans un mot.", &[]), shared::proto::chat::INFO);
        if let Some(v) = shared::villages::chercher(self.world.graine(), p.x as i32, p.z as i32, 3000) {
            let d = Vec3::new(v[0] as f64 - p.x, 0.0, v[2] as f64 - p.z);
            self.tell(id, &dit("Elle montre du doigt {} : là-bas, à {} pas, il y a un village.", &[shared::suisse::montagne::direction(d.x, d.z), &format!("{:.0}", d.length())]), shared::proto::chat::INFO);
        }
    }

    pub(crate) fn a_secourir(&self, id: u32) -> bool {
        self.rares.secours.get(&id) != Some(&self.day) && self.clients.get(&id).is_some_and(|c| !c.dead && (c.hp <= 8.0 || c.hunger <= 4.0 || c.frozen > 80))
    }

    /// Sept marcheurs, l'un derriere l'autre, qui traversent le glacier.
    pub(crate) fn procession_pres_de(&mut self, p: Vec3) -> bool {
        let a = self.rng.d() * std::f64::consts::TAU;
        let (d, cote) = (cap(a), cap(a + std::f64::consts::FRAC_PI_2));
        let depart = p - d * 38.0 + cote * 9.0;
        let mut n = 0;
        for k in 0..FILE {
            let q = depart - d * (k as f64 * 1.8);
            let Some(y) = self.top_solid(q.x.floor() as i32, q.z.floor() as i32) else { continue };
            let pos = Vec3::new(q.x, y as f64 + 1.0, q.z);
            if (pos.y - p.y).abs() < 24.0 && self.fits(PROCESSION, pos) {
                self.spawn_mob(PROCESSION, pos, a, mk::max_hp(PROCESSION));
                if let Some(m) = self.mobs.last_mut() {
                    m.am.faune.but = Some((d, 0));
                }
                n += 1;
            }
        }
        n > 0
    }

    /// Une porte ouverte pres d'eux : la chance entre. Sur leur chemin : le froid.
    fn tick_procession(&mut self) {
        let file: Vec<Vec3> = self.mobs.iter().filter(|m| m.skin == PROCESSION && !m.dead).map(|m| m.pos).collect();
        if file.is_empty() {
            return;
        }
        let jour = self.day;
        for (id, p) in self.presents() {
            if !self.clients.get(&id).is_some_and(|c| !c.dead && shared::rules::touches(c.mode)) {
                continue;
            }
            if file.iter().any(|q| q.distance(p) < 1.7) {
                self.give_effect(id, Effect::new(fx::SLOWNESS, 2, 100));
                if let Some(c) = self.clients.get_mut(&id) {
                    c.frozen = (c.frozen + 60).min(200);
                    c.stats_dirty = true;
                }
                if self.rares.glaces.insert(id, jour) != Some(jour) {
                    self.info(id, &dit("Un froid vous traverse. On ne se met pas sur leur chemin.", &[]));
                }
            } else if self.rares.chance.get(&id) != Some(&jour) && file.iter().any(|q| q.distance(p) < 32.0) && self.porte_ouverte(p) {
                self.rares.chance.insert(id, jour);
                self.give_effect(id, Effect::new(fx::LUCK, 0, 24_000));
                self.info(id, &dit("Vous leur avez laissé votre porte ouverte. La chance est entrée avec le courant d'air.", &[]));
            }
        }
    }

    /// Une porte ouverte a huit blocs.
    fn porte_ouverte(&self, p: Vec3) -> bool {
        let o = cell(p);
        (-8..=8).any(|x| (-8..=8).any(|z| (-2..=2).any(|y| self.world.get([o[0] + x, o[1] + y, o[2] + z]).is_some_and(|(b, m)| shared::woods::is_door(b) && m & blocks::DOOR_OPEN != 0))))
    }

    // ------------------------------------------------------------------ la main

    /// Le clic droit sur une creature de legende. Vrai s'il a servi.
    pub(crate) fn rare_interact(&mut self, id: u32, mob: u32) -> bool {
        let Some((e, phase, garde)) = self.mobs.iter().find(|m| m.id == mob && m.hp > 0.0 && (de_legende(m.skin) || m.skin == SERVANTE)).map(|m| (m.skin, m.am.faune.phase, m.am.faune.garde)) else { return false };
        match e {
            DIABLE_DU_PONT => self.diable_batit(id, mob),
            DAHU if garde > 0 => {
                // Assomme, il se laisse peigner.
                self.give(id, Stack::new(ap::FOURRURE, 2));
                self.give_xp(id, 20);
                self.info(id, &dit("Vous peignez le dahu, étourdi. Il se relève et repart, toujours du même côté.", &[]));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    m.am.faune.garde = 0;
                }
            }
            SERVANTE => return self.a_la_servante(id, mob),
            NAIN => return self.nain_repare(id, mob, phase),
            AUTOMATE_HORLOGER if phase == 1 => {
                self.rares.maitres.insert(mob, (id, self.tick + OBEIT));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    (m.am.faune.phase, m.am.faune.proie, m.am.faune.but, m.target, m.pet.kept) = (2, None, None, None, true);
                }
                self.sound([0; 3], son::LEVER, 0);
                self.info(id, &dit("Vous remontez son ressort. L'automate s'incline : il vous suivra un jour entier.", &[]));
            }
            _ => return false,
        }
        true
    }

    /// Ce que porte la servante passe dans la main du convive.
    fn servir_le_the(&mut self, mob: u32, id: u32) {
        let Some(st) = self.world.cargo.get_mut(&mob).and_then(|v| v.first_mut().and_then(Option::take)) else { return };
        self.world.cargo.remove(&mob);
        self.give(id, st);
        let p = self.mobs.iter().find(|m| m.id == mob).map_or([0; 3], |m| cell(m.pos));
        self.sound(p, son::NOTE + 8, 14);
        self.info(id, &dit("La servante s'incline : {}, pour vous.", &[&items::name(st.id)]));
    }

    /// La servante : on lui confie ce que l'on tient, s'il se mange ou se boit ; accroupi, la main vide, on la reprend.
    fn a_la_servante(&mut self, id: u32, mob: u32) -> bool {
        let Some((tenu, bas, creatif)) = self.clients.get(&id).map(|c| (c.inv[c.sel], c.sneaking, c.mode == shared::rules::CREATIVE)) else { return false };
        let charge = self.world.cargo.get(&mob).is_some_and(|v| v.iter().any(Option::is_some));
        match tenu {
            None if bas => {
                let p = self.mobs.iter().find(|m| m.id == mob).map_or(Vec3::ZERO, |m| m.pos);
                for st in self.world.cargo.remove(&mob).unwrap_or_default().into_iter().flatten() {
                    self.spawn_drop(p + Vec3::Y * 0.6, Vec3::Y * 2.0, st, 0.5);
                }
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    m.dead = true;
                }
                self.give(id, Stack::new(ap::SERVANTE_THE, 1));
            }
            Some(st) if !charge && items::meal(st.id).is_some() => {
                self.world.cargo.insert(mob, vec![Some(Stack { n: 1, ..st })]);
                if let Some(c) = self.clients.get_mut(&id).filter(|_| !creatif) {
                    c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                    c.inv_dirty = true;
                }
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    (m.am.faune.proie, m.am.faune.garde) = (Some((id, 0)), 0);
                }
                self.info(id, &dit("Son ressort se tend. Elle part servir.", &[]));
            }
            _ => self.info(id, &dit("Donnez-lui une tasse ou un plat. Accroupi, la main vide, vous la reprenez.", &[])),
        }
        true
    }

    fn nain_repare(&mut self, id: u32, mob: u32, phase: u8) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        if phase == 0 && lait(st.id) {
            let creatif = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
            if let Some(c) = self.clients.get_mut(&id).filter(|_| !creatif) {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
            if !creatif && st.id == items::MILK_BUCKET {
                self.give(id, Stack::new(items::BUCKET, 1));
            }
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                (m.am.faune.phase, m.am.faune.temps) = (1, 2400);
            }
            self.info(id, &dit("Il boit tout, s'essuie la barbe, et tend la main vers vos outils.", &[]));
            return true;
        }
        let plein = items::max_dur(st.id);
        if phase == 1 && plein > 0 && st.dur < plein {
            if let Some(c) = self.clients.get_mut(&id) {
                c.inv[c.sel] = Some(Stack { dur: plein, ..st });
                c.inv_dirty = true;
            }
            let p = self.mobs.iter().find(|m| m.id == mob).map_or([0; 3], |m| cell(m.pos));
            self.sound(p, son::SMITH, 0);
            self.info(id, &dit("Trois coups de marteau, et l'outil est comme neuf. Le nain est déjà parti.", &[]));
            self.nain_s_en_va(mob);
            return true;
        }
        if phase == 0 {
            self.info(id, &dit("Il regarde votre sac. Il a soif, et ce n'est pas d'eau.", &[]));
            return true;
        }
        false
    }
}

/// Range un coffre : les piles pareilles se rejoignent, le tout par ordre. Rien ne se perd.
pub(crate) fn ranger(v: &mut [Slot]) {
    let mut tas: Vec<Stack> = Vec::new();
    for st in v.iter_mut().filter_map(Option::take) {
        let mut reste = st;
        for t in tas.iter_mut().filter(|t| (Stack { n: 1, ..**t }) == (Stack { n: 1, ..st })) {
            let pris = reste.n.min(items::max_stack(t.id).saturating_sub(t.n));
            t.n += pris;
            reste.n -= pris;
        }
        if reste.n > 0 {
            tas.push(reste);
        }
    }
    tas.sort_by_key(|t| (t.id, std::cmp::Reverse(t.n)));
    for (c, t) in v.iter_mut().zip(tas) {
        *c = Some(t);
    }
}

impl crate::tour::Tour<'_> {
    /// Celles qui marchent. Rien : elle fait comme les autres betes.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn rare_step(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        let frappee = m.hp < m.am.faune.vie;
        match m.skin {
            BASILIC => self.basilic(m, players, speed, day, difficulty, paths, acts),
            DAHU => self.dahu(m, players, speed),
            DIABLE_DU_PONT => self.diable(m, players, day),
            NAIN => self.nain(m, frappee, day),
            SERVAN => self.servan(m, speed, day, difficulty, paths),
            AUTOMATE_HORLOGER => self.horloger(m, players, frappee, speed, difficulty, paths, acts),
            CREATURE_DU_GLACIER => self.creature(m, players, frappee, speed, difficulty, paths, acts),
            PROCESSION => self.marcheur(m, day, speed),
            SERVANTE => self.servante(m, players, speed, difficulty, paths),
            ROLLIBOCK => self.rollibock(m, players, speed, difficulty, paths, acts),
            _ => None,
        }
    }

    /// La servante a the : une tasse dans les mains, elle va au convive le plus proche qui n'est pas celui qui la lui a
    /// donnee, s'incline, et revient a sa place. Personne : elle la rapporte.
    fn servante(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, difficulty: u8, paths: &mut u32) -> Pas {
        m.panic = 0.0;
        let chez = *m.am.faune.chez.get_or_insert(m.pos);
        let portee = self.srv.world.cargo.get(&m.id).and_then(|v| v.first().copied().flatten());
        if portee.is_none() {
            let d = plat(chez - m.pos);
            return Some((if d.length() > 0.8 { steer(&self.srv.world, m, chez, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, (d.length() > 0.8).then(|| d.normalize())));
        }
        (m.am.faune.geste, m.am.faune.reste) = (geste::SOUFFLE, 3);
        let donneur = m.am.faune.proie.map(|p| p.0);
        let proche = |autre: bool| players.iter().filter(|p| !p.3 && p.1.distance(chez) < 24.0 && (Some(p.0) != donneur) == autre).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos))).map(|p| (p.0, p.1));
        m.am.faune.garde += 1;
        // Dix secondes d'attente avant de la rendre a celui qui l'a donnee.
        let Some((id, p)) = proche(true).or_else(|| if m.am.faune.garde > 200 { proche(false) } else { None }) else { return Some((Vec3::ZERO, None)) };
        let d = plat(p - m.pos);
        if d.length() < 1.7 && (p.y - m.pos.y).abs() < 2.0 {
            let mob = m.id;
            (m.am.faune.geste, m.am.faune.reste, m.am.faune.garde) = (geste::ABAT, 24, 0);
            self.plus(move |s| s.servir_le_the(mob, id));
            return Some((Vec3::ZERO, Some(d.normalize_or_zero())));
        }
        Some((steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths), Some(d.normalize_or_zero())))
    }

    /// Le basilic : qui le regarde dans les yeux se fige, puis se change peu a peu en pierre. Son regard, dans un miroir,
    /// le change lui-meme.
    #[allow(clippy::too_many_arguments)]
    fn basilic(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        if self.partie_au_jour(m, day) {
            return Some((Vec3::ZERO, None));
        }
        let Some((id, p, d)) = self.voyageur(m, players, 24.0) else {
            m.target = None;
            return Some((m.wander * speed * 0.5, None));
        };
        m.target = Some(id);
        let dir = plat(p - m.pos).normalize_or_zero();
        let yeux = m.pos + Vec3::Y * 0.9;
        let vu = d < 12.0 && self.regarde(id, m.pos) && shared::path::sees(&self.srv.world, yeux, p + Vec3::Y * 1.62);
        let miroir = |b: shared::items::Id| b == ap::MIROIR as items::Id;
        let tenu = players.iter().any(|q| q.0 == id && q.2.is_some_and(miroir));
        let pose = (self.srv.tick + m.id as u64).is_multiple_of(10) && {
            let o = cell(m.pos);
            (-3..=3).any(|x| (-3..=3).any(|z| (0..=2).any(|y| self.srv.world.get([o[0] + x, o[1] + y, o[2] + z]).is_some_and(|b| b.0 == ap::MIROIR))))
        };
        if vu && tenu || pose {
            acts.push(Act::Send(ServerMsg::Particles { kind: 14, pos: yeux.to_array(), delta: [0.4, 0.5, 0.4], speed: 0.03, count: 40 }));
            for st in [Stack::new(STONE as items::Id, 6), Stack::new(items::FEATHER, 3), Stack::new(items::GOLD_NUGGET, 9)] {
                acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, st));
            }
            self.sound(cell(m.pos), son::BETE, son::BETE_FEND);
            self.plus(move |s| {
                s.give_xp(id, 40);
                s.info(id, &dit("Le basilic se voit dans le miroir. Il n'en reste qu'un tas de pierres.", &[]));
            });
            m.dead = true;
            return Some((Vec3::ZERO, None));
        }
        if vu {
            m.am.faune.garde += 1;
            (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 4);
            if m.am.faune.garde % 10 == 1 {
                self.plus(move |s| {
                    s.give_effect(id, Effect::new(fx::SLOWNESS, 5, 30));
                    s.give_effect(id, Effect::new(fx::MINING_FATIGUE, 2, 30));
                });
            }
            if m.am.faune.garde == 1 {
                self.info(id, &dit("Son regard vous fige. Détournez les yeux !", &[]));
            }
            if m.am.faune.garde > 60 && m.am.faune.garde % 20 == 0 {
                acts.push(Act::Hurt(id, 2.0, Vec3::ZERO, m.id));
            }
        } else {
            m.am.faune.garde = 0;
        }
        self.mord(m, id, p, acts);
        Some((if d > 1.0 { steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, Some(dir)))
    }

    /// Le dahu suit la pente, toujours du meme cote ; retourne, il roule jusqu'en bas et reste etourdi.
    fn dahu(&mut self, m: &mut Mob, players: &[Joueur], speed: f64) -> Pas {
        let f = &mut m.am.faune;
        let sol = |x: f64, z: f64| self.srv.top_solid(x.floor() as i32, z.floor() as i32).map_or(m.pos.y, |y| y as f64);
        let pente = Vec3::new(sol(m.pos.x + 3.0, m.pos.z) - sol(m.pos.x - 3.0, m.pos.z), 0.0, sol(m.pos.x, m.pos.z + 3.0) - sol(m.pos.x, m.pos.z - 3.0));
        if f.temps > 0 {
            f.temps -= 1;
            (f.geste, f.reste) = (geste::COUCHE, 3);
            if f.temps == 0 {
                f.garde = 240;
            }
            // Il roule dans la pente.
            let bas = if pente.length() > 0.5 { -pente.normalize() } else { -cap(m.yaw) };
            return Some((bas * speed * 2.6, Some(bas)));
        }
        if f.garde > 0 {
            f.garde -= 1;
            (f.geste, f.reste) = (geste::COUCHE, 3);
            return Some((Vec3::ZERO, None));
        }
        // Le cote court de ses pattes : a gauche ou a droite, selon le dahu.
        let cote = if m.id % 2 == 0 { 1.0 } else { -1.0 };
        let vers = if pente.length() > 0.8 { Vec3::new(pente.z, 0.0, -pente.x).normalize() * cote } else { cap(m.yaw + 0.03 * cote) };
        let presse = players.iter().any(|p| !p.3 && p.1.distance(m.pos) < 9.0 && !self.accroupi(p.0));
        Some((vers * speed * if presse { 1.9 } else { 0.7 }, Some(vers)))
    }

    /// Le diable du pont attend, et suit du regard ; l'aube venue, il s'en va, pont ou pas.
    fn diable(&mut self, m: &mut Mob, players: &[Joueur], day: bool) -> Pas {
        m.hp = m.max_hp();
        let au_travail = self.srv.rares.ponts.iter().any(|p| p.mob == m.id);
        if day && !au_travail && !m.pet.kept {
            acts_fumee(self, m.pos);
            m.dead = true;
        }
        let regarde = self.pres(m, players).filter(|p| p.2 < 24.0).map(|p| plat(p.1 - m.pos).normalize_or_zero());
        Some((Vec3::ZERO, regarde))
    }

    /// Le nain vaque a ses affaires ; frappe, il disparait.
    fn nain(&mut self, m: &mut Mob, frappee: bool, day: bool) -> Pas {
        let f = &mut m.am.faune;
        f.temps -= 1;
        if f.phase == 1 && f.temps <= 0 {
            f.phase = 0;
        }
        if frappee && f.vie > 0.0 || day && !m.pet.kept && self.rng.range(0, 400) == 0 {
            acts_fumee(self, m.pos);
            m.dead = true;
        }
        if m.am.faune.phase == 1 { Some((Vec3::ZERO, None)) } else { None }
    }

    /// Le servan cherche son lait, puis le coffre.
    fn servan(&mut self, m: &mut Mob, speed: f64, day: bool, difficulty: u8, paths: &mut u32) -> Pas {
        m.am.faune.garde += 1;
        if m.am.faune.phase == 0 {
            let bol = self.srv.drops.iter().filter(|d| lait(d.stack.id) && self.reste(d) > 0 && d.pos.distance(m.pos) < 14.0).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos))).map(|d| (d.id, d.pos, d.stack));
            if let Some((d, p, st)) = bol {
                if p.distance(m.pos) < 1.4 {
                    self.ramasser(d, p, st);
                    (m.am.faune.phase, m.am.faune.garde) = (1, 0);
                    (m.am.faune.geste, m.am.faune.reste) = (geste::DANSE, 40);
                }
                return Some((steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths), None));
            }
        }
        let attend = if m.am.faune.phase == 1 { 80 } else { 260 };
        if m.am.faune.garde > attend || day {
            let (id, content) = (m.id, m.am.faune.phase == 1);
            m.am.faune.garde = 0;
            self.plus(move |s| s.servan_passe(id, content));
        }
        Some((m.wander * speed * 0.8, None))
    }

    /// L'automate horloger : il garde comme celui des banques ; son ressort a bout, il s'arrete ; remonte, il suit.
    #[allow(clippy::too_many_arguments)]
    fn horloger(&mut self, m: &mut Mob, players: &[Joueur], frappee: bool, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        match m.am.faune.phase {
            1 => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::EPUISE, 3);
                m.target = None;
                Some((Vec3::ZERO, None))
            }
            2 => {
                m.target = None;
                if !self.srv.rares.maitres.contains_key(&m.id) {
                    m.am.faune.phase = 1;
                    return Some((Vec3::ZERO, None));
                }
                let Some((la, combat)) = m.am.faune.but else { return Some((Vec3::ZERO, None)) };
                let d = plat(la - m.pos);
                let pres = if combat == 1 { 1.8 } else { 3.5 };
                Some((if d.length() > pres { steer(&self.srv.world, m, la, speed * 1.3, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, Some(d.normalize_or_zero())))
            }
            _ => {
                let r = self.automate(m, players, frappee, speed, difficulty, paths, acts);
                if m.am.faune.proie.is_some() {
                    if m.am.faune.temps <= 0 {
                        m.am.faune.temps = RESSORT_TICKS;
                    }
                    m.am.faune.temps -= 1;
                    if m.am.faune.temps <= 0 {
                        (m.am.faune.phase, m.am.faune.proie) = (1, None);
                        let at = cell(m.pos);
                        self.sound(at, son::LEVER, 1);
                        for p in players.iter().filter(|p| p.1.distance(m.pos) < 12.0).map(|p| p.0).collect::<Vec<_>>() {
                            self.info(p, &dit("Son ressort est à bout. Dans son dos, il y a une clef.", &[]));
                        }
                    }
                }
                r
            }
        }
    }

    /// La Creature : loin, elle observe ; on approche, elle fuit ; on se meurt, elle vient.
    #[allow(clippy::too_many_arguments)]
    fn creature(&mut self, m: &mut Mob, players: &[Joueur], frappee: bool, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        if frappee && m.am.faune.vie > 0.0 {
            m.am.faune.garde += 1;
            // Elle endure trois coups ; au quatrieme, elle se retourne.
            if m.am.faune.garde >= 4 {
                m.am.faune.garde = 0;
                m.am.faune.proie = m.slayer.map(|s| (s.0, 160));
            }
        }
        let Some((id, p, d, _)) = self.pres(m, players).filter(|p| p.2 < 48.0) else { return None };
        if let Some((q, t)) = m.am.faune.proie {
            m.am.faune.proie = (t > 0).then_some((q, t - 1));
            if let Some(v) = players.iter().find(|x| x.0 == q && !x.3).map(|x| x.1) {
                if self.mord(m, q, v, acts) {
                    m.am.faune.proie = None;
                }
                return Some((steer(&self.srv.world, m, v, speed, difficulty, &mut self.rng, paths), Some(plat(v - m.pos).normalize_or_zero())));
            }
        }
        let dir = plat(p - m.pos).normalize_or_zero();
        if self.srv.a_secourir(id) {
            if d < 2.6 {
                self.plus(move |s| s.secourir(id));
                m.am.faune.repos = 400;
                return Some((Vec3::ZERO, Some(dir)));
            }
            return Some((steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths), Some(dir)));
        }
        if d < 14.0 && m.am.faune.repos <= 300 {
            let loin = m.pos - dir * 12.0;
            return Some((steer(&self.srv.world, m, loin, speed * 1.2, difficulty, &mut self.rng, paths), Some(-dir)));
        }
        Some((Vec3::ZERO, Some(dir)))
    }

    /// Un marcheur de la procession : tout droit, sans un regard ; rien ne l'atteint.
    fn marcheur(&mut self, m: &mut Mob, day: bool, speed: f64) -> Pas {
        m.hp = m.max_hp();
        m.am.faune.garde += 1;
        if day || m.am.faune.garde > 2400 {
            acts_fumee(self, m.pos);
            m.dead = true;
            return Some((Vec3::ZERO, None));
        }
        let d = m.am.faune.but.map_or(cap(m.yaw), |b| b.0);
        if m.am.faune.garde % 80 == 1 && m.id % 7 == 0 {
            self.sound(cell(m.pos), son::BETE, son::BETE_SONNETTE);
        }
        // Un mur ne les arrete pas : ils passent a cote.
        let vers = if m.stuck > 0.6 { cap(d.x.atan2(d.z) + 0.9) } else { d };
        Some((vers * speed, Some(d)))
    }

    /// La vouivre : elle tourne, se pose, se baigne, reprend sa pierre ; volee, elle ne lache plus.
    pub(super) fn vouivre_vole(&mut self, m: &mut Mob, players: &[Joueur], day: bool, sol: f64, acts: &mut Vec<Act>) -> (Vec3, f64, Option<Vec3>) {
        let f = &mut m.am.faune;
        f.temps -= 1;
        let vers = |a: Vec3, b: Vec3, v: f64| (b - a).clamp_length_max(1.0) * v;
        match f.phase {
            DESCEND => {
                let Some(la) = f.chez else {
                    f.phase = VOLE;
                    return (Vec3::Y * 2.0, 0.1, None);
                };
                if m.pos.distance(la) < 1.6 || f.temps <= 0 {
                    let (id, at) = (m.id, la);
                    self.plus(move |s| s.poser_l_escarboucle(id, at));
                    (m.am.faune.phase, m.am.faune.temps) = (BAIGNE, BAIN);
                }
                (vers(m.pos, la, 6.0), 0.15, None)
            }
            BAIGNE => {
                (f.geste, f.reste) = (geste::DANSE, 3);
                if f.temps <= 0 || day {
                    (f.phase, f.temps) = (REPREND, 200);
                }
                let eau = f.but.map_or(m.pos, |b| b.0);
                let a = self.srv.tick as f64 * 0.06;
                if self.srv.tick % 12 == 0 {
                    acts.push(Act::Send(ServerMsg::Particles { kind: 19, pos: (m.pos + Vec3::Y * 0.2).to_array(), delta: [0.6, 0.1, 0.6], speed: 0.05, count: 12 }));
                }
                (vers(m.pos, eau + Vec3::new(a.sin(), 0.0, a.cos()) * 2.0, 2.5), 0.12, None)
            }
            REPREND => {
                let la = f.chez.unwrap_or(m.pos);
                if m.pos.distance(la) < 1.8 || f.temps <= 0 {
                    let id = m.id;
                    self.plus(move |s| s.oter_l_escarboucle(id));
                    (m.am.faune.phase, m.am.faune.temps) = (VOLE, 500);
                }
                (vers(m.pos, la, 6.0), 0.15, None)
            }
            FURIEUSE => {
                if f.temps <= 0 {
                    (f.phase, f.temps, f.proie) = (VOLE, 1200, None);
                    m.target = None;
                    return (Vec3::Y * 4.0, 0.1, None);
                }
                // Elle ne voit que son voleur, ou qu'il aille.
                let voleur = m.target.and_then(|t| players.iter().find(|p| p.0 == t && !p.3)).map(|p| (p.0, p.1, p.1.distance(m.pos)));
                self.rapace_de_nuit(m, voleur, sol, false, acts)
            }
            _ => {
                if f.temps <= 0 && !day && (self.srv.tick + m.id as u64).is_multiple_of(40) {
                    if let Some((rive, eau)) = self.un_bain(m.pos) {
                        (m.am.faune.phase, m.am.faune.temps, m.am.faune.chez, m.am.faune.but) = (DESCEND, 240, Some(rive), Some((eau, 0)));
                    }
                }
                let a = self.srv.tick as f64 * 0.018 + m.id as f64;
                (Vec3::new(a.sin() * 5.0, (sol + 12.0 - m.pos.y).clamp(-2.0, 2.0), a.cos() * 5.0), 0.1, None)
            }
        }
    }

    /// Une rive et son eau, a vingt-quatre blocs.
    fn un_bain(&mut self, p: Vec3) -> Option<(Vec3, Vec3)> {
        for _ in 0..40 {
            let (x, z) = ((p.x + self.rng.d() * 48.0 - 24.0).floor() as i32, (p.z + self.rng.d() * 48.0 - 24.0).floor() as i32);
            let w = &self.srv.world;
            let Some(y) = w.column_find(x, z, |b, m| b == WATER || blocks::solid(b, m)).filter(|y| w.water([x, *y, z]) && w.water([x, *y - 1, z])) else { continue };
            let rive = (1..9).flat_map(|r| [(r, 0), (-r, 0), (0, r), (0, -r)]).map(|(a, b)| (x + a, z + b)).find_map(|(a, b)| {
                let h = w.column_find(a, b, |b, m| b == WATER || blocks::solid(b, m))?;
                (!w.water([a, h, b]) && (h - y).abs() <= 2).then(|| milieu([a, h + 1, b]))
            });
            if let Some(r) = rive {
                return Some((r, milieu([x, y + 1, z])));
            }
        }
        None
    }
}

fn acts_fumee(t: &mut crate::tour::Tour, p: Vec3) {
    t.plus(move |s| s.fumee(p + Vec3::Y * 0.8, 24));
}
