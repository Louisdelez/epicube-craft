//! Les deux boss des USA.
//!
//! La Baleine blanche (lot V18) monte, certaines nuits, sous les bateaux qui passent en haute mer. Elle tourne, plonge et
//! crève la surface sous la barque, ou frappe l'eau de sa queue et leve une vague. Apres chaque coup elle reste a la
//! surface, hors d'haleine : c'est la qu'un harpon ou une lame lui fait mal ; en plongee, sa peau arrete les deux tiers
//! du coup.
//!
//! Le Marteau a vapeur (lot V19), la foreuse que John Henry avait battue, devenue folle au bout de son tunnel : il frappe
//! le sol (on saute), crache sa vapeur (on tourne autour de lui), fonce sur ses rails (un mur l'assomme), et fait tomber
//! la voute a mi-vie. Seul un marteau a bout de souffle est fragile.
//!
//! Seul ou a plusieurs : leur cuirasse s'epaissit d'une moitie par joueur de plus. Chacun de ceux qui se sont battus
//! recoit l'objet de legende, une seule fois dans sa vie.
use super::*;
use shared::apport as ap;
use shared::proto::sound as son;
use shared::usa::betes::*;
use shared::usa::contrees::*;
use shared::usa::dits::dit;
use shared::usa::faune::geste;

type Joueur = (u32, Vec3, Option<shared::items::Id>, bool);

/// Ce que fait un boss (`Faune::phase`).
pub(super) const CHERCHE: u8 = 0;
pub(super) const FRAPPE: u8 = 1;
pub(super) const VAPEUR: u8 = 2;
pub(super) const FONCE: u8 = 3;
pub(super) const A_BOUT: u8 = 4;
/// La baleine : elle saute.
pub(super) const SAUTE: u8 = 5;

/// La part d'un coup qui traverse la cuirasse, quand il n'est pas a bout de souffle.
const CUIRASSE: f64 = 0.35;
/// L'eau qu'il faut sous un bateau pour qu'elle vienne.
const FOND: i32 = 12;

fn plat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// Rend au boss la part du coup que sa cuirasse arrete. Vrai : il a ete touche.
pub(super) fn cuirasse(m: &mut Mob, part: f64, joueurs: usize) -> bool {
    let vie = m.am.faune.vie;
    let pris = vie - m.hp;
    // Un coup qui prend tout d'un seul coup vient d'une commande.
    if vie > 0.0 && pris > 0.0 && pris < m.max_hp() * 0.8 {
        m.hp = vie - pris * part / (1.0 + 0.5 * joueurs.saturating_sub(1) as f64);
    }
    m.am.faune.vie = m.hp;
    pris > 0.0
}

