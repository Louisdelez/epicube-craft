//! La vie des villages d'un pays (lots H12 et H13 ; ce qu'on y vit est dans `shared::fetes::Commune`) : le porche du soir, le salut de la main, la reunion ou l'on vote le
//! prochain batiment, le chantier que tout le monde monte ensemble, le cirque qui passe trois jours.
//!
//! - Rien ne se pose ailleurs que dans l'air (ou l'herbe), et l'on ne reprend que ses propres blocs : ce qu'un joueur a
//!   pose ou change reste a lui.
//! - Un batiment vote se garde pour toujours ; le cirque et le decor des fetes s'en vont.
//! - Les villages des nations n'ont ni vote, ni cirque, ni fete : ce n'est pas au jeu d'en inventer pour elles.
use super::*;
use crate::vie::{Chantier, Pose, Scrutin};
use shared::apport as ap;
use shared::gen::Seed;
use shared::mobs as mk;
use shared::usa::dits::dit;
use shared::usa::ouvrages;
use shared::villages::{self, Bloc, Village};
use std::rc::Rc;

/// A cette distance de la place, on est du village.
pub(crate) const BOURG: f64 = 110.0;
/// Le jour de la reunion : a mi-chemin de deux fetes.
const REUNION: u64 = 4;
/// La reunion dure de 8 800 a 11 000 ticks.
const VOTE: std::ops::Range<f64> = 8800.0..11000.0;
/// A main levee : l'heure du premier appel, la duree de chacun ; jusqu'ou l'on est du cercle.
const APPELS: f64 = 9400.0;
const APPEL: f64 = 500.0;
const CERCLE: f64 = 18.0;
/// Un habitant ne redit pas bonjour au meme joueur avant quinze secondes.
const BONJOUR: u64 = 300;
/// Le cirque revient tous les vingt-quatre jours, pour trois.
const TOURNEE: u64 = 24;
const TROIS_JOURS: u64 = 3;
/// L'etiquette des gens et des betes du cirque.
const CIRQUE: &str = "cirque";
/// Un bloc du chantier tous les tant de ticks ; ce que vaut celui qu'un joueur apporte.
const CADENCE: u64 = 6;
const COUP_DE_MAIN: usize = 4;

/// Les gestes que l'on voit sur un habitant (son etat) : il salue ; il est assis.
pub(crate) const SALUE: i16 = 1 << 11;
pub(crate) const ASSIS: i16 = 1 << 12;

/// Ce qui se passe dans un village pres d'un joueur : les habitants le lisent pour savoir ou aller.
#[derive(Clone)]
pub(crate) struct Ambiance {
    /// Le monde, et sur la Terre le pays et l'heure de ce village.
    pub dim: shared::terre::Terre,
    pub ici: bourgs::Ici,
    pub cle: String,
    pub place: Vec3,
    pub fete: Option<&'static shared::fetes::Fete>,
    /// Le chantier en cours : son emprise.
    pub chantier: Option<[i32; 4]>,
    /// Le milieu du chapiteau.
    pub cirque: Option<Vec3>,
    /// On vote en cercle, a main levee : le projet que l'on appelle a cet instant (None : entre deux).
    pub cercle: Option<Option<usize>>,
    /// Tout le village est au chantier : c'est jour de corvee.
    pub corvee: bool,
}

/// Le nom d'un village dans la memoire des pays (voir `Nation::retenu`).
pub(crate) fn cle(dim: shared::terre::Terre, v: &Village) -> String {
    let ici = format!("{},{}", v.site[0], v.site[2]);
    shared::terre::nation(dim).map_or_else(|| format!("{}:{ici}", shared::terre::mot(dim)), |n| n.retenu(&ici))
}

/// Le cirque est-il chez eux ce jour-la ?
pub(crate) fn cirque_le(v: &Village, jour: u64) -> bool {
    let h = shared::util::hash(v.site[0], 0xC1B9, v.site[2], 3) as u64;
    (jour + h % TOURNEE) % TOURNEE < TROIS_JOURS
}

impl Server {
    /// L'heure du jour, en ticks depuis l'aube.
    pub(crate) fn heure_du_jour(&self) -> f64 {
        (self.heure_ici() * 24000.0).rem_euclid(24000.0)
    }

