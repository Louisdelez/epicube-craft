//! Les jeux d'Amerique (lot H15), les memes dans tous les pays : le baseball, le rodeo, la course a cheval autour des
//! bases, le lancer de fers, le banjo. Le concours de peche et ceux de la foire sont dans `fetes`.
//!
//! Le baseball : quatre bases posees en losange font un terrain, au Japon comme en Amerique. On touche le marbre, une
//! batte ou une balle en main : on entre dans l'une des deux equipes, et les gens du lieu completent. Trois manches, trois
//! retraits ; une balle rattrapee au vol est un retrait ; a chaque coup bon, on court toucher les bases dans l'ordre.
use super::*;
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::mobs as mk;
use shared::usa::dits::dit;

/// Le temps laisse aux autres pour entrer dans la partie (ticks), puis entre deux lancers.
const ATTENTE: u64 = 600;
const ENTRE: u64 = 50;
/// Une equipe a cinq frappeurs : les joueurs, puis des gens du lieu.
const FRAPPEURS: usize = 5;
const MANCHES: u32 = 3;
const PROLONGATIONS: u32 = 6;
/// On touche une base, on rattrape une balle.
const TOUCHE: f64 = 1.8;
const GANT: f64 = 3.2;

pub(crate) enum Phase {
    Attente(u64),
    /// Le prochain lancer.
    Pret(u64),
    /// Une balle en l'air : qui l'attend au baton (personne : un habitant l'a deja frappee), depuis quand, ou elle est.
    Vol { balle: u32, depuis: u64, joueur: Option<u32>, frappee: bool, ou: Vec3 },
    /// Le frappeur court : jusqu'a quand, la derniere base touchee.
    Course { joueur: u32, fin: u64, base: usize },
    Finie,
}

pub(crate) struct Partie {
    pub dim: u32,
    /// Le marbre, la premiere, la deuxieme, la troisieme.
    pub bases: [Vec3; 4],
    pub camps: [Vec<u32>; 2],
    pub manche: u32,
    pub batteurs: usize,
    pub retraits: u32,
    pub prises: u32,
    pub occupees: [bool; 3],
    pub score: [u32; 2],
    tour: [usize; 2],
    pub phase: Phase,
}

/// Un tour des bases a cheval : le terrain, celles deja passees, le depart.
pub(crate) struct Tour {
    bases: [Vec3; 4],
    vues: [bool; 4],
    depart: u64,
}

impl Partie {
    fn centre(&self) -> Vec3 {
        (self.bases[0] + self.bases[2]) / 2.0
    }

    fn joueurs(&self) -> impl Iterator<Item = u32> + '_ {
        self.camps.iter().flatten().copied()
    }

    /// Qui est au baton : un joueur, ou un habitant (None).
    fn batteur(&self) -> Option<u32> {
        let c = &self.camps[self.batteurs];
        c.get(self.tour[self.batteurs] % FRAPPEURS.max(c.len())).copied()
    }

    /// Tout le monde avance de `n` bases ; les points marques.
    fn avancer(&mut self, n: usize) -> u32 {
        let mut points = 0;
        for k in (0..3).rev() {
            if std::mem::take(&mut self.occupees[k]) {
                if k + n >= 3 { points += 1 } else { self.occupees[k + n] = true }
            }
        }
        if n >= 4 { points += 1 } else if n > 0 { self.occupees[n - 1] = true }
        self.score[self.batteurs] += points;
        points
    }

    /// Le suivant au baton ; vrai si la demi-manche est finie.
    fn suivant(&mut self, retire: bool) -> bool {
        self.tour[self.batteurs] += 1;
        self.prises = 0;
        self.retraits += retire as u32;
        if self.retraits < 3 {
            return false;
        }
        (self.retraits, self.occupees) = (0, [false; 3]);
        self.batteurs ^= 1;
        self.manche += (self.batteurs == 0) as u32;
        true
    }

    /// La partie a-t-elle son vainqueur ?
    fn jouee(&self) -> bool {
        // Le second camp mene deja quand le premier a fini sa derniere manche : il n'a pas a frapper.
        let menee = self.batteurs == 1 && self.manche + 1 >= MANCHES && self.retraits == 0 && self.tour[1] > 0 && self.score[1] > self.score[0];
        menee || self.batteurs == 0 && self.retraits == 0 && self.prises == 0 && self.manche >= MANCHES && (self.score[0] != self.score[1] || self.manche >= PROLONGATIONS) && self.tour[0] > 0
    }
}