impl crate::tour::Tour<'_> {
    fn bouffee(&self, acts: &mut Vec<Act>, kind: u8, p: Vec3, large: f32, n: u16) {
        acts.push(Act::Send(ServerMsg::Particles { kind, pos: p.to_array(), delta: [large, large * 0.3, large], speed: 0.04, count: n }));
    }

    /// Le Marteau a vapeur.
    pub(super) fn marteau_step(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let chez = *m.am.faune.chez.get_or_insert(m.pos);
        let combattants = players.iter().filter(|p| !p.3 && p.1.distance(chez) < 34.0).count();
        cuirasse(m, if m.am.faune.phase == A_BOUT { 1.0 } else { CUIRASSE }, combattants);
        m.am.faune.temps -= 1;
        let Some((id, p, d)) = self.voyageur(m, players, 40.0).filter(|p| p.1.distance(chez) < 34.0) else {
            // Personne : il rentre, et se repare.
            (m.target, m.am.faune.phase) = (None, CHERCHE);
            if self.srv.tick % 10 == 0 {
                m.hp = (m.hp + 1.0).min(m.max_hp());
                m.am.faune.vie = m.hp;
            }
            let loin = plat(chez - m.pos).length() > 1.5;
            return Some((if loin { steer(&self.srv.world, m, chez, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, None));
        };
        m.target = Some(id);
        let dir = plat(p - m.pos).normalize_or_zero();
        // A mi-vie, la voute tombe sur chacun.
        if m.hp < m.max_hp() * 0.5 && m.am.faune.coup <= 0 {
            m.am.faune.coup = 150;
            let dessous: Vec<Vec3> = players.iter().filter(|q| !q.3 && q.1.distance(m.pos) < 26.0).map(|q| q.1).collect();
            self.plus(move |s| {
                for q in dessous {
                    s.voute(q);
                }
            });
        }
        let fini = m.am.faune.temps <= 0;
        match m.am.faune.phase {
            FRAPPE => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::LEVE, 2);
                if fini {
                    self.sound(cell(m.pos), son::BETE, son::BETE_MARTEAU);
                    self.bouffee(acts, 14, m.pos + Vec3::Y * 0.2, 3.2, 60);
                    for q in players.iter().filter(|q| !q.3 && plat(q.1 - m.pos).length() < 6.5 && (q.1.y - m.pos.y).abs() < 1.6) {
                        // Qui a saute n'a rien.
                        if self.srv.clients.get(&q.0).is_some_and(|c| c.on_ground) {
                            acts.push(Act::Hurt(q.0, m.melee(), plat(q.1 - m.pos).normalize_or_zero() * 8.0 + Vec3::Y * 9.0, m.id));
                        }
                    }
                    (m.am.faune.phase, m.am.faune.temps, m.am.faune.geste, m.am.faune.reste) = (A_BOUT, 55, geste::ABAT, 12);
                }
                Some((Vec3::ZERO, Some(dir)))
            }
            VAPEUR => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::SOUFFLE, 2);
                let devant = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
                if m.am.faune.temps % 4 == 0 {
                    self.bouffee(acts, 79, m.pos + Vec3::Y * 1.4 + devant * (2.0 + (m.am.faune.temps % 24) as f64 * 0.3), 0.7, 14);
                }
                if m.am.faune.temps % 10 == 0 {
                    for q in players.iter().filter(|q| !q.3 && q.1.distance(m.pos) < 9.5 && plat(q.1 - m.pos).normalize_or_zero().dot(devant) > 0.75) {
                        acts.push(Act::Hurt(q.0, 3.0, devant * 5.0 + Vec3::Y * 1.5, m.id));
                    }
                }
                if fini {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 40);
                }
                // Il tourne trop lentement pour suivre qui court autour de lui.
                let vers = (devant + dir * 0.06).normalize_or_zero();
                Some((Vec3::ZERO, Some(vers)))
            }
            FONCE => {
                let Some((cap, t)) = m.am.faune.but else {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 30);
                    return Some((Vec3::ZERO, None));
                };
                if t > 60 {
                    // La chaudiere monte : une seconde pour s'ecarter.
                    (m.am.faune.geste, m.am.faune.reste) = (geste::SOUFFLE, 2);
                    m.am.faune.but = Some((dir, t - 1));
                    return Some((Vec3::ZERO, Some(dir)));
                }
                m.am.faune.but = (t > 0).then_some((cap, t - 1));
                let (la, hw) = (m.pos, m.dims().0);
                for q in players.iter().filter(|q| !q.3 && plat(q.1 - la).length() < hw + 1.1 && (q.1.y - la.y).abs() < 2.5) {
                    if m.am.faune.garde <= 0 {
                        acts.push(Act::Hurt(q.0, m.melee() + 1.0, cap * 15.0 + Vec3::Y * 6.0, m.id));
                        m.am.faune.garde = 20;
                    }
                }
                m.am.faune.garde -= 1;
                if t < 52 && plat(m.vel).length() < 1.5 {
                    // Le mur : il est assomme.
                    self.sound(cell(m.pos), son::BETE, son::BETE_MARTEAU);
                    self.bouffee(acts, 46, m.pos + Vec3::Y * 1.5 + cap * 1.4, 0.6, 4);
                    (m.am.faune.phase, m.am.faune.temps, m.am.faune.but) = (A_BOUT, 120, None);
                }
                Some((cap * speed * 2.6, Some(cap)))
            }
            A_BOUT => {
                if m.am.faune.geste != geste::ABAT {
                    (m.am.faune.geste, m.am.faune.reste) = (geste::EPUISE, 2);
                }
                if self.srv.tick % 12 == 0 {
                    self.bouffee(acts, 1, m.pos + Vec3::Y * 2.8, 0.3, 4);
                }
                if fini {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 25);
                }
                Some((Vec3::ZERO, None))
            }
            _ => {
                if fini {
                    if d < 4.5 {
                        (m.am.faune.phase, m.am.faune.temps) = (FRAPPE, 24);
                        self.sound(cell(m.pos), son::BETE, son::BETE_VAPEUR);
                    } else if d < 10.0 && self.rng.chance(0.5) {
                        (m.am.faune.phase, m.am.faune.temps) = (VAPEUR, 50);
                        self.sound(cell(m.pos), son::BETE, son::BETE_VAPEUR);
                    } else if d < 24.0 {
                        (m.am.faune.phase, m.am.faune.temps, m.am.faune.but) = (FONCE, 0, Some((dir, 80)));
                        self.sound(cell(m.pos), son::BETE, son::BETE_VAPEUR);
                    }
                }
                Some((if d > 2.6 { steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, Some(dir)))
            }
        }
    }

    /// La Baleine blanche.
    pub(super) fn baleine_blanche_step(&mut self, m: &mut Mob, players: &[Joueur], day: bool, acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let w = &self.srv.world;
        let o = cell(m.pos);
        let mouillee = w.water(cell(m.pos + Vec3::Y * (h * 0.35)));
        let surface = (0..60).map(|k| o[1] + k).find(|y| !w.water([o[0], *y, o[2]])).map_or(m.pos.y, |y| y as f64);
        let combattants = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < 60.0).count();
        cuirasse(m, if m.am.faune.phase == A_BOUT { 1.0 } else { CUIRASSE }, combattants);
        m.am.faune.temps -= 1;
        let fini = m.am.faune.temps <= 0;
        // Elle ne s'en prend qu'a qui est sur l'eau ou dedans.
        let en_mer = |p: &Joueur| !p.3 && (0..5).any(|k| w.water(cell(p.1 - Vec3::Y * k as f64)));
        let proie = players.iter().filter(|p| en_mer(p)).map(|p| (p.0, p.1, p.1.distance(m.pos))).filter(|p| p.2 < 80.0).min_by(|a, b| a.2.total_cmp(&b.2));
        if proie.is_none() || day {
            m.am.faune.garde += 1;
            if m.am.faune.garde > 600 && !m.pet.kept {
                m.dead = true;
                return;
            }
        } else {
            m.am.faune.garde = 0;
        }
        let (id, p, _) = proie.unwrap_or((0, m.pos + Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()) * 20.0, 99.0));
        let d = plat(p - m.pos);
        let dir = d.normalize_or_zero();
        let mut tourne = 0.12;
        let veut = match m.am.faune.phase {
            // Elle passe dessous, tout au fond de l'ombre, puis monte.
            FONCE => {
                let vise = p - Vec3::Y * 9.0;
                if d.length() < 2.6 || fini {
                    (m.am.faune.phase, m.am.faune.temps) = (SAUTE, 60);
                    m.vel = Vec3::new(m.vel.x * 0.3, 11.5, m.vel.z * 0.3);
                    self.sound(cell(m.pos), son::BETE, son::BETE_GEANTE);
                    m.vel
                } else {
                    (vise - m.pos).normalize_or_zero() * 9.5
                }
            }
            SAUTE => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::SOUFFLE, 2);
                for q in players.iter().filter(|q| !q.3 && plat(q.1 - m.pos).length() < hw + 1.6 && q.1.y > m.pos.y - 0.5 && q.1.y < m.pos.y + h + 2.0) {
                    if m.am.faune.coup <= 0 {
                        m.am.faune.coup = 30;
                        self.chavire(q.0, acts);
                        acts.push(Act::Hurt(q.0, m.melee(), plat(q.1 - m.pos).normalize_or(Vec3::X) * 7.0 + Vec3::Y * 12.0, m.id));
                    }
                }
                if !mouillee {
                    m.am.faune.repos = 1;
                } else if (m.am.faune.repos >= 1 && m.vel.y < 0.0) || fini {
                    // Elle retombe : la gerbe, et la vague.
                    self.bouffee(acts, 19, Vec3::new(m.pos.x, surface, m.pos.z), 4.0, 120);
                    self.vague(m, players, surface, 9.0, acts);
                    (m.am.faune.phase, m.am.faune.temps, m.am.faune.repos) = (A_BOUT, 150, 0);
                }
                m.vel + Vec3::new(0.0, if mouillee { 3.3 * DT } else { -shared::physics::G * DT }, 0.0)
            }
            FRAPPE => {
                let haut = surface - h * 0.75;
                if fini {
                    self.bouffee(acts, 19, Vec3::new(m.pos.x, surface, m.pos.z), 3.0, 90);
                    self.sound(cell(m.pos), son::BETE, son::BETE_GEANTE);
                    self.vague(m, players, surface, 17.0, acts);
                    (m.am.faune.phase, m.am.faune.temps) = (A_BOUT, 90);
                } else {
                    (m.am.faune.geste, m.am.faune.reste) = (geste::LEVE, 2);
                }
                dir * if d.length() > 9.0 { 5.0 } else { 0.0 } + Vec3::Y * (haut - m.pos.y).clamp(-3.0, 6.0)
            }
            A_BOUT => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::EPUISE, 2);
                if self.srv.tick % 40 == 0 {
                    self.bouffee(acts, 19, Vec3::new(m.pos.x, surface + 0.8, m.pos.z), 0.4, 30);
                    self.sound(cell(m.pos), son::BETE, son::BETE_SOUFFLE);
                }
                if fini {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 140);
                }
                Vec3::Y * (surface - h * 0.6 - m.pos.y).clamp(-3.0, 4.0)
            }
            _ => {
                if fini && id != 0 && d.length() < 40.0 {
                    (m.am.faune.phase, m.am.faune.temps) = if self.rng.chance(0.6) { (FONCE, 160) } else { (FRAPPE, 70) };
                }
                // Elle tourne au large, l'ombre sous l'eau.
                let tour = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
                let rentre = dir * ((d.length() - 20.0) * 0.35).clamp(-4.0, 5.0);
                tourne = 0.06;
                (tour * 6.0 + rentre).clamp_length_max(8.0) + Vec3::Y * (surface - 6.5 - m.pos.y).clamp(-3.0, 3.0)
            }
        };
        if m.am.faune.phase == SAUTE {
            m.vel = veut;
        } else if mouillee {
            m.vel += (veut - m.vel) * 0.14;
        } else {
            m.vel.y = (m.vel.y - shared::physics::G * DT).max(-40.0);
        }
        (m.fire, m.burn_t) = (0, 0.0);
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall && mouillee && m.am.faune.phase != SAUTE {
            m.vel.y = 4.0;
        }
        if plat(m.vel).length() > 0.4 && m.am.faune.phase != SAUTE {
            let vers = m.vel.x.atan2(m.vel.z);
            let ecart = (vers - m.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m.yaw += ecart * tourne;
        }
    }

    /// Le bateau de `id` se retourne.
    fn chavire(&mut self, id: u32, acts: &mut Vec<Act>) {
        let Some(v) = self.srv.clients.get(&id).and_then(|c| c.riding) else { return };
        acts.push(Act::Eject(v));
        self.plus(move |s| {
            if let Some(b) = s.mobs.iter_mut().find(|b| b.id == v && mk::is_boat(b.kind)) {
                b.vel.y = 4.4;
            }
        });
    }

    /// La vague : elle repousse les nageurs, les bateaux, et blesse un peu qui la prend de pres.
    fn vague(&mut self, m: &Mob, players: &[Joueur], surface: f64, rayon: f64, acts: &mut Vec<Act>) {
        for q in players.iter().filter(|q| !q.3 && (q.1.y - surface).abs() < 3.0) {
            let e = plat(q.1 - m.pos);
            if e.length() < rayon {
                let f = 1.0 - e.length() / rayon;
                acts.push(Act::Hurt(q.0, 2.0 + 3.0 * f, e.normalize_or(Vec3::X) * (6.0 + 8.0 * f) + Vec3::Y * 5.0, m.id));
            }
        }
        let la = m.pos;
        self.plus(move |s| {
            for b in s.mobs.iter_mut().filter(|b| mk::is_boat(b.kind) && b.pos.distance(la) < rayon) {
                let e = plat(b.pos - la);
                b.vel += e.normalize_or(Vec3::X) * 9.0 + Vec3::Y * 1.6;
            }
        });
    }
}