    /// Ce que vivent les villages d'ici, et la graine de ce pays s'il y en a.
    pub(crate) fn commune(&self) -> Option<&'static shared::fetes::Commune> {
        shared::fetes::commune(self.pays_ici())
    }

    /// La meme chose pour qui se tient en `p`.
    pub(crate) fn commune_en(&self, p: Vec3) -> Option<&'static shared::fetes::Commune> {
        shared::fetes::commune(self.ici_de(p).pays.unwrap_or(self.dim))
    }

    /// Les villages d'ici ou il se passe quelque chose.
    pub(crate) fn ambiances_ici(&self) -> Vec<Ambiance> {
        self.ambiances.iter().filter(|a| a.dim == self.dim && a.ici == self.ici).cloned().collect()
    }

    pub(crate) fn graine_du_pays(&self) -> Option<Seed> {
        self.commune().map(|_| if shared::terre::globe(self.dim) { shared::planete::bourgs::graine(self.pays_ici()) } else { self.world.graine() })
    }

    /// Le nom d'un projet de la reunion.
    fn projet(&self, k: usize) -> &'static str {
        self.commune().and_then(|c| c.projets.get(k)).copied().unwrap_or("")
    }

    pub(crate) fn tick_commune(&mut self) {
        let Some((seed, commune)) = self.graine_du_pays().zip(self.commune()) else { return };
        self.tour_de_piste();
        if self.tick % 10 == 3 {
            let bourgs = self.bourgs_proches();
            let la = bourgs.iter().map(|v| self.ambiance(v)).collect::<Vec<_>>();
            let (dim, ici) = (self.dim, self.ici);
            self.ambiances.retain(|a| a.dim != dim || a.ici != ici);
            self.ambiances.extend(la);
            for v in &bourgs {
                if self.alpage_desert(v) {
                    continue;
                }
                if commune.cirque {
                    self.cirque(seed, v);
                }
                self.reunion(seed, v);
                self.corvee(seed, v);
                self.fete_du_bourg(v);
                self.fetes_des_alpes(v);
            }
        }
        if self.tick % CADENCE == 1 {
            self.avancer_les_chantiers();
        }
        self.jouer_les_airs();
        self.deguiser();
        self.dire_bonjour();
    }

    /// Les villages ou se trouve un joueur.
    fn bourgs_proches(&self) -> Vec<Rc<Village>> {
        let mut vus: Vec<Rc<Village>> = Vec::new();
        for (_, p) in self.presents() {
            let (x, z, r) = (p.x as i32, p.z as i32, BOURG as i32);
            for v in self.villes_ici(x - r, z - r, x + r, z + r) {
                let loin = (v.site[0] as f64 - p.x).hypot(v.site[2] as f64 - p.z);
                if loin <= BOURG && !v.sorte.nation() && !vus.iter().any(|w| w.site == v.site) {
                    vus.push(v);
                }
            }
        }
        vus
    }

    fn ambiance(&self, v: &Village) -> Ambiance {
        let cle = cle(self.dim, v);
        let cirque = self.vie.cirques.get(&cle).map(|p| Vec3::new((p.rect[0] + p.rect[2]) as f64 / 2.0 + 0.5, p.y as f64 + 1.0, (p.rect[1] + p.rect[3]) as f64 / 2.0 + 0.5));
        let chantier = self.vie.chantiers.get(&cle).map(|c| c.rect);
        let cercle = self.commune().filter(|c| c.main_levee).and_then(|_| self.vie.scrutins.get(&cle)).map(|s| (s.appel as usize).checked_sub(1).and_then(|k| s.choix.get(k)).copied());
        let corvee = chantier.is_some() && self.commune().is_some_and(|c| c.jour_de_corvee(self.jour_ici()));
        Ambiance { place: Vec3::new(v.site[0] as f64 + 0.5, v.site[1] as f64 + 1.0, v.site[2] as f64 + 0.5), fete: self.fete(self.jour_ici()), chantier, cirque, cercle, corvee, cle, dim: self.dim, ici: self.ici }
    }

    /// Dit une phrase a ceux qui sont dans ce village.
    pub(crate) fn dire_au_bourg(&self, place: Vec3, texte: &str) {
        for (id, p) in self.presents() {
            if p.distance(place) <= BOURG {
                self.tell(id, texte, shared::proto::chat::INFO);
            }
        }
    }

    // --------------------------------------------------------------------------------------- poser et reprendre

    /// Pose un bloc s'il n'y a rien la, et personne : vrai s'il est pose.
    pub(crate) fn poser_libre(&mut self, (p, b, m): Bloc) -> bool {
        self.ouvrir_autour(p);
        let libre = self.world.get(p).is_some_and(|(x, _)| x == AIR || items::replaceable(x) && !matches!(x, blocks::WATER | blocks::LAVA));
        let dedans = |q: Vec3, hw: f64, h: f64| q.x + hw > p[0] as f64 && q.x - hw < p[0] as f64 + 1.0 && q.z + hw > p[2] as f64 && q.z - hw < p[2] as f64 + 1.0 && q.y < p[1] as f64 + 1.0 && q.y + h > p[1] as f64;
        let occupe = blocks::solid(b, m) && self.clients.values().any(|c| c.ready && c.dim == self.dim && dedans(Vec3::from(c.pos), c.hw(), c.h()));
        libre && !occupe && self.world.set(p, b, m)
    }

    /// Ce que la nature met la : la terre, les roches, les arbres, les fleurs. Un batiment du village peut en prendre la place.
    fn sauvage(b: blocks::B) -> bool {
        // Un rail, un fil, une culture sont a quelqu'un : on ne batit pas dessus.
        let pose = blocks::shape(b) == blocks::Shape::Flat && !items::replaceable(b);
        (shared::creatif::natural(b) || blocks::is_dirt(b)) && !pose
    }

    /// Le meilleur terrain du village pour une emprise de `dim` et de `haut` blocs de haut : jamais sur ce qu'un joueur
    /// a bati. `net` : celui qui a le moins d'arbres (ce qu'on y pose doit s'en aller sans rien abimer).
    fn lieu_du_village(&mut self, seed: Seed, v: &Village, dim: [i32; 2], haut: i32, g: u32, net: bool) -> Option<([i32; 2], i32)> {
        let pris = self.pris(&cle(self.dim, v));
        let choix = self.terrains_ici(seed, v, dim, g, &pris, 16);
        let mut meilleur: Option<(usize, ([i32; 2], i32))> = None;
        'lieux: for (c, y) in choix {
            let mut arbres = 0;
            for (x, z) in (c[0]..c[0] + dim[0]).flat_map(|x| (c[1]..c[1] + dim[1]).map(move |z| (x, z))) {
                self.ouvrir_autour([x, y, z]);
                // Un champ : il a son maitre.
                if (y - 4..=y + 4).any(|h| self.world.get([x, h, z]).is_some_and(|b| b.0 == blocks::FARMLAND)) {
                    continue 'lieux;
                }
                for h in y + 1..=y + haut {
                    match self.world.get([x, h, z]).map_or(AIR, |b| b.0) {
                        b if shared::woods::is_log(b) || shared::woods::is_leaves(b) => arbres += 1,
                        b if b == AIR || items::replaceable(b) && !matches!(b, blocks::WATER | blocks::LAVA) || Self::sauvage(b) => {}
                        _ => continue 'lieux,
                    }
                }
            }
            if arbres == 0 || !net {
                return Some((c, y));
            }
            if meilleur.is_none_or(|m| arbres < m.0) {
                meilleur = Some((arbres, (c, y)));
            }
        }
        meilleur.map(|m| m.1)
    }

    /// Avant de batir, on abat les arbres du terrain, et l'on fauche.
    fn defricher(&mut self, r: [i32; 4], y: i32) {
        for (x, z) in (r[0] - 1..=r[2] + 1).flat_map(|x| (r[1] - 1..=r[3] + 1).map(move |z| (x, z))) {
            self.ouvrir_autour([x, y, z]);
            for h in (y + 1..=y + 40).rev() {
                if self.world.get([x, h, z]).is_some_and(|(b, _)| b != AIR && Self::sauvage(b)) {
                    self.world.set([x, h, z], AIR, 0);
                }
            }
        }
    }

    /// Reprend ce qu'on avait pose, et cela seulement. Un tonneau ou un joueur a range ses affaires reste avec elles.
    pub(crate) fn defaire(&mut self, pose: &Pose) {
        for (p, b, _) in pose.blocs.iter().rev() {
            self.ouvrir_autour(*p);
            let garde = self.world.chests.get(p).is_some_and(|c| c.iter().any(|s| s.is_some()));
            if !garde && self.world.get(*p).is_some_and(|x| x.0 == *b) {
                self.world.chests.remove(p);
                self.world.set(*p, AIR, 0);
            }
        }
    }

    /// Les terrains que le village a deja donnes.
    fn pris(&self, cle: &str) -> Vec<[i32; 4]> {
        let mut v: Vec<[i32; 4]> = self.vie.batis.get(cle).into_iter().flatten().map(|b| b.1).collect();
        v.extend(self.vie.chantiers.get(cle).map(|c| c.rect));
        v.extend(self.vie.cirques.get(cle).map(|c| c.rect));
        v
    }

    // ------------------------------------------------------------------------------------------------ le cirque

    fn cirque(&mut self, seed: Seed, v: &Village) {
        let cle = cle(self.dim, v);
        let (la, voulu) = (self.vie.cirques.contains_key(&cle), cirque_le(v, self.jour_ici()));
        if la && !voulu {
            let Some(pose) = self.vie.cirques.remove(&cle) else { return };
            let milieu = Vec3::new((pose.rect[0] + pose.rect[2]) as f64 / 2.0, pose.y as f64, (pose.rect[1] + pose.rect[3]) as f64 / 2.0);
            let troupe: Vec<u32> = self.mobs.iter().filter(|m| m.tags.iter().any(|t| t == CIRQUE) && m.pos.distance(milieu) < 120.0).map(|m| m.id).collect();
            for id in troupe {
                // Un cavalier descend d'abord : le cirque n'emporte personne.
                self.unseat_all(id);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.dead = true;
                }
            }
            self.defaire(&pose);
            self.dire_au_bourg(Vec3::new(v.site[0] as f64, v.site[1] as f64, v.site[2] as f64), &dit("Le cirque a plié sa toile : il repart vers une autre ville.", &[]));
        } else if voulu && !la && !self.vie.cirques_rates.contains(&cle) {
            let q = ouvrages::chapiteau();
            let dim = villages::emprise(&q, 0);
            let Some((coin, y)) = self.lieu_du_village(seed, v, dim, q.dim[1], 5, true) else {
                self.vie.cirques_rates.insert(cle);
                return;
            };
            let mut blocs = villages::blocs(&q, coin, y, 0);
            blocs.retain(|b| self.poser_libre(*b));
            let rect = [coin[0], coin[1], coin[0] + dim[0] - 1, coin[1] + dim[1] - 1];
            self.vie.cirques.insert(cle, Pose { jour: self.jour_ici(), rect, y, blocs });
            self.troupe(rect, y);
            self.dire_au_bourg(Vec3::new(v.site[0] as f64, v.site[1] as f64, v.site[2] as f64), &dit("Le cirque est en ville pour trois jours ! Cherchez le chapiteau rouge et blanc.", &[]));
        }
    }

    /// Les gens et les betes du cirque.
    fn troupe(&mut self, rect: [i32; 4], y: i32) {
        let (cx, cz) = ((rect[0] + rect[2]) as f64 / 2.0 + 0.5, (rect[1] + rect[3]) as f64 / 2.0 + 0.5);
        let corps = self.habitant_ici();
        for (nom, poste, dx, dz) in [("Barnaby", ap::PIANO, 1.5, 1.5), ("Dolly", ap::POSTE_CUISINIER, 4.5, -9.0)] {
            let id = self.next_drop;
            self.spawn_mob(corps, self.se_tenir(Vec3::new(cx + dx, y as f64 + 1.0, cz + dz)), 0.0, mk::max_hp(mk::VILLAGER));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.folk = village::Folk::of(shared::trade::profession_of_site(poste).unwrap_or(0), id as u64);
                m.folk.set_corps(corps);
                // Assez d'experience pour garder son metier loin de tout poste.
                (m.folk.level, m.folk.xp) = (2, 10);
                m.tags.push(CIRQUE.to_string());
                m.name = Some(nom.to_string());
            }
        }
        for k in 0..3 {
            let id = self.next_drop;
            self.spawn_mob(mk::UMA, Vec3::new(cx + ouvrages::PISTE - 1.2, y as f64 + 1.0, cz + k as f64), 0.0, mk::max_hp(mk::UMA));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.tags.push(CIRQUE.to_string());
            }
        }
    }

    /// Ou se tenir debout pres d'ici : la premiere case libre au-dessus d'un sol, deux cases plus haut ou plus bas.
    pub(crate) fn se_tenir(&self, p: Vec3) -> Vec3 {
        let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
        let vide = |y: i32| self.world.get([x, y, z]).is_none_or(|(b, m)| !blocks::solid(b, m));
        let y0 = p.y.floor() as i32;
        (0..7).flat_map(|d| [y0 + d, y0 - d]).find(|y| vide(*y) && vide(*y + 1) && !vide(*y - 1)).map_or(p, |y| Vec3::new(p.x, y as f64, p.z))
    }

    /// Les chevaux tournent sur la piste, du matin a la nuit ; le soir, les fusees partent autour du chapiteau.
    fn tour_de_piste(&mut self) {
        let t = self.heure_du_jour();
        let pistes: Vec<(Vec3, [i32; 4])> = self.ambiances_ici().iter().filter_map(|a| a.cirque.zip(self.vie.cirques.get(&a.cle).map(|c| c.rect))).collect();
        for (c, rect) in pistes {
            let angle = self.tick as f64 * 0.045;
            let mut rang = 0;
            for m in self.mobs.iter_mut().filter(|m| m.kind == mk::UMA && m.pos.distance(c) < 16.0 && m.tags.iter().any(|t| t == CIRQUE) && m.ride.seats.is_empty()) {
                let a = angle + rang as f64 * std::f64::consts::TAU / 3.0;
                rang += 1;
                if !(1000.0..14000.0).contains(&t) {
                    continue;
                }
                let r = ouvrages::PISTE - 1.3;
                let but = Vec3::new(c.x + a.cos() * r, m.pos.y, c.z + a.sin() * r);
                m.vel = Vec3::new((but.x - m.pos.x) * 4.0, m.vel.y, (but.z - m.pos.z) * 4.0);
                m.yaw = (-a.sin()).atan2(a.cos());
                m.path.clear();
            }
            if (12000.0..14000.0).contains(&t) && self.tick % 90 == 0 {
                let coin = [[rect[0] - 2, rect[1] - 2], [rect[2] + 2, rect[1] - 2], [rect[0] - 2, rect[3] + 2], [rect[2] + 2, rect[3] + 2]][self.rng.range(0, 4) as usize];
                self.fusee(Vec3::new(coin[0] as f64, c.y + 1.0, coin[1] as f64), &[1, 4, 14, 11]);
            }
        }
    }

    /// Une fusee de fete, de ces couleurs.
    pub(crate) fn fusee(&mut self, at: Vec3, couleurs: &[u8]) {
        let c = couleurs[self.rng.range(0, couleurs.len() as i32) as usize];
        let d = couleurs[self.rng.range(0, couleurs.len() as i32) as usize];
        let star = shared::hanabi::Star { shape: self.rng.range(0, 5) as u8, trail: self.rng.d() < 0.5, twinkle: self.rng.d() < 0.3, colors: 1 << c, fades: 1 << d, palette: 0, figure: 0 };
        let art = shared::hanabi::register(2, &[star.code()]);
        let v = Vec3::new((self.rng.d() - 0.5) * 0.004, 0.05, (self.rng.d() - 0.5) * 0.004);
        self.launch_rocket(at, v, art, None, None, false);
    }

    // ------------------------------------------------------------------------------------------ bonjour, et ou l'on est

    /// Ceux qui viennent de saluer de la main le disent dans la langue du lieu ; le sens se lit au survol. En entrant
    /// dans un village, on en lit le nom.
    fn dire_bonjour(&mut self) {
        let Some((seed, parler)) = self.graine_du_pays().zip(self.commune().and_then(|c| c.parler)) else { return };
        if self.tick % 10 != 7 {
            return;
        }
        let heure = self.heure_du_jour();
        for (id, p) in self.presents() {
            if self.saluts.get(&id).is_none_or(|t| self.tick >= t + BONJOUR) {
                let qui = self.mobs.iter().find(|m| m.kind == mk::VILLAGER && m.folk.salut > 0 && self.tick < m.folk.salut + 10 && m.pos.distance(p) < 6.5);
                if let Some(m) = qui.filter(|_| self.ambiances.iter().all(|a| a.cercle.is_none())) {
                    let vrai = if shared::terre::globe(self.dim) { self.lieu_proche(m.pos) } else { None };
                    let (mot, sens) = match vrai {
                        Some(l) => (parler.salut_au)(l, heure, m.id),
                        None => (parler.salut)(seed, m.pos.x as i32, m.pos.z as i32, heure, m.id),
                    };
                    self.tell(id, &shared::texte::event(shared::texte::EV_HOVER, &dit(sens, &[]), &format!("« {mot} »")), shared::proto::chat::INFO);
                    self.saluts.insert(id, self.tick);
                }
            }
            let la = self.ambiances.iter().find(|a| a.place.distance(p) <= BOURG * 0.6).map(|a| a.cle.clone());
            if la.is_some() && self.au_village.get(&id) != la.as_ref() {
                let (x, z) = (p.x as i32, p.z as i32);
                let r = BOURG as i32;
                let v = self.villes_ici(x - r, z - r, x + r, z + r).into_iter().find(|v| Some(cle(self.dim, v)) == la);
                if let Some(v) = v {
                    // Sur la Terre, chaque lieu a son vrai nom (voir `bourgs`).
                    if !shared::terre::globe(self.dim) {
                        self.info(id, &(parler.village)(seed, &v));
                    }
                }
                self.au_village.insert(id, la.unwrap_or_default());
            }
        }
    }

    // ----------------------------------------------------------------------------------------------- la reunion

    fn reunion(&mut self, seed: Seed, v: &Village) {
        let (cle, t) = (cle(self.dim, v), self.heure_du_jour());
        let place = Vec3::new(v.site[0] as f64, v.site[1] as f64, v.site[2] as f64);
        let jour = self.jour_ici();
        if let Some(s) = self.vie.scrutins.get(&cle).cloned() {
            if s.jour == jour && VOTE.contains(&t) {
                return self.appeler_les_mains(v, &cle, &s, t);
            }
            self.vie.scrutins.remove(&cle);
            return self.depouiller(seed, v, s);
        }
        let deja = self.vie.reunions.get(&cle) == Some(&jour);
        if jour % 8 != REUNION || !VOTE.contains(&t) || deja || self.vie.chantiers.contains_key(&cle) {
            return;
        }
        self.vie.reunions.insert(cle.clone(), jour);
        let (n, main_levee) = self.commune().map_or((0, false), |c| (c.votables(), c.main_levee));
        if n < 3 {
            return;
        }
        let k = shared::util::hash(v.site[0], jour as i32, v.site[2], 0x507E) as usize;
        let choix = [k % n, (k + 1 + k / n % (n - 1)) % n];
        let troisieme = (0..n).map(|i| (k / 7 + i) % n).find(|i| !choix.contains(i)).unwrap_or(0);
        let choix = [choix[0], choix[1], troisieme];
        self.vie.scrutins.insert(cle, Scrutin { jour, choix, ..Default::default() });
        self.sound([v.site[0], v.site[1] + 1, v.site[2]], shared::proto::sound::BONSHO, 0);
        if main_levee {
            // On se met en cercle ; chaque projet est appele a son tour (voir `appeler_les_mains`).
            return self.dire_au_bourg(place, &dit("La cloche sonne : tout le village se met en cercle sur la place. Ici, on vote à main levée. Venez, votre voix compte autant qu'une autre.", &[]));
        }
        self.dire_au_bourg(place, &dit("La cloche sonne la réunion du village : que bâtir ensuite ? Cliquez pour voter.", &[]));
        for (i, k) in choix.iter().enumerate() {
            let ligne = shared::texte::event(shared::texte::EV_RUN, &format!("/voter {}", i + 1), &dit("[ {} ]", &[self.projet(*k)]));
            self.dire_au_bourg(place, &ligne);
        }
    }

    /// `/voter n` : la voix d'un joueur a la reunion ou il se trouve. Une voix chacun ; on peut changer d'avis.
    pub(crate) fn voter(&mut self, id: u32, n: usize) -> Result<String, String> {
        let p = self.clients.get(&id).map(|c| Vec3::from(c.pos)).ok_or("")?;
        let qui = self.compte_de(id).unwrap_or_default();
        let rien = || dit("Aucune réunion ne se tient ici en ce moment.", &[]);
        let cle = self.commune().into_iter().flat_map(|_| &self.ambiances).find(|a| a.place.distance(p) <= BOURG && self.vie.scrutins.contains_key(&a.cle)).map(|a| a.cle.clone()).ok_or_else(rien)?;
        let s = self.vie.scrutins.get_mut(&cle).ok_or_else(rien)?;
        let Some(k) = n.checked_sub(1).and_then(|i| s.choix.get(i)).copied() else { return Err(dit("Votez 1, 2 ou 3.", &[])) };
        s.voix.insert(qui, k);
        Ok(dit("Vous votez pour {}.", &[self.projet(k)]))
    }

    /// L'un apres l'autre, les projets sont appeles : qui en veut leve la main.
    fn appeler_les_mains(&mut self, v: &Village, cle: &str, s: &Scrutin, t: f64) {
        if !self.commune().is_some_and(|c| c.main_levee) {
            return;
        }
        // Un temps pour venir, puis trois appels.
        let appel = ((t - APPELS) / APPEL).floor();
        let appel = if appel < 0.0 { 0 } else { (appel as u8 + 1).min(3) };
        if appel == s.appel {
            return;
        }
        let place = Vec3::new(v.site[0] as f64, v.site[1] as f64, v.site[2] as f64);
        if let Some(k) = (s.appel as usize).checked_sub(1).and_then(|k| s.choix.get(k)).copied() {
            let mains = self.mains(place, s)[s.appel as usize - 1];
            self.dire_au_bourg(place, &dit("{} : {} main(s) levée(s).", &[self.projet(k), &mains.to_string()]));
        }
        if let Some(s) = self.vie.scrutins.get_mut(cle) {
            s.appel = appel;
        }
        if let Some(k) = (appel as usize).checked_sub(1).and_then(|k| s.choix.get(k)).copied() {
            self.sound([v.site[0], v.site[1] + 1, v.site[2]], shared::proto::sound::FOLK, 0);
            self.dire_au_bourg(place, &dit("« Qui veut {} ? » Levez la main : un coup dans le vide, sur la place.", &[self.projet(k)]));
        }
    }

    /// L'avis d'un habitant sur les trois projets : il ne change pas de la journee.
    pub(crate) fn avis(mob: u32, jour: u64) -> usize {
        (shared::util::hash(mob as i32, jour as i32, 0, 0x70) / 3 % 3) as usize
    }

    /// Les mains levees pour chacun des trois projets : les joueurs, et les habitants venus a la reunion.
    fn mains(&self, place: Vec3, s: &Scrutin) -> [usize; 3] {
        let mut compte = [0usize; 3];
        for k in s.voix.values() {
            compte[s.choix.iter().position(|c| c == k).unwrap_or(0)] += 1;
        }
        for m in self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age >= 0.0 && m.pos.distance(place) <= BOURG) {
            compte[Self::avis(m.id, s.jour)] += 1;
        }
        compte
    }

    /// Un joueur leve la main (un coup dans le vide) dans le cercle : il vote pour ce que l'on appelle. On peut changer
    /// d'avis a l'appel suivant : la derniere main compte.
    pub(crate) fn lever_la_main(&mut self, id: u32) {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        let Some((cle, k)) = self.ambiances.iter().find(|a| a.place.distance(p) <= CERCLE).and_then(|a| Some((a.cle.clone(), a.cercle??))) else { return };
        let Some(qui) = self.compte_de(id) else { return };
        if self.vie.scrutins.get_mut(&cle).is_some_and(|s| s.voix.insert(qui, k) != Some(k)) {
            self.info(id, &dit("Vous levez la main pour {}.", &[self.projet(k)]));
        }
    }

    // ------------------------------------------------------------------------------------------------- la corvee

    /// Une fois par an, au printemps, tout le village se met au meme ouvrage : on le batit la premiere fois ; ensuite
    /// l'hiver l'a abime, et chacun apporte sa planche.
    fn corvee(&mut self, seed: Seed, v: &Village) {
        let Some((quoi, _)) = self.commune().filter(|c| c.jour_de_corvee(self.jour_ici())).and_then(|c| c.corvee) else { return };
        let cle = cle(self.dim, v);
        let jour = self.jour_ici();
        if self.vie.corvees.get(&cle) == Some(&jour) || self.heure_du_jour() < 1000.0 || self.vie.chantiers.contains_key(&cle) {
            return;
        }
        self.vie.corvees.insert(cle.clone(), jour);
        let place = Vec3::new(v.site[0] as f64, v.site[1] as f64, v.site[2] as f64);
        let phrase = if let Some(mut c) = self.vie.ouvrages.get(&cle).cloned() {
            // Ce que l'hiver a emporte : un morceau de bois sur trois, si personne n'y a touche.
            let plans = self.plans(&c);
            for (k, (p, b, _)) in plans.iter().enumerate() {
                let bois = shared::woods::is_planks(*b) || blocks::shape(*b) == blocks::Shape::Fence || *b == ap::BISSE;
                self.ouvrir_autour(*p);
                if bois && shared::util::hash(k as i32, jour as i32, v.site[0], 0xB155) % 3 == 0 && self.world.get(*p).is_some_and(|x| x.0 == *b) {
                    self.world.set(*p, AIR, 0);
                }
            }
            (c.pose, c.aide) = (0, Default::default());
            // Il est deja compte parmi les batiments du village : on ne l'y met pas deux fois.
            if let Some(l) = self.vie.batis.get_mut(&cle) {
                l.retain(|b| b.1 != c.rect);
            }
            self.vie.chantiers.insert(cle, c);
            "Jour de corvée : l'hiver a abîmé {}. Tout le village répare. Apportez une planche !"
        } else {
            let g = shared::util::hash(v.site[0], 0xC0E, v.site[2], 0x61);
            let Some(c) = self.ouvrir(seed, v, quoi, g) else { return };
            self.vie.ouvrages.insert(cle.clone(), c.clone());
            self.vie.chantiers.insert(cle, c);
            "Jour de corvée : tout le village bâtit {}. Apportez une planche !"
        };
        self.sound([v.site[0], v.site[1] + 1, v.site[2]], shared::proto::sound::BONSHO, 0);
        self.dire_au_bourg(place, &dit(phrase, &[self.projet(quoi)]));
    }

    /// Trouve ou batir, defriche, et rend le chantier.
    fn ouvrir(&mut self, seed: Seed, v: &Village, quoi: usize, g: u32) -> Option<Chantier> {
        let q = self.commune().map(|c| (c.projet)(quoi, g))?;
        let (coin, y, rot) = (0..4u8).find_map(|r| {
            let rot = (r + g as u8) & 3;
            self.lieu_du_village(seed, v, villages::emprise(&q, rot), q.dim[1], g, false).map(|(c, y)| (c, y, rot))
        })?;
        let [l, p] = villages::emprise(&q, rot);
        let rect = [coin[0], coin[1], coin[0] + l - 1, coin[1] + p - 1];
        self.defricher(rect, y);
        Some(Chantier { quoi, graine: g, coin, y, rot, rect, pose: 0, aide: Default::default() })
    }

    /// On compte les voix : celles des joueurs, et une par habitant present.
    fn depouiller(&mut self, seed: Seed, v: &Village, s: Scrutin) {
        let place = Vec3::new(v.site[0] as f64, v.site[1] as f64, v.site[2] as f64);
        let rang = |k: usize| s.choix.iter().position(|c| *c == k).unwrap_or(0);
        let compte = if self.commune().is_some_and(|c| c.main_levee) {
            // A main levee, on a vu les mains : ce sont elles que l'on compte.
            self.mains(place, &s)
        } else {
            let mut compte = [0usize; 3];
            for k in s.voix.values() {
                compte[rang(*k)] += 1;
            }
            // Un habitant sur trois ecoute ce que disent les joueurs ; les autres ont leur idee.
            let avis = s.voix.values().next().copied();
            for m in self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age >= 0.0 && m.pos.distance(place) <= BOURG) {
                let h = shared::util::hash(m.id as i32, s.jour as i32, 0, 0x70);
                compte[avis.filter(|_| h % 3 == 0).map_or(Self::avis(m.id, s.jour), rang)] += 1;
            }
            compte
        };
        // A egalite, le premier propose.
        let gagne = (0..3).max_by_key(|i| (compte[*i], 3 - i)).unwrap_or(0);
        let k = s.choix[gagne];
        let cle = cle(self.dim, v);
        let g = shared::util::hash(v.site[0], s.jour as i32, v.site[2], 0x60);
        let Some(c) = self.ouvrir(seed, v, k, g) else {
            return self.dire_au_bourg(place, &dit("Le village a voté {}, mais il ne reste plus de terrain plat.", &[self.projet(k)]));
        };
        let (dx, dz) = ((c.rect[0] + c.rect[2]) / 2 - v.site[0], (c.rect[1] + c.rect[3]) / 2 - v.site[2]);
        self.vie.chantiers.insert(cle, c);
        let cote = if dx.abs() > dz.abs() { if dx > 0 { "à l'est" } else { "à l'ouest" } } else if dz > 0 { "au sud" } else { "au nord" };
        self.dire_au_bourg(place, &dit("Le village a voté {}. Le chantier s'ouvre {} : apportez un bloc, il servira.", &[self.projet(k), cote]));
    }

    // ---------------------------------------------------------------------------------------------- le chantier

    /// Les blocs du batiment en chantier.
    fn plans(&self, c: &Chantier) -> Vec<Bloc> {
        self.commune().map_or(Vec::new(), |p| villages::blocs(&(p.projet)(c.quoi, c.graine), c.coin, c.y, c.rot))
    }

    /// Les habitants batissent de jour, sous les yeux d'un joueur : un bloc, puis un autre.
    fn avancer_les_chantiers(&mut self) {
        if !(1000.0..11500.0).contains(&self.heure_du_jour()) {
            return;
        }
        let ouverts: Vec<(String, Vec3)> = self.ambiances_ici().iter().filter(|a| a.chantier.is_some()).map(|a| (a.cle.clone(), a.place)).collect();
        for (cle, place) in ouverts {
            let Some(c) = self.vie.chantiers.get(&cle) else { continue };
            let au = Vec3::new(c.rect[0] as f64, c.y as f64, c.rect[1] as f64);
            // Il faut des bras : au moins un habitant venu jusqu'au chantier.
            if self.mobs.iter().any(|m| m.kind == mk::VILLAGER && m.age >= 0.0 && m.pos.distance(au) < 40.0) {
                self.batir(&cle, place, 1);
            }
        }
    }

    /// Pose les `n` prochains blocs du chantier ; a la fin, le village fait la fete.
    pub(crate) fn batir(&mut self, cle: &str, place: Vec3, n: usize) {
        let Some(mut c) = self.vie.chantiers.get(cle).cloned() else { return };
        let plans = self.plans(&c);
        let mut reste = n;
        while reste > 0 && c.pose < plans.len() {
            let b = plans[c.pose];
            // Un joueur se tient la : on attend qu'il bouge. Un bloc deja la : on le garde.
            let mut vide = { self.ouvrir_autour(b.0); self.world.get(b.0).is_some_and(|x| x.0 == AIR) };
            if b.0[1] == c.y && blocks::solid(b.1, b.2) {
                // Le plancher prend la place de l'herbe, et de la terre comble le creux dessous.
                if !vide && self.world.get(b.0).is_some_and(|x| Self::sauvage(x.0)) {
                    self.world.set(b.0, AIR, 0);
                    vide = true;
                }
                for d in 1..=5 {
                    let q = [b.0[0], b.0[1] - d, b.0[2]];
                    if self.world.get(q).is_none_or(|x| x.0 != AIR && !items::replaceable(x.0)) {
                        break;
                    }
                    self.world.set(q, blocks::DIRT, 0);
                }
            }
            if self.poser_libre(b) {
                reste -= 1;
            } else if vide {
                break;
            }
            c.pose += 1;
        }
        if c.pose < plans.len() {
            self.vie.chantiers.insert(cle.to_string(), c);
            return;
        }
        self.vie.chantiers.remove(cle);
        self.vie.batis.entry(cle.to_string()).or_default().push((c.quoi, c.rect));
        self.sound([place.x as i32, place.y as i32, place.z as i32], shared::proto::sound::BONSHO, 0);
        self.dire_au_bourg(place, &dit("C'est fini : le village a bâti {} ensemble. Merci à tous !", &[self.projet(c.quoi)]));
        // Ceux qui ont aide : le village leur en sait gre.
        let aides: Vec<(u32, u32)> = self.clients.keys().copied().collect::<Vec<_>>().into_iter().filter_map(|id| c.aide.get(&self.compte_de(id)?).map(|n| (id, *n))).collect();
        let merci = self.commune().map_or(ap::TARTE_POMMES, |c| c.merci);
        for (id, n) in aides {
            self.give_effect(id, shared::effects::Effect::new(shared::effects::HERO_OF_THE_VILLAGE, 0, 24_000));
            self.give(id, Stack::new(merci, 1 + (n / 24).min(3) as u8));
            let qui = self.compte_de(id).unwrap_or_default();
            for m in self.mobs.iter_mut().filter(|m| m.kind == mk::VILLAGER && m.pos.distance(place) <= BOURG) {
                m.folk.add_gossip(&qui, village::gossip::MINOR_POSITIVE, 10);
            }
            self.emaki_due.push((id, shared::emaki::ev::TAMED));
        }
    }

    /// Un joueur tend un bloc au chantier ou il se trouve : il sert, et les voisins en posent quelques autres. Vrai si le
    /// geste le concernait ; accroupi, on pose ses blocs comme d'habitude.
    pub(crate) fn aider_le_chantier(&mut self, id: u32, vise: [i32; 3]) -> bool {
        if self.ambiances.iter().all(|a| a.chantier.is_none()) || self.commune().is_none() {
            return false;
        }
        let Some(c) = self.clients.get(&id).filter(|c| !c.sneaking && shared::rules::builds(c.mode)) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| items::place_block(s.id).is_some_and(blocks::opaque)) else { return false };
        let (creatif, nom) = (c.mode == shared::rules::CREATIVE, c.sel);
        let Some((cle, place)) = self.ambiances.iter().find(|a| a.chantier.is_some_and(|r| vise[0] >= r[0] - 2 && vise[0] <= r[2] + 2 && vise[2] >= r[1] - 2 && vise[2] <= r[3] + 2)).map(|a| (a.cle.clone(), a.place)) else { return false };
        if !self.vie.chantiers.contains_key(&cle) {
            return false;
        }
        if !creatif {
            if let Some(c) = self.clients.get_mut(&id) {
                c.inv[nom] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
        }
        let qui = self.compte_de(id).unwrap_or_default();
        if let Some(c) = self.vie.chantiers.get_mut(&cle) {
            *c.aide.entry(qui).or_default() += 1;
        }
        self.batir(&cle, place, COUP_DE_MAIN);
        if let Some(c) = self.vie.chantiers.get(&cle) {
            let (fait, tout) = (c.pose, self.plans(c).len().max(1));
            self.info(id, &dit("Chantier : {} %", &[&(fait * 100 / tout).to_string()]));
        }
        true
    }
}