/// La pesanteur d'une balle.
fn g() -> f64 {
    items::proj_gravity(ap::BALLE)
}

/// La vitesse qui mene de `a` a `b` en `t` secondes.
fn lob(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    (b - a) / t + Vec3::Y * g() * t / 2.0
}

impl Server {
    pub(crate) fn tick_jeux(&mut self) {
        let mut l = std::mem::take(&mut self.parties);
        let dim = self.dim;
        for p in l.iter_mut().filter(|p| p.dim == dim) {
            self.partie(p);
        }
        l.retain(|p| !matches!(p.phase, Phase::Finie));
        l.append(&mut self.parties);
        self.parties = l;
        self.fers();
        self.cavaliers();
    }

    // --------------------------------------------------------------------------------------------- le terrain

    /// Les quatre bases autour de celle que l'on touche, dans l'ordre : elle, la premiere (a droite), celle d'en face, la
    /// troisieme.
    pub(crate) fn terrain(&self, p: [i32; 3]) -> Option<[Vec3; 4]> {
        const R: i32 = 24;
        let mut la: Vec<Vec3> = Vec::new();
        for y in -2..=2 {
            for z in -R * 3 / 2..=R * 3 / 2 {
                for x in -R * 3 / 2..=R * 3 / 2 {
                    let q = [p[0] + x, p[1] + y, p[2] + z];
                    if q != p && self.world.get(q).is_some_and(|b| b.0 == ap::BASE_BASEBALL) {
                        la.push(Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5));
                    }
                }
            }
        }
        let ici = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        la.sort_by(|a, b| a.distance(ici).total_cmp(&b.distance(ici)));
        let [a, b, loin] = *la.get(..3)? else { return None };
        // Un vrai losange : la deuxieme base est en face, les deux autres a egale distance ou presque.
        let cote = a.distance(ici);
        if cote < 6.0 || b.distance(ici) > cote * 1.35 || (a + b - ici).distance(loin) > cote * 0.5 {
            return None;
        }
        let (u, v) = (a - ici, b - ici);
        let droite = u.x * v.z - u.z * v.x < 0.0;
        Some(if droite { [ici, b, loin, a] } else { [ici, a, loin, b] })
    }

    /// Un joueur touche une base : il entre dans la partie (vrai si le geste le concernait).
    pub(crate) fn au_marbre(&mut self, id: u32, p: [i32; 3]) -> bool {
        if !self.clients.get(&id).and_then(|c| c.held()).is_some_and(|h| matches!(h, ap::BATTE | ap::BATTE_LAQUEE | ap::BALLE)) {
            return false;
        }
        let ici = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        if let Some(k) = self.parties.iter().position(|g| g.dim == self.dim && g.bases.iter().any(|b| b.distance(ici) < 1.0)) {
            let g = &mut self.parties[k];
            if g.joueurs().any(|j| j == id) {
                return true;
            }
            let camp = (g.camps[0].len() > g.camps[1].len()) as usize;
            g.camps[camp].push(id);
            if g.camps.iter().all(|c| !c.is_empty()) {
                if let Phase::Attente(t) = &mut g.phase {
                    *t = (*t).min(self.tick + 60);
                }
            }
            let nom = self.nom_de(id);
            self.dire_aux(k, &dit(if camp == 0 { "{} joue avec les Bleus." } else { "{} joue avec les Rouges." }, &[&nom]));
            return true;
        }
        let Some(bases) = self.terrain(p) else {
            self.info(id, &dit("Posez quatre bases en losange, à six blocs ou plus l'une de l'autre.", &[]));
            return true;
        };
        self.parties.push(Partie { dim: self.dim, bases, camps: [vec![id], vec![]], manche: 0, batteurs: 0, retraits: 0, prises: 0, occupees: [false; 3], score: [0; 2], tour: [0; 2], phase: Phase::Attente(self.tick + ATTENTE) });
        self.tell(id, &dit("Baseball ! Vous jouez avec les Bleus. La partie commence dans trente secondes ; un autre joueur peut toucher le marbre pour mener les Rouges.", &[]), shared::proto::chat::INFO);
        true
    }

    fn nom_de(&self, id: u32) -> String {
        self.clients.get(&id).map(|c| c.name.clone()).unwrap_or_default()
    }

    fn dire_aux(&self, k: usize, texte: &str) {
        for id in self.parties[k].joueurs() {
            self.tell(id, texte, shared::proto::chat::INFO);
        }
    }

    // ---------------------------------------------------------------------------------------------- la partie

    fn partie(&mut self, p: &mut Partie) {
        // Qui s'en va quitte son equipe ; un habitant prend sa place.
        let (dim, centre) = (p.dim, p.centre());
        for c in p.camps.iter_mut() {
            c.retain(|id| self.clients.get(id).is_some_and(|c| c.ready && c.dim == dim && Vec3::from(c.pos).distance(centre) < 80.0));
        }
        if p.camps.iter().all(|c| c.is_empty()) {
            p.phase = Phase::Finie;
            return;
        }
        let dire = |s: &Server, p: &Partie, t: String| p.joueurs().for_each(|id| s.tell(id, &t, shared::proto::chat::INFO));
        let info = |s: &Server, p: &Partie, t: String| p.joueurs().for_each(|id| s.info(id, &t));
        let tick = self.tick;
        match p.phase {
            Phase::Finie => {}
            Phase::Attente(t) => {
                if tick >= t {
                    dire(self, p, dit("Au jeu ! Les Bleus frappent les premiers. Au bâton : regardez la balle, et frappez quand elle arrive.", &[]));
                    p.phase = Phase::Pret(tick + ENTRE);
                }
            }
            Phase::Pret(t) => {
                if tick < t {
                    return;
                }
                let butte = centre + Vec3::Y * 1.7;
                let Some(id) = p.batteur() else { return self.habitant_au_baton(p) };
                let pret = self.clients.get(&id).is_some_and(|c| Vec3::from(c.pos).distance(p.bases[0]) < 4.0 && matches!(c.held(), Some(ap::BATTE | ap::BATTE_LAQUEE)));
                if !pret {
                    // On l'attend vingt secondes, puis c'est une prise.
                    if (tick - t) % 100 == 0 {
                        info(self, p, dit("{} est au bâton : au marbre, batte en main.", &[&self.nom_de(id)]));
                    }
                    if tick - t > 400 {
                        self.resultat(p, 0, true);
                    }
                    return;
                }
                let but = p.bases[0] + Vec3::new(0.0, 1.1, 0.0);
                let duree = butte.distance(but) / 15.0;
                let balle = self.next_drop;
                self.spawn_shot(butte, lob(butte, but, duree), ap::BALLE, 0.0, None, None);
                self.sound([butte.x as i32, butte.y as i32, butte.z as i32], shared::proto::sound::BUTTON, 2);
                p.phase = Phase::Vol { balle, depuis: tick, joueur: Some(id), frappee: false, ou: butte };
            }
            Phase::Vol { balle, depuis, joueur, frappee, ou } => {
                let suit = self.projs.iter().find(|x| x.id == balle).map(|x| (x.pos, x.owner));
                if let Some((pos, qui)) = suit.filter(|_| tick - depuis < 160) {
                    let touchee = frappee || joueur.is_some() && qui == joueur;
                    if touchee && !frappee {
                        self.sound([pos.x as i32, pos.y as i32, pos.z as i32], shared::proto::sound::PARRY, 1);
                    }
                    p.phase = Phase::Vol { balle, depuis, joueur, frappee: touchee, ou: pos };
                    return;
                }
                if suit.is_some() {
                    self.projs.retain(|x| x.id != balle);
                    self.broadcast(ServerMsg::ProjRemove { id: balle }, None);
                }
                self.balle_tombee(p, joueur, frappee, ou);
            }
            Phase::Course { joueur, fin, mut base } => {
                let ou = self.clients.get(&joueur).map(|c| Vec3::from(c.pos));
                if base < 4 && ou.is_some_and(|o| { let b = p.bases[(base + 1) % 4]; (o.x - b.x).hypot(o.z - b.z) < TOUCHE }) {
                    base += 1;
                    self.info(joueur, &dit(["", "Première base !", "Deuxième base !", "Troisième base !", "Au marbre !"][base], &[]));
                }
                if tick >= fin || base >= 4 {
                    self.resultat(p, base, base == 0);
                } else {
                    p.phase = Phase::Course { joueur, fin, base };
                }
            }
        }
    }

    /// Un habitant frappe : sa balle vole dans le champ, et un joueur d'en face peut la rattraper.
    fn habitant_au_baton(&mut self, p: &mut Partie) {
        if self.rng.d() < 0.28 {
            p.joueurs().for_each(|id| self.info(id, &dit("Trois prises : le frappeur est retiré.", &[])));
            return self.resultat(p, 0, true);
        }
        let d = 12.0 + self.rng.d().powf(1.3) * 38.0;
        let part = 0.1 + self.rng.d() * 0.8;
        let vers = (p.bases[1] - p.bases[0]).normalize_or_zero() * (1.0 - part) + (p.bases[3] - p.bases[0]).normalize_or_zero() * part;
        let but = p.bases[0] + vers.normalize_or_zero() * d;
        let de = p.bases[0] + Vec3::Y * 1.5;
        let balle = self.next_drop;
        self.spawn_shot(de, lob(de, but, 1.6 + d * 0.04), ap::BALLE, 0.0, None, None);
        self.sound([de.x as i32, de.y as i32, de.z as i32], shared::proto::sound::PARRY, 1);
        p.phase = Phase::Vol { balle, depuis: self.tick, joueur: None, frappee: true, ou: de };
    }

    /// La balle a touche terre (ou quelqu'un), en `ou`.
    fn balle_tombee(&mut self, p: &mut Partie, joueur: Option<u32>, frappee: bool, ou: Vec3) {
        let info = |s: &Server, p: &Partie, t: String| p.joueurs().for_each(|id| s.info(id, &t));
        let plat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        let d = plat(ou - p.bases[0]);
        let (a, b) = (plat(p.bases[1] - p.bases[0]).normalize_or_zero(), plat(p.bases[3] - p.bases[0]).normalize_or_zero());
        // Hors du quart de champ, ou trop courte : une fausse balle. Elle compte, mais ne retire personne.
        let fausse = frappee && (d.dot(a) < -0.5 || d.dot(b) < -0.5 || d.length() < 3.0);
        if !frappee || fausse {
            p.prises = if fausse { (p.prises + 1).min(2) } else { p.prises + 1 };
            if p.prises >= 3 {
                info(self, p, dit("Trois prises : le frappeur est retiré.", &[]));
                return self.resultat(p, 0, true);
            }
            info(self, p, dit(if fausse { "Fausse balle ! {} prise" } else { "{} prise" }, &[&p.prises.to_string()]));
            p.phase = Phase::Pret(self.tick + ENTRE);
            return;
        }
        // Un joueur d'en face sous la balle : il l'a.
        let gant = p.camps[p.batteurs ^ 1].iter().copied().find(|id| self.clients.get(id).is_some_and(|c| (Vec3::from(c.pos) + Vec3::Y).distance(ou) < GANT));
        if let Some(id) = gant {
            info(self, p, dit("{} rattrape la balle : retiré !", &[&self.nom_de(id)]));
            self.act(id, shared::proto::act::SWING);
            return self.resultat(p, 0, true);
        }
        let loin = d.length();
        // Les habitants du champ la prennent une fois sur quatre, moins quand elle va loin.
        if self.rng.d() < (0.3 - loin * 0.005).max(0.05) {
            info(self, p, dit("La balle est prise au vol : retiré !", &[]));
            return self.resultat(p, 0, true);
        }
        if loin > 55.0 {
            info(self, p, dit("Coup de circuit !", &[]));
            return self.resultat(p, 4, false);
        }
        match joueur {
            Some(id) => {
                // Le temps que la balle revienne : d'autant plus long qu'elle est loin.
                info(self, p, dit("Bon coup ! Courez toucher les bases.", &[]));
                p.phase = Phase::Course { joueur: id, fin: self.tick + 60 + (loin * 4.0) as u64, base: 0 };
            }
            None => {
                let n = if loin > 44.0 { 3 } else if loin > 30.0 { 2 } else { 1 };
                let retire = n == 1 && self.rng.d() < 0.35;
                self.resultat(p, if retire { 0 } else { n }, retire);
            }
        }
    }

    /// La fin d'un passage au baton : `n` bases gagnees, ou un retrait.
    fn resultat(&mut self, p: &mut Partie, n: usize, retire: bool) {
        let dire = |s: &Server, p: &Partie, t: String| p.joueurs().for_each(|id| s.tell(id, &t, shared::proto::chat::INFO));
        let points = if retire { 0 } else { p.avancer(n) };
        if points > 0 {
            dire(self, p, dit("{} point(s) ! Bleus {}, Rouges {}", &[&points.to_string(), &p.score[0].to_string(), &p.score[1].to_string()]));
        }
        let tourne = p.suivant(retire);
        if p.jouee() {
            return self.fin_de_partie(p);
        }
        if tourne {
            dire(self, p, dit(if p.batteurs == 0 { "Manche {} : aux Bleus de frapper. Bleus {}, Rouges {}" } else { "Manche {} : aux Rouges de frapper. Bleus {}, Rouges {}" }, &[&(p.manche + 1).to_string(), &p.score[0].to_string(), &p.score[1].to_string()]));
        }
        p.phase = Phase::Pret(self.tick + ENTRE);
    }

    fn fin_de_partie(&mut self, p: &mut Partie) {
        p.phase = Phase::Finie;
        let [b, r] = p.score;
        let (gagne, phrase) = match b.cmp(&r) {
            std::cmp::Ordering::Greater => (Some(0), "Fin de la partie : les Bleus gagnent, {} à {} !"),
            std::cmp::Ordering::Less => (Some(1), "Fin de la partie : les Rouges gagnent, {} à {} !"),
            _ => (None, "Fin de la partie : égalité, {} à {}."),
        };
        let t = dit(phrase, &[&b.max(r).to_string(), &b.min(r).to_string()]);
        for id in p.joueurs().collect::<Vec<_>>() {
            self.tell(id, &t, shared::proto::chat::INFO);
            let gagnant = gagne.is_some_and(|c: usize| p.camps[c].contains(&id));
            self.give(id, Stack::new(if gagnant { ap::HOT_DOG } else { ap::SODA }, 2));
            self.decouvrir_mot(id, "baseball");
        }
        self.jouer_l_air(shared::usa::airs::MATCH, p.centre(), shared::fetes::BANJO_VOIX);
    }

    // ------------------------------------------------------------------------------------- les fers a cheval

    /// Les fers lances : au pied d'un piquet, trois points ; pas loin, un.
    fn fers(&mut self) {
        let mut tombes = Vec::new();
        for p in self.projs.iter().filter(|p| p.kind == ap::FER_LANCER) {
            match self.fers.iter_mut().find(|f| f.0 == p.id) {
                Some(f) => f.2 = p.pos,
                None => self.fers.push((p.id, p.owner.unwrap_or(0), p.pos)),
            }
        }
        let (projs, dim) = (&self.projs, self.dim);
        self.fers.retain(|f| {
            let vole = projs.iter().any(|p| p.id == f.0);
            if !vole {
                tombes.push((f.1, f.2));
            }
            vole
        });
        for (id, ou) in tombes {
            if self.clients.get(&id).is_none_or(|c| c.dim != dim) {
                continue;
            }
            let c = [ou.x.floor() as i32, ou.y.floor() as i32, ou.z.floor() as i32];
            let piquet = (-1..=1).flat_map(|y| (-3..=3).flat_map(move |z| (-3..=3).map(move |x| [c[0] + x, c[1] + y, c[2] + z])))
                .filter(|p| self.world.get(*p).is_some_and(|b| shared::blocks::shape(b.0) == shared::blocks::Shape::Fence))
                .map(|p| (ou.x - p[0] as f64 - 0.5).hypot(ou.z - p[2] as f64 - 0.5))
                .min_by(|a, b| a.total_cmp(b));
            let Some(d) = piquet else { continue };
            let points = if d < 1.0 { 3 } else if d < 2.5 { 1 } else { continue };
            let total = self.clients.get_mut(&id).map_or(0, |c| {
                // Vingt et un points : on a gagne, et l'on recommence.
                c.gestes.fers = if c.gestes.fers >= 21 { points } else { c.gestes.fers + points };
                c.gestes.fers
            });
            if total >= 21 {
                let nom = self.nom_de(id);
                for (o, p) in self.presents() {
                    if p.distance(ou) < 32.0 {
                        self.tell(o, &dit("{} gagne aux fers à cheval : 21 points !", &[&nom]), shared::proto::chat::INFO);
                    }
                }
            } else {
                self.info(id, &dit(if points == 3 { "Au piquet ! {} points sur 21" } else { "Tout près : {} points sur 21" }, &[&total.to_string()]));
            }
        }
    }

    // ---------------------------------------------------------------------------- le rodeo et la course a cheval

    fn cavaliers(&mut self) {
        let en_selle: Vec<(u32, u32, bool, Vec3)> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim).filter_map(|(id, c)| c.riding.map(|v| (*id, v))).filter_map(|(id, v)| {
            self.mobs.iter().find(|m| m.id == v && mk::equine(m.kind)).map(|m| (id, v, mobs::montures::tamed(m), m.pos))
        }).collect();
        let tick = self.tick;
        // Le rodeo : le temps tenu sur une monture sauvage.
        for (id, v, dresse, _) in &en_selle {
            if !dresse {
                self.rodeos.entry(*id).or_insert((*v, tick));
            } else if self.rodeos.get(id).is_some_and(|r| r.0 == *v) {
                self.rodeos.remove(id);
                self.info(*id, &dit("Dompté !", &[]));
                self.compter(*id, crate::contes::DOMPTE, 1);
            }
        }
        let finis: Vec<(u32, u64)> = self.rodeos.iter().filter(|(id, _)| !en_selle.iter().any(|e| e.0 == **id)).map(|(id, r)| (*id, r.1)).collect();
        for (id, debut) in finis {
            self.rodeos.remove(&id);
            let t = tick - debut;
            // Deux secondes : on est a peine monte.
            if t >= 40 && self.clients.contains_key(&id) {
                let s = format!("{},{}", t / 20, t % 20 / 2);
                let Some(qui) = self.compte_de(id) else { continue };
                let mieux = self.vie.rodeo.get(&qui).is_none_or(|r| *r < t as u32);
                if mieux {
                    self.vie.rodeo.insert(qui, t as u32);
                }
                self.info(id, &dit(if mieux { "Rodéo : {} secondes, votre record !" } else { "Rodéo : {} secondes" }, &[&s]));
            }
        }
        // La course : le tour des quatre bases d'un terrain, a cheval, en revenant a la premiere touchee.
        for (id, _, dresse, pos) in en_selle.iter().filter(|e| e.2) {
            let _ = dresse;
            if let Some(t) = self.courses_a_cheval.get_mut(id) {
                if let Some(k) = (0..4).find(|k| (pos.x - t.bases[*k].x).hypot(pos.z - t.bases[*k].z) < 2.4) {
                    if k == 0 && t.vues.iter().all(|v| *v) {
                        let temps = tick - t.depart;
                        self.courses_a_cheval.remove(id);
                        let s = format!("{},{}", temps / 20, temps % 20 / 2);
                        let nom = self.nom_de(*id);
                        for (o, p) in self.presents() {
                            if p.distance(*pos) < 64.0 {
                                self.tell(o, &dit("{} boucle le tour des bases à cheval en {} secondes.", &[&nom, &s]), shared::proto::chat::INFO);
                            }
                        }
                        // Un temps de repos avant de repartir : sinon l'arrivee serait aussi un depart.
                        self.repos_de_course.insert(*id, tick + 100);
                        continue;
                    }
                    t.vues[k] = true;
                }
                if tick - t.depart > 2400 {
                    self.courses_a_cheval.remove(id);
                }
                continue;
            }
            let case = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
            if self.repos_de_course.get(id).is_some_and(|t| *t > tick) || self.world.get(case).is_none_or(|b| b.0 != ap::BASE_BASEBALL) {
                continue;
            }
            if let Some(bases) = self.terrain(case) {
                self.courses_a_cheval.insert(*id, Tour { bases, vues: [true, false, false, false], depart: tick });
                self.info(*id, &dit("Course ! Faites le tour des trois autres bases et revenez.", &[]));
            }
        }
        self.courses_a_cheval.retain(|id, _| en_selle.iter().any(|e| e.0 == *id));
    }
}