impl Server {
    /// La voute du tunnel tombe sur `p` ; si elle est trop dure, du gravier en vient quand meme.
    fn voute(&mut self, p: Vec3) {
        if self.eboulement(p) > 0 {
            return;
        }
        let o = cell(p);
        let haut = (3..9).rev().map(|k| [o[0], o[1] + k, o[2]]).find(|q| self.world.get(*q).is_some_and(|x| x.0 == AIR) && (o[1] + 2..q[1]).all(|y| self.world.get([q[0], y, q[2]]).is_some_and(|x| x.0 == AIR)));
        if let Some(q) = haut {
            self.world.set(q, GRAVEL, 0);
            self.start_fall_hurting(q, GRAVEL, 0, 1.0);
        }
    }

    /// Certaines nuits, la Baleine blanche monte vers un bateau en haute mer ; un harpon en main l'attire.
    pub(crate) fn la_baleine_monte(&mut self) {
        if self.is_day() || self.legendes.soir == Some(self.day) || self.mobs.iter().any(|m| m.skin == BALEINE_BLANCHE) {
            return;
        }
        let seed = self.world.graine();
        for (id, p) in self.presents() {
            let Some(c) = self.clients.get(&id) else { continue };
            let chasse = matches!(c.held(), Some(ap::HARPON | ap::FER_BALEINE));
            if c.riding.is_none() || !matches!(shared::gen::pays_at(seed, p.x as i32, p.z as i32), MER_ATLANTIQUE | PACIFIQUE) {
                continue;
            }
            if shared::util::hash(self.day as i32, 0xBA1E, 1851, seed.n) % 3 != 0 && !chasse || !self.rng.chance(if chasse { 0.5 } else { 0.25 }) {
                continue;
            }
            if self.appeler_la_baleine(p) {
                self.legendes.soir = Some(self.day);
                self.tell(id, &dit("La mer se tait. Une grande ombre blanche passe sous vous.", &[]), shared::proto::chat::INFO);
                return;
            }
        }
    }