impl crate::tour::Tour<'_> {
    /// Ce qui tire un habitant d'Amerique hors de son emploi du temps : la fete, le chantier, le cirque, le porche.
    /// Some(None) : il reste la ou il est.
    pub(crate) fn sortie(&mut self, m: &mut mobs::Mob, t: f64, speed: f64, paths: &mut u32, held: &mut crate::village::Held) -> Option<(Vec3, Option<Vec3>)> {
        // Qui accompagne un joueur, ou suit un cortege, ne fait que cela.
        if let Some((vers, regarde)) = self.but_du_cortege(m) {
            m.folk.porche = None;
            if Vec3::new(vers.x - m.pos.x, 0.0, vers.z - m.pos.z).length() <= 2.2 {
                return Some((Vec3::ZERO, Some(Vec3::new(regarde.x - m.pos.x, 0.0, regarde.z - m.pos.z))));
            }
            return Some((mobs::steer(&self.srv.world, m, vers, speed * mk::pace(0.8), self.srv.rules.difficulty, &mut self.rng, paths), None));
        }
        if self.srv.commune_en(m.pos).is_none() || m.age < 0.0 || m.tags.iter().any(|t| t == CIRQUE) {
            return None;
        }
        let a = self.srv.ambiances.iter().find(|a| a.place.distance(m.pos) <= BOURG);
        let tour = |c: Vec3, r: f64| {
            let k = (m.id as f64 * 2.399) % std::f64::consts::TAU;
            Vec3::new(c.x + k.cos() * r, c.y, c.z + k.sin() * r)
        };
        // Le conteur garde son feu, meme a l'heure de dormir.
        if let Some((_, feu)) = a.and_then(|a| self.srv.conteurs.get(&a.cle)).filter(|c| c.0 == m.id) {
            let cote = *feu + Vec3::new(1.6, 0.0, 0.0);
            if Vec3::new(cote.x - m.pos.x, 0.0, cote.z - m.pos.z).length() < 1.2 {
                return Some((Vec3::ZERO, Some(*feu - m.pos)));
            }
            return Some((mobs::steer(&self.srv.world, m, cote, speed * mk::pace(0.55), self.srv.rules.difficulty, &mut self.rng, paths), None));
        }
        let but = a.and_then(|a| {
            if a.fete.is_some() && (9000.0..16000.0).contains(&t) {
                return Some((tour(a.place, 4.0 + (m.id % 4) as f64), a.place));
            }
            // La reunion a main levee : tout le monde en cercle.
            if a.cercle.is_some() {
                return Some((tour(a.place, 7.0 + (m.id % 3) as f64 * 1.3), a.place));
            }
            if let Some(r) = a.chantier.filter(|_| (a.corvee || m.id % 2 == 0) && (1000.0..9000.0).contains(&t)) {
                let c = Vec3::new((r[0] + r[2]) as f64 / 2.0 + 0.5, a.place.y, (r[1] + r[3]) as f64 / 2.0 + 0.5);
                let rayon = ((r[2] - r[0]).max(r[3] - r[1]) / 2 + 3) as f64;
                return Some((tour(c, rayon), c));
            }
            a.cirque.filter(|_| m.id % 3 == 0 && (11000.0..14000.0).contains(&t)).map(|c| (tour(c, 7.0), c))
        });
        if let Some((vers, regarde)) = but {
            m.folk.porche = None;
            if Vec3::new(vers.x - m.pos.x, 0.0, vers.z - m.pos.z).length() <= 2.5 {
                return Some((Vec3::ZERO, Some(Vec3::new(regarde.x - m.pos.x, 0.0, regarde.z - m.pos.z))));
            }
            return Some((mobs::steer(&self.srv.world, m, vers, speed * mk::pace(0.55), self.srv.rules.difficulty, &mut self.rng, paths), None));
        }
        self.porche(m, t, speed, paths, held)
    }

    /// Le soir, qui a un siege pres de chez lui va s'y asseoir jusqu'a la nuit.
    fn porche(&mut self, m: &mut mobs::Mob, t: f64, speed: f64, paths: &mut u32, held: &mut crate::village::Held) -> Option<(Vec3, Option<Vec3>)> {
        if !(10500.0..13000.0).contains(&t) || m.hurt_cd > 0.0 {
            m.folk.porche = None;
            return None;
        }
        let siege = |w: &World, p: [i32; 3]| w.get(p).and_then(|(b, d)| shared::usa::meubles::siege(b).map(|h| (h, d)));
        if m.folk.porche.is_none() && (self.srv.tick + m.id as u64) % 200 == 0 {
            let c = m.folk.bed.unwrap_or([m.pos.x as i32, m.pos.y as i32, m.pos.z as i32]);
            m.folk.porche = (-2..=2).flat_map(|y| (-14..=14).flat_map(move |z| (-14..=14).map(move |x| [x, y, z])))
                .map(|d| [c[0] + d[0], c[1] + d[1], c[2] + d[2]])
                .filter(|p| siege(&self.srv.world, *p).is_some() && !held.sieges.iter().any(|q| q.0 != m.id && q.1 == *p))
                // Dehors, ou dedans : celui sous le porche d'abord.
                .min_by_key(|p| (self.srv.world.column_find(p[0], p[2], |b, _| b != AIR).is_some_and(|h| h > p[1] + 5), (p[0] - c[0]).abs() + (p[2] - c[2]).abs() + (m.id as i32 * 7 + p[0] * 3 + p[2]).rem_euclid(9)));
            // Les suivants de ce tick le savent pris.
            held.sieges.retain(|q| q.0 != m.id);
            held.sieges.extend(m.folk.porche.map(|p| (m.id, p)));
        }
        let p = m.folk.porche?;
        let Some((haut, d)) = siege(&self.srv.world, p) else {
            m.folk.porche = None;
            return None;
        };
        let assise = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + haut, p[2] as f64 + 0.5);
        if Vec3::new(assise.x - m.pos.x, 0.0, assise.z - m.pos.z).length() < 1.4 && (m.pos.y - assise.y).abs() < 1.6 {
            m.pos = assise;
            m.vel = Vec3::ZERO;
            m.folk.assis = self.srv.tick + 2;
            let f = shared::signal::DIRS4[(d & 3) as usize];
            return Some((Vec3::ZERO, Some(Vec3::new(f[0] as f64, 0.0, f[2] as f64))));
        }
        Some((mobs::steer(&self.srv.world, m, Vec3::new(assise.x, p[1] as f64, assise.z), speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths), None))
    }

    /// Un joueur passe tout pres : on le salue de la main, une fois par minute au plus.
    pub(crate) fn saluer(&mut self, m: &mut mobs::Mob) {
        // A la reunion, il leve la main quand on appelle le projet qu'il veut.
        if let Some((a, k)) = self.srv.ambiances.iter().find(|a| a.place.distance(m.pos) <= BOURG).and_then(|a| Some((a, a.cercle??))) {
            if m.age >= 0.0 && !m.folk.asleep && self.srv.vie.scrutins.get(&a.cle).is_some_and(|s| s.choix[Server::avis(m.id, s.jour)] == k) {
                m.folk.salut = self.srv.tick;
            }
            return;
        }
        if self.srv.commune_en(m.pos).is_none() || m.folk.asleep || self.srv.tick < m.folk.salut + 1200 && m.folk.salut > 0 || (self.srv.tick + m.id as u64) % 10 != 0 {
            return;
        }
        let pres = self.srv.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.srv.dim && c.mode != shared::rules::SPECTATOR).map(|c| Vec3::from(c.pos)).find(|p| p.distance(m.pos) < 6.0);
        if let Some(p) = pres {
            m.folk.salut = self.srv.tick;
            m.yaw = (p.x - m.pos.x).atan2(p.z - m.pos.z);
        }
    }
}

#[cfg(test)]
#[path = "gens_essais.rs"]
mod gens_essais;

#[cfg(test)]
#[path = "alpes_essais.rs"]
mod alpes_essais;