    /// La fait naitre au large de `p`, la ou l'eau est assez profonde.
    pub(crate) fn appeler_la_baleine(&mut self, p: Vec3) -> bool {
        for _ in 0..24 {
            let a = self.rng.d() * std::f64::consts::TAU;
            let (x, z) = ((p.x + a.sin() * 30.0) as i32, (p.z + a.cos() * 30.0) as i32);
            let Some(haut) = self.world.column_find(x, z, |b, _| b != AIR).filter(|y| self.world.water([x, *y, z])) else { continue };
            if (0..FOND).all(|k| self.world.water([x, haut - k, z])) {
                let pos = Vec3::new(x as f64 + 0.5, haut as f64 - 8.0, z as f64 + 0.5);
                self.spawn_mob(BALEINE_BLANCHE, pos, a + std::f64::consts::PI, mk::max_hp(BALEINE_BLANCHE));
                return true;
            }
        }
        false
    }

    /// Un boss est tombe : chacun de ceux qui etaient la recoit sa legende, et le pays s'en souvient.
    pub(crate) fn boss_vaincu(&mut self, e: shared::mobs::Espece, at: Vec3) {
        let (objet, dit_de) = match e {
            BALEINE_BLANCHE => (ap::FER_BALEINE, "La Baleine blanche sombre. Dans son flanc, il y avait un vieux fer de harpon."),
            MARTEAU_VAPEUR => (ap::MARTEAU_HENRY, "La machine s'arrête. Contre la roche, là où elle s'est tue, il y a un marteau."),
            _ => match self.boss_des_alpes(e, at) {
                Some(x) => x,
                None => return,
            },
        };
        let jour = self.day;
        if shared::suisse::betes::boss(e) {
            // Son repos est deja note ; son tresor tombe avec lui.
        } else if e == MARTEAU_VAPEUR {
            // La cle du tunnel est celle de sa salle, ou que la machine soit tombee.
            let s = shared::usa::donjons::salle_du_marteau(self.world.graine(), at.x as i32, at.z as i32).unwrap_or(cell(at));
            self.vie.tunnels.insert(format!("{} {}", s[0] >> 7, s[2] >> 7), jour);
        } else {
            // L'huile et l'or que le capitaine avait cloue au mat.
            for st in [Stack::new(ap::HUILE, 12), Stack::new(items::GOLD_INGOT, 8)] {
                self.spawn_drop(at + Vec3::Y * 2.0, Vec3::Y * 4.0, st, 0.5);
            }
        }
        for (id, p) in self.presents() {
            if p.distance(at) < 64.0 && self.clients.get(&id).is_some_and(|c| !c.dead) {
                self.tell(id, &dit(dit_de, &[]), shared::proto::chat::INFO);
                self.donner_legende(id, objet);
                self.give_xp(id, 160);
            }
        }
    }

    /// Un objet de legende : un seul par joueur, pour toujours. Faux : il l'avait deja eu.
    pub(crate) fn donner_legende(&mut self, id: u32, objet: shared::items::Id) -> bool {
        let Some(qui) = self.compte_de(id) else { return false };
        let mot = ap::objet_de(objet).map_or("", |o| o.mot).to_string();
        if !self.vie.legendes.entry(qui).or_default().insert(mot) {
            return false;
        }
        self.give(id, Stack::new(objet, 1));
        self.tell(id, &dit("Objet de légende : {}", &[&items::name(objet)]), shared::proto::chat::INFO);
        true
    }
}
